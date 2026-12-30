//! Horizon Clean from source (FORK.md, "Updates"): when the player presses Update, the newest
//! commit of this fork's `main` on GitHub is downloaded as GitHub's source snapshot, compiled
//! with the launcher's own Rust (`rust_toolchain`, the one native mods build with) in the release
//! profile, installed as its own version `clean-<commit>` and selected. Nothing checks or builds
//! by itself.
//!
//! The version folder holds what a release folder holds (the four programs, the wasm runtime and
//! the sources xtask's `package` archives beside them) and [`RECORD`], naming the commit. The
//! resources prepared for another installed version are reused when its preparer makes the same
//! ones (`backend::install_folder`); without precompiled exporters the preparer compiles them.
//!
//! Native mods compile against a prebuilt game, the kit. Upstream's launcher downloads Horizon's;
//! this one builds its own from the same source the version was built from ([`kit`]).
use crate::backend;
use crate::instances;
use crate::native_mods;
use crate::rust_toolchain::{self, Toolchain};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// This fork on GitHub: Update builds its [`BRANCH`], and native mods download its source.
pub const REPO: &str = "YKKULTRA/horizon-clean";
pub const BRANCH: &str = "main";
const PREFIX: &str = "clean-";
/// In a version folder Update made: what it was built from.
pub const RECORD: &str = "horizon-clean.json";
/// The programs of a release folder: (the crate, its program, the name it is installed under).
/// As upstream's releases build them (game-build.yml): the game is `horizon-official`, the
/// platform's game with this fork's in-game parts plugged in, known to the launcher and players
/// as `horizon-client`.
const PROGRAMS: [(&str, &str); 4] = [
    ("horizon-official", "horizon-client"),
    ("horizon-ctl", "horizon-ctl"),
    ("horizon-prepare", "horizon-prepare"),
    ("horizon-server", "horizon-server"),
];
/// The standard library wasm mods link, beside the game.
const WASM_STD: &str = "horizon-wasm-std.wasm";
/// The sources a release folder takes beside the programs (xtask's `ARCHIVED`), and the notices.
const ARCHIVED: [&str; 7] = [
    "tools",
    "mods/horizon/src/test/java",
    "crates/horizon-prepare",
    "research-lock.json",
    "LICENSE",
    "LICENSES",
    "THIRD_PARTY_NOTICES.md",
];

/// Where an Update is, or the kit's build.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Checking,
    Rust(f32),
    Source(String),
    /// Compiling `what`: crates done, the total once Cargo says it, and the one just started.
    Compile {
        what: &'static str,
        done: usize,
        total: Option<usize>,
        name: String,
    },
    Install,
    Done(u64),
}

impl Step {
    pub fn label(&self) -> String {
        match self {
            Self::Checking => "Checking GitHub for the newest commit".into(),
            Self::Rust(done) => format!("Getting Rust: {:.0} %", done * 100.),
            Self::Source(commit) => {
                format!("Getting the source of {}", &commit[..commit.len().min(7)])
            }
            Self::Compile {
                what,
                done,
                total: Some(total),
                name,
            } => format!("Compiling {what}: {done} of {total} crates, now {name}"),
            Self::Compile {
                what, done, name, ..
            } => format!("Compiling {what}: {done} crates, now {name}"),
            Self::Install => "Installing".into(),
            Self::Done(secs) => format!("It took {}.", duration(*secs)),
        }
    }
}

/// `75` as "1 min 15 s".
pub fn duration(secs: u64) -> String {
    match secs / 60 {
        0 => format!("{secs} s"),
        minutes => format!("{minutes} min {} s", secs % 60),
    }
}

/// The folder Update and the kit build in, inside the native builds' cache. Not one of the names
/// upstream's cache cleanup deletes as an older launcher's (`cache_cleanup`).
fn build_root() -> PathBuf {
    native_mods::root().join("horizon-clean")
}

/// How an Update ended: the version now selected, built or already there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    UpToDate(String),
    Built(String),
}

