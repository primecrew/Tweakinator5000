//! Clean browser cache: find the web browsers on this PC and their profiles, show how much space their
//! cache uses, and (after an explicit confirm) delete the cache folders' contents.
//!
//! Safety rules:
//! * only folders with a known cache name (Cache, Code Cache, GPUCache, cache2, ...) inside a browser's own
//!   data folder under %LOCALAPPDATA% / %APPDATA% are ever used; the cache folder itself is kept;
//! * cookies, history, saved passwords, bookmarks, open tabs/sessions, extensions, settings and site
//!   storage (Local Storage, IndexedDB) are never touched: they are not in the list, so they are never opened;
//! * a browser that is running is skipped (nothing is closed for you); files in use are skipped, never forced;
//! * links and junctions are never followed (same walker as Clean temp files);
//! * scope is the account this app runs as (like Clean temp files).
#![allow(dead_code)]

use crate::ops::{Log, Lvl};
use crate::tempclean::{display_path, fmt_bytes, fmt_n, walk_cache, Stats, MAX_DETAIL_LINES};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fam {
    Chromium,
    Gecko,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Base {
    Local,
    Roaming,
}

pub struct Def {
    pub id: &'static str,
    pub name: &'static str,
    pub fam: Fam,
    /// Chromium: the "User Data" folder (Opera: the profile folder). Gecko: the folder holding profiles.ini.
    pub base: Base,
    pub rel: &'static str,
    /// Process image names (lowercase) that mean the browser is running.
    pub exes: &'static [&'static str],
    /// Lowercase words that identify it in StartMenuInternet / App Paths.
    pub reg: &'static [&'static str],
}

pub const DEFS: &[Def] = &[
    Def { id: "edge", name: "Microsoft Edge", fam: Fam::Chromium, base: Base::Local, rel: r"Microsoft\Edge\User Data", exes: &["msedge.exe"], reg: &["microsoft edge", "msedge"] },
    Def { id: "edge-beta", name: "Microsoft Edge Beta", fam: Fam::Chromium, base: Base::Local, rel: r"Microsoft\Edge Beta\User Data", exes: &["msedge.exe"], reg: &["microsoft edge beta", "edge beta"] },
    Def { id: "edge-dev", name: "Microsoft Edge Dev", fam: Fam::Chromium, base: Base::Local, rel: r"Microsoft\Edge Dev\User Data", exes: &["msedge.exe"], reg: &["microsoft edge dev", "edge dev"] },
    Def { id: "edge-canary", name: "Microsoft Edge Canary", fam: Fam::Chromium, base: Base::Local, rel: r"Microsoft\Edge SxS\User Data", exes: &["msedge.exe"], reg: &["microsoft edge canary", "edge canary"] },
    Def { id: "chrome", name: "Google Chrome", fam: Fam::Chromium, base: Base::Local, rel: r"Google\Chrome\User Data", exes: &["chrome.exe"], reg: &["google chrome", "chrome.exe"] },
    Def { id: "chrome-beta", name: "Google Chrome Beta", fam: Fam::Chromium, base: Base::Local, rel: r"Google\Chrome Beta\User Data", exes: &["chrome.exe"], reg: &["google chrome beta", "chrome beta"] },
    Def { id: "chrome-dev", name: "Google Chrome Dev", fam: Fam::Chromium, base: Base::Local, rel: r"Google\Chrome Dev\User Data", exes: &["chrome.exe"], reg: &["google chrome dev", "chrome dev"] },
    Def { id: "chrome-canary", name: "Google Chrome Canary", fam: Fam::Chromium, base: Base::Local, rel: r"Google\Chrome SxS\User Data", exes: &["chrome.exe"], reg: &["google chrome canary", "chrome canary"] },
    Def { id: "chromium", name: "Chromium", fam: Fam::Chromium, base: Base::Local, rel: r"Chromium\User Data", exes: &["chrome.exe"], reg: &["chromium"] },
    Def { id: "brave", name: "Brave", fam: Fam::Chromium, base: Base::Local, rel: r"BraveSoftware\Brave-Browser\User Data", exes: &["brave.exe"], reg: &["brave"] },
    Def { id: "vivaldi", name: "Vivaldi", fam: Fam::Chromium, base: Base::Local, rel: r"Vivaldi\User Data", exes: &["vivaldi.exe"], reg: &["vivaldi"] },
    Def { id: "opera", name: "Opera", fam: Fam::Chromium, base: Base::Roaming, rel: r"Opera Software\Opera Stable", exes: &["opera.exe"], reg: &["opera stable", "operastable", "opera"] },
    Def { id: "opera-gx", name: "Opera GX", fam: Fam::Chromium, base: Base::Roaming, rel: r"Opera Software\Opera GX Stable", exes: &["opera.exe"], reg: &["opera gx stable", "opera gx", "operagx"] },
    Def { id: "yandex", name: "Yandex Browser", fam: Fam::Chromium, base: Base::Local, rel: r"Yandex\YandexBrowser\User Data", exes: &["browser.exe"], reg: &["yandex"] },
    Def { id: "firefox", name: "Mozilla Firefox", fam: Fam::Gecko, base: Base::Roaming, rel: r"Mozilla\Firefox", exes: &["firefox.exe"], reg: &["firefox"] },
    Def { id: "librewolf", name: "LibreWolf", fam: Fam::Gecko, base: Base::Roaming, rel: "librewolf", exes: &["librewolf.exe"], reg: &["librewolf"] },
    Def { id: "waterfox", name: "Waterfox", fam: Fam::Gecko, base: Base::Roaming, rel: "Waterfox", exes: &["waterfox.exe"], reg: &["waterfox"] },
    Def { id: "floorp", name: "Floorp", fam: Fam::Gecko, base: Base::Roaming, rel: "Floorp", exes: &["floorp.exe"], reg: &["floorp"] },
    Def { id: "zen", name: "Zen Browser", fam: Fam::Gecko, base: Base::Roaming, rel: "zen", exes: &["zen.exe"], reg: &["zen browser", "zen.exe"] },
];

