//! Plain-language problem lines for the Apply / Revert / Restore summary and the log.
//! Built at the error site (tweak + item + action + raw Windows / PowerShell text).
use crate::catalog::Cat;

/// One real problem recorded during Apply, Revert, Restore, or another job that emits a summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Which tweak this belongs to, when known.
    pub cat: Option<Cat>,
    /// Package, service, firewall rule, registry key, or other item that failed.
    pub item: String,
    /// Always-visible line, e.g. "Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA). …"
    pub plain: String,
    /// Raw technical text (PowerShell / API output), shown under "Show details".
    pub tech: String,
}

impl Problem {
    /// Build a problem from a known tweak, the item that failed, a short action, and the raw error.
    pub fn format(cat: Cat, item: &str, action: &str, raw: &str) -> Self {
        Self::format_opt(Some(cat), item, action, raw)
    }

    pub fn format_opt(cat: Option<Cat>, item: &str, action: &str, raw: &str) -> Self {
        let item_show = short_item(item);
        let prefix = match cat {
            Some(c) => format!("{}: ", c.label()),
            None => String::new(),
        };
        let mut plain = if item_show.is_empty() {
            format!("{prefix}{action}")
        } else {
            format!("{prefix}{action} {item_show}")
        };
        if let Some(code) = extract_error_code(raw) {
            if !plain.to_ascii_lowercase().contains(&code.to_ascii_lowercase()) {
                plain.push_str(&format!(" (error {code})"));
            }
        }
        if let Some(hint) = hint_for(raw) {
            if !plain.to_ascii_lowercase().contains(&hint.to_ascii_lowercase()) {
                if !plain.ends_with('.') {
                    plain.push('.');
                }
                plain.push(' ');
                plain.push_str(hint);
            }
        }
        let tech = collapse_ws(raw);
        Problem { cat, item: item_show.to_string(), plain, tech }
    }

    /// Fallback when a caller still logs a plain ERROR string (no structured fields).
    pub fn from_line(text: &str) -> Self {
        let tech = collapse_ws(text);
        let (cat, item, action) = infer(text);
        if action.is_empty() && cat.is_none() && item.is_empty() {
            let mut plain = text.split('\n').next().unwrap_or(text).trim().to_string();
            if let Some(code) = extract_error_code(text) {
                if !plain.to_ascii_lowercase().contains(&code.to_ascii_lowercase()) {
                    plain.push_str(&format!(" (error {code})"));
                }
            }
            if let Some(hint) = hint_for(text) {
                if !plain.to_ascii_lowercase().contains(&hint.to_ascii_lowercase()) {
                    if !plain.ends_with('.') {
                        plain.push('.');
                    }
                    plain.push(' ');
                    plain.push_str(hint);
                }
            }
            if plain.chars().count() > 280 {
                plain = format!("{}…", plain.chars().take(280).collect::<String>());
            }
            return Problem { cat: None, item: String::new(), plain, tech };
        }
        Self::format_opt(cat, &item, &action, text)
    }

    pub fn copy_text(&self) -> String {
        if self.tech.is_empty() || self.tech == self.plain {
            self.plain.clone()
        } else {
            format!("{}\n{}", self.plain, self.tech)
        }
    }
}

impl Cat {
    /// Short name used at the start of a problem line ("Copilot:", "Windows Update kill:").
    pub fn label(self) -> &'static str {
        match self {
            Cat::Cleanup => "SoftwareDistribution cleanup",
            Cat::Updates => "Windows Update kill",
            Cat::Notifications => "Update notifications",
            Cat::BlockWin11 => "Block Windows 11 upgrade",
            Cat::PinWin11 => "Pin Windows 11 version",
            Cat::ExcludeDrivers => "Exclude drivers",
            Cat::PauseUpdates => "Pause updates slider",
            Cat::StartLeft => "Start on the left",
            Cat::TaskbarSearch => "Taskbar search",
            Cat::ClassicMenu => "Classic context menu",
            Cat::TaskView => "Task View button",
            Cat::StartReco => "Start recommendations",
            Cat::TaskbarCombine => "Taskbar buttons",
            Cat::EndTask => "Taskbar End task",
            Cat::SnapFlyout => "Snap layouts flyout",
            Cat::ExplorerThisPC => "File Explorer",
            Cat::ExplorerGallery => "Explorer Home and Gallery",
            Cat::ZipFolders => "Zip folders",
            Cat::AccountNags => "Account and backup nags",
            Cat::LocalAccount => "Local account",
            Cat::Recall => "Recall and Click to Do",
            Cat::AdvertisingId => "Advertising ID",
            Cat::BlackTaskbar => "Solid black taskbar",
            Cat::MenuDelay => "Menu show delay",
            Cat::LastActiveClick => "Taskbar last active click",
            Cat::AiHost => "Windows AI Components Host",
            Cat::UnifiedMemory => "Memory for graphics and AI acceleration",
            Cat::ChromeAI => "Google Chrome AI",
            Cat::AcroTray => "Adobe AcroTray",
            Cat::EdgePdf => "Edge PDF recommendation",
            Cat::Copilot => "Copilot",
            Cat::Spotlight => "Spotlight",
            Cat::StartSearch => "Start search",
            Cat::Scoobe => "Setup prompts",
            Cat::GodMode => "God Mode",
            Cat::OneDrive => "OneDrive",
        }
    }
}

