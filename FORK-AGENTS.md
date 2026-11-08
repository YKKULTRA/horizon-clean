# Horizon Clean: notes for agents (and people) working on this fork

This repository is **YKKULTRA/horizon-clean**, a fork of [horizon-rust/horizon](https://github.com/horizon-rust/horizon)
(Minecraft: Java Edition 26.3 rewritten in Rust). It is owned by YKKULTRA (Yağız); friends contribute through
branches and pull requests. Read this file before the upstream guides (`AGENTS.md`, `CONTRIBUTING.md`): where they
disagree, this file wins. [FORK.md](FORK.md) is the public description of what the fork changes.

## Rules

1. **No telemetry, ever.** No pings, uploads, player counts, crash uploads, sponsor or "official server"
   promotion. The code is gone, not switched off. `launcher/tests/clean_privacy.rs` scans every source for
   telemetry hosts, endpoints and crates and fails if one comes back. Never weaken that test to make a merge pass.
2. **The Exploit Preventer stays on by default** (`crates/horizon-client-core/src/exploit_guard.rs`, the
   `exploitPreventer` switch in `horizon-extras.txt`). Servers must see a vanilla client: brand `vanilla`, sign and
   anvil text resolved only from vanilla's and the resource packs' strings, no server resource pack reaching local
   addresses, a pack cache per account.
3. **No prebuilt downloads.** Do not create GitHub releases, upload binaries or turn on GitHub Actions for this
   repository. Everyone compiles: the launcher's Update builds the game (and the launcher) from this repository's
   `main`. Sharing a build privately with a friend is the owner's call, never automatic.
4. **Never commit** Mojang's files (jars, assets, prepared resources, `.local/`), account files, tokens or
   anyone's personal paths. `CLEAN_FORK.md` is the owner's private note file and is never committed.
5. **Branches:** `main` is what players build. `upstream` is the upstream commit this fork is based on
   (also in `CLEAN_VERSION`). Work on your own branch and open a pull request to `main`; do not push to `main`
   directly or force-push it unless the owner says so.

## What this fork adds or removes, and where

| What | Where |
|---|---|
| Telemetry removed (game heartbeat, outbox, uploads, launcher consent and `data` command, player counts, official server insertion, the telemetry crates) | git history: `git log upstream..main`; hardware probes kept for local benchmark reports in `crates/horizon-hardware` |
| Ads removed (sponsor banner/card, sidebar promotion) | launcher |
| Exploit Preventer | `crates/horizon-client-core/src/exploit_guard.rs`, `component.rs` (`to_text_guarded`), `lang.rs` (`get_vanilla`), `crates/horizon-client-render/src/signs.rs`, `crates/horizon-client/src/stations.rs`, `crates/horizon-client/src/server_packs/download.rs` |
| Update from source (game + launcher), Settings auto-update switch | `launcher/src/clean_update.rs`, Versions page row and Settings in `launcher/src/main.rs`, `horizon-launcher update-clean` |
| Releases, links, native-mod sources and `horizon-server update` point at this repository | `launcher/src/backend.rs` (`REPO`), `launcher/src/native_mods.rs`, `crates/horizon-server/src/update.rs` |
| Version labels | `CLEAN_VERSION`; the launcher reads `<upstream launcher>-clean+<commit>`; Update installs games as `clean-<12 hex commit>`, the portable package as `clean-<7 hex>` |

## Build and test (Linux x86-64)

Needs Rust stable, Python 3.10+, JDK 25, a C compiler, the ALSA and udev headers, and for the launcher
`libxkbcommon-x11 wayland libx11/libxcb fontconfig vulkan-icd-loader alsa-lib` (Debian names: `libxkbcommon-x11-dev
libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan-dev libasound2-dev`).

```sh
bash CLEAN_BUILD.sh                      # privacy tests, launcher tests and lints, the game build
bash PACKAGE_CLEAN.sh                    # a portable folder in ../dist/horizon-clean, run ./run-clean there
cd launcher && cargo test --release --test clean_privacy   # the telemetry tripwire alone
cargo test -p horizon-client-core        # Exploit Preventer translation/keybind rules
```

Before a pull request: `cargo fmt` on the crates you touched, the tests of those crates, Clippy with
`-D warnings` on the launcher (`cd launcher && cargo clippy --release --lib --bins --tests -- -D warnings`), and
the tripwire. If you add a launcher string that goes through `tr`/`trf`, add it to all ten files in
`launcher/lang/` (the i18n test checks). If you add or change a CLI command, regenerate the reference:
`cd launcher && HORIZON_WRITE_DOCS=1 cargo test --release --bins the_launcher_reference`.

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

Upstream ships several times a day; this fork catches up when the owner asks.

1. `git remote add upstream https://github.com/horizon-rust/horizon.git` (once), `git fetch upstream`.
2. On a new branch from `main`: `git merge upstream/main`. Resolve conflicts keeping this fork's changes: deleted
   telemetry files stay deleted (`git rm`), the Exploit Preventer and the updater stay, launcher strings stay in
   all ten languages.
3. Update `CLEAN_VERSION` (`upstream_commit` = the merged upstream commit, `upstream_launcher` = upstream's newest
   `launcher@X.Y.Z` tag reachable from it) and move the `upstream` branch to that commit.
4. Run the tripwire and the tests above, build with `CLEAN_BUILD.sh`, then open the pull request.

## If you made your own cleaned build

If you cleaned a newer upstream yourself, push it here as a branch (or a pull request from your fork) instead of
passing binaries around, and say which upstream commit it is based on. The owner merges the best of both into
`main`, and then everyone gets it through Update.