/// Cache folders inside a Chromium profile (relative). Nothing else in the profile is ever opened.
pub const CHROMIUM_PROFILE_CACHES: &[&str] = &[
    "Cache",
    "Code Cache",
    "GPUCache",
    "DawnCache",
    "DawnGraphiteCache",
    "DawnWebGPUCache",
    "Media Cache",
    "Application Cache",
    r"Service Worker\CacheStorage",
    r"Service Worker\ScriptCache",
];
/// Shared cache folders directly in "User Data".
pub const CHROMIUM_SHARED_CACHES: &[&str] = &["ShaderCache", "GrShaderCache", "GraphiteDawnCache"];
/// Cache folders in a Firefox-family profile's local (cache) folder.
pub const GECKO_CACHES: &[&str] = &["cache2", "startupCache", "thumbnails"];

/// What is never touched, said in the card, the confirm window, Help and the log.
pub const NEVER: &str = "cookies and sign-ins, saved passwords, history, bookmarks, open tabs, extensions, settings, and site data (Local Storage, IndexedDB)";

/// Last path component of every cache folder this app may empty.
fn allowed_leaf(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    CHROMIUM_PROFILE_CACHES.iter().chain(CHROMIUM_SHARED_CACHES).chain(GECKO_CACHES).any(|c| c.rsplit('\\').next().unwrap_or(c).eq_ignore_ascii_case(&n))
}

