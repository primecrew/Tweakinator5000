//! Thin Windows system layer: registry (winreg), child processes (sc.exe / taskkill / powershell.exe,
//! always local, never network), elevation, known folders.
use std::os::windows::process::CommandExt;
use std::process::Command;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq)]
pub enum Cur {
    Absent,
    D(u32),
    S(String),
    Other(String), // value exists with an unexpected type; kind name
}

impl Cur {
    pub fn show(&self) -> String {
        match self {
            Cur::Absent => "<absent>".into(),
            Cur::D(v) => format!("{v} (DWord)"),
            Cur::S(s) => format!("\"{s}\" (String)"),
            Cur::Other(k) => format!("<{k}>"),
        }
    }
    pub fn as_text(&self) -> Option<String> {
        match self {
            Cur::D(v) => Some(v.to_string()),
            Cur::S(s) => Some(s.clone()),
            _ => None,
        }
    }
}

/// "HKLM:\SOFTWARE\..." -> (hive, "SOFTWARE\...")
fn split(path: &str) -> (RegKey, String) {
    let (h, rest) = path.split_once(":\\").unwrap_or(("HKLM", path));
    let hive = match h.to_ascii_uppercase().as_str() {
        "HKCU" => RegKey::predef(HKEY_CURRENT_USER),
        "HKU" => RegKey::predef(HKEY_USERS),
        _ => RegKey::predef(HKEY_LOCAL_MACHINE),
    };
    (hive, rest.to_string())
}

pub fn key_exists(path: &str) -> bool {
    let (hive, sub) = split(path);
    hive.open_subkey_with_flags(&sub, KEY_READ).is_ok()
}

pub fn reg_get(path: &str, name: &str) -> Cur {
    let (hive, sub) = split(path);
    let Ok(k) = hive.open_subkey_with_flags(&sub, KEY_READ) else { return Cur::Absent };
    match k.get_raw_value(name) {
        Err(_) => Cur::Absent,
        Ok(RegValue { vtype, bytes }) => match vtype {
            REG_DWORD if bytes.len() >= 4 => Cur::D(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]])),
            REG_SZ | REG_EXPAND_SZ => {
                let w: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                let s = String::from_utf16_lossy(&w);
                Cur::S(s.trim_end_matches('\0').to_string())
            }
            other => Cur::Other(format!("{other:?}")),
        },
    }
}

/// Raw bytes of a REG_BINARY value (None when absent or another type).
pub fn reg_get_binary(path: &str, name: &str) -> Option<Vec<u8>> {
    let (hive, sub) = split(path);
    let k = hive.open_subkey_with_flags(&sub, KEY_READ).ok()?;
    let v = k.get_raw_value(name).ok()?;
    if v.vtype == REG_BINARY {
        Some(v.bytes)
    } else {
        None
    }
}

pub fn reg_set_dword(path: &str, name: &str, v: u32) -> Result<(), String> {
    let (hive, sub) = split(path);
    let (k, _) = hive.create_subkey(&sub).map_err(|e| e.to_string())?;
    k.set_value(name, &v).map_err(|e| e.to_string())
}

pub fn reg_set_string(path: &str, name: &str, v: &str) -> Result<(), String> {
    let (hive, sub) = split(path);
    let (k, _) = hive.create_subkey(&sub).map_err(|e| e.to_string())?;
    k.set_value(name, &v.to_string()).map_err(|e| e.to_string())
}

pub fn reg_set_expand(path: &str, name: &str, v: &str) -> Result<(), String> {
    let (hive, sub) = split(path);
    let (k, _) = hive.create_subkey(&sub).map_err(|e| e.to_string())?;
    let mut bytes: Vec<u8> = v.encode_utf16().chain(std::iter::once(0)).flat_map(|c| c.to_le_bytes()).collect();
    bytes.shrink_to_fit();
    k.set_raw_value(name, &RegValue { vtype: REG_EXPAND_SZ, bytes }).map_err(|e| e.to_string())
}

/// Raw kind name of a value ("String", "ExpandString", "DWord", ...) as PowerShell's GetValueKind reports it.
pub fn reg_kind(path: &str, name: &str) -> Option<&'static str> {
    let (hive, sub) = split(path);
    let k = hive.open_subkey_with_flags(&sub, KEY_READ).ok()?;
    let v = k.get_raw_value(name).ok()?;
    Some(match v.vtype {
        REG_SZ => "String",
        REG_EXPAND_SZ => "ExpandString",
        REG_DWORD => "DWord",
        REG_QWORD => "QWord",
        REG_MULTI_SZ => "MultiString",
        _ => "Binary",
    })
}

pub fn reg_subkeys(path: &str) -> Vec<String> {
    let (hive, sub) = split(path);
    let Ok(k) = hive.open_subkey_with_flags(&sub, KEY_READ) else { return vec![] };
    k.enum_keys().flatten().collect()
}

pub fn reg_value_names(path: &str) -> Vec<String> {
    let (hive, sub) = split(path);
    let Ok(k) = hive.open_subkey_with_flags(&sub, KEY_READ) else { return vec![] };
    k.enum_values().flatten().map(|(n, _)| n).collect()
}

pub fn reg_delete_value(path: &str, name: &str) -> Result<(), String> {
    let (hive, sub) = split(path);
    let k = hive.open_subkey_with_flags(&sub, KEY_SET_VALUE).map_err(|e| e.to_string())?;
    k.delete_value(name).map_err(|e| e.to_string())
}

pub fn reg_create_key(path: &str) -> Result<(), String> {
    let (hive, sub) = split(path);
    hive.create_subkey(&sub).map(|_| ()).map_err(|e| e.to_string())
}

pub fn reg_delete_key(path: &str) -> Result<(), String> {
    let (hive, sub) = split(path);
    hive.delete_subkey_all(&sub).map_err(|e| e.to_string())
}

/// Run a local executable hidden; returns (success, stdout+stderr).
pub fn run(exe: &str, args: &[&str]) -> (bool, String) {
    match Command::new(exe).args(args).creation_flags(CREATE_NO_WINDOW).output() {
        Ok(o) => {
            let mut s = String::from_utf8_lossy(&o.stdout).to_string();
            let e = String::from_utf8_lossy(&o.stderr);
            if !e.trim().is_empty() {
                s.push_str(&e);
            }
            (o.status.success(), s.trim().to_string())
        }
        Err(e) => (false, e.to_string()),
    }
}

/// Run a PowerShell snippet (local only). Used where Windows has no simple Win32 API:
/// Appx removal, scheduled-task enumeration/changes, restore point, service stop/start.
pub fn ps(script: &str) -> (bool, String) {
    let full = format!("$ErrorActionPreference='Stop'; $ProgressPreference='SilentlyContinue'; {script}");
    run(
        "powershell.exe",
        &["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", &full],
    )
}

pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

pub fn is_admin() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

