//! What the player copies or attaches by hand (a crash report, a bug report's log) with their
//! account names, world names and servers hidden. Nothing here is sent anywhere.
use std::path::Path;

use crate::account::Accounts;
pub use horizon_platform::system::scrub::Scrubber;

/// Hides the player's account names and UUIDs and their worlds' folder names, besides what
/// `Scrubber` finds on its own.
pub fn scrubber() -> Scrubber {
    scrubber_for_home(&crate::backend::game_home())
}

pub fn scrubber_for_home(game_home: &Path) -> Scrubber {
    let mut s = Scrubber::new();
    for account in Accounts::load().accounts {
        s = s.term(account.name).term(account.uuid);
    }
    let saves = std::fs::read_dir(game_home.join("saves"))
        .into_iter()
        .flatten()
        .flatten();
    for world in saves {
        s = s.term(world.file_name().to_string_lossy());
    }
    for address in crate::server_list::List::load(game_home).addresses() {
        let host = bare_host(address.trim());
        if !host.is_empty() {
            s = with_host(s, host);
        }
    }
    s
}

/// What replaces a server's address in a log line.
const SERVER: &str = "<server>";

/// The text around server addresses in game logs. An empty suffix hides through the end of the line.
const ADDRESS_LINES: [(&str, &str); 10] = [
    ("Connecting to ", ", "),
    ("Joining ", " as a "),
    ("reconnecting to ", " in "),
    ("Unknown host ", ": "),
    // The refusal of an address that does not parse (a bad port), to the end of the line. The
    // game logs `<server>` there itself; older games logged what was typed.
    ("Invalid server address: ", ""),
    // A resource-pack URL can carry access credentials, and the HTTP error can repeat the URL.
    ("Horizon: failed to download ", ""),
    ("Horizon: failed to log download of ", ""),
    // The structured field written in a crash report's System Details.
    ("\tServer: ", ""),
    // The older-server adaptation's status ping names the typed address on failure.
    ("older_server ping failed for ", ": "),
    ("older_server ping for ", " returned"),
];

/// `text` with the server addresses of [`ADDRESS_LINES`] replaced; the lines stay.
fn hide_server_addresses(text: &str) -> String {
    let mut out = text.to_owned();
    for (before, after) in ADDRESS_LINES {
        let mut from = 0;
        while let Some(at) = out[from..].find(before) {
            let start = from + at + before.len();
            // The address ends where the text after it starts, else with the line.
            let line_end = out[start..].find('\n').map_or(out.len(), |i| start + i);
            let end = if after.is_empty() {
                line_end
            } else {
                out[start..line_end]
                    .find(after)
                    .map_or(line_end, |i| start + i)
            };
            out.replace_range(start..end, SERVER);
            from = start + SERVER.len();
        }
    }
    out
}

/// A crash report as the clipboard carries it: server addresses and
/// everything [`scrubber`] knows hidden, lines kept (the report is the
/// player's to read before sending, but its `Server` field and raw log
/// lines are not theirs to leak by one copy click).
pub fn scrub_crash_report(text: &str) -> String {
    scrub_crash_report_with(text, &scrubber())
}

/// [`scrub_crash_report`] with the crashed run's own home: a non-default
/// instance's world names are hidden too, not only the default home's.
pub fn scrub_crash_report_for_home(text: &str, game_home: &Path) -> String {
    scrub_crash_report_with(text, &scrubber_for_home(game_home))
}

fn non_chat_lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|line| !line.contains("[CHAT]"))
}

fn scrub_crash_report_with(text: &str, scrubber: &Scrubber) -> String {
    // Chat goes the way bug-report logs drop it: the tail is recent lines
    // verbatim, other players' chat included, and a clipboard copy is for
    // sharing. The kept lines are masked straight into one output string.
    //
    // The report's own `Server:` connection field names the address
    // plainly, with no address pattern around it to catch: harvest its
    // host first (the embedded log tail may repeat it long after the
    // Connecting line fell out of it), then mask the field itself. The
    // tail is then scrubbed as a bug report log is, hosts it names
    // included.
    let mut scrubber = scrubber.clone();
    for line in non_chat_lines(text) {
        if let Some(value) = line.trim_start().strip_prefix("Server: ") {
            let host = bare_host(value.trim());
            if !host.is_empty() {
                scrubber = with_host(scrubber, host);
            }
        }
    }
    let mut masked = String::with_capacity(text.len());
    let mut first = true;
    for line in non_chat_lines(text) {
        if !first {
            masked.push('\n');
        }
        first = false;
        let trimmed = line.trim_start();
        if trimmed.strip_prefix("Server: ").is_some() {
            masked.push_str(&line[..line.len() - trimmed.len()]);
            masked.push_str("Server: ");
            masked.push_str(SERVER);
        } else {
            masked.push_str(line);
        }
    }
    named_hosts_scrubber(&masked, &scrubber).scrub(&hide_server_addresses(&masked))
}