#[derive(Clone, Debug, Default)]
pub struct CacheDir {
    pub label: String,
    pub path: PathBuf,
    pub files: usize,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Profile {
    /// Folder name (Default, Profile 1, xxxxxxxx.default-release).
    pub dir: String,
    /// Display name from the browser (may be empty).
    pub name: String,
    pub caches: Vec<CacheDir>,
}

impl Profile {
    pub fn shown(&self) -> String {
        if self.name.is_empty() || self.name == self.dir { self.dir.clone() } else { format!("{} ({})", self.name, self.dir) }
    }
    pub fn bytes(&self) -> u64 {
        self.caches.iter().map(|c| c.bytes).sum()
    }
    pub fn files(&self) -> usize {
        self.caches.iter().map(|c| c.files).sum()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Browser {
    pub id: String,
    pub name: String,
    pub running: bool,
    /// Found in the registry (StartMenuInternet / App Paths).
    pub registered: bool,
    /// The data folder exists for this account.
    pub data_dir: Option<PathBuf>,
    pub profiles: Vec<Profile>,
    /// Shared caches (Chromium "User Data" level), shown as their own pseudo profile.
    pub shared: Vec<CacheDir>,
    pub notes: Vec<String>,
}

impl Browser {
    pub fn all_caches(&self) -> impl Iterator<Item = &CacheDir> {
        self.profiles.iter().flat_map(|p| p.caches.iter()).chain(self.shared.iter())
    }
    pub fn bytes(&self) -> u64 {
        self.all_caches().map(|c| c.bytes).sum()
    }
    pub fn files(&self) -> usize {
        self.all_caches().map(|c| c.files).sum()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Scan {
    pub when: String,
    pub browsers: Vec<Browser>,
    /// Browsers registered in Windows that this app does not know how to clean.
    pub others: Vec<String>,
    pub user: String,
    pub preview_only: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Cleaned {
    pub name: String,
    pub skipped: Option<String>,
    pub stats: Stats,
}

#[derive(Clone, Debug, Default)]
pub struct CleanResult {
    pub when: String,
    pub items: Vec<Cleaned>,
    pub preview_only: bool,
}

impl CleanResult {
    pub fn deleted_files(&self) -> usize {
        self.items.iter().map(|i| i.stats.deleted_files).sum()
    }
    pub fn deleted_bytes(&self) -> u64 {
        self.items.iter().map(|i| i.stats.deleted_bytes).sum()
    }
    pub fn locked_files(&self) -> usize {
        self.items.iter().map(|i| i.stats.locked_files()).sum()
    }
    pub fn locked_bytes(&self) -> u64 {
        self.items.iter().map(|i| i.stats.locked_bytes).sum()
    }
}

// ---------------------------------------------------------------- discovery

fn env_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute() && p.is_dir())
}

fn base_dir(b: Base) -> Option<PathBuf> {
    env_dir(match b {
        Base::Local => "LOCALAPPDATA",
        Base::Roaming => "APPDATA",
    })
}

/// Lowercase image names of running processes (one tasklist call).
pub fn running_images() -> std::collections::HashSet<String> {
    #[cfg(windows)]
    {
        let (_, out) = crate::sys::run("tasklist.exe", &["/FO", "CSV", "/NH"]);
        out.lines().filter_map(|l| l.trim().strip_prefix('"').and_then(|r| r.split('"').next())).map(|s| s.to_ascii_lowercase()).collect()
    }
    #[cfg(not(windows))]
    {
        Default::default()
    }
}

/// Lowercase names of browsers registered with Windows (StartMenuInternet keys and their display names).
pub fn registered_names() -> Vec<String> {
    #[cfg(windows)]
    {
        use winreg::enums::*;
        let mut v = vec![];
        for (hive, sub) in [
            (HKEY_LOCAL_MACHINE, r"SOFTWARE\Clients\StartMenuInternet"),
            (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Clients\StartMenuInternet"),
            (HKEY_CURRENT_USER, r"Software\Clients\StartMenuInternet"),
        ] {
            let Ok(k) = winreg::RegKey::predef(hive).open_subkey_with_flags(sub, KEY_READ) else { continue };
            for name in k.enum_keys().flatten() {
                let disp: String = k.open_subkey(&name).and_then(|s| s.get_value("")).unwrap_or_default();
                let s = if disp.is_empty() { name.clone() } else { format!("{disp}|{name}") };
                if !v.contains(&s) {
                    v.push(s);
                }
            }
        }
        v
    }
    #[cfg(not(windows))]
    {
        vec![]
    }
}

fn def_matches_reg(d: &Def, reg: &str) -> bool {
    let r = reg.to_ascii_lowercase();
    d.reg.iter().any(|w| r.contains(w))
}

/// Best match only: "Microsoft Edge Beta" must not also count as plain Edge.
fn reg_owner(reg: &str) -> Option<&'static Def> {
    let r = reg.to_ascii_lowercase();
    DEFS.iter().filter(|d| def_matches_reg(d, &r)).max_by_key(|d| d.reg.iter().filter(|w| r.contains(*w)).map(|w| w.len()).max().unwrap_or(0))
}

/// Profiles of a Chromium browser: names from "Local State" plus Default / Profile N folders.
pub fn chromium_profiles(user_data: &Path) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = vec![];
    if let Ok(raw) = std::fs::read_to_string(user_data.join("Local State")) {
        if let Ok(j) = serde_json::from_str::<serde_json::Value>(raw.trim_start_matches('\u{feff}')) {
            if let Some(m) = j.pointer("/profile/info_cache").and_then(|x| x.as_object()) {
                for (dir, info) in m {
                    let name = info.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string();
                    v.push((dir.clone(), name));
                }
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(user_data) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let is_prof = n == "Default" || n.starts_with("Profile ") || n == "Guest Profile";
            if is_prof && e.path().is_dir() && !v.iter().any(|(d, _)| d.eq_ignore_ascii_case(&n)) {
                v.push((n, String::new()));
            }
        }
    }
    // Opera keeps its single profile directly in the base folder.
    v.sort_by(|a, b| (a.0 != "Default", a.0.clone()).cmp(&(b.0 != "Default", b.0.clone())));
    v
}

/// Firefox-family profiles.ini -> (name, path relative to the base or absolute, is_relative).
pub fn parse_profiles_ini(text: &str) -> Vec<(String, String, bool)> {
    let mut out = vec![];
    let mut cur: Option<(String, String, bool)> = None;
    let mut in_profile = false;
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') {
            if let Some(c) = cur.take() {
                if !c.1.is_empty() {
                    out.push(c);
                }
            }
            in_profile = l.to_ascii_lowercase().starts_with("[profile");
            if in_profile {
                cur = Some((String::new(), String::new(), true));
            }
            continue;
        }
        if !in_profile {
            continue;
        }
        if let (Some(c), Some((k, val))) = (cur.as_mut(), l.split_once('=')) {
            match k.trim() {
                "Name" => c.0 = val.trim().to_string(),
                "Path" => c.1 = val.trim().replace('/', "\\"),
                "IsRelative" => c.2 = val.trim() != "0",
                _ => {}
            }
        }
    }
    if let Some(c) = cur.take() {
        if !c.1.is_empty() {
            out.push(c);
        }
    }
    out
}

fn join_rel(base: &Path, rel: &str) -> PathBuf {
    rel.split('\\').filter(|s| !s.is_empty()).fold(base.to_path_buf(), |p, s| p.join(s))
}

/// A cache folder may be emptied only when its name is a known cache name, it is inside the
/// browser's own data folder under %LOCALAPPDATA% / %APPDATA%, and it is not a link.
pub fn cache_dir_ok(p: &Path, within: &[PathBuf]) -> Result<(), String> {
    if !p.is_absolute() || p.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::CurDir)) {
        return Err("not a plain absolute path".into());
    }
    let leaf = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if !allowed_leaf(&leaf) {
        return Err(format!("\"{leaf}\" is not a cache folder"));
    }
    if !within.iter().any(|w| p.starts_with(w) && p != w) {
        return Err("not inside the browser's own data folder".into());
    }
    if crate::tempclean::path_is_link(p) {
        return Err("is a link or junction (not followed)".into());
    }
    Ok(())
}

