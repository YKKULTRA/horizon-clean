//! Cosmetics on players ([docs/cosmetics.md](../../../../docs/cosmetics.md)): only Horizon
//! clients draw them, off unless [`enabled`]. This file puts the items on the avatar's bones, on
//! the GPU skin path when the renderer takes it.
//!
//! Horizon Clean never contacts Horizon's cosmetics service (FORK-AGENTS.md): the player's own
//! model wears the item files of a folder ([`folder`]), the emote wheel offers that folder's
//! emotes, and no other player's cosmetics, emotes or Horizon mark are drawn or asked for.

pub(super) mod emote_wheel;
pub(super) mod emotes;
mod fx;
mod settings;

use super::Game;
use horizon_client::fast_hash::FxHashMap;
use horizon_cosmetics::prefs::Others;
use horizon_cosmetics::{Item, Slot};
use horizon_hooks::players::{
    Badge, Bone, CameraOverride, CameraView, Frame, Gear, Kind, Look, Mark, Mesh, NameDecoration,
    Pass, PlayerDraw, PlayerModel, PlayerModels, Quad, SpriteStore, Sprites,
};
use std::sync::{Arc, Mutex, PoisonError};

#[derive(Default)]
pub(super) struct Cosmetics {
    /// Emotes: those the wheel offers and the one playing (`cosmetics/emotes.rs`).
    emotes: emotes::Emotes,
}

/// The folder whose item files the player's own model wears and whose emotes the wheel offers:
/// `HORIZON_COSMETICS_LOCAL`, else `cosmetics/` in the game folder. The player fills it.
pub(super) fn folder() -> std::path::PathBuf {
    std::env::var_os("HORIZON_COSMETICS_LOCAL")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::current_dir()
                .unwrap_or_default()
                .join("cosmetics")
        })
}

/// What the player whose UUID `uuid` gives wears, if the game shows it (`shown`:
/// [`Seat::shows`]). Hidden, the service is never asked about them.
fn worn_of(
    client: &horizon_cosmetics::Cosmetics,
    shown: bool,
    uuid: impl FnOnce() -> Option<u128>,
) -> Option<horizon_cosmetics::Worn> {
    if !shown {
        return None;
    }
    client.frame().worn(uuid()?)
}

/// The UUID the service knows the player's own model by. On a server, the profile it gave
/// (`profile`), but an offline-mode server's is `nameUUIDFromBytes` of the name (version 3), which
/// the service doesn't know: the signed-in account's (`account`) then, as an online server's would
/// be (#12820). Only the own model: another player's name can be anyone's there. In single player
/// the window's own server (`solo`) names the player by their offline profile too: the account's
/// then, only with *Cosmetics in single player* on (`shown`); off, nothing is asked or drawn.
fn own_uuid(
    profile: Option<u128>,
    solo: bool,
    shown: bool,
    account: impl FnOnce() -> Option<u128>,
) -> Option<u128> {
    match solo {
        false if profile.is_some_and(|p| (p >> 76) & 0xf == 3) => account().or(profile),
        false => profile,
        true if shown && profile.is_some() => account(),
        true => None,
    }
}

/// The texture in the top-left corner of a skin slot's 64×64 RGBA.
fn slot_image(item: &Item) -> Vec<u8> {
    let t = &item.texture;
    let mut rgba = vec![0; 64 * 64 * 4];
    for y in 0..t.height as usize {
        let row = &t.rgba[y * t.width as usize * 4..(y + 1) * t.width as usize * 4];
        rgba[y * 64 * 4..y * 64 * 4 + row.len()].copy_from_slice(row);
    }
    rgba
}

/// Which slots an avatar's gear covers: a helmet or head item hides a hat, an elytra or a cape
/// what is worn on the back. A name tag style is never drawn on the body.
fn covered(gear: Gear, slot: Slot) -> bool {
    match slot {
        Slot::Head => gear.head,
        Slot::Back => gear.back,
        Slot::Shoulder => false,
        // A chestplate, not an elytra.
        Slot::Torso => gear.chest,
        Slot::NameTag | Slot::Emote => true,
        // On no bone: drawn by a pass of their own, never on the body.
        Slot::Companion | Slot::Trail | Slot::Aura => true,
    }
}

/// How high the tallest item drawn on a body gets above the neck (pixels, `Item::top`): what
/// lifts the wearer's name tag. None when nothing is drawn on it: the wearer's own cosmetics hidden
/// (`worn` is None), another player's at "name tags only" or hidden, or every item `covered` (a
/// helmet over a hat). One max over at most five items, read when the item was parsed.
fn body_top(
    others: Others,
    own: bool,
    worn: Option<&horizon_cosmetics::Worn>,
    covered: impl Fn(Slot) -> bool,
) -> Option<f32> {
    if !own && others != Others::Shown {
        return None;
    }
    worn?
        .iter()
        .filter(|i| !covered(i.slot))
        .map(|i| i.top)
        .reduce(f32::max)
}