impl Outcome {
    pub fn version(&self) -> &str {
        match self {
            Self::UpToDate(v) | Self::Built(v) => v,
        }
    }
}

/// What an Update did: the game, and the launcher's new version when it rebuilt the launcher too
/// (it takes this one's place on disk; the next start runs it), or why it couldn't be: the game is
/// updated all the same.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Updated {
    pub game: Outcome,
    pub launcher: Option<Result<String, String>>,
}

/// The commit of this fork the running launcher was built from (CLEAN_BUILD.sh and Update set
/// `HORIZON_CLEAN_COMMIT`); None for a launcher built otherwise, which Update rebuilds.
pub const LAUNCHER_COMMIT: Option<&str> = option_env!("HORIZON_CLEAN_COMMIT");

/// The launcher's version for `commit` of the source in `stage`: the upstream launcher this fork
/// is based on (`CLEAN_VERSION`), "clean", and the commit, as CLEAN_BUILD.sh names it.
pub fn launcher_label(stage: &Path, commit: &str) -> String {
    let upstream = fs::read_to_string(stage.join("CLEAN_VERSION"))
        .ok()
        .and_then(|text| {
            text.lines()
                .find_map(|l| l.strip_prefix("upstream_launcher="))
                .map(|v| v.trim().to_owned())
        })
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "0.0.0".into());
    format!("{upstream}-clean+{}", &commit[..commit.len().min(7)])
}

/// Whether `version` is a Horizon Clean build (Update's, or the portable package's).
pub fn is_clean(version: &str) -> bool {
    version.starts_with(PREFIX)
}

/// Whether `version` runs this fork's code: a clean build, or a native build made on one.
pub fn plays_clean(version: &str) -> bool {
    is_clean(version) || native_mods::about(version).is_some_and(|about| is_clean(&about.base))
}

/// The version a build of `commit` installs as.
pub fn version_for(commit: &str) -> String {
    format!("{PREFIX}{}", &commit[..commit.len().min(12)])
}

