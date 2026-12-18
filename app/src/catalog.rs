//! Single source of truth for every value the app writes. Mirrors scripts\TweakCommon.ps1 Get-TweakManifest
//! (same path strings, so state.json is shared with the PowerShell kit).

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cat {
    Cleanup,
    Updates,
    Notifications,
    BlockWin11,
    PinWin11,
    ExcludeDrivers,
    PauseUpdates,
    Copilot,
    Spotlight,
    StartSearch,
    Scoobe,
    StartLeft,
    TaskbarSearch,
    ClassicMenu,
    TaskView,
    StartReco,
    TaskbarCombine,
    EndTask,
    SnapFlyout,
    GodMode,
    ExplorerThisPC,
    ExplorerGallery,
    ZipFolders,
    AccountNags,
    /// Block adding or switching the Windows sign-in to a Microsoft account (NoConnectedUser=1).
    LocalAccount,
    Recall,
    /// Turn off the per-user advertising ID (and its policy).
    AdvertisingId,
    /// Dark mode + accent color on the taskbar + pure black accent, no transparency. Cosmetic, opt-in.
    BlackTaskbar,
    /// MenuShowDelay=200 (Windows default is 400). Opt-in.
    MenuDelay,
    /// Taskbar button click opens the last active window of that app (LastActiveClick=1). Opt-in.
    LastActiveClick,
    /// Stop the Windows AI Components Host (WSAIFabricSvc) preloading AI models: stop it and set it to Manual. Opt-in.
    AiHost,
    /// "Memory for graphics and AI acceleration" (IntelligentCarveout). Detection only: read-only report. Never changes anything.
    UnifiedMemory,
    /// Turn off Google Chrome's AI features with Chrome's own policies (HKLM\SOFTWARE\Policies\Google\Chrome). Opt-in.
    ChromeAI,
    /// Stop Adobe Acrobat's AcroTray (Acrobat Assistant) tray helper: end it, remove its Run entries, block relaunches. Opt-in.
    AcroTray,
    /// Stop Microsoft Edge recommending itself as the default PDF viewer (ShowPDFDefaultRecommendationsEnabled=0). Opt-in.
    EdgePdf,
    /// OneDrive removal wizard only. Deliberately NOT in Cat::ALL: Apply all / Revert all never touch OneDrive.
    OneDrive,
}

/// Browser-style topic tabs on the main window. Apply all still covers every visible default-on card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Updates,
    StartTaskbar,
    ExplorerDesktop,
    PrivacyClutter,
    Cleanup,
    Tools,
}

impl Tab {
    pub const ALL: [Tab; 6] = [
        Tab::Updates,
        Tab::StartTaskbar,
        Tab::ExplorerDesktop,
        Tab::PrivacyClutter,
        Tab::Cleanup,
        Tab::Tools,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Tab::Updates => "Updates",
            Tab::StartTaskbar => "Start & Taskbar",
            Tab::ExplorerDesktop => "Explorer & Desktop",
            Tab::PrivacyClutter => "Privacy & Clutter",
            Tab::Cleanup => "Cleanup",
            Tab::Tools => "Tools",
        }
    }
}

/// Runtime view used to hide inapplicable cards (OS build, Expert mode, Home edition, Recall present).
#[derive(Clone, Copy, Debug)]
pub struct ViewCtx {
    pub build: u32,
    pub expert: bool,
    pub home: bool,
    pub recall: bool,
    /// The Windows AI Components Host service (WSAIFabricSvc) exists on this PC.
    pub ai_host: bool,
    /// The unified-memory Settings handler (SettingsHandlers_UnifiedMemory.dll) exists on this PC.
    pub unified_memory: bool,
    /// Google Chrome is installed on this PC.
    pub chrome: bool,
    /// Adobe Acrobat / Acrobat Reader (or its AcroTray helper) is installed on this PC.
    pub acrobat: bool,
}

impl ViewCtx {
    pub fn is_windows_11(self) -> bool {
        self.build >= WIN11_BUILD
    }
}