/// Whether cosmetics and emotes run at all: the `horizon-extras` feature's gate for both
/// (docs/forking.md), then `horizon_cosmetics::enabled()`. The game asks this, never
/// `horizon_cosmetics::enabled()` itself.
pub(super) fn enabled() -> bool {
    cfg!(feature = "horizon-extras") && horizon_cosmetics::enabled()
}

/// What the cosmetics' hooks keep for one splitscreen player (`horizon_hooks::seat`): the
/// folder's items ([`folder`]) and how they are drawn.
#[derive(Default)]
struct Seat {
    client: Option<Arc<horizon_cosmetics::Cosmetics>>,
    /// What the game's settings and the player's emote say (`Game::cosmetics_say`).
    said: Said,
    /// Kept between ticks so a tick allocates nothing: the player models in view.
    models: Vec<PlayerModel>,
    /// The world is the window's own single-player one (`Frame::solo`).
    solo: bool,
    /// The items the hooks show, by the item's address.
    items: FxHashMap<usize, Kept>,
    last_sprite: u64,
    /// Sprites drawing missed, put in the atlas next frame.
    wanted: Vec<u64>,
    /// Companions, trails and auras (`cosmetics/fx.rs`).
    fx: fx::Fx,
    /// The player's settings (`cosmetics/settings.rs`).
    settings: settings::Settings,
}

/// An item the hooks show: its sprite's id (never reused) and a mesh per bone it rides, held
/// with the item so its address isn't reused while it is here.
struct Kept {
    sprite: u64,
    item: Arc<Item>,
    meshes: Vec<(Bone, Arc<Mesh>)>,
}

/// The hooks' model of an item's part.
fn mesh(p: &horizon_cosmetics::Part) -> Mesh {
    let quads = p.faces.iter().map(|f| Quad::new(f.normal, f.vertices));
    Mesh::new(
        p.name.clone(),
        p.pose,
        quads.collect(),
        p.children.iter().map(mesh).collect(),
    )
}

/// The hooks' name of a bone.
fn bone(b: horizon_cosmetics::Bone) -> Bone {
    use horizon_cosmetics::Bone as B;
    match b {
        B::Head => Bone::Head,
        B::Body => Bone::Body,
        B::LeftArm => Bone::LeftArm,
        B::RightArm => Bone::RightArm,
        B::LeftLeg => Bone::LeftLeg,
        B::RightLeg => Bone::RightLeg,
    }
}

/// What the game tells the hooks before each call: the player's emote, until it moves here
/// (spec #14091 step 4).
#[derive(Default)]
struct Said {
    /// My emote pulled the camera back: when it started (the own model's age).
    pull: Option<f32>,
}

/// One [`Seat`] per splitscreen player.
static SERVICES: Mutex<Vec<Seat>> = Mutex::new(Vec::new());

/// Runs `f` on this seat's [`Seat`]. Never called inside itself.
fn service<R>(f: impl FnOnce(&mut Seat) -> R) -> R {
    let seat = horizon_hooks::seat();
    let mut all = SERVICES.lock().unwrap_or_else(PoisonError::into_inner);
    if all.len() <= seat {
        all.resize_with(seat + 1, Seat::default);
    }
    f(&mut all[seat])
}

/// The cosmetics' hooks, registered when [`enabled`].
struct Hooks;
static HOOKS: Hooks = Hooks;

static MAPPINGS: &horizon_hooks::actions::Mappings = &[
    // The emote wheel (docs/cosmetics.md), on a key vanilla leaves free.
    ("key.emote", "key.keyboard.b", "multiplayer"),
];

/// Registers the cosmetics' settings lines, key mappings, and while they are [`enabled`] their hooks and their
/// rows on the Extras page. The lines and mappings always: a game without cosmetics keeps the Wardrobe's and emoteKey.
pub(super) fn register() -> Result<(), horizon_hooks::TooLate> {
    horizon_hooks::settings::register(&settings::STORE)?;
    horizon_hooks::actions::register(MAPPINGS)?;
    if enabled() {
        horizon_hooks::register(&HOOKS)?;
        horizon_hooks::pages::register(&settings::SECTION)?;
        horizon_hooks::screens::register(&emote_wheel::WHEEL)?;
    }
    Ok(())
}

impl horizon_hooks::Hooks for Hooks {
    fn frame(&self, frame: &Frame, sprites: &mut dyn SpriteStore) {
        service(|s| {
            s.solo = frame.solo;
            s.frame();
            s.fx.frame();
            s.put_sprites(sprites);
        });
    }

    fn tick(&self, models: &mut dyn PlayerModels) {
        service(|s| s.tick(models));
    }

