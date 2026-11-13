//! Horizon Clean's privacy regressions: the telemetry code is gone, launched games stay silent
//! even when they are older unmodified builds, and nothing upstream installs or promotes itself.
use horizon_launcher::{
    backend,
    launch::{self, Launch},
};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Tripwire for upstream merges: no source of the launcher or the game names a telemetry host,
/// the "I'm playing" endpoint, or the telemetry crates. A merge that brings any back fails here.
#[test]
fn no_source_reaches_telemetry() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // Spelled in pieces so this file doesn't trip itself.
    let forbidden = [
        ["telemetry", ".playhorizon.dev"].concat(),
        ["/v1", "/live"].concat(),
        ["/v1", "/batch"].concat(),
        ["horizon", "_telemetry"].concat(),
        ["horizon", "-telemetry"].concat(),
        ["heartbeat", "::start"].concat(),
        // Upstream's later crates for the same things: the ping, and the official server it adds
        // to the server list.
        ["horizon", "_heartbeat"].concat(),
        ["horizon", "-heartbeat"].concat(),
        ["horizon", "_official_servers"].concat(),
        ["horizon", "-official-servers"].concat(),
        // Cosmetics are on, without their check-ins: "Show me as a Horizon player" (the hourly
        // presence) and the broadcast of the player's emotes. Others' emotes (`/v1/emotes`, the
        // plural) are still asked for.
        ["/v1", "/presence"].concat(),
        ["\"/v1", "/emote\""].concat(),
        ["PRESENCE", "_EVERY"].concat(),
    ];
    let mut files = Vec::new();
    for dir in ["launcher/src", "launcher/tests", "crates"] {
        sources(&repo.join(dir), &mut files);
    }
    assert!(
        files.len() > 100,
        "the scan found the sources: {}",
        files.len()
    );
    let mut found = Vec::new();
    for file in &files {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        for word in &forbidden {
            if text.contains(word.as_str()) {
                found.push(format!("{}: {word}", file.display()));
            }
        }
    }
    assert!(found.is_empty(), "telemetry is back:\n{}", found.join("\n"));
    assert!(!repo
        .join(["crates/horizon", "-telemetry"].concat())
        .exists());
    assert!(!repo
        .join(["crates/horizon", "-telemetry-server"].concat())
        .exists());
    assert!(!repo
        .join(["crates/horizon", "-heartbeat"].concat())
        .exists());
    assert!(!repo
        .join(["crates/horizon", "-official-servers"].concat())
        .exists());
}

/// Rust sources and manifests under `dir`, build output left out.
fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != ".git" {
                sources(&path, out);
            }
        } else if path.extension().is_some_and(|e| e == "rs" || e == "toml") {
            out.push(path);
        }
    }
}

#[test]
fn the_data_collection_command_is_gone() {
    let root = std::env::temp_dir().join(format!("horizon-clean-cli-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_horizon-launcher"))
        .env("HORIZON_LAUNCHER_HOME", root.join("launcher"))
        .env("HORIZON_HOME", root.join("game"))
        .args(["data", "allow", "all"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!root.join("game/telemetry").exists());
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn profile_environment_cannot_restore_legacy_game_pings() {
    for customized in [false, true] {
        let mut profile = Launch::default();
        if customized {
            profile.env.insert(
                "HORIZON_TELEMETRY_URL".into(),
                "https://example.invalid".into(),
            );
            profile.env.insert("HORIZON_NO_HEARTBEAT".into(), "".into());
        }
        let command = launch::wrap(Command::new("game"), &profile);
        let vars: std::collections::BTreeMap<_, _> = command.get_envs().collect();
        assert_eq!(
            vars[std::ffi::OsStr::new("HORIZON_TELEMETRY_URL")],
            Some(std::ffi::OsStr::new("off"))
        );
        assert_eq!(
            vars[std::ffi::OsStr::new("HORIZON_NO_HEARTBEAT")],
            Some(std::ffi::OsStr::new("1"))
        );
    }
}

#[test]
fn upstream_updates_and_server_promotion_stay_disabled() {
    assert!(!backend::self_update_allowed());
    let release = backend::Release {
        tag: "launcher@99.0.0".into(),
        name: "test".into(),
        body: String::new(),
        date: String::new(),
        time: String::new(),
        asset: Some(("http://127.0.0.1:9/should-not-fetch".into(), 0)),
        prerelease: false,
        nightly: None,
    };
    let error = backend::self_update(&release, |_| panic!("no update may start")).unwrap_err();
    assert!(error.contains("disabled"));
    assert!(!backend::Settings::parse(r#"{"install_new_versions":true}"#).auto_install());
    // The sidebar's links are the only ones: no sponsor, no server to promote.
    let links = serde_json::to_value(backend::links()).unwrap();
    let keys: Vec<&String> = links.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["discord", "website"]);
}
