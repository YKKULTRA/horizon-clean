# Horizon Clean: notes for agents (and people) working on this fork

This repository is **YKKULTRA/horizon-clean**, a fork of [horizon-rust/horizon](https://github.com/horizon-rust/horizon)
(Minecraft: Java Edition 26.4.1 rewritten in Rust). It is owned by YKKULTRA (Yağız); friends contribute through
branches and pull requests. Read this file before the upstream guides (`AGENTS.md`, `CONTRIBUTING.md`): where they
disagree, this file wins. [FORK.md](FORK.md) is the public description of what the fork changes.

## Rules

1. **Never contact Horizon's servers, in any form.** No telemetry, pings, uploads, player counts, crash
   uploads, sponsor or "official server" promotion, and no request to any Horizon host: their website and its
   services (`*.playhorizon.dev`: cosmetics, perf viewer and upload, mod ratings and pages, docs, shop) and
   their GitHub (`github.com/horizon-rust`, `horizon-rust.github.io`: the mod registry, releases, build tools).
   Builds come from this repository, `YKKULTRA/horizon-mixins` and `YKKULTRA/gpui-fast`. The code is gone or has no address, not
   switched off. `launcher/tests/clean_privacy.rs` scans every source, translation, build script and package
   file and fails if a Horizon website host, a Horizon GitHub address (outside test data), a telemetry
   endpoint or crate comes back; `CLEAN_BUILD.sh` and Update refuse a built program that names Horizon's
   website. A merge that brings one back, as a new feature or by turning an old one on again, is resolved by
   removing it. Never weaken those checks to make a merge pass.
2. **The Exploit Preventer stays on by default** (`crates/horizon-client-core/src/exploit_guard.rs`, the
   `exploitPreventer` switch in `horizon-extras.txt`). Servers must see a vanilla client: brand `vanilla` (no
   `horizon` answer to a server that says `horizon`), sign and anvil text resolved only from vanilla's and the
   resource packs' strings, no server resource pack reaching local addresses, a pack cache per account, and no answer to any
   `horizon:` plugin message (`hidden_payload` in `net.rs` covers new channels by their namespace; a new way to
   reach a server that isn't a custom payload needs its own check). A world of this process's own is exempt.
3. **No prebuilt downloads, and nothing updates by itself.** Do not create GitHub releases, upload binaries or
   turn on GitHub Actions for this repository. Everyone compiles: the launcher's Update builds the game (and the
   launcher) from this repository's `main`, when the player presses it. Sharing a build privately with a friend
   is the owner's call, never automatic. What upstream checks, downloads or rebuilds on its own (its release
   polling, self-update, the mods' auto-update) is off by default here.
4. **Never commit** Mojang's files (jars, assets, prepared resources, `.local/`), account files, tokens or
   anyone's personal paths. `CLEAN_FORK.md` is the owner's private note file and is never committed.
5. **Branches:** `main` is what players build. `upstream` is the upstream commit this fork is based on
   (also in `CLEAN_VERSION`). Work on your own branch and open a pull request to `main`; do not push to `main`
   directly or force-push it unless the owner says so.

## What this fork adds or removes, and where

| What | Where |
|---|---|
| Telemetry removed: the crates `horizon-telemetry`, `-telemetry-server`, `-heartbeat` (the ping) and `-official-servers` are deleted; the game's and launcher's users of them are gone (outbox, uploads, consent, `data` command, player counts, sponsor banner) | `git diff upstream main`; `crates/horizon-official/src/lib.rs` registers this fork's in-game parts (Play with Friends, Discord) |
| Cosmetics without Horizon's service: the own model wears a local folder's item files (`cosmetics/` in the game folder); no other player's cosmetics, emotes or Horizon mark; no Wardrobe or Shop | `crates/horizon-client/src/game/interface/cosmetics/` (`Seat::others`, `player_mark`), `crates/horizon-cosmetics/src/lib.rs`; the launcher's `wardrobe*` and `shop*` files, `account.rs` and `feed.rs` of `horizon-cosmetics` are deleted |
| No signed lists of Horizon's: no releases, launcher updates, SDKs, sources or registry from their servers | `launcher/src/dist.rs` (`no_lists`; upstream's reading stays for its tests only), `launcher/src/backend.rs` (`local_releases`, `releases_and_updates`, `refuse_launcher_download`), `crates/horizon-addresses/src/lib.rs` (`DIST_BASES` empty), `crates/cargo-horizon-mod/src/sdk_fetch.rs` |
| No Horizon mod registry: no Horizon tab, in-game browsing, ratings, pages or report links; only a local test index (`HORIZON_MOD_INDEX`) | `launcher/src/browser.rs` (`sources`), `browser/horizon.rs` (`location`, `loaded`), `mods_page.rs` (`SOURCES`, `source_for`), `crates/horizon-client/src/mod_registry.rs` (`location`, `load_index`) |
| Builds and fetches name our repositories | `launcher/src/native_mods.rs` (`MIXINS_REPO`, `clean_archive`), `launcher/Cargo.toml` (`gpui-fast`), `crates/cargo-horizon-mod/template/native/api.toml` |
| No perf-capture Open/Share, Discord button or Horizon website links; no server installers or panel files that download Horizon's builds | `crates/horizon-perf-share/src/lib.rs`, `crates/horizon-official/src/lib.rs`, `launcher/links.json`, `packaging/server/` (only the Dockerfile) |
| Discord presence off by default; mods' auto-update off; the hardware probe only for a capture | `crates/horizon-discord/src/lib.rs` (`DEFAULT_ON`), `launcher/src/backend/settings.rs` (`auto_updates_mods`), `crates/horizon-client/src/game/interface/profile_capture.rs` |
| Exploit Preventer | `crates/horizon-client-core/src/exploit_guard.rs` (`as_vanilla`), `component.rs`, `lang.rs` (`Language::vanilla`), `crates/horizon-client-render/src/signs.rs`, `extras.rs` and `options_ui_pages.rs` (the switch), `crates/horizon-client/src/net.rs` (`answers_horizon`, `hidden_payload`, `Session::try_send`), `lan/conn.rs` (`open`), `game/blocks/stations.rs` (`rename_box_name`), `server_packs/download.rs`, `game/world/server_packs.rs`, `game/world/packs/mod.rs` |
| Update from source (game + launcher), the auto-update switch | `launcher/src/clean_update.rs`; its window code is all in `clean_page.rs`, called from `glass_versions.rs`, `blocks_versions.rs`, `glass_settings.rs`, `blocks_settings.rs`; `horizon-launcher update-clean [--branch NAME]` |
| The native-mod kit, built here instead of downloaded | `launcher/src/clean_update.rs` (`kit`), `launcher/src/native_mods.rs` (search `clean`), `native_mods/planning.rs`, `native_mods/sdk_cache/local_fit.rs`, `browser/horizon/next_build.rs` (`native_refusal`), `tools/prebuilt_game.py` (`HORIZON_SOURCE_COMMIT`) |
| Native mods and Update build only on this fork's commits | `launcher/src/native_mods.rs` (`clean_source`) |
| Version labels | `CLEAN_VERSION`; the launcher reads `<upstream launcher>-clean+<commit>`; Update installs games as `clean-<12 hex commit>`, the portable package as `clean-<7 hex>`; `horizon-clean.json` in a version folder names its commit |
| Resource packs: files whose names are no identifier are skipped | `crates/horizon-client-render/src/model_library.rs`, `atlas_sources.rs` |
| Mods' drawing limits raised: 64 blurred regions a frame, 65,536 world quads and lines a view | `crates/horizon-client/src/game/native_hooks/screen_transparent_background.rs` (`BLUR_REGIONS_PER_FRAME`), `crates/horizon-client-render/src/gfx/world_primitives.rs` (`DEFAULT_CAPACITY`); the numbers are repeated in `crates/horizon-mod-vocab/src/host/draw.rs`, `hooks/register_render_pipelines.rs` and `docs/modding/src/how-to/client/render-pipelines.md` |
| A hosted world tells watchers when a fishing bobber's bite ends or its hooked entity is gone | `crates/horizon-client/src/game/items/fishing.rs` (`Hook::track`, the two `defaults`) |

