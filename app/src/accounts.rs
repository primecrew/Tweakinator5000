//! Read-only: list local user accounts and whether each Windows sign-in is local or linked
//! to a Microsoft account (or a work/school / domain account).
//!
//! SAM is not readable from a normal (even elevated) process, so this never opens it.
//! Detection uses, in order of confidence:
//! * the logon domain from LookupAccountSid / the current token ("MicrosoftAccount", "AzureAD",
//!   the computer name, or a domain);
//! * GetUserNameEx NameUserPrincipal for the signed-in process (an email / UPN is typical of a
//!   linked or cloud account);
//! * HKLM\SOFTWARE\Microsoft\IdentityStore\Cache\<SID>\IdentityCache (cached identities);
//! * HKU\<SID>\Software\Microsoft\IdentityCRL\UserExtendedProperties when that hive is loaded.
//!
//! Email addresses are kept on the current account only, for the UI. They are never returned in
//! a form meant for logs, and list_accounts_for_log() strips them.
#![allow(dead_code)]


#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A normal local (SAM) account, not linked to a Microsoft account.
    Local,
    /// The Windows sign-in is a Microsoft account, or a local account linked to one.
    Microsoft,
    /// Work or school (Microsoft Entra ID / Azure AD) or an Active Directory domain account.
    WorkOrSchool,
    /// Listed, but nothing reliable said local vs linked.
    Unknown,
}