fn is_commit(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The commit installed version `version` was built from (see [`commit_in`]).
pub fn commit_of(version: &str) -> Option<String> {
    commit_in(&backend::version_dir(version))
}

/// The commit a version folder was built from: its [`RECORD`], else, for the portable package
/// (PACKAGE_CLEAN.sh), the `clean fork <commit>` its `.installed` says.
pub fn commit_in(dir: &Path) -> Option<String> {
    let record = fs::read_to_string(dir.join(RECORD))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    if let Some(commit) = record
        .as_ref()
        .and_then(|r| r["commit"].as_str())
        .filter(|c| is_commit(c))
    {
        return Some(commit.to_owned());
    }
    let installed = fs::read_to_string(dir.join(".installed")).ok()?;
    let commit = installed
        .split("clean fork ")
        .nth(1)?
        .split_whitespace()
        .next()?;
    is_commit(commit).then(|| commit.to_owned())
}

/// The clean build installed last (its `.installed` is the newest), of `installed`.
pub fn newest_installed(installed: &[String]) -> Option<&String> {
    installed.iter().filter(|v| is_clean(v)).max_by_key(|v| {
        fs::metadata(backend::version_dir(v).join(".installed"))
            .and_then(|m| m.modified())
            .ok()
    })
}

/// The newest commit of `branch` on GitHub.
pub fn latest(branch: &str) -> Result<String, String> {
    let named = |c: char| c.is_ascii_alphanumeric() || "-_./".contains(c);
    if branch.is_empty() || !branch.chars().all(named) || branch.contains("..") {
        return Err(format!("{branch:?} is not a branch name."));
    }
    let url = format!("https://api.github.com/repos/{REPO}/commits/{branch}");
    let commit: serde_json::Value = backend::get(&url)?.into_json().map_err(|e| e.to_string())?;
    commit["sha"]
        .as_str()
        .filter(|s| is_commit(s))
        .map(str::to_owned)
        .ok_or_else(|| format!("GitHub didn't name the newest commit of {REPO} {branch}."))
}

/// Whether version folder `dir` holds everything Update installs now. One an older launcher built
/// has no wasm runtime: the same commit is built again.
fn whole(dir: &Path) -> bool {
    dir.join(WASM_STD).is_file()
}

/// The commit's source: GitHub's snapshot of `commit`, unpacked into one folder every build
/// shares. Only files that changed are written, so Cargo rebuilds only what the commit changed.
fn stage(commit: &str) -> Result<PathBuf, String> {
    let stage = build_root().join("source");
    if commit_in(&stage).as_deref() == Some(commit) {
        return Ok(stage);
    }
    let before = commit_in(&stage);
    let source = native_mods::source(commit)?;
    let _ = fs::remove_file(stage.join(RECORD));
    native_mods::sync(&source, &stage)?;
    fs::write(
        stage.join(RECORD),
        serde_json::json!({ "commit": commit }).to_string(),
    )
    .map_err(|e| e.to_string())?;
    // The last commit's snapshot is in the stage no more; a native build that needs it gets it again.
    if let Some(old) = before.filter(|old| old != commit) {
        let _ = fs::remove_dir_all(native_mods::root().join("source").join(old));
    }
    Ok(stage)
}

/// Update: the newest commit of [`BRANCH`] built (once) and selected, with every instance that
/// played a clean build moved to it, and the launcher rebuilt from the same commit when it was
/// built from another. `branch` is [`BRANCH`] but for trying a change before it is merged; `auto`
/// is the launcher's own Update at its start, which switches versions only when it built a new one,
/// so going back to an older build lasts. `progress` hears each step.
pub fn update(branch: &str, auto: bool, progress: impl Fn(Step)) -> Result<Updated, String> {
    let started = std::time::Instant::now();
    progress(Step::Checking);
    let commit = latest(branch)?;
    let have = backend::installed().into_iter().find(|v| {
        is_clean(v)
            && commit_of(v).as_deref() == Some(commit.as_str())
            && whole(&backend::version_dir(v))
    });
    let launcher_current = LAUNCHER_COMMIT == Some(commit.as_str());
    if let (Some(have), true) = (&have, launcher_current) {
        if !auto {
            follow(have)?;
        }
        return Ok(Updated {
            game: Outcome::UpToDate(have.clone()),
            launcher: None,
        });
    }
    let _building = native_mods::exclusive_build()?;
    let version = version_for(&commit);
    remove_old_layout();
    rust_toolchain::linker()?;
    let rust = rust_toolchain::install(|f| progress(Step::Rust(f)))?;
    progress(Step::Source(commit.clone()));
    let stage = stage(&commit)?;
    let game = match have {
        Some(have) => Outcome::UpToDate(have),
        None => {
            build_game(&rust, &stage, &commit, &version, &progress)?;
            Outcome::Built(version)
        }
    };
    if !auto || matches!(game, Outcome::Built(_)) {
        follow(game.version())?;
    }
    let launcher = (!launcher_current).then(|| build_launcher(&rust, &stage, &commit, &progress));
    prune(game.version());
    progress(Step::Done(started.elapsed().as_secs()));
    Ok(Updated { game, launcher })
}

/// What launchers of this fork before the second sync built in: a stage and two target folders.
fn remove_old_layout() {
    for old in ["clean", "launcher-target"] {
        let _ = fs::remove_dir_all(native_mods::root().join(old));
    }
}

/// Cargo's progress lines as Steps.
fn compile_progress<'a>(progress: &'a dyn Fn(Step), what: &'static str) -> impl FnMut(&str) + 'a {
    let (mut crates, mut total, mut name) = (0, None, String::new());
    move |line| {
        for event in native_mods::parse_cargo(line) {
            match event {
                native_mods::Cargo::Compiling(n) => {
                    crates += 1;
                    name = n;
                }
                native_mods::Cargo::Progress(done, all) => {
                    crates = crates.max(done);
                    total = Some(all);
                }
            }
            if !name.is_empty() {
                progress(Step::Compile {
                    what,
                    done: crates,
                    total,
                    name: name.clone(),
                });
            }
        }
    }
}

/// The launcher's cargo building in the workspace `dir`, into the target folder `target`.
fn cargo_build(rust: &Toolchain, dir: &Path, target: &Path) -> Command {
    let mut cmd = native_mods::cargo(rust, dir, "build");
    cmd.env("CARGO_TARGET_DIR", target)
        .env("CARGO_TERM_PROGRESS_WHEN", "always")
        .env("CARGO_TERM_PROGRESS_WIDTH", "100")
        .args(["--locked", "--release"]);
    cmd
}

/// The release folder's programs, compiled together into `target`.
fn compile(rust: &Toolchain, stage: &Path, commit: &str, target: &Path) -> Command {
    let mut cmd = cargo_build(rust, stage, target);
    // A source snapshot has no repository to ask which commit it is.
    cmd.env("HORIZON_GAME_BUILD_ID", commit);
    for (program, _) in PROGRAMS {
        cmd.args(["-p", program, "--bin", program]);
    }
    cmd
}

/// The wasm mods' shared standard library, built from the source into `out`.
fn compile_wasm_std(rust: &Toolchain, stage: &Path, target: &Path, out: &Path) -> Command {
    let mut cmd = native_mods::cargo(rust, stage, "run");
    cmd.current_dir(stage)
        .env("CARGO_TARGET_DIR", target)
        // The launcher's Rust, never one a rustup on this computer would fetch.
        .env("HORIZON_MOD_NO_RUSTUP", "1")
        .args(["--locked", "--release", "-p", "cargo-horizon-mod", "--"])
        .arg("wasm-std")
        .arg(out);
    cmd
}

/// The game and its programs compiled from `stage` and installed as `version`.
fn build_game(
    rust: &Toolchain,
    stage: &Path,
    commit: &str,
    version: &str,
    progress: &impl Fn(Step),
) -> Result<(), String> {
    let target = build_root().join("target");
    native_mods::run(
        compile(rust, stage, commit, &target),
        "Compiling the game",
        compile_progress(progress, "the game"),
    )?;
    let folder = backend::version_dir(&format!(".{version}.partial"));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let installed = (|| {
        rust_toolchain::ensure_rust_src(rust, &native_mods::check_cancelled)?;
        native_mods::run(
            compile_wasm_std(rust, stage, &target, &folder.join(WASM_STD)),
            "Compiling the wasm runtime",
            compile_progress(progress, "the wasm runtime"),
        )?;
        progress(Step::Install);
        fill(&folder, stage, &target.join("release"), commit)?;
        backend::install_folder(version, &folder)
    })();
    if installed.is_err() {
        let _ = fs::remove_dir_all(&folder);
    }
    installed
}

/// The version folder `folder`: the programs from `built`, the archived sources from `stage`, and
/// the record of `commit`.
fn fill(folder: &Path, stage: &Path, built: &Path, commit: &str) -> Result<(), String> {
    for (program, installed) in PROGRAMS {
        let suffix = std::env::consts::EXE_SUFFIX;
        copy_program(
            &built.join(format!("{program}{suffix}")),
            &folder.join(format!("{installed}{suffix}")),
        )?;
    }
    for path in ARCHIVED {
        let from = stage.join(path);
        let to = folder.join(path);
        if from.is_dir() {
            backend::copy_dir(&from, &to).map_err(|e| format!("{path}: {e}"))?;
        } else if from.is_file() {
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::copy(&from, &to).map_err(|e| format!("{path}: {e}"))?;
        }
    }
    // Upstream's CI scripts name Horizon's servers, and nothing in a version folder reads them.
    let _ = fs::remove_dir_all(folder.join("tools/ci"));
    let record = serde_json::json!({
        "repo": REPO,
        "commit": commit,
        "profile": "release",
        "rust": rust_toolchain::VERSION,
    });
    fs::write(folder.join(RECORD), record.to_string()).map_err(|e| e.to_string())
}

/// The launcher compiled from `stage` (its own Cargo workspace, `launcher/`) in the release
/// profile, named and keyed by `commit`, keeping this launcher's Microsoft sign-in app, then put
/// in this launcher's place. Its version label, as the next start shows it.
fn build_launcher(
    rust: &Toolchain,
    stage: &Path,
    commit: &str,
    progress: &impl Fn(Step),
) -> Result<String, String> {
    let label = launcher_label(stage, commit);
    let target = build_root().join("launcher-target");
    let mut cmd = cargo_build(rust, &stage.join("launcher"), &target);
    cmd.env("HORIZON_LAUNCHER_VERSION", &label)
        .env("HORIZON_LAUNCHER_TAG", format!("launcher@{label}"))
        .env("HORIZON_CLEAN_COMMIT", commit);
    if let Some(id) = crate::account::client_id() {
        cmd.env("HORIZON_MSA_CLIENT_ID", id);
    }
    native_mods::run(
        cmd,
        "Compiling the launcher",
        compile_progress(progress, "the launcher"),
    )?;
    progress(Step::Install);
    let file = format!("horizon-launcher{}", std::env::consts::EXE_SUFFIX);
    let built = target.join("release").join(file);
    refuse_horizon_hosts(&built)?;
    backend::install_launcher_binary(&built)?;
    Ok(label)
}

/// The prebuilt game native mods compile against (upstream's "SDK"), for this fork's `commit`:
/// built once from the commit's own source by `tools/prebuilt_game.py`, with the launcher's Rust,
/// and kept until another commit's replaces it. Called inside a native build, which holds the
/// build lease and hears Stop.
pub(crate) fn kit(
    rust: &Toolchain,
    commit: &str,
    target: native_mods::Target,
    progress: &dyn Fn(Step),
) -> Result<PathBuf, String> {
    let kits = build_root().join("kit");
    let name = format!("{}-{}", &commit[..commit.len().min(12)], target.name());
    let kit = kits.join(&name);
    // Another Rust or package layout can't use a kit made before it.
    let mark = format!(
        "{commit} {} {}",
        rust_toolchain::VERSION,
        horizon_platform::mod_package::sdk::PACKAGE_FORMAT
    );
    if fs::read_to_string(kit.join(KIT_DONE)).is_ok_and(|made| made == mark) {
        return Ok(kit);
    }
    let python = python()?;
    if target == native_mods::Target::Client && !runs("cmake", &["--version"]) {
        return Err(
            "Horizon Clean builds the native-mod kit itself, and that needs CMake: install it and \
             build again."
                .into(),
        );
    }
    progress(Step::Source(commit.to_owned()));
    let stage = stage(commit)?;
    if !fs::read_to_string(stage.join("tools/prebuilt_game.py"))
        .is_ok_and(|script| script.contains("HORIZON_SOURCE_COMMIT"))
    {
        return Err(format!(
            "{} is too old to build native mods with this launcher: press Update on the Versions \
             page, then build again.",
            version_for(commit)
        ));
    }
    let _ = fs::remove_dir_all(&kit);
    fs::create_dir_all(&kits).map_err(|e| format!("{}: {e}", kits.display()))?;
    let partial = kits.join(format!(".{name}.partial"));
    let _ = fs::remove_dir_all(&partial);
    native_mods::run(
        kit_command(rust, &python, &stage, commit, target, &partial),
        "Building the native-mod kit",
        compile_progress(progress, "the native-mod kit (once per version)"),
    )
    .inspect_err(|_| {
        let _ = fs::remove_dir_all(&partial);
    })?;
    for entry in fs::read_dir(partial.join("deps"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if entry
            .file_name()
            .to_string_lossy()
            .contains("horizon_mod_host")
        {
            refuse_horizon_hosts(&entry.path())?;
        }
    }
    fs::write(partial.join(KIT_DONE), mark).map_err(|e| e.to_string())?;
    fs::rename(&partial, &kit).map_err(|e| format!("{}: {e}", kit.display()))?;
    // One kit is over a gigabyte: another commit's goes. Its mods' builds are already installed.
    for old in fs::read_dir(&kits).into_iter().flatten().flatten() {
        let other = old.file_name();
        if !other
            .to_string_lossy()
            .contains(&commit[..commit.len().min(12)])
        {
            let _ = fs::remove_dir_all(old.path());
        }
    }
    Ok(kit)
}

/// Marks a finished kit: it names the commit, the Rust and the package layout.
const KIT_DONE: &str = ".horizon-clean-kit";

fn kit_command(
    rust: &Toolchain,
    python: &Path,
    stage: &Path,
    commit: &str,
    target: native_mods::Target,
    out: &Path,
) -> Command {
    let mut cmd = rust.command(python);
    rust_toolchain::low_priority(&mut cmd);
    cmd.current_dir(stage)
        .arg("tools/prebuilt_game.py")
        .arg("build")
        .arg(out);
    if target == native_mods::Target::Server {
        cmd.arg("--server");
    }
    cmd.env("CARGO_TARGET_DIR", build_root().join("kit-target"))
        .env("CARGO_TERM_PROGRESS_WHEN", "always")
        .env("CARGO_TERM_PROGRESS_WIDTH", "100")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        // The stage is GitHub's snapshot, not a repository: this is the commit it holds.
        .env("HORIZON_SOURCE_COMMIT", commit);
    cmd
}

/// Whether `program` is here and does `args` without an error.
fn runs(program: &str, args: &[&str]) -> bool {
    use std::process::Stdio;
    crate::process::command(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Python 3.11 or newer, which the kit's build script needs (`tomllib`).
fn python() -> Result<PathBuf, String> {
    const NEW_ENOUGH: &str = "import sys, tomllib; sys.exit(sys.version_info < (3, 11))";
    ["python3", "python"]
        .into_iter()
        .find(|name| runs(name, &["-c", NEW_ENOUGH]))
        .map(PathBuf::from)
        .ok_or_else(|| {
            "Horizon Clean builds the native-mod kit itself, and that needs Python 3.11 or newer: \
             install Python and build again."
                .into()
        })
}

/// Whether `address`, a server's as the player listed it, is one of Horizon's: never asked for its
/// status, also when an upstream Horizon once put it in the list.
pub(crate) fn is_horizon_server(address: &str) -> bool {
    let site = ["playhorizon", ".dev"].concat();
    let host = address.trim().to_ascii_lowercase();
    let host = host
        .split(':')
        .next()
        .unwrap_or_default()
        .trim_end_matches('.');
    host == site || host.ends_with(&format!(".{site}"))
}

/// Refuses a built program that names a host of Horizon's website: Horizon Clean never contacts
/// Horizon's servers (FORK-AGENTS.md), and a merge could assemble one the source tripwire
/// (`launcher/tests/clean_privacy.rs`) can't see.
fn refuse_horizon_hosts(program: &Path) -> Result<(), String> {
    let site = ["playhorizon", ".dev"].concat();
    let bytes = fs::read(program).map_err(|e| format!("The built {}: {e}", program.display()))?;
    if bytes.windows(site.len()).any(|w| w == site.as_bytes()) {
        return Err(format!(
            "The built {} names {site}: it was not installed (FORK-AGENTS.md).",
            program.display()
        ));
    }
    Ok(())
}

/// Copies a built program into the version folder, keeping it executable.
fn copy_program(from: &Path, to: &Path) -> Result<(), String> {
    refuse_horizon_hosts(from)?;
    fs::copy(from, to).map_err(|e| format!("The built {}: {e}", from.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(to, fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// `version` becomes the selected version, and every instance pinned to a clean build plays it.
/// Instances on a release, a Nightly or a native build keep theirs.
fn follow(version: &str) -> Result<(), String> {
    let mut settings = backend::Settings::load();
    settings.selected = Some(version.to_owned());
    settings.save()?;
    for instance in instances::list() {
        if instance
            .version
            .as_deref()
            .is_some_and(|v| is_clean(v) && v != version)
        {
            instances::edit(&instance.id, |meta| meta.version = Some(version.to_owned()))?;
        }
    }
    Ok(())
}

/// After an Update, unless the player turned pruning off: the clean builds but `keep` and the
/// one installed before it (to go back to) are deleted, except those an instance plays and the
/// portable package's own (a link to its folder, never deleted from here).
fn prune(keep: &str) {
    let settings = backend::Settings::load();
    if !settings.auto_prune() {
        return;
    }
    let installed = backend::installed();
    let mut clean: Vec<&String> = installed.iter().filter(|v| is_clean(v)).collect();
    clean.sort_by_key(|v| {
        std::cmp::Reverse(
            fs::metadata(backend::version_dir(v).join(".installed"))
                .and_then(|m| m.modified())
                .ok(),
        )
    });
    let pinned: Vec<String> = instances::list()
        .into_iter()
        .filter_map(|i| i.version)
        .collect();
    let previous = clean.iter().find(|v| v.as_str() != keep).cloned();
    for version in clean {
        let linked = fs::symlink_metadata(backend::version_dir(version))
            .is_ok_and(|m| m.file_type().is_symlink());
        if version == keep || Some(version) == previous || linked || pinned.contains(version) {
            continue;
        }
        match backend::remove(version) {
            Ok(()) => eprintln!("Removed old Horizon Clean build {version}."),
            Err(e) => eprintln!("Could not remove old Horizon Clean build {version}: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_name_their_commit() {
        let commit = "160f5ae5c96e6b79fba79d6b3c6937fd4e1c2f69";
        assert_eq!(version_for(commit), "clean-160f5ae5c96e");
        assert!(is_clean(&version_for(commit)));
        assert!(is_clean("clean-4aa6854"));
        assert!(!is_clean("nightly-2026-10-28-0c02067"));
        assert!(!is_clean("v0.2.97"));
        assert!(!is_clean("native-abc"));
    }

    #[test]
    fn a_folder_says_its_commit_by_record_or_by_the_packages_line() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-clean-commit-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(commit_in(&dir), None);
        let commit = "160f5ae5c96e6b79fba79d6b3c6937fd4e1c2f69";
        // The portable package (PACKAGE_CLEAN.sh): no record, the line in `.installed`.
        fs::write(
            dir.join(".installed"),
            format!("Source base: 4aa6854a886183440256f4f4a4a9d1ed853227a1; clean fork {commit}\n"),
        )
        .unwrap();
        assert_eq!(commit_in(&dir).as_deref(), Some(commit));
        // Update's record wins; a record without a full commit is ignored.
        let other = "5bcef93771529d45596a766bdd6702b2c23a6342";
        fs::write(dir.join(RECORD), format!(r#"{{"commit":"{other}"}}"#)).unwrap();
        assert_eq!(commit_in(&dir).as_deref(), Some(other));
        fs::write(dir.join(RECORD), r#"{"commit":"5bcef93"}"#).unwrap();
        assert_eq!(commit_in(&dir).as_deref(), Some(commit));
        // An empty `.installed` (a release's) names nothing.
        fs::remove_file(dir.join(RECORD)).unwrap();
        fs::write(dir.join(".installed"), "").unwrap();
        assert_eq!(commit_in(&dir), None);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_launcher_is_named_by_its_upstream_base_and_commit() {
        let dir = std::env::temp_dir().join(format!(
            "horizon-clean-label-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();
        let commit = "160f5ae5c96e6b79fba79d6b3c6937fd4e1c2f69";
        // No CLEAN_VERSION (a snapshot from before it): still a clean label with the commit.
        assert_eq!(launcher_label(&dir, commit), "0.0.0-clean+160f5ae");
        fs::write(
            dir.join("CLEAN_VERSION"),
            "# comment\nupstream_commit=4aa6854a886183440256f4f4a4a9d1ed853227a1\nupstream_launcher=0.2.33\n",
        )
        .unwrap();
        assert_eq!(launcher_label(&dir, commit), "0.2.33-clean+160f5ae");
        fs::remove_dir_all(&dir).unwrap();
    }

    fn rust() -> Toolchain {
        Toolchain {
            dir: PathBuf::from("/rust"),
            host: rust_toolchain::host().expect("a host the launcher builds on"),
        }
    }

    fn words(cmd: &Command) -> String {
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect();
        args.join(" ")
    }

    fn env(cmd: &Command, key: &str) -> Option<String> {
        cmd.get_envs()
            .find(|(k, _)| *k == key)
            .and_then(|(_, v)| Some(v?.to_string_lossy().into_owned()))
    }

    #[test]
    fn the_build_compiles_the_release_folders_programs() {
        let commit = "160f5ae5c96e6b79fba79d6b3c6937fd4e1c2f69";
        let cmd = compile(&rust(), Path::new("/stage"), commit, Path::new("/target"));
        let line = words(&cmd);
        assert!(
            line.ends_with(
                "build --manifest-path /stage/Cargo.toml --locked --release \
                 -p horizon-official --bin horizon-official -p horizon-ctl --bin horizon-ctl \
                 -p horizon-prepare --bin horizon-prepare -p horizon-server --bin horizon-server"
            ),
            "{line}"
        );
        assert_eq!(env(&cmd, "CARGO_TARGET_DIR").as_deref(), Some("/target"));
        assert_eq!(env(&cmd, "HORIZON_GAME_BUILD_ID").as_deref(), Some(commit));
    }

    /// The kit comes from the commit's own source, by its own script: nothing is downloaded.
    #[test]
    fn the_kit_is_built_from_the_commits_own_source() {
        let commit = "160f5ae5c96e6b79fba79d6b3c6937fd4e1c2f69";
        let kit = |target| {
            kit_command(
                &rust(),
                Path::new("python3"),
                Path::new("/stage"),
                commit,
                target,
                Path::new("/kit"),
            )
        };
        let client = kit(native_mods::Target::Client);
        assert_eq!(words(&client), "tools/prebuilt_game.py build /kit");
        assert_eq!(client.get_current_dir(), Some(Path::new("/stage")));
        assert_eq!(
            env(&client, "HORIZON_SOURCE_COMMIT").as_deref(),
            Some(commit)
        );
        assert_eq!(
            words(&kit(native_mods::Target::Server)),
            "tools/prebuilt_game.py build /kit --server"
        );
    }

    #[test]
    fn horizons_own_servers_are_known_by_address() {
        let site = ["playhorizon", ".dev"].concat();
        for (address, theirs) in [
            (site.clone(), true),
            (format!("Play.{site}:25565"), true),
            (format!("play.{site}."), true),
            (format!("not{site}"), false),
            (format!("{site}.example.org"), false),
            ("mc.example.org".into(), false),
        ] {
            assert_eq!(is_horizon_server(&address), theirs, "{address}");
        }
    }

    #[test]
    fn only_a_branch_name_reaches_github() {
        for bad in ["", "main?x", "../../other/repo", "a b"] {
            assert!(latest(bad).unwrap_err().contains("branch name"), "{bad}");
        }
    }

    #[test]
    fn a_program_naming_horizons_site_is_not_installed() {
        let dir = std::env::temp_dir().join(format!("horizon-clean-refuse-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (bad, good) = (dir.join("bad"), dir.join("good"));
        // Spelled in pieces, as the tripwire wants.
        let site: &[u8] = &[
            b"\0https://cosmetics.".as_slice(),
            b"playhorizon",
            b".dev/v1\0",
        ]
        .concat();
        fs::write(&bad, site).unwrap();
        fs::write(&good, b"\0https://github.com/YKKULTRA/horizon-clean\0").unwrap();
        assert!(refuse_horizon_hosts(&bad).is_err());
        assert!(refuse_horizon_hosts(&good).is_ok());
        assert!(copy_program(&bad, &dir.join("copied")).is_err());
        assert!(!dir.join("copied").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
