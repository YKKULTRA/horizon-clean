# Horizon Clean: notes for agents (and people) working on this fork

This repository is **YKKULTRA/horizon-clean**, a fork of [horizon-rust/horizon](https://github.com/horizon-rust/horizon)
(Minecraft: Java Edition 26.3 rewritten in Rust). It is owned by YKKULTRA (Yağız); friends contribute through
branches and pull requests. Read this file before the upstream guides (`AGENTS.md`, `CONTRIBUTING.md`): where they
disagree, this file wins. [FORK.md](FORK.md) is the public description of what the fork changes.

## Rules

1. **Never contact Horizon's servers, in any form.** No telemetry, pings, uploads, player counts, crash
   uploads, sponsor or "official server" promotion, and no request to any Horizon host: their website and its
   services (`*.playhorizon.dev`: cosmetics, perf viewer and upload, mod ratings and pages, docs, shop) and
   their GitHub (`github.com/horizon-rust`, `horizon-rust.github.io`: the mod registry, releases, build tools).
   Builds come from this repository and `YKKULTRA/horizon-mixins`. The code is gone or has no address, not
   switched off. `launcher/tests/clean_privacy.rs` scans every source, translation, build script and package
   file and fails if a Horizon website host, a Horizon GitHub address (outside test data), a telemetry
   endpoint or crate comes back; `CLEAN_BUILD.sh` and Update refuse a built program that names Horizon's
   website. A merge that brings one back, as a new feature or by turning an old one on again, is resolved by
   removing it. Never weaken those checks to make a merge pass.
2. **The Exploit Preventer stays on by default** (`crates/horizon-client-core/src/exploit_guard.rs`, the
   `exploitPreventer` switch in `horizon-extras.txt`). Servers must see a vanilla client: brand `vanilla` (no
   `horizon` answer to a server that says `horizon`), sign and anvil text resolved only from vanilla's and the
   resource packs' strings, no server resource pack reaching local addresses, a pack cache per account.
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
| Cosmetics without Horizon's service: the own model wears a local folder's item files (`cosmetics/` in the game folder); no other player's cosmetics, emotes or Horizon mark; no Wardrobe or Shop | `crates/horizon-client/src/game/cosmetics.rs` (`folder`, `Seat::others`, `Seat::frame`), `cosmetics/settings.rs` (`SHOWN`), `cosmetics/emotes.rs`, `crates/horizon-cosmetics/src/lib.rs`, `launcher/src/wardrobe_page.rs` (`wardrobe_shown`), `wardrobe.rs` (`Service::live`), `shop.rs` |
| No Horizon mod registry: no Horizon tab, in-game browsing, ratings, pages or report links; only a local test index (`HORIZON_MOD_INDEX`); the registry server and `cargo horizon-mod registry` deleted | `launcher/src/browser.rs` (`sources`), `browser/horizon.rs` (`location`), `mods_page.rs` (`SOURCES`, `source_for`), `crates/horizon-client/src/mod_registry.rs` (`location`) |
| Builds and fetches name our repositories: native mods install `YKKULTRA/horizon-mixins`; the mod template, installers and tools name `YKKULTRA/horizon-clean` | `launcher/src/native_mods.rs` (`MIXINS_REPO`, `MIXINS_GIT`), `crates/cargo-horizon-mod/template/native/api.toml`, `packaging/server/` |
| No perf-capture Open/Share, Discord button or Horizon website links | `crates/horizon-perf-share/src/lib.rs`, `crates/horizon-official/src/lib.rs`, `crates/horizon-addresses/src/lib.rs`, `launcher/links.json` |
| Discord presence off by default | `crates/horizon-discord/src/lib.rs` (`DEFAULT_ON`) |
| Upstream's GitHub mirror never asked; mods' auto-update off by default | `launcher/src/github.rs` (`mirror_base`), `launcher/src/backend.rs` (`auto_updates_mods`) |
| Exploit Preventer | `crates/horizon-client-core/src/exploit_guard.rs`, `component.rs` (`to_text_guarded`), `lang.rs` (`get_vanilla`), `crates/horizon-client-render/src/signs.rs`, `extras.rs` and `options_ui_pages.rs` (the switch), `crates/horizon-client/src/stations.rs` (`rename_box_name`), `net.rs` (brand answer, `peer_ip`), `server_packs/download.rs`, `game/server_packs.rs`, `lan/conn.rs` |
| Update from source (game + launcher), the auto-update switch | `launcher/src/clean_update.rs`; the row and switch in `launcher/src/main.rs` (classic look, Settings) and `glass_versions.rs`, `glass_settings.rs` (the default look); `horizon-launcher update-clean` |
| Releases, links, native-mod sources and `horizon-server update` point at this repository; native mods build only on this fork's commits | `launcher/src/backend.rs` (`REPO`), `launcher/src/native_mods.rs` (`clean_source`, `on_base`), `crates/horizon-server/src/update.rs` |
| Version labels | `CLEAN_VERSION`; the launcher reads `<upstream launcher>-clean+<commit>`; Update installs games as `clean-<12 hex commit>`, the portable package as `clean-<7 hex>` |
| Resource packs: files whose names are no identifier are skipped | `crates/horizon-client-render/src/model_library.rs`, `atlas_sources.rs` |

## Build and test (Linux x86-64)

Needs Rust stable, Python 3.10+, JDK 25, a C compiler, the ALSA and udev headers, and for the launcher
`libxkbcommon-x11 wayland libx11/libxcb fontconfig vulkan-icd-loader alsa-lib` (Debian names: `libxkbcommon-x11-dev
libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan-dev libasound2-dev`).

```sh
bash CLEAN_BUILD.sh                      # privacy tests, launcher tests and lints, the game build
bash PACKAGE_CLEAN.sh                    # a portable folder in ../dist/horizon-clean, run ./run-clean there
cd launcher && cargo test --release --test clean_privacy   # the no-Horizon tripwires alone
cargo test -p horizon-client-core        # Exploit Preventer translation/keybind rules
python3 tools/check_addresses.py         # upstream's list of every built-in outside address
```

The game players get is `horizon-official` (installed as `horizon-client`), `horizon-ctl` is in
`horizon-client-lib`: `CLEAN_BUILD.sh` and Update build them as upstream's releases do.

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
Minecraft files and selects it. When the running launcher was built from another commit it rebuilds the launcher
too and swaps it in; the next start runs it. Anything merged to `main` reaches players the next time they press
Update, so keep `main` building.

## Native mods (compiling mods for a player)

Native mods are mixin bundles compiled into the game (`docs/native-mods.md`). In this fork the launcher compiles
them on **this repository's** source, at the commit of the clean build the instance plays:

```sh
horizon-launcher native-build [FOLDER] --instance NAME --trust-native-code [--profile release] [--allow-version-mismatch]
```

- Without FOLDER it builds the native mods installed and turned on in the instance (`.hnmod` files in the
  instance's `horizon-native-mods/`). FOLDER may be a mod's bundle (`horizon-mixin.toml`), an unpacked `.hnmod`,
  or a folder of them. Only build mods whose source the player has read and trusts: they run with full access.
- The build installs as `native-<revision>-<key>` and the instance plays it. It starts from the clean build the
  instance plays (`clean-<commit>`), so update Horizon Clean first, then rebuild the mods.
- A mod that pins an upstream Nightly commit (`horizon` in its `horizon-native.json`) names a commit this
  fork may not have yet. Prefer mods that name a hook points version (`"hooks": N`): they build on any Horizon
  whose `NATIVE_HOOKS_API` (`crates/horizon-client/src/game/native_hooks.rs`) is at least N. Otherwise try
  `--allow-version-mismatch`; if it still doesn't apply, the fork needs a sync with upstream (below), not a patch
  to the mod.
- Never build Horizon Clean mods against upstream's repository or install an upstream build to make them work.

## Syncing with upstream

Upstream ships several times a day; this fork catches up when the owner asks. A sync is a merge, never a
rebase or a force-push, and it reaches `main` only after it builds and the tests pass.

1. `git remote add upstream https://github.com/horizon-rust/horizon.git` (once), `git fetch upstream main` and
   its `launcher@*` tags.
2. On a new branch from `main`: `git merge upstream/main`. Then, in this order:
   - **Deleted stays deleted:** `git rm` whatever upstream changed in files or crates this fork deleted
     (`crates/horizon-telemetry*`, `-heartbeat`, `-official-servers`, the launcher's `telemetry.rs`,
     `collection.rs`, `partner.rs`), and take them out of the workspace's members and of
     `tools/layers.json` and `tools/addresses.json`.
   - **New crates and addresses:** read `docs/layers.md`, `crates/horizon-addresses/src/lib.rs` and what
     `crates/horizon-official` registers. A new part that contacts a service by itself is left out or off by
     default, and FORK.md says so.
   - **Code conflicts:** take upstream's side and put this fork's change back on it (the table above says
     where each lives). Upstream moves code between files often: when a conflict's "ours" side is hundreds of
     lines, the code moved, and the fork's lines go to its new home.
   - **Lock files:** take upstream's `Cargo.lock` and `launcher/Cargo.lock`, then let `cargo check` drop the
     deleted crates from them.
   - **Launcher language files:** take upstream's (`git checkout upstream/main -- launcher/lang`), then
     `cd launcher && HORIZON_CLEAN_PRUNE_LANG=1 cargo test --release --lib prune_lang_files -- --ignored`
     removes the strings this fork's launcher no longer has.
3. Build until `cargo check --workspace --all-targets` and `cd launcher && cargo check --release --all-targets`
   are clean: what still names a deleted module is telemetry upstream added since the last sync; remove the
   use, never restore the module.
4. `python3 tools/check_layers.py` and `python3 tools/check_addresses.py` must pass, and every host the second
   one lists must be one FORK.md's "What still uses the network" covers.
5. Update `CLEAN_VERSION` (`upstream_commit` = the merged upstream commit, `upstream_launcher` = upstream's newest
   `launcher@X.Y.Z` tag reachable from it) and move the `upstream` branch to that commit.
6. Run the tripwire, the tests above and `CLEAN_BUILD.sh`, update FORK.md, then open the pull request.

After a sync, also remove whatever new code names a Horizon host or GitHub address (the tripwire lists it),
and keep `MIXINS_REV` in `launcher/src/native_mods.rs` at a revision `YKKULTRA/horizon-mixins` has: update that
repository from upstream's horizon-mixins first, only when the owner asks.

## If you made your own cleaned build

If you cleaned a newer upstream yourself, push it here as a branch (or a pull request from your fork) instead of
passing binaries around, and say which upstream commit it is based on. The owner merges the best of both into
`main`, and then everyone gets it through Update.