/// Re-launch this exe with the "runas" verb (UAC). Returns true if the elevated copy started.
pub fn relaunch_elevated() -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let Ok(exe) = std::env::current_exe() else { return false };
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let verb = w("runas");
    let file = w(&exe.to_string_lossy());
    let r = unsafe {
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
    };
    (r as isize) > 32
}

/// The Desktop of the account this process runs as: SHGetKnownFolderPath(FOLDERID_Desktop) (honours OneDrive /
/// redirected Desktops), else %USERPROFILE%\Desktop. No hard-coded user names.
pub fn desktop_dir() -> std::path::PathBuf {
    dirs::desktop_dir().filter(|p| p.exists()).unwrap_or_else(|| {
        let home = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).or_else(dirs::home_dir).unwrap_or_else(|| std::path::PathBuf::from(r"C:\Users\Public"));
        home.join("Desktop")
    })
}

/// Public Desktop (`C:\Users\Public\Desktop` by default): SHGetKnownFolderPath(FOLDERID_PublicDesktop), else %PUBLIC%\Desktop.
pub fn public_desktop_dir() -> std::path::PathBuf {
    use windows_sys::Win32::UI::Shell::FOLDERID_PublicDesktop;
    if let Some(s) = known_folder(&FOLDERID_PublicDesktop) {
        let p = std::path::PathBuf::from(s);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    if let Some(pub_) = std::env::var_os("PUBLIC") {
        return std::path::PathBuf::from(pub_).join("Desktop");
    }
    std::path::PathBuf::from(r"C:\Users\Public\Desktop")
}

/// %VAR% expansion from this process's environment (enough for User Shell Folders / Run values).
pub fn expand_env(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        match after.find('%') {
            Some(j) if j > 0 => {
                let var = &after[..j];
                match std::env::var(var) {
                    Ok(v) => out.push_str(&v),
                    Err(_) => {
                        out.push('%');
                        out.push_str(var);
                        out.push('%');
                    }
                }
                rest = &after[j + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn wide_to_string(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe {
        let mut n = 0;
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}

/// "DOMAIN\user" of the account this process (the elevated one) runs as.
pub fn process_user() -> String {
    use windows_sys::Win32::System::WindowsProgramming::GetUserNameW;
    let mut buf = [0u16; 260];
    let mut n = buf.len() as u32;
    let user = if unsafe { GetUserNameW(buf.as_mut_ptr(), &mut n) } != 0 { wide_to_string(buf.as_ptr()) } else { std::env::var("USERNAME").unwrap_or_default() };
    let dom = std::env::var("USERDOMAIN").unwrap_or_default();
    if dom.is_empty() { user } else { format!("{dom}\\{user}") }
}

/// "DOMAIN\user" signed in to this Windows session (WTSQuerySessionInformation). With an over-the-shoulder UAC
/// elevation (a different admin account typed in), this differs from process_user(): HKCU, %LOCALAPPDATA% and the
/// Desktop then belong to the admin account, not to the person sitting at the PC.
pub fn session_user() -> Option<String> {
    use windows_sys::Win32::System::RemoteDesktop::{WTSFreeMemory, WTSQuerySessionInformationW, WTSUserName, WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION};
    const WTS_DOMAIN_NAME: i32 = 7;
    let q = |class: i32| -> Option<String> {
        let mut p: *mut u16 = std::ptr::null_mut();
        let mut n = 0u32;
        let ok = unsafe { WTSQuerySessionInformationW(WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, class, &mut p, &mut n) };
        if ok == 0 || p.is_null() {
            return None;
        }
        let s = wide_to_string(p);
        unsafe { WTSFreeMemory(p as _) };
        Some(s)
    };
    let user = q(WTSUserName)?;
    if user.is_empty() {
        return None;
    }
    let dom = q(WTS_DOMAIN_NAME).unwrap_or_default();
    Some(if dom.is_empty() { user } else { format!("{dom}\\{user}") })
}

/// Some((elevated, signed_in)) when the elevated account is not the signed-in user.
pub fn user_mismatch() -> Option<(String, String)> {
    let me = process_user();
    let s = session_user()?;
    let parts = |x: &str| -> (String, String) {
        match x.rsplit_once('\\') {
            Some((d, u)) => (d.to_ascii_lowercase(), u.to_ascii_lowercase()),
            None => (String::new(), x.to_ascii_lowercase()),
        }
    };
    let ((d1, u1), (d2, u2)) = (parts(&me), parts(&s));
    let same = u1 == u2 && (d1.is_empty() || d2.is_empty() || d1 == d2);
    (!same).then_some((me, s))
}

/// Current path of a Windows known folder for this process's user (SHGetKnownFolderPath).
pub fn known_folder(id: &windows_sys::core::GUID) -> Option<String> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;
    let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
    let hr = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut p) };
    let s = (hr >= 0).then(|| wide_to_string(p));
    unsafe { CoTaskMemFree(p as _) };
    s
}

/// Points a known folder at `path` (SHSetKnownFolderPath; updates User Shell Folders and notifies Explorer).
/// Moves nothing: files are copied separately by the caller.
pub fn set_known_folder(id: &windows_sys::core::GUID, path: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows_sys::Win32::UI::Shell::SHSetKnownFolderPath;
    let w: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let init = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let hr = SHSetKnownFolderPath(id, 0, std::ptr::null_mut(), w.as_ptr());
        if init >= 0 {
            CoUninitialize();
        }
        if hr >= 0 { Ok(()) } else { Err(format!("SHSetKnownFolderPath HRESULT 0x{:08X}", hr as u32)) }
    }
}

/// Start a program (or open a folder) as the signed-in user's shell would, i.e. NOT elevated: explorer.exe hands
/// it to the running desktop shell. Needed for OneDrive.exe, which refuses to run with full admin rights.
pub fn shell_open_unelevated(target: &str) -> bool {
    Command::new("explorer.exe").arg(target).spawn().is_ok()
}

pub fn os_summary() -> String {
    let p = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let g = |n: &str| reg_get(p, n).as_text().unwrap_or_default();
    format!(
        "{} | {} | {} | build {}.{} | {} | user {}",
        g("ProductName"),
        g("EditionID"),
        g("DisplayVersion"),
        g("CurrentBuild"),
        g("UBR"),
        std::env::var("COMPUTERNAME").unwrap_or_default(),
        process_user()
    )
}

/// CurrentBuild from the Windows NT key (19045 = 22H2, 22000+ = Windows 11).
pub fn os_build() -> u32 {
    let p = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    reg_get(p, "CurrentBuild").as_text().and_then(|s| s.parse().ok()).unwrap_or(0)
}

pub fn os_product_name() -> String {
    let p = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    reg_get(p, "ProductName").as_text().unwrap_or_default()
}

pub fn is_windows_11() -> bool {
    os_build() >= crate::catalog::WIN11_BUILD || os_product_name().to_ascii_lowercase().contains("windows 11")
}

/// Temp folders of the real user profiles on this PC (ProfileList S-1-5-21-*), as (folder name, path).
/// Read-only; folders that do not exist are left out.
pub fn profile_temp_dirs() -> Vec<(String, std::path::PathBuf)> {
    let base = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";
    let mut v = vec![];
    for sid in reg_subkeys(base) {
        if !sid.starts_with("S-1-5-21-") {
            continue;
        }
        let Cur::S(img) = reg_get(&format!("{base}\\{sid}"), "ProfileImagePath") else { continue };
        let prof = std::path::PathBuf::from(expand_env(&img));
        let name = prof.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| sid.clone());
        let t = prof.join("AppData").join("Local").join("Temp");
        if t.is_dir() {
            v.push((name, t));
        }
    }
    v
}

/// Reasons a reboot appears to be pending (empty = none). Read-only.
pub fn reboot_pending_reasons() -> Vec<String> {
    let mut v = vec![];
    if key_exists(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired") {
        v.push("Windows Update reports a reboot is required".into());
    }
    if key_exists(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending") {
        v.push("Component servicing reports a reboot is pending".into());
    }
    if key_exists(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\PostRebootReporting") {
        v.push("Windows Update is waiting to report after a reboot".into());
    }
    match reg_get(r"HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager", "PendingFileRenameOperations") {
        Cur::Absent => {}
        Cur::S(s) if s.trim().is_empty() => {}
        Cur::Other(_) | Cur::S(_) | Cur::D(_) => v.push("Windows has file renames waiting for a reboot".into()),
    }
    v
}

/// Whether the signed-in session account is in the local Administrators group.
pub fn session_user_is_admin() -> Option<bool> {
    if user_mismatch().is_none() {
        return Some(is_admin());
    }
    let sess = session_user()?;
    let short = sess.rsplit_once('\\').map(|(_, u)| u).unwrap_or(&sess);
    let (_, out) = run("net.exe", &["localgroup", "Administrators"]);
    if out.trim().is_empty() {
        return None;
    }
    let full = sess.to_ascii_lowercase();
    let short = short.to_ascii_lowercase();
    Some(out.lines().any(|l| {
        let t = l.trim().to_ascii_lowercase();
        !t.is_empty()
            && !t.starts_with("alias")
            && !t.starts_with("comment")
            && !t.starts_with("members")
            && !t.starts_with("the command")
            && !t.starts_with("---")
            && (t == full || t == short || t.ends_with(&format!("\\{short}")))
    }))
}

fn dword_at(path: &str, name: &str) -> Option<u32> {
    match reg_get(path, name) {
        Cur::D(v) => Some(v),
        _ => None,
    }
}

/// Third-party antivirus display names from Security Center (excludes Microsoft Defender).
pub fn third_party_antivirus() -> Vec<String> {
    let (_, out) = ps(
        "Get-CimInstance -Namespace root/SecurityCenter2 -ClassName AntiVirusProduct -ErrorAction SilentlyContinue | ForEach-Object { $_.displayName }",
    );
    out.lines()
        .map(|l| l.trim().to_string())
        .filter(|n| {
            if n.is_empty() {
                return false;
            }
            let l = n.to_ascii_lowercase();
            !l.contains("windows defender") && !l.contains("microsoft defender")
        })
        .collect()
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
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
        if self.enable_lua == Some(0) {
            return "User Account Control is off".into();
        }
        let consent = match self.consent_admin {
            Some(0) => "Elevate without prompting",
            Some(1) => "Prompt for credentials on the secure desktop",
            Some(2) => "Prompt for consent on the secure desktop",
            Some(3) => "Prompt for credentials",
            Some(4) => "Prompt for consent",
            Some(5) => "Prompt for consent for non-Windows programs (Windows default)",
            Some(n) => return format!("UAC is on (ConsentPromptBehaviorAdmin = {n})"),
            None => return if self.enable_lua.is_none() && self.consent_admin.is_none() {
                "UAC level could not be read".into()
            } else {
                "UAC is on".into()
            },
        };
        format!("UAC is on — {consent}")
    }
}