impl Kind {
    pub fn phrase(self) -> &'static str {
        match self {
            Kind::Local => "a local account",
            Kind::Microsoft => "linked to a Microsoft account",
            Kind::WorkOrSchool => "a work or school account",
            Kind::Unknown => "an account whose type could not be determined",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Account {
    /// SAM / folder name, e.g. "Admin". Never an email.
    pub name: String,
    pub kind: Kind,
    /// This is the account the app is running as.
    pub current: bool,
    /// Linked email or UPN, only for the current account, only for the UI. Never log this.
    pub email: Option<String>,
}

impl Account {
    /// "This account (Admin) is a local account."
    pub fn headline(&self) -> String {
        let who = if self.current { format!("This account ({})", self.name) } else { self.name.clone() };
        format!("{who} is {}.", self.kind.phrase())
    }
}

/// Guidance shown when this Windows sign-in is linked to a Microsoft account.
pub const SWITCH_TO_LOCAL: &str =
    "To use a local account instead: Settings > Accounts > Your info > Sign in with a local account instead. You will be asked to create a user name and password, then sign in with that local account.";

const SKIP_NAMES: &[&str] = &[
    "guest",
    "defaultaccount",
    "wdagutilityaccount",
    "defaultuser0",
    "defaultuser1",
    "defaultuser2",
];

fn skip_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    SKIP_NAMES.contains(&n.as_str()) || n.ends_with('$')
}

fn looks_like_email(s: &str) -> bool {
    let s = s.trim();
    if let Some((u, d)) = s.split_once('@') {
        !u.is_empty() && d.contains('.') && !d.starts_with('.') && !s.contains(['\\', '/', ' '])
    } else {
        false
    }
}

/// Values that mean a consumer Microsoft account (not work/school).
fn msa_hint(s: &str) -> bool {
    let t = s.to_ascii_lowercase();
    t.contains("microsoftaccount")
        || t.contains("login.live.com")
        || t.contains("login.microsoft.com")
        || t.contains("passport")
        || t == "msa"
        || t.contains("consumers")
}

/// Values that mean Entra / Azure AD / AD domain, not a personal Microsoft account.
fn work_hint(s: &str) -> bool {
    let t = s.to_ascii_lowercase();
    t.contains("azuread")
        || t.contains("azure ad")
        || t.contains("entra")
        || t.contains("login.microsoftonline.com")
        || t.contains("windows://")
        || t.contains("activedirectory")
}

fn merge_kind(cur: Kind, next: Kind) -> Kind {
    use Kind::*;
    match (cur, next) {
        (a, Unknown) => a,
        (Unknown, b) => b,
        (Microsoft, _) | (_, Microsoft) => Microsoft, // a local SAM name plus an MSA link is still "linked"
        (WorkOrSchool, _) | (_, WorkOrSchool) => WorkOrSchool,
        (Local, Local) => Local,
    }
}

fn first_email(vals: &[String]) -> Option<String> {
    vals.iter().find(|s| looks_like_email(s)).cloned()
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::sys::{self, Cur};
    use std::collections::BTreeMap;

    fn computer() -> String {
        std::env::var("COMPUTERNAME").unwrap_or_default()
    }

    fn sam_name(path: &str) -> String {
        std::path::Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default()
    }

    fn lookup(name: &str) -> Option<(String, String, String)> {
        // (sid, domain, sam)
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
        use windows_sys::Win32::Security::LookupAccountNameW;
        let w: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut sid_len = 0u32;
        let mut dom_len = 0u32;
        let mut use_ty = 0i32;
        unsafe {
            LookupAccountNameW(std::ptr::null(), w.as_ptr(), std::ptr::null_mut(), &mut sid_len, std::ptr::null_mut(), &mut dom_len, &mut use_ty);
        }
        if sid_len == 0 {
            return None;
        }
        let mut sid = vec![0u8; sid_len as usize];
        let mut dom = vec![0u16; dom_len.max(1) as usize];
        let ok = unsafe {
            LookupAccountNameW(std::ptr::null(), w.as_ptr(), sid.as_mut_ptr() as _, &mut sid_len, dom.as_mut_ptr(), &mut dom_len, &mut use_ty)
        };
        if ok == 0 {
            return None;
        }
        let domain = String::from_utf16_lossy(&dom[..dom.iter().position(|&c| c == 0).unwrap_or(dom.len())]);
        let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
        let sid_s = unsafe {
            if ConvertSidToStringSidW(sid.as_ptr() as _, &mut p) == 0 || p.is_null() {
                return None;
            }
            let mut n = 0usize;
            while *p.add(n) != 0 {
                n += 1;
            }
            let out = String::from_utf16_lossy(std::slice::from_raw_parts(p, n));
            LocalFree(p as _);
            out
        };
        let sam = name.rsplit('\\').next().unwrap_or(name).to_string();
        Some((sid_s, domain, sam))
    }

    fn kind_from_domain(domain: &str) -> Kind {
        let d = domain.trim();
        if d.is_empty() {
            return Kind::Unknown;
        }
        let dl = d.to_ascii_lowercase();
        if dl == "microsoftaccount" {
            return Kind::Microsoft;
        }
        if dl == "azuread" || dl == "azure ad" || dl.ends_with("azuread") {
            return Kind::WorkOrSchool;
        }
        let comp = computer();
        if !comp.is_empty() && dl == comp.to_ascii_lowercase() {
            return Kind::Local;
        }
        if dl == "nt authority" || dl == "window manager" || dl == "font driver host" {
            return Kind::Unknown;
        }
        // Any other domain is treated as work/school / AD, not a personal Microsoft account.
        Kind::WorkOrSchool
    }

    fn current_upn() -> Option<String> {
        use windows_sys::Win32::Security::Authentication::Identity::{GetUserNameExW, NameUserPrincipal};
        let mut n = 256u32;
        let mut buf = vec![0u16; n as usize];
        let ok = unsafe { GetUserNameExW(NameUserPrincipal, buf.as_mut_ptr(), &mut n) };
        if ok == 0 || n == 0 {
            return None;
        }
        let s = String::from_utf16_lossy(&buf[..n as usize]).trim_end_matches('\0').trim().to_string();
        if s.is_empty() { None } else { Some(s) }
    }

    fn collect_strings(path: &str) -> Vec<String> {
        let mut v = vec![];
        match sys::reg_get(path, "") {
            Cur::S(s) if !s.is_empty() => v.push(s),
            _ => {}
        }
        // Common value names plus a sweep of every string we can read.
        for name in ["UserName", "IdentityName", "Name", "DisplayName", "ProviderName", "ProviderId", "ProviderDisplayName", "authority", "Authority", "Upn", "UPN", "Email", "UniqueId"] {
            if let Cur::S(s) = sys::reg_get(path, name) {
                if !s.is_empty() && !v.contains(&s) {
                    v.push(s);
                }
            }
        }
        v
    }

    /// Cached identities for this SID in IdentityStore (machine-wide, readable when elevated).
    fn identity_store(sid: &str) -> (Kind, Vec<String>) {
        let root = format!(r"HKLM:\SOFTWARE\Microsoft\IdentityStore\Cache\{sid}\IdentityCache");
        if !sys::key_exists(&root) {
            return (Kind::Unknown, vec![]);
        }
        let mut kind = Kind::Unknown;
        let mut vals = vec![];
        let mut keys = vec![root.clone()];
        keys.extend(sys::reg_subkeys(&root).into_iter().map(|k| format!("{root}\\{k}")));
        for k in keys {
            let got = collect_strings(&k);
            for s in &got {
                if msa_hint(s) {
                    kind = merge_kind(kind, Kind::Microsoft);
                } else if work_hint(s) {
                    kind = merge_kind(kind, Kind::WorkOrSchool);
                }
            }
            vals.extend(got);
        }
        // A cache with an email and no work/school hint is treated as a linked Microsoft account.
        if kind == Kind::Unknown && vals.iter().any(|s| looks_like_email(s)) {
            kind = Kind::Microsoft;
        } else if kind == Kind::Unknown && !vals.is_empty() {
            // Identities are cached, but we could not classify the provider. Don't guess "local".
            kind = Kind::Unknown;
        }
        (kind, vals)
    }

    /// Per-user IdentityCRL, only if the hive is already loaded (we never load NTUSER.DAT).
    fn identity_crl(sid: &str) -> (Kind, Vec<String>) {
        let root = format!(r"HKU:\{sid}\Software\Microsoft\IdentityCRL\UserExtendedProperties");
        if !sys::key_exists(&root) {
            return (Kind::Unknown, vec![]);
        }
        let subs = sys::reg_subkeys(&root);
        if subs.is_empty() && collect_strings(&root).is_empty() {
            return (Kind::Unknown, vec![]);
        }
        let mut vals = collect_strings(&root);
        let mut kind = Kind::Unknown;
        for sub in subs {
            let p = format!("{root}\\{sub}");
            if looks_like_email(&sub) {
                vals.push(sub.clone());
                kind = merge_kind(kind, Kind::Microsoft);
            }
            let got = collect_strings(&p);
            for s in &got {
                if msa_hint(s) {
                    kind = merge_kind(kind, Kind::Microsoft);
                } else if work_hint(s) {
                    kind = merge_kind(kind, Kind::WorkOrSchool);
                }
            }
            vals.extend(got);
        }
        if kind == Kind::Unknown && vals.iter().any(|s| looks_like_email(s)) {
            kind = Kind::Microsoft;
        } else if kind == Kind::Unknown {
            // Subkeys exist under UserExtendedProperties: this is how a linked MSA is stored.
            kind = Kind::Microsoft;
        }
        (kind, vals)
    }

    fn last_logged_on_hint(sid: &str, name: &str) -> Kind {
        let k = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Authentication\LogonUI";
        let sam = if let Cur::S(s) = sys::reg_get(k, "LastLoggedOnSAMUser") { s } else { String::new() };
        let user = if let Cur::S(s) = sys::reg_get(k, "LastLoggedOnUser") { s } else { String::new() };
        let ours = {
            let sl = name.to_ascii_lowercase();
            let sid_l = sid.to_ascii_lowercase();
            let sam_l = sam.to_ascii_lowercase();
            sam_l.ends_with(&format!("\\{sl}")) || sam_l == sl || user.to_ascii_lowercase().contains(&sid_l)
                || user.to_ascii_lowercase().ends_with(&format!("\\{sl}"))
                || user.to_ascii_lowercase() == sl
        };
        if !ours {
            return Kind::Unknown;
        }
        if let Some((_, rest)) = user.split_once('\\') {
            if user.to_ascii_lowercase().starts_with("microsoftaccount\\") {
                return Kind::Microsoft;
            }
            if user.to_ascii_lowercase().starts_with("azuread\\") {
                return Kind::WorkOrSchool;
            }
            return kind_from_domain(&user[..user.len() - rest.len() - 1]);
        }
        Kind::Unknown
    }

    pub fn list() -> Vec<Account> {
        let base = r"HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList";
        let me = sys::process_user();
        let me_sid = sys::sid_string_for_account(&me);
        let me_sam = me.rsplit('\\').next().unwrap_or(&me).to_ascii_lowercase();
        let mut by_sid: BTreeMap<String, Account> = BTreeMap::new();

        for sid in sys::reg_subkeys(base) {
            if !sid.starts_with("S-1-5-21-") {
                continue;
            }
            // Skip well-known machine / built-in RIDs we never show: Guest (501), DefaultAccount (503), WDAG (504).
            if let Some(rid) = sid.rsplit('-').next().and_then(|r| r.parse::<u32>().ok()) {
                if matches!(rid, 501 | 503 | 504) {
                    continue;
                }
            }
            let Cur::S(img) = sys::reg_get(&format!("{base}\\{sid}"), "ProfileImagePath") else { continue };
            let img = sys::expand_env(&img);
            let name = sam_name(&img);
            if name.is_empty() || skip_name(&name) {
                continue;
            }
            let mut kind = Kind::Unknown;
            let mut emails = vec![];
            if let Some((lsid, domain, sam)) = lookup(&name).or_else(|| lookup(&format!("{}\\{name}", computer()))) {
                if lsid.eq_ignore_ascii_case(&sid) || sam.eq_ignore_ascii_case(&name) {
                    kind = merge_kind(kind, kind_from_domain(&domain));
                }
            }
            let (ik, iv) = identity_store(&sid);
            kind = merge_kind(kind, ik);
            emails.extend(iv);
            let (ck, cv) = identity_crl(&sid);
            kind = merge_kind(kind, ck);
            emails.extend(cv);
            kind = merge_kind(kind, last_logged_on_hint(&sid, &name));
            if kind == Kind::Unknown {
                // A profile with no cloud identity and no foreign domain is a local account.
                kind = Kind::Local;
            }
            let current = me_sid.as_ref().is_some_and(|s| s.eq_ignore_ascii_case(&sid)) || name.eq_ignore_ascii_case(&me_sam);
            by_sid.insert(sid, Account { name, kind, current, email: None });
            if let Some(a) = by_sid.last_entry() {
                // fix email after insert — handled below for current only
                let _ = a;
            }
            // Store emails temporarily in a side map...
            let _ = emails;
        }

        // Re-walk to attach email only on the current account (we need the emails again).
        let mut out: Vec<Account> = by_sid.into_values().collect();
        for a in &mut out {
            if !a.current {
                a.email = None;
                continue;
            }
            let sid = me_sid.clone().or_else(|| sys::sid_string_for_account(&me)).unwrap_or_default();
            let mut emails = vec![];
            if let Some(u) = current_upn() {
                if looks_like_email(&u) {
                    emails.push(u.clone());
                }
                // A UPN that is not work/school is a strong MSA signal for the current user.
                if a.kind == Kind::Local || a.kind == Kind::Unknown {
                    if work_hint(&u) {
                        a.kind = Kind::WorkOrSchool;
                    } else if looks_like_email(&u) {
                        a.kind = Kind::Microsoft;
                    }
                }
            }
            if !sid.is_empty() {
                emails.extend(identity_store(&sid).1);
                emails.extend(identity_crl(&sid).1);
            }
            a.email = first_email(&emails);
        }
        // Current account first, then the rest by name.
        out.sort_by(|a, b| b.current.cmp(&a.current).then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase())));
        // If ProfileList missed the current user (unusual), add them from the process token.
        if !out.iter().any(|a| a.current) {
            let name = me.rsplit('\\').next().unwrap_or(&me).to_string();
            if !skip_name(&name) {
                let mut kind = Kind::Unknown;
                if let Some((_, domain, _)) = lookup(&me) {
                    kind = kind_from_domain(&domain);
                }
                if let Some(u) = current_upn() {
                    if work_hint(&u) {
                        kind = merge_kind(kind, Kind::WorkOrSchool);
                    } else if looks_like_email(&u) {
                        kind = merge_kind(kind, Kind::Microsoft);
                    }
                }
                if kind == Kind::Unknown {
                    kind = Kind::Local;
                }
                let email = current_upn().filter(|u| looks_like_email(u));
                out.insert(0, Account { name, kind, current: true, email });
            }
        }
        out
    }
}

