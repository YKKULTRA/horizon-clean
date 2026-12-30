//! Horizon Clean's Update from source in the window (`clean_update`): the Versions page's row, the
//! Settings row, and what both show while it builds. The player's button, never on its own unless
//! "Install new versions automatically" is on.
use super::*;
use horizon_launcher::clean_update;

/// The switch's note, in both looks' Settings.
pub(crate) const AUTO_NOTE: &str = "Each time the launcher opens, it builds the newest Horizon Clean commit from source and switches to it. Off: only Update on the Versions page does.";

/// What the window knows of Update.
#[derive(Default)]
pub(crate) struct Clean {
    /// The step while it runs, when it started and the whole seconds last drawn.
    step: Option<String>,
    started: Option<(Instant, u64)>,
    /// How the last one ended.
    done: Option<Result<String, String>>,
    /// The newest commit of the fork's main a check found, and whether one is under way.
    latest: Option<Result<String, String>>,
    checking: bool,
}

impl Clean {
    pub(crate) fn busy(&self) -> bool {
        self.step.is_some()
    }

    /// Whether another second of a running Update is to be drawn.
    pub(crate) fn ticked(&mut self) -> bool {
        let Some((started, shown)) = &mut self.started else {
            return false;
        };
        let now = started.elapsed().as_secs();
        std::mem::replace(shown, now) != now
    }
}