## Build and test (Linux x86-64)

Needs Rust stable, Python 3.11+, CMake, a JDK 25 or newer, a C compiler, the ALSA and udev headers, and for the launcher
`libxkbcommon-x11 wayland libx11/libxcb fontconfig vulkan-icd-loader alsa-lib` (Debian names: `libxkbcommon-x11-dev
libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan-dev libasound2-dev`).

```sh
bash CLEAN_BUILD.sh                      # privacy tests, launcher tests and lints, the game build
bash PACKAGE_CLEAN.sh                    # a portable folder in ../dist/horizon-clean, run ./run-clean there
cd launcher && cargo test --release --test clean_privacy   # the no-Horizon tripwires alone
cargo test -p horizon-client-core        # Exploit Preventer translation/keybind rules
python3 tools/check_addresses.py         # upstream's list of every built-in outside address
python3 -m unittest tests.test_prebuilt_game   # the native-mod kit's script
```

The game players get is `horizon-official` (installed as `horizon-client`): `CLEAN_BUILD.sh` and Update build it,
`horizon-ctl`, `horizon-prepare`, `horizon-server` and the WebAssembly runtime as upstream's releases do. The
render crate's GPU tests can crash a graphics driver when they run at once: `cargo test -p horizon-client-render
-- --test-threads=1`.

Before a pull request: `cargo fmt` on the crates you touched, the tests of those crates, Clippy with
`-D warnings` on the launcher (`cd launcher && cargo clippy --release --lib --bins --tests -- -D warnings`), and
the tripwire. Text this fork adds to the launcher is English only and does not go through `tr`/`trf`: upstream
has 86 language files, and a `tr` text must be in all of them (the i18n test checks). The game's own switch texts
go in `crates/horizon-client/assets/horizon/lang/en_us.json`. If you add or change a CLI command, regenerate the
reference: `cd launcher && HORIZON_WRITE_DOCS=1 cargo test --release --bins the_launcher_reference`.

Never run a game or launcher against the player's real data while testing: give it fresh `HORIZON_HOME` and
`HORIZON_LAUNCHER_HOME` folders (see `AGENTS.md`).

## How players update

The launcher's Versions page has a **Horizon Clean** row with **Update**, and Settings has "Install new versions
automatically" (off by default; on: Update runs every time the launcher opens). Update asks GitHub for the newest
commit of `main`, downloads that snapshot, compiles the game, `horizon-ctl`, `horizon-prepare` and
`horizon-server` with the launcher's own Rust (release profile), installs `clean-<commit>`, reuses the prepared
Minecraft files and selects it. **Players' installed launchers do this with their own, older code**: before
changing what a build needs (a program's crate, a variable a `build.rs` wants, the release folder's files), check
that the last few commits' `clean_update.rs` can still build and install `main`. When the running launcher was built from another commit it rebuilds the launcher
too and swaps it in; the next start runs it. Anything merged to `main` reaches players the next time they press
Update, so keep `main` building.

## Native mods (compiling mods for a player)

Native mods are Rust compiled into the game (`docs/native-mods.md`), against the kit: a prebuilt game with every
crate's metadata, which upstream publishes and this fork's launcher builds on the player's computer from the
source of the clean build the instance plays.

```sh
horizon-launcher native-build [FOLDER] --instance NAME --trust-native-code
```

- Without FOLDER it builds the native mods installed and turned on in the instance (`.hmod`). Only build mods
  whose source the player has read and trusts: they run with full access.
- The build installs as `native-<key>` and the instance plays it. It starts from the clean build the instance
  plays, so update Horizon Clean first, then rebuild the mods.
- The first build after an Update makes the kit: about as long as an Update, with Python 3.11+ and CMake. It is kept
  in `native/horizon-clean/kit/` of the launcher's data folder until another commit's replaces it.
- The commit a mod pins is not enforced here. A mod that doesn't compile is left out and named, and the build log
  says why. If it needs something newer, the fork needs a sync with upstream (below), not a patch to the mod.
- A commit must be on this repository's GitHub before a kit or a mod with mixins can be built on it: both fetch the
  source from there.
- Never build Horizon Clean mods against upstream's repository or install an upstream build to make them work.

## Syncing with upstream

Upstream ships several times a day; this fork catches up when the owner asks. A sync is a merge, never a
rebase or a force-push, and it reaches `main` only after it builds and the tests pass.

1. `git remote add upstream https://github.com/horizon-rust/horizon.git` (once), `git fetch upstream main` and
   its `launcher@*` tags.