/// Read-only snapshot of this PC, used by the pre-flight check. Changes nothing.
pub fn preflight() -> Preflight {
    const UAC: &str = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System";
    const TAMPER: &str = r"HKLM:\SOFTWARE\Microsoft\Windows Defender\Features";
    Preflight {
        elevated: is_admin(),
        process_user: process_user(),
        session_user: session_user(),
        session_is_admin: session_user_is_admin(),
        mismatch: user_mismatch(),
        enable_lua: dword_at(UAC, "EnableLUA"),
        consent_admin: dword_at(UAC, "ConsentPromptBehaviorAdmin"),
        tamper_on: dword_at(TAMPER, "TamperProtection").map(|v| v == 5),
        third_party_av: third_party_antivirus(),
        reboot_pending: reboot_pending_reasons(),
        build: os_build(),
        product_name: os_product_name(),
        windows11: is_windows_11(),
    }
}

// ---------------- registry key security (service keys only) ----------------
// Used ONLY for HKLM\SYSTEM\CurrentControlSet\Services\<update service>. Never for files or binaries.
mod sec {
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, ERROR_SUCCESS, HANDLE, LUID};
    use windows_sys::Win32::Security::Authorization::{
        ConvertSecurityDescriptorToStringSecurityDescriptorW, ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, DACL_SECURITY_INFORMATION, GROUP_SECURITY_INFORMATION, LUID_AND_ATTRIBUTES,
        OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Registry::{RegCloseKey, RegGetKeySecurity, RegOpenKeyExW, RegSetKeySecurity, HKEY, HKEY_LOCAL_MACHINE};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    const READ_CONTROL: u32 = 0x0002_0000;
    const WRITE_DAC: u32 = 0x0004_0000;
    const WRITE_OWNER: u32 = 0x0008_0000;
    pub const OGD: u32 = OWNER_SECURITY_INFORMATION | GROUP_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;
    pub const OWNER: u32 = OWNER_SECURITY_INFORMATION;
    pub const DACL: u32 = DACL_SECURITY_INFORMATION;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Enables a privilege the elevated admin token already holds (SeTakeOwnership / SeRestore).
    pub fn enable_privilege(name: &str) -> Result<(), String> {
        unsafe {
            let mut tok: HANDLE = std::ptr::null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut tok) == 0 {
                return Err(format!("OpenProcessToken: {}", std::io::Error::last_os_error()));
            }
            let mut luid = LUID { LowPart: 0, HighPart: 0 };
            let n = w(name);
            if LookupPrivilegeValueW(std::ptr::null(), n.as_ptr(), &mut luid) == 0 {
                CloseHandle(tok);
                return Err(format!("LookupPrivilegeValue {name}: {}", std::io::Error::last_os_error()));
            }
            let tp = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }] };
            let ok = AdjustTokenPrivileges(tok, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut());
            let err = std::io::Error::last_os_error();
            CloseHandle(tok);
            // AdjustTokenPrivileges returns success with ERROR_NOT_ALL_ASSIGNED (1300) if the token lacks it.
            if ok == 0 || err.raw_os_error() == Some(1300) {
                return Err(format!("{name} not available: {err}"));
            }
            Ok(())
        }
    }

    fn open(sub: &str, access: u32) -> Result<HKEY, String> {
        open_opts(sub, access, 0)
    }

    fn open_opts(sub: &str, access: u32, options: u32) -> Result<HKEY, String> {
        let s = w(sub);
        let mut h: HKEY = std::ptr::null_mut();
        let r = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, s.as_ptr(), options, access, &mut h) };
        if r != ERROR_SUCCESS {
            return Err(format!("open HKLM\\{sub}: {}", std::io::Error::from_raw_os_error(r as i32)));
        }
        Ok(h)
    }

    /// REG_OPTION_BACKUP_RESTORE: open for backup/restore, ignoring the DACL, when the matching privilege is enabled.
    const REG_OPTION_BACKUP_RESTORE: u32 = 0x0004;

    /// Try a normal open first; if the DACL denies the right, enable backup/restore/take-ownership and retry.
    fn open_with_backup(sub: &str, access: u32) -> Result<HKEY, String> {
        match open(sub, access) {
            Ok(h) => Ok(h),
            Err(first) => {
                let _ = enable_privilege("SeBackupPrivilege");
                let _ = enable_privilege("SeRestorePrivilege");
                let _ = enable_privilege("SeTakeOwnershipPrivilege");
                open_opts(sub, access, REG_OPTION_BACKUP_RESTORE).map_err(|e| format!("{first}; retry with backup/restore: {e}"))
            }
        }
    }

    /// Owner + group + DACL of HKLM\<sub> as SDDL.
    pub fn get_sddl(sub: &str) -> Result<String, String> {
        let h = open_with_backup(sub, READ_CONTROL)?;
        unsafe {
            let mut len = 0u32;
            RegGetKeySecurity(h, OGD, std::ptr::null_mut(), &mut len);
            let mut buf = vec![0u8; len.max(64) as usize];
            let r = RegGetKeySecurity(h, OGD, buf.as_mut_ptr() as PSECURITY_DESCRIPTOR, &mut len);
            RegCloseKey(h);
            if r != ERROR_SUCCESS {
                return Err(format!("RegGetKeySecurity: {}", std::io::Error::from_raw_os_error(r as i32)));
            }
            let mut p: *mut u16 = std::ptr::null_mut();
            if ConvertSecurityDescriptorToStringSecurityDescriptorW(buf.as_mut_ptr() as PSECURITY_DESCRIPTOR, SDDL_REVISION_1, OGD, &mut p, std::ptr::null_mut()) == 0 {
                return Err(format!("SD->SDDL: {}", std::io::Error::last_os_error()));
            }
            let mut n = 0;
            while *p.add(n) != 0 {
                n += 1;
            }
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            LocalFree(p as _);
            Ok(s)
        }
    }

    /// Writes the parts of `sddl` selected by `info` to HKLM\<sub> (handle-based: no propagation to subkeys).
    pub fn set_sddl(sub: &str, sddl: &str, info: u32) -> Result<(), String> {
        let mut access = 0;
        if info & OWNER != 0 {
            access |= WRITE_OWNER;
        }
        if info & (DACL | GROUP_SECURITY_INFORMATION) != 0 {
            access |= WRITE_DAC;
        }
        let h = open_with_backup(sub, access)?;
        unsafe {
            let s = w(sddl);
            let mut psd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(s.as_ptr(), SDDL_REVISION_1, &mut psd, std::ptr::null_mut()) == 0 {
                RegCloseKey(h);
                return Err(format!("bad SDDL '{sddl}': {}", std::io::Error::last_os_error()));
            }
            let r = RegSetKeySecurity(h, info, psd);
            LocalFree(psd as _);
            RegCloseKey(h);
            if r != ERROR_SUCCESS {
                return Err(format!("RegSetKeySecurity: {}", std::io::Error::from_raw_os_error(r as i32)));
            }
        }
        Ok(())
    }
}