fn add_caches(list: &[&str], dirs: &[PathBuf], within: &[PathBuf], out: &mut Vec<CacheDir>, measure: bool) {
    for d in dirs {
        for c in list {
            let p = join_rel(d, c);
            if !p.is_dir() || out.iter().any(|x| x.path == p) || cache_dir_ok(&p, within).is_err() {
                continue;
            }
            let (files, bytes) = if measure { walk_cache(&p, false).map(|s| (s.eligible_files, s.eligible_bytes)).unwrap_or((0, 0)) } else { (0, 0) };
            out.push(CacheDir { label: c.to_string(), path: p, files, bytes });
        }
    }
}

fn discover_one(d: &Def, local: Option<&Path>, roaming: Option<&Path>, measure: bool) -> Option<Browser> {
    let base = match d.base {
        Base::Local => local,
        Base::Roaming => roaming,
    }?;
    let data = join_rel(base, d.rel);
    if !data.is_dir() {
        return None;
    }
    let mut b = Browser { id: d.id.into(), name: d.name.into(), data_dir: Some(data.clone()), ..Default::default() };
    match d.fam {
        Fam::Chromium => {
            // Opera: profile data in Roaming, cache in the matching Local folder.
            let local_mirror = if d.base == Base::Roaming { local.map(|l| join_rel(l, d.rel)) } else { None };
            let mut within = vec![data.clone()];
            within.extend(local_mirror.clone());
            let mut profs = chromium_profiles(&data);
            if d.base == Base::Roaming && !profs.iter().any(|(p, _)| p == "Default") {
                profs.insert(0, (String::new(), String::new()));
            }
            for (dir, name) in profs {
                let mut roots = vec![if dir.is_empty() { data.clone() } else { data.join(&dir) }];
                if let Some(m) = &local_mirror {
                    roots.push(if dir.is_empty() { m.clone() } else { m.join(&dir) });
                }
                let mut caches = vec![];
                add_caches(CHROMIUM_PROFILE_CACHES, &roots, &within, &mut caches, measure);
                if !caches.is_empty() {
                    let dir = if dir.is_empty() { "profile".to_string() } else { dir };
                    b.profiles.push(Profile { dir, name, caches });
                }
            }
            let mut shared_roots = vec![data.clone()];
            shared_roots.extend(local_mirror);
            add_caches(CHROMIUM_SHARED_CACHES, &shared_roots, &within, &mut b.shared, measure);
        }
        Fam::Gecko => {
            let local_base = local.map(|l| join_rel(l, d.rel));
            let ini = std::fs::read_to_string(data.join("profiles.ini")).unwrap_or_default();
            let mut within = vec![data.clone()];
            within.extend(local_base.clone());
            for (name, path, rel) in parse_profiles_ini(&ini) {
                let dir = path.rsplit('\\').next().unwrap_or(&path).to_string();
                if !rel {
                    b.notes.push(format!("Profile \"{name}\" is in a custom folder ({path}), so it is left alone."));
                    continue;
                }
                let mut roots = vec![];
                roots.extend(local_base.as_ref().map(|l| join_rel(l, &path)));
                roots.push(join_rel(&data, &path));
                let mut caches = vec![];
                add_caches(GECKO_CACHES, &roots, &within, &mut caches, measure);
                if !caches.is_empty() || local_base.is_some() {
                    b.profiles.push(Profile { dir, name, caches });
                }
            }
            b.profiles.retain(|p| !p.caches.is_empty());
        }
    }
    Some(b)
}