2. On a new branch from `main`: `git merge upstream/main`. Then, in this order:
   - **Deleted stays deleted:** `git rm` whatever upstream changed in files or crates this fork deleted
     (`crates/horizon-telemetry*`, `-heartbeat`, `-official-servers`, the launcher's `telemetry.rs`,
     `collection.rs`, `partner.rs`, `glass_smp.rs`, `wardrobe*`, `shop*`, the server installers), and take them out of the workspace's members and of
     `tools/layers.json` and `tools/addresses.json`.
   - **New crates and addresses:** read `docs/layers.md`, `crates/horizon-addresses/src/lib.rs` and what
     `crates/horizon-official` registers. A new part that contacts a service by itself is left out or off by
     default, and FORK.md says so.
   - **Code conflicts:** take upstream's side and put this fork's change back on it (the table above says
     where each lives). Upstream moves code between files often: when a conflict's "ours" side is hundreds of
     lines, the code moved, and the fork's lines go to its new home.
   - **Lock files:** take upstream's `Cargo.lock` and `launcher/Cargo.lock`, then let `cargo check` drop the
     deleted crates from them.
   - **The game's English texts:** `crates/horizon-client/assets/horizon/lang/en_us.json` is also this fork's:
     taking upstream's file loses the Exploit Preventer's lines.
   - **Launcher language files:** take upstream's (`git checkout upstream/main -- launcher/lang`), then
     `cd launcher && HORIZON_CLEAN_PRUNE_LANG=1 cargo test --release --lib prune_lang_files -- --ignored`
     removes the strings this fork's launcher no longer has and adds its own to `en.json`; `zh.json` must have them
     too, by hand.