    fn name_decoration(
        &self,
        model: &PlayerModel,
        sprites: &dyn Sprites,
    ) -> Option<NameDecoration> {
        service(|s| s.name_decoration(model, sprites))
    }

    /// Horizon Clean asks nobody who plays Horizon: no mark by anyone's name.
    fn player_mark(&self, _: u128) -> Option<Mark> {
        None
    }

    /// An emote pulls the camera back: it eases out over the emote's first quarter second.
    fn player_layers(&self, model: &PlayerModel, draw: &mut dyn PlayerDraw) {
        service(|s| s.player_layers(model, draw));
    }

    /// The player's own companion in first person.
    fn first_person(&self, own: &PlayerModel, draw: &mut dyn PlayerDraw) {
        service(|s| s.first_person(own, draw));
    }

    fn camera(&self, own: &CameraView) -> Option<CameraOverride> {
        let start = service(|s| s.said.pull)?;
        let t = ((own.age - start) / 5.0).clamp(0.0, 1.0);
        Some(CameraOverride::new(0.35 + 0.65 * t * t * (3.0 - 2.0 * t)))
    }
}

impl Seat {
    /// How much of other players' cosmetics shows: none, whatever `horizon-extras.txt` says.
    /// Horizon Clean has nowhere to ask what they wear and never asks.
    fn others(&self) -> Others {
        Others::Hidden
    }

    /// Whether the cosmetics of the player's own model (`own`) or of another player show at all:
    /// mine with Show my cosmetics on, others' never ([`Self::others`]).
    fn shows(&self, own: bool) -> bool {
        if own {
            self.settings.mine
        } else {
            self.others() != Others::Hidden
        }
    }

    /// Once a frame: reads the folder's items on first use. Nothing is sent anywhere.
    fn frame(&mut self) {
        if self.client.is_none() {
            let local = horizon_cosmetics::Local::new(folder());
            self.client = Some(Arc::new(horizon_cosmetics::Cosmetics::new(local, None)));
        }
    }

    /// What goes by the own model's name (others' show nothing): the name tag style it wears
    /// and how high what is drawn on its body gets (`body_top`).
    fn name_decoration(
        &mut self,
        m: &PlayerModel,
        sprites: &dyn Sprites,
    ) -> Option<NameDecoration> {
        let own = m.kind == Kind::Own;
        if !self.shows(own) {
            return None;
        }
        let uuid = self.uuid_of(m)?;
        let worn = self.client.as_ref()?.frame().worn(uuid);
        let top = body_top(self.others(), own, worn.as_ref(), |slot| {
            covered(m.gear, slot)
        })
        .filter(|_| !m.invisible);
        let badge = worn.and_then(|w| self.badge(&w, sprites));
        Some(NameDecoration::new(None, badge, top))
    }

    /// The UUID the folder's items are asked for by `m`: a player's, or a mannequin's id with local items.
    fn uuid_of(&self, m: &PlayerModel) -> Option<u128> {
        match m.kind {
            Kind::Own => own_uuid(m.uuid, self.solo, self.settings.solo, || {
                horizon_client::auth::current().map(|s| s.uuid)
            }),
            Kind::Player => m.uuid,
            _ => None,
        }
    }

    /// `item` as the hooks show it, kept from its first sight.
    fn kept(&mut self, item: &Arc<Item>) -> &Kept {
        let next = self.last_sprite + 1;
        let kept = self
            .items
            .entry(Arc::as_ptr(item) as usize)
            .or_insert_with(|| Kept {
                sprite: next,
                item: item.clone(),
                meshes: item
                    .roots()
                    .map(|(b, root)| (bone(b), Arc::new(mesh(root))))
                    .collect(),
            });
        self.last_sprite = self.last_sprite.max(kept.sprite);
        kept
    }

    /// Where `item`'s texture is in the atlas (`get` reads the crate's sprites): the top left
    /// corner of its slot. None until it is there (it is put there next frame).
    fn uv(&mut self, item: &Arc<Item>, get: impl Fn(u64) -> Option<[f32; 4]>) -> Option<[f32; 4]> {
        let id = self.kept(item).sprite;
        let Some([u0, v0, u1, v1]) = get(id) else {
            if !self.wanted.contains(&id) {
                self.wanted.push(id);
            }
            return None;
        };
        let (w, h) = (
            item.texture.width as f32 / 64.0,
            item.texture.height as f32 / 64.0,
        );
        Some([u0, v0, u0 + (u1 - u0) * w, v0 + (v1 - v0) * h])
    }

