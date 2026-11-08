# Telemetry: none (Horizon Clean)

Upstream Horizon has opt-in data collection and an always-on "I'm playing" ping. This fork removed
all of it, the code included: the telemetry crate, the ingest server, the game's heartbeat, the
launcher's consent screen, outbox and uploads, the player counts and the `data` command. Nothing
is collected, queued or sent.

What remains is local only:

- `crates/horizon-hardware`: the hardware probes (OS, CPU, memory, drive, GPU memory) that a
  benchmark you start writes into its local report.
- Crash reports, written as files on your computer and never uploaded.

The launcher still starts every game with `HORIZON_TELEMETRY_URL=off` and
`HORIZON_NO_HEARTBEAT=1`, so even an older unmodified Horizon build it runs stays silent.
`launcher/tests/clean_privacy.rs` fails if a telemetry host, endpoint or crate comes back, for
example in a merge from upstream. See [FORK.md](../FORK.md) for everything this fork changes.
