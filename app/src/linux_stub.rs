//! Minimal stand-ins so the GUI can be built and screenshotted on Linux.
//! These never change a real system; actions only write a log line.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use crate::catalog::{Cat, CatState, Tally};
use crate::problem::Problem;

pub mod ops {
    use super::*;
    use serde_json::{Map, Value};
    use std::io::Write;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum Lvl {
        Info,
        Set,
        Skip,
        Warn,
        Error,
        Pass,
        Fail,
    }

    impl Lvl {
        pub fn tag(self) -> &'static str {
            match self {
                Lvl::Info => "INFO",
                Lvl::Set => "SET",
                Lvl::Skip => "SKIP",
                Lvl::Warn => "WARN",
                Lvl::Error => "ERROR",
                Lvl::Pass => "PASS",
                Lvl::Fail => "FAIL",
            }
        }
    }

    pub enum Msg {
        Line(Lvl, String, Option<String>),
        Done(String),
        Summary(ApplySummary),
    }

    #[derive(Clone, Debug)]
    pub struct ApplySummary {
        pub title: String,
        pub set: usize,
        pub skip: usize,
        pub errors: usize,
        pub problems: Vec<Problem>,
        pub next: Option<String>,
    }

    pub const LOG_LEGEND: &str = "'Access denied' followed by SET means Windows resisted and the app handled it. Only red ERROR lines need attention.";

    #[derive(Clone, Copy, Default)]
    pub struct Opts {
        pub policy_only: bool,
        pub keep_m365: bool,
        pub restore_point: bool,
        pub force_cleanup: bool,
        pub restart_explorer: bool,
    }

    pub struct Log {
        tx: Sender<Msg>,
        file: Option<std::fs::File>,
        pub errors: usize,
        pub sets: usize,
        pub skips: usize,
        pub problems: Vec<Problem>,
        pub counts: [usize; 3],
    }

    pub fn root_dir() -> PathBuf {
        // Neutral sample path in the preview, so documentation screenshots show no Linux path.
        PathBuf::from(r"C:\ProgramData\Win10Tweaks")
    }

    impl Log {
        pub fn new(tx: Sender<Msg>, name: &str) -> Self {
            let dir = root_dir().join("Logs");
            let _ = std::fs::create_dir_all(&dir);
            let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let file = std::fs::File::create(dir.join(format!("GUI-{name}-{ts}.log"))).ok();
            Log { tx, file, errors: 0, sets: 0, skips: 0, problems: vec![], counts: [0; 3] }
        }
        pub fn w(&mut self, l: Lvl, s: impl Into<String>) {
            self.w_detail(l, s, None);
        }
        pub fn w_detail(&mut self, l: Lvl, s: impl Into<String>, detail: Option<String>) {
            let s = s.into();
            if let Some(f) = self.file.as_mut() {
                let extra = detail.as_deref().map(|d| format!("  [{d}]")).unwrap_or_default();
                let _ = writeln!(f, "{} [{}] {}{}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), l.tag(), s, extra);
            }
            let _ = self.tx.send(Msg::Line(l, s, detail));
        }
        pub fn file_only(&mut self, l: Lvl, s: impl Into<String>) {
            if let Some(f) = self.file.as_mut() {
                let _ = writeln!(f, "{} [{}] {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), l.tag(), s.into());
            }
        }
        pub fn done(&self, s: impl Into<String>) {
            let _ = self.tx.send(Msg::Done(s.into()));
        }
        pub fn emit_summary(&self, title: impl Into<String>) {
            self.emit_summary_ex(title, None);
        }
        pub fn emit_summary_ex(&self, title: impl Into<String>, next: Option<String>) {
            let _ = self.tx.send(Msg::Summary(ApplySummary {
                title: title.into(),
                set: self.sets,
                skip: self.skips,
                errors: self.errors,
                problems: self.problems.clone(),
                next,
            }));
        }
    }

    pub fn rebuild_icon_cache(log: &mut Log) {
        let (dir, _) = super::sys::icon_cache_dir();
        log.w(Lvl::Info, format!("Rebuild icon cache (preview only): would delete iconcache* in {}", dir.display()));
        log.emit_summary_ex("Rebuild icon cache finished", Some(crate::iconcache::NEXT_STEPS.to_string()));
        log.done("Rebuild icon cache: preview only");
    }

    pub fn load_state() -> Map<String, Value> {
        Map::new()
    }

    #[derive(Clone, Debug)]
    pub struct TempAllow {
        pub since: String,
        pub expires: Option<chrono::NaiveDateTime>,
        pub task: bool,
    }

    pub fn temp_allow_state() -> Option<TempAllow> {
        None
    }

    pub fn temp_expired(_t: &TempAllow) -> bool {
        false
    }

    fn preview(log: &mut Log, name: &str) {
        log.w(Lvl::Info, format!("UI preview on Linux: {name} does not change this computer."));
        log.done(format!("Preview: {name} skipped"));
    }

    pub fn temp_allow(log: &mut Log, _minutes: Option<u32>) {
        preview(log, "Temporary allow");
    }
    pub fn restore_kill(log: &mut Log) {
        preview(log, "Restore update kill");
    }
    #[derive(Clone, Debug)]
    pub struct CatCheck {
        pub state: CatState,
        pub summary: String,
        pub fails: Vec<String>,
        pub unknowns: Vec<String>,
    }

    /// Sample result so the tags can be screenshotted on Linux (illustrative only; nothing is read).
    pub fn check_states(_admin: bool, _ctx: crate::catalog::ViewCtx) -> Vec<(Cat, CatCheck)> {
        std::thread::sleep(std::time::Duration::from_millis(400));
        let mk = |pass: usize, fails: &[&str]| {
            let mut t = Tally::default();
            for _ in 0..pass {
                t.pass();
            }
            for f in fails {
                t.fail(*f);
            }
            let total = t.pass + t.fail;
            let summary = if t.fail == 0 { format!("All {total} checked settings are in place.") } else { format!("{} of {total} checked settings are in place.", t.pass) };
            CatCheck { state: t.state(), summary, fails: t.fails.clone(), unknowns: vec![] }
        };
        vec![
            (Cat::Notifications, mk(4, &[])),
            (Cat::PinWin11, mk(0, &["WindowsUpdate\\TargetReleaseVersionInfo"])),
            (Cat::ExcludeDrivers, mk(0, &["ExcludeWUDriversInQualityUpdate"])),
            (Cat::StartSearch, mk(0, &["DisableSearchBoxSuggestions"])),
            (Cat::StartLeft, mk(0, &["TaskbarAl"])),
            (Cat::TaskbarSearch, mk(0, &["SearchboxTaskbarMode"])),
            (Cat::ClassicMenu, mk(0, &["classic context menu keys"])),
            (Cat::TaskView, mk(0, &["ShowTaskViewButton"])),
            (Cat::StartReco, mk(0, &["Start_IrisRecommendations"])),
            (Cat::TaskbarCombine, mk(4, &[])),
            (Cat::GodMode, mk(0, &["God Mode folder is not on the Desktop"])),
            (Cat::ExplorerThisPC, mk(0, &["LaunchTo"])),
            (Cat::ZipFolders, mk(0, &["CompressedFolder CLSID override"])),
            (Cat::Copilot, mk(5, &["a Copilot app is still installed"])),
            (Cat::Spotlight, mk(27, &[])),
            (Cat::Scoobe, mk(0, &["ScoobeSystemSettingEnabled"])),
            (Cat::AccountNags, mk(0, &["Start_AccountNotifications"])),
            (Cat::LocalAccount, mk(0, &["NoConnectedUser"])),
            (Cat::Recall, mk(0, &["AllowRecallEnablement"])),
            (Cat::AdvertisingId, mk(0, &["AdvertisingInfo\\Enabled"])),
            (Cat::BlackTaskbar, mk(0, &["Explorer\\Accent\\AccentPalette"])),
            (Cat::MenuDelay, mk(0, &["Desktop\\MenuShowDelay"])),
            (Cat::LastActiveClick, mk(0, &["Advanced\\LastActiveClick"])),
            (Cat::AiHost, mk(0, &["WSAIFabricSvc start type is not Manual"])),
            (Cat::ChromeAI, mk(0, &["Chrome AI policies"])),
            (Cat::AcroTray, mk(0, &["AcroTray.exe launch block is not in place"])),
            (Cat::EdgePdf, mk(0, &["ShowPDFDefaultRecommendationsEnabled"])),
        ]
    }
    pub fn apply(log: &mut Log, _cats: &[Cat], _o: Opts) {
        preview(log, "Apply");
    }
    pub fn verify(log: &mut Log, _ctx: crate::catalog::ViewCtx) {
        preview(log, "Verify");
    }
    pub fn revert(log: &mut Log, _cats: &[Cat]) {
        preview(log, "Revert");
    }
}


pub mod sys {
    use super::*;

    pub fn is_admin() -> bool {
        true
    }
    pub fn relaunch_elevated() -> bool {
        false
    }
    pub fn desktop_dir() -> PathBuf {
        dirs_fallback()
    }
    pub fn public_desktop_dir() -> PathBuf {
        PathBuf::from(r"C:\Users\Public\Desktop")
    }
    fn dirs_fallback() -> PathBuf {
        PathBuf::from(r"C:\Users\Admin\Desktop")
    }
    pub fn user_mismatch() -> Option<(String, String)> {
        None
    }
    pub fn process_user() -> String {
        r"PREVIEW\Admin".into()
    }
    pub fn session_user() -> Option<String> {
        Some(process_user())
    }
    pub fn os_build() -> u32 {
        26200
    }
    pub fn os_product_name() -> String {
        "Windows 11 Pro".into()
    }
    pub fn is_windows_11() -> bool {
        true
    }
    pub fn display_version() -> String {
        "25H2".into()
    }
    pub fn edition_id() -> String {
        "Professional".into()
    }
    pub fn is_home_edition() -> bool {
        false
    }
    pub fn os_summary() -> String {
        r"Windows 11 Pro | Professional | 25H2 | build 26200.0 | PREVIEW | user PREVIEW\Admin".into()
    }
    pub fn local_app_data() -> PathBuf {
        std::env::temp_dir().join("TweakinatorPreview").join("AppData")
    }
    pub fn app_data_dir() -> PathBuf {
        local_app_data().join("PrimeCrew").join("Tweakinator5000")
    }
    pub fn session_profile_dir() -> Option<PathBuf> {
        None
    }
    pub fn session_local_app_data() -> (PathBuf, Option<String>) {
        (local_app_data(), None)
    }
    pub fn icon_cache_dir() -> (PathBuf, Option<String>) {
        // Windows-looking path so screenshots match a real PC (this preview build does not delete anything).
        (PathBuf::from(r"C:\Users\Admin\AppData\Local\Microsoft\Windows\Explorer"), None)
    }
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct DisplaySetup {
        pub width: i32,
        pub height: i32,
        pub monitors: i32,
    }
    impl DisplaySetup {
        pub fn label(&self) -> String {
            format!("{}×{} ({} monitor{})", self.width, self.height, self.monitors, if self.monitors == 1 { "" } else { "s" })
        }
    }
    pub fn display_setup() -> DisplaySetup {
        DisplaySetup { width: 1920, height: 1080, monitors: 1 }
    }
    pub fn recall_present() -> bool {
        true
    }
    pub const AI_HOST_SERVICE: &str = "WSAIFabricSvc";
    pub const AI_HOST_PROCESS: &str = "WorkloadsSessionHost.exe";
    /// Preview: pretend the service exists unless TWEAK_PREVIEW_NO_AI=1.
    pub fn ai_host_present() -> bool {
        std::env::var_os("TWEAK_PREVIEW_NO_AI").is_none()
    }
    pub fn unified_memory_dll() -> Option<String> {
        std::env::var_os("TWEAK_PREVIEW_NO_AI").is_none().then(|| r"C:\Windows\System32\SettingsHandlers_UnifiedMemory.dll".to_string())
    }
    pub fn unified_memory_present() -> bool {
        unified_memory_dll().is_some()
    }
    /// Preview: pretend Google Chrome is installed unless TWEAK_PREVIEW_NO_CHROME=1.
    pub fn chrome_installed() -> bool {
        std::env::var_os("TWEAK_PREVIEW_NO_CHROME").is_none()
    }
    pub fn chrome_card_present() -> bool {
        chrome_installed()
    }
    /// Preview: pretend Adobe Acrobat is installed unless TWEAK_PREVIEW_NO_ACROBAT=1.
    pub fn acrobat_installed() -> bool {
        std::env::var_os("TWEAK_PREVIEW_NO_ACROBAT").is_none()
    }
    pub fn acrobat_card_present() -> bool {
        acrobat_installed()
    }
    pub fn archive_app_registered() -> Option<String> {
        Some("7-Zip".into())
    }
    pub fn restart_explorer() -> Result<(), String> {
        Ok(())
    }
    pub fn start_explorer() -> Result<(), String> {
        Ok(())
    }
    pub fn folder_is_writable(dir: &std::path::Path) -> bool {
        std::fs::create_dir_all(dir).is_ok()
    }
    #[derive(Clone, Debug)]
    pub struct RawVal {
        pub name: String,
        pub kind: String,
        pub bytes: Vec<u8>,
    }
    pub fn key_exists(_path: &str) -> bool {
        false
    }
    pub fn reg_enum_raw(_path: &str) -> Vec<RawVal> {
        vec![]
    }
    pub fn reg_set_raw(_path: &str, _name: &str, _kind: &str, _bytes: &[u8]) -> Result<(), String> {
        Ok(())
    }
    pub fn reg_create_key(_path: &str) -> Result<(), String> {
        Ok(())
    }
    pub fn open_url(_url: &str) -> bool {
        true
    }

    #[derive(Clone, Debug)]
    pub struct Preflight {
        pub elevated: bool,
        pub process_user: String,
        pub session_user: Option<String>,
        pub session_is_admin: Option<bool>,
        pub mismatch: Option<(String, String)>,
        pub enable_lua: Option<u32>,
        pub consent_admin: Option<u32>,
        pub tamper_on: Option<bool>,
        pub third_party_av: Vec<String>,
        pub reboot_pending: Vec<String>,
        pub build: u32,
        pub product_name: String,
        pub windows11: bool,
    }

    impl Preflight {
        pub fn uac_summary() -> &'static str {
            "The UAC level does not change what this app can do once it is running as administrator. This app never changes UAC settings."
        }
        pub fn uac_label(&self) -> String {
            "UAC is on — Prompt for consent for non-Windows programs (Windows default)".into()
        }
    }

    pub fn preflight() -> Preflight {
        Preflight {
            elevated: true,
            process_user: process_user(),
            session_user: session_user(),
            session_is_admin: Some(true),
            mismatch: None,
            enable_lua: Some(1),
            consent_admin: Some(5),
            tamper_on: Some(true),
            third_party_av: vec![],
            reboot_pending: vec![],
            build: 26200,
            product_name: "Windows 11 Pro".into(),
            windows11: true,
        }
    }
}