    /// The name tag style in `worn`: its badge and its line's colour. None until the badge is in
    /// the atlas.
    fn badge(&mut self, worn: &horizon_cosmetics::Worn, sprites: &dyn Sprites) -> Option<Badge> {
        let item = worn.iter().find(|i| i.slot == Slot::NameTag)?;
        let [r, g, b] = item.tag?.line;
        let uv = self.uv(item, |id| sprites.get(id))?;
        Some(Badge::new(uv, u32::from_be_bytes([0, r, g, b])))
    }

    /// Puts the sprites drawing missed in the atlas; forgets the items no one wears.
    fn put_sprites(&mut self, store: &mut dyn SpriteStore) {
        for id in self.wanted.drain(..) {
            let kept = self.items.values().find(|k| k.sprite == id);
            if let Some(kept) = kept.filter(|_| !store.has(id)) {
                store.put(id, slot_image(&kept.item));
            }
        }
        self.items.retain(|_, k| Arc::strong_count(&k.item) > 1);
    }

    /// The cosmetics `m` wears, on its bones and around it in the world (companions, trails,
    /// auras: `cosmetics/fx.rs`), and an emote's props.
    fn player_layers(&mut self, m: &PlayerModel, draw: &mut dyn PlayerDraw) {
        if m.invisible {
            return;
        }
        let own = m.kind == Kind::Own;
        // "Name tags only": other players' styles beside their names, nothing on their bodies.
        let bodies = own || self.others() == Others::Shown;
        let ticks = draw.ticks();
        // An emote's props: its time and weight while it plays.
        let emote = emotes::pose_playing(draw.body_pose()).and_then(|p| {
            let (t, w) = p.at(ticks)?;
            (p.item.vertices > 0).then(|| (p.item.clone(), t, w))
        });
        let client = self.client.as_ref().filter(|_| bodies);
        let worn = client.and_then(|c| worn_of(c, self.shows(own), || self.uuid_of(m)));
        // Items on one bone (a back item, a shoulder pet and a shirt ride the body) share its
        // matrix: the head, the body and the two arms at most.
        let mut bones: [Option<(Bone, [[f32; 4]; 4])>; 4] = [None; 4];
        let worn_items = worn.iter().flat_map(|w| w.iter()).map(|i| (i, None));
        let emote_items = emote.iter().map(|(i, t, w)| (i, Some((*t, *w))));
        for (item, emoting) in worn_items.chain(emote_items) {
            // On no bone, around the model in the world.
            if let (Slot::Companion | Slot::Trail | Slot::Aura, None) = (item.slot, emoting) {
                if draw.pass() == Pass::World {
                    self.fx(m, item, draw);
                }
                continue;
            }
            // Covered by gear, or drawn by no bone (a name tag style).
            if emoting.is_none() && covered(m.gear, item.slot) {
                continue;
            }
            let Some(uv) = self.uv(item, |id| draw.sprite(id)) else {
                continue;
            };
            for i in 0..self.kept(item).meshes.len() {
                let (bone_of, mesh) = self.kept(item).meshes[i].clone();
                let known = bones.iter().flatten().find(|(b, _)| *b == bone_of);
                let matrix = match known {
                    Some(&(_, matrix)) => matrix,
                    None => {
                        let Some(matrix) = draw.bone(bone_of) else {
                            continue;
                        };
                        if let Some(free) = bones.iter_mut().find(|b| b.is_none()) {
                            *free = Some((bone_of, matrix));
                        }
                        matrix
                    }
                };
                draw.draw(&mesh, matrix, Look::new(uv), &mut |p| {
                    item.animate(ticks, |name, pose| *p.pose(name) = pose);
                    if let (Some((t, w)), Some(e)) = (emoting, &item.emote) {
                        e.pose_props(t, |n| item.rest(n), |n, pose| *p.pose(n) = pose);
                        // Props grow in and shrink out with the emote's blend.
                        let root = p.pose(&mesh.name);
                        for s in &mut root[6..9] {
                            *s *= w;
                        }
                    }
                });
            }
        }
    }

    /// The window's own companion while its body is out of view.
    fn first_person(&mut self, m: &PlayerModel, draw: &mut dyn PlayerDraw) {
        let Some(client) = self.client.as_ref().filter(|_| !m.invisible) else {
            return;
        };
        let Some(worn) = worn_of(client, self.shows(true), || self.uuid_of(m)) else {
            return;
        };
        if let Some(item) = worn.iter().find(|i| i.slot == Slot::Companion) {
            self.fx(m, item, draw);
        }
    }

    /// Once a tick: names the Horizon players in view to the emote feed and plays what it says
    /// they play on their models; one that moved ends theirs here at once. Others' emotes show
    /// with "Other players' cosmetics" on Shown only; otherwise nothing is asked.
    fn tick(&mut self, models: &mut dyn PlayerModels) {
        let mut seen = std::mem::take(&mut self.models);
        seen.clear();
        models.for_each(&mut |m| {
            if m.kind != Kind::Own {
                seen.push(m);
            }
        });
        self.play_others(models, &seen);
        self.models = seen;
    }

