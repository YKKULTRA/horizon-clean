//! Every built-in address of an outside service vanilla doesn't contact, in one place
//! (docs/layers.md#built-in-addresses). `tools/check_addresses.py` keeps new ones from going
//! anywhere else.
//!
//! Horizon Clean never contacts Horizon's servers (FORK-AGENTS.md): upstream's official server,
//! partner server, telemetry, cosmetics service, performance viewer and capture upload are not in
//! this list, and the website is our repository. `launcher/tests/clean_privacy.rs` fails if a
//! Horizon address comes back anywhere.
//!
//! This is a Horizon-layer crate: the engine and the platform never depend on it. Platform code
//! that talks to a service gets the address passed in from a Horizon crate.

/// Horizon Clean's repository, where the launcher is built from: the game started without its
/// prepared files sends the player there.
pub const WEBSITE: &str = "https://github.com/YKKULTRA/horizon-clean";

/// Public STUN servers for Play with Friends' NAT discovery: two independent operators, so one
/// outage doesn't break discovery (`HORIZON_STUN_SERVERS` overrides them).
pub const STUN_SERVERS: &[&str] = &["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// Play with Friends' troubleshooting page, shown to hosts nobody can reach.
pub const FRIENDS_HELP: &str =
    "https://github.com/YKKULTRA/horizon-clean/blob/main/docs/play-with-friends.md#troubleshooting";
