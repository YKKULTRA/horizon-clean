//! Every built-in address of an outside service vanilla doesn't contact, in one place
//! (docs/layers.md#built-in-addresses). `tools/check_addresses.py` keeps new ones from going
//! anywhere else.
//!
//! Horizon Clean never contacts Horizon's servers (FORK-AGENTS.md): upstream's official server,
//! partners, telemetry, player count, cosmetics service, shop, performance viewer and upload,
//! signed release lists, mod SDK downloads and Discord are not in this list, and everything that
//! named its website or repository names ours. `launcher/tests/clean_privacy.rs` fails if a Horizon
//! address comes back anywhere.
//!
//! This is a Horizon-layer crate: the engine and the platform never depend on it. Platform code
//! that talks to a service gets the address passed in from a Horizon crate.

/// Horizon Clean's repository, where the launcher is built from: the game started without its
/// prepared files sends the player there.
pub const WEBSITE: &str = "https://github.com/YKKULTRA/horizon-clean";

/// The launcher's download page, named when the game refuses a folder the launcher never
/// registered (a launcher too old to register it).
pub const LAUNCHER_DOWNLOAD: &str = "https://github.com/YKKULTRA/horizon-clean#readme";

/// The CurseForge website, where the launcher opens a project's listing.
pub const CURSEFORGE: &str = "https://www.curseforge.com";

/// Modrinth's public v2 API base URL.
pub const MODRINTH_API: &str = "https://api.modrinth.com/v2";

/// Modrinth's website base URL, for project pages and listing validation.
pub const MODRINTH_SITE: &str = "https://modrinth.com";

/// Minecraft's product links, offered by the official build's Mods screen.
pub const MINECRAFT_WEBSITE: &str = "https://minecraft.net";
pub const MINECRAFT_ISSUES: &str = "https://bugs.mojang.com";

/// Microsoft's family settings page, linked when Xbox Live refuses a sign-in as a child account.
pub const MICROSOFT_FAMILY: &str = "https://account.microsoft.com/family";

/// The GitHub repository whose main branch is trusted for prebuilt native-mod base commits.
pub const HORIZON_GITHUB_REPO: &str = "YKKULTRA/horizon-clean";

/// Horizon's license and issue tracker, offered by the official build's Mods screen.
pub const LICENSE: &str = "https://github.com/YKKULTRA/horizon-clean/blob/main/LICENSE";
pub const ISSUES: &str = "https://github.com/YKKULTRA/horizon-clean/issues";
/// The launcher's README, linked from its settings.
pub const LAUNCHER_README: &str =
    "https://github.com/YKKULTRA/horizon-clean/blob/main/launcher/README.md";

/// This repository on GitHub, with scheme and trailing slash: where
/// [`GITLAB_REPO_PREFIX`] links move to.
pub const GITHUB_REPO_PREFIX: &str = "https://github.com/YKKULTRA/horizon-clean/";

/// Raw repository files, followed by the commit and source path.
pub const GITHUB_RAW_REPO_PREFIX: &str =
    "https://raw.githubusercontent.com/YKKULTRA/horizon-clean/";

/// Modpack file hosts, including GitHub's release redirects and the loader's Maven repository.
/// The launcher and porting CLI pass this policy to the platform's checked downloader.
pub const MODPACK_DOWNLOAD_HOSTS: &[&str] = &[
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "gitlab.com",
    "maven.neoforged.net",
];

/// Public STUN servers for Play with Friends' NAT discovery: two independent operators, so one
/// outage doesn't break discovery (`HORIZON_STUN_SERVERS` overrides them).
pub const STUN_SERVERS: &[&str] = &["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// Play with Friends' troubleshooting page, shown to hosts nobody can reach.
pub const FRIENDS_HELP: &str =
    "https://github.com/YKKULTRA/horizon-clean/blob/main/docs/play-with-friends.md#troubleshooting";

/// The official launcher installer's product home.
pub const LAUNCHER_ABOUT: &str = "https://github.com/YKKULTRA/horizon-clean";

/// Cargo's canonical source identity for the crates.io registry.
pub const CARGO_CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// Where signed release lists are fetched from: nowhere. Horizon Clean publishes no releases (its
/// builds are compiled from this repository) and never reads Horizon's lists.
pub const DIST_BASES: &[&str] = &[];

/// The pinned horizon-mixins archive the launcher downloads for `[[native.mixin]]` builds.
pub const HORIZON_MIXINS_SOURCE: &str =
    "https://codeload.github.com/YKKULTRA/horizon-mixins/tar.gz";

/// Where each game build's mod SDK is downloaded from: nowhere (empty). Horizon Clean builds the
/// kit native mods compile against from the player's own copy of this repository.
/// `HORIZON_SDK_BASE` overrides it.
pub const SDK_RELEASES: &str = "";