/// Read-only. Finds browsers (registry + data folders for this account), their profiles and cache sizes.
pub fn discover(measure: bool) -> Scan {
    let local = base_dir(Base::Local);
    let roaming = base_dir(Base::Roaming);
    let reg = registered_names();
    let run = running_images();
    let mut browsers = vec![];
    for d in DEFS {
        let registered = reg.iter().any(|r| reg_owner(r).is_some_and(|o| o.id == d.id));
        match discover_one(d, local.as_deref(), roaming.as_deref(), measure) {
            Some(mut b) => {
                b.registered = registered;
                b.running = d.exes.iter().any(|e| run.contains(*e));
                if d.exes.contains(&"msedge.exe") && b.running {
                    b.notes.push("Edge often keeps running in the background (Startup boost). Close it from the tray icon, or turn off Settings > System and performance > Startup boost, then scan again.".into());
                }
                browsers.push(b);
            }
            None if registered => browsers.push(Browser {
                id: d.id.into(),
                name: d.name.into(),
                registered: true,
                running: d.exes.iter().any(|e| run.contains(*e)),
                notes: vec!["Installed, but it has no cache for this account (never opened here).".into()],
                ..Default::default()
            }),
            None => {}
        }
    }
    let others = reg
        .iter()
        .filter(|r| reg_owner(r).is_none())
        .map(|r| r.split('|').next().unwrap_or(r).to_string())
        .filter(|r| !r.to_ascii_lowercase().contains("internet explorer") && !r.eq_ignore_ascii_case("iexplore.exe"))
        .collect();
    Scan {
        when: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
        browsers,
        others,
        user: std::env::var("USERNAME").unwrap_or_default(),
        preview_only: !cfg!(windows),
    }
}

pub fn scan(log: &mut Log, expert: bool) -> Scan {
    log.w(Lvl::Info, format!("Looking for web browsers and their cache (read-only). Only cache folders are measured; {NEVER} are never touched."));
    let s = discover(true);
    if s.browsers.is_empty() {
        log.w(Lvl::Info, "No supported browser data found for this account.");
    }
    for b in &s.browsers {
        let state = if b.running { " — RUNNING (close it to clean)" } else { "" };
        let n = b.profiles.len();
        log.w(Lvl::Info, format!("{} : {n} {}, {} files ({}) of cache{state}", b.name, if n == 1 { "profile" } else { "profiles" }, fmt_n(b.files()), fmt_bytes(b.bytes())));
        for c in b.all_caches() {
            let line = format!("{} : {} — {} files ({})", b.name, display_path(&c.path), fmt_n(c.files), fmt_bytes(c.bytes));
            if expert { log.w(Lvl::Info, line) } else { log.file_only(Lvl::Info, line) }
        }
        for n in &b.notes {
            log.w(Lvl::Skip, format!("{} : {n}", b.name));
        }
    }
    for o in &s.others {
        log.w(Lvl::Skip, format!("{o} : found, but this app does not know where its cache is, so it is left alone"));
    }
    let total: u64 = s.browsers.iter().map(|b| b.bytes()).sum();
    log.done(format!("Browser cache scan: {} browsers, {}", s.browsers.len(), fmt_bytes(total)));
    s
}

