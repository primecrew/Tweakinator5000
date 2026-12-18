//! Tweakinator 5000 (Windows 10 tweaks) - portable, admin-only GUI. Optional HTTPS check of GitHub Releases for app updates (off switch in Tweakinator.ini).
//! The UI also builds on Linux (with stubs) so screenshots can be taken under Xvfb.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod accounts;
mod browsers;
mod catalog;
mod help;
mod iconcache;
mod problem;
mod psgen;
mod tempclean;
mod theme;
mod update;
mod deskicons;

#[cfg(windows)]
mod onedrive;
#[cfg(windows)]
mod ops;
#[cfg(windows)]
mod sys;

#[cfg(not(windows))]
mod linux_stub;
#[cfg(not(windows))]
mod onedrive {
    pub use crate::linux_stub::onedrive::*;
}
#[cfg(not(windows))]
mod ops {
    pub use crate::linux_stub::ops::*;
}
#[cfg(not(windows))]
mod sys {
    pub use crate::linux_stub::sys::*;
}

fn screenshot_dir() -> Option<std::path::PathBuf> {
    let mut args = std::env::args();
    while let Some(a) = args.next() {
        if a == "--screenshot" {
            return args.next().map(std::path::PathBuf::from);
        }
    }
    None
}

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    {
        // Headless one-shot used by the SYSTEM task Win10Tweaks-RestoreWUKill: re-apply the Updates kill, no window.
        if std::env::args().any(|a| a == catalog::RESTORE_FLAG) {
            if sys::is_admin() {
                ops::headless_restore();
            }
            return Ok(());
        }
        // Headless one-shot used by the SYSTEM startup task Win10Tweaks-BootTempClean: delete all temp files, no window.
        if std::env::args().any(|a| a == tempclean::BOOT_FLAG) {
            if sys::is_admin() {
                let args: Vec<String> = std::env::args().collect();
                tempclean::boot_main(&args);
            }
            return Ok(());
        }
    }
    crate::update::delete_stale_old_exe();
    let shot = screenshot_dir();
    let admin = sys::is_admin();
    // The manifest already requests admin; this is the runtime fallback (e.g. manifest stripped).
    #[cfg(windows)]
    {
        if !admin && std::env::args().all(|a| a != "--no-elevate") && sys::relaunch_elevated() {
            return Ok(());
        }
    }
    let title = gui::APP_TITLE;
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title(title)
            .with_icon(std::sync::Arc::new(eframe::egui::IconData { rgba: gui::ICON_RGBA.to_vec(), width: 128, height: 128 }))
            .with_inner_size([1100.0, 1100.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(title, options, Box::new(move |cc| Ok(Box::new(gui::App::new(cc, admin, shot)))))
}

mod gui {

    use crate::catalog::*;
    use crate::ops::{self, ApplySummary, Log, Lvl, Msg, Opts, LOG_LEGEND};
    use crate::problem::{self, Problem};
    use crate::help;
    use crate::theme::{self, Look, Prefs};
    use crate::{deskicons, psgen, sys, update};
    use eframe::egui::{self, RichText};
    use std::collections::HashMap;
    use std::sync::atomic::AtomicBool;
    use std::sync::mpsc::{channel, Receiver};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    mod wizard {
        include!("wizard.rs");
    }
    use wizard::{After, OdAct, Step};

    mod tempui {
        include!("tempui.rs");
    }
    use tempui::TcAct;
    use crate::tempclean;

    mod browserui {
        include!("browserui.rs");
    }

    pub const APP_NAME: &str = "Tweakinator 5000";
    pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
    pub const APP_TITLE: &str = concat!("Tweakinator 5000 v", env!("CARGO_PKG_VERSION"));
    /// 128x128 RGBA (generated from assets/icon_src.png); embedded, never fetched at runtime.
    pub const ICON_RGBA: &[u8] = include_bytes!("../assets/icon_128.rgba");

    enum Pending {
        /// `skipped` = tweaks left out of Apply all because the launch check found them already applied.
        Apply { cats: Vec<Cat>, all: bool, skipped: Vec<Cat> },
        Revert { cats: Vec<Cat> },
        TempAllow,
        Od(OdAct),
        Tc(TcAct),
        Bc,
        QuickFix,
    }

    /// Duration presets for "Temporarily allow updates" (minutes; 0 = until Restore is clicked).
    const TEMP_PRESETS: [u32; 4] = [0, 30, 60, 120];

    fn preset_label(m: u32) -> String {
        if m == 0 { "until I click Restore".into() } else { format!("{m} minutes") }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum ShotPhase {
        Main,
        TabStart,
        TabExplorer,
        TabPrivacy,
        TabPrivacyLocal,
        TabCleanup,
        TabTools,
        QuickFixConfirm,
        DeskiconsCard,
        DeskiconsRestore,
        Help,
        HelpDeskicons,
        HelpLocalAccount,
        HelpInstallLocal,
        Tip,
        About,
        Preflight,
        ApplyAll,
        Summary,
        TempScan,
        TempConfirm,
        TempDone,
        TempAll,
        TempBootConfirm,
        TempBootPending,
        BrowserScan,
        BrowserConfirm,
        BrowserDone,
        ConfirmNew,
        HelpAdId,
        HelpBlackTaskbar,
        HelpLastActive,
        HelpMenuDelay,
        TabPrivacyAi,
        ConfirmAi,
        HelpAiHost,
        HelpUnifiedMemory,
        Done,
    }

    struct Shot {
        dir: std::path::PathBuf,
        phase: ShotPhase,
        frames: u32,
        waiting: bool,
    }

    pub struct App {
        admin: bool,
        os: String,
        sel: [bool; Cat::ALL.len()],
        opts: Opts,
        log: Vec<(Lvl, String, Option<String>)>,
        rx: Option<Receiver<Msg>>,
        status: String,
        confirm: Option<Pending>,
        preflight: sys::Preflight,
        summary: Option<ApplySummary>,
        /// Per-problem “Show details” state for the finished-summary window.
        summary_open: Vec<bool>,
        ack_updates: bool,
        ack_all: bool,
        prefs: Prefs,
        prefs_path: std::path::PathBuf,
        wheel: f32,
        temp: Option<ops::TempAllow>,
        temp_minutes: u32,
        icon: egui::TextureHandle,
        mismatch: Option<(String, String)>,
        od_open: bool,
        od_step: Step,
        od_scan: Arc<Mutex<Option<crate::onedrive::Scan>>>,
        od_prog: Arc<Mutex<crate::onedrive::Progress>>,
        od_cancel: Arc<AtomicBool>,
        od_override: bool,
        od_ack: bool,
        od_nav: bool,
        od_new_users: bool,
        od_after: Option<After>,
        help_open: bool,
        help_topic: &'static str,
        about_open: bool,
        shot_tip: bool,
        shot: Option<Shot>,
        shot_tc_scroll: bool,
        shot_deskicons_scroll: bool,
        tc_opts: tempclean::CleanOpts,
        tc_scan: Arc<Mutex<Option<tempclean::Report>>>,
        tc_result: Arc<Mutex<Option<tempclean::Report>>>,
        tc_pending: Option<tempclean::PendingInfo>,
        tc_ack: bool,
        tc_scheduled: bool,
        tc_boot: Option<tempclean::BootInfo>,
        tc_boot_prev: Option<(Vec<tempclean::Root>, Vec<(String, String)>, Vec<std::path::PathBuf>)>,
        bc_scan: Arc<Mutex<Option<crate::browsers::Scan>>>,
        bc_result: Arc<Mutex<Option<crate::browsers::CleanResult>>>,
        bc_sel: HashMap<String, bool>,
        bc_ack: bool,
        shot_bc_scroll: bool,
        shot_local_scroll: bool,
        shot_ai_scroll: bool,
        /// Read-only "already applied?" check (runs in the background).
        check_rx: Option<Receiver<Vec<(Cat, ops::CatCheck)>>>,
        check_started: Option<Instant>,
        check_launched: bool,
        recheck: bool,
        states: HashMap<Cat, ops::CatCheck>,
        /// The user ticked/unticked this box by hand, so the check leaves it alone.
        touched: [bool; Cat::ALL.len()],
        /// The check unticked this box (so it can tick it again if the tweak is later reverted).
        auto_off: [bool; Cat::ALL.len()],
        job: &'static str,
        tab: Tab,
        layout_name: String,
        layouts: Vec<deskicons::Layout>,
        /// Snapshot name waiting for a Restore confirm.
        layout_restore: Option<String>,
        upd: UpdateUi,
        upd_rx: Option<Receiver<UpdateMsg>>,
        upd_manual: bool,
        pending_update: bool,
    }

    enum UpdateUi {
        None,
        Checking,
        Available(update::Release),
        Failed(String),
        Current,
        Blocked(update::Release),
    }

    enum UpdateMsg {
        Outcome(update::CheckOutcome),
        Installed,
        Failed(String),
        OpenPage,
    }

    const SHORT_NOTE: &str = "Blocking Windows Update also blocks security / ESU patches";

    fn lvl_color(l: Lvl) -> egui::Color32 {
        let k = theme::t();
        match l {
            Lvl::Set | Lvl::Pass => k.ok,
            Lvl::Skip => k.muted,
            Lvl::Warn => k.warn,
            Lvl::Error | Lvl::Fail => k.err,
            Lvl::Info => k.info,
        }
    }

    fn shot_deskicons_layouts() -> Vec<deskicons::Layout> {
        // Intentionally different from the preview display (1920×1080, 1 monitor) so the Restore warning shows.
        vec![deskicons::Layout {
            name: "Saved layout 2026-11-01 10-00".into(),
            saved_at: "2026-11-01 10:00:00".into(),
            width: 1280,
            height: 720,
            monitors: 1,
        }]
    }

    impl App {
        pub fn new(cc: &eframe::CreationContext<'_>, admin: bool, shot_dir: Option<std::path::PathBuf>) -> Self {
            let (prefs, prefs_path) = Prefs::load_dir(&ops::root_dir());
            theme::install_fonts(&cc.egui_ctx);
            theme::apply(&cc.egui_ctx, &prefs);
            let mut a = App {
                admin,
                os: sys::os_summary(),
                sel: [true; Cat::ALL.len()],
                opts: Opts { restore_point: true, ..Default::default() },
                log: vec![],
                rx: None,
                status: "Idle".into(),
                confirm: None,
                preflight: sys::preflight(),
                summary: None,
                summary_open: vec![],
                ack_updates: false,
                ack_all: false,
                prefs,
                prefs_path,
                wheel: 0.0,
                temp: ops::temp_allow_state(),
                temp_minutes: 0,
                icon: cc.egui_ctx.load_texture("app-icon", egui::ColorImage::from_rgba_unmultiplied([128, 128], ICON_RGBA), egui::TextureOptions::LINEAR),
                mismatch: sys::user_mismatch(),
                od_open: false,
                od_step: Step::Welcome,
                od_scan: Arc::new(Mutex::new(None)),
                od_prog: Arc::new(Mutex::new(Default::default())),
                od_cancel: Arc::new(AtomicBool::new(false)),
                od_override: false,
                od_ack: false,
                od_nav: true,
                od_new_users: true,
                od_after: None,
                help_open: false,
                help_topic: help::ID_START,
                about_open: false,
                shot_tip: false,
                shot: shot_dir.map(|dir| Shot { dir, phase: ShotPhase::Main, frames: 0, waiting: false }),
                shot_tc_scroll: false,
                shot_deskicons_scroll: false,
                tc_opts: Default::default(),
                tc_scan: Arc::new(Mutex::new(None)),
                tc_result: Arc::new(Mutex::new(None)),
                tc_pending: tempclean::pending_status(),
                tc_ack: false,
                tc_scheduled: false,
                tc_boot: tempclean::boot_status(),
                tc_boot_prev: None,
                bc_scan: Arc::new(Mutex::new(None)),
                bc_result: Arc::new(Mutex::new(None)),
                bc_sel: HashMap::new(),
                bc_ack: false,
                shot_bc_scroll: false,
                shot_local_scroll: false,
                shot_ai_scroll: false,
                check_rx: None,
                check_started: None,
                check_launched: false,
                recheck: false,
                states: HashMap::new(),
                touched: [false; Cat::ALL.len()],
                auto_off: [false; Cat::ALL.len()],
                job: "",
                tab: Tab::Updates,
                layout_name: deskicons::default_name(),
                layouts: deskicons::list(),
                layout_restore: None,
                upd: UpdateUi::None,
                upd_rx: None,
                upd_manual: false,
                pending_update: false,
            };
            for (i, c) in Cat::ALL.iter().enumerate() {
                a.sel[i] = c.default_on();
            }
            a.push(Lvl::Info, format!("OS: {}", a.os));
            a.push(Lvl::Info, format!("Elevated: {}. State/logs: {}", admin, ops::root_dir().display()));
            a.push(Lvl::Info, "Nothing changes until you confirm. Verify is read-only. This app sends no telemetry. An optional GitHub check can look for a newer version of this app.");
            if let Some((me, who)) = a.mismatch.clone() {
                a.push(Lvl::Warn, format!("This app runs as {me}, but {who} is signed in to Windows. Per-user tweaks (HKCU, Desktop) and the OneDrive wizard would affect {me}, not {who}. The OneDrive wizard is locked; sign in as {who} with an admin account to use it."));
            }
            if !admin {
                a.push(Lvl::Error, "Not running as Administrator: Apply/Revert disabled. Right-click the exe > Run as administrator.");
            }
            if let Some(t) = &a.temp {
                a.push(Lvl::Warn, format!("UPDATES TEMPORARILY ALLOWED since {}. Click Restore update kill when done.", t.since));
            }
            if let Some(p) = a.tc_pending.clone() {
                if p.ran {
                    a.push(Lvl::Info, format!("Temp cleanup at restart: {} of {} files cleared, {} recovered (see Clean temp files).", tempclean::fmt_n(p.cleared_files), tempclean::fmt_n(p.files), tempclean::fmt_bytes(p.cleared_bytes)));
                } else {
                    a.push(Lvl::Info, format!("Temp cleanup is scheduled for the next restart: {} items ({}).", tempclean::fmt_n(p.items), tempclean::fmt_bytes(p.bytes)));
                }
            }
            if let Some(b) = a.tc_boot.clone() {
                match &b.ran_at {
                    Some(at) => a.push(Lvl::Info, format!("Delete all temp files ran at startup ({at}): {} files deleted, {} freed (see Clean temp files).", tempclean::fmt_n(b.deleted_files), tempclean::fmt_bytes(b.deleted_bytes))),
                    None => a.push(Lvl::Info, format!("Delete all temp files is set for the next restart (scheduled {}).", b.scheduled_at)),
                }
            }
            a
        }

        fn push(&mut self, l: Lvl, s: impl Into<String>) {
            self.log.push((l, s.into(), None));
        }

        fn busy(&self) -> bool {
            self.rx.is_some()
        }

        fn checking(&self) -> bool {
            self.check_rx.is_some()
        }

        /// Start the read-only check in a background thread. It never writes anything and never blocks the UI.
        fn start_check(&mut self, ctx: &egui::Context) {
            if self.checking() || self.busy() {
                self.recheck = true;
                return;
            }
            self.recheck = false;
            let (tx, rx) = channel();
            self.check_rx = Some(rx);
            self.check_started = Some(Instant::now());
            let admin = self.admin;
            let view = self.view();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(ops::check_states(admin, view));
                ctx.request_repaint();
            });
        }

        fn poll_check(&mut self) {
            let Some(rx) = &self.check_rx else { return };
            let mut got = None;
            match rx.try_recv() {
                Ok(v) => got = Some(v),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => got = Some(vec![]),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    // Safety net: never leave Apply disabled if a query hangs.
                    if self.check_started.is_some_and(|t| t.elapsed() > Duration::from_secs(120)) {
                        got = Some(
                            Cat::ALL
                                .iter()
                                .filter(|c| c.has_state())
                                .map(|c| (*c, ops::CatCheck { state: CatState::Unknown, summary: "The check took too long and was skipped.".into(), fails: vec![], unknowns: vec![] }))
                                .collect(),
                        );
                    }
                }
            }
            if let Some(v) = got {
                self.check_rx = None;
                self.check_started = None;
                self.apply_states(v);
            }
        }

        /// Store the result, untick what is fully applied (unless the user touched the box), and log one line.
        fn apply_states(&mut self, v: Vec<(Cat, ops::CatCheck)>) {
            self.states = v.into_iter().collect();
            let mut applied = vec![];
            let mut partial = vec![];
            let mut unknown = vec![];
            for (i, c) in Cat::ALL.iter().enumerate() {
                let Some(st) = self.states.get(c) else { continue };
                match st.state {
                    CatState::Applied => {
                        applied.push(c.short());
                        if !self.touched[i] {
                            self.sel[i] = false;
                            self.auto_off[i] = true;
                        }
                    }
                    other => {
                        if other == CatState::Partial {
                            partial.push(c.short());
                        } else if other == CatState::Unknown {
                            unknown.push(c.short());
                        }
                        if self.auto_off[i] && !self.touched[i] {
                            self.sel[i] = true;
                        }
                        self.auto_off[i] = false;
                    }
                }
            }
            let mut line = String::from("Checked what is already in place (read-only, nothing was changed). ");
            line.push_str(&if applied.is_empty() { "Already applied: none".to_string() } else { format!("Already applied (unticked): {}", applied.join(", ")) });
            if !partial.is_empty() {
                line.push_str(&format!(". Partly applied: {}", partial.join(", ")));
            }
            if !unknown.is_empty() {
                line.push_str(&format!(". Could not be fully checked: {}", unknown.join(", ")));
            }
            line.push('.');
            self.push(Lvl::Info, line);
        }

        /// (to apply, already applied). Cleanup and OneDrive have no state, so they are never skipped.
        fn split_applied(&self, cats: Vec<Cat>) -> (Vec<Cat>, Vec<Cat>) {
            cats.into_iter().fold((vec![], vec![]), |(mut go, mut skip), c| {
                if self.state_of(c) == Some(CatState::Applied) { skip.push(c) } else { go.push(c) }
                (go, skip)
            })
        }

        fn state_of(&self, c: Cat) -> Option<CatState> {
            self.states.get(&c).map(|s| s.state)
        }

        fn tag_visible(&self, c: Cat) -> bool {
            c.has_state() && (self.checking() || self.states.get(&c).is_some_and(|s| s.state != CatState::NotApplied))
        }

        /// The small tag under a tweak's checkbox. Cleanup and OneDrive never get one.
        fn state_tag(&self, ui: &mut egui::Ui, c: Cat) {
            if !c.has_state() {
                return;
            }
            let k = theme::t();
            if self.checking() {
                ui.spinner();
                ui.label(RichText::new("Checking…").small().color(k.muted));
                return;
            }
            let Some(st) = self.states.get(&c) else { return };
            let missing = |max: usize| {
                let mut m = st.fails.iter().take(max).cloned().collect::<Vec<_>>().join("; ");
                if st.fails.len() > max {
                    m.push_str(&format!("; and {} more", st.fails.len() - max));
                }
                m
            };
            match st.state {
                CatState::Applied => {
                    theme::pill(ui, "Already applied", k.pill_ok, &format!("{} Unticked for you. Tick it to apply it again anyway, or to revert it.", st.summary));
                }
                CatState::Partial => {
                    ui.vertical(|ui| {
                        theme::pill(ui, "Partly applied", k.pill_warn, &format!("{} Not in place: {}. Left ticked so Apply can finish the job.", st.summary, missing(8)));
                        ui.add(egui::Label::new(RichText::new(format!("Not in place: {}.", missing(8))).small().color(k.warn)).wrap());
                        if !st.unknowns.is_empty() {
                            let why = st.unknowns.iter().take(4).cloned().collect::<Vec<_>>().join("; ");
                            ui.add(egui::Label::new(RichText::new(format!("Could not be read: {}.", why)).small().color(k.muted)).wrap());
                        }
                    });
                }
                CatState::Unknown => {
                    let why = st.unknowns.iter().take(6).cloned().collect::<Vec<_>>().join("; ");
                    let more = if self.admin { "" } else { " Run the app as Administrator for a full check." };
                    ui.vertical(|ui| {
                        ui.label(RichText::new("Status unknown").small().color(k.muted)).on_hover_text(format!("{} Could not be read: {}.{more}", st.summary, why));
                        if !why.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("Could not be read: {}.", why)).small().color(k.muted)).wrap());
                        }
                    });
                }
                CatState::NotApplied => {}
            }
        }

        fn view(&self) -> ViewCtx {
            ViewCtx {
                build: sys::os_build(),
                expert: self.prefs.expert,
                home: sys::is_home_edition(),
                recall: sys::recall_present(),
                ai_host: sys::ai_host_present(),
                unified_memory: sys::unified_memory_present(),
                chrome: sys::chrome_card_present(),
                acrobat: sys::acrobat_card_present(),
            }
        }

        fn visible_now(&self) -> Vec<Cat> {
            let ctx = self.view();
            Cat::ALL.iter().copied().filter(|c| c.is_visible(ctx)).collect()
        }

        fn tab_cats(&self) -> Vec<(usize, Cat)> {
            let ctx = self.view();
            Cat::ALL
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, c)| c.tab() == self.tab && c.is_visible(ctx))
                .collect()
        }

        fn selected(&self) -> Vec<Cat> {
            let ctx = self.view();
            Cat::ALL.iter().zip(self.sel.iter()).filter(|(c, s)| **s && c.is_visible(ctx)).map(|(c, _)| *c).collect()
        }

        fn tc_busy(&self) -> bool {
            self.tc_scan.lock().map(|g| g.is_some()).unwrap_or(false)
                || self.tc_result.lock().map(|g| g.is_some() && self.job.starts_with("Clean")).unwrap_or(false)
        }

        fn update_blocked(&self) -> bool {
            self.busy() || self.tc_busy()
        }

        fn start_update_check(&mut self, ctx: &egui::Context, manual: bool) {
            if self.upd_rx.is_some() {
                return;
            }
            self.upd_manual = manual;
            self.upd = UpdateUi::Checking;
            let (tx, rx) = channel();
            self.upd_rx = Some(rx);
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let _ = tx.send(UpdateMsg::Outcome(update::check_now()));
                ctx.request_repaint();
            });
        }

        fn maybe_auto_update_check(&mut self, ctx: &egui::Context) {
            if self.shot.is_some() {
                return;
            }
            if !self.prefs.auto_check_updates {
                return;
            }
            if self.prefs.last_update_check == update::today() {
                return;
            }
            if matches!(self.upd, UpdateUi::Checking | UpdateUi::Available(_)) {
                return;
            }
            self.start_update_check(ctx, false);
        }

        fn poll_update(&mut self, ctx: &egui::Context) {
            let Some(rx) = &self.upd_rx else {
                if self.pending_update && !self.update_blocked() {
                    if let UpdateUi::Blocked(rel) = &self.upd {
                        self.upd = UpdateUi::Available(rel.clone());
                    }
                    self.pending_update = false;
                    self.begin_install_update(ctx);
                }
                return;
            };
            let mut got = None;
            match rx.try_recv() {
                Ok(m) => got = Some(m),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.upd_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
            let Some(m) = got else { return };
            self.upd_rx = None;
            let manual = self.upd_manual;
            match m {
                UpdateMsg::Outcome(update::CheckOutcome::Newer(rel)) => {
                    if !manual {
                        let mut p = self.prefs.clone();
                        p.last_update_check = update::today();
                        self.set_prefs(ctx, p);
                    }
                    if rel.tag == self.prefs.skip_version || format!("v{}", rel.tag.trim_start_matches('v')) == self.prefs.skip_version {
                        if manual {
                            self.upd = UpdateUi::Available(rel);
                        } else {
                            self.upd = UpdateUi::None;
                        }
                    } else {
                        self.upd = UpdateUi::Available(rel);
                    }
                }
                UpdateMsg::Outcome(update::CheckOutcome::Current) => {
                    if !manual {
                        let mut p = self.prefs.clone();
                        p.last_update_check = update::today();
                        self.set_prefs(ctx, p);
                        self.upd = UpdateUi::None;
                    } else {
                        self.upd = UpdateUi::Current;
                    }
                }
                UpdateMsg::Outcome(update::CheckOutcome::Failed(e)) => {
                    if !manual {
                        let mut p = self.prefs.clone();
                        p.last_update_check = update::today();
                        self.set_prefs(ctx, p);
                        self.upd = UpdateUi::None;
                    } else {
                        self.upd = UpdateUi::Failed(e);
                    }
                }
                UpdateMsg::Installed => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                UpdateMsg::OpenPage => {
                    let _ = sys::open_url(update::RELEASES_PAGE);
                    self.push(Lvl::Info, format!("Opened {} (this folder is not writable, so the update was not applied here).", update::RELEASES_PAGE));
                    self.upd = UpdateUi::None;
                }
                UpdateMsg::Failed(e) => {
                    self.upd = UpdateUi::Failed(e);
                }
            }
        }

        fn begin_install_update(&mut self, ctx: &egui::Context) {
            let UpdateUi::Available(rel) = &self.upd else { return };
            if self.update_blocked() {
                self.pending_update = true;
                let rel = rel.clone();
                self.upd = UpdateUi::Blocked(rel);
                self.push(Lvl::Info, "An Apply or Clean temp files pass is still running. The update will start when it finishes.");
                return;
            }
            let rel = rel.clone();
            let installed = update::is_installed_copy();
            let (tx, rx) = channel();
            self.upd_rx = Some(rx);
            self.upd = UpdateUi::Checking;
            self.status = "Downloading update…".into();
            let ctx2 = ctx.clone();
            std::thread::spawn(move || {
                let name = if installed { rel.setup_name() } else { rel.zip_name() };
                match update::download_and_verify(&rel, &name) {
                    Ok(path) => {
                        if installed {
                            match update::start_installer(&path) {
                                Ok(()) => { let _ = tx.send(UpdateMsg::Installed); }
                                Err(e) => { let _ = tx.send(UpdateMsg::Failed(e)); }
                            }
                        } else if !sys::folder_is_writable(std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| ".".into()).as_path()) {
                            let _ = tx.send(UpdateMsg::OpenPage);
                        } else {
                            match update::apply_portable_zip(&path) {
                                Ok(()) => { let _ = tx.send(UpdateMsg::Installed); }
                                Err(e) if e == "writable" => { let _ = tx.send(UpdateMsg::OpenPage); }
                                Err(e) => { let _ = tx.send(UpdateMsg::Failed(e)); }
                            }
                        }
                    }
                    Err(e) => { let _ = tx.send(UpdateMsg::Failed(e)); }
                }
                ctx2.request_repaint();
            });
        }


        fn set_prefs(&mut self, ctx: &egui::Context, p: Prefs) {
            if p != self.prefs {
                self.prefs = p;
                theme::apply(ctx, &self.prefs);
                self.prefs.save(&self.prefs_path);
            }
        }

        fn shortcuts(&mut self, ctx: &egui::Context) {
            let mut p = self.prefs.clone();
            ctx.input(|i| {
                if i.key_pressed(egui::Key::F1) {
                    // handled below; flag via help::open so we don't need a second borrow
                    help::open(help::ID_START);
                }
                if i.modifiers.command {
                    if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                        p.scale = theme::step(p.scale, true);
                    }
                    if i.key_pressed(egui::Key::Minus) {
                        p.scale = theme::step(p.scale, false);
                    }
                    if i.key_pressed(egui::Key::Num0) {
                        p.scale = 1.0;
                    }
                }
            });
            let zd = ctx.input(|i| i.zoom_delta());
            if (zd - 1.0).abs() > f32::EPSILON {
                self.wheel += zd.ln();
                if self.wheel.abs() >= 0.09 {
                    p.scale = theme::step(p.scale, self.wheel > 0.0);
                    self.wheel = 0.0;
                }
            }
            self.set_prefs(ctx, p);
        }

        fn open_logs(&self) {
            let d = ops::root_dir().join("Logs");
            let _ = std::fs::create_dir_all(&d);
            #[cfg(windows)]
            let _ = std::process::Command::new("explorer.exe").arg(&d).spawn();
            #[cfg(not(windows))]
            let _ = std::process::Command::new("xdg-open").arg(&d).spawn();
        }

        fn copy_powershell(&mut self, ctx: &egui::Context) {
            let s = psgen::generate(&self.selected(), self.opts);
            let n = s.lines().count();
            ctx.copy_text(s);
            self.push(Lvl::Info, format!("Copied generated PowerShell ({n} lines) for: {}. Paste into an elevated PowerShell.", self.selected().iter().map(|c| c.id()).collect::<Vec<_>>().join(", ")));
        }

        fn menu_bar(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            egui::TopBottomPanel::top("menu")
                .frame(egui::Frame::new().fill(k.bar_fill).inner_margin(egui::Margin::symmetric(8, 2)))
                .show(ctx, |ui| {
                    egui::menu::bar(ui, |ui| {
                        ui.menu_button("File", |ui| {
                            if ui.button("Copy PowerShell script").clicked() {
                                self.copy_powershell(ctx);
                                ui.close_menu();
                            }
                            if ui.button("Open logs folder").clicked() {
                                self.open_logs();
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Exit").clicked() {
                                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                                ui.close_menu();
                            }
                        });
                        ui.menu_button("View", |ui| {
                            ui.menu_button("Theme", |ui| {
                                let mut p = self.prefs.clone();
                                for l in Look::ALL {
                                    if ui.selectable_label(p.look == l, l.label()).clicked() {
                                        p.look = l;
                                        self.set_prefs(ctx, p.clone());
                                        ui.close_menu();
                                    }
                                }
                            });
                        });
                        ui.menu_button("Options", |ui| {
                            let mut p = self.prefs.clone();
                            if ui.checkbox(&mut p.expert, "Expert mode").changed() {
                                self.set_prefs(ctx, p.clone());
                            }
                            ui.label(egui::RichText::new("Off by default. Safety checks and confirmations stay on.").small().color(k.muted));
                            if ui.checkbox(&mut p.auto_check_updates, "Automatically check for updates").changed() {
                                self.set_prefs(ctx, p);
                            }
                            help::mark(ui, "At most once a day, the app checks GitHub Releases for a newer version. Nothing is installed until you click Update now. Off = no network use.", help::ID_UPDATER, self.prefs.expert);
                        });
                        ui.menu_button("Help", |ui| {
                            if ui.button("Help contents\tF1").clicked() {
                                self.help_topic = help::ID_START;
                                self.help_open = true;
                                ui.close_menu();
                            }
                            if ui.button("Check for updates…").clicked() {
                                ui.close_menu();
                                self.start_update_check(ctx, true);
                            }
                            if ui.button("About Tweakinator 5000…").clicked() {
                                self.about_open = true;
                                ui.close_menu();
                            }
                        });
                    });
                });
        }

        fn draw_shot_tip(&self, ctx: &egui::Context) {
            if !self.shot_tip {
                return;
            }
            let k = theme::t();
            // A tooltip-style bubble used only for the v1.3.0 screenshot of a circled-? tip.
            egui::Area::new(egui::Id::new("shot-tip"))
                .fixed_pos(egui::pos2(255.0, 168.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style())
                        .inner_margin(egui::Margin::same(8))
                        .show(ui, |ui| {
                            ui.set_max_width(320.0);
                            ui.add(egui::Label::new(egui::RichText::new(help::tip_for(Cat::Updates)).color(k.info)).wrap());
                        });
                });
        }

        fn tick_shot(&mut self, ctx: &egui::Context) {
            if self.shot.is_some() && self.checking() {
                ctx.request_repaint(); // screenshots wait for the read-only check to finish so the tags are visible
                return;
            }
            let Some(shot) = self.shot.as_mut() else { return };
            if shot.phase == ShotPhase::Done {
                return;
            }
            match shot.phase {
                ShotPhase::Main => {
                    self.tab = Tab::Updates;
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.summary = None;
                }
                ShotPhase::TabStart => {
                    self.tab = Tab::StartTaskbar;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                    self.summary = None;
                }
                ShotPhase::TabExplorer => {
                    self.tab = Tab::ExplorerDesktop;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                }
                ShotPhase::TabPrivacy => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                }
                ShotPhase::TabPrivacyLocal => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                    self.shot_local_scroll = true;
                }
                ShotPhase::TabCleanup => {
                    self.tab = Tab::Cleanup;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                    self.shot_tc_scroll = true;
                }
                ShotPhase::TabTools => {
                    self.tab = Tab::Tools;
                    self.layouts = deskicons::list();
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                }
                ShotPhase::QuickFixConfirm => {
                    self.tab = Tab::Tools;
                    self.layouts = deskicons::list();
                    self.help_open = false;
                    self.about_open = false;
                    self.summary = None;
                    self.confirm = Some(Pending::QuickFix);
                }
                ShotPhase::DeskiconsCard => {
                    self.tab = Tab::Tools;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                    self.summary = None;
                    self.layout_name = "Saved layout 2026-11-29 14-00".into();
                    self.layouts = shot_deskicons_layouts();
                    self.layout_restore = None;
                    self.shot_deskicons_scroll = true;
                }
                ShotPhase::DeskiconsRestore => {
                    self.tab = Tab::Tools;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                    self.summary = None;
                    self.layout_name = "Saved layout 2026-11-29 14-00".into();
                    self.layouts = shot_deskicons_layouts();
                    self.layout_restore = Some("Saved layout 2026-11-01 10-00".into());
                }
                ShotPhase::Help => {
                    self.help_open = true;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.layout_restore = None;
                    self.help_topic = help::ID_START;
                }
                ShotPhase::HelpDeskicons => {
                    self.tab = Tab::Tools;
                    self.help_open = true;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.layout_restore = None;
                    self.help_topic = help::ID_DESKICONS;
                }
                ShotPhase::HelpLocalAccount => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = true;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.help_topic = help::ID_LOCALACCOUNT;
                }
                ShotPhase::HelpInstallLocal => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = true;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.help_topic = help::ID_INSTALL_LOCAL;
                }
                ShotPhase::Tip => {
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = true;
                }
                ShotPhase::About => {
                    self.help_open = false;
                    self.about_open = true;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.summary = None;
                }
                ShotPhase::Preflight => {
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    if self.confirm.is_none() {
                        self.preflight = sys::preflight();
                        self.mismatch = self.preflight.mismatch.clone();
                        self.admin = self.preflight.elevated;
                        self.confirm = Some(Pending::Apply { cats: Cat::ALL.iter().copied().filter(|c| *c != Cat::Cleanup).collect(), all: false, skipped: vec![] });
                    }
                }
                ShotPhase::ApplyAll => {
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    if !matches!(self.confirm, Some(Pending::Apply { all: true, .. })) {
                        let applied = |c: &Cat| self.states.get(c).map(|s| s.state) == Some(CatState::Applied);
                        let skipped: Vec<Cat> = Cat::ALL.iter().copied().filter(|c| applied(c)).collect();
                        let cats: Vec<Cat> = Cat::ALL.iter().copied().filter(|c| !applied(c)).collect();
                        self.confirm = Some(Pending::Apply { cats, all: true, skipped });
                    }
                }
                ShotPhase::Summary => {
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    if self.summary.is_none() {
                        let p = Problem::format(
                            Cat::Copilot,
                            "Microsoft.Copilot_8wekyb3d8bbwe",
                            "couldn't remove",
                            "Remove-AppxPackage : Deployment failed with HRESULT: 0x80073CFA,
Removal failed. The package may be in use or is a part of Windows.
At line:1 char:1",
                        );
                        self.summary_open = vec![true];
                        self.summary = Some(ApplySummary {
                            title: "Apply finished".into(),
                            set: 47,
                            skip: 8,
                            errors: 1,
                            problems: vec![p],
                            next: None,
                        });
                    }
                }
                ShotPhase::TempScan | ShotPhase::TempConfirm | ShotPhase::TempDone => {
                    self.tab = Tab::Cleanup;
                    self.tc_opts.all = false;
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    if shot.frames < 2 {
                        self.shot_tc_scroll = true;
                    }
                    let phase = shot.phase;
                    let (scan, result) = tempui::shot_samples(phase == ShotPhase::TempDone);
                    if let Ok(mut g) = self.tc_scan.lock() {
                        *g = scan;
                    }
                    if let Ok(mut g) = self.tc_result.lock() {
                        *g = result;
                    }
                    if phase == ShotPhase::TempConfirm {
                        self.confirm = Some(Pending::Tc(TcAct::Clean));
                        self.tc_ack = true;
                    } else {
                        self.confirm = None;
                    }
                }
                ShotPhase::TempAll | ShotPhase::TempBootConfirm | ShotPhase::TempBootPending => {
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    self.tab = Tab::Cleanup;
                    if shot.frames < 2 {
                        self.shot_tc_scroll = true;
                    }
                    let phase = shot.phase;
                    self.tc_opts.all = true;
                    let (mut scan, _) = tempui::shot_samples(false);
                    if let Some(sc) = scan.as_mut() {
                        sc.opts = self.tc_opts.effective(self.prefs.expert);
                        for r in sc.roots.iter_mut() {
                            r.stats.eligible_files += r.stats.recent_files;
                            r.stats.eligible_bytes += r.stats.recent_bytes;
                            r.stats.recent_files = 0;
                            r.stats.recent_bytes = 0;
                        }
                    }
                    if let Ok(mut g) = self.tc_scan.lock() {
                        *g = scan.clone();
                    }
                    if let Ok(mut g) = self.tc_result.lock() {
                        *g = None;
                    }
                    self.tc_pending = None;
                    if phase == ShotPhase::TempBootPending {
                        self.tc_boot = Some(tempclean::BootInfo {
                            scheduled_at: "2026-12-01 09:52".into(),
                            roots: vec![r"C:\Users\You\AppData\Local\Temp".into(), r"C:\Windows\Temp".into()],
                            ..Default::default()
                        });
                        self.confirm = None;
                    } else {
                        self.tc_boot = None;
                    }
                    if phase == ShotPhase::TempBootConfirm {
                        if self.tc_boot_prev.is_none() {
                            let sc = scan.unwrap();
                            self.tc_boot_prev = Some((sc.roots.iter().map(|r| r.root.clone()).collect(), vec![], vec![]));
                        }
                        self.confirm = Some(Pending::Tc(TcAct::BootSchedule));
                        self.tc_ack = true;
                    } else if phase == ShotPhase::TempAll {
                        self.confirm = None;
                    }
                }
                ShotPhase::BrowserScan | ShotPhase::BrowserConfirm | ShotPhase::BrowserDone => {
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    self.tab = Tab::Cleanup;
                    self.tc_boot = None;
                    if shot.frames < 2 {
                        self.shot_bc_scroll = true;
                    }
                    let phase = shot.phase;
                    let (scan, res) = browserui::shot_samples(phase == ShotPhase::BrowserDone);
                    if let Ok(mut g) = self.bc_scan.lock() {
                        *g = Some(scan);
                    }
                    if let Ok(mut g) = self.bc_result.lock() {
                        *g = res;
                    }
                    if phase == ShotPhase::BrowserConfirm {
                        self.confirm = Some(Pending::Bc);
                        self.bc_ack = true;
                    } else {
                        self.confirm = None;
                    }
                }
                ShotPhase::ConfirmNew => {
                    self.tab = Tab::StartTaskbar;
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    let new_cats = vec![Cat::AdvertisingId, Cat::BlackTaskbar, Cat::MenuDelay, Cat::LastActiveClick];
                    if !matches!(&self.confirm, Some(Pending::Apply { cats, all: false, .. }) if *cats == new_cats) {
                        self.preflight = sys::preflight();
                        self.mismatch = self.preflight.mismatch.clone();
                        self.admin = self.preflight.elevated;
                        self.confirm = Some(Pending::Apply { cats: new_cats, all: false, skipped: vec![] });
                    }
                }
                ShotPhase::HelpAdId | ShotPhase::HelpBlackTaskbar | ShotPhase::HelpLastActive | ShotPhase::HelpMenuDelay => {
                    let (tab, topic) = match shot.phase {
                        ShotPhase::HelpAdId => (Tab::PrivacyClutter, help::ID_ADVERTISINGID),
                        ShotPhase::HelpBlackTaskbar => (Tab::StartTaskbar, help::ID_BLACKTASKBAR),
                        ShotPhase::HelpLastActive => (Tab::StartTaskbar, help::ID_LASTACTIVECLICK),
                        _ => (Tab::ExplorerDesktop, help::ID_MENUDELAY),
                    };
                    self.tab = tab;
                    self.help_open = true;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.help_topic = topic;
                }
                ShotPhase::TabPrivacyAi => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = false;
                    self.about_open = false;
                    self.confirm = None;
                    self.summary = None;
                    self.shot_ai_scroll = true;
                }
                ShotPhase::ConfirmAi => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = false;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.summary = None;
                    let new_cats = vec![Cat::AiHost, Cat::UnifiedMemory];
                    if !matches!(&self.confirm, Some(Pending::Apply { cats, all: false, .. }) if *cats == new_cats) {
                        self.preflight = sys::preflight();
                        self.mismatch = self.preflight.mismatch.clone();
                        self.admin = self.preflight.elevated;
                        self.confirm = Some(Pending::Apply { cats: new_cats, all: false, skipped: vec![] });
                    }
                }
                ShotPhase::HelpAiHost | ShotPhase::HelpUnifiedMemory => {
                    self.tab = Tab::PrivacyClutter;
                    self.help_open = true;
                    self.about_open = false;
                    self.shot_tip = false;
                    self.confirm = None;
                    self.help_topic = if shot.phase == ShotPhase::HelpAiHost { help::ID_AIHOST } else { help::ID_UNIFIEDMEMORY };
                }
                ShotPhase::Done => {}
            }
            let mut got = None;
            ctx.input(|i| {
                for ev in &i.events {
                    if let egui::Event::Screenshot { image, .. } = ev {
                        got = Some(image.clone());
                    }
                }
            });
            if let Some(image) = got {
                let name = match shot.phase {
                    ShotPhase::Main => "01-main-menu-bar.png",
                    ShotPhase::TabStart => "17-tab-start-taskbar.png",
                    ShotPhase::TabExplorer => "18-tab-explorer-desktop.png",
                    ShotPhase::TabPrivacy => "19-tab-privacy-clutter.png",
                    ShotPhase::TabPrivacyLocal => "35-tab-privacy-local-account.png",
                    ShotPhase::TabCleanup => "20-tab-cleanup.png",
                    ShotPhase::TabTools => "21-tab-tools.png",
                    ShotPhase::QuickFixConfirm => "22-quick-fix-icon-cache.png",
                    ShotPhase::DeskiconsCard => "23-tab-tools-deskicons.png",
                    ShotPhase::DeskiconsRestore => "24-deskicons-restore-confirm.png",
                    ShotPhase::Help => "02-help-window.png",
                    ShotPhase::HelpDeskicons => "26-help-deskicons.png",
                    ShotPhase::HelpLocalAccount => "33-help-local-account.png",
                    ShotPhase::HelpInstallLocal => "34-help-install-local-account.png",
                    ShotPhase::Tip => "03-help-tip.png",
                    ShotPhase::About => "04-about-popup.png",
                    ShotPhase::Preflight => "05-preflight-apply.png",
                    ShotPhase::ApplyAll => "15-apply-all-skipped.png",
                    ShotPhase::Summary => "06-apply-summary.png",
                    ShotPhase::TempScan => "07-clean-temp-scan.png",
                    ShotPhase::TempConfirm => "08-clean-temp-confirm.png",
                    ShotPhase::TempDone => "09-clean-temp-restart.png",
                    ShotPhase::TempAll => "27-clean-temp-delete-all.png",
                    ShotPhase::TempBootConfirm => "28-clean-temp-boot-confirm.png",
                    ShotPhase::TempBootPending => "29-clean-temp-boot-pending.png",
                    ShotPhase::BrowserScan => "30-browser-cache-scan.png",
                    ShotPhase::BrowserConfirm => "31-browser-cache-confirm.png",
                    ShotPhase::BrowserDone => "32-browser-cache-done.png",
                    ShotPhase::ConfirmNew => "36-apply-confirm-new-tweaks.png",
                    ShotPhase::HelpAdId => "37-help-advertising-id.png",
                    ShotPhase::HelpBlackTaskbar => "38-help-black-taskbar.png",
                    ShotPhase::HelpLastActive => "39-help-last-active-click.png",
                    ShotPhase::HelpMenuDelay => "40-help-faster-menus.png",
                    ShotPhase::TabPrivacyAi => "41-tab-privacy-ai-cards.png",
                    ShotPhase::ConfirmAi => "42-apply-confirm-ai-cards.png",
                    ShotPhase::HelpAiHost => "43-help-ai-components-host.png",
                    ShotPhase::HelpUnifiedMemory => "44-help-unified-memory.png",
                    ShotPhase::Done => "done.png",
                };
                let path = shot.dir.join(name);
                if let Err(e) = save_png(&path, &image) {
                    eprintln!("screenshot {}: {e}", path.display());
                } else {
                    eprintln!("wrote {}", path.display());
                }
                if shot.phase == ShotPhase::Main {
                    let p16 = shot.dir.join("16-tab-updates.png");
                    let _ = save_png(&p16, &image);
                    eprintln!("wrote {}", p16.display());
                }
                shot.phase = match shot.phase {
                    ShotPhase::Main => ShotPhase::TabStart,
                    ShotPhase::TabStart => ShotPhase::TabExplorer,
                    ShotPhase::TabExplorer => ShotPhase::TabPrivacy,
                    ShotPhase::TabPrivacy => ShotPhase::TabPrivacyLocal,
                    ShotPhase::TabPrivacyLocal => ShotPhase::TabCleanup,
                    ShotPhase::TabCleanup => ShotPhase::TabTools,
                    ShotPhase::TabTools => ShotPhase::QuickFixConfirm,
                    ShotPhase::QuickFixConfirm => ShotPhase::DeskiconsCard,
                    ShotPhase::DeskiconsCard => ShotPhase::DeskiconsRestore,
                    ShotPhase::DeskiconsRestore => ShotPhase::HelpDeskicons,
                    ShotPhase::HelpDeskicons => ShotPhase::HelpLocalAccount,
                    ShotPhase::HelpLocalAccount => ShotPhase::HelpInstallLocal,
                    ShotPhase::HelpInstallLocal => ShotPhase::Help,
                    ShotPhase::Help => ShotPhase::Tip,
                    ShotPhase::Tip => ShotPhase::About,
                    ShotPhase::About => ShotPhase::Preflight,
                    ShotPhase::Preflight => ShotPhase::ApplyAll,
                    ShotPhase::ApplyAll => ShotPhase::Summary,
                    ShotPhase::Summary => ShotPhase::TempScan,
                    ShotPhase::TempScan => ShotPhase::TempConfirm,
                    ShotPhase::TempConfirm => ShotPhase::TempDone,
                    ShotPhase::TempDone => ShotPhase::TempAll,
                    ShotPhase::TempAll => ShotPhase::TempBootConfirm,
                    ShotPhase::TempBootConfirm => ShotPhase::TempBootPending,
                    ShotPhase::TempBootPending => ShotPhase::BrowserScan,
                    ShotPhase::BrowserScan => ShotPhase::BrowserConfirm,
                    ShotPhase::BrowserConfirm => ShotPhase::BrowserDone,
                    ShotPhase::BrowserDone => ShotPhase::ConfirmNew,
                    ShotPhase::ConfirmNew => ShotPhase::HelpAdId,
                    ShotPhase::HelpAdId => ShotPhase::HelpBlackTaskbar,
                    ShotPhase::HelpBlackTaskbar => ShotPhase::HelpLastActive,
                    ShotPhase::HelpLastActive => ShotPhase::HelpMenuDelay,
                    ShotPhase::HelpMenuDelay => ShotPhase::TabPrivacyAi,
                    ShotPhase::TabPrivacyAi => ShotPhase::ConfirmAi,
                    ShotPhase::ConfirmAi => ShotPhase::HelpAiHost,
                    ShotPhase::HelpAiHost => ShotPhase::HelpUnifiedMemory,
                    ShotPhase::HelpUnifiedMemory | ShotPhase::Done => ShotPhase::Done,
                };
                shot.frames = 0;
                shot.waiting = false;
                if shot.phase == ShotPhase::Done {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ctx.request_repaint();
                return;
            }
            shot.frames = shot.frames.saturating_add(1);
            let need = match shot.phase {
                ShotPhase::TempScan => 40,
                ShotPhase::TabStart | ShotPhase::TabExplorer | ShotPhase::TabPrivacy | ShotPhase::TabPrivacyAi | ShotPhase::TabCleanup | ShotPhase::TabTools | ShotPhase::QuickFixConfirm | ShotPhase::DeskiconsCard | ShotPhase::DeskiconsRestore => 18,
                ShotPhase::HelpDeskicons | ShotPhase::HelpLocalAccount | ShotPhase::HelpInstallLocal | ShotPhase::HelpAdId | ShotPhase::HelpBlackTaskbar | ShotPhase::HelpLastActive | ShotPhase::HelpMenuDelay | ShotPhase::HelpAiHost | ShotPhase::HelpUnifiedMemory => 28,
                ShotPhase::TabPrivacyLocal => 22,
                ShotPhase::Preflight | ShotPhase::ApplyAll | ShotPhase::Summary | ShotPhase::TempConfirm | ShotPhase::TempDone | ShotPhase::ConfirmNew | ShotPhase::ConfirmAi => 18,
                ShotPhase::TempAll | ShotPhase::TempBootConfirm | ShotPhase::TempBootPending | ShotPhase::BrowserScan | ShotPhase::BrowserConfirm | ShotPhase::BrowserDone => 24,
                _ => 10,
            };
            if !shot.waiting && shot.frames >= need {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
                shot.waiting = true;
                shot.frames = 0;
            }
            ctx.request_repaint();
        }

        fn start<F>(&mut self, ctx: &egui::Context, name: &'static str, f: F)
        where
            F: FnOnce(&mut Log) + Send + 'static,
        {
            let (tx, rx) = channel();
            self.rx = Some(rx);
            self.job = name;
            self.status = format!("{name}: running...");
            self.push(Lvl::Info, format!("===== {name} ====="));
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let mut log = Log::new(tx, name);
                f(&mut log);
                ctx.request_repaint();
            });
        }

        fn poll(&mut self) {
            let mut finished = None;
            if let Some(rx) = &self.rx {
                while let Ok(m) = rx.try_recv() {
                    match m {
                        Msg::Line(l, s, d) => self.log.push((l, s, d)),
                        Msg::Done(s) => finished = Some(s),
                        Msg::Summary(sum) => {
                            self.summary_open = vec![self.prefs.expert; sum.problems.len()];
                            self.summary = Some(sum);
                        }
                    }
                }
            }
            if let Some(s) = finished {
                self.status = s;
                self.rx = None;
                if self.job != "Verify" && self.job != "IconCache" {
                    // Apply / Revert / Temporary allow / Restore changed settings: look again, and let the check
                    // untick whatever is now fully in place. Icon cache is a one-shot repair, not a tweak.
                    self.touched = [false; Cat::ALL.len()];
                    self.recheck = true;
                }
                self.temp = ops::temp_allow_state();
                self.tc_pending = tempclean::pending_status();
                self.tc_boot = tempclean::boot_status();
            }
        }

        fn local_account_status(&self, ui: &mut egui::Ui, expert: bool) {
            let k = theme::t();
            ui.add_space(2.0);
            ui.horizontal_wrapped(|ui| {
                ui.add_space(26.0);
                ui.add(egui::Label::new(RichText::new("Blocks Settings > Accounts > Your info > Sign in with a Microsoft account instead, so this Windows sign-in cannot be converted. The Microsoft Store, Xbox and OneDrive can still sign in to the app only. Accounts already linked to a Microsoft account can still sign in to Windows.").small().color(k.muted)).wrap());
            });
            let accounts = crate::accounts::list_accounts();
            if accounts.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(26.0);
                    ui.add(egui::Label::new(RichText::new("No user accounts could be listed (this check never reads the SAM database).").small().color(k.muted)).wrap());
                });
                return;
            }
            for a in &accounts {
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(26.0);
                    let mut line = a.headline();
                    // Own linked email is OK on the card, never in the headline helper used for logs.
                    if a.current {
                        if let Some(e) = a.email.as_deref() {
                            if a.kind == crate::accounts::Kind::Microsoft {
                                line = format!("This account ({}) is linked to a Microsoft account ({}).", a.name, e);
                            }
                        }
                    } else {
                        line = format!("• {} is {}.", a.name, a.kind.phrase());
                    }
                    let color = if a.kind == crate::accounts::Kind::Microsoft { k.warn } else { k.muted };
                    ui.add(egui::Label::new(RichText::new(line).small().color(color)).wrap());
                });
                if a.current && a.kind == crate::accounts::Kind::Microsoft {
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(26.0);
                        ui.add(egui::Label::new(RichText::new(crate::accounts::SWITCH_TO_LOCAL).small().color(k.muted)).wrap());
                    });
                }
            }
            let _ = expert;
        }

        fn describe(cats: &[Cat], o: Opts) -> Vec<String> {
            let mut v = vec![];
            for c in cats {
                let n = REG.iter().filter(|i| i.cat == *c).count();
                let extra = match c {
                    Cat::Cleanup => "stop wuauserv/bits; delete Download\\*, PostRebootEventCache.V2\\*, ReportingEvents.log; restart what was running".to_string(),
                    Cat::Updates if o.policy_only => "policy values only".into(),
                    Cat::Updates => format!("+ no-phone-home policies (DoNotConnect…, DisableWindowsUpdateAccess, WU pointed at {DEAD_WSUS}, DO mode 99); disable WaaSMedic/UpdateOrchestrator/WindowsUpdate tasks (using a built-in SYSTEM helper if Windows protects them); WaaSMedicSvc, uhssvc, UsoSvc, wuauserv -> Disabled + stopped; take ownership of the WaaSMedicSvc service registry KEY (not files) and deny SYSTEM writes to it; firewall outbound block rules {FW_PREFIX}*"),
                    Cat::Notifications => "disable task USO_UxBroker".into(),
                    Cat::Copilot => format!("kill Copilot processes; remove Appx Microsoft.Copilot{} (all users + provisioned); add Deprovisioned keys", if o.keep_m365 { "" } else { " + Microsoft.MicrosoftOfficeHub" }),
                    Cat::StartSearch => "turn off Bing and web results in Start search; local search of apps, settings and files stays on; sign out or restart Explorer to see the change".into(),
                    Cat::Scoobe => "turn off the Let's finish setting up your device (SCOOBE) prompts; related Spotlight suggestion values stay on that card".into(),
                    Cat::GodMode => format!("create {}\\{}", sys::desktop_dir().display(), GODMODE_NAME),
                    Cat::PinWin11 => format!("pin feature updates to the installed DisplayVersion ({})", sys::display_version()),
                    Cat::ExcludeDrivers => "ExcludeWUDriversInQualityUpdate=1 (quality updates will not include drivers)".into(),
                    Cat::PauseUpdates => "FlightSettingsMaxPauseDays=365 (then use Pause in Settings)".into(),
                    Cat::StartLeft => "TaskbarAl=0 (Start and taskbar icons on the left)".into(),
                    Cat::TaskbarSearch => "SearchboxTaskbarMode=0 (hide the taskbar search box)".into(),
                    Cat::ClassicMenu => "create two per-user InprocServer32 keys with an empty default (may break after a Windows update)".into(),
                    Cat::TaskView => "ShowTaskViewButton=0".into(),
                    Cat::StartReco => "Start_IrisRecommendations=0, Start_Layout=1, HideRecommendedSection=1 on 24H2+".into(),
                    Cat::TaskbarCombine => "TaskbarGlomLevel=2 and MMTaskbarGlomLevel=2 (Never combine)".into(),
                    Cat::EndTask => "TaskbarEndTask=1".into(),
                    Cat::SnapFlyout => "EnableSnapAssistFlyout=0".into(),
                    Cat::ExplorerThisPC => "LaunchTo=1, UseCompactMode=1, HideFileExt=0".into(),
                    Cat::ExplorerGallery => "unpin Home and Gallery from the Explorer navigation pane".into(),
                    Cat::ZipFolders => "per-user CompressedFolder CLSID override (system zip support is not deleted)".into(),
                    Cat::AccountNags => "Start_AccountNotifications=0; Windows Backup reminder toast off".into(),
                    Cat::LocalAccount => "NoConnectedUser=1 (block adding or switching this Windows sign-in to a Microsoft account; Store, Xbox and OneDrive can still sign in per app)".into(),
                    Cat::Recall => "AllowRecallEnablement=0, DisableAIDataAnalysis=1, DisableClickToDo=1".into(),
                    Cat::AdvertisingId => "AdvertisingInfo Enabled=0 and DisabledByGroupPolicy=1".into(),
                    Cat::BlackTaskbar => "dark Windows mode, accent color on the taskbar, transparency off, black accent (changes your current accent color; Revert puts it back)".into(),
                    Cat::MenuDelay => "MenuShowDelay=200 (Windows default 400); sign out to see it".into(),
                    Cat::LastActiveClick => "LastActiveClick=1 (click a taskbar button to open that app's last active window)".into(),
                    Cat::AiHost => "stop the WSAIFabricSvc service and set it to Manual (not Disabled); original start type saved; Recall, Click to Do and similar AI features may stop working".into(),
                    Cat::UnifiedMemory => "detection only: reports whether the unified-memory Settings handler is present; nothing is changed".into(),
                    Cat::ChromeAI => "18 Chrome policies under HKLM\\SOFTWARE\\Policies\\Google\\Chrome; Chrome then shows 'Managed by your organization'; the downloaded on-device AI model is deleted; websites using Chrome's built-in AI APIs get errors; visiting gemini.google.com is not blocked".into(),
                    Cat::EdgePdf => "ShowPDFDefaultRecommendationsEnabled=0 under HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge; restart Edge to see it; Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account".into(),
                    Cat::AcroTray => "end AcroTray.exe, remove its Run and Startup-folder entries, and block every relaunch of AcroTray.exe (Image File Execution Options redirect to the do-nothing systray.exe); AcroTray.exe itself is not renamed or deleted, so Windows Installer repair is not triggered; Acrobat itself is not changed".into(),
                    _ => String::new(),
                };
                let mut line = format!("• {}", c.title());
                if n > 0 {
                    line.push_str(&format!("  [{n} registry values]"));
                }
                if !extra.is_empty() {
                    line.push_str(&format!("  [{extra}]"));
                }
                v.push(line);
            }
            v
        }


        fn refresh_preflight(&mut self) {
            self.preflight = sys::preflight();
            self.mismatch = self.preflight.mismatch.clone();
            self.admin = self.preflight.elevated;
        }

        fn preflight_rows(&self, ui: &mut egui::Ui, offer_relaunch: bool) {
            let k = theme::t();
            let pf = &self.preflight;
            let row = |ui: &mut egui::Ui, color: egui::Color32, title: &str, body: &str, topic: &'static str| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(title).strong().color(color));
                    help::link(ui, topic);
                });
                if !body.is_empty() {
                    ui.add(egui::Label::new(RichText::new(body).small().color(k.muted)).wrap());
                }
            };

            if pf.elevated {
                row(ui, k.ok, "Running as administrator", "This app has the rights it needs to apply or revert tweaks.", help::ID_PREFLIGHT);
            } else {
                row(ui, k.err, "Not running as administrator", "Apply, Revert, Temporary allow, and the OneDrive wizard need administrator rights. The app usually asks for this when it starts.", help::ID_PREFLIGHT);
                if offer_relaunch {
                    if ui.add(theme::primary_button("Restart as administrator")).on_hover_text("Closes this window and asks Windows for administrator permission (UAC).").clicked() {
                        if sys::relaunch_elevated() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }
            }

            match pf.session_is_admin {
                Some(true) => row(ui, k.ok, "Signed-in account is an administrator", "The person signed in to Windows can approve the UAC prompt with their own account.", help::ID_PREFLIGHT),
                Some(false) => row(ui, k.warn, "Signed-in account is a standard user", "At the UAC prompt you will need the password of an administrator account. Per-user tweaks would then go to that administrator, not to the person sitting at the PC.", help::ID_PREFLIGHT),
                None => row(ui, k.info, "Could not check whether the signed-in account is an administrator", "", help::ID_PREFLIGHT),
            }

            row(ui, k.info, &pf.uac_label(), sys::Preflight::uac_summary(), help::ID_PREFLIGHT);

            match pf.tamper_on {
                Some(true) => row(ui, k.info, "Microsoft Defender Tamper Protection is on", "This does not block the tweaks this app makes.", help::ID_PREFLIGHT),
                Some(false) => row(ui, k.info, "Microsoft Defender Tamper Protection is off", "This does not affect what the app can do. The app never changes this setting.", help::ID_PREFLIGHT),
                None => row(ui, k.info, "Microsoft Defender Tamper Protection could not be read", "Usually this just means Defender is not installed, or the value was not present.", help::ID_PREFLIGHT),
            }
            if pf.third_party_av.is_empty() {
                row(ui, k.info, "No third-party antivirus detected", "Microsoft Defender is fine. A third-party product can sometimes block or quarantine this app.", help::ID_PREFLIGHT);
            } else {
                let names = pf.third_party_av.join(", ");
                row(ui, k.warn, &format!("Third-party antivirus detected: {names}"), "It may block or quarantine this app or the changes it writes. Consider adding Tweakinator5000.exe to that product's allow list (exclusions / whitelist) before you Apply. The app never changes your antivirus settings.", help::ID_PREFLIGHT);
            }

            if let Some((me, who)) = &pf.mismatch {
                row(ui, k.err, &format!("Running as {me}, not the signed-in user ({who})"), "Per-user tweaks (and the OneDrive wizard) would affect the elevated account, not the person sitting at the PC. The OneDrive wizard is locked. Close the app and start it again while signed in as that person, using an administrator account for them.", help::ID_PREFLIGHT);
            } else {
                row(ui, k.ok, "Elevated account matches the signed-in user", "Per-user tweaks will apply to the person sitting at the PC.", help::ID_PREFLIGHT);
            }

            if pf.reboot_pending.is_empty() {
                row(ui, k.ok, "No reboot is pending", "", help::ID_PREFLIGHT);
            } else {
                row(ui, k.warn, "A reboot is pending", &format!("{}. Finish the reboot first, then run this app again.", pf.reboot_pending.join("; ")), help::ID_PREFLIGHT);
            }

            if pf.windows11 {
                row(ui, k.ok, &format!("This is Windows 11 (build {})", pf.build), "Windows 11-only cards are shown; Windows 10-only cards (for example Block the Windows 11 upgrade) are hidden.", help::ID_PREFLIGHT);
            } else {
                row(ui, k.ok, &format!("This is Windows 10 (build {})", pf.build), "Windows 11-only cards are hidden. This toolkit is aimed at Windows 10 22H2 and at Windows 11.", help::ID_PREFLIGHT);
            }
        }


        fn preflight_alert_count(&self) -> usize {
            let p = &self.preflight;
            let mut n = 0;
            if !p.elevated { n += 1; }
            if p.session_is_admin == Some(false) { n += 1; }
            if p.mismatch.is_some() { n += 1; }
            if !p.reboot_pending.is_empty() { n += 1; }
            if !p.third_party_av.is_empty() { n += 1; }
            n
        }

        fn preflight_compact(&self, ui: &mut egui::Ui) {
            let k = theme::t();
            let p = &self.preflight;
            let n = self.preflight_alert_count();
            if n == 0 {
                ui.label(RichText::new("All checks look good.").strong().color(k.ok));
                ui.add(egui::Label::new(RichText::new("Running as administrator, no pending reboot. Click Apply selected… to see the full check before anything is written.").small().color(k.muted)).wrap());
            } else {
                ui.label(RichText::new(format!("{n} item(s) need your attention before you Apply.")).strong().color(k.warn));
                if !p.elevated {
                    ui.label(RichText::new("• Not running as administrator.").color(k.err));
                    if ui.add(theme::primary_button("Restart as administrator")).clicked() {
                        if sys::relaunch_elevated() {
                            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                    }
                }
                if p.session_is_admin == Some(false) {
                    ui.add(egui::Label::new(RichText::new("• The signed-in account is a standard user. You will need an administrator password at the UAC prompt.").color(k.warn)).wrap());
                }
                if let Some((me, who)) = &p.mismatch {
                    ui.add(egui::Label::new(RichText::new(format!("• Running as {me}, not the signed-in user ({who}). Per-user tweaks would go to the wrong account.")).color(k.err)).wrap());
                }
                if !p.reboot_pending.is_empty() {
                    ui.add(egui::Label::new(RichText::new(format!("• A reboot is pending: {}.", p.reboot_pending.join("; "))).color(k.warn)).wrap());
                }
                if p.windows11 {
                    ui.add(egui::Label::new(RichText::new(format!("• This is Windows 11 (build {}). Windows 11-only cards are shown.", p.build)).color(k.ok)).wrap());
                }
                if !p.third_party_av.is_empty() {
                    ui.add(egui::Label::new(RichText::new(format!("• Third-party antivirus detected ({}). It may block or quarantine this app — consider adding it to that product's allow list.", p.third_party_av.join(", "))).color(k.warn)).wrap());
                }
                ui.add(egui::Label::new(RichText::new("Click Apply selected… to see the full check. Nothing is changed automatically.").small().color(k.muted)).wrap());
            }
        }

        fn summary_window(&mut self, ctx: &egui::Context) {
            let Some(sum) = self.summary.clone() else { return };
            if self.summary_open.len() != sum.problems.len() {
                self.summary_open = vec![self.prefs.expert; sum.problems.len()];
            }
            let k = theme::t();
            let mut close = false;
            let mut stay = true;
            let mut copy = false;
            let mut open_logs = false;
            egui::Window::new(&sum.title)
                .open(&mut stay)
                .collapsible(false)
                .resizable(true)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(620.0)
                .show(ctx, |ui| {
                    if sum.errors == 0 {
                        ui.label(RichText::new("Everything worked.").heading().strong().color(k.ok));
                    } else {
                        let verb = if sum.errors == 1 { "needs" } else { "need" };
                        ui.label(RichText::new(format!("{} {verb} your attention.", problem::problems_phrase(sum.errors))).heading().strong().color(k.err));
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("{} changes made", sum.set)).color(k.ok));
                    ui.label(RichText::new(format!("{} already done (skipped)", sum.skip)).color(k.muted));
                    ui.label(RichText::new(problem::problems_phrase(sum.errors)).color(if sum.errors == 0 { k.ok } else { k.err }));
                    if !sum.problems.is_empty() {
                        ui.add_space(6.0);
                        ui.label(RichText::new("What went wrong").strong());
                        egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                            theme::scroll_inset(ui);
                            for (i, p) in sum.problems.iter().enumerate() {
                                ui.add(egui::Label::new(RichText::new(format!("• {}", p.plain)).color(k.err)).wrap());
                                if !p.tech.is_empty() && p.tech != p.plain {
                                    let open = self.summary_open.get(i).copied().unwrap_or(self.prefs.expert);
                                    let label = if open { "Hide details" } else { "Show details" };
                                    if ui.small_button(label).on_hover_text("Shows the raw technical message, the same text written to the log file.").clicked() {
                                        if let Some(slot) = self.summary_open.get_mut(i) {
                                            *slot = !open;
                                        }
                                    }
                                    if open {
                                        ui.add(egui::Label::new(RichText::new(&p.tech).small().monospace().color(k.muted)).wrap());
                                    }
                                }
                                ui.add_space(4.0);
                            }
                        });
                    }
                    ui.add_space(8.0);
                    let next = sum.next.as_deref().unwrap_or("Next: reboot this PC, then click Verify (read-only) to confirm everything stuck.");
                    ui.add(egui::Label::new(RichText::new(next).color(k.info)).wrap());
                    help::link(ui, help::ID_LOG_GUIDE);
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(theme::primary_button("Close")).clicked() {
                            close = true;
                        }
                        if ui.add(egui::Button::new("Open log folder").min_size(egui::vec2(140.0, 30.0))).on_hover_text(r"Opens C:\ProgramData\Win10Tweaks\Logs in File Explorer.").clicked() {
                            open_logs = true;
                        }
                        if !sum.problems.is_empty() {
                            if ui.add(egui::Button::new("Copy details").min_size(egui::vec2(120.0, 30.0))).on_hover_text("Copies the problem list, including the raw technical text, to the clipboard.").clicked() {
                                copy = true;
                            }
                        }
                    });
                });
            if copy {
                let t = sum.problems.iter().map(|p| p.copy_text()).collect::<Vec<_>>().join("\n\n");
                ctx.copy_text(t);
            }
            if open_logs {
                self.open_logs();
            }
            if close || !stay {
                self.summary = None;
                self.summary_open.clear();
            }
        }


        fn quickfix_card(&mut self, ui: &mut egui::Ui, expert: bool, busy: bool) {
            let k = theme::t();
            theme::card(ui, "Quick fixes", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Label::new(RichText::new("One-shot repairs. These are not tweaks: they are not part of Apply all, and there is no Verify or Revert for them.").color(k.muted)).wrap());
                    help::mark(ui, "Rebuilds the Windows icon cache used by Start tiles and shortcuts. Explorer restarts, so the taskbar and desktop may flicker and open File Explorer windows close.", help::ID_ICONCACHE, expert);
                    help::link(ui, help::ID_ICONCACHE);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Fix:");
                    let label = "Rebuild icon cache (missing Start tile/icons)";
                    let mut sel = 0usize;
                    egui::ComboBox::from_id_salt("quick-fix")
                        .selected_text(label)
                        .width(360.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut sel, 0, label);
                        });
                    if ui.add_enabled(!busy, theme::primary_button("Run…")).clicked() {
                        self.confirm = Some(Pending::QuickFix);
                    }
                });
                ui.add_space(4.0);
                ui.add(egui::Label::new(RichText::new(crate::iconcache::WHEN_TO_USE).color(k.muted)).wrap());
            });
        }

        fn quickfix_confirm_window(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            let (dir, warn) = sys::icon_cache_dir();
            let (mut go, mut close) = (false, false);
            egui::Window::new("Rebuild icon cache")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(620.0)
                .show(ctx, |ui| {
                    ui.add(egui::Label::new(RichText::new("Rebuild the icon cache for the signed-in account?").strong()).wrap());
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(format!("This deletes iconcache* files in:\n{}", dir.display())).color(k.muted)).wrap());
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new("Explorer will restart. The taskbar and desktop may flicker, and any open File Explorer windows will close.").strong().color(k.warn)).wrap());
                    ui.add_space(6.0);
                    ui.add(egui::Label::new(RichText::new(crate::iconcache::WHEN_TO_USE).color(k.muted)).wrap());
                    if let Some(w) = warn {
                        ui.add_space(6.0);
                        ui.add(egui::Label::new(RichText::new(w).color(k.warn)).wrap());
                    }
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(theme::primary_button("Rebuild and restart Explorer")).clicked() {
                            go = true;
                        }
                        if ui.add(egui::Button::new("Cancel").min_size(egui::vec2(90.0, 30.0))).clicked() {
                            close = true;
                        }
                    });
                });
            if go {
                self.start(ctx, "IconCache", ops::rebuild_icon_cache);
                close = true;
            }
            if close {
                self.confirm = None;
            }
        }

        fn deskicons_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, expert: bool, busy: bool) {
            let k = theme::t();
            theme::card(ui, "Desktop icon layout", |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::Label::new(RichText::new("Save a snapshot of icon positions on the desktop (read-only). Restore writes it back and can restart Explorer. Snapshots are stored in this account's local app data.").color(k.muted)).wrap());
                    help::mark(ui, "Save is read-only. If you just moved icons, press F5 on the desktop first so the snapshot has the newest positions. Restore asks for confirmation. You get a warning if the screen resolution or monitor count has changed.", help::ID_DESKICONS, expert);
                    help::link(ui, help::ID_DESKICONS);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Name:");
                    ui.add(egui::TextEdit::singleline(&mut self.layout_name).desired_width(260.0));
                    if ui.add_enabled(!busy, egui::Button::new("Save layout")).clicked() {
                        let name = if self.layout_name.trim().is_empty() { deskicons::default_name() } else { self.layout_name.trim().to_string() };
                        match deskicons::save(&name) {
                            Ok(l) => {
                                self.push(Lvl::Set, format!("Desktop layout \"{}\" saved ({}).", l.name, l.setup_label()));
                                self.layouts = deskicons::list();
                                self.layout_name = deskicons::default_name();
                            }
                            Err(e) => self.push(Lvl::Error, format!("Could not save the desktop layout: {e}")),
                        }
                    }
                });
                ui.add(egui::Label::new(RichText::new("If you just moved icons, press F5 on the desktop (or right-click the desktop and choose Refresh) before you Save, so the snapshot has the newest positions.").small().color(k.muted)).wrap());
                if self.layouts.is_empty() {
                    ui.label(RichText::new("No saved layouts yet.").color(k.muted));
                } else {
                    let layouts = self.layouts.clone();
                    for l in layouts {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{}  •  {}  •  {}", l.name, l.saved_at, l.setup_label()));
                            if ui.add_enabled(!busy, egui::Button::new("Restore…")).clicked() {
                                self.layout_restore = Some(l.name.clone());
                            }
                        });
                    }
                }
            });
            if let Some(name) = self.layout_restore.clone() {
                let differs = self.layouts.iter().find(|l| l.name == name).is_some_and(|l| l.resolution_differs());
                egui::Window::new("Restore desktop icon layout")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                    .show(ctx, |ui| {
                        ui.add(egui::Label::new(format!("Restore the snapshot \"{name}\"? This overwrites the current icon positions.")).wrap());
                        if differs {
                            ui.add(egui::Label::new(RichText::new("The current screen resolution or monitor count is different from when this snapshot was saved. The icons may not land where you expect.").color(k.warn)).wrap());
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Cancel").clicked() {
                                self.layout_restore = None;
                            }
                            if ui.add(theme::primary_button("Restore and restart Explorer")).clicked() {
                                match deskicons::restore(&name) {
                                    Ok(_) => {
                                        self.push(Lvl::Set, format!("Desktop layout \"{name}\" restored."));
                                        match sys::restart_explorer() {
                                            Ok(()) => self.push(Lvl::Set, "Explorer : running -> restarted so the icons can move."),
                                            Err(e) => self.push(Lvl::Warn, format!("The layout was written, but Explorer could not be restarted ({e}). Sign out or restart Explorer yourself.")),
                                        }
                                    }
                                    Err(e) => self.push(Lvl::Error, format!("Could not restore the desktop layout: {e}")),
                                }
                                self.layout_restore = None;
                            }
                        });
                    });
            }
        }

        fn update_banner(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            let title_current = "You already have the latest version.";
            match &self.upd {
                UpdateUi::None | UpdateUi::Checking => {
                    if matches!(self.upd, UpdateUi::Checking) {
                        egui::TopBottomPanel::top("upd-check").show(ctx, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Checking for updates…").color(k.muted));
                            });
                        });
                    }
                }
                UpdateUi::Current => {
                    egui::TopBottomPanel::top("upd-ok").show(ctx, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(format!("{title_current} ({})", update::CURRENT_VERSION)).color(k.ok));
                            if ui.small_button("Dismiss").clicked() {
                                self.upd = UpdateUi::None;
                            }
                        });
                    });
                }
                UpdateUi::Failed(e) => {
                    let e = e.clone();
                    egui::TopBottomPanel::top("upd-err").show(ctx, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::Label::new(RichText::new(format!("Could not check for updates: {e}")).color(k.err)).wrap());
                            if ui.small_button("Dismiss").clicked() {
                                self.upd = UpdateUi::None;
                            }
                            help::link(ui, help::ID_UPDATER);
                        });
                    });
                }
                UpdateUi::Blocked(rel) => {
                    let tag = rel.tag.clone();
                    egui::TopBottomPanel::top("upd-block").show(ctx, |ui| {
                        ui.add(egui::Label::new(RichText::new(format!("Update {tag} is ready and will start when the current Apply or Clean temp files pass finishes.")).color(k.warn)).wrap());
                    });
                }
                UpdateUi::Available(rel) => {
                    let tag = rel.tag.clone();
                    let body = rel.body.clone();
                    egui::TopBottomPanel::top("upd-avail").resizable(false).show(ctx, |ui| {
                        ui.add(egui::Label::new(RichText::new(format!("Version {tag} is available (you have {}).", update::CURRENT_VERSION)).strong()).wrap());
                        if !body.is_empty() {
                            egui::ScrollArea::vertical().max_height(120.0).show(ui, |ui| {
                                theme::scroll_inset(ui);
                                ui.add(egui::Label::new(RichText::new(&body).small().color(k.muted)).wrap());
                            });
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.add(theme::primary_button("Update now")).clicked() {
                                self.begin_install_update(ctx);
                            }
                            if ui.button("Skip this version").clicked() {
                                let mut p = self.prefs.clone();
                                p.skip_version = tag.clone();
                                self.set_prefs(ctx, p);
                                self.upd = UpdateUi::None;
                            }
                            if ui.button("Later").clicked() {
                                self.upd = UpdateUi::None;
                            }
                            help::link(ui, help::ID_UPDATER);
                        });
                    });
                }
            }
        }

        fn confirm_window(&mut self, ctx: &egui::Context) {
            let Some(p) = &self.confirm else { return };
            let (title, cats, all, is_apply, skipped) = match p {
                Pending::Apply { cats, all, skipped } => ("Confirm apply", cats.clone(), *all, true, skipped.clone()),
                Pending::Revert { cats } => ("Confirm revert", cats.clone(), false, false, vec![]),
                Pending::TempAllow => {
                    self.temp_confirm_window(ctx);
                    return;
                }
                Pending::Od(a) => {
                    let a = *a;
                    self.od_confirm(ctx, a);
                    return;
                }
                Pending::Tc(a) => {
                    let a = *a;
                    self.tc_confirm(ctx, a);
                    return;
                }
                Pending::Bc => {
                    self.bc_confirm(ctx);
                    return;
                }
                Pending::QuickFix => {
                    self.quickfix_confirm_window(ctx);
                    return;
                }
            };
            let k = theme::t();
            let shot_scroll = self.shot.as_ref().map_or(false, |s| matches!(s.phase, ShotPhase::ConfirmNew | ShotPhase::ConfirmAi));
            let mut close = false;
            let mut go = false;
            egui::Window::new(title)
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(760.0)
                .show(ctx, |ui| {
                    let mut ok = true;
                    egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                    theme::scroll_inset(ui);
                    if is_apply && !skipped.is_empty() {
                        let names = skipped.iter().map(|c| c.short()).collect::<Vec<_>>().join(", ");
                        ui.add(egui::Label::new(RichText::new(format!("✔ {} already applied, skipped: {names}. To apply one again anyway, tick it and use Apply selected.", skipped.len())).color(k.info)).wrap());
                    } else if is_apply && !all {
                        let again: Vec<&str> = cats.iter().filter(|c| self.state_of(**c) == Some(CatState::Applied)).map(|c| c.short()).collect();
                        if !again.is_empty() {
                            ui.add(egui::Label::new(RichText::new(format!("↻ {} already applied, but you ticked {}, so {} will be applied again: {}.", again.len(), if again.len() == 1 { "it" } else { "them" }, if again.len() == 1 { "it" } else { "they" }, again.join(", "))).color(k.info)).wrap());
                        }
                    }
                    if is_apply && (!skipped.is_empty() || !all) {
                        ui.add_space(4.0);
                    }
                    if is_apply && !shot_scroll {
                        ui.label(RichText::new("Pre-flight check (read-only — nothing here is changed)").strong());
                        help::link(ui, help::ID_PREFLIGHT);
                        ui.add_space(4.0);
                        theme::card(ui, "This PC", |ui| {
                            self.preflight_rows(ui, true);
                        });
                        ui.add_space(8.0);
                    }
                    let hdr = ui.label(if is_apply { "These changes will be made (each one is logged old → new):" } else { "These tweaks will be reverted to recorded originals (or Windows defaults):" });
                    if shot_scroll {
                        hdr.scroll_to_me(Some(egui::Align::TOP));
                    }
                    theme::card(ui, "", |ui| {
                        egui::ScrollArea::vertical().max_height(if shot_scroll { 420.0 } else { 220.0 }).show(ui, |ui| {
                            theme::scroll_inset(ui);
                            for l in Self::describe(&cats, self.opts) {
                                ui.add(egui::Label::new(RichText::new(l).monospace()).wrap());
                            }
                        });
                    });
                    if is_apply {
                        ui.label(RichText::new(if self.opts.restore_point { "✔ A System Restore point is created first." } else { "No restore point will be created (checkbox is off)." }).color(if self.opts.restore_point { k.ok } else { k.warn }));
                        if cats.contains(&Cat::Updates) {
                            ui.add(egui::Label::new(RichText::new(format!("⚠ {SECURITY_NOTE}")).color(k.warn)).wrap());
                            ui.checkbox(&mut self.ack_updates, "I understand Windows Update (including security/ESU patches) will be blocked");
                            ok &= self.ack_updates;
                        }
                        if all {
                            ui.checkbox(&mut self.ack_all, "Apply ALL tweaks listed above");
                            ok &= self.ack_all;
                        }
                    }
                    });
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        let b = if is_apply { theme::primary_button("Confirm apply") } else {
                            egui::Button::new(RichText::new("Confirm revert").strong().color(k.err)).stroke(egui::Stroke::new(1.5_f32, k.err)).min_size(egui::vec2(160.0_f32, 30.0_f32))
                        };
                        if ui.add_enabled(ok && self.admin, b).on_hover_text(if self.admin { "Apply these changes" } else { "Restart as administrator first (see the pre-flight check above)" }).clicked() {
                            go = true;
                        }
                        if ui.add(egui::Button::new("Cancel").min_size(egui::vec2(90.0, 30.0))).clicked() {
                            close = true;
                        }
                    });
                });
            if go {
                let o = self.opts;
                if is_apply {
                    self.start(ctx, "Apply", move |log| ops::apply(log, &cats, o));
                } else {
                    self.start(ctx, "Revert", move |log| ops::revert(log, &cats));
                }
                close = true;
            }
            if close {
                self.confirm = None;
                self.ack_updates = false;
                self.ack_all = false;
            }
        }

        fn temp_confirm_window(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            let (mut go, mut close) = (false, false);
            egui::Window::new("Temporarily allow updates")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .default_width(560.0)
                .show(ctx, |ui| {
                    ui.add(egui::Label::new(RichText::new(format!("Windows Update will be able to reach the internet until you restore the kill ({}).", preset_label(self.temp_minutes))).strong().color(k.warn)).wrap());
                    ui.add(egui::Label::new(RichText::new("Lifts only: no-connect / intranet-server policies, the Win10Tweaks-NoWU-* firewall rules, and wuauserv + UsoSvc. Automatic OS updates stay off (NoAutoUpdate=1), WaaSMedic stays disabled. Copilot / Spotlight / Win11 block are not touched.").color(k.muted)).wrap());
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if ui.add(theme::primary_button("Allow updates now")).clicked() {
                            go = true;
                        }
                        if ui.add(egui::Button::new("Cancel").min_size(egui::vec2(90.0, 30.0))).clicked() {
                            close = true;
                        }
                    });
                });
            if go {
                let m = (self.temp_minutes > 0).then_some(self.temp_minutes);
                self.start(ctx, "TempAllow", move |log| ops::temp_allow(log, m));
                close = true;
            }
            if close {
                self.confirm = None;
            }
        }

        fn restore_kill(&mut self, ctx: &egui::Context) {
            self.start(ctx, "RestoreKill", ops::restore_kill);
        }

        fn temp_left(&self) -> String {
            match self.temp.as_ref().and_then(|t| t.expires) {
                Some(e) => {
                    let secs = (e - chrono::Local::now().naive_local()).num_seconds().max(0);
                    let how = if self.temp.as_ref().is_some_and(|t| t.task) { "" } else { " - keep this app open" };
                    format!("auto-restore in {}:{:02}{how}", secs / 60, secs % 60)
                }
                None => "until you click Restore update kill".into(),
            }
        }

        fn header(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            egui::TopBottomPanel::top("top")
                .frame(egui::Frame::new().fill(k.bar_fill).inner_margin(egui::Margin::symmetric(14, 8)))
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let h = ui.text_style_height(&egui::TextStyle::Heading).max(28.0);
                        ui.add(egui::Image::new(&self.icon).fit_to_exact_size(egui::vec2(h + 4.0, h + 4.0))).on_hover_text(APP_TITLE);
                        ui.label(RichText::new(APP_NAME).heading().strong());
                        ui.label(RichText::new(format!("v{APP_VERSION}")).color(k.muted));
                        if self.admin {
                            theme::pill(ui, "ADMIN", k.pill_ok, "Running elevated (Administrator)");
                        } else {
                            theme::pill(ui, "NOT ELEVATED", k.pill_err, "Apply / Revert need Administrator. Right-click the exe > Run as administrator.");
                        }
                        if let Some((me, who)) = &self.mismatch {
                            theme::pill(ui, &format!("⚠ RUNNING AS {me}, NOT {who}"), k.pill_err, "The elevated account differs from the signed-in user. Per-user tweaks go to the elevated account; the OneDrive wizard is locked.");
                        }
                        if self.temp.is_some() {
                            let left = self.temp_left();
                            theme::pill(ui, &format!("UPDATES TEMPORARILY ALLOWED · {left}"), k.pill_err, "Windows Update can reach the internet. Click Restore update kill when your Store / WinGet updates are done.");
                        } else {
                            theme::pill(ui, "⚠ No updates = no security/ESU patches", k.pill_warn, SECURITY_NOTE);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut p = self.prefs.clone();
                            let r = ui.button("+").on_hover_text("Larger text (Ctrl +)");
                            if r.clicked() {
                                p.scale = theme::step(p.scale, true);
                            }
                            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Larger text"));
                            let r = ui.button(format!("{:.0} %", p.scale * 100.0)).on_hover_text("Reset text size (Ctrl 0)");
                            if r.clicked() {
                                p.scale = 1.0;
                            }
                            let r = ui.button("−").on_hover_text("Smaller text (Ctrl −)");
                            if r.clicked() {
                                p.scale = theme::step(p.scale, false);
                            }
                            r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Smaller text"));
                            ui.label(RichText::new("Text").color(k.muted));
                            self.set_prefs(ctx, p);
                        });
                    });
                    ui.label(RichText::new(&self.os).small().color(k.muted));
                });
        }

        fn status_bar(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            egui::TopBottomPanel::bottom("status")
                .frame(egui::Frame::new().fill(k.bar_fill).inner_margin(egui::Margin::symmetric(14, 5)))
                .show(ctx, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if self.busy() || self.checking() {
                            ui.spinner();
                        }
                        ui.label(if self.checking() && !self.busy() { "Checking what is already applied (read-only)…" } else { self.status.as_str() });
                        ui.label(RichText::new(format!("·  no telemetry · optional update check · {APP_TITLE} · logs in C:\\ProgramData\\Win10Tweaks\\Logs")).color(k.muted));
                    });
                });
        }

        fn log_panel(&mut self, ctx: &egui::Context) {
            let k = theme::t();
            let busy = self.busy();
            egui::TopBottomPanel::bottom("log")
                .resizable(true)
                .default_height(220.0)
                .min_height(120.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Log").strong().size(14.5));
                        ui.label(RichText::new("every key / service / task touched: old → new").color(k.muted));
                        help::link(ui, help::ID_LOG_GUIDE);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add_enabled(!busy, egui::Button::new("Clear")).clicked() {
                                self.log.clear();
                            }
                            if ui.button("Copy").clicked() {
                                let t: String = self.log.iter().map(|(l, s, d)| match d {
                                    Some(det) => format!("[{}] {} ({})\n", l.tag(), s, det),
                                    None => format!("[{}] {}\n", l.tag(), s),
                                }).collect();
                                ui.ctx().copy_text(t);
                            }
                            if ui.button("Open logs folder").clicked() {
                                self.open_logs();
                            }
                            let mut p = self.prefs.clone();
                            egui::ComboBox::from_id_salt("mono")
                                .selected_text(format!("Log {:.0} %", p.mono * 100.0))
                                .show_ui(ui, |ui| {
                                    for m in theme::MONO_STEPS {
                                        ui.selectable_value(&mut p.mono, m, format!("{:.0} %", m * 100.0));
                                    }
                                })
                                .response
                                .on_hover_text("Log text size (relative to body text)");
                            self.set_prefs(ui.ctx(), p);
                        });
                    });
                    if !self.prefs.expert {
                        ui.add(egui::Label::new(RichText::new(LOG_LEGEND).small().color(k.muted)).wrap());
                    }
                    let expert = self.prefs.expert;
                    egui::Frame::new()
                        .fill(k.log_fill)
                        .stroke(egui::Stroke::new(1.0_f32, k.card_stroke))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            egui::ScrollArea::both().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                                theme::scroll_inset(ui);
                                for (l, s, d) in &self.log {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(RichText::new(format!("[{:<5}] {}", l.tag(), s)).monospace().color(lvl_color(*l)));
                                        if expert {
                                            if let Some(det) = d {
                                                ui.label(RichText::new(det).monospace().color(k.muted));
                                            }
                                        }
                                    });
                                }
                            });
                        });
                });
        }
    }

    impl eframe::App for App {
        fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
            theme::begin_frame(ctx, &self.prefs);
            self.shortcuts(ctx);
            self.poll();
            self.poll_check();
            if !self.check_launched {
                self.check_launched = true;
                self.start_check(ctx);
            } else if self.recheck && !self.busy() && !self.checking() {
                self.start_check(ctx);
            }
            if self.checking() {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
            if self.busy() || self.od_after.is_some() {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
            if let Some(t) = &self.temp {
                if t.expires.is_some() {
                    ctx.request_repaint_after(std::time::Duration::from_secs(1));
                }
                if ops::temp_expired(t) && self.admin && !self.busy() && self.confirm.is_none() {
                    self.push(Lvl::Warn, "Temporary update allow expired: restoring the update kill now.");
                    self.restore_kill(ctx);
                }
            }
            if let Some(id) = help::take() {
                self.help_topic = id;
                self.help_open = true;
            }
            let busy = self.busy();
            let can_change = self.admin && !busy && self.confirm.is_none();
            let k = theme::t();
            let expert = self.prefs.expert;

            self.poll_update(ctx);
            self.maybe_auto_update_check(ctx);
            self.menu_bar(ctx);
            self.update_banner(ctx);
            self.header(ctx);
            self.status_bar(ctx);
            self.log_panel(ctx);

            egui::SidePanel::left("left").resizable(true).default_width(470.0).min_width(320.0).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        for t in Tab::ALL {
                            let sel = self.tab == t;
                            if ui.selectable_label(sel, t.label()).clicked() {
                                self.tab = t;
                                if t == Tab::Tools {
                                    self.layouts = deskicons::list();
                                }
                            }
                        }
                    });
                    ui.add_space(4.0);
                    theme::card(ui, self.tab.label(), |ui| {
                        let rows = self.tab_cats();
                        if rows.is_empty() && self.tab != Tab::Tools && self.tab != Tab::Cleanup {
                            ui.label(RichText::new("No tweaks on this tab apply to this Windows version.").color(k.muted));
                        }
                        for (i, c) in rows {
                            ui.horizontal_wrapped(|ui| {
                                if ui.add_enabled(!busy, egui::Checkbox::new(&mut self.sel[i], c.title())).changed() {
                                    self.touched[i] = true;
                                    self.auto_off[i] = false;
                                }
                                help::mark(ui, help::tip_for(c), help::id_for(c), expert);
                                help::link(ui, help::id_for(c));
                            });
                            if c.is_windows_11_only() || c.may_break() {
                                ui.horizontal(|ui| {
                                    ui.add_space(26.0);
                                    if c.is_windows_11_only() {
                                        theme::pill(ui, "Windows 11", k.pill_ok, "This card is for Windows 11 (build 22000 or later). It is hidden on Windows 10.");
                                    }
                                    if c.may_break() {
                                        theme::pill(ui, "May break", k.pill_warn, "Unofficial. A Windows update may stop this from working.");
                                    }
                                });
                            }
                            if c.warns_home_ignored() && sys::is_home_edition() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("This PC is Home: the official version pin may be ignored.").small().color(k.warn)).wrap());
                                });
                            }
                            if c == Cat::PinWin11 && sys::display_version().eq_ignore_ascii_case("24H2") {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("24H2 Home/Pro ended updates on 13 October 2026. Pinning 24H2 does not invent security updates.").small().color(k.warn)).wrap());
                                });
                            }
                            if c == Cat::AiHost {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("Stops the service and sets it to Manual, never Disabled. Recall, Click to Do, semantic search and similar AI features may stop working. Windows may start it again, and an update may reset it; Apply again if so.").small().color(k.warn)).wrap());
                                });
                            }
                            if c == Cat::ChromeAI {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("Chrome will show 'Managed by your organization' while these policies are set (Revert removes it). The downloaded on-device AI model is deleted. Websites that use Chrome's built-in AI APIs will get errors. Visiting gemini.google.com on the web is not blocked.").small().color(k.warn)).wrap());
                                });
                            }
                            if c == Cat::EdgePdf {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("Sets Edge's policy ShowPDFDefaultRecommendationsEnabled to 0. Restart Edge to see it. Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account.").small().color(k.muted)).wrap());
                                });
                            }
                            if c == Cat::AcroTray {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("Ends AcroTray.exe, removes its startup entries and blocks it from starting again, even if an Adobe update puts the entry back. AcroTray.exe is not renamed or deleted, so Windows Installer repair is not triggered. Acrobat still opens, views and prints PDFs. Features that use the tray helper may not work while it is blocked.").small().color(k.muted)).wrap());
                                });
                            }
                            if c == Cat::UnifiedMemory {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    let dll = sys::unified_memory_dll();
                                    let txt = match &dll {
                                        Some(p) => format!("Detected: {p} is present. Detection only: where the setting is stored is not documented, so its value is not read and nothing is changed."),
                                        None => "Not detected. Detection only; nothing is changed.".to_string(),
                                    };
                                    ui.add(egui::Label::new(RichText::new(txt).small().color(k.muted)).wrap());
                                });
                            }
                            if c == Cat::BlackTaskbar {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("Changes your accent color. Revert puts your original colors back.").small().color(k.muted)).wrap());
                                });
                            }
                            if c == Cat::LastActiveClick && sys::is_windows_11() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("Some Windows 11 builds ignore this setting. Verify shows a warning rather than a failure.").small().color(k.warn)).wrap());
                                });
                            }
                            if c == Cat::Updates && sys::is_windows_11() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("High risk on Windows 11: this also blocks monthly security updates. The version pin is the usual choice.").small().color(k.warn)).wrap());
                                });
                            }
                            if c == Cat::ZipFolders && sys::archive_app_registered().is_none() {
                                ui.horizontal_wrapped(|ui| {
                                    ui.add_space(26.0);
                                    ui.add(egui::Label::new(RichText::new("No other archive app is registered. You may have no way to open .zip files until you install one.").small().color(k.warn)).wrap());
                                });
                            }
                            if self.tag_visible(c) {
                                ui.horizontal(|ui| {
                                    ui.add_space(26.0);
                                    self.state_tag(ui, c);
                                });
                            }
                            if c == Cat::AiHost && self.shot_ai_scroll {
                                ui.scroll_to_cursor(Some(egui::Align::TOP));
                                self.shot_ai_scroll = false;
                            }
                            if c == Cat::LocalAccount {
                                let r = ui.scope(|ui| self.local_account_status(ui, expert)).response;
                                if self.shot_local_scroll {
                                    r.scroll_to_me(Some(egui::Align::BOTTOM));
                                    self.shot_local_scroll = false;
                                }
                            }
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.add_enabled(!busy, egui::Button::new("Select all").small()).clicked() {
                                let ctxv = self.view();
                                for (i, c) in Cat::ALL.iter().enumerate() {
                                    if c.tab() == self.tab && c.is_visible(ctxv) {
                                        self.sel[i] = true;
                                        self.touched[i] = true;
                                        self.auto_off[i] = false;
                                    }
                                }
                            }
                            if ui.add_enabled(!busy, egui::Button::new("None").small()).clicked() {
                                for (i, c) in Cat::ALL.iter().enumerate() {
                                    if c.tab() == self.tab {
                                        self.sel[i] = false;
                                        self.touched[i] = true;
                                        self.auto_off[i] = false;
                                    }
                                }
                            }
                            if ui.add_enabled(!busy && !self.checking(), egui::Button::new("Re-check").small()).on_hover_text("Look again at which tweaks are already in place and untick the ones that are. Read-only: changes nothing.").clicked() {
                                self.touched = [false; Cat::ALL.len()];
                                self.start_check(ctx);
                            }
                            help::mark(ui, "Reads your current settings (read-only) and unticks tweaks that are already fully in place. Tick one again to re-apply it.", help::ID_ACTIONS, expert);
                        });
                    });
                    if self.tab == Tab::Cleanup {
                        let r = ui.scope(|ui| self.tc_card(ui, ctx)).response;
                        if self.shot_tc_scroll {
                            r.scroll_to_me(Some(egui::Align::Min));
                            self.shot_tc_scroll = false;
                        }
                        let r = ui.scope(|ui| self.bc_card(ui, ctx)).response;
                        if self.shot_bc_scroll {
                            r.scroll_to_me(Some(egui::Align::Min));
                            self.shot_bc_scroll = false;
                        }
                    }
                    if self.tab == Tab::Tools {
                        self.quickfix_card(ui, expert, busy);
                        let r = ui.scope(|ui| self.deskicons_card(ui, ctx, expert, busy)).response;
                        if self.shot_deskicons_scroll {
                            r.scroll_to_me(Some(egui::Align::Min));
                            self.shot_deskicons_scroll = false;
                        }
                        theme::card(ui, "OneDrive removal wizard", |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.add(egui::Label::new(RichText::new("Step by step: make sure your files are on this PC, stop OneDrive syncing, then remove it. Your files are never deleted. Not part of Apply all.").color(k.muted)).wrap());
                                help::mark(ui, "A guided wizard. Your files are never deleted. The wizard is not part of Apply all.", help::ID_ONEDRIVE, expert);
                                help::link(ui, help::ID_ONEDRIVE);
                            });
                            ui.horizontal_wrapped(|ui| {
                                if ui.add_enabled(!self.od_open, theme::primary_button("Open OneDrive wizard…")).clicked() {
                                    self.od_open = true;
                                    if self.od_step == Step::Done {
                                        self.od_step = Step::Check;
                                    }
                                }
                                if self.mismatch.is_some() {
                                    ui.label(RichText::new("Locked: wrong account (see header).").color(k.err));
                                }
                            });
                        });
                        theme::card(ui, "PowerShell fallback", |ui| {
                            ui.horizontal_wrapped(|ui| {
                                help::mark(ui, "Puts an equivalent script on the clipboard, or writes the full script kit next to the exe. The pasted script does not record originals; use Revert in the app to undo.", help::ID_PS, expert);
                                help::link(ui, help::ID_PS);
                                if ui.button("Copy PowerShell (selected)").clicked() {
                                    self.copy_powershell(ctx);
                                }
                                if ui.button("Copy Apply-All-Tweaks.ps1").clicked() {
                                    ctx.copy_text(psgen::KIT[1].1.to_string());
                                    self.push(Lvl::Info, "Copied Apply-All-Tweaks.ps1 (needs the scripts\\ folder: use Export PS kit).");
                                }
                                if ui.button("Export PS kit next to exe").clicked() {
                                    let dir = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_else(|| ".".into());
                                    match psgen::export_kit(&dir) {
                                        Ok(p) => self.push(Lvl::Set, format!("PowerShell kit : <absent> -> written to {}", p.display())),
                                        Err(e) => self.push(Lvl::Error, format!("Export failed: {e}")),
                                    }
                                }
                            });
                        });
                    }
                    theme::card(ui, "Apply options", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.opts.restore_point, "Create System Restore point before Apply (recommended)");
                            help::mark(ui, "Creates a Windows System Restore point first. If this is ticked and the restore point cannot be created, Apply stops and nothing else is written.", help::ID_OPTIONS, expert);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.opts.policy_only, "Updates: policy values only (leave services/tasks)");
                            help::mark(ui, "A lighter update kill: writes the basic policies only, and leaves services, tasks, the firewall and the no-phone-home policies alone.", help::ID_OPTIONS, expert);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.opts.keep_m365, "Copilot: keep Microsoft 365 (OfficeHub) app");
                            help::mark(ui, "By default, removing Copilot also removes the Microsoft 365 (OfficeHub) app. Tick this to leave that app installed.", help::ID_OPTIONS, expert);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.opts.force_cleanup, "Cleanup: run even if a reboot is pending (not recommended)");
                            help::mark(ui, "SoftwareDistribution cleanup normally refuses to run if a reboot is pending or TrustedInstaller is busy. Leave this off unless you know why you need it.", help::ID_OPTIONS, expert);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut self.opts.restart_explorer, "Restart Explorer after Apply (optional)");
                            help::mark(ui, "Restarts Explorer so taskbar and File Explorer tweaks show up immediately. Off by default. If this app is running as Administrator, Explorer may come back elevated.", help::ID_OPTIONS, expert);
                        });
                    });
                });
            });

            egui::CentralPanel::default().show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    theme::scroll_inset(ui);
                    ui.add_space(6.0);
                    let sel = self.selected();
                    theme::card(ui, "This PC (pre-flight, read-only)", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.add(egui::Label::new(RichText::new("A quick look at this computer before you Apply. Nothing here is changed.").color(k.muted)).wrap());
                            help::mark(ui, "Read-only checks: administrator, UAC, antivirus, the signed-in account, a pending reboot, and the Windows version. The full list appears when you click Apply.", help::ID_PREFLIGHT, expert);
                            help::link(ui, help::ID_PREFLIGHT);
                            if ui.small_button("Refresh").on_hover_text("Read the checks again. Does not change any settings.").clicked() {
                                self.refresh_preflight();
                            }
                        });
                        ui.add_space(4.0);
                        self.preflight_compact(ui);
                    });
                    theme::card(ui, "Actions", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.add_enabled(!busy && !self.checking() && self.confirm.is_none() && !sel.is_empty(), theme::primary_button("Apply selected…")).on_hover_text(if self.checking() { "Checking what is already applied…" } else { "Review the exact changes and a pre-flight check, then confirm" }).clicked() {
                                self.refresh_preflight();
                                self.confirm = Some(Pending::Apply { cats: sel.clone(), all: false, skipped: vec![] });
                            }
                            help::mark(ui, "Shows a list of the exact changes and asks you to confirm before anything is written.", help::ID_ACTIONS, expert);
                            if ui.add_enabled(!busy && !self.checking() && self.confirm.is_none(), egui::Button::new("Apply all…").min_size(egui::vec2(120.0, 32.0))).on_hover_text("Everything that is not already applied (already-applied tweaks are skipped)").clicked() {
                                self.refresh_preflight();
                                let ctxv = self.view();
                                let all: Vec<Cat> = Cat::ALL.iter().copied().filter(|c| c.in_apply_all(ctxv)).collect();
                                let (cats, skipped) = self.split_applied(all);
                                self.confirm = Some(Pending::Apply { cats, all: true, skipped });
                            }
                            if ui.add_enabled(!busy, egui::Button::new(RichText::new("Verify (read-only)").color(k.info)).min_size(egui::vec2(140.0, 32.0))).on_hover_text("PASS / FAIL / WARN for every setting. Changes nothing.").clicked() {
                                let view = self.view();
                                self.start(ctx, "Verify", move |log| ops::verify(log, view));
                            }
                            help::mark(ui, "Read-only check. Reports PASS, FAIL or WARN for every setting. Changes nothing.", help::ID_ACTIONS, expert);
                        });
                        ui.add_space(2.0);
                        ui.horizontal_wrapped(|ui| {
                            let rsel: Vec<Cat> = sel.iter().copied().filter(|c| *c != Cat::Cleanup).collect();
                            if ui.add_enabled(can_change && !self.checking() && !rsel.is_empty(), egui::Button::new(RichText::new("Revert selected…").color(k.err))).on_hover_text("Restore recorded originals for the ticked tweaks").clicked() {
                                self.confirm = Some(Pending::Revert { cats: rsel });
                            }
                            help::mark(ui, "Puts the recorded original settings back for the ticked tweaks. Cleanup cannot be reverted this way.", help::ID_ACTIONS, expert);
                            if ui.add_enabled(can_change, egui::Button::new(RichText::new("Revert all…").color(k.err))).clicked() {
                                self.confirm = Some(Pending::Revert { cats: self.visible_now().into_iter().filter(|c| *c != Cat::Cleanup && c.has_state()).collect() });
                            }
                        });
                        ui.add_space(4.0);
                        ui.separator();
                        if self.temp.is_some() {
                            ui.add(egui::Label::new(RichText::new(format!("⚠ UPDATES TEMPORARILY ALLOWED ({}). Update your Store / WinGet apps, then restore the kill.", self.temp_left())).strong().color(k.err)).wrap());
                            if ui.add_enabled(can_change, theme::primary_button("Restore update kill")).on_hover_text("Re-applies Updates exactly like Apply: policies, forced services incl. WaaSMedic, tasks, firewall, no-phone-home").clicked() {
                                self.restore_kill(ctx);
                            }
                            help::mark(ui, "Turns the hard Windows Update kill back on, and cancels a Temporary allow timer.", help::ID_TEMP, expert);
                        } else {
                            ui.horizontal_wrapped(|ui| {
                                if ui.add_enabled(can_change, egui::Button::new(RichText::new("Temporarily allow updates…").color(k.warn)).min_size(egui::vec2(200.0, 30.0))).on_hover_text("Lift only the Updates kill so Microsoft Store / WinGet can update apps (PowerToys, ChatGPT…). Copilot / Spotlight / Win11 block stay.").clicked() {
                                    self.confirm = Some(Pending::TempAllow);
                                }
                                help::mark(ui, "Lifts just enough of the update kill so the Microsoft Store can update apps. Automatic OS updates stay off. Click for details.", help::ID_TEMP, expert);
                                egui::ComboBox::from_id_salt("tempdur")
                                    .selected_text(preset_label(self.temp_minutes))
                                    .show_ui(ui, |ui| {
                                        for m in TEMP_PRESETS {
                                            ui.selectable_value(&mut self.temp_minutes, m, preset_label(m));
                                        }
                                    })
                                    .response
                                    .on_hover_text("Timed allows restore the kill automatically (one-shot SYSTEM task, even if this app is closed)");
                            });
                        }
                        if !self.admin {
                            ui.label(RichText::new("Apply / Revert need Administrator.").color(k.err));
                        }
                    });
                    theme::card(ui, "Selected changes", |ui| {
                        if sel.is_empty() {
                            ui.label(RichText::new("Nothing ticked.").color(k.muted));
                        }
                        for l in Self::describe(&sel, self.opts) {
                            ui.add(egui::Label::new(RichText::new(l).color(k.muted)).wrap());
                        }
                        if sel.contains(&Cat::Updates) {
                            ui.add(egui::Label::new(RichText::new(format!("⚠ {SHORT_NOTE}.")).color(k.warn)).wrap()).on_hover_text(SECURITY_NOTE);
                        }
                    });
                });
            });

            self.od_after_job(ctx);
            self.od_window(ctx);
            self.confirm_window(ctx);
            self.summary_window(ctx);
            help::show_window(ctx, &mut self.help_open, &mut self.help_topic);
            help::show_about(ctx, &self.icon, &mut self.about_open);
            self.draw_shot_tip(ctx);
            self.tick_shot(ctx);
            theme::focus_ring(ctx);
        }
    }

    fn save_png(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let raw = path.with_extension("rgba");
        let mut buf = Vec::with_capacity(image.pixels.len() * 4);
        for px in &image.pixels {
            buf.extend_from_slice(&[px.r(), px.g(), px.b(), px.a()]);
        }
        std::fs::write(&raw, &buf).map_err(|e| e.to_string())?;
        let script = path.with_extension("py");
        std::fs::write(&script, include_str!("../../scripts/write_png.py")).map_err(|e| e.to_string())?;
        let st = std::process::Command::new("python3")
            .arg(&script)
            .arg(path)
            .arg(image.width().to_string())
            .arg(image.height().to_string())
            .arg(&raw)
            .status()
            .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&raw);
        let _ = std::fs::remove_file(&script);
        if st.success() {
            Ok(())
        } else {
            Err(format!("python3 write_png failed: {st}"))
        }
    }
}