impl Cat {
    pub const ALL: [Cat; 35] = [
        Cat::Cleanup,
        Cat::Updates,
        Cat::Notifications,
        Cat::BlockWin11,
        Cat::PinWin11,
        Cat::ExcludeDrivers,
        Cat::PauseUpdates,
        Cat::StartSearch,
        Cat::StartLeft,
        Cat::TaskbarSearch,
        Cat::ClassicMenu,
        Cat::TaskView,
        Cat::StartReco,
        Cat::TaskbarCombine,
        Cat::EndTask,
        Cat::SnapFlyout,
        Cat::GodMode,
        Cat::ExplorerThisPC,
        Cat::ExplorerGallery,
        Cat::ZipFolders,
        Cat::Copilot,
        Cat::EdgePdf,
        Cat::Spotlight,
        Cat::Scoobe,
        Cat::AccountNags,
        Cat::LocalAccount,
        Cat::Recall,
        Cat::AdvertisingId,
        Cat::BlackTaskbar,
        Cat::MenuDelay,
        Cat::LastActiveClick,
        Cat::AiHost,
        Cat::UnifiedMemory,
        Cat::ChromeAI,
        Cat::AcroTray,
    ];
    /// Name used in state.json "Category" (matches the PowerShell kit).
    pub fn id(self) -> &'static str {
        match self {
            Cat::Cleanup => "Cleanup",
            Cat::Updates => "Updates",
            Cat::Notifications => "Notifications",
            Cat::BlockWin11 => "BlockWin11",
            Cat::PinWin11 => "PinWin11",
            Cat::ExcludeDrivers => "ExcludeDrivers",
            Cat::PauseUpdates => "PauseUpdates",
            Cat::Copilot => "Copilot",
            Cat::Spotlight => "Spotlight",
            Cat::StartSearch => "StartSearch",
            Cat::Scoobe => "Scoobe",
            Cat::StartLeft => "StartLeft",
            Cat::TaskbarSearch => "TaskbarSearch",
            Cat::ClassicMenu => "ClassicMenu",
            Cat::TaskView => "TaskView",
            Cat::StartReco => "StartReco",
            Cat::TaskbarCombine => "TaskbarCombine",
            Cat::EndTask => "EndTask",
            Cat::SnapFlyout => "SnapFlyout",
            Cat::GodMode => "GodMode",
            Cat::ExplorerThisPC => "ExplorerThisPC",
            Cat::ExplorerGallery => "ExplorerGallery",
            Cat::ZipFolders => "ZipFolders",
            Cat::AccountNags => "AccountNags",
            Cat::LocalAccount => "LocalAccount",
            Cat::Recall => "Recall",
            Cat::AdvertisingId => "AdvertisingId",
            Cat::BlackTaskbar => "BlackTaskbar",
            Cat::MenuDelay => "MenuDelay",
            Cat::LastActiveClick => "LastActiveClick",
            Cat::AiHost => "AiHost",
            Cat::UnifiedMemory => "UnifiedMemory",
            Cat::ChromeAI => "ChromeAI",
            Cat::AcroTray => "AcroTray",
            Cat::EdgePdf => "EdgePdf",
            Cat::OneDrive => "OneDrive",
        }
    }
    pub fn short(self) -> &'static str {
        match self {
            Cat::Cleanup => "SoftwareDistribution cleanup",
            Cat::Updates => "Windows Update kill",
            Cat::Notifications => "Update notifications",
            Cat::BlockWin11 => "Block Windows 11 upgrade",
            Cat::PinWin11 => "Pin Windows 11 version",
            Cat::ExcludeDrivers => "Exclude drivers from Windows Update",
            Cat::PauseUpdates => "Extend Pause updates slider",
            Cat::Copilot => "Remove Copilot",
            Cat::Spotlight => "Spotlight, news and widgets",
            Cat::StartSearch => "Start search (no Bing / web results)",
            Cat::Scoobe => "Setup prompts (Let's finish setting up)",
            Cat::StartLeft => "Start button on the left",
            Cat::TaskbarSearch => "Hide taskbar search",
            Cat::ClassicMenu => "Classic right-click menu",
            Cat::TaskView => "Hide Task View button",
            Cat::StartReco => "Start recommendations off, more pins",
            Cat::TaskbarCombine => "Never combine taskbar buttons",
            Cat::EndTask => "End task from the taskbar",
            Cat::SnapFlyout => "Turn off snap layouts flyout",
            Cat::GodMode => "God Mode folder",
            Cat::ExplorerThisPC => "Explorer: This PC, compact, extensions",
            Cat::ExplorerGallery => "Hide Home and Gallery in Explorer",
            Cat::ZipFolders => "Don't open .zip files as folders",
            Cat::AccountNags => "Start account and backup nags",
            Cat::LocalAccount => "Keep a local account",
            Cat::Recall => "Turn off Recall and Click to Do",
            Cat::AdvertisingId => "Turn off the advertising ID",
            Cat::BlackTaskbar => "Solid black taskbar (dark mode)",
            Cat::MenuDelay => "Faster menus (menu show delay)",
            Cat::LastActiveClick => "Taskbar click opens last active window",
            Cat::AiHost => "Stop the Windows AI Components Host preloading AI models",
            Cat::UnifiedMemory => "Memory for graphics and AI acceleration (detect only)",
            Cat::ChromeAI => "Turn off AI in Google Chrome",
            Cat::AcroTray => "Stop Adobe Acrobat's AcroTray tray helper",
            Cat::EdgePdf => "Stop Edge's default PDF viewer recommendation",
            Cat::OneDrive => "OneDrive removal",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Cat::Cleanup => "SoftwareDistribution cleanup (Download, PostRebootEventCache.V2, ReportingEvents.log)",
            Cat::Updates => "Kill Windows Update hard (policies + no-connect + services incl. WaaSMedic + tasks + firewall)",
            Cat::Notifications => "Disable Windows Update notifications / restart nags",
            Cat::BlockWin11 => "Block Windows 11 upgrade (pin Windows 10 22H2)",
            Cat::PinWin11 => "Pin to installed Windows 11 version (feature updates only; monthly quality updates stay on)",
            Cat::ExcludeDrivers => "Exclude drivers from Windows Update quality updates",
            Cat::PauseUpdates => "Extend the Pause updates slider in Settings (unofficial)",
            Cat::Copilot => "Remove Copilot and keep it gone",
            Cat::Spotlight => "Remove Spotlight, lock-screen tips, news feed, widgets",
            Cat::StartSearch => "Remove Bing and web results from Start search",
            Cat::Scoobe => "Turn off \"Let's finish setting up your device\" prompts",
            Cat::StartLeft => "Move the Start button to the left",
            Cat::TaskbarSearch => "Hide the search box on the taskbar",
            Cat::ClassicMenu => "Classic right-click menu (may break after a Windows update)",
            Cat::TaskView => "Hide the Task View button on the taskbar",
            Cat::StartReco => "Turn off Start recommendations and ads, show more pins",
            Cat::TaskbarCombine => "Never combine taskbar buttons (show labels)",
            Cat::EndTask => "Add End task to the taskbar right-click menu",
            Cat::SnapFlyout => "Turn off the snap layouts hover flyout",
            Cat::GodMode => "Create God Mode folder on Desktop",
            Cat::ExplorerThisPC => "File Explorer opens to This PC, compact view, show extensions",
            Cat::ExplorerGallery => "Hide Home and Gallery in the Explorer navigation pane",
            Cat::ZipFolders => "Don't open .zip files as folders in Explorer",
            Cat::AccountNags => "Turn off Start account and Windows Backup reminder nags",
            Cat::LocalAccount => "Keep this a local account",
            Cat::Recall => "Turn off Recall and Click to Do (when present)",
            Cat::AdvertisingId => "Turn off the advertising ID (apps can't use it for targeted ads)",
            Cat::BlackTaskbar => "Solid black taskbar (dark mode, no transparency)",
            Cat::MenuDelay => "Faster menus: menu show delay 200 ms (Windows default 400)",
            Cat::LastActiveClick => "Taskbar button click opens that app's last active window",
            Cat::AiHost => "Stop the Windows AI Components Host (WSAIFabricSvc) preloading AI models: stop it and set it to Manual",
            Cat::UnifiedMemory => "Memory for graphics and AI acceleration (IntelligentCarveout): detect and report only, changes nothing",
            Cat::ChromeAI => "Turn off AI in Google Chrome (AI Mode, Gemini, on-device model, Help me write and other AI features)",
            Cat::AcroTray => "Stop Adobe Acrobat's AcroTray (Acrobat Assistant) tray helper and keep it from coming back",
            Cat::EdgePdf => "Stop Microsoft Edge recommending itself as the default PDF viewer",
            Cat::OneDrive => "OneDrive removal (wizard only)",
        }
    }
    pub fn tab(self) -> Tab {
        match self {
            Cat::Updates | Cat::Notifications | Cat::BlockWin11 | Cat::PinWin11 | Cat::ExcludeDrivers | Cat::PauseUpdates => Tab::Updates,
            Cat::StartSearch | Cat::StartLeft | Cat::TaskbarSearch | Cat::ClassicMenu | Cat::TaskView | Cat::StartReco | Cat::TaskbarCombine | Cat::EndTask | Cat::SnapFlyout | Cat::BlackTaskbar | Cat::LastActiveClick => Tab::StartTaskbar,
            Cat::GodMode | Cat::ExplorerThisPC | Cat::ExplorerGallery | Cat::ZipFolders | Cat::MenuDelay => Tab::ExplorerDesktop,
            Cat::Copilot | Cat::Spotlight | Cat::Scoobe | Cat::AccountNags | Cat::LocalAccount | Cat::Recall | Cat::AdvertisingId | Cat::AiHost | Cat::UnifiedMemory | Cat::ChromeAI | Cat::AcroTray | Cat::EdgePdf => Tab::PrivacyClutter,
            Cat::Cleanup => Tab::Cleanup,
            Cat::OneDrive => Tab::Tools,
        }
    }
    /// Tagged in the UI as Windows 11-only (hidden on Windows 10).
    pub fn is_windows_11_only(self) -> bool {
        matches!(
            self,
            Cat::PinWin11 | Cat::StartLeft | Cat::ClassicMenu | Cat::StartReco | Cat::EndTask | Cat::SnapFlyout | Cat::ExplorerGallery | Cat::AccountNags | Cat::Recall | Cat::AiHost | Cat::UnifiedMemory
        )
    }
    /// Officially Pro/Enterprise/Education; Home may ignore it.
    pub fn warns_home_ignored(self) -> bool {
        matches!(self, Cat::PinWin11 | Cat::BlockWin11)
    }
    /// Unofficial or historically broken by cumulative updates.
    pub fn may_break(self) -> bool {
        matches!(self, Cat::ClassicMenu)
    }
    /// After Apply, an optional Explorer restart helps these tweaks show up.
    pub fn wants_explorer_restart(self) -> bool {
        matches!(
            self,
            Cat::StartSearch
                | Cat::StartLeft
                | Cat::TaskbarSearch
                | Cat::ClassicMenu
                | Cat::TaskView
                | Cat::StartReco
                | Cat::TaskbarCombine
                | Cat::EndTask
                | Cat::SnapFlyout
                | Cat::ExplorerThisPC
                | Cat::ExplorerGallery
                | Cat::ZipFolders
                | Cat::Spotlight
                | Cat::AccountNags
                | Cat::BlackTaskbar
                | Cat::LastActiveClick
        )
    }
    /// Off unless the user ticks it. Apply all does not include these.
    pub fn default_on(self) -> bool {
        !matches!(
            self,
            Cat::Cleanup | Cat::ExcludeDrivers | Cat::PauseUpdates | Cat::EndTask | Cat::SnapFlyout | Cat::ExplorerGallery | Cat::ZipFolders | Cat::BlackTaskbar | Cat::MenuDelay | Cat::LastActiveClick | Cat::AiHost | Cat::UnifiedMemory | Cat::ChromeAI | Cat::AcroTray | Cat::EdgePdf
        )
    }
    /// True when this card should be shown for the running OS / mode.
    pub fn is_visible(self, ctx: ViewCtx) -> bool {
        if matches!(self, Cat::OneDrive) {
            return false;
        }
        if ctx.is_windows_11() && matches!(self, Cat::BlockWin11) {
            return false;
        }
        if self.is_windows_11_only() && !ctx.is_windows_11() {
            return false;
        }
        // Never-combine is native on Windows 10 and on Windows 11 24H2+. Hide on earlier Windows 11.
        if matches!(self, Cat::TaskbarCombine) && ctx.is_windows_11() && ctx.build < WIN11_24H2 {
            return false;
        }
        if matches!(self, Cat::Recall) && !ctx.recall {
            return false;
        }
        // Windows 11 24H2+ service; hidden when the service is not installed.
        if matches!(self, Cat::AiHost) && (!ctx.is_windows_11() || !ctx.ai_host) {
            return false;
        }
        // Hidden experimental feature; hidden unless its Settings handler is present.
        if matches!(self, Cat::UnifiedMemory) && (!ctx.is_windows_11() || !ctx.unified_memory) {
            return false;
        }
        // Third-party programs: hidden when they are not installed.
        if matches!(self, Cat::ChromeAI) && !ctx.chrome {
            return false;
        }
        if matches!(self, Cat::AcroTray) && !ctx.acrobat {
            return false;
        }
        // Hard update kill is Expert-only on Windows 11 (high risk on a still-supported OS).
        if matches!(self, Cat::Updates) && ctx.is_windows_11() && !ctx.expert {
            return false;
        }
        // Pause-slider extension: Home-friendly fallback, or Expert on Pro+.
        if matches!(self, Cat::PauseUpdates) && !ctx.expert && !ctx.home {
            return false;
        }
        true
    }
    pub fn in_apply_all(self, ctx: ViewCtx) -> bool {
        self.is_visible(ctx) && self.default_on()
    }
    /// True for tweaks that are a *state* (settings in place) which the launch check can read.
    /// The SoftwareDistribution cleanup is an action, and the OneDrive wizard has its own status, so neither gets a tag.
    pub fn has_state(self) -> bool {
        !matches!(self, Cat::Cleanup | Cat::OneDrive | Cat::UnifiedMemory)
    }
}

/// Result of the read-only "already in place?" check for one tweak.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CatState {
    /// Every checked setting is in place.
    Applied,
    /// Some settings are in place and some are not.
    Partial,
    /// Nothing that could be checked is in place.
    NotApplied,
    /// Nothing failed, but something could not be read (for example without Administrator rights).
    Unknown,
}

/// Counts of individual read-only checks for one tweak.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    /// Checks that a setting the app writes is in place (these show the tweak was applied).
    pub pass: usize,
    /// Checks that are true on an untouched PC too ("service not installed", "no Copilot process"): they count
    /// toward Already applied, but alone they never make a tweak look Partly applied.
    pub weak: usize,
    pub fail: usize,
    pub unknown: usize,
    /// Short plain descriptions of what is not in place / could not be read (for the tooltip).
    pub fails: Vec<String>,
    pub unknowns: Vec<String>,
}

