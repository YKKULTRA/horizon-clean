# Horizon Clean

An unofficial fork of [Horizon](https://github.com/horizon-rust/horizon) (Minecraft: Java Edition 26.3 rewritten in Rust) with all telemetry removed. Not affiliated with the Horizon project, Mojang or Microsoft. You need your own copy of Java Edition, exactly as with upstream.

There are no prebuilt downloads: everyone compiles it on their own computer (below).

Base: upstream commit `441f49d57e344bd56b90fd4af5c4e443ff3937c9` (2026-11-13, launcher 0.2.63; recorded in `CLEAN_VERSION`). `main` is upstream merged with this fork's changes.

## What is removed

Upstream now builds its game in layers: an engine, a platform, and Horizon's own parts plugged in by the executable players get (`horizon-official`, shipped as `horizon-client`). This fork builds that same executable with two parts left out and their crates deleted:

- The "I'm playing" ping (`POST /v1/live` to upstream's telemetry server once a minute, without asking).
- The official server that upstream adds to your multiplayer list by itself. Servers you added are not touched.

Also deleted, not just switched off:

- The telemetry crate and its ingest server: the consent file, the outbox of performance summaries and crash reports, the uploads.
- The game's hooks that fed them (session timings, crash reports kept for upload, benchmark reports kept for upload). Crash files and benchmark reports you ask for stay local files.
- In the launcher: the data-collection question and settings, the report upload, the `data` command, "N playing now" and the official server's player count, the sponsor banner and card (Sculk), the sidebar promotion and the sponsor prompts.

Turned off:

- **Upstream's GitHub mirror** (on playhorizon.dev), which upstream's launcher falls back to when GitHub rate-limits it. Never asked here; `HORIZON_GITHUB_MIRROR` names one of your own.
- Polling the release list at startup and every so often, and fetching `links.json` from the internet.
- Updating installed mods by itself when the launcher opens (upstream: on). Settings has the switch.
- Self-update and automatic game updates from releases, so an upstream build never silently replaces this one.
- Discord Rich Presence ("Playing Horizon" on your profile) is off by default; turn it on in Horizon Settings › Extras.

Every game the launcher starts also gets `HORIZON_TELEMETRY_URL=off` and `HORIZON_NO_HEARTBEAT=1`, after per-instance overrides, so even an unmodified upstream build you import stays silent.

`launcher/tests/clean_privacy.rs` fails if a telemetry host, endpoint or crate comes back, or the cosmetics check-ins below do. Upstream's own address check (`python3 tools/check_addresses.py`) lists every built-in outside address; none is a telemetry, sponsor or official-server address.

## Cosmetics (on, without the check-ins)

Upstream's cosmetics (hats, back items, shirts, shoulder pets, name tag styles, emotes, companions, trails, auras; the launcher's Wardrobe and Shop) are on, as upstream ships them, with what reports you to upstream taken out:

- **No "Show me as a Horizon player".** Upstream signs your account in to its cosmetics service at start and then every hour to say you play Horizon, and the service answers anyone who asks about your UUID for 3 hours. That call, its switch and its hourly timer are deleted. Other players don't see Horizon's logo by your name.
- **No ownership sign-in.** Upstream signs in once per game start to learn whether your account bought a cosmetic, only to decide whether to show other players' cosmetics. Here they show for everyone until you change *Other players' cosmetics*, so the game never signs in for that.
- **No emote broadcast.** Upstream tells the service each emote you play (it refuses those without the check-in above). Your emotes play on your screen; other players' emotes still show.
- **No shop polling.** Upstream's launcher asks the service every half hour whether its founder-set window is open, to decide whether to show the Wardrobe. Here the Wardrobe shows whenever cosmetics are on, and the service is asked only when you open the Wardrobe or the Shop.

What still goes to upstream's cosmetics service (`cosmetics.playhorizon.dev`), with no sign-in unless you act: the UUIDs of the players the game draws (yours included, in third person or the inventory) to learn what they wear, and which of the Horizon players in view play an emote. The service sees your IP address and those UUIDs. A sign-in (through Mojang, as joining a server does) happens only when you open the emote wheel, change *My cosmetics*, or open the Wardrobe or the Shop. `HORIZON_COSMETICS=0` turns cosmetics off for a run, with no request at all; *Other players' cosmetics: Hidden* stops the requests about others.

You wear what your account owns; items you haven't bought aren't unlocked.

## Exploit Preventer (on by default)

A switch on the Horizon Settings page (`exploitPreventer` in `horizon-extras.txt`). With it on, a server learns what an unmodified vanilla client would tell it, and nothing else:

- **Sign translation exploit** (MC-265322, the fix NikOverflow's [ExploitPreventer](https://github.com/NikOverflow/ExploitPreventer) makes for the Java game). A server can put translation keys and key binds on a sign or an item's name, then read back what the client resolved through the sign editor or the anvil's rename box. Those lines now resolve only from vanilla's own strings and your resource packs': Horizon's and mods' strings come back as their keys, as from a vanilla client. A `keybind` component names vanilla's default key for a vanilla key mapping (never your own binding), and anything else comes back as its name.
- **Brand:** upstream's client now says `vanilla` first and answers `horizon` to any server that says `horizon` itself, so any server can still ask. With the switch on the client never answers `horizon`, and a LAN world it hosts says `vanilla` too.
- **Local requests through resource packs:** a remote server's resource pack (and every redirect, and any DNS name) may not connect to this computer or its local network: loopback, private and link-local ranges, IPv6 unique-local, 100.64.0.0/10 (Tailscale and carrier NAT). The check is in the resolver, and the download connects only to the addresses that check passed, so nothing connects before it and a second DNS answer can't swap in a local one. A server counts as on your own computer or network (and may then use local URLs) only by the address the game's connection actually reached, never by looking its name up again: otherwise a DNS name answering a public address to the game and a local one to the check (DNS rebinding), or an SRV record sending the game elsewhere than the name's own address, would lift the limit.
- **Fingerprinting through the pack cache:** each account downloads server packs into its own `downloads/<account UUID>/`, so a server can't recognise you across accounts by what is already cached.

With the switch on, Horizon-only features that look at the brand don't see a Horizon client: a Horizon server or LAN host treats you as vanilla (none of its protocol extensions, no native-mod messages, no quiet commands from it), and a host with "Horizon clients only" turns you away. Turn the switch off for those.

Not covered yet, so a server can still tell Horizon from vanilla in these ways:

- Configuration's known packs: Horizon answers that it knows none and asks for every registry entry in full; vanilla says it knows `minecraft:core`.
- Behaviour that differs from vanilla anywhere else (timing, packet order, physics edge cases). Horizon aims at vanilla parity, but parity is not proven against an anticheat.
- Plugin channels a mod registers on purpose (as with the Java mod, these are left alone).
- Saved worlds record `horizon` among their server brands in `level.dat`.

## Also fixed here

- A resource pack with model or texture files whose names are not valid identifiers (capitals, spaces) no longer fails every item model: those files are skipped with a warning, as vanilla does.

## What still uses the network

Only what you use, plus cosmetics (above): Microsoft/Xbox sign-in, Mojang assets and Java downloads, multiplayer (the launcher's server list asks the servers you listed for their player counts when it opens, as the game's does), skins, mod registries and their CDNs (the mod browser reads upstream's mod index on GitHub and playhorizon.dev when you open it), Play with Friends (public STUN servers and optional Tailscale), Update (GitHub, this repository), log sharing to mclo.gs and performance-capture sharing to playhorizon.dev when you click them. Java mods and other programs you run have their own network behaviour; this fork is not a firewall.

## Updating (from source)

The launcher's **Versions** page has a **Horizon Clean** row with an **Update** button. Nothing checks or updates by itself; only that button (or `horizon-launcher update-clean`) does this:

1. Asks GitHub for the newest commit of this repository's `main`.
2. Downloads that commit's source snapshot and compiles the game, `horizon-ctl`, `horizon-prepare` and `horizon-server` with the launcher's own Rust (the one native mods build with), in the release profile, at low priority. The first build takes a while; later ones recompile only what changed.
3. Installs it as its own version, `clean-<commit>`, reuses the Minecraft files another installed version already prepared, and selects it. Instances that played a clean build move to it; the one before stays for going back, older ones are removed.
4. When the launcher itself was built from another commit, compiles the launcher from the same snapshot and puts it in place of the running one; start the launcher again to use it.

"Install new versions automatically" (Versions and Settings, off by default): when on, this runs every time the launcher opens.

Version labels say what you run: the launcher shows `<upstream launcher it is based on>-clean+<commit>` (for example `0.2.63-clean+abc1234`), Update's games are `clean-<12-digit commit>`, a packaged build is `clean-<7-digit commit>`. Agents and contributors: read [FORK-AGENTS.md](FORK-AGENTS.md).

The launcher's release list, `horizon-server update` and native mods' source all point at this repository, which publishes no release: nothing installs upstream's builds unless you import one yourself.

The computer still needs a C compiler and the ALSA and udev headers (see Build). Native mods build on this repository's code too, on the clean build an instance plays; mods made for a newer upstream than this fork's base may not apply until this fork catches up.

Horizon Clean's own texts in the launcher (the Update row and its messages) are in English only: upstream's launcher now has 86 languages.

## Build (Linux x86-64)

You need Rust stable (1.95 or newer), Python 3.10+, JDK 25 (for preparing the game's files from your Minecraft), a C compiler, and the ALSA and udev headers (`libasound2-dev libudev-dev` on Debian/Ubuntu, `alsa-lib systemd-libs` on Arch).

```sh
git clone https://github.com/YKKULTRA/horizon-clean
cd horizon-clean
bash CLEAN_BUILD.sh      # privacy tests, launcher tests, then the launcher and game builds
bash PACKAGE_CLEAN.sh    # a portable folder in ../dist/horizon-clean
../dist/horizon-clean/run-clean
```

`CLEAN_BUILD.sh` writes its log to `../build-state/`. Set `CARGO_BUILD_JOBS` to change how many jobs Cargo uses (default 8). Set `HORIZON_BUILD_WAIT_CMD` to a command that prints something while the build should wait (for example while a game is running); the build checks it every 30 seconds.

`run-clean` keeps accounts, settings, saves and prepared files in its own `userdata/` folder. It imports nothing from other launchers and installs no menu entry or service.

### Microsoft sign-in

`CLEAN_BUILD.sh` builds the launcher with Horizon's own Microsoft app ID unless `HORIZON_MSA_CLIENT_ID` names another. The default is stored as base64 and decoded at build time; this is encoding, not encryption, does not hide the ID in Git history, binaries or sign-in requests, and does not alter permission to use the registration. Upstream's `docs/forking.md` now says that ID is for Horizon's own builds only: forks should register their own Azure app and get Mojang's approval for it, and upstream may rotate or revoke its ID, which would stop sign-in in builds that use it. Set `HORIZON_MSA_CLIENT_ID` to an app of your own to be independent of that.

## Verification

On Linux x86-64 with this source (the merge of upstream `441f49d`):

- Both workspaces compile with every target and no warning; Clippy with warnings denied passes on the launcher and on the game crates this fork touches.
- Launcher: 671 unit tests, 118 of the program's and 10 integration tests pass, 7 ignored (upstream's and this fork's lang tool). They include the tripwire in `launcher/tests/clean_privacy.rs`.
- Game: `horizon-client-lib` 2,800 passed, `horizon-client` 1,419 passed (636 ignored: upstream's, they need prepared Minecraft files), the smaller crates this fork touches all pass. `horizon-client-render`: 2,272 passed and 5 failed: two crash-report tests that only pass in a build with debug info (all 11 crash tests pass in one), and three GPU tests (HDR menu blur, two of frame generation) whose results were just outside their tolerance on the Intel integrated GPU they ran on, in code this fork does not change. They were not re-run on upstream's own source.
- Upstream's layer check and address check pass; the address check lists 67 built-in hosts, none of them a telemetry, sponsor, mirror or official-server address.
- The built game and launcher programs contain no telemetry host, `/v1/live`, `/v1/batch`, official-server or partner address (a search of their strings).
- `CLEAN_BUILD.sh` passes end to end: the tests and lints above, the game, `horizon-ctl`, `horizon-prepare` and `horizon-server` build, and each starts.

Not exercised after this merge: the game's window and gameplay, Microsoft sign-in, the first preparation of Minecraft's files, joining a server.

This is not a full security audit or a gameplay test.

## Upstream

Syncing with upstream happens by hand, when the owner asks: upstream's `main` is merged into a branch, this fork's changes are kept, the checks above run again, and only then does it reach `main` ([FORK-AGENTS.md](FORK-AGENTS.md) has the steps).

## License

MIT, like upstream. See [LICENSE](LICENSE); upstream's copyright notice stays.
