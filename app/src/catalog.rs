//! Single source of truth for every value the app writes. Mirrors scripts\TweakCommon.ps1 Get-TweakManifest
//! (same path strings, so state.json is shared with the PowerShell kit).

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Cat {
    Cleanup,
    Updates,
    Notifications,
    BlockWin11,
    Copilot,
    Spotlight,
    StartSearch,
    Scoobe,
    GodMode,
    /// OneDrive removal wizard only. Deliberately NOT in Cat::ALL: Apply all / Revert all never touch OneDrive.
    OneDrive,
}

impl Cat {
    pub const ALL: [Cat; 9] = [
        Cat::Cleanup,
        Cat::Updates,
        Cat::Notifications,
        Cat::BlockWin11,
        Cat::Copilot,
        Cat::Spotlight,
        Cat::StartSearch,
        Cat::Scoobe,
        Cat::GodMode,
    ];
    /// Name used in state.json "Category" (matches the PowerShell kit).
    pub fn id(self) -> &'static str {
        match self {
            Cat::Cleanup => "Cleanup",
            Cat::Updates => "Updates",
            Cat::Notifications => "Notifications",
            Cat::BlockWin11 => "BlockWin11",
            Cat::Copilot => "Copilot",
            Cat::Spotlight => "Spotlight",
            Cat::StartSearch => "StartSearch",
            Cat::Scoobe => "Scoobe",
            Cat::GodMode => "GodMode",
            Cat::OneDrive => "OneDrive",
        }
    }
    /// Short plain name for messages (the full title is used on the checkbox).
    pub fn short(self) -> &'static str {
        match self {
            Cat::Cleanup => "SoftwareDistribution cleanup",
            Cat::Updates => "Windows Update kill",
            Cat::Notifications => "Update notifications",
            Cat::BlockWin11 => "Block Windows 11 upgrade",
            Cat::Copilot => "Remove Copilot",
            Cat::Spotlight => "Spotlight, news and widgets",
            Cat::StartSearch => "Start search (no Bing / web results)",
            Cat::Scoobe => "Setup prompts (Let's finish setting up)",
            Cat::GodMode => "God Mode folder",
            Cat::OneDrive => "OneDrive removal",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Cat::Cleanup => "SoftwareDistribution cleanup (Download, PostRebootEventCache.V2, ReportingEvents.log)",
            Cat::Updates => "Kill Windows Update hard (policies + no-connect + services incl. WaaSMedic + tasks + firewall)",
            Cat::Notifications => "Disable Windows Update notifications / restart nags",
            Cat::BlockWin11 => "Block Windows 11 upgrade (pin Windows 10 22H2)",
            Cat::Copilot => "Remove Copilot and keep it gone",
            Cat::Spotlight => "Remove Spotlight, lock-screen tips, news feed, widgets",
            Cat::StartSearch => "Remove Bing and web results from Start search",
            Cat::Scoobe => "Turn off \"Let's finish setting up your device\" prompts",
            Cat::GodMode => "Create God Mode folder on Desktop",
            Cat::OneDrive => "OneDrive removal (wizard only)",
        }
    }
}

impl Cat {
    /// True for tweaks that are a *state* (settings in place) which the launch check can read.
    /// The SoftwareDistribution cleanup is an action, and the OneDrive wizard has its own status, so neither gets a tag.
    pub fn has_state(self) -> bool {
        !matches!(self, Cat::Cleanup | Cat::OneDrive)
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

/// First Windows 11 production build. Values with min_build == this are skipped on Windows 10.
pub const WIN11_BUILD: u32 = 22000;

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
    r!(Copilot, r"HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", Val::D(1), Core),
    r!(Copilot, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", Val::D(1), Core),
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
    r!(Spotlight, ADV, "TaskbarDa", Val::D(0), BestEffort, win11),
    r!(Spotlight, r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search", "EnableDynamicContentInWSB", Val::D(0), Core),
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
    // OneDrive blocks (written only by the wizard's Remove step; Microsoft Learn: OneDrive GPOs + Policy CSP System/DisableOneDriveFileSync)
    r!(OneDrive, OD_WINPOL, "DisableFileSyncNGSC", Val::D(1), Core),
    r!(OneDrive, OD_POL_CU, "DisablePersonalSync", Val::D(1), Core),
    r!(OneDrive, OD_POL_LM, "KFMBlockOptIn", Val::D(1), Core),
    r!(OneDrive, OD_POL_LM, "PreventNetworkTrafficPreUserSignIn", Val::D(1), Core),
];

// ---------------- OneDrive wizard ----------------
/// "Prevent the usage of OneDrive for file storage" (SkyDrive.admx): no sync, hidden from the Explorer nav pane, no file picker.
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
pub const LOCK_SERVICES: &[&str] = &["WaaSMedicSvc"];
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
        for c in [Cat::Updates, Cat::Notifications, Cat::BlockWin11, Cat::Copilot, Cat::Spotlight, Cat::StartSearch, Cat::Scoobe, Cat::GodMode] {
            assert!(c.has_state());
        }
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