/// "1 real problem" / "N real problems"
pub fn problems_phrase(n: usize) -> String {
    if n == 1 { "1 real problem".into() } else { format!("{n} real problems") }
}

/// Take a Windows HRESULT (0x……, eight hex digits) out of PowerShell or API text.
/// Prefers a failure HRESULT (0x8……). Also maps "os error 5" to 0x80070005.
pub fn extract_error_code(raw: &str) -> Option<String> {
    let lower = raw.to_ascii_lowercase();
    let b = lower.as_bytes();
    let mut found = Vec::new();
    let mut i = 0;
    while i + 10 <= b.len() {
        if b[i] == b'0' && b[i + 1] == b'x' {
            let hex = &b[i + 2..i + 10];
            if hex.iter().all(|c| c.is_ascii_hexdigit()) && !b.get(i + 10).copied().unwrap_or(b' ').is_ascii_hexdigit() {
                found.push(format!("0x{}", lower[i + 2..i + 10].to_ascii_uppercase()));
                i += 10;
                continue;
            }
        }
        i += 1;
    }
    if let Some(c) = found.iter().find(|c| c.starts_with("0x8")).cloned() {
        return Some(c);
    }
    if let Some(c) = found.into_iter().next() {
        return Some(c);
    }
    // "os error 5" (Rust std), sometimes also "Win32 error 5"
    for needle in ["os error ", "win32 error "] {
        if let Some(rest) = lower.split(needle).nth(1) {
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(n) = digits.parse::<u32>() {
                if n > 0 {
                    return Some(format!("0x{n:08X}", n = 0x8007_0000u32.wrapping_add(n)));
                }
            }
        }
    }
    None
}

/// A short hint when the error code (or wording) has a known cause.
pub fn hint_for(raw: &str) -> Option<&'static str> {
    if let Some(code) = extract_error_code(raw) {
        if let Some(h) = hint_for_code(&code) {
            return Some(h);
        }
    }
    let t = raw.to_ascii_lowercase();
    if t.contains("package was not found") {
        return Some("The app entry was already gone, so there was nothing to remove.");
    }
    if t.contains("access is denied") || t.contains("access denied") {
        return Some("Windows blocked this change (access denied).");
    }
    if t.contains("being used by another process") || t.contains("in use") {
        return Some("The item is in use. Close the program using it, or reboot, then try again.");
    }
    if t.contains("restore point") || t.contains("system protection") {
        return Some("System Protection may be off for drive C, or Windows already made a restore point in the last 24 hours.");
    }
    None
}