/// "HKLM:\SYSTEM\..." -> "SYSTEM\..."
fn hklm_sub(path: &str) -> String {
    path.split_once(":\\").map(|(_, r)| r.to_string()).unwrap_or_else(|| path.to_string())
}

pub fn key_sddl(path: &str) -> Result<String, String> {
    sec::get_sddl(&hklm_sub(path))
}

/// Ensure SeTakeOwnershipPrivilege + SeRestorePrivilege are enabled (needed to take and to give back ownership).
pub fn enable_owner_privileges() -> Result<(), String> {
    sec::enable_privilege("SeTakeOwnershipPrivilege")?;
    sec::enable_privilege("SeRestorePrivilege")?;
    // Best-effort: lets us read a DACL that denies Administrators READ_CONTROL (WaaSMedicSvc often does).
    let _ = sec::enable_privilege("SeBackupPrivilege");
    Ok(())
}

/// Take ownership of an HKLM key for BUILTIN\Administrators, then write `dacl_sddl` ("D:...") as its DACL.
pub fn take_key(path: &str, dacl_sddl: &str) -> Result<(), String> {
    enable_owner_privileges()?;
    let sub = hklm_sub(path);
    sec::set_sddl(&sub, "O:BA", sec::OWNER)?;
    sec::set_sddl(&sub, dacl_sddl, sec::DACL)
}

/// Put back a recorded owner + group + DACL (SeRestorePrivilege lets us hand ownership back to SYSTEM / TrustedInstaller).
pub fn restore_key(path: &str, sddl: &str) -> Result<(), String> {
    enable_owner_privileges()?;
    sec::set_sddl(&hklm_sub(path), sddl, sec::OGD)
}