/// Accounts for the UI (the current user's email may be present).
pub fn list_accounts() -> Vec<Account> {
    #[cfg(windows)]
    {
        win::list()
    }
    #[cfg(not(windows))]
    {
        // Linux / screenshot stub: the preview user, never a personal name or email.
        vec![Account { name: "Admin".into(), kind: Kind::Local, current: true, email: None }]
    }
}

/// Same list with emails stripped, safe to write to a log.
pub fn list_accounts_for_log() -> Vec<Account> {
    list_accounts()
        .into_iter()
        .map(|mut a| {
            a.email = None;
            a
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_and_email_guard() {
        assert_eq!(Kind::Local.phrase(), "a local account");
        assert_eq!(Kind::Microsoft.phrase(), "linked to a Microsoft account");
        assert!(looks_like_email("name@example.com"));
        assert!(!looks_like_email("Admin"));
        assert!(!looks_like_email(r"PREVIEW\Admin"));
        let a = Account { name: "Admin".into(), kind: Kind::Local, current: true, email: Some("hidden@example.com".into()) };
        assert_eq!(a.headline(), "This account (Admin) is a local account.");
        assert!(!a.headline().contains('@'));
        assert!(msa_hint("MicrosoftAccount"));
        assert!(msa_hint("https://login.live.com"));
        assert!(work_hint("AzureAD"));
        assert!(work_hint("https://login.microsoftonline.com"));
        assert!(!msa_hint("AzureAD"));
        assert_eq!(merge_kind(Kind::Local, Kind::Microsoft), Kind::Microsoft);
        assert!(!skip_name("Admin") && skip_name("Guest") && skip_name("WDAGUtilityAccount"));
    }

    #[cfg(not(windows))]
    #[test]
    fn stub_is_preview_admin_local() {
        let v = list_accounts();
        assert_eq!(v.len(), 1);
        assert!(v[0].current && v[0].kind == Kind::Local && v[0].name == "Admin");
        assert!(v[0].email.is_none());
        let low = format!("{v:?}").to_ascii_lowercase();
        assert!(!low.contains("tolwyn") && !low.contains("beast"));
    }
}