pub fn hint_for_code(code: &str) -> Option<&'static str> {
    let code = code.trim();
    let code = if let Some(rest) = code.strip_prefix("0x").or_else(|| code.strip_prefix("0X")) {
        format!("0x{}", rest.to_ascii_uppercase())
    } else {
        code.to_ascii_uppercase()
    };
    match code.as_str() {
        // ERROR_REMOVE_FAILED — package is a part of Windows, or is in use.
        "0x80073CFA" => Some("This app is part of Windows and can't be uninstalled, or it is in use — try again after a reboot."),
        // ERROR_PACKAGES_IN_USE
        "0x80073D02" => Some("The app is in use. Close it, or reboot, then try again."),
        // ERROR_INSTALL_PACKAGE_NOT_FOUND
        "0x80073CF1" => Some("The app entry was already gone, so there was nothing to remove."),
        // ERROR_PACKAGE_UPDATING
        "0x80073D00" => Some("The app is being updated. Wait a moment, or reboot, then try again."),
        // ERROR_DEPLOYMENT_BLOCKED_BY_POLICY
        "0x80073D01" => Some("A policy on this PC blocked the change."),
        // HRESULT_FROM_WIN32(ERROR_ACCESS_DENIED)
        "0x80070005" => Some("Windows blocked this change (access denied)."),
        // HRESULT_FROM_WIN32(ERROR_SHARING_VIOLATION)
        "0x80070020" => Some("The file is in use. Close the program using it, or reboot, then try again."),
        // HRESULT_FROM_WIN32(ERROR_DIR_NOT_EMPTY) — less common
        "0x80070091" => Some("The folder is not empty and could not be removed."),
        // Restore-point style failures (VSS)
        "0x80042308" | "0x80042316" | "0x8004231F" => {
            Some("A System Restore point could not be created. System Protection may be off for drive C, or Windows already made one in the last 24 hours.")
        }
        _ => None,
    }
}

/// Microsoft.Copilot_1.0.0.0_x64__8wekyb3d8bbwe -> Microsoft.Copilot
pub fn short_item(item: &str) -> &str {
    let item = item.trim();
    if let Some(i) = item.find('_') {
        let head = &item[..i];
        // Appx PackageFullName / PackageName, not a path or service-style name.
        if head.contains('.') && !item.contains(":\\") && !item.contains('/') && !item.contains('\\') {
            return head;
        }
    }
    item
}

fn collapse_ws(s: &str) -> String {
    let t = s.replace('\r', "").trim().to_string();
    // Keep newlines (so the details block stays readable) but drop trailing space on each line.
    t.lines().map(str::trim_end).collect::<Vec<_>>().join("\n")
}

fn infer(text: &str) -> (Option<Cat>, String, String) {
    let line = text.split('\n').next().unwrap_or(text);
    let lower = line.to_ascii_lowercase();
    let after = |p: &str| -> String {
        line.split(p).nth(1).unwrap_or("").split(" :").next().unwrap_or("").trim().trim_matches(':').trim().to_string()
    };
    if lower.contains("restore point") || lower.contains("aborted: no restore") {
        return (None, "a System Restore point".into(), "couldn't create".into());
    }
    if lower.contains("appx ") || lower.contains("provisioned ") {
        let key = if lower.contains("provisioned ") { "Provisioned " } else { "Appx " };
        let mut name = after(key);
        if name.is_empty() {
            name = "the app".into();
        }
        return (Some(Cat::Copilot), name, "couldn't remove".into());
    }
    if lower.contains("god mode") || lower.contains("ed7ba470") {
        let action = if lower.contains("remov") { "couldn't remove" } else { "couldn't create" };
        return (Some(Cat::GodMode), "the God Mode folder".into(), action.into());
    }
    if lower.contains("firewall") {
        let name = if let Some(i) = line.find("Win10Tweaks-NoWU-") {
            line[i..].split_whitespace().next().unwrap_or("Win10Tweaks-NoWU-*").trim_end_matches(':').to_string()
        } else {
            "Win10Tweaks-NoWU-*".into()
        };
        let action = if lower.contains("remove") { "couldn't remove firewall rule" } else { "couldn't add firewall rule" };
        return (Some(Cat::Updates), name, action.into());
    }
    if lower.contains("acl") || lower.contains("ownership") || lower.contains("permissions") {
        let name = line.split("ACL").next().unwrap_or(line);
        let name = name.split("Services\\").nth(1).or_else(|| name.split("Services/").nth(1)).unwrap_or(name);
        let name = name.trim().trim_end_matches('\\').trim().to_string();
        let action = if lower.contains("restore") {
            "couldn't restore permissions for"
        } else if lower.contains("cannot read") || lower.contains("could not read") {
            "couldn't read permissions for"
        } else {
            "couldn't change permissions for"
        };
        return (Some(Cat::Updates), name, action.into());
    }
    if lower.contains("service ") && (lower.contains("could not stop") || lower.contains("couldn't stop") || lower.contains("could not force") || lower.contains("could not start")) {
        let name = after("Service ");
        let name = name.split(' ').next().unwrap_or(&name).trim_end_matches(':').to_string();
        let cat = if lower.contains("cleanup") { Cat::Cleanup } else { Cat::Updates };
        let action = if lower.contains("stop") { "couldn't stop" } else if lower.contains("start") { "couldn't start" } else { "couldn't change" };
        return (Some(cat), name, action.into());
    }
    if lower.contains("reportingevents.log") || lower.contains("softwaredistribution") {
        return (Some(Cat::Cleanup), short_path_leaf(line).into(), "couldn't delete".into());
    }
    if lower.contains("onedrive") {
        return (Some(Cat::OneDrive), String::new(), line.trim().to_string());
    }
    if lower.contains("hk") && (lower.contains("failed") || lower.contains(" : ")) {
        let item = line.split(" :").next().unwrap_or(line).trim().to_string();
        return (None, item, "couldn't write".into());
    }
    (None, String::new(), String::new())
}