impl Launcher {
    /// Update: the newest commit of the fork's main built from source, then selected. One build at
    /// a time: a native build uses the same cache.
    /// `auto`: the launcher's own, at its start (`clean_update::update`).
    pub(crate) fn update_clean(&mut self, auto: bool) {
        if self.clean.busy() || self.native_step.is_some() {
            return;
        }
        self.clean.done = None;
        self.clean.step = Some(clean_update::Step::Checking.label());
        self.clean.started = Some((Instant::now(), 0));
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let result = clean_update::update(clean_update::BRANCH, auto, |step| {
                let _ = tx.send(Msg::CleanProgress(step.label()));
            });
            let _ = tx.send(Msg::Clean(result));
        });
    }

    /// Check now: the newest commit of the fork's main, one GitHub request, nothing built.
    fn check_clean(&mut self) {
        if std::mem::replace(&mut self.clean.checking, true) {
            return;
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::CleanLatest(clean_update::latest(clean_update::BRANCH)));
        });
    }

    pub(crate) fn clean_progress(&mut self, step: String) {
        self.clean.step = Some(step);
    }

    pub(crate) fn clean_latest(&mut self, latest: Result<String, String>) {
        self.clean.checking = false;
        self.clean.latest = Some(latest);
    }

    pub(crate) fn clean_updated(&mut self, result: Result<clean_update::Updated, String>) {
        // A build's last step says how long it took.
        let last = self.clean.step.take();
        self.clean.started = None;
        // Update saved the selection: the window's settings follow it.
        self.settings.selected = Settings::load().selected;
        self.releases = Load::Ready(backend::local_releases());
        self.refresh_installed();
        self.reload_instances();
        self.clean.done = Some(match result {
            Ok(updated) => {
                // What it built is the newest commit: Settings says up to date.
                if let Some(commit) = clean_update::commit_of(updated.game.version()) {
                    self.clean.latest = Some(Ok(commit));
                }
                let game = match updated.game {
                    clean_update::Outcome::UpToDate(v) => {
                        format!("Up to date: {v} is the newest commit.")
                    }
                    clean_update::Outcome::Built(v) => {
                        format!("{v} is built and selected. {}", last.unwrap_or_default())
                    }
                };
                match updated.launcher {
                    // The launcher was rebuilt too: Settings offers the restart.
                    Some(Ok(label)) => {
                        self.self_update = SelfUpdate::Ready(label.clone());
                        Ok(format!(
                            "{game} The launcher was rebuilt as {label}: restart it to use it."
                        ))
                    }
                    Some(Err(e)) => Err(format!("{game} The launcher could not be rebuilt: {e}")),
                    None => Ok(game),
                }
            }
            Err(e) => Err(format!("Update failed: {e}")),
        });
    }

    /// The newest commit a check found, when the version in use was built from another.
    fn newer_clean(&self) -> Option<&String> {
        let latest = self.clean.latest.as_ref()?.as_ref().ok()?;
        // What an instance plays may be a native build on this version: the launcher's own
        // selection says which version is in use.
        let current = self
            .settings
            .selected
            .as_deref()
            .and_then(clean_update::commit_of);
        (current.as_ref() != Some(latest)).then_some(latest)
    }

    /// The Versions page's row: Update, what it is doing, and how the last one ended.
    pub(crate) fn clean_update_row(&self, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let status = match (&self.clean.step, &self.clean.done) {
            (Some(step), _) => div().text_color(t.accent).child(format!(
                "{step} - {}",
                clean_update::duration(
                    self.clean
                        .started
                        .map_or(0, |(started, _)| started.elapsed().as_secs())
                )
            )),
            (None, Some(Ok(done))) => div().text_color(t.success).child(done.clone()),
            (None, Some(Err(e))) => div().text_color(t.danger).child(e.clone()),
            (None, None) => div().child(format!(
                "Builds the newest commit of {} from source with the launcher's own Rust, then plays it. The first build takes a while; later ones compile only what changed.",
                clean_update::REPO
            )),
        };
        let right = (!self.clean.busy() && self.native_step.is_none()).then(|| {
            button("clean-update", "Update", Kind::Primary, &t)
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.update_clean(false);
                    cx.notify();
                }))
                .into_any_element()
        });
        index_row(
            0,
            "Horizon Clean",
            Some(status.into_any_element()),
            right,
            &t,
        )
    }

    /// Settings' Horizon row: the version in use, what a check of the fork's main found, and the
    /// button that follows from it.
    pub(crate) fn clean_settings(&self, cx: &mut Context<Self>) -> (String, Option<AnyElement>) {
        let t = self.theme;
        let in_use = self.selected().cloned().unwrap_or_else(|| "-".to_string());
        let newer = self.newer_clean();
        let status = match (&self.clean.step, self.clean.checking, &self.clean.latest) {
            (Some(step), _, _) => step.clone(),
            (None, true, _) => tr("Checking…").to_string(),
            (None, false, Some(Err(e))) => e.clone(),
            (None, false, Some(Ok(_))) => match newer {
                Some(commit) => format!(
                    "{in_use}  ·  {}",
                    trf(
                        "{version} available",
                        &[("version", &clean_update::version_for(commit))]
                    )
                ),
                None => format!("{in_use}  ·  {}", tr("Up to date")),
            },
            (None, false, None) => in_use,
        };
        let idle = !self.clean.busy() && self.native_step.is_none() && !self.clean.checking;
        let action = idle.then(|| {
            if newer.is_some() {
                button("settings-clean-update", "Update", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.update_clean(false);
                        cx.notify();
                    }))
                    .into_any_element()
            } else {
                button("settings-clean-check", "Check now", Kind::Secondary, &t)
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.check_clean();
                        cx.notify();
                    }))
                    .into_any_element()
            }
        });
        (status, action)
    }

    /// The Settings tile's dot.
    pub(crate) fn clean_tone(&self) -> glass_ui::Tone {
        if self.newer_clean().is_some() {
            glass_ui::Tone::Accent(glass_ui::look().accent_soft)
        } else if self.clean.busy() || self.clean.checking {
            glass_ui::Tone::Busy
        } else if matches!(self.clean.latest, Some(Err(_))) {
            glass_ui::Tone::Warn
        } else {
            glass_ui::Tone::Live
        }
    }

    /// Flips "Install new versions automatically": Update from source each time the launcher opens.
    pub(crate) fn toggle_auto_update_clean(&mut self) {
        self.settings.auto_update_clean = Some(!self.settings.auto_update_clean());
        self.save_settings();
    }
}
