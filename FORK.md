# Horizon Clean

An unofficial fork of [Horizon](https://github.com/horizon-rust/horizon) (Minecraft: Java Edition 26.4.1 rewritten in Rust) with all telemetry removed. Not affiliated with the Horizon project, Mojang or Microsoft. You need your own copy of Java Edition, exactly as with upstream.

There are no prebuilt downloads: everyone compiles it on their own computer (below).

Base: upstream commit `37e6476aa2c6c2b64c5fe401f9d832d089dac463` (2026-12-30, launcher 0.2.165; recorded in `CLEAN_VERSION`). `main` is upstream merged with this fork's changes.

## What is removed

Upstream now builds its game in layers: an engine, a platform, and Horizon's own parts plugged in by the executable players get (`horizon-official`, shipped as `horizon-client`). This fork builds that same executable with two parts left out and their crates deleted:

- The "I'm playing" ping (`POST /v1/live` to upstream's telemetry server once a minute, without asking).
- The official server that upstream adds to your multiplayer list by itself. Servers you added are not touched.

Also deleted, not just switched off:

- The telemetry crate and its ingest server: the consent file, the outbox of performance summaries and crash reports, the uploads.
- The game's hooks that fed them (session timings, crash reports kept for upload, benchmark reports kept for upload). Crash files and benchmark reports you ask for stay local files.
- In the launcher: the data-collection question and settings, the report upload, the `data` command, "N playing now" and the official server's player count, the sponsor banner and card (Sculk), the sidebar promotion and the sponsor prompts.

Upstream's launcher now runs on signed lists it fetches from Horizon's servers: which releases, sources and mods exist, where to download them, and the oldest launcher allowed. This fork asks for none and reads none (`launcher/src/dist.rs`), so nothing is offered, updated or required from there. Also gone or off:

- Self-update and automatic game updates, so an upstream build never silently replaces this one. The Versions page lists what is installed.
- The Horizon SMP button, "N playing now", the official server's player count and the sponsor cards. A server of Horizon's that an upstream install left in your server list is not asked for its status by the launcher.
- Updating installed mods by itself when the launcher opens (upstream: on). Settings has the switch.
- Discord Rich Presence ("Playing Horizon" on your profile) is off by default; turn it on in Horizon Settings › Extras.
- The hardware probe in ordinary play: the game looks at the computer only for a performance capture you start.

Also removed, so nothing contacts Horizon's servers: the mod registry (the launcher's Horizon tab, in-game mod browsing, ratings, mod pages, the registry server), performance-capture Open and Share (their web viewer and upload; saving a capture stays), the Wardrobe and Shop, the Discord button and links to Horizon's website, and the server installers that download Horizon's builds (`packaging/server/Dockerfile` builds a server from this source). A bug report is a file you attach yourself.

Builds use this fork's own copies: [YKKULTRA/horizon-mixins](https://github.com/YKKULTRA/horizon-mixins) for native mods and [YKKULTRA/gpui-fast](https://github.com/YKKULTRA/gpui-fast) for the launcher's window library.

Every game the launcher starts also gets `HORIZON_TELEMETRY_URL=off` and `HORIZON_NO_HEARTBEAT=1`, after per-instance overrides, and a build that isn't this fork's also `HORIZON_COSMETICS=0`. That silences the telemetry, ping and cosmetics of an unmodified upstream build you import; anything else such a build contacts is its own.

`launcher/tests/clean_privacy.rs` fails if a telemetry host, endpoint or crate comes back, or any address of Horizon's servers (their website, or outside test data their GitHub); the build script and Update refuse a built program that names Horizon's website. Upstream's own address check (`python3 tools/check_addresses.py`) lists every built-in outside address; none is an address of Horizon's servers.

## Cosmetics (local only)

Horizon Clean never contacts Horizon's cosmetics service. Cosmetics are on, from a folder you fill yourself:

- Your own player wears the item files in `cosmetics/` in the game folder (or the folder `HORIZON_COSMETICS_LOCAL` names): the first file of each slot, by file name, whose name is its item's `id`. The emote wheel offers that folder's emotes. The item format is upstream's (docs/cosmetics.md).
- No other player's cosmetics, emotes or Horizon mark are drawn, and nothing is asked about anyone.
- The launcher has no Wardrobe or Shop.

Upstream's own items are not included or downloaded. `HORIZON_COSMETICS=0` turns cosmetics off for a run.

## Exploit Preventer (on by default)

A switch on the Horizon Settings page (`exploitPreventer` in `horizon-extras.txt`). With it on, a server learns what an unmodified vanilla client would tell it, and nothing else:

- **Sign translation exploit** (MC-265322, the fix NikOverflow's [ExploitPreventer](https://github.com/NikOverflow/ExploitPreventer) makes for the Java game). A server can put translation keys and key binds on a sign or an item's name, then read back what the client resolved through the sign editor or the anvil's rename box. Those lines now resolve only from vanilla's own strings and your resource packs': Horizon's and mods' strings come back as their keys, as from a vanilla client. A `keybind` component names vanilla's default key for a vanilla key mapping (never your own binding), and anything else comes back as its name.
- **Brand:** upstream's client now says `vanilla` first and answers `horizon` to any server that says `horizon` itself, so any server can still ask. With the switch on the client never answers `horizon`, and a world it shares over LAN says `vanilla` too.
- **Horizon's own packets:** upstream's client also answers a set of `horizon:` plugin messages from any server, whatever its brand: one returns the exact build, another the mods' message list, another hashes of cached chunks. With the switch on they are dropped unread and none is sent, as a vanilla client does with a channel it doesn't know. Your own single-player world and splitscreen are not affected.
- **Local requests through resource packs:** a remote server's resource pack (and every redirect, and any DNS name) may not connect to this computer or its local network: loopback, private and link-local ranges, IPv6 unique-local, 100.64.0.0/10 (Tailscale and carrier NAT). The check is in the resolver, and the download connects only to the addresses that check passed, so nothing connects before it and a second DNS answer can't swap in a local one. A server counts as on your own computer or network (and may then use local URLs) only by the address the game's connection actually reached, never by looking its name up again: otherwise a DNS name answering a public address to the game and a local one to the check (DNS rebinding), or an SRV record sending the game elsewhere than the name's own address, would lift the limit.
- **Fingerprinting through the pack cache:** each account downloads server packs into its own `downloads/<account UUID>/`, so a server can't recognise you across accounts by what is already cached.

With the switch on, Horizon-only features that look at the brand don't see a Horizon client: a Horizon server or LAN host treats you as vanilla (none of its protocol extensions, no native-mod messages, no quiet commands from it), and a host with "Horizon clients only" turns you away. A world with mods that both sides need can't be joined by a friend while either of you has it on. Turn the switch off for those.

Not covered yet, so a server can still tell Horizon from vanilla in these ways:

- Behaviour that differs from vanilla anywhere else (timing, packet order, physics edge cases). Horizon aims at vanilla parity, but parity is not proven against an anticheat.
- Plugin channels a mod registers on purpose (as with the Java mod, these are left alone).
- Saved worlds record `horizon` among their server brands in `level.dat`.

## Also fixed here

- A resource pack with model or texture files whose names are not valid identifiers (capitals, spaces) no longer fails every item model: those files are skipped with a warning, as vanilla does.
- In a world you host, players watching a fishing bobber are told when its bite ends or what it hooked is gone, as vanilla's server tells them. Upstream's host only sends the start, so their bobber kept biting.

## Shaders

As upstream's: one shader pack runs at a time, and none is on by default, which is the fastest and clearest view for PvP.

- **Iris and OptiFine packs** (GLSL) load from the launcher's Modrinth tab or a file. Most effects work; some features a pack keeps for Iris itself stay off. For screenshots, start with one of these.
- **Horizon's own packs** (`.hshader`, WGSL) load from a file. Clear View, a light colour grade, is built in and off until picked.

The `K` key turns the last pack on and off in game.

## What still uses the network

Only what you use: Microsoft/Xbox sign-in, Mojang assets and Java downloads, multiplayer (the launcher's server list asks the servers you listed for their player counts when it opens, as the game's does), skins, Modrinth and its CDN when you browse mods and, for mods, packs and shaders installed from it, for their icons and available updates when Home shows them, a mod loader's own site when you install that loader, Play with Friends (Cloudflare's and Google's public STUN servers, which see the host's address, and optional Tailscale), Update and native-mod builds (GitHub: this repository, YKKULTRA/horizon-mixins and YKKULTRA/gpui-fast, plus crates.io and static.rust-lang.org for Rust), and log sharing to mclo.gs when you click it. Nothing contacts Horizon's servers, their website or their GitHub. Java mods and other programs you run have their own network behaviour; this fork is not a firewall.

## Updating (from source)

The launcher's **Versions** page has a **Horizon Clean** row with an **Update** button. Nothing checks or updates by itself; only that button (or `horizon-launcher update-clean`) does this:

1. Asks GitHub for the newest commit of this repository's `main`.
2. Downloads that commit's source snapshot and compiles the game, `horizon-ctl`, `horizon-prepare` and `horizon-server` with the launcher's own Rust (the one native mods build with), in the release profile, at low priority, and the runtime WebAssembly mods need. The first build takes a while; later ones recompile only what changed.
3. Installs it as its own version, `clean-<commit>`, reuses the Minecraft files another installed version already prepared, and selects it. Instances that played a clean build move to it; the one before stays for going back, older ones are removed.
4. When the launcher itself was built from another commit, compiles the launcher from the same snapshot and puts it in place of the running one; start the launcher again to use it.

`horizon-launcher update-clean --branch NAME` builds another branch, to try a change before it is merged.

"Install new versions automatically" (Versions and Settings, off by default): when on, this runs every time the launcher opens. It switches versions only when it built a new one, so going back to an older build lasts.

Version labels say what you run: the launcher shows `<upstream launcher it is based on>-clean+<commit>` (for example `0.2.165-clean+abc1234`), Update's games are `clean-<12-digit commit>`, a packaged build is `clean-<7-digit commit>`. Agents and contributors: read [FORK-AGENTS.md](FORK-AGENTS.md).

`horizon-server update` finds no release: this repository publishes none.

### Native mods

Native mods are Rust compiled into the game. Upstream's launcher downloads a prebuilt game to compile them against; this one makes its own, the kit, from the source of the clean build the instance plays. The first native-mod build after an Update therefore compiles the game once more, which takes about as long as an Update; after that only the mods compile. It needs Python 3.11 or newer and CMake besides what Update needs.

A mod made for another commit is tried: if it doesn't compile, it is left out by name and the others are built. Mods made for a newer upstream than this fork's base may not compile until this fork catches up. Upstream's `.hnmod` files no longer load anywhere; mods are `.hmod` now. `cargo horizon-mod` can't fetch an SDK for this fork: build a mod's folder with `horizon-launcher native-build FOLDER`.

The computer needs a C compiler and the ALSA and udev headers (see Build). Settings › Storage counts and clears the build folders.

Two of upstream's drawing limits for mods are higher here: a frame blurs 64 regions (`DrawContext::blur_region`; upstream 4), and a view takes 65,536 world quads and as many lines (`WorldDrawContext`; upstream 4,096 each). A mod reads the second from `usage()`.

Horizon Clean's own texts in the launcher (the Update row and its messages) are in English only: upstream's launcher now has 86 languages.

## Build (Linux x86-64)

You need Rust stable (1.95 or newer), Python 3.11+, CMake, a JDK 25 or newer (for preparing the game's files from your Minecraft), a C compiler, and the ALSA and udev headers (`cmake libasound2-dev libudev-dev` on Debian/Ubuntu, `cmake alsa-lib systemd-libs` on Arch). With rustup, the build also adds the exact Rust in `tools/ci/rust-version` for the WebAssembly runtime; without it, WebAssembly mods don't load in that build.

```sh
git clone https://github.com/YKKULTRA/horizon-clean
cd horizon-clean
bash CLEAN_BUILD.sh      # privacy tests, launcher tests, then the launcher and game builds
bash PACKAGE_CLEAN.sh    # a portable folder in ../dist/horizon-clean
../dist/horizon-clean/run-clean
```

`CLEAN_BUILD.sh` writes its log to `../build-state/`; its tests use a folder in `/tmp`, removed at the end. Set `CARGO_BUILD_JOBS` to change how many jobs Cargo uses (default 8). Set `HORIZON_BUILD_WAIT_CMD` to a command that prints something while the build should wait (for example while a game is running); the build checks it every 30 seconds.

`run-clean` keeps accounts, settings, saves and prepared files in its own `userdata/` folder. It imports nothing from other launchers and installs no menu entry or service.

### Microsoft sign-in

`CLEAN_BUILD.sh` builds the launcher with Horizon's own Microsoft app ID unless `HORIZON_MSA_CLIENT_ID` names another. The default is stored as base64 and decoded at build time; this is encoding, not encryption, does not hide the ID in Git history, binaries or sign-in requests, and does not alter permission to use the registration. Upstream's `docs/forking.md` now says that ID is for Horizon's own builds only: forks should register their own Azure app and get Mojang's approval for it, and upstream may rotate or revoke its ID, which would stop sign-in in builds that use it. Set `HORIZON_MSA_CLIENT_ID` to an app of your own to be independent of that.

## Verification

On Linux x86-64 with this source (the merge of upstream `37e6476aa2`):

- Clippy with warnings denied passes on every crate and target of both workspaces; upstream's layer and address checks pass (55 built-in hosts, none of Horizon's servers).
- Launcher: about 2,400 tests pass, among them the tripwires in `launcher/tests/clean_privacy.rs`. One download test measures time and can fail on a busy computer.
- Game: about 19,000 tests pass over the workspace. Not passing: four GPU tests of the render crate, in code this fork does not change, on the driver they ran on (two of frame generation just outside their tolerance, two that need a feature an adapter lacks). Run at once, that crate's GPU tests crashed the driver; one at a time they finish.
- `CLEAN_BUILD.sh` passes end to end, and no built program names Horizon's website.
- **Update**, in an empty folder: it got Rust, built the game, the WebAssembly runtime and the launcher from a branch of this repository, put the new launcher in place and selected the version (13 minutes on a busy 24-core computer). The previous launcher's build command also resolves against this source.
- **Native mods**, by the launcher alone: it built the kit, then four of upstream's test mods, some of which change private game functions, and the game ran them in a new world. With the kit made, a rebuild took a second. A mod that does not compile was left out and the others built.
- The packaged game prepared Minecraft 26.4.1's files, opened its first screen, and created and played a new world.
- **Connections, recorded while running:** the launcher's Home, Versions, Settings and Servers pages contacted nobody, its Mods page only Modrinth; the game contacted nobody on its title screen and only `discovery.minecraftservices.com` and `api.minecraftservices.com` in a world.

Not exercised: Microsoft sign-in, joining a server, sharing a world, shader packs, long play.

This is not a full security audit.

## Upstream

Syncing with upstream happens by hand, when the owner asks: upstream's `main` is merged into a branch, this fork's changes are kept, the checks above run again, and only then does it reach `main` ([FORK-AGENTS.md](FORK-AGENTS.md) has the steps).

## License

GNU LGPL, version 3 or later, like upstream since 15 November 2026. See [LICENSE](LICENSE) and `LICENSES/`; code from before that change was released under MIT, whose notice is kept there. This fork's own changes are under the same licence.