/// Deletes the contents of the cache folders of the browsers in `ids`. Looks again first (running state,
/// folders), so the earlier scan is only a preview. Running browsers are skipped.
pub fn clean(log: &mut Log, ids: &[String], expert: bool) -> CleanResult {
    log.w(Lvl::Info, format!("Cleaning browser cache. Only cache folders are emptied; {NEVER} are never touched. Running browsers and files in use are left alone."));
    let s = discover(false);
    let preview_only = !cfg!(windows);
    let mut items = vec![];
    for b in s.browsers.iter().filter(|b| ids.contains(&b.id)) {
        if b.running {
            log.w(Lvl::Skip, format!("{} : running — skipped. Close it and clean again.", b.name));
            items.push(Cleaned { name: b.name.clone(), skipped: Some("running".into()), stats: Stats::default() });
            continue;
        }
        let mut t = Stats::default();
        let within: Vec<PathBuf> = {
            let d = DEFS.iter().find(|d| d.id == b.id);
            let mut w = vec![];
            w.extend(b.data_dir.clone());
            if let (Some(d), Some(l)) = (d, base_dir(Base::Local)) {
                w.push(join_rel(&l, d.rel));
            }
            w
        };
        for c in b.all_caches() {
            if let Err(e) = cache_dir_ok(&c.path, &within) {
                log.w(Lvl::Skip, format!("{} : {} — skipped ({e})", b.name, display_path(&c.path)));
                continue;
            }
            match walk_cache(&c.path, !preview_only) {
                Ok(st) => {
                    let line = format!("{} [{}] : {} files ({}) -> deleted", b.name, display_path(&c.path), fmt_n(st.deleted_files), fmt_bytes(st.deleted_bytes));
                    if expert { log.w(Lvl::Set, line) } else { log.file_only(Lvl::Set, line) }
                    for (i, l) in st.locked.iter().enumerate() {
                        if i >= MAX_DETAIL_LINES {
                            break;
                        }
                        log.file_only(Lvl::Skip, format!("in use : {}  [{}]", display_path(&l.path), l.reason));
                    }
                    merge(&mut t, &st);
                }
                Err(e) => log.w(Lvl::Skip, format!("{} : {} — skipped ({e})", b.name, display_path(&c.path))),
            }
        }
        log.w(Lvl::Set, format!("{} : {} files ({}) deleted from the cache", b.name, fmt_n(t.deleted_files), fmt_bytes(t.deleted_bytes)));
        if t.locked_files() > 0 {
            log.w(Lvl::Skip, format!("{} : {} files in use ({}) left alone", b.name, fmt_n(t.locked_files()), fmt_bytes(t.locked_bytes)));
        }
        items.push(Cleaned { name: b.name.clone(), skipped: None, stats: t });
    }
    for id in ids {
        if !s.browsers.iter().any(|b| &b.id == id) {
            log.w(Lvl::Skip, format!("{id} : no longer found — skipped"));
        }
    }
    let r = CleanResult { when: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(), items, preview_only };
    if preview_only {
        log.w(Lvl::Info, "UI preview on Linux: nothing was deleted.");
    }
    log.w(Lvl::Info, format!("Clean browser cache: {} files deleted ({} freed), {} in use and left alone.", fmt_n(r.deleted_files()), fmt_bytes(r.deleted_bytes()), fmt_n(r.locked_files())));
    log.done(format!("Browser cache: {} freed", fmt_bytes(r.deleted_bytes())));
    r
}