/// A game log as a bug report carries it: without chat, the server addresses and everything
/// `scrubber` knows hidden.
pub fn report_log(text: &str, scrubber: &Scrubber) -> String {
    report_log_harvesting(text, text, scrubber)
}

/// `report_log` with the named addresses harvested from `harvest_from` too:
/// in a long session the Connecting/Joining line that names the server ages
/// out of the kept tail while a later kick repeating it stays, so the report
/// body is harvested against a wider tail than the one it keeps.
fn report_log_harvesting(text: &str, harvest_from: &str, scrubber: &Scrubber) -> String {
    let filtered = |log: &str| non_chat_lines(log).collect::<Vec<_>>().join("\n");
    let joined = filtered(text);
    let harvest = filtered(harvest_from);
    named_hosts_scrubber(&harvest, scrubber).scrub(&hide_server_addresses(&joined))
}

/// The bare host of a named address: a Joining line names host and port
/// together, and the bare host is what a later line repeats. A bare IPv6
/// address (`::1`) keeps its whole form: its last segment is not a port,
/// and stripping it would register ":" and mangle every log separator.
fn bare_host(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port))
            if !port.is_empty()
                && port.bytes().all(|b| b.is_ascii_digit())
                && !name.contains(':') =>
        {
            name
        }
        _ => host,
    }
}

/// `scrubber` with `host` hidden in any case. A short name (`pi`) is hidden as a
/// whole word. An address with fewer than three letters or digits (a bare `::1`)
/// registers no term: it would mangle every longer address containing it
/// (`fd00::1`).
fn with_host(scrubber: Scrubber, host: &str) -> Scrubber {
    if host.chars().filter(|c| c.is_ascii_alphanumeric()).count() < 3
        && !host.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return scrubber;
    }
    scrubber.term(host.to_owned())
}

/// `scrubber` plus, as terms, the addresses `text` itself names (a
/// Connecting or Joining line, a failed lookup): a server's kick or
/// transfer text repeats them without the lines that introduced them
/// always surviving the report's tail, so every later mention is hidden
/// while the reason text stays readable.
fn named_hosts_scrubber(text: &str, scrubber: &Scrubber) -> Scrubber {
    let mut scrubber = scrubber.clone();
    for (before, after) in ADDRESS_LINES {
        if after.is_empty() {
            continue;
        }
        let mut from = 0;
        while let Some(at) = text[from..].find(before) {
            let start = from + at + before.len();
            let line_end = text[start..].find('\n').map_or(text.len(), |i| start + i);
            let end = text[start..line_end]
                .find(after)
                .map_or(line_end, |i| start + i);
            let host = bare_host(text[start..end].trim());
            if !host.is_empty() {
                scrubber = with_host(scrubber, host);
            }
            from = end;
        }
    }
    scrubber
}

