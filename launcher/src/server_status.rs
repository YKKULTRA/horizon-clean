//! How many play on a Minecraft server, by the server-list status ping every client sends to show
//! a server in its Multiplayer list (vanilla's `ServerStatusPinger`): a handshake asking for the
//! status state, a status request, and the server's JSON answer. Nothing about the asker is sent.
//!
//! The launcher's Multiplayer list asks the servers the player listed (`multiplayer_page.rs`).
//! Horizon Clean has no official server and writes no count down.
use std::time::Duration;

use horizon_platform::protocol::server_status;
pub use horizon_platform::protocol::server_status::{
    read_answer, request, split_address, DEFAULT_PORT,
};

/// The players part of a status answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Players {
    pub online: u64,
    pub max: u64,
}

fn counts(players: server_status::Players) -> Players {
    Players {
        online: players.online,
        max: players.max,
    }
}

/// Asks `address` for its status within `timeout` -- one deadline for the whole exchange
/// (connect, write, answer), so a server sending slowly cannot hold the call past it -- and
/// returns its player count. The deadline starts once the name is resolved; looking the name
/// (and the address's SRV record, by the caller) up keeps the system resolver's own timeouts.
pub fn players(address: &str, timeout: Duration) -> Result<Players, String> {
    server_status::players(address, timeout).map(counts)
}

/// [`players`], connecting to `target` instead: where the address's SRV record leads. The
/// handshake still names the address, as vanilla's status ping does.
pub fn players_at(
    address: &str,
    target: (&str, u16),
    timeout: Duration,
) -> Result<Players, String> {
    server_status::players_at(address, target, timeout).map(counts)
}

/// A server's players by its server-list status ping, as the game's Multiplayer list sends it
/// (through the address's SRV record), with a 3-second timeout. None when it doesn't answer.
pub fn ask(address: &str) -> Option<Players> {
    // Horizon Clean never contacts Horizon's servers, not even one an upstream install listed.
    if crate::clean_update::is_horizon_server(address) {
        return None;
    }
    let (host, port) = split_address(address)?;
    let (host, port) = horizon_platform::protocol::server_redirect(&host, port);
    players_at(address, (&host, port), Duration::from_secs(3)).ok()
}

/// `players.online` and `players.max` from a status answer.
pub fn parse_players(json: &str) -> Result<Players, String> {
    server_status::parse_players(json).map(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_counts_keep_online_and_max_separate() {
        assert_eq!(
            parse_players(r#"{"players":{"online":12,"max":100}}"#).unwrap(),
            Players {
                online: 12,
                max: 100
            }
        );
        assert_eq!(
            parse_players(r#"{"players":{"online":3}}"#).unwrap(),
            Players { online: 3, max: 0 }
        );
        assert!(parse_players(r#"{"players":{"max":5}}"#).is_err());
    }
}
