//! Open and Share for saved performance captures (`.hzperf`): the Horizon layer's side of
//! `horizon_platform::hooks::perf::Captures`, registered by `horizon-official`. Saving is the
//! engine's and needs none of this. Nothing here runs on its own: Open and Share are buttons.
#![forbid(unsafe_code)]

mod local;
mod share;

use std::path::Path;
use std::sync::OnceLock;

use horizon_platform::hooks::{Hooks, perf::Captures};

pub use local::{Offer, offer};
pub use share::{CaptureSummary, UploadReply, fetch, share_saved, upload};

/// The captures hook, for `horizon_platform::hooks::register`.
pub static HOOKS: PerfShare = PerfShare;

pub struct PerfShare;

/// What `var` says, else nothing: Horizon Clean has no built-in viewer or upload service (both
/// were Horizon's website, which it never contacts; FORK-AGENTS.md).
fn env_only(var: &str) -> String {
    match std::env::var(var) {
        Ok(url) if !url.trim().is_empty() => url.trim().trim_end_matches('/').to_owned(),
        _ => String::new(),
    }
}

/// The viewer page: `HORIZON_PERF_VIEWER`, else "" (none; Open refuses).
pub fn viewer() -> &'static str {
    static VIEWER: OnceLock<String> = OnceLock::new();
    VIEWER.get_or_init(|| env_only("HORIZON_PERF_VIEWER"))
}

/// The upload API: `HORIZON_PERF_CAPTURES`, else "" (none; Share refuses).
pub fn captures_url() -> String {
    env_only("HORIZON_PERF_CAPTURES")
}

/// The system browser on `url`.
pub fn open_in_browser(url: &str) -> Result<(), String> {
    open::that_detached(url).map_err(|e| e.to_string())
}

impl Captures for PerfShare {
    fn viewer(&self) -> &str {
        viewer()
    }

    fn open(&self, file: &Path) -> Result<(), String> {
        let offer = offer(file, viewer())?;
        open_in_browser(&offer.url).inspect_err(|_| offer.cancel())
    }

    fn share(&self, file: &Path) -> Result<String, String> {
        share_saved(&captures_url(), file).map(|reply| reply.url)
    }
}

impl Hooks for PerfShare {
    fn captures(&self) -> Option<&dyn Captures> {
        Some(self)
    }
}