/// Parse SDDL with the Win32 APIs: Administrators own the key, and a deny ACE withholds KEY_SET_VALUE (0x2) from SYSTEM.
/// Preferred over string matching because Windows may emit the alias `DC` or expand SIDs.
pub fn lock_sddl_ok_win(sddl: &str) -> Result<bool, String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::{
        ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW, SDDL_REVISION_1,
    };
    use windows_sys::Win32::Security::{
        EqualSid, GetAce, GetSecurityDescriptorDacl, GetSecurityDescriptorOwner, ACE_HEADER, ACL, PSECURITY_DESCRIPTOR, PSID,
    };

    const ACCESS_DENIED_ACE_TYPE: u8 = 0x01;
    const KEY_SET_VALUE: u32 = 0x0002;

    fn wsid(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let wide: Vec<u16> = sddl.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut psd: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(wide.as_ptr(), SDDL_REVISION_1, &mut psd, std::ptr::null_mut()) == 0 {
            return Err(format!("SDDL parse: {}", std::io::Error::last_os_error()));
        }
        let mut owner: PSID = std::ptr::null_mut();
        let mut defaulted = 0i32;
        if GetSecurityDescriptorOwner(psd, &mut owner, &mut defaulted) == 0 {
            LocalFree(psd as _);
            return Err(format!("GetSecurityDescriptorOwner: {}", std::io::Error::last_os_error()));
        }
        let mut ba: PSID = std::ptr::null_mut();
        let ba_s = wsid("S-1-5-32-544");
        let _ = ConvertStringSidToSidW(ba_s.as_ptr(), &mut ba);
        let owner_ok = !owner.is_null() && !ba.is_null() && EqualSid(owner, ba) != 0;
        if !ba.is_null() {
            LocalFree(ba as _);
        }

        let mut present = 0i32;
        let mut dacl_def = 0i32;
        let mut dacl: *mut ACL = std::ptr::null_mut();
        if GetSecurityDescriptorDacl(psd, &mut present, &mut dacl, &mut dacl_def) == 0 || present == 0 || dacl.is_null() {
            LocalFree(psd as _);
            return Ok(false);
        }
        let mut sys_sid: PSID = std::ptr::null_mut();
        let sys_s = wsid("S-1-5-18");
        let _ = ConvertStringSidToSidW(sys_s.as_ptr(), &mut sys_sid);
        let ace_count = (*dacl).AceCount;
        let mut has_deny = false;
        for i in 0..ace_count {
            let mut ace: *mut core::ffi::c_void = std::ptr::null_mut();
            if GetAce(dacl, i as u32, &mut ace) == 0 || ace.is_null() {
                continue;
            }
            let hdr = ace as *const ACE_HEADER;
            if (*hdr).AceType != ACCESS_DENIED_ACE_TYPE {
                continue;
            }
            let mask = ace.cast::<u8>().add(4).cast::<u32>().read_unaligned();
            let sid = ace.cast::<u8>().add(8) as PSID;
            if (mask & KEY_SET_VALUE) != 0 && !sys_sid.is_null() && EqualSid(sid, sys_sid) != 0 {
                has_deny = true;
                break;
            }
        }
        if !sys_sid.is_null() {
            LocalFree(sys_sid as _);
        }
        LocalFree(psd as _);
        Ok(owner_ok && has_deny)
    }
}


pub fn display_version() -> String {
    let p = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    reg_get(p, "DisplayVersion").as_text().unwrap_or_default()
}

pub fn edition_id() -> String {
    let p = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    reg_get(p, "EditionID").as_text().unwrap_or_default()
}

/// Home SKUs (Core, CoreN, CoreSingleLanguage, CoreCountrySpecific, and "Home" / "HomeN" if seen).
pub fn is_home_edition() -> bool {
    matches!(
        edition_id().to_ascii_lowercase().as_str(),
        "core" | "coren" | "home" | "homen" | "coresinglelanguage" | "corecountryspecific"
    )
}

pub fn local_app_data() -> std::path::PathBuf {
    if let Some(p) = std::env::var_os("LOCALAPPDATA") {
        return std::path::PathBuf::from(p);
    }
    dirs::data_local_dir().unwrap_or_else(|| {
        let home = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from).unwrap_or_else(|| std::path::PathBuf::from(r"C:\Users\Public"));
        home.join("AppData").join("Local")
    })
}

/// Per-user app data for this program (desktop-layout snapshots, etc.). No machine-wide personal names.
pub fn app_data_dir() -> std::path::PathBuf {
    local_app_data().join("PrimeCrew").join("Tweakinator5000")
}

/// Profile directory of the signed-in session user (ProfileList), when it can be resolved.
pub fn session_profile_dir() -> Option<std::path::PathBuf> {
    let sess = session_user()?;
    profile_dir_for_account(&sess)
}

pub(crate) fn sid_string_for_account(account: &str) -> Option<String> {
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows_sys::Win32::Security::LookupAccountNameW;
    let name: Vec<u16> = account.encode_utf16().chain(std::iter::once(0)).collect();
    let mut sid_len = 0u32;
    let mut dom_len = 0u32;
    let mut use_ty = 0i32;
    unsafe {
        LookupAccountNameW(std::ptr::null(), name.as_ptr(), std::ptr::null_mut(), &mut sid_len, std::ptr::null_mut(), &mut dom_len, &mut use_ty);
    }
    if sid_len == 0 {
        return None;
    }
    let mut sid = vec![0u8; sid_len as usize];
    let mut dom = vec![0u16; (dom_len.max(1)) as usize];
    let ok = unsafe {
        LookupAccountNameW(std::ptr::null(), name.as_ptr(), sid.as_mut_ptr() as _, &mut sid_len, dom.as_mut_ptr(), &mut dom_len, &mut use_ty)
    };
    if ok == 0 {
        return None;
    }
    let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
    let ok = unsafe { ConvertSidToStringSidW(sid.as_ptr() as _, &mut p) };
    if ok == 0 || p.is_null() {
        return None;
    }
    let s = wide_to_string(p);
    unsafe {
        LocalFree(p as _);
    }
    Some(s)
}

fn profile_dir_for_account(account: &str) -> Option<std::path::PathBuf> {
    let base = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";
    if let Some(sid) = sid_string_for_account(account) {
        if let Cur::S(img) = reg_get(&format!("{base}\\{sid}"), "ProfileImagePath") {
            let p = std::path::PathBuf::from(expand_env(&img));
            if p.is_dir() {
                return Some(p);
            }
        }
    }
    let short = account.rsplit_once('\\').map(|(_, u)| u).unwrap_or(account);
    let short_l = short.to_ascii_lowercase();
    for sid in reg_subkeys(base) {
        if !sid.starts_with("S-1-5-21-") {
            continue;
        }
        let Cur::S(img) = reg_get(&format!("{base}\\{sid}"), "ProfileImagePath") else { continue };
        let p = std::path::PathBuf::from(expand_env(&img));
        let name = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if name == short_l && p.is_dir() {
            return Some(p);
        }
    }
    None
}

/// Local AppData of the person signed in to this session. When this process was elevated with a
/// different administrator account, HKCU / %LOCALAPPDATA% belong to that administrator; this
/// follows the interactive user's profile instead (ProfileList). Falls back to this process's
/// Local AppData if the session profile cannot be resolved.
pub fn session_local_app_data() -> (std::path::PathBuf, Option<String>) {
    match user_mismatch() {
        None => (local_app_data(), None),
        Some((me, who)) => {
            if let Some(prof) = session_profile_dir() {
                let local = prof.join("AppData").join("Local");
                if local.is_dir() {
                    return (local, Some(format!("This app is running as {me}, but {who} is signed in. The icon cache of {who} will be rebuilt.")));
                }
            }
            (
                local_app_data(),
                Some(format!("This app is running as {me}, but {who} is signed in, and the signed-in profile could not be resolved. The cache in this process's Local AppData will be used. Sign in as {who} and run this again if the missing tile is on that account.")),
            )
        }
    }
}

/// (`<LocalAppData>\Microsoft\Windows\Explorer`, optional warning).
pub fn icon_cache_dir() -> (std::path::PathBuf, Option<String>) {
    let (local, warn) = session_local_app_data();
    (crate::iconcache::cache_dir_in(&local), warn)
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
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS, SM_CXSCREEN, SM_CYSCREEN};
    unsafe {
        DisplaySetup {
            width: GetSystemMetrics(SM_CXSCREEN),
            height: GetSystemMetrics(SM_CYSCREEN),
            monitors: GetSystemMetrics(SM_CMONITORS),
        }
    }
}