fn short_path_leaf(s: &str) -> &str {
    s.rsplit(['\\', '/']).find(|p| !p.is_empty()).unwrap_or(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CFA: &str = "Remove-AppxPackage : Deployment failed with HRESULT: 0x80073CFA,\nRemoval failed. The package may be in use or is a part of Windows.\nAt line:1 char:1";

    #[test]
    fn extracts_hresult_from_powershell() {
        assert_eq!(extract_error_code(CFA).as_deref(), Some("0x80073CFA"));
        assert_eq!(extract_error_code("failed (0x80073cfa)").as_deref(), Some("0x80073CFA"));
        assert_eq!(extract_error_code("Exception from HRESULT: 0x80073CfA; also 0x00000000").as_deref(), Some("0x80073CFA"));
        assert_eq!(extract_error_code("os error 5").as_deref(), Some("0x80070005"));
        assert_eq!(extract_error_code("nothing here"), None);
    }

    #[test]
    fn hint_for_known_remove_failed_code() {
        let h = hint_for(CFA).unwrap();
        assert!(h.to_ascii_lowercase().contains("part of windows") || h.to_ascii_lowercase().contains("in use"));
        assert!(hint_for_code("0x80073CFA").is_some());
        assert!(hint_for("os error 5").unwrap().to_ascii_lowercase().contains("access denied"));
    }

    #[test]
    fn copilot_line_names_the_tweak_the_package_and_the_code() {
        let p = Problem::format(Cat::Copilot, "Microsoft.Copilot_8wekyb3d8bbwe", "couldn't remove", CFA);
        assert_eq!(p.item, "Microsoft.Copilot");
        assert!(p.plain.starts_with("Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA)"), "{}", p.plain);
        assert!(p.plain.contains("part of Windows") || p.plain.contains("in use"));
        assert!(p.tech.contains("0x80073CFA"));
        assert!(p.copy_text().contains("couldn't remove"));
        assert!(p.copy_text().contains("Deployment failed"));
    }

    #[test]
    fn short_item_keeps_paths_and_shortens_packages() {
        assert_eq!(short_item("Microsoft.Copilot_1.0.0.0_x64__8wekyb3d8bbwe"), "Microsoft.Copilot");
        assert_eq!(short_item(r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate"), r"HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate");
        assert_eq!(short_item("WaaSMedicSvc"), "WaaSMedicSvc");
    }

    #[test]
    fn problems_phrase_is_singular_or_plural() {
        assert_eq!(problems_phrase(0), "0 real problems");
        assert_eq!(problems_phrase(1), "1 real problem");
        assert_eq!(problems_phrase(2), "2 real problems");
    }

    #[test]
    fn from_line_recovers_a_copilot_appx_error() {
        let p = Problem::from_line(&format!("Appx Microsoft.Copilot_8wekyb3d8bbwe : remove failed ({CFA})"));
        assert_eq!(p.cat, Some(Cat::Copilot));
        assert!(p.plain.starts_with("Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA)"), "{}", p.plain);
    }

    #[test]
    fn firewall_and_restore_point_fallbacks() {
        let f = Problem::from_line("Firewall rule Win10Tweaks-NoWU-wuauserv : Access is denied");
        assert_eq!(f.cat, Some(Cat::Updates));
        assert!(f.plain.contains("Windows Update kill:"));
        assert!(f.plain.contains("Win10Tweaks-NoWU-wuauserv"));
        assert!(f.plain.to_ascii_lowercase().contains("access denied"));
        let r = Problem::from_line("Aborted: no restore point. Untick 'Create restore point' to proceed without one.");
        assert!(r.plain.to_ascii_lowercase().contains("restore"));
        assert!(r.plain.to_ascii_lowercase().contains("system protection") || r.plain.to_ascii_lowercase().contains("24 hours"));
    }
}