    /// Other players and mannequins play no Horizon emote: nothing is asked about them.
    fn play_others(&self, models: &mut dyn PlayerModels, view: &[PlayerModel]) {
        for m in view.iter() {
            emotes::set_model_playing(models, m.id, None);
        }
    }
}

impl Game<'_> {
    /// Hands the hooks what the player's emote says.
    pub(super) fn cosmetics_say(&mut self) {
        if !enabled() {
            return;
        }
        let pull = self.cosmetics.emotes.pull();
        service(|s| s.said.pull = pull);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_client::mobs::anim::BodyPose;
    use std::time::{Duration, Instant};

    /// A name tag style with a 1×1 mark.
    const TAG: &str = r##"{"format": 1, "id": "tag", "slot": "name_tag", "parts": [],
        "texture": {"png": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=="},
        "tag": {"line": "#a98fff"}}"##;

    /// A crown whose star tops out 20 pixels above the neck: a 2-pixel box on a head item
    /// attached 18 pixels up (a 16×16 texture).
    const CROWN: &str = r##"{"format": 1, "id": "crown", "slot": "head", "bone": "head",
        "attach": {"offset": [0, -18, 0]},
        "texture": {"png": "iVBORw0KGgoAAAANSUhEUgAAABAAAAAQCAYAAAAf8/9hAAAAGklEQVR4nGM4scXmPyWYYdSAUQNGDRguBgAA+D23H0jXFFsAAAAASUVORK5CYII="},
        "parts": [{"name": "star", "cubes": [{"origin": [-1, -2, -1], "size": [2, 2, 2], "uv": [0, 0]}]}]}"##;

    /// The service: every player asked about wears its items (`TAG` by default); each request is
    /// logged.
    #[derive(Clone)]
    struct Service(
        Arc<Mutex<Vec<String>>>,
        &'static [(&'static str, &'static str)],
    );

    impl Default for Service {
        fn default() -> Self {
            Service(Arc::default(), &[("tag", TAG)])
        }
    }

    impl horizon_cosmetics::Transport for Service {
        fn post(&self, path: &str, body: &[u8]) -> Result<Vec<u8>, String> {
            let body: serde_json::Value = serde_json::from_slice(body).unwrap();
            self.0.lock().unwrap().push(format!("POST {path} {body}"));
            let players: serde_json::Map<_, _> = body["players"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| {
                    let p = p.as_str().unwrap().to_owned();
                    let items: Vec<_> = (self.1.iter())
                        .map(|(id, _)| serde_json::json!({"id": id, "hash": "h"}))
                        .collect();
                    (p, serde_json::Value::from(items))
                })
                .collect();
            Ok(serde_json::json!({"ttl": 60, "players": players})
                .to_string()
                .into_bytes())
        }

        fn get(&self, path: &str) -> Result<Vec<u8>, String> {
            self.0.lock().unwrap().push(format!("GET {path}"));
            let (_, file) = (self.1.iter())
                .find(|(id, _)| path.starts_with(&format!("/v1/items/{id}?")))
                .ok_or_else(|| format!("no item at {path}"))?;
            Ok(file.as_bytes().to_vec())
        }
    }

    const OTHER: u128 = 0x1234;

    /// A seat whose player chose `others` (None: no choice).
    fn seat_of(others: Option<Others>) -> Seat {
        let mut seat = Seat::default();
        seat.settings.others = others;
        seat
    }

    /// What another player wears as `seat` shows it, drawn frame after frame for up to
    /// `patience` (the service answers on its own thread), and what was asked of the service.
    fn other_player(
        seat: &Seat,
        patience: Duration,
    ) -> (Option<horizon_cosmetics::Worn>, Vec<String>) {
        worn_from(Service::default(), seat.shows(false), patience)
    }

    /// What the player of [`OTHER`] wears from `service` when `shown`, as [`other_player`].
    fn worn_from(
        service: Service,
        shown: bool,
        patience: Duration,
    ) -> (Option<horizon_cosmetics::Worn>, Vec<String>) {
        let client = horizon_cosmetics::Cosmetics::new(service.clone(), None);
        let deadline = Instant::now() + patience;
        let worn = loop {
            let worn = worn_of(&client, shown, || Some(OTHER));
            if worn.is_some() || Instant::now() >= deadline {
                break worn;
            }
            std::thread::sleep(Duration::from_millis(20));
        };
        let asked = service.0.lock().unwrap().clone();
        (worn, asked)
    }

    #[test]
    fn others_are_never_drawn_or_asked_about_whatever_the_line_says() {
        // Horizon Clean: another player's cosmetics never show, and nothing is asked about them.
        let short = Duration::from_millis(300);
        for others in [
            None,
            Some(Others::Shown),
            Some(Others::NameTags),
            Some(Others::Hidden),
        ] {
            let seat = seat_of(others);
            assert!(!seat.shows(false), "{others:?}");
            let (worn, asked) = other_player(&seat, short);
            assert!(worn.is_none() && asked.is_empty(), "{others:?}");
        }
    }

    #[test]
    fn an_offline_servers_profile_asks_by_my_account_and_an_online_one_by_its_own() {
        const ACCOUNT: u128 = 0x1f2e_3d4c_5b6a_4978_8695_a4b3_c2d1_e0ff;
        let offline = horizon_protocol::crypto::offline_uuid("Steve");
        let online = 0x069a_79f4_44e9_4726_a5be_fca9_0e38_aaf5;
        let signed_in = || Some(ACCOUNT);
        // An offline-mode server's profile: the service knows the account, so the account's.
        assert_eq!(
            own_uuid(Some(offline), false, false, signed_in),
            Some(ACCOUNT)
        );
        // An online server's profile is the account's own already: kept as it is.
        assert_eq!(
            own_uuid(Some(online), false, false, signed_in),
            Some(online)
        );
        // Signed out: the profile, as before.
        assert_eq!(
            own_uuid(Some(offline), false, false, || None),
            Some(offline)
        );
        // No profile yet: nothing to ask by.
        assert_eq!(own_uuid(None, false, false, signed_in), None);
        // Single player still follows its own setting.
        assert_eq!(own_uuid(Some(offline), true, false, signed_in), None);
        assert_eq!(
            own_uuid(Some(offline), true, true, signed_in),
            Some(ACCOUNT)
        );
    }

    #[test]
    fn single_player_shows_my_cosmetics_only_with_its_setting_and_asks_by_my_account() {
        // The window's own server names the player by their offline profile.
        const OFFLINE: u128 = 0x0ff1;
        const ACCOUNT: u128 = 0xacc0;
        let mine = |solo: bool, shown: bool, patience: Duration| {
            let service = Service::default();
            let client = horizon_cosmetics::Cosmetics::new(service.clone(), None);
            let mut seat = Seat::default();
            seat.settings.solo = shown;
            let uuid = || own_uuid(Some(OFFLINE), solo, seat.settings.solo, || Some(ACCOUNT));
            let deadline = Instant::now() + patience;
            let worn = loop {
                let worn = worn_of(&client, seat.shows(true), uuid);
                if worn.is_some() || Instant::now() >= deadline {
                    break worn;
                }
                std::thread::sleep(Duration::from_millis(20));
            };
            let asked = service.0.lock().unwrap().clone();
            (worn.is_some(), asked)
        };
        let (short, long) = (Duration::from_millis(300), Duration::from_secs(10));
        // Off by default: nothing drawn, nothing asked.
        assert_eq!(mine(true, false, short), (false, vec![]));
        // On: asked by the signed-in account, never by the offline profile.
        let (shown, asked) = mine(true, true, long);
        assert!(shown);
        assert_eq!(
            asked[0],
            format!("POST /v1/worn {{\"players\":[\"{ACCOUNT:032x}\"]}}")
        );
        // On a server the setting changes nothing: the server's profile.
        let (shown, asked) = mine(false, false, long);
        assert!(shown);
        assert_eq!(
            asked[0],
            format!("POST /v1/worn {{\"players\":[\"{OFFLINE:032x}\"]}}")
        );
        // An offline account in single player: nothing to ask about.
        assert_eq!(own_uuid(Some(OFFLINE), true, true, || None), None);
    }

    #[test]
    fn a_tall_cosmetic_lifts_the_name_tag_only_while_it_is_drawn() {
        use super::super::names::{NAME_TAG_UNIT, cosmetic_lift};
        // Vanilla: EntityAttachment.NAME_TAG of a standing player, 1.8 + 0.5 above the feet;
        // the tag's lowest pixel 10 text pixels under it.
        const VANILLA: f64 = 2.3;
        let unit = f64::from(NAME_TAG_UNIT);
        let tag = |top: Option<f32>| VANILLA + top.map_or(0.0, |t| cosmetic_lift(t, 1.0));
        // The star's top: 20 pixels above the neck, which is 1.501 blocks up the model, scaled
        // by the avatar's 0.9375.
        let star = 0.9375 * (1.501 + 20.0 / 16.0);
        let both: &'static [(&str, &str)] = &[("tag", TAG), ("crown", CROWN)];
        // The player's own model: no other player's cosmetics are drawn (Horizon Clean).
        let seat = seat_of(None);
        let long = Duration::from_secs(10);
        let top_of = |service| {
            let (worn, _) = worn_from(service, true, long);
            body_top(seat.others(), true, worn.as_ref(), |_| false)
        };
        // No cosmetics drawn on the body (a name tag style only): vanilla's height exactly.
        let (worn, _) = worn_from(Service::default(), true, long);
        assert!(worn.is_some());
        assert_eq!(
            tag(body_top(seat.others(), true, worn.as_ref(), |_| false)),
            VANILLA
        );
        // A small hat under the tag: vanilla's height too.
        assert_eq!(cosmetic_lift(10.0, 1.0), 0.0);
        // The crown: the whole tag just over the star.
        let crowned = tag(top_of(Service(Arc::default(), both)));
        let bottom = crowned - 10.0 * unit;
        assert!(
            bottom > star && bottom < star + 2.0 * unit,
            "{bottom} over {star}"
        );
        // A helmet over it: vanilla's height.
        let (worn, _) = worn_from(Service(Arc::default(), both), true, long);
        let helmet = body_top(seat.others(), true, worn.as_ref(), |slot| {
            slot == Slot::Head
        });
        assert_eq!(tag(helmet), VANILLA);
        // Another player's body: nothing drawn, vanilla's height.
        assert_eq!(
            tag(body_top(seat.others(), false, worn.as_ref(), |_| false)),
            VANILLA
        );
    }

    /// Player models as the hooks see them, with the pose laid over each.
    struct View(Vec<(PlayerModel, Option<Arc<dyn BodyPose>>)>);

    impl PlayerModels for View {
        fn connection(&self) -> u64 {
            1
        }
        fn for_each(&self, f: &mut dyn FnMut(PlayerModel)) {
            self.0.iter().for_each(|(m, _)| f(*m));
        }
        fn body_pose(&self, id: u32) -> Option<&Arc<dyn BodyPose>> {
            self.0.iter().find(|(m, _)| m.id == id)?.1.as_ref()
        }
        fn set_body_pose(&mut self, id: u32, pose: Option<Arc<dyn BodyPose>>) {
            if let Some((_, p)) = self.0.iter_mut().find(|(m, _)| m.id == id) {
                *p = pose;
            }
        }
    }

    /// A player model as `player_layers` draws on it: one bone, the sprites it is given; logs
    /// each draw (mesh, matrix, uv, its root's scale once posed).
    #[derive(Default)]
    struct Canvas {
        pose: Option<Arc<dyn BodyPose>>,
        sprite: Option<[f32; 4]>,
        drawn: Vec<(String, [[f32; 4]; 4], [f32; 4], [f32; 3])>,
        /// The model's matrix (`LEFT_ARM` if None) and how it moves.
        base: Option<glam::Mat4>,
        motion: horizon_hooks::players::Motion,
        /// Each draw's look: see-through alpha and light.
        looks: Vec<(Option<f32>, horizon_hooks::players::Light)>,
    }

    const LEFT_ARM: [[f32; 4]; 4] = [[2.0, 0.0, 0.0, 0.0]; 4];

    impl PlayerDraw for Canvas {
        fn pass(&self) -> horizon_hooks::players::Pass {
            horizon_hooks::players::Pass::World
        }
        fn ticks(&self) -> f32 {
            102.0
        }
        fn base(&self) -> [[f32; 4]; 4] {
            self.base.map_or(LEFT_ARM, |b| b.to_cols_array_2d())
        }
        fn motion(&self) -> horizon_hooks::players::Motion {
            self.motion
        }
        fn view(&self) -> horizon_hooks::players::View {
            Default::default()
        }
        fn particles(
            &mut self,
            _: [f32; 4],
            _: &[horizon_hooks::players::Particle],
            _: horizon_hooks::players::Light,
        ) {
        }
        fn bone(&mut self, bone: Bone) -> Option<[[f32; 4]; 4]> {
            (bone == Bone::LeftArm).then_some(LEFT_ARM)
        }
        fn body_pose(&self) -> Option<&Arc<dyn BodyPose>> {
            self.pose.as_ref()
        }
        fn sprite(&self, _: u64) -> Option<[f32; 4]> {
            self.sprite
        }
        fn draw(
            &mut self,
            mesh: &Arc<Mesh>,
            matrix: [[f32; 4]; 4],
            look: Look,
            pose: &mut dyn FnMut(&mut dyn horizon_hooks::players::PartPoses),
        ) {
            struct Rest(std::collections::HashMap<String, [f32; 9]>);
            impl horizon_hooks::players::PartPoses for Rest {
                fn pose(&mut self, name: &str) -> &mut [f32; 9] {
                    self.0.entry(name.to_owned()).or_insert([0.0; 9])
                }
            }
            let mut rest = Rest([(mesh.name.clone(), mesh.pose)].into());
            pose(&mut rest);
            let root = rest.0[&mesh.name];
            self.looks.push((look.see_through, look.light));
            self.drawn.push((
                mesh.name.clone(),
                matrix,
                look.uv,
                [root[6], root[7], root[8]],
            ));
        }
    }

    #[test]
    fn an_emotes_prop_goes_on_its_bone_once_its_texture_is_in_scaled_by_the_blend() {
        let pop = CROWN
            .replace(
                r#""slot": "head", "bone": "head""#,
                r#""slot": "emote", "bone": "left_arm""#,
            )
            .replace(
                r#""uv": [0, 0]}]}]}"#,
                r#""uv": [0, 0]}]}],
                "emote": {"length": 40, "blend": 4, "tracks": [
                  {"part": "right_arm", "keys": [{"t": 0}, {"t": 40}]}]}}"#,
            );
        let item = Arc::new(Item::parse(pop.as_bytes()).unwrap());
        let playing = horizon_cosmetics::Playing {
            item: item.clone(),
            start: 100.0,
            stop: None,
        };
        let (_, weight) = playing.at(102.0).unwrap();
        assert!(weight > 0.0 && weight < 1.0, "{weight}");
        let player = PlayerModel::new(9, Kind::Player, Some(5), 102, false);
        let mut view = View(vec![(player, None)]);
        emotes::set_model_playing(&mut view, 9, Some(playing));
        let mut canvas = Canvas {
            pose: view.0[0].1.clone(),
            ..Canvas::default()
        };
        // Others' cosmetics hidden, no service: the player's own emote still shows.
        let mut seat = seat_of(Some(Others::Hidden));
        // Its texture not in the atlas yet: nothing drawn, the sprite asked for.
        seat.player_layers(&player, &mut canvas);
        assert!(canvas.drawn.is_empty());
        assert_eq!(seat.wanted.len(), 1);
        canvas.sprite = Some([0.0, 0.0, 0.5, 0.5]);
        seat.player_layers(&player, &mut canvas);
        // A 16×16 texture: the slot's top left quarter of it.
        let quarter = 0.5 * 16.0 / 64.0;
        assert_eq!(canvas.drawn.len(), 1);
        let (_, matrix, uv, scale) = &canvas.drawn[0];
        assert_eq!((matrix, uv), (&LEFT_ARM, &[0.0, 0.0, quarter, quarter]));
        for s in scale {
            assert!((s - weight).abs() < 1e-6, "{scale:?} by {weight}");
        }
    }

    #[test]
    fn an_aura_goes_see_through_at_the_feet_unless_swimming_far_or_hidden() {
        use horizon_hooks::players::{Light, Motion};
        let ring = CROWN
            .replace(r#""slot": "head", "bone": "head""#, r#""slot": "aura""#)
            // At the feet: an aura reaches at most 6 pixels above them.
            .replace(r#""attach": {"offset": [0, -18, 0]},"#, "")
            .replace(
                r#""uv": [0, 0]}]}]}"#,
                r#""uv": [0, 0]}]}], "aura": {"at": "feet", "alpha": 0.5}}"#,
            );
        let ring = Arc::new(Item::parse(ring.as_bytes()).unwrap());
        let at = glam::Vec3::new(3.0, 0.0, 4.0);
        let mut canvas = Canvas {
            sprite: Some([0.0, 0.0, 0.5, 0.5]),
            base: Some(glam::Mat4::from_translation(at)),
            ..Canvas::default()
        };
        let other = PlayerModel::new(9, Kind::Player, Some(5), 102, false);
        let own = PlayerModel::new(1, Kind::Own, None, 102, false);
        let mut seat = Seat::default();
        seat.fx(&other, &ring, &mut canvas);
        // Half see-through, lit as the wearer, 24 pixels under the neck.
        assert_eq!(canvas.looks, [(Some(0.5), Light::Model)]);
        let feet = glam::Mat4::from_cols_array_2d(&canvas.drawn[0].1).w_axis;
        assert_eq!(feet.truncate(), at + glam::Vec3::new(0.0, 1.5, 0.0));
        // Swimming, it would tip over with the body: none.
        canvas.motion = Motion::default().poses(false, false, false, true);
        seat.fx(&other, &ring, &mut canvas);
        canvas.motion = Motion::default();
        // Past 48 blocks: none.
        canvas.base = Some(glam::Mat4::from_translation(glam::Vec3::X * 49.0));
        seat.fx(&other, &ring, &mut canvas);
        assert_eq!(canvas.looks.len(), 1);
        // Others' trails and auras hidden: theirs go, the player's own stays.
        canvas.base = Some(glam::Mat4::from_translation(at));
        seat.settings.hide_fx = true;
        seat.fx(&other, &ring, &mut canvas);
        assert_eq!(canvas.looks.len(), 1);
        seat.fx(&own, &ring, &mut canvas);
        assert_eq!(canvas.looks.len(), 2);
    }
}