/// Best-effort: Recall.exe / ClickToDo.exe, or a SystemApps package folder whose name mentions them.
pub fn recall_present() -> bool {
    if !is_windows_11() {
        return false;
    }
    let root = expand_env(r"%SystemRoot%");
    for name in ["Recall.exe", "ClickToDo.exe"] {
        if std::path::Path::new(&format!(r"{root}\System32\{name}")).is_file() {
            return true;
        }
    }
    if let Ok(rd) = std::fs::read_dir(format!(r"{root}\SystemApps")) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_ascii_lowercase();
            if n.contains("recall") || n.contains("clicktodo") || n.contains("click2do") {
                return true;
            }
        }
    }
    false
}

/// Another archive program is registered so this user can still open .zip files if Explorer folders are turned off.
/// Returns a short name (for example "7-Zip") when one is found.
pub fn archive_app_registered() -> Option<String> {
    const APPS: &[(&str, &str)] = &[
        ("7-Zip", "7-Zip"),
        ("7-Zip.7z", "7-Zip"),
        ("NanaZip", "NanaZip"),
        ("NanaZip.Archive", "NanaZip"),
        ("WinRAR", "WinRAR"),
        ("WinRAR.ZIP", "WinRAR"),
        ("PeaZip", "PeaZip"),
        ("Bandizip", "Bandizip"),
        ("WinZip", "WinZip"),
        ("Applications\\7zFM.exe", "7-Zip"),
        ("Applications\\NanaZip.exe", "NanaZip"),
        ("Applications\\WinRAR.exe", "WinRAR"),
        ("Applications\\peazip.exe", "PeaZip"),
        ("Applications\\Bandizip.exe", "Bandizip"),
    ];
    let roots = [
        r"HKCU:\Software\Classes",
        r"HKLM:\SOFTWARE\Classes",
        r"HKCU:\Software\Classes\Applications",
        r"HKLM:\SOFTWARE\Classes\Applications",
    ];
    for (key, label) in APPS {
        for root in roots {
            if key_exists(&format!(r"{root}\{key}")) {
                return Some((*label).into());
            }
        }
        // Uninstall display names
        for un in [
            r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall",
        ] {
            for sub in reg_subkeys(un) {
                let p = format!(r"{un}\{sub}");
                if let Some(dn) = reg_get(&p, "DisplayName").as_text() {
                    if dn.to_ascii_lowercase().contains(&label.to_ascii_lowercase()) {
                        return Some(label.to_string());
                    }
                }
            }
        }
    }
    // .zip OpenWithProgids / default
    for root in [r"HKCU:\Software\Classes\.zip", r"HKLM:\SOFTWARE\Classes\.zip"] {
        if let Some(prog) = reg_get(root, "").as_text() {
            let low = prog.to_ascii_lowercase();
            if !low.is_empty() && !low.contains("compressedfolder") {
                return Some(prog);
            }
        }
        for name in reg_value_names(root) {
            let low = name.to_ascii_lowercase();
            if low.contains("7-zip") || low.contains("7zip") { return Some("7-Zip".into()); }
            if low.contains("nanazip") { return Some("NanaZip".into()); }
            if low.contains("winrar") { return Some("WinRAR".into()); }
            if low.contains("peazip") { return Some("PeaZip".into()); }
            if low.contains("bandizip") { return Some("Bandizip".into()); }
        }
        let ow = format!(r"{root}\OpenWithProgids");
        for name in reg_value_names(&ow) {
            let low = name.to_ascii_lowercase();
            if low.contains("compressedfolder") { continue; }
            if !low.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

/// Best-effort Explorer restart. If this process is elevated, Explorer may come back elevated; the caller should say so.
pub fn restart_explorer() -> Result<(), String> {
    let _ = run("taskkill.exe", &["/F", "/IM", "explorer.exe"]);
    std::thread::sleep(std::time::Duration::from_millis(400));
    start_explorer()
}

/// Start Explorer, preferring an unelevated launch so the shell does not come back with a full admin token.
pub fn start_explorer() -> Result<(), String> {
    if shell_open_unelevated(r"C:\Windows\explorer.exe") {
        return Ok(());
    }
    match Command::new("explorer.exe").spawn() {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("could not start Explorer again ({e}). Start it from the Task Manager, or sign out.")),
    }
}

pub fn folder_is_writable(dir: &std::path::Path) -> bool {
    let t = dir.join(".tweakinator-write-test");
    match std::fs::write(&t, b"ok") {
        Ok(()) => {
            let _ = std::fs::remove_file(&t);
            true
        }
        Err(_) => false,
    }
}

#[derive(Clone, Debug)]
pub struct RawVal {
    pub name: String,
    pub kind: String,
    pub bytes: Vec<u8>,
}

fn vtype_name(t: winreg::enums::RegType) -> String {
    match t {
        REG_SZ => "String".into(),
        REG_EXPAND_SZ => "ExpandString".into(),
        REG_DWORD => "DWord".into(),
        REG_QWORD => "QWord".into(),
        REG_MULTI_SZ => "MultiString".into(),
        REG_BINARY => "Binary".into(),
        other => format!("{other:?}"),
    }
}

fn vtype_from_name(k: &str) -> Option<winreg::enums::RegType> {
    Some(match k {
        "String" => REG_SZ,
        "ExpandString" => REG_EXPAND_SZ,
        "DWord" => REG_DWORD,
        "QWord" => REG_QWORD,
        "MultiString" => REG_MULTI_SZ,
        "Binary" => REG_BINARY,
        _ => return None,
    })
}

/// Every value under a key, including the default (empty name), with raw bytes so binary values can be saved.
pub fn reg_enum_raw(path: &str) -> Vec<RawVal> {
    let (hive, sub) = split(path);
    let Ok(k) = hive.open_subkey_with_flags(&sub, KEY_READ) else { return vec![] };
    let mut out = vec![];
    // Default value is not always in enum_values; read it explicitly.
    if let Ok(v) = k.get_raw_value("") {
        out.push(RawVal { name: String::new(), kind: vtype_name(v.vtype), bytes: v.bytes });
    }
    if let Ok(values) = k.enum_values().collect::<Result<Vec<_>, _>>() {
        for (name, v) in values {
            if name.is_empty() {
                continue;
            }
            out.push(RawVal { name, kind: vtype_name(v.vtype), bytes: v.bytes });
        }
    }
    out
}

pub fn reg_set_raw(path: &str, name: &str, kind: &str, bytes: &[u8]) -> Result<(), String> {
    let vtype = vtype_from_name(kind).ok_or_else(|| format!("unsupported registry type {kind}"))?;
    let (hive, sub) = split(path);
    let (k, _) = hive.create_subkey(&sub).map_err(|e| e.to_string())?;
    k.set_raw_value(name, &RegValue { vtype, bytes: bytes.to_vec() }).map_err(|e| e.to_string())
}

/// Open a URL in the default browser (unelevated when possible).
pub fn open_url(url: &str) -> bool {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let w = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let verb = w("open");
    let file = w(url);
    let r = unsafe {
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL)
    };
    (r as isize) > 32
}

// ---------------- Service Control Manager (native) ----------------
// Used by the Windows AI Components Host tweak. No PowerShell, no sc.exe.

pub const AI_HOST_SERVICE: &str = "WSAIFabricSvc";
pub const AI_HOST_PROCESS: &str = "WorkloadsSessionHost.exe";

/// Start type and delayed-auto flag of a service, read through the SCM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SvcConfig {
    /// 2 = Automatic, 3 = Manual, 4 = Disabled (0/1 = boot/system drivers).
    pub start: u32,
    pub delayed: bool,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

struct ScHandle(windows_sys::Win32::System::Services::SC_HANDLE);
impl Drop for ScHandle {
    fn drop(&mut self) {
        unsafe { windows_sys::Win32::System::Services::CloseServiceHandle(self.0) };
    }
}

fn open_service(name: &str, access: u32) -> Result<(ScHandle, ScHandle), String> {
    use windows_sys::Win32::System::Services::*;
    unsafe {
        let scm = OpenSCManagerW(std::ptr::null(), std::ptr::null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return Err(format!("OpenSCManager: {}", std::io::Error::last_os_error()));
        }
        let scm = ScHandle(scm);
        let svc = OpenServiceW(scm.0, wide(name).as_ptr(), access);
        if svc.is_null() {
            return Err(format!("OpenService {name}: {}", std::io::Error::last_os_error()));
        }
        Ok((scm, ScHandle(svc)))
    }
}

/// True when the service is registered with the SCM.
pub fn svc_exists(name: &str) -> bool {
    use windows_sys::Win32::System::Services::SERVICE_QUERY_CONFIG;
    open_service(name, SERVICE_QUERY_CONFIG).is_ok()
}

pub fn svc_config(name: &str) -> Result<SvcConfig, String> {
    use windows_sys::Win32::System::Services::*;
    let (_scm, svc) = open_service(name, SERVICE_QUERY_CONFIG)?;
    unsafe {
        let mut need = 0u32;
        QueryServiceConfigW(svc.0, std::ptr::null_mut(), 0, &mut need);
        let mut buf = vec![0u64; (need as usize).div_ceil(8).max(1)];
        if QueryServiceConfigW(svc.0, buf.as_mut_ptr() as *mut QUERY_SERVICE_CONFIGW, (buf.len() * 8) as u32, &mut need) == 0 {
            return Err(format!("QueryServiceConfig {name}: {}", std::io::Error::last_os_error()));
        }
        let cfg = &*(buf.as_ptr() as *const QUERY_SERVICE_CONFIGW);
        let start = cfg.dwStartType;
        let mut delayed = false;
        if start == SERVICE_AUTO_START {
            let mut d = SERVICE_DELAYED_AUTO_START_INFO { fDelayedAutostart: 0 };
            let mut n = 0u32;
            if QueryServiceConfig2W(svc.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, &mut d as *mut _ as *mut u8, std::mem::size_of::<SERVICE_DELAYED_AUTO_START_INFO>() as u32, &mut n) != 0 {
                delayed = d.fDelayedAutostart != 0;
            }
        }
        Ok(SvcConfig { start, delayed })
    }
}

/// Current state of a service as text ("Running", "Stopped", ...).
pub fn svc_state(name: &str) -> Result<String, String> {
    use windows_sys::Win32::System::Services::*;
    let (_scm, svc) = open_service(name, SERVICE_QUERY_STATUS)?;
    unsafe {
        let mut st: SERVICE_STATUS_PROCESS = std::mem::zeroed();
        let mut n = 0u32;
        if QueryServiceStatusEx(svc.0, SC_STATUS_PROCESS_INFO, &mut st as *mut _ as *mut u8, std::mem::size_of::<SERVICE_STATUS_PROCESS>() as u32, &mut n) == 0 {
            return Err(format!("QueryServiceStatusEx {name}: {}", std::io::Error::last_os_error()));
        }
        Ok(match st.dwCurrentState {
            1 => "Stopped",
            2 => "Start pending",
            3 => "Stop pending",
            4 => "Running",
            5 => "Continue pending",
            6 => "Pause pending",
            7 => "Paused",
            _ => "Unknown",
        }
        .to_string())
    }
}

/// Sets the start type (2 Automatic, 3 Manual, 4 Disabled) through the SCM and, for Automatic,
/// the delayed-auto flag. Returns Err if the SCM refuses.
pub fn svc_set_start(name: &str, start: u32, delayed: bool) -> Result<(), String> {
    use windows_sys::Win32::System::Services::*;
    let (_scm, svc) = open_service(name, SERVICE_CHANGE_CONFIG)?;
    unsafe {
        if ChangeServiceConfigW(svc.0, SERVICE_NO_CHANGE, start, SERVICE_NO_CHANGE, std::ptr::null(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null(), std::ptr::null(), std::ptr::null(), std::ptr::null()) == 0 {
            return Err(format!("ChangeServiceConfig {name}: {}", std::io::Error::last_os_error()));
        }
        if start == SERVICE_AUTO_START {
            let d = SERVICE_DELAYED_AUTO_START_INFO { fDelayedAutostart: if delayed { 1 } else { 0 } };
            if ChangeServiceConfig2W(svc.0, SERVICE_CONFIG_DELAYED_AUTO_START_INFO, &d as *const _ as *const core::ffi::c_void) == 0 {
                return Err(format!("ChangeServiceConfig2 (delayed auto-start) {name}: {}", std::io::Error::last_os_error()));
            }
        }
    }
    Ok(())
}

/// Stops a running service and waits (up to ~15 s) until it is stopped. Ok(false) = it was not running.
pub fn svc_stop(name: &str) -> Result<bool, String> {
    use windows_sys::Win32::System::Services::*;
    let (_scm, svc) = open_service(name, SERVICE_STOP | SERVICE_QUERY_STATUS)?;
    unsafe {
        let mut st: SERVICE_STATUS = std::mem::zeroed();
        if ControlService(svc.0, SERVICE_CONTROL_STOP, &mut st) == 0 {
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() == Some(1062) {
                return Ok(false); // not active
            }
            return Err(format!("ControlService stop {name}: {e}"));
        }
        for _ in 0..60 {
            if svc_state(name).as_deref() == Ok("Stopped") {
                return Ok(true);
            }
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        Err(format!("{name} did not stop within 15 seconds"))
    }
}

/// Starts a service (used by Revert when the original start type was Automatic).
pub fn svc_start_now(name: &str) -> Result<(), String> {
    use windows_sys::Win32::System::Services::*;
    let (_scm, svc) = open_service(name, SERVICE_START)?;
    unsafe {
        if StartServiceW(svc.0, 0, std::ptr::null()) == 0 {
            let e = std::io::Error::last_os_error();
            if e.raw_os_error() == Some(1056) {
                return Ok(()); // already running
            }
            return Err(format!("StartService {name}: {e}"));
        }
    }
    Ok(())
}

/// (process count, total working set bytes, processes whose memory could not be read) for an exe name.
pub fn process_stats(exe: &str) -> (usize, u64, usize) {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
    use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION};
    let (mut count, mut bytes, mut unreadable) = (0usize, 0u64, 0usize);
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap as isize == -1 {
            return (0, 0, 0);
        }
        let mut pe: PROCESSENTRY32W = std::mem::zeroed();
        pe.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut pe);
        while ok != 0 {
            let len = pe.szExeFile.iter().position(|&c| c == 0).unwrap_or(pe.szExeFile.len());
            let n = String::from_utf16_lossy(&pe.szExeFile[..len]);
            if n.eq_ignore_ascii_case(exe) {
                count += 1;
                let mut h = OpenProcess(PROCESS_QUERY_INFORMATION, 0, pe.th32ProcessID);
                if h.is_null() {
                    h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pe.th32ProcessID);
                }
                let mut read = false;
                if !h.is_null() {
                    let mut pmc: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
                    pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
                    if GetProcessMemoryInfo(h, &mut pmc, pmc.cb) != 0 {
                        bytes += pmc.WorkingSetSize as u64;
                        read = true;
                    }
                    CloseHandle(h);
                }
                if !read {
                    unreadable += 1;
                }
            }
            ok = Process32NextW(snap, &mut pe);
        }
        CloseHandle(snap);
    }
    (count, bytes, unreadable)
}