3. Build until `cargo check --workspace --all-targets` and `cd launcher && cargo check --release --all-targets`
   are clean: what still names a deleted module is telemetry upstream added since the last sync; remove the
   use, never restore the module.
4. `python3 tools/check_layers.py` and `python3 tools/check_addresses.py` must pass, and every host the second
   one lists must be one FORK.md's "What still uses the network" covers.
5. Update `CLEAN_VERSION` (`upstream_commit` = the merged upstream commit, `upstream_launcher` = upstream's newest
   `launcher@X.Y.Z` tag reachable from it) and move the `upstream` branch to that commit. When
   `tools/ci/rust-version` changed, update `RUST_SRC` in `launcher/src/rust_toolchain.rs` (a test checks).
6. Run the tripwire, the tests above and `CLEAN_BUILD.sh`, press Update with the previous launcher against the
   branch (`update-clean --branch NAME`), build one native mod, update FORK.md, then open the pull request.
7. Read what is new in the network and settings code by hand: a scan finds hosts, not a new packet a server can
   recognise Horizon by, nor a default that changed.

After a sync, also remove whatever new code names a Horizon host or GitHub address (the tripwire lists it),
and keep `MIXINS_REV` in `launcher/src/native_mods.rs` and the `gpui-fast` revision in `launcher/Cargo.toml` at
ones `YKKULTRA/horizon-mixins` and `YKKULTRA/gpui-fast` have: update those copies first, as part of a sync.

## If you made your own cleaned build

If you cleaned a newer upstream yourself, push it here as a branch (or a pull request from your fork) instead of
passing binaries around, and say which upstream commit it is based on. The owner merges the best of both into
`main`, and then everyone gets it through Update.