pub mod onedrive {
    use super::*;
    use super::ops::{Log, Lvl};

    #[derive(Clone, Debug, Default)]
    pub struct KnownF {
        pub label: &'static str,
        pub path: String,
        pub in_od: bool,
        pub cloud: usize,
    }

    #[derive(Clone, Debug, Default)]
    pub struct Account {
        pub kind: String,
        pub email: String,
        pub folder: String,
    }

    #[derive(Clone, Debug, Default)]
    pub struct Scan {
        pub mismatch: Option<(String, String)>,
        pub installed: bool,
        pub install_where: Vec<String>,
        pub running: bool,
        pub accounts: Vec<Account>,
        pub roots: Vec<PathBuf>,
        pub known: Vec<KnownF>,
        pub files: usize,
        pub bytes: u64,
        pub cloud_files: usize,
        pub cloud_bytes: u64,
        pub cloud_dirs: usize,
        pub url_files: usize,
        pub errors: usize,
        pub removal_recorded: bool,
        pub at: String,
    }

    impl Scan {
        pub fn blockers(&self) -> (Vec<String>, Vec<String>) {
            (vec![], vec![])
        }
    }

    pub fn fmt_n(n: usize) -> String {
        n.to_string()
    }

    pub fn fmt_bytes(b: u64) -> String {
        format!("{b} bytes")
    }