/// The Windows AI Components Host service is installed.
pub fn ai_host_present() -> bool {
    is_windows_11() && svc_exists(AI_HOST_SERVICE)
}

/// Where the unified-memory Settings handler lives, if this build ships it.
pub fn unified_memory_dll() -> Option<String> {
    let root = expand_env(r"%SystemRoot%");
    for dir in ["System32", "SysWOW64"] {
        let p = format!(r"{root}\{dir}\SettingsHandlers_UnifiedMemory.dll");
        if std::path::Path::new(&p).is_file() {
            return Some(p);
        }
    }
    None
}

pub fn unified_memory_present() -> bool {
    is_windows_11() && unified_memory_dll().is_some()
}

// ---------------- Google Chrome / Adobe Acrobat detection (cards hidden when not installed) ----------------

fn program_dirs() -> Vec<String> {
    let mut v = vec![];
    for var in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        if let Ok(d) = std::env::var(var) {
            if !d.is_empty() && !v.iter().any(|x: &String| x.eq_ignore_ascii_case(&d)) {
                v.push(d);
            }
        }
    }
    v
}

/// Google Chrome (stable) is installed: chrome.exe under Program Files or the per-user install folder,
/// or Chrome registered as a browser / in App Paths. Uses the same browser registration list as the cache cleaner.
pub fn chrome_installed() -> bool {
    let mut exes: Vec<std::path::PathBuf> = program_dirs().iter().map(|d| std::path::PathBuf::from(d).join(r"Google\Chrome\Application\chrome.exe")).collect();
    exes.push(local_app_data().join(r"Google\Chrome\Application\chrome.exe"));
    if exes.iter().any(|p| p.is_file()) {
        return true;
    }
    if key_exists(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe")
        || key_exists(r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe")
    {
        return true;
    }
    crate::browsers::registered_names().iter().any(|r| {
        let r = r.to_ascii_lowercase();
        r.contains("google chrome") && !r.contains("beta") && !r.contains("dev") && !r.contains("canary") && !r.contains("sxs")
    })
}

/// AcroTray.exe under an Adobe install folder (32-bit or 64-bit Acrobat / Reader).
pub fn acrotray_exe() -> Option<String> {
    for d in program_dirs() {
        for rel in [
            r"Adobe\Acrobat DC\Acrobat\AcroTray.exe",
            r"Adobe\Acrobat\Acrobat\AcroTray.exe",
            r"Adobe\Acrobat Reader DC\Reader\AcroTray.exe",
            r"Adobe\Acrobat Reader\Reader\AcroTray.exe",
        ] {
            let p = format!(r"{d}\{rel}");
            if std::path::Path::new(&p).is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Adobe Acrobat or Acrobat Reader is installed, or AcroTray is registered to start: Adobe Acrobat keys,
/// AcroTray.exe on disk, or a Run value that starts AcroTray.exe.
pub fn acrobat_installed() -> bool {
    for k in [
        r"HKLM:\SOFTWARE\Adobe\Adobe Acrobat",
        r"HKLM:\SOFTWARE\WOW6432Node\Adobe\Adobe Acrobat",
        r"HKLM:\SOFTWARE\Adobe\Acrobat Reader",
        r"HKLM:\SOFTWARE\WOW6432Node\Adobe\Acrobat Reader",
    ] {
        if key_exists(k) {
            return true;
        }
    }
    if acrotray_exe().is_some() {
        return true;
    }
    for run in ACRO_RUN_KEYS {
        for v in reg_enum_raw(run) {
            if raw_text(&v).to_ascii_lowercase().contains("acrotray.exe") {
                return true;
            }
        }
    }
    false
}

pub const ACRO_RUN_KEYS: [&str; 3] = [
    r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
    r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
    r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Run",
];

/// Text of a REG_SZ / REG_EXPAND_SZ raw value (empty for other types).
pub fn raw_text(v: &RawVal) -> String {
    if v.kind != "String" && v.kind != "ExpandString" {
        return String::new();
    }
    let w: Vec<u16> = v.bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16_lossy(&w).trim_end_matches('\0').to_string()
}

/// This app recorded changes for a category in state.json (so its card stays visible for Revert even if the program was uninstalled).
fn tweak_recorded(prefix_checks: &[(&str, &str)]) -> bool {
    let path = std::path::PathBuf::from(std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into())).join(r"Win10Tweaks\state.json");
    let Ok(raw) = std::fs::read_to_string(path) else { return false };
    let Ok(serde_json::Value::Object(m)) = serde_json::from_str::<serde_json::Value>(raw.trim_start_matches('\u{feff}')) else { return false };
    m.iter().any(|(k, e)| prefix_checks.iter().any(|(pre, cat)| k.starts_with(pre) && e["Category"].as_str() == Some(*cat)))
}

/// Google Chrome is installed, or this app's Chrome AI policies are still recorded (card stays available for Revert).
pub fn chrome_card_present() -> bool {
    chrome_installed() || tweak_recorded(&[("REG|", "ChromeAI")])
}

/// Adobe Acrobat / Reader is installed, or this app's AcroTray changes are still recorded.
pub fn acrobat_card_present() -> bool {
    acrobat_installed() || tweak_recorded(&[("RUN|", "AcroTray"), ("IFEO|", "AcroTray"), ("ACROTRAY|", "AcroTray")])
}