/// The last `keep` lines of `wide`, scrubbed with any server hosts named anywhere in `wide`
/// (so a Connecting/Joining line that aged out of the kept tail still hides later mentions).
pub(crate) fn report_log_tail(wide: &str, keep: usize, scrubber: &Scrubber) -> String {
    let wide_lines: Vec<&str> = wide.lines().collect();
    let kept = &wide_lines[wide_lines.len().saturating_sub(keep)..];
    report_log_harvesting(&kept.join("\n"), wide, scrubber)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_copied_crash_report_keeps_diagnostics_and_hides_private_details() {
        let report = "---- Horizon Crash Report ----\n\
                Description: Render thread failed\n\
                -- System Details --\n\
                Details:\n\tServer: private.example.invalid:25565\n\tGraphics: Fixture GPU\n\tPlayer: FixturePlayer\n\
                -- Last 2 log lines --\n\
                [Render/INFO]: [CHAT] FixturePlayer wrote a message\n\
                [Render/INFO]: Joining private.example.invalid:25565 as a 26.3 server";

        assert_eq!(
            report_log(report, &Scrubber::bare().term("FixturePlayer")),
            "---- Horizon Crash Report ----\n\
                 Description: Render thread failed\n\
                 -- System Details --\n\
                 Details:\n\tServer: <server>\n\tGraphics: Fixture GPU\n\tPlayer: <private>\n\
                 -- Last 2 log lines --\n\
                 [Render/INFO]: Joining <server> as a 26.3 server"
        );
    }

    #[test]
    fn a_copied_report_hides_worlds_from_the_crashed_instance() {
        let root = tempfile::tempdir().unwrap();
        let default = root.path().join("default");
        let crashed = root.path().join("crashed");
        std::fs::create_dir_all(default.join("saves/DefaultWorld")).unwrap();
        std::fs::create_dir_all(crashed.join("saves/FixtureCastle")).unwrap();
        let report = "Failed to load datapacks for FixtureCastle";

        assert_eq!(report_log(report, &scrubber_for_home(&default)), report);
        assert_eq!(
            report_log(report, &scrubber_for_home(&crashed)),
            "Failed to load datapacks for <private>"
        );
        assert_eq!(scrub_crash_report_for_home(report, &default), report);
        assert_eq!(
            scrub_crash_report_for_home(report, &crashed),
            "Failed to load datapacks for <private>"
        );
    }

    #[test]
    fn a_report_log_hides_resource_pack_download_details() {
        let log = "[10:00:00] [Download/ERROR]: Horizon: failed to download https://pack.example.invalid/pack.zip?fixture=one: request failed\n\
                [10:00:01] [Download/ERROR]: Horizon: failed to log download of https://pack.example.invalid/pack.zip?fixture=two: disk full\n\
                [10:00:02] [Render thread/INFO]: Reloading resource packs";

        assert_eq!(
            report_log(log, &Scrubber::bare()),
            "[10:00:00] [Download/ERROR]: Horizon: failed to download <server>\n\
                 [10:00:01] [Download/ERROR]: Horizon: failed to log download of <server>\n\
                 [10:00:02] [Render thread/INFO]: Reloading resource packs"
        );
    }

    /// The lines the game writes when it joins a server, and a failed lookup, name the address
    /// as the player typed it: a host name no pattern of the scrubber finds.
    #[test]
    fn a_crash_report_masks_its_server_field_and_named_hosts() {
        let report = "-- Connection --\nDetails:\n\tServer: my-private-smp.example.com:25565\n\
                [10:00:00] [Server Connector #1/INFO]: Connecting to my-private-smp.example.com, 25565\n\
                [10:00:01] [Render thread/INFO]: Horizon: disconnected: kicked by my-private-smp.example.com";
        let scrubbed = scrub_crash_report_with(report, &Scrubber::bare());
        assert!(scrubbed.contains("\tServer: <server>"), "{scrubbed}");
        assert!(
            !scrubbed.contains("my-private-smp.example.com"),
            "{scrubbed}"
        );
    }

    #[test]
    fn a_copied_crash_report_keeps_no_chat_lines() {
        let report = "-- Connection --\nDetails:\n\tServer: mc.example.net:25565\n\
                [10:00:00] [Render thread/INFO]: [CHAT] hello from mc.example.net\n\
                [10:00:01] [Render thread/INFO]: Horizon: disconnected: no route";
        let scrubbed = scrub_crash_report_with(report, &Scrubber::bare());
        assert!(!scrubbed.contains("[CHAT]"), "{scrubbed}");
        assert!(scrubbed.contains("no route"), "{scrubbed}");
    }

    #[test]
    fn a_crash_report_harvests_its_server_field_host_without_a_connecting_line() {
        let report = "-- Connection --\nDetails:\n\tServer: MC.Example.Net:25565\n\
                [10:00:01] [Render thread/INFO]: Horizon: disconnected: kicked by mc.example.net";
        let scrubbed = scrub_crash_report_with(report, &Scrubber::bare());
        assert!(scrubbed.contains("\tServer: <server>"), "{scrubbed}");
        assert!(
            !scrubbed.to_lowercase().contains("mc.example.net"),
            "{scrubbed}"
        );
    }

    #[test]
    fn a_report_log_hides_a_named_host_in_any_case() {
        let log = "[10:00:00] [Server Connector #1/INFO]: Connecting to MC.Example.Net, 25565\n\
                [10:00:01] [Render thread/INFO]: Horizon: disconnected: kicked by mc.example.net\n\
                [10:00:02] [Render thread/INFO]: Horizon: disconnected: kicked by MC.EXAMPLE.NET";
        let scrubbed = report_log(log, &Scrubber::bare());
        assert!(
            !scrubbed.to_lowercase().contains("mc.example.net"),
            "{scrubbed}"
        );
    }

    #[test]
    fn a_report_log_hides_a_host_named_only_outside_the_kept_tail() {
        let body =
            "[10:00:01] [Render thread/INFO]: Horizon: disconnected: kicked by mc.example.net";
        let wide = "[09:00:00] [Server Connector #1/INFO]: Connecting to mc.example.net, 25565\n\
                [10:00:01] [Render thread/INFO]: Horizon: disconnected: kicked by mc.example.net";
        let scrubbed = report_log_harvesting(body, wide, &Scrubber::bare());
        assert!(
            !scrubbed.to_lowercase().contains("mc.example.net"),
            "{scrubbed}"
        );
        assert!(scrubbed.contains("kicked by"), "{scrubbed}");
    }

    #[test]
    fn scrubber_for_home_hides_saved_server_hosts() {
        let root = tempfile::tempdir().unwrap();
        let mut list = crate::server_list::List::load(root.path());
        list.add("Private SMP", "secret-smp.example.net:25565")
            .unwrap();
        list.add("Home", "pi:25565").unwrap();
        list.save(root.path()).unwrap();
        assert_eq!(
            scrubber_for_home(root.path()).scrub("connection to pi timed out, ping"),
            "connection to <private> timed out, ping"
        );
        let scrubbed = report_log(
            "[10:00:01] [Render thread/INFO]: Horizon: disconnected: kicked by SECRET-SMP.example.net",
            &scrubber_for_home(root.path()),
        );
        assert!(
            !scrubbed.to_lowercase().contains("secret-smp.example.net"),
            "{scrubbed}"
        );
        assert!(scrubbed.contains("kicked by <private>"), "{scrubbed}");
    }

    #[test]
    fn an_ipv6_connecting_line_does_not_mangle_log_separators() {
        let log = "[10:00:00] [Server Connector #1/INFO]: Connecting to ::1, 25565\n\
                [10:00:01] [Render thread/INFO]: Horizon: disconnected: no route";
        assert_eq!(
            report_log(log, &Scrubber::bare()),
            "[10:00:00] [Server Connector #1/INFO]: Connecting to <server>, 25565\n\
                 [10:00:01] [Render thread/INFO]: Horizon: disconnected: no route"
        );
    }

    #[test]
    fn a_report_log_keeps_the_lines_but_not_the_server_names() {
        let log = "[10:00:00] [Server Connector #1/INFO]: Connecting to my-private-smp.example.com, 25565\n\
                [10:00:01] [Render thread/INFO]: Joining my-private-smp.example.com:25565 as a 1.20.4 server\n\
                [10:00:02] [Render thread/INFO]: Horizon: could not join server: Unknown host my-private-smp.example.com: failed to lookup\n\
                [10:00:03] [Render thread/INFO]: Horizon: reconnecting to my-private-smp.example.com in 5 s\n\
                [10:00:04] [Render thread/INFO]: [CHAT] <Ana> my-private-smp.example.com\n\
                [10:00:05] [Render thread/INFO]: Horizon: disconnected: Invalid server address: my-private-smp.example.com:99999\n\
                [10:00:06] [Render thread/INFO]: Horizon: disconnected: Connection to my-private-smp.example.com:25565 timed out\n\
                [10:00:07] [Render thread/INFO]: Horizon: older_server ping failed for my-private-smp.example.com: timed out\n\
                [10:00:08] [Render thread/INFO]: Horizon: older_server ping for my-private-smp.example.com returned no valid protocol number\n\
                [10:00:09] [Render thread/INFO]: Reloading resource packs\n";
        let kept = report_log(log, &Scrubber::bare());
        assert!(!kept.contains("example.com"), "{kept}");
        assert!(!kept.contains("CHAT"), "{kept}");
        for line in [
            "Connecting to <server>, 25565",
            "Joining <server> as a 1.20.4 server",
            "could not join server: Unknown host <server>: failed to lookup",
            "reconnecting to <server> in 5 s",
            "disconnected: Invalid server address: <server>",
            "disconnected: Connection to <private>:25565 timed out",
            "older_server ping failed for <server>: timed out",
            "older_server ping for <server> returned no valid protocol number",
            "Reloading resource packs",
        ] {
            assert!(kept.contains(line), "{line} missing from {kept}");
        }
    }
}