    pub fn removal_recorded() -> bool {
        false
    }

    pub fn scan(log: &mut Log, _expert: bool) -> Scan {
        log.w(Lvl::Info, "UI preview: OneDrive scan is not available on Linux.");
        log.done("Preview: scan skipped");
        Scan { at: "preview".into(), ..Default::default() }
    }

    pub fn open_onedrive(log: &mut Log) {
        log.w(Lvl::Info, "UI preview: Open OneDrive skipped.");
        log.done("Preview");
    }

    #[derive(Default, Clone, Copy)]
    pub struct Progress {
        pub total: usize,
        pub left: usize,
        pub active: bool,
    }

    pub fn download_all(log: &mut Log, _prog: Arc<Mutex<Progress>>, _cancel: Arc<AtomicBool>) {
        log.w(Lvl::Info, "UI preview: download skipped.");
        log.done("Preview");
    }
    pub fn move_back(log: &mut Log) {
        log.w(Lvl::Info, "UI preview: copy folders skipped.");
        log.done("Preview");
    }
    pub fn stop_sync(log: &mut Log, _restore_point: bool) {
        log.w(Lvl::Info, "UI preview: stop sync skipped.");
        log.done("Preview");
    }

    pub struct RemoveOpts {
        pub restore_point: bool,
        pub nav_pane: bool,
        pub new_users: bool,
    }

    pub fn remove(log: &mut Log, _o: RemoveOpts) {
        log.w(Lvl::Info, "UI preview: remove skipped.");
        log.done("Preview");
    }
    pub fn undo(log: &mut Log) {
        log.w(Lvl::Info, "UI preview: undo skipped.");
        log.done("Preview");
    }
    pub fn verify_status(log: &mut Log, _standalone: bool) {
        log.w(Lvl::Info, "UI preview: verify skipped.");
        log.done("Preview");
    }
    pub fn restart(log: &mut Log) {
        log.w(Lvl::Info, "UI preview: restart skipped.");
        log.done("Preview");
    }

    // Silence unused import in this stub.
    #[allow(dead_code)]
    fn _keep(p: &Path) -> bool {
        p.exists()
    }
}