fn merge(t: &mut Stats, o: &Stats) {
    t.eligible_files += o.eligible_files;
    t.eligible_bytes += o.eligible_bytes;
    t.deleted_files += o.deleted_files;
    t.deleted_bytes += o.deleted_bytes;
    t.deleted_dirs += o.deleted_dirs;
    t.links += o.links;
    t.unreadable += o.unreadable;
    t.locked.extend(o.locked.iter().cloned());
    t.locked_bytes += o.locked_bytes;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn profiles_ini() {
        let ini = "[Install4F96D1932A9F858E]\nDefault=Profiles/abc.default-release\n\n[Profile1]\nName=default\nIsRelative=1\nPath=Profiles/xyz.default\n\n[Profile0]\nName=default-release\nIsRelative=1\nPath=Profiles/abc.default-release\nDefault=1\n\n[Profile2]\nName=work\nIsRelative=0\nPath=D:\\FF\\work\n\n[General]\nStartWithLastProfile=1\n";
        let p = parse_profiles_ini(ini);
        assert_eq!(p.len(), 3);
        assert_eq!(p[0], ("default".into(), r"Profiles\xyz.default".into(), true));
        assert_eq!(p[2].2, false);
    }

    #[test]
    fn reg_matching() {
        assert_eq!(reg_owner("Microsoft Edge|Microsoft Edge").map(|d| d.id), Some("edge"));
        assert_eq!(reg_owner("Microsoft Edge Beta|Microsoft Edge Beta").map(|d| d.id), Some("edge-beta"));
        assert_eq!(reg_owner("Google Chrome|Google Chrome").map(|d| d.id), Some("chrome"));
        assert_eq!(reg_owner("Mozilla Firefox|FIREFOX.EXE").map(|d| d.id), Some("firefox"));
        assert_eq!(reg_owner("Opera GX Stable|Opera GXStable").map(|d| d.id), Some("opera-gx"));
        assert_eq!(reg_owner("Brave|Brave").map(|d| d.id), Some("brave"));
        assert_eq!(reg_owner("Google Chrome Canary|Google Chrome SxS").map(|d| d.id), Some("chrome-canary"));
        assert_eq!(reg_owner("Opera Stable|OperaStable").map(|d| d.id), Some("opera"));
        assert!(reg_owner("Pale Moon|palemoon.exe").is_none());
    }

    #[test]
    fn cache_guard() {
        let base = std::env::temp_dir().join(format!("bc-guard-{}", std::process::id()));
        let ud = base.join("Google").join("Chrome").join("User Data");
        let within = vec![ud.clone()];
        assert!(cache_dir_ok(&ud.join("Default").join("Cache"), &within).is_ok());
        assert!(cache_dir_ok(&ud.join("Default").join("Cookies"), &within).is_err());
        assert!(cache_dir_ok(&ud.join("Default").join("Local Storage"), &within).is_err());
        assert!(cache_dir_ok(&ud.join("Default").join("IndexedDB"), &within).is_err());
        assert!(cache_dir_ok(&base.join("Elsewhere").join("Cache"), &within).is_err(), "outside the data folder");
        assert!(cache_dir_ok(&ud.join("Default").join("..").join("Cache"), &within).is_err());
        for n in ["History", "Login Data", "Bookmarks", "Sessions", "Extensions", "Network", "Preferences", "places.sqlite", "cookies.sqlite", "logins.json", "storage"] {
            assert!(!allowed_leaf(n), "{n} must never be a cache folder");
        }
    }

    #[cfg(unix)]
    #[test]
    fn discover_and_clean_only_cache() {
        let base = std::env::temp_dir().join(format!("bc-disc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let local = base.join("Local");
        let roaming = base.join("Roaming");
        let ud = local.join("Google/Chrome/User Data");
        fs::create_dir_all(ud.join("Default/Cache/Cache_Data")).unwrap();
        fs::create_dir_all(ud.join("Profile 1/Code Cache/js")).unwrap();
        fs::create_dir_all(ud.join("Default/Local Storage")).unwrap();
        fs::create_dir_all(ud.join("ShaderCache")).unwrap();
        fs::write(ud.join("Local State"), r#"{"profile":{"info_cache":{"Default":{"name":"Person 1"},"Profile 1":{"name":"Work"}}}}"#).unwrap();
        fs::write(ud.join("Default/Cache/Cache_Data/f_000001"), vec![0u8; 1000]).unwrap();
        fs::write(ud.join("Profile 1/Code Cache/js/abc"), vec![0u8; 500]).unwrap();
        fs::write(ud.join("ShaderCache/data_0"), vec![0u8; 10]).unwrap();
        fs::write(ud.join("Default/Cookies"), b"keep").unwrap();
        fs::write(ud.join("Default/Local Storage/leveldb"), b"keep").unwrap();
        fs::write(ud.join("Default/History"), b"keep").unwrap();
        // Firefox
        let ffr = roaming.join("Mozilla/Firefox");
        fs::create_dir_all(ffr.join("Profiles/abc.default-release")).unwrap();
        fs::write(ffr.join("profiles.ini"), "[Profile0]\nName=default-release\nIsRelative=1\nPath=Profiles/abc.default-release\n").unwrap();
        fs::write(ffr.join("Profiles/abc.default-release/places.sqlite"), b"keep").unwrap();
        let ffl = local.join("Mozilla/Firefox/Profiles/abc.default-release");
        fs::create_dir_all(ffl.join("cache2/entries")).unwrap();
        fs::write(ffl.join("cache2/entries/AAAA"), vec![0u8; 300]).unwrap();

        // join_rel splits on '\', so build Unix-style defs for this test via the same code path.
        let d = Def { id: "chrome", name: "Google Chrome", fam: Fam::Chromium, base: Base::Local, rel: "Google\\Chrome\\User Data", exes: &[], reg: &[] };
        let b = discover_one(&d, Some(&local), Some(&roaming), true).unwrap();
        assert_eq!(b.profiles.len(), 2);
        assert_eq!(b.profiles[0].dir, "Default");
        assert_eq!(b.profiles[0].name, "Person 1");
        assert_eq!(b.bytes(), 1510);
        let f = Def { id: "firefox", name: "Mozilla Firefox", fam: Fam::Gecko, base: Base::Roaming, rel: "Mozilla\\Firefox", exes: &[], reg: &[] };
        let fb = discover_one(&f, Some(&local), Some(&roaming), true).unwrap();
        assert_eq!(fb.profiles.len(), 1);
        assert_eq!(fb.bytes(), 300);
        for c in b.all_caches().chain(fb.all_caches()) {
            let st = walk_cache(&c.path, true).unwrap();
            assert!(st.locked.is_empty());
            assert!(c.path.is_dir(), "the cache folder itself is kept");
        }
        assert!(!ud.join("Default/Cache/Cache_Data/f_000001").exists());
        assert!(!ffl.join("cache2/entries/AAAA").exists());
        for keep in [ud.join("Default/Cookies"), ud.join("Default/Local Storage/leveldb"), ud.join("Default/History"), ffr.join("Profiles/abc.default-release/places.sqlite")] {
            assert!(keep.exists(), "{} must survive", keep.display());
        }
        let _ = fs::remove_dir_all(&base);
    }

    /// Windows paths end to end: fake Chrome + Opera + Firefox data under a fake %LOCALAPPDATA% / %APPDATA%.
    #[cfg(windows)]
    #[test]
    fn windows_discover_and_clean() {
        let base = std::env::temp_dir().join(format!("bc-win-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let local = base.join("Local");
        let roaming = base.join("Roaming");
        let ud = local.join(r"Google\Chrome\User Data");
        fs::create_dir_all(ud.join(r"Default\Cache\Cache_Data")).unwrap();
        fs::create_dir_all(ud.join(r"Default\Service Worker\CacheStorage\x")).unwrap();
        fs::create_dir_all(ud.join(r"Default\IndexedDB")).unwrap();
        fs::write(ud.join(r"Default\Cache\Cache_Data\f_1"), vec![0u8; 2000]).unwrap();
        fs::write(ud.join(r"Default\Service Worker\CacheStorage\x\y"), vec![0u8; 100]).unwrap();
        fs::write(ud.join(r"Default\IndexedDB\keep"), b"k").unwrap();
        fs::write(ud.join(r"Default\Login Data"), b"k").unwrap();
        let op = roaming.join(r"Opera Software\Opera Stable");
        fs::create_dir_all(op.join("GPUCache")).unwrap();
        fs::write(op.join(r"GPUCache\data_1"), vec![0u8; 50]).unwrap();
        fs::write(op.join("Cookies"), b"k").unwrap();
        let opl = local.join(r"Opera Software\Opera Stable\Cache\Cache_Data");
        fs::create_dir_all(&opl).unwrap();
        fs::write(opl.join("f_2"), vec![0u8; 700]).unwrap();
        let ffr = roaming.join(r"Mozilla\Firefox");
        fs::create_dir_all(ffr.join(r"Profiles\p1.default-release")).unwrap();
        fs::write(ffr.join("profiles.ini"), "[Profile0]\r\nName=default-release\r\nIsRelative=1\r\nPath=Profiles/p1.default-release\r\n").unwrap();
        let ffl = local.join(r"Mozilla\Firefox\Profiles\p1.default-release\cache2\entries");
        fs::create_dir_all(&ffl).unwrap();
        fs::write(ffl.join("E1"), vec![0u8; 300]).unwrap();
        std::env::set_var("LOCALAPPDATA", &local);
        std::env::set_var("APPDATA", &roaming);
        let s = discover(true);
        let get = |id: &str| s.browsers.iter().find(|b| b.id == id).unwrap_or_else(|| panic!("{id} not found: {:?}", s.browsers));
        assert_eq!(get("chrome").bytes(), 2100);
        assert_eq!(get("opera").bytes(), 750, "Opera: GPUCache in Roaming + Cache in Local");
        assert_eq!(get("firefox").bytes(), 300);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut log = Log::new(tx, "BrowserCacheTest");
        let ids: Vec<String> = ["chrome", "opera", "firefox"].iter().map(|s| s.to_string()).collect();
        let r = clean(&mut log, &ids, true);
        let skipped_running: Vec<_> = r.items.iter().filter(|i| i.skipped.is_some()).collect();
        if skipped_running.is_empty() {
            assert_eq!(r.deleted_bytes(), 3150, "{r:?}");
            assert!(!ud.join(r"Default\Cache\Cache_Data\f_1").exists());
            assert!(!opl.join("f_2").exists());
            assert!(!ffl.join("E1").exists());
        }
        for keep in [ud.join(r"Default\IndexedDB\keep"), ud.join(r"Default\Login Data"), op.join("Cookies"), ffr.join("profiles.ini")] {
            assert!(keep.exists(), "{} must survive", keep.display());
        }
        assert!(ud.join(r"Default\Cache").is_dir());
        let again = discover(true);
        assert!(again.browsers.iter().filter(|b| !b.running).all(|b| b.bytes() == 0), "verify rescan shows empty caches");
        let _ = fs::remove_dir_all(&base);
    }
}
