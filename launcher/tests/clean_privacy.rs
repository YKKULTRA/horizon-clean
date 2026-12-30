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
        ["telemetry.playhorizon", ".dev"].concat(),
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

/// Tripwire for upstream merges: Horizon Clean never contacts Horizon's servers in any form
/// (FORK-AGENTS.md). No source, translation, build script or package file names a host of
/// Horizon's website (cosmetics, perf viewer and upload, mod pages and ratings, docs, shop), and
/// nothing outside test data names Horizon's GitHub (the mod registry, the release and build
/// repositories: builds come from YKKULTRA/horizon-clean and YKKULTRA/horizon-mixins). A merge
/// that brings one back, quietly or not, fails here. `crates/horizon-release-sign` checks signatures
/// of lists nothing here fetches: it names the repository whose keys it holds, and contacts nobody.
#[test]
fn no_source_names_a_horizon_server() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    // Spelled in pieces so this file doesn't trip itself.
    let site = ["playhorizon", ".dev"].concat();
    let github = [
        ["github.com/", "horizon-rust"].concat(),
        ["horizon-rust", ".github.io"].concat(),
        ["githubusercontent.com/", "horizon-rust"].concat(),
        ["\"horizon", "-rust/"].concat(),
        ["ludovic111", ".github.io"].concat(),
    ];
    let mut files = Vec::new();
    for dir in [
        "launcher/src",
        "launcher/tests",
        "launcher/lang",
        "crates",
        "xtask",
        "packaging",
    ] {
        shipped(&repo.join(dir), &mut files);
    }
    for file in [
        "CLEAN_BUILD.sh",
        "RUN_CLEAN.sh",
        "PACKAGE_CLEAN.sh",
        "Cargo.toml",
        "launcher/Cargo.toml",
        "launcher/README.md",
    ] {
        files.push(repo.join(file));
    }
    assert!(
        files.len() > 1000,
        "the scan found the sources: {}",
        files.len()
    );
    let mut found = Vec::new();
    for file in &files {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        let path = file.to_string_lossy().replace('\\', "/");
        if text.contains(&site) {
            found.push(format!("{path}: {site}"));
        }
        let test_data = path.contains("/tests/")
            || path.ends_with("tests.rs")
            || path.contains("/crates/horizon-release-sign/");
        for word in github.iter().filter(|_| !test_data) {
            if text.contains(word.as_str()) {
                found.push(format!("{path}: {word}"));
            }
        }
    }
    assert!(
        found.is_empty(),
        "a Horizon server is named again:\n{}",
        found.join("\n")
    );
    for gone in [
        ["crates/horizon", "-mod-registry"].concat(),
        // Installers that fetch Horizon's prebuilt releases from its server.
        "packaging/server/install.sh".into(),
        "packaging/server/install.ps1".into(),
        "packaging/server/pterodactyl-egg.json".into(),
        "packaging/server/amp".into(),
        "packaging/macos/homebrew-cask.sh".into(),
    ] {
        assert!(!repo.join(&gone).exists(), "{gone} is back");
    }
}

/// What a player or an agent reads first sends nobody to Horizon's downloads, website or server,
/// and no page tells anyone to run an install script of theirs.
#[test]
fn no_guide_sends_players_to_horizon() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |file: &Path| std::fs::read_to_string(file).unwrap();
    let site = ["playhorizon", ".dev"].concat();
    assert!(!read(&repo.join("README.md")).contains(&site));
    for file in ["README.md", "AGENTS.md"] {
        assert!(read(&repo.join(file)).contains("FORK-AGENTS.md"), "{file}");
    }
    let installer = format!("https://dl.{site}/install/");
    let mut pages = vec![repo.join("docs")];
    while let Some(path) = pages.pop() {
        if path.is_dir() {
            pages.extend(std::fs::read_dir(&path).unwrap().map(|e| e.unwrap().path()));
        } else if path.extension().is_some_and(|e| e == "md") {
            assert!(!read(&path).contains(&installer), "{}", path.display());
        }
    }
}

/// What ships or builds under `dir`: Rust sources, manifests, scripts, package files and
/// translations (JSON only in `lang` folders and packaging: the game's asset JSON is data).
fn shipped(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if path.is_dir() {
            if name != "target" && name != ".git" {
                shipped(&path, out);
            }
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default();
        let text_file = matches!(ext, "rs" | "toml" | "sh" | "ps1" | "kvp" | "txt" | "yml");
        let json = ext == "json"
            && (dir.ends_with("lang") || path.components().any(|c| c.as_os_str() == "packaging"));
        if text_file || json {
            out.push(path);
        }
    }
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
        let command = launch::wrap(Command::new("game"), &profile).unwrap();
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
        withdrawn: false,
        prerelease: false,
        nightly: None,
        minecraft: None,
    };
    let error = backend::self_update(&release, |_| panic!("no update may start")).unwrap_err();
    assert!(error.contains("updated from source"), "{error}");
    assert!(!backend::Settings::parse(r#"{"install_new_versions":true}"#).auto_install());
    // The sidebar's links are the only ones: no sponsor, no server to promote.
    let links = serde_json::to_value(backend::links()).unwrap();
    let keys: Vec<&String> = links.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["discord", "website", "docs"]);
    // No Discord button (Horizon's server), and the website is ours.
    assert_eq!(links["discord"], "");
    assert_eq!(
        links["website"],
        "https://github.com/YKKULTRA/horizon-clean"
    );
}

/// Upstream's launcher asks Horizon's servers for signed lists of releases, sources and mods at
/// every start. This one has none: asking for newer ones does nothing, no operation gets a list
/// that offers a download, and the mod browser searches Modrinth only.
#[test]
fn no_signed_list_is_fetched_or_offered() {
    use horizon_launcher::{browser, dist};
    let home = std::env::temp_dir().join(format!("horizon-clean-lists-{}", std::process::id()));
    std::env::set_var("HORIZON_LAUNCHER_HOME", &home);
    dist::refresh().unwrap();
    let snapshot = dist::snapshot().unwrap();
    let releases = snapshot.releases().unwrap();
    assert!(releases.tags.is_empty() && releases.objects.is_empty() && releases.bases.is_empty());
    assert!(snapshot.registry().is_err());
    assert!(!dist::record_dir().exists(), "nothing is kept");
    assert_eq!(
        backend::check_updates().unwrap().horizon.map(|r| r.tag),
        None
    );
    assert_eq!(
        backend::check_updates().unwrap().launcher.map(|r| r.tag),
        None
    );
    let sources: Vec<_> = browser::sources().iter().map(|s| s.id()).collect();
    assert_eq!(sources, [browser::SourceId::Modrinth]);
    assert!(browser::horizon::index().is_err());
    let _ = std::fs::remove_dir_all(home);
}