impl Tally {
    pub fn pass(&mut self) {
        self.pass += 1;
    }
    pub fn weak(&mut self) {
        self.weak += 1;
    }
    pub fn fail(&mut self, what: impl Into<String>) {
        self.fail += 1;
        self.fails.push(what.into());
    }
    pub fn unknown(&mut self, what: impl Into<String>) {
        self.unknown += 1;
        self.unknowns.push(what.into());
    }
    /// A tweak is "Applied" only when every check passed and nothing was unreadable: an unreadable item is never
    /// assumed to be in place, and never assumed to be missing either.
    pub fn state(&self) -> CatState {
        if self.fail == 0 && self.unknown == 0 {
            if self.pass + self.weak > 0 { CatState::Applied } else { CatState::Unknown }
        } else if self.fail == 0 {
            CatState::Unknown
        } else if self.pass > 0 {
            CatState::Partial
        } else {
            CatState::NotApplied
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Val {
    D(u32),
    S(&'static str),
}

impl Val {
    pub fn kind(self) -> &'static str {
        match self {
            Val::D(_) => "DWord",
            Val::S(_) => "String",
        }
    }
    pub fn text(self) -> String {
        match self {
            Val::D(v) => v.to_string(),
            Val::S(s) => s.to_string(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    /// Expected to work on Windows 10 Pro 22H2.
    Core,
    /// Written, but Microsoft scopes it to another edition/OS (Verify reports WARN, not FAIL).
    BestEffort,
    /// Updates "hard kill" layer: written only when 'policy only' is OFF (Verify skips it in policy-only mode).
    Hard,
}

#[derive(Clone, Copy, Debug)]
pub struct RegItem {
    pub cat: Cat,
    pub path: &'static str,
    pub name: &'static str,
    pub val: Val,
    pub level: Level,
    /// 0 = any Windows version. `WIN11_BUILD` (22000) means skip on Windows 10: do not write, and do not fail Verify.
    pub min_build: u32,
    /// If writing this value is refused, and this policy is already at its desired value, log SKIP (not ERROR).
    /// Verify checks that policy, not this (often-locked) per-user value.
    pub covered_by: Option<(&'static str, &'static str)>,
}

const WU: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate";
const AU: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU";
const STORE: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore";
const CDM: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const CCU: &str = r"HKCU:\Software\Policies\Microsoft\Windows\CloudContent";
const CCM: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent";
const ADV: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const DSH: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Dsh";
const PERSONALIZE: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
/// Pure black as the 0xAABBGGRR accent value Windows stores (alpha ff, RGB 0).
pub const ACCENT_BLACK: u32 = 0xFF00_0000;

/// First Windows 11 production build. Values with min_build == this are skipped on Windows 10.
pub const WIN11_BUILD: u32 = 22000;
/// First Windows 11 24H2 production build (never-combine taskbar buttons, HideRecommendedSection).
pub const WIN11_24H2: u32 = 26100;

macro_rules! r {
    ($c:ident, $p:expr, $n:expr, $v:expr, $l:ident) => {
        RegItem { cat: Cat::$c, path: $p, name: $n, val: $v, level: Level::$l, min_build: 0, covered_by: None }
    };
    ($c:ident, $p:expr, $n:expr, $v:expr, $l:ident, win11) => {
        RegItem { cat: Cat::$c, path: $p, name: $n, val: $v, level: Level::$l, min_build: WIN11_BUILD, covered_by: None }
    };
    ($c:ident, $p:expr, $n:expr, $v:expr, $l:ident, covered($pp:expr, $pn:expr)) => {
        RegItem { cat: Cat::$c, path: $p, name: $n, val: $v, level: Level::$l, min_build: 0, covered_by: Some(($pp, $pn)) }
    };
    ($c:ident, $p:expr, $n:expr, $v:expr, $l:ident, win11, covered($pp:expr, $pn:expr)) => {
        RegItem { cat: Cat::$c, path: $p, name: $n, val: $v, level: Level::$l, min_build: WIN11_BUILD, covered_by: Some(($pp, $pn)) }
    };
    ($c:ident, $p:expr, $n:expr, $v:expr, $l:ident, build($b:expr)) => {
        RegItem { cat: Cat::$c, path: $p, name: $n, val: $v, level: Level::$l, min_build: $b, covered_by: None }
    };
}

pub const REG: &[RegItem] = &[
    // Updates
    r!(Updates, AU, "NoAutoUpdate", Val::D(1), Core),
    r!(Updates, AU, "AUOptions", Val::D(1), Core),
    r!(Updates, AU, "NoAutoRebootWithLoggedOnUsers", Val::D(1), Core),
    r!(Updates, WU, "SetDisableUXWUAccess", Val::D(1), Core),
    r!(Updates, STORE, "AutoDownload", Val::D(2), Core),
    // Updates hard layer (no phone home). DoNotConnect / DisableWindowsUpdateAccess only apply when an intranet
    // update service is configured (Microsoft Learn), so WU is pointed at a local address that serves nothing.
    r!(Updates, WU, "DoNotConnectToWindowsUpdateInternetLocations", Val::D(1), Hard),
    r!(Updates, WU, "DisableWindowsUpdateAccess", Val::D(1), Hard),
    r!(Updates, WU, "WUServer", Val::S(DEAD_WSUS), Hard),
    r!(Updates, WU, "WUStatusServer", Val::S(DEAD_WSUS), Hard),
    r!(Updates, AU, "UseWUServer", Val::D(1), Hard),
    r!(Updates, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", Val::D(99), Hard),
    // Notifications
    r!(Notifications, WU, "SetUpdateNotificationLevel", Val::D(1), Core),
    r!(Notifications, WU, "UpdateNotificationLevel", Val::D(2), Core),
    r!(Notifications, r"HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings", "RestartNotificationsAllowed2", Val::D(0), BestEffort),
    // ScoobeSystemSettingEnabled is on the Scoobe card (not duplicated here).
    // Block Windows 11
    r!(BlockWin11, WU, "TargetReleaseVersion", Val::D(1), Core),
    r!(BlockWin11, WU, "ProductVersion", Val::S("Windows 10"), Core),
    r!(BlockWin11, WU, "TargetReleaseVersionInfo", Val::S("22H2"), Core),
    r!(BlockWin11, WU, "DisableOSUpgrade", Val::D(1), Core),
    r!(BlockWin11, r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\OSUpgrade", "AllowOSUpgrade", Val::D(0), Core),
    r!(BlockWin11, STORE, "DisableOSUpgrade", Val::D(1), Core),
    // Copilot
    // TurnOffWindowsCopilot is deprecated and does not control the standalone Copilot app on 25H2/26H2.
    r!(Copilot, r"HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", Val::D(1), BestEffort),
    r!(Copilot, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", Val::D(1), BestEffort),
    r!(Copilot, ADV, "ShowCopilotButton", Val::D(0), Core),
    r!(Copilot, r"HKLM:\SOFTWARE\Policies\Microsoft\Edge", "HubsSidebarEnabled", Val::D(0), Core),
    // Spotlight / suggestions (ContentDeliveryManager, per user)
    r!(Spotlight, CDM, "RotatingLockScreenEnabled", Val::D(0), Core),
    r!(Spotlight, CDM, "RotatingLockScreenOverlayEnabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SubscribedContent-338387Enabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SubscribedContent-338388Enabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SubscribedContent-338389Enabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SubscribedContent-338393Enabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SubscribedContent-353694Enabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SubscribedContent-353696Enabled", Val::D(0), Core),
    // SubscribedContent-310093Enabled (Windows welcome / finish-setup experience) is on the Scoobe card.
    r!(Spotlight, CDM, "SystemPaneSuggestionsEnabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SoftLandingEnabled", Val::D(0), Core),
    r!(Spotlight, CDM, "SilentInstalledAppsEnabled", Val::D(0), Core),
    r!(Spotlight, CDM, "PreInstalledAppsEnabled", Val::D(0), Core),
    r!(Spotlight, CDM, "OemPreInstalledAppsEnabled", Val::D(0), Core),
    // CloudContent policies (Enterprise/Education-scoped per Microsoft)
    r!(Spotlight, CCU, "DisableWindowsSpotlightFeatures", Val::D(1), BestEffort),
    r!(Spotlight, CCU, "ConfigureWindowsSpotlight", Val::D(2), BestEffort),
    r!(Spotlight, CCU, "DisableWindowsSpotlightOnActionCenter", Val::D(1), BestEffort),
    r!(Spotlight, CCU, "DisableWindowsSpotlightOnSettings", Val::D(1), BestEffort),
    r!(Spotlight, CCU, "DisableWindowsSpotlightWindowsWelcomeExperience", Val::D(1), BestEffort),
    r!(Spotlight, CCU, "DisableThirdPartySuggestions", Val::D(1), BestEffort),
    r!(Spotlight, CCU, "DisableTailoredExperiencesWithDiagnosticData", Val::D(1), BestEffort),
    r!(Spotlight, CCM, "DisableWindowsConsumerFeatures", Val::D(1), BestEffort),
    r!(Spotlight, CCM, "DisableSoftLanding", Val::D(1), BestEffort),
    r!(Spotlight, CCM, "DisableCloudOptimizedContent", Val::D(1), BestEffort),
    // News and interests / widgets / search highlights
    r!(Spotlight, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds", "EnableFeeds", Val::D(0), Core),
    // Windows often locks this per-user value; EnableFeeds=0 already turns News and interests off.
    r!(Spotlight, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds", "ShellFeedsTaskbarViewMode", Val::D(2), BestEffort, covered(r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds", "EnableFeeds")),
    r!(Spotlight, DSH, "AllowNewsAndInterests", Val::D(0), BestEffort),
    r!(Spotlight, DSH, "DisableWidgetsOnLockScreen", Val::D(1), BestEffort, win11),
    // Prefer AllowNewsAndInterests; TaskbarDa is often locked by UCPD.sys on 24H2+.
    r!(Spotlight, ADV, "TaskbarDa", Val::D(0), BestEffort, win11, covered(DSH, "AllowNewsAndInterests")),
    r!(Spotlight, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search", "EnableDynamicContentInWSB", Val::D(0), Core),
    r!(Spotlight, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\SearchSettings", "IsDynamicSearchBoxEnabled", Val::D(0), Core),
    // Start search: keep local apps/settings/files; do not disable the Windows Search service or indexing.
    // Search highlights (EnableDynamicContentInWSB / IsDynamicSearchBoxEnabled) stay on the Spotlight card above — not duplicated here.
    // DisableSearchBoxSuggestions is the documented 2004+ / Windows 11 method (Explorer policy; also stops web suggestions in Start).
    r!(StartSearch, r"HKCU:\Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", Val::D(1), Core),
    // Official Search.admx policies (Microsoft documents ConnectedSearchUseWeb as Enterprise/Education-scoped; written on Pro too).
    r!(StartSearch, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search", "DisableWebSearch", Val::D(1), BestEffort),
    r!(StartSearch, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search", "ConnectedSearchUseWeb", Val::D(0), BestEffort),
    // Optional companion: Search does not use this PC's location. Does not turn off local search.
    r!(StartSearch, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search", "AllowSearchToUseLocation", Val::D(0), BestEffort),
    // Widely used per-user values (not a documented policy; still the usual consumer fix on Windows 10).
    r!(StartSearch, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", Val::D(0), Core),
    r!(StartSearch, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Search", "CortanaConsent", Val::D(0), Core),
    // Windows 11 Settings toggle: Privacy & security > Search > "Let search apps show results" / web searches.
    r!(StartSearch, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\SearchSettings", "IsGlobalWebSearchProviderToggleEnabled", Val::D(0), Core, win11),
    // "Let's finish setting up your device" (SCOOBE). 338389 / 338393 / 353694 / 353696 stay on the Spotlight
    // card only — not duplicated here. Search highlights stay on Spotlight as well.
    r!(Scoobe, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement", "ScoobeSystemSettingEnabled", Val::D(0), Core),
    r!(Scoobe, CDM, "SubscribedContent-310093Enabled", Val::D(0), Core),
    // Pin to the installed Windows 11 feature version. TargetReleaseVersionInfo is written at Apply
    // from DisplayVersion (not a fixed catalog string). Officially Pro/Enterprise/Education.
    r!(PinWin11, WU, "TargetReleaseVersion", Val::D(1), Core, win11),
    r!(PinWin11, WU, "ProductVersion", Val::S("Windows 11"), Core, win11),
    // Exclude drivers from quality updates (Windows 10 and 11; works on Home).
    r!(ExcludeDrivers, WU, "ExcludeWUDriversInQualityUpdate", Val::D(1), Core),
    // Unofficial Settings pause-length extension (Home-friendly fallback). 365 days.
    r!(PauseUpdates, r"HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings", "FlightSettingsMaxPauseDays", Val::D(365), BestEffort),
    // Start button on the left (Windows 11).
    r!(StartLeft, ADV, "TaskbarAl", Val::D(0), Core, win11),
    // Hide the taskbar search box/icon (Start search / Win+S still work).
    r!(TaskbarSearch, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Search", "SearchboxTaskbarMode", Val::D(0), Core),
    // Hide Task View on the taskbar (Win+Tab still works).
    r!(TaskView, ADV, "ShowTaskViewButton", Val::D(0), Core),
    // Start recommendations/ads off, more pins. HideRecommendedSection is 24H2+ (KB5062660).
    r!(StartReco, ADV, "Start_IrisRecommendations", Val::D(0), Core, win11),
    r!(StartReco, ADV, "Start_Layout", Val::D(1), Core, win11),
    r!(StartReco, r"HKCU:\Software\Policies\Microsoft\Windows\Explorer", "HideRecommendedSection", Val::D(1), BestEffort, build(WIN11_24H2)),
    // Never combine taskbar buttons (native on Windows 10 and on Windows 11 24H2+).
    r!(TaskbarCombine, ADV, "TaskbarGlomLevel", Val::D(2), Core),
    r!(TaskbarCombine, ADV, "MMTaskbarGlomLevel", Val::D(2), Core),
    // End task from the taskbar (Windows 11, Settings > System > For developers).
    r!(EndTask, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", Val::D(1), Core, win11),
    // Snap layouts hover flyout off (Win+arrow still works).
    r!(SnapFlyout, ADV, "EnableSnapAssistFlyout", Val::D(0), Core, win11),
    // File Explorer: This PC, compact spacing, show extensions.
    r!(ExplorerThisPC, ADV, "LaunchTo", Val::D(1), Core),
    r!(ExplorerThisPC, ADV, "UseCompactMode", Val::D(1), Core),
    r!(ExplorerThisPC, ADV, "HideFileExt", Val::D(0), Core),
    // Hide Home and Gallery in the Explorer navigation pane (Windows 11; unofficial pin flags).
    r!(ExplorerGallery, r"HKCU:\Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}", "System.IsPinnedToNameSpaceTree", Val::D(0), BestEffort, win11),
    r!(ExplorerGallery, r"HKCU:\Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}", "System.IsPinnedToNameSpaceTree", Val::D(0), BestEffort, win11),
    // Start account nags and Windows Backup reminder toast.
    r!(AccountNags, ADV, "Start_AccountNotifications", Val::D(0), Core, win11),
    r!(AccountNags, r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.BackupReminder", "Enabled", Val::D(0), Core),
    // Keep this a local account: official "Accounts: Block Microsoft accounts" = Users can't add Microsoft accounts.
    r!(LocalAccount, r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System", "NoConnectedUser", Val::D(1), Core),
    // Recall and Click to Do (WindowsAI policies). Card is hidden when the features are not present.
    r!(Recall, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "AllowRecallEnablement", Val::D(0), Core, win11),
    r!(Recall, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", Val::D(1), Core, win11),
    r!(Recall, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableClickToDo", Val::D(1), Core, win11),
    // Advertising ID off (Windows 10 and 11). The per-user value is what Settings > Privacy > General toggles;
    // the policy is the documented machine-wide switch (Microsoft scopes it to some editions, so BestEffort).
    r!(AdvertisingId, r"HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", Val::D(0), Core),
    r!(AdvertisingId, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo", "DisabledByGroupPolicy", Val::D(1), BestEffort),
    // Solid black taskbar: Windows (system) mode dark + accent color on Start/taskbar + transparency off + black accent.
    // Apps mode (AppsUseLightTheme) is deliberately left alone. The AccentPalette (binary) is handled in ops.rs
    // so only its three taskbar/Start entries change and the original bytes are saved.
    r!(BlackTaskbar, PERSONALIZE, "SystemUsesLightTheme", Val::D(0), Core),
    r!(BlackTaskbar, PERSONALIZE, "ColorPrevalence", Val::D(1), Core),
    r!(BlackTaskbar, PERSONALIZE, "EnableTransparency", Val::D(0), Core),
    r!(BlackTaskbar, ACCENT_KEY, "StartColorMenu", Val::D(ACCENT_BLACK), Core),
    r!(BlackTaskbar, ACCENT_KEY, "AccentColorMenu", Val::D(ACCENT_BLACK), Core),
    // Menu show delay (REG_SZ, milliseconds; Windows default "400"). Read at sign-in.
    r!(MenuDelay, r"HKCU:\Control Panel\Desktop", "MenuShowDelay", Val::S("200"), Core),
    // Taskbar click opens the last active window. Works on Windows 10; some Windows 11 builds ignore it (hence BestEffort).
    r!(LastActiveClick, ADV, "LastActiveClick", Val::D(1), BestEffort),
    // OneDrive blocks (written only by the wizard's Remove step; Microsoft Learn: OneDrive GPOs + Policy CSP System/DisableOneDriveFileSync)
    r!(OneDrive, OD_WINPOL, "DisableFileSyncNGSC", Val::D(1), Core),
    r!(OneDrive, OD_POL_CU, "DisablePersonalSync", Val::D(1), Core),
    r!(OneDrive, OD_POL_LM, "KFMBlockOptIn", Val::D(1), Core),
    r!(OneDrive, OD_POL_LM, "PreventNetworkTrafficPreUserSignIn", Val::D(1), Core),
    // Turn off AI in Google Chrome (opt-in). Chrome's own policies; the off value differs per policy (1, 2 or 0).
    // GenAILocalFoundationalModelSettings=1 also removes the downloaded on-device model.
    // Stop Edge's "Set Microsoft Edge as your default PDF viewer" recommendation (opt-in). 0 = no recommendations.
    r!(EdgePdf, EDGE_POL, "ShowPDFDefaultRecommendationsEnabled", Val::D(0), Core),
    r!(ChromeAI, CHROME_POL, "AIModeSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "GeminiSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "GeminiActOnWebSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "GeminiSparkSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "GeminiChromeFileUploadSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "SearchContentSharingSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "SmartTabSharingSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "ThirdPartyAiChatSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "ChromeSuggestionsSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "GenAILocalFoundationalModelSettings", Val::D(1), Core),
    r!(ChromeAI, CHROME_POL, "HelpMeWriteSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "CreateThemesSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "DevToolsGenAiSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "AutofillGenAiSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "AutomatedPasswordChangeSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "VoiceTypingSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "TryOnYouSettings", Val::D(2), Core),
    r!(ChromeAI, CHROME_POL, "BuiltInAIAPIsEnabled", Val::D(0), Core),
];

/// Google Chrome machine policies (Chrome reads HKLM\SOFTWARE\Policies\Google\Chrome).
/// Microsoft Edge machine policies.
pub const EDGE_POL: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Edge";

pub const CHROME_POL: &str = r"HKLM:\SOFTWARE\Policies\Google\Chrome";

// ---------------- OneDrive wizard ----------------
/// "Prevent the usage of OneDrive for file storage" (SkyDrive.admx): no sync, hidden from the Explorer nav pane, no file picker.

/// Accent color key. AccentPalette (REG_BINARY, 8 x RGBA = 32 bytes) lives here; entries 4, 5 and 6 are the
/// Start / taskbar shades that "accent color on Start and taskbar" paints.
pub const ACCENT_KEY: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
pub const ACCENT_PALETTE: &str = "AccentPalette";
/// Used only when the PC has no valid 32-byte palette to start from (neutral greys + black).
pub const PALETTE_FALLBACK: [u8; 32] = [
    0xb0, 0xb2, 0xb4, 0xff, 0xcc, 0xce, 0xd0, 0xff, 0x00, 0x00, 0x00, 0xff, 0x90, 0x92, 0x94, 0xff, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00, 0x00, 0xff, 0x00, 0x00,
    0x00, 0xff, 0x00, 0x00, 0x00, 0xff,
];

/// The palette to write: the PC's own 32 bytes with entries 4..=6 set to black (RGB 0, original alpha kept).
pub fn black_palette(orig: Option<&[u8]>) -> [u8; 32] {
    let mut p = PALETTE_FALLBACK;
    if let Some(o) = orig {
        if o.len() == 32 {
            p.copy_from_slice(o);
        }
    }
    for e in 4..=6 {
        p[e * 4] = 0;
        p[e * 4 + 1] = 0;
        p[e * 4 + 2] = 0;
    }
    p
}

/// True when entries 4..=6 of a palette are black (RGB 0).
pub fn palette_is_black(p: &[u8]) -> bool {
    p.len() == 32 && (4..=6).all(|e| p[e * 4] == 0 && p[e * 4 + 1] == 0 && p[e * 4 + 2] == 0)
}

/// Per-user classic context-menu workaround (both keys required after Nov 2026 KB5132061).
pub const CLASSIC_MENU_KEYS: &[&str] = &[
    r"HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32",
    r"HKCU:\Software\Classes\CLSID\{51668040-5e31-4023-bbe3-149163bd80f1}\InprocServer32",
];
/// Per-user override so Explorer does not open .zip files as folders. Never delete the HKLM CompressedFolder CLSID.
pub const ZIP_CLSID_KEY: &str = r"HKCU:\Software\Classes\CompressedFolder\CLSID";
pub const SYSTEM_COMPRESSED_FOLDER_CLSID: &str = "{E88DCCE0-B7B3-11d1-A9F0-00AA0060FA31}";
/// Desktop icon positions (IconLayouts and related values).
pub const DESKTOP_BAGS_KEY: &str = r"HKCU:\Software\Microsoft\Windows\Shell\Bags\1\Desktop";

pub const OD_WINPOL: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\OneDrive";
/// OneDrive.admx machine policies (KFMBlockOptIn, PreventNetworkTrafficPreUserSignIn).
pub const OD_POL_LM: &str = r"HKLM:\SOFTWARE\Policies\Microsoft\OneDrive";
/// OneDrive.admx user policies (DisablePersonalSync lives HERE, not under HKCU\Software\Microsoft\OneDrive).
pub const OD_POL_CU: &str = r"HKCU:\SOFTWARE\Policies\Microsoft\OneDrive";
pub const OD_RUN_CU: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run";
/// Mount point used while the Default-user hive (C:\Users\Default\NTUSER.DAT) is loaded; unloaded right after.
pub const OD_DEFAULT_HIVE: &str = r"HKU\Win10Tweaks_DefaultUser";
pub const OD_NAV_CLSID: &str = "{018D5C66-4533-4307-9B53-224DE2ED1FE6}";
pub const OD_NAV_VALUE: &str = "System.IsPinnedToNameSpaceTree";
/// Every place the OneDrive nav-pane CLSID can live (per-user install = HKCU, per-machine = HKLM; 64- and 32-bit views).
pub const OD_NAV_KEYS: &[&str] = &[
    r"HKCU:\Software\Classes\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}",
    r"HKCU:\Software\Classes\WOW6432Node\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}",
    r"HKLM:\SOFTWARE\Classes\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}",
    r"HKLM:\SOFTWARE\Classes\WOW6432Node\CLSID\{018D5C66-4533-4307-9B53-224DE2ED1FE6}",
];
/// Uninstall registrations written by OneDriveSetup (per-user HKCU; per-machine HKLM 64-bit or WOW6432Node).
pub const OD_UNINSTALL_KEYS: &[(&str, bool)] = &[
    (r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\OneDriveSetup.exe", false),
    (r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\OneDriveSetup.exe", true),
    (r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\OneDriveSetup.exe", true),
];
pub const USER_SHELL_FOLDERS: &str = r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
/// File attributes that mean "content is not on this PC" (cloud-only placeholder).
pub const FILE_ATTRIBUTE_OFFLINE: u32 = 0x1000;
pub const FILE_ATTRIBUTE_RECALL_ON_OPEN: u32 = 0x0004_0000;
pub const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x0040_0000;
pub const CLOUD_ONLY_MASK: u32 = FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS;

/// (service, stock Win10 22H2 Start used only when no original was recorded, stock DelayedAutostart)
/// uhssvc = Microsoft Update Health Service (KB4023057); skipped when not installed.
pub const SERVICES: &[(&str, u32, Option<u32>)] = &[
    ("WaaSMedicSvc", 3, None),
    ("uhssvc", 2, Some(1)),
    ("UsoSvc", 2, Some(1)),
    ("wuauserv", 3, None),
];

/// Local, non-routable "intranet update server": nothing listens there, so WU has nowhere to connect.
pub const DEAD_WSUS: &str = "http://127.0.0.1:8530";
/// Service keys whose ACL we take over (owner -> Administrators, + deny SYSTEM "Set Value") so Windows can't flip Start back.
/// Original owner + SDDL are recorded in state.json and restored by Revert.
pub const LOCK_SERVICES: &[&str] = &["WaaSMedicSvc", "wuauserv"];
/// Used by Revert when the recorded "original" ACL is already our lock (should not happen with record-once; defensive).
/// Owner SYSTEM, Administrators and SYSTEM full control, Users read — a normal service-key DACL.
pub const STOCK_SERVICE_KEY_SDDL: &str = "O:SYG:SYD:P(A;;KA;;;SY)(A;;KA;;;BA)(A;;KR;;;BU)";
pub const LOCK_DENY_ACE: &str = "(D;;0x2;;;SY)";
pub const ADMIN_FULL_ACE: &str = "(A;;KA;;;BA)";
/// Outbound block rules, one per service; Revert / Temporarily allow delete every rule with this name prefix.
pub const FW_PREFIX: &str = "Win10Tweaks-NoWU-";
pub const FW_SERVICES: &[&str] = &["wuauserv", "UsoSvc", "WaaSMedicSvc", "uhssvc"];
/// Temporarily allow updates lifts only these (Store / WinGet msstore need wuauserv + UsoSvc + WU endpoints).
/// NoAutoUpdate / AUOptions / SetDisableUXWUAccess, WaaSMedicSvc, uhssvc, tasks and DO mode stay as they are.
pub const TEMP_LIFT_REG: &[&str] = &["DoNotConnectToWindowsUpdateInternetLocations", "DisableWindowsUpdateAccess", "WUServer", "WUStatusServer", "UseWUServer"];
pub const TEMP_LIFT_SERVICES: &[&str] = &["wuauserv", "UsoSvc"];
pub const RESTORE_TASK_PATH: &str = r"\Win10Tweaks\";
pub const RESTORE_TASK_NAME: &str = "Win10Tweaks-RestoreWUKill";
pub const RESTORE_FLAG: &str = "--restore-wu-kill";

pub const UPDATE_TASK_FOLDERS: &[&str] = &[
    r"\Microsoft\Windows\WaaSMedic\",
    r"\Microsoft\Windows\UpdateOrchestrator\",
    r"\Microsoft\Windows\WindowsUpdate\",
];

pub const COPILOT_PROCS: &[&str] = &["Copilot.exe", "Microsoft.Copilot.exe", "M365Copilot.exe"];
pub const PKG_COPILOT: (&str, &str) = ("Microsoft.Copilot", "Microsoft.Copilot_8wekyb3d8bbwe");
pub const PKG_M365: (&str, &str) = ("Microsoft.MicrosoftOfficeHub", "Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe");
pub const DEPROV_ROOT: &str = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Deprovisioned";

pub const GODMODE_NAME: &str = "God Mode.{ED7BA470-8E54-465E-825C-99712043E01C}";

pub const SECURITY_NOTE: &str = "Windows 10 is past end of support (Oct 14, 2025); blocking Windows Update also blocks security and consumer-ESU patches (ESU runs to Oct 12, 2027), Microsoft Store app installs/updates, and Defender definitions via Windows Update, leaving this PC exposed to unpatched vulnerabilities.";

/// True when the SDDL owner is BUILTIN\Administrators (`BA` or the well-known SID).
pub fn sddl_owner_is_admins(sd: &str) -> bool {
    let rest = sd.trim().strip_prefix("O:").unwrap_or("").trim();
    let end = ["G:", "D:"]
        .iter()
        .filter_map(|t| rest.find(t))
        .min()
        .unwrap_or(rest.len());
    let owner = rest[..end].trim();
    owner.eq_ignore_ascii_case("BA") || owner.eq_ignore_ascii_case("S-1-5-32-544")
}

/// SDDL access-mask text -> bits. Windows often emits KEY_SET_VALUE (0x2) as the alias `DC`.
fn sddl_rights_mask(rights: &str) -> Option<u32> {
    let r = rights.trim();
    if r.is_empty() {
        return Some(0);
    }
    if let Some(hex) = r.strip_prefix("0x").or_else(|| r.strip_prefix("0X")) {
        return u32::from_str_radix(hex, 16).ok();
    }
    if r.chars().all(|c| c.is_ascii_digit()) {
        return r.parse().ok();
    }
    // Two-letter aliases from sddl.h (same bit values for files and registry keys).
    const MAP: &[(&str, u32)] = &[
        ("CC", 0x0000_0001),
        ("DC", 0x0000_0002), // DELETE_CHILD / KEY_SET_VALUE
        ("LC", 0x0000_0004),
        ("SW", 0x0000_0008),
        ("RP", 0x0000_0010),
        ("WP", 0x0000_0020),
        ("DT", 0x0000_0040),
        ("LO", 0x0000_0080),
        ("CR", 0x0000_0100),
        ("SD", 0x0001_0000),
        ("RC", 0x0002_0000),
        ("WD", 0x0004_0000),
        ("WO", 0x0008_0000),
        ("GA", 0x1000_0000),
        ("GX", 0x2000_0000),
        ("GW", 0x4000_0000),
        ("GR", 0x8000_0000),
        ("KA", 0x000F_003F), // KEY_ALL_ACCESS includes SET_VALUE
        ("KR", 0x0002_0019),
        ("KW", 0x0002_0006), // KEY_WRITE includes SET_VALUE
        ("KX", 0x0002_0019),
    ];
    let up = r.to_ascii_uppercase();
    let b = up.as_bytes();
    let mut i = 0;
    let mut mask = 0u32;
    while i < b.len() {
        if i + 2 > b.len() {
            return None;
        }
        let tok = &up[i..i + 2];
        let Some((_, bit)) = MAP.iter().find(|(k, _)| *k == tok) else {
            return None;
        };
        mask |= *bit;
        i += 2;
    }
    Some(mask)
}

fn rights_include_set_value(rights: &str) -> bool {
    sddl_rights_mask(rights).map(|v| v & 0x2 != 0).unwrap_or(false)
}

/// How many deny-SET_VALUE ACEs for SYSTEM are in this SDDL (used to dedupe a double apply).
pub fn sddl_system_setvalue_deny_count(sd: &str) -> usize {
    let mut n = 0;
    for ace in sd.split('(').skip(1) {
        let ace = ace.split(')').next().unwrap_or(ace);
        let mut parts = ace.splitn(6, ';');
        let typ = parts.next().unwrap_or("");
        let _flags = parts.next();
        let rights = parts.next().unwrap_or("");
        let _og = parts.next();
        let _ig = parts.next();
        let sid = parts.next().unwrap_or("").trim();
        if typ.eq_ignore_ascii_case("D")
            && (sid.eq_ignore_ascii_case("SY") || sid.eq_ignore_ascii_case("S-1-5-18"))
            && rights_include_set_value(rights)
        {
            n += 1;
        }
    }
    n
}

/// True when the DACL contains a deny ACE that withholds KEY_SET_VALUE (0x2) from SYSTEM.
pub fn sddl_has_system_setvalue_deny(sd: &str) -> bool {
    for ace in sd.split('(').skip(1) {
        let ace = ace.split(')').next().unwrap_or(ace);
        let mut parts = ace.splitn(6, ';');
        let typ = parts.next().unwrap_or("");
        let _flags = parts.next();
        let rights = parts.next().unwrap_or("");
        let _og = parts.next();
        let _ig = parts.next();
        let sid = parts.next().unwrap_or("").trim();
        if !typ.eq_ignore_ascii_case("D") {
            continue;
        }
        if !sid.eq_ignore_ascii_case("SY") && !sid.eq_ignore_ascii_case("S-1-5-18") {
            continue;
        }
        if rights_include_set_value(rights) {
            return true;
        }
    }
    false
}

/// The WaaSMedic service-key lock is in place: Administrators own the key and SYSTEM may not Set Value.
/// Accepts the exact ACE we write and common canonical forms Windows may return on read-back.
pub fn lock_sddl_ok(sd: &str) -> bool {
    sddl_owner_is_admins(sd) && sddl_has_system_setvalue_deny(sd)
}

pub fn firewall_enabled_is_on(s: &str) -> bool {
    matches!(
        s.trim().to_ascii_lowercase().as_str(),
        "true" | "enabled" | "yes" | "1" | "-1"
    )
}

pub fn firewall_direction_is_out(s: &str) -> bool {
    matches!(s.trim().to_ascii_lowercase().as_str(), "outbound" | "out" | "2")
}

pub fn firewall_action_is_block(s: &str) -> bool {
    // COM NET_FW_ACTION_BLOCK = 0; netsh / NetSecurity use "Block".
    matches!(s.trim().to_ascii_lowercase().as_str(), "block" | "0")
}

/// Inventory line from Apply/Verify: `Name|DisplayName|Enabled|Direction|Action|Store`.
/// A rule counts as in place when Name or DisplayName matches `want` and it is an enabled outbound block.
pub fn firewall_rule_line_ok(line: &str, want: &str) -> bool {
    let mut p = line.split('|');
    let name = p.next().unwrap_or("").trim();
    let display = p.next().unwrap_or("").trim();
    let enabled = p.next().unwrap_or("").trim();
    let direction = p.next().unwrap_or("").trim();
    let action = p.next().unwrap_or("").trim();
    if name.is_empty() && display.is_empty() {
        return false;
    }
    let id_ok = name.eq_ignore_ascii_case(want) || display.eq_ignore_ascii_case(want);
    id_ok
        && firewall_enabled_is_on(enabled)
        && firewall_direction_is_out(direction)
        && firewall_action_is_block(action)
}

#[cfg(test)]
mod state_tests {
    use super::*;

    fn t(pass: usize, fail: usize, unknown: usize) -> Tally {
        let mut x = Tally::default();
        for _ in 0..pass { x.pass(); }
        for i in 0..fail { x.fail(format!("f{i}")); }
        for i in 0..unknown { x.unknown(format!("u{i}")); }
        x
    }

    #[test]
    fn all_pass_is_applied() {
        assert_eq!(t(5, 0, 0).state(), CatState::Applied);
    }

    #[test]
    fn mixed_is_partial() {
        assert_eq!(t(4, 1, 0).state(), CatState::Partial);
        assert_eq!(t(4, 1, 2).state(), CatState::Partial);
    }

    #[test]
    fn nothing_passing_is_not_applied() {
        assert_eq!(t(0, 3, 0).state(), CatState::NotApplied);
        assert_eq!(t(0, 3, 1).state(), CatState::NotApplied);
    }

    #[test]
    fn unreadable_is_unknown_never_applied_or_missing() {
        assert_eq!(t(4, 0, 1).state(), CatState::Unknown);
        assert_eq!(t(0, 0, 2).state(), CatState::Unknown);
        assert_eq!(t(0, 0, 0).state(), CatState::Unknown);
    }

    #[test]
    fn untouched_pc_with_only_trivially_true_checks_is_not_partly_applied() {
        let mut x = t(0, 3, 0);
        x.weak();
        x.weak();
        assert_eq!(x.state(), CatState::NotApplied);
        let mut y = t(1, 2, 0);
        y.weak();
        assert_eq!(y.state(), CatState::Partial);
        let mut z = Tally::default();
        z.weak();
        z.pass();
        assert_eq!(z.state(), CatState::Applied);
    }

    #[test]
    fn actions_have_no_state() {
        assert!(!Cat::Cleanup.has_state());
        assert!(!Cat::OneDrive.has_state());
        for c in Cat::ALL {
            if c.has_state() {
                assert!(c.has_state());
            }
        }
        assert!(Cat::PinWin11.has_state());
        assert!(Cat::ClassicMenu.has_state());
        assert!(Cat::ZipFolders.has_state());
        assert!(Cat::Recall.has_state());
    }
}
#[cfg(test)]
mod lock_fw_check_tests {
    use super::*;

    #[test]
    fn lock_sddl_accepts_written_and_canonical_forms() {
        assert!(lock_sddl_ok(
            "O:BAG:SYD:P(D;;0x2;;;SY)(A;;KA;;;BA)(A;;CCLCSWRPWPDTLOCRRC;;;SY)"
        ));
        assert!(lock_sddl_ok(
            "O:S-1-5-32-544G:SYD:(D;;0x00000002;;;SY)(A;;KA;;;BA)"
        ));
        assert!(lock_sddl_ok(
            "O:BA G:SY D:(D;NP;0x2;;;S-1-5-18)(A;;KA;;;BA)"
        ));
        assert!(lock_sddl_ok("O:BAG:SYD:(D;;0x6;;;SY)(A;;KA;;;BA)")); // 0x6 includes SET_VALUE
        // Windows ConvertSecurityDescriptorToString… emits KEY_SET_VALUE as the alias DC, not 0x2.
        assert!(lock_sddl_ok("O:BAG:SYD:(D;;DC;;;SY)(A;;KA;;;BA)"));
        assert!(lock_sddl_ok("O:BAG:SYD:(D;;DC;;;SY)(A;;KA;;;BA)(D;;DC;;;SY)"));
        assert_eq!(sddl_system_setvalue_deny_count("O:BAG:SYD:(D;;DC;;;SY)(A;;KA;;;BA)(D;;DC;;;SY)"), 2);
        assert!(!lock_sddl_ok(""));
        assert!(!lock_sddl_ok("O:SYG:SYD:(A;;KA;;;SY)(A;;KA;;;BA)"));
        assert!(!lock_sddl_ok("O:BAG:SYD:(A;;KA;;;BA)"));
        assert!(!lock_sddl_ok("O:SYG:SYD:(D;;0x2;;;SY)"));
    }

    #[test]
    fn firewall_line_accepts_enabled_aliases_and_display_name() {
        let want = "Win10Tweaks-NoWU-wuauserv";
        assert!(firewall_rule_line_ok("Win10Tweaks-NoWU-wuauserv|Win10Tweaks-NoWU-wuauserv|True|Outbound|Block|PersistentStore", want));
        assert!(firewall_rule_line_ok("Win10Tweaks-NoWU-wuauserv|Win10Tweaks-NoWU-wuauserv|Enabled|Outbound|Block|ActiveStore", want));
        assert!(firewall_rule_line_ok("Win10Tweaks-NoWU-wuauserv|Win10Tweaks-NoWU-wuauserv|Yes|Out|Block|netsh", want));
        assert!(firewall_rule_line_ok("Win10Tweaks-NoWU-wuauserv|Win10Tweaks-NoWU-wuauserv|True|2|0|COM", want));
        assert!(firewall_rule_line_ok(
            "{guid-here}|Win10Tweaks-NoWU-wuauserv|True|Outbound|Block|PersistentStore",
            want
        ));
        assert!(firewall_rule_line_ok(
            "Win10Tweaks-NoWU-wuauserv|other|1|outbound|block|PersistentStore",
            want
        ));
        assert!(!firewall_rule_line_ok("Win10Tweaks-NoWU-wuauserv|Win10Tweaks-NoWU-wuauserv|False|Outbound|Block|PersistentStore", want));
        assert!(!firewall_rule_line_ok("Win10Tweaks-NoWU-wuauserv|Win10Tweaks-NoWU-wuauserv|True|Inbound|Block|PersistentStore", want));
        assert!(!firewall_rule_line_ok(
            "Win10Tweaks-NoWU-UsoSvc|Win10Tweaks-NoWU-UsoSvc|True|Outbound|Block|PersistentStore",
            want
        ));
        assert!(!firewall_rule_line_ok("", want));
    }
}


/// CLSID for the All Tasks / "God Mode" shell folder. Matching is case-insensitive.
pub const GODMODE_CLSID: &str = "{ED7BA470-8E54-465E-825C-99712043E01C}";

/// True if `name` is a God Mode folder: exactly `{ED7BA470-…}` or it ends with `.{ED7BA470-…}` (case-insensitive).
pub fn is_godmode_name(name: &str) -> bool {
    let n = name.trim();
    if n.is_empty() {
        return false;
    }
    let n = n.to_ascii_lowercase();
    let id = GODMODE_CLSID.to_ascii_lowercase();
    n == id || n.ends_with(&format!(".{id}"))
}

/// Folders directly inside `dirs` whose names match [`is_godmode_name`]. Files are ignored. Does not follow a failed listing.
pub fn find_godmode_folders(dirs: &[std::path::PathBuf]) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for dir in dirs {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if !ft.is_dir() {
                continue;
            }
            let name = e.file_name();
            if is_godmode_name(&name.to_string_lossy()) {
                found.push(p);
            }
        }
    }
    found
}

#[cfg(test)]
mod godmode_name_tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn typical_and_exact_names_match_case_insensitively() {
        let id = GODMODE_CLSID;
        assert!(is_godmode_name(&format!("God Mode.{id}")));
        assert!(is_godmode_name(&format!("god mode.{id}").to_ascii_lowercase()));
        assert!(is_godmode_name(&format!("All Tasks.{id}")));
        assert!(is_godmode_name(id));
        assert!(is_godmode_name(&id.to_ascii_lowercase()));
        assert!(is_godmode_name(&format!("  {id}  ")));
    }

    #[test]
    fn non_godmode_names_are_rejected() {
        let id = GODMODE_CLSID;
        assert!(!is_godmode_name("God Mode"));
        assert!(!is_godmode_name("Desktop"));
        assert!(!is_godmode_name(""));
        assert!(!is_godmode_name(&format!("God Mode.{id}.bak")));
        // The shell form without a dot is not in the accepted pattern.
        assert!(!is_godmode_name(&format!("God Mode{id}")));
        assert!(!is_godmode_name("God Mode.{not-a-guid}"));
    }

    #[test]
    fn finder_sees_folders_on_user_or_public_desktop_and_ignores_files() {
        let root = std::env::temp_dir().join(format!("pct-godmode-{}", std::process::id()));
        let user = root.join("Desktop");
        let public = root.join("PublicDesktop");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&user).unwrap();
        fs::create_dir_all(&public).unwrap();
        fs::create_dir(user.join(format!("God Mode.{}", GODMODE_CLSID))).unwrap();
        fs::create_dir(public.join(GODMODE_CLSID.to_ascii_lowercase())).unwrap();
        fs::write(user.join(format!("God Mode.{}.txt", GODMODE_CLSID)), b"file").unwrap();
        fs::create_dir(user.join("Ordinary Folder")).unwrap();
        let found = find_godmode_folders(&[user.clone(), public.clone()]);
        let _ = fs::remove_dir_all(&root);
        let names: Vec<String> = found.iter().filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_string())).collect();
        assert_eq!(found.len(), 2, "{names:?}");
        assert!(names.iter().any(|n| n.eq_ignore_ascii_case(&format!("God Mode.{}", GODMODE_CLSID))));
        assert!(names.iter().any(|n| n.eq_ignore_ascii_case(GODMODE_CLSID)));
        // Empty / missing dirs are fine.
        assert!(find_godmode_folders(&[PathBuf::from("/no/such/pct-godmode-dir")]).is_empty());
    }
}

#[cfg(test)]
mod visibility_tests {
    use super::*;

    fn ctx(build: u32, expert: bool, home: bool, recall: bool) -> ViewCtx {
        ViewCtx { build, expert, home, recall, ai_host: true, unified_memory: true, chrome: true, acrobat: true }
    }

    #[test]
    fn block_win11_hidden_on_windows_11_and_shown_on_windows_10() {
        let w10 = ctx(19045, false, false, false);
        let w11 = ctx(26200, false, false, false);
        assert!(Cat::BlockWin11.is_visible(w10));
        assert!(!Cat::BlockWin11.is_visible(w11));
        assert!(!Cat::BlockWin11.is_windows_11_only());
    }

    #[test]
    fn start_left_and_pin_hidden_on_windows_10() {
        let w10 = ctx(19045, true, false, false);
        let w11 = ctx(26200, true, false, false);
        assert!(!Cat::StartLeft.is_visible(w10));
        assert!(Cat::StartLeft.is_visible(w11));
        assert!(!Cat::PinWin11.is_visible(w10));
        assert!(Cat::PinWin11.is_visible(w11));
        assert!(Cat::StartLeft.is_windows_11_only());
        assert!(Cat::PinWin11.is_windows_11_only());
    }

    #[test]
    fn hard_kill_is_expert_only_on_windows_11() {
        let w11 = ctx(26200, false, false, false);
        let w11e = ctx(26200, true, false, false);
        let w10 = ctx(19045, false, false, false);
        assert!(!Cat::Updates.is_visible(w11));
        assert!(Cat::Updates.is_visible(w11e));
        assert!(Cat::Updates.is_visible(w10));
        assert!(!Cat::Updates.in_apply_all(w11));
        assert!(Cat::Updates.in_apply_all(w11e));
    }

    #[test]
    fn taskbar_combine_hidden_on_windows_11_before_24h2() {
        assert!(Cat::TaskbarCombine.is_visible(ctx(19045, false, false, false)));
        assert!(!Cat::TaskbarCombine.is_visible(ctx(22631, false, false, false)));
        assert!(Cat::TaskbarCombine.is_visible(ctx(26100, false, false, false)));
        assert!(Cat::TaskbarCombine.is_visible(ctx(26200, false, false, false)));
    }

    #[test]
    fn recall_hidden_when_absent() {
        let w11 = ctx(26200, false, false, false);
        let w11r = ctx(26200, false, false, true);
        assert!(!Cat::Recall.is_visible(w11));
        assert!(Cat::Recall.is_visible(w11r));
        assert!(!Cat::Recall.is_visible(ctx(19045, false, false, true)));
    }

    #[test]
    fn pause_updates_shown_on_home_or_expert() {
        assert!(!Cat::PauseUpdates.is_visible(ctx(26200, false, false, false)));
        assert!(Cat::PauseUpdates.is_visible(ctx(26200, false, true, false)));
        assert!(Cat::PauseUpdates.is_visible(ctx(26200, true, false, false)));
        assert!(!Cat::PauseUpdates.default_on());
        assert!(!Cat::PauseUpdates.in_apply_all(ctx(26200, true, true, false)));
    }

    #[test]
    fn apply_all_skips_hidden_and_opt_in_cards() {
        let w11 = ctx(26200, false, false, false);
        assert!(Cat::PinWin11.in_apply_all(w11));
        assert!(Cat::StartLeft.in_apply_all(w11));
        assert!(!Cat::BlockWin11.in_apply_all(w11));
        assert!(!Cat::Updates.in_apply_all(w11));
        assert!(!Cat::ZipFolders.in_apply_all(w11));
        assert!(!Cat::ExplorerGallery.in_apply_all(w11));
        assert!(!Cat::Cleanup.in_apply_all(w11));
        assert!(Cat::StartSearch.in_apply_all(w11));
        assert!(Cat::Scoobe.in_apply_all(w11));
        let w10 = ctx(19045, false, false, false);
        assert!(Cat::BlockWin11.in_apply_all(w10));
        assert!(Cat::Updates.in_apply_all(w10));
        assert!(!Cat::PinWin11.in_apply_all(w10));
    }

    #[test]
    fn pin_and_exclude_driver_catalog_values() {
        assert!(REG.iter().any(|i| i.cat == Cat::PinWin11 && i.name == "ProductVersion" && matches!(i.val, Val::S("Windows 11"))));
        assert!(REG.iter().any(|i| i.cat == Cat::PinWin11 && i.name == "TargetReleaseVersion" && matches!(i.val, Val::D(1))));
        assert!(REG.iter().all(|i| i.cat != Cat::PinWin11 || i.name != "TargetReleaseVersionInfo"));
        assert!(REG.iter().any(|i| i.cat == Cat::ExcludeDrivers && i.name == "ExcludeWUDriversInQualityUpdate" && matches!(i.val, Val::D(1))));
        assert!(REG.iter().any(|i| i.cat == Cat::StartLeft && i.name == "TaskbarAl" && matches!(i.val, Val::D(0))));
        assert!(REG.iter().any(|i| i.cat == Cat::TaskbarSearch && i.name == "SearchboxTaskbarMode" && matches!(i.val, Val::D(0))));
        assert!(REG.iter().any(|i| i.cat == Cat::TaskbarCombine && i.name == "TaskbarGlomLevel" && matches!(i.val, Val::D(2))));
        assert!(REG.iter().any(|i| i.cat == Cat::StartReco && i.name == "HideRecommendedSection" && i.min_build == WIN11_24H2));
        assert!(REG.iter().any(|i| i.cat == Cat::Spotlight && i.name == "IsDynamicSearchBoxEnabled" && matches!(i.val, Val::D(0))));
        assert!(REG.iter().any(|i| i.cat == Cat::Recall && i.name == "DisableClickToDo" && matches!(i.val, Val::D(1))));
        // TurnOffWindowsCopilot is legacy BestEffort, not the source of truth for the standalone app.
        assert!(REG.iter().filter(|i| i.name == "TurnOffWindowsCopilot").all(|i| i.level == Level::BestEffort));
        assert!(REG.iter().any(|i| i.cat == Cat::Spotlight && i.name == "TaskbarDa" && i.covered_by.is_some()));
    }

    #[test]
    fn tabs_cover_every_listed_tweak() {
        for c in Cat::ALL {
            let _ = c.tab();
        }
        assert_eq!(Cat::Cleanup.tab(), Tab::Cleanup);
        assert_eq!(Cat::PinWin11.tab(), Tab::Updates);
        assert_eq!(Cat::StartLeft.tab(), Tab::StartTaskbar);
        assert_eq!(Cat::GodMode.tab(), Tab::ExplorerDesktop);
        assert_eq!(Cat::Scoobe.tab(), Tab::PrivacyClutter);
        assert_eq!(Cat::LocalAccount.tab(), Tab::PrivacyClutter);
        assert_eq!(Cat::OneDrive.tab(), Tab::Tools);
        assert!(!Cat::LocalAccount.is_windows_11_only());
        assert!(Cat::LocalAccount.default_on() && Cat::LocalAccount.has_state());
    }
}

#[cfg(test)]
mod new_tweak_tests {
    use super::*;

    const WIN11_DEFAULT: [u8; 32] = [
        0x99, 0xeb, 0xff, 0x00, 0x4c, 0xc2, 0xff, 0x00, 0x00, 0x91, 0xf8, 0x00, 0x00, 0x78, 0xd4, 0x00, 0x00, 0x67, 0xc0, 0x00, 0x00, 0x3e, 0x92, 0x00, 0x00, 0x1a,
        0x68, 0x00, 0xf7, 0x63, 0x0c, 0x00,
    ];

    #[test]
    fn black_palette_changes_only_entries_4_to_6_and_keeps_alpha() {
        let p = black_palette(Some(&WIN11_DEFAULT));
        assert_eq!(&p[..16], &WIN11_DEFAULT[..16]);
        assert_eq!(&p[28..], &WIN11_DEFAULT[28..]);
        assert_eq!(&p[16..28], &[0u8; 12]);
        assert!(palette_is_black(&p));
        assert!(!palette_is_black(&WIN11_DEFAULT));
    }

    #[test]
    fn black_palette_with_alpha_ff_keeps_alpha() {
        let mut o = WIN11_DEFAULT;
        for e in 0..8 {
            o[e * 4 + 3] = 0xff;
        }
        let p = black_palette(Some(&o));
        assert_eq!(p[19], 0xff);
        assert_eq!(&p[16..19], &[0, 0, 0]);
    }

    #[test]
    fn missing_or_wrong_length_palette_uses_the_fallback() {
        assert!(palette_is_black(&black_palette(None)));
        assert!(palette_is_black(&black_palette(Some(&[1, 2, 3]))));
        assert_eq!(&black_palette(None)[..4], &PALETTE_FALLBACK[..4]);
        assert!(!palette_is_black(&[0u8; 16]));
    }

    #[test]
    fn new_tweaks_are_catalogued_with_the_agreed_defaults() {
        for c in [Cat::BlackTaskbar, Cat::MenuDelay, Cat::LastActiveClick] {
            assert!(!c.default_on(), "{c:?} must be opt-in");
            assert!(REG.iter().any(|i| i.cat == c), "{c:?} has no registry values");
        }
        assert!(Cat::AdvertisingId.default_on());
        assert!(REG.iter().any(|i| i.cat == Cat::AdvertisingId && i.name == "Enabled" && i.val == Val::D(0)));
        assert!(REG.iter().any(|i| i.cat == Cat::MenuDelay && i.name == "MenuShowDelay" && i.val == Val::S("200")));
        assert!(REG.iter().any(|i| i.cat == Cat::LastActiveClick && i.name == "LastActiveClick" && i.val == Val::D(1)));
        assert!(REG.iter().any(|i| i.cat == Cat::BlackTaskbar && i.name == "StartColorMenu" && i.val == Val::D(0xFF00_0000)));
        // Every category is listed once in Cat::ALL and none of the new ones is Windows 11-only.
        for c in [Cat::AdvertisingId, Cat::BlackTaskbar, Cat::MenuDelay, Cat::LastActiveClick] {
            assert_eq!(Cat::ALL.iter().filter(|x| **x == c).count(), 1);
            assert!(!c.is_windows_11_only());
        }
    }
}

#[cfg(test)]
mod chrome_acro_tests {
    use super::*;

    #[test]
    fn chrome_ai_has_18_policies_with_the_documented_off_values() {
        let items: Vec<&RegItem> = REG.iter().filter(|i| i.cat == Cat::ChromeAI).collect();
        assert_eq!(items.len(), 18);
        let count = |v: u32| items.iter().filter(|i| i.val == Val::D(v)).count();
        assert_eq!((count(1), count(2), count(0)), (10, 7, 1));
        assert!(items.iter().all(|i| i.path == CHROME_POL));
        assert!(items.iter().any(|i| i.name == "BuiltInAIAPIsEnabled" && i.val == Val::D(0)));
        assert!(items.iter().any(|i| i.name == "HelpMeWriteSettings" && i.val == Val::D(2)));
        assert!(!Cat::ChromeAI.default_on() && !Cat::AcroTray.default_on());
        let mut c = ViewCtx { build: 19045, expert: false, home: false, recall: false, ai_host: false, unified_memory: false, chrome: false, acrobat: false };
        assert!(!Cat::ChromeAI.is_visible(c) && !Cat::AcroTray.is_visible(c));
        c.chrome = true;
        c.acrobat = true;
        assert!(Cat::ChromeAI.is_visible(c) && Cat::AcroTray.is_visible(c));
        c.build = 26200;
        assert!(Cat::ChromeAI.is_visible(c) && Cat::AcroTray.is_visible(c));
    }
}

#[cfg(test)]
mod edge_pdf_tests {
    use super::*;

    #[test]
    fn edge_pdf_card_is_opt_in_and_writes_zero() {
        let items: Vec<&RegItem> = REG.iter().filter(|i| i.cat == Cat::EdgePdf).collect();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].path, EDGE_POL);
        assert_eq!(items[0].name, "ShowPDFDefaultRecommendationsEnabled");
        assert_eq!(items[0].val, Val::D(0));
        assert!(!Cat::EdgePdf.default_on());
        assert_eq!(Cat::EdgePdf.tab(), Tab::PrivacyClutter);
        let pos = |c: Cat| Cat::ALL.iter().position(|x| *x == c).unwrap();
        assert_eq!(pos(Cat::EdgePdf), pos(Cat::Copilot) + 1);
        let c = ViewCtx { build: 19045, expert: false, home: false, recall: false, ai_host: false, unified_memory: false, chrome: false, acrobat: false };
        assert!(Cat::EdgePdf.is_visible(c));
    }
}
