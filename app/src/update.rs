//! Optional HTTPS check of the GitHub Releases page, and install of a newer version.
//! No telemetry. Auto-check is on by default and can be turned off in Tweakinator.ini / Options.
//! The hard Windows Update kill does not block this: its firewall rules are scoped to WU services only.

use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const RELEASES_API: &str = "https://api.github.com/repos/primecrew/Tweakinator5000/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/primecrew/Tweakinator5000/releases/latest";
pub const USER_AGENT: &str = concat!(
    "Tweakinator5000/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/primecrew/Tweakinator5000)"
);
pub const APP_STEM: &str = "Tweakinator5000";
pub const LEGACY_STEM: &str = "PrimeCrewTweakinator5000";
pub const APP_EXE: &str = "Tweakinator5000.exe";
pub const LEGACY_EXE: &str = "PrimeCrewTweakinator5000.exe";
pub const SHA256SUMS_NAME: &str = "SHA256SUMS.txt";
pub const API_TIMEOUT_SECS: u64 = 15;
pub const DOWNLOAD_TIMEOUT_SECS: u64 = 120;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub body: String,
    pub assets: Vec<Asset>,
}

impl Release {
    pub fn asset(&self, name: &str) -> Option<&Asset> {
        self.assets.iter().find(|a| a.name == name)
    }
    pub fn setup_name(&self) -> String {
        self.pick_asset("-setup.exe").unwrap_or_else(|| format!("{APP_STEM}-{}-setup.exe", Self::file_tag(&self.tag)))
    }
    pub fn zip_name(&self) -> String {
        self.pick_asset("-win64.zip").unwrap_or_else(|| format!("{APP_STEM}-{}-win64.zip", Self::file_tag(&self.tag)))
    }
    /// Prefer the current stem, then the pre-1.6.4 PrimeCrew prefix, so this build can install either asset name.
    fn pick_asset(&self, suffix: &str) -> Option<String> {
        let tag = Self::file_tag(&self.tag);
        for stem in [APP_STEM, LEGACY_STEM] {
            let n = format!("{stem}-{tag}{suffix}");
            if self.asset(&n).is_some() {
                return Some(n);
            }
        }
        None
    }
    fn file_tag(tag: &str) -> String {
        let t = tag.trim();
        if t.starts_with('v') || t.starts_with('V') { t.to_string() } else { format!("v{t}") }
    }
}

/// Parse "1.6.0", "v1.6.0", or a leading dotted triple in a longer string.
pub fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let mut t = s.trim();
    if let Some(rest) = t.strip_prefix('v').or_else(|| t.strip_prefix('V')) {
        t = rest;
    }
    // stop at first non-version character (pre-release suffix, space, etc.)
    let mut nums = Vec::new();
    let mut cur = String::new();
    for ch in t.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if ch == '.' {
            if cur.is_empty() {
                return None;
            }
            nums.push(cur.parse().ok()?);
            cur.clear();
            if nums.len() == 3 {
                break;
            }
        } else {
            break;
        }
    }
    if !cur.is_empty() && nums.len() < 3 {
        nums.push(cur.parse().ok()?);
    }
    if nums.len() != 3 {
        return None;
    }
    Some((nums[0], nums[1], nums[2]))
}

/// True when `latest` is a strictly greater semver than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub fn parse_sha256sums(text: &str) -> HashMap<String, String> {
    let mut m = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (hash, rest) = if let Some((h, r)) = line.split_once("  ") {
            (h, r)
        } else if let Some((h, r)) = line.split_once(" *") {
            (h, r)
        } else if let Some((h, r)) = line.split_once('\t') {
            (h, r)
        } else if let Some((h, r)) = line.split_once(' ') {
            (h, r)
        } else {
            continue;
        };
        let hash = hash.trim();
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let mut name = rest.trim();
        if let Some(stripped) = name.strip_prefix('*') {
            name = stripped.trim();
        }
        // basename only for lookup convenience
        let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
        m.insert(base.to_string(), hash.to_ascii_lowercase());
        if base != name {
            m.insert(name.to_string(), hash.to_ascii_lowercase());
        }
    }
    m
}

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("couldn't open {} ({e})", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("couldn't read {} ({e})", path.display()))?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

pub fn verify_sha256(path: &Path, expected_hex: &str) -> Result<(), String> {
    let got = sha256_file(path)?;
    let exp = expected_hex.trim().to_ascii_lowercase();
    if got != exp {
        return Err(format!(
            "SHA256 of {} did not match the published SHA256SUMS.txt (got {got}, expected {exp}). The file was not installed.",
            path.file_name().and_then(|s| s.to_str()).unwrap_or("the download")
        ));
    }
    Ok(())
}

pub fn lookup_sum<'a>(sums: &'a HashMap<String, String>, filename: &str) -> Option<&'a str> {
    let base = filename.rsplit(['/', '\\']).next().unwrap_or(filename);
    sums.get(base).or_else(|| sums.get(filename)).map(|s| s.as_str())
}

/// Parse GitHub /releases/latest JSON. Drafts and prereleases are rejected.
pub fn parse_latest_json(text: &str) -> Result<Release, String> {
    let v: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| format!("the GitHub reply was not valid JSON ({e})"))?;
    if v["draft"].as_bool() == Some(true) {
        return Err("the latest GitHub release is marked as a draft and was skipped".into());
    }
    if v["prerelease"].as_bool() == Some(true) {
        return Err("the latest GitHub release is a pre-release and was skipped".into());
    }
    let tag = v["tag_name"].as_str().unwrap_or("").trim().to_string();
    if tag.is_empty() {
        return Err("the GitHub reply did not include a tag name".into());
    }
    let name = v["name"].as_str().unwrap_or(&tag).trim().to_string();
    let body = v["body"].as_str().unwrap_or("").trim().to_string();
    let mut assets = vec![];
    if let Some(arr) = v["assets"].as_array() {
        for a in arr {
            let n = a["name"].as_str().unwrap_or("").to_string();
            let url = a["browser_download_url"].as_str().unwrap_or("").to_string();
            if !n.is_empty() && !url.is_empty() {
                assets.push(Asset { name: n, url });
            }
        }
    }
    Ok(Release { tag, name, body, assets })
}

fn curl_exe() -> String {
    #[cfg(windows)]
    {
        let sys = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let p = PathBuf::from(sys).join("System32").join("curl.exe");
        if p.is_file() {
            return p.to_string_lossy().into();
        }
    }
    "curl".into()
}

/// HTTPS GET with a User-Agent and a short timeout. Writes the body to `dest`.
pub fn http_get(url: &str, dest: &Path, timeout_secs: u64) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let curl = curl_exe();
    let t = timeout_secs.to_string();
    let status = std::process::Command::new(&curl)
        .args([
            "-fsSL",
            "--max-time",
            &t,
            "-A",
            USER_AGENT,
            "--proto",
            "=https",
            "-o",
        ])
        .arg(dest)
        .arg(url)
        .status()
        .map_err(|e| format!("couldn't start a download ({e})"))?;
    if !status.success() {
        let _ = std::fs::remove_file(dest);
        return Err(format!("the download failed (curl exit {}). Check your internet connection and try again.", status.code().unwrap_or(-1)));
    }
    Ok(())
}

pub fn http_get_text(url: &str, timeout_secs: u64) -> Result<String, String> {
    let dest = std::env::temp_dir().join(format!("tweakinator-http-{}.txt", std::process::id()));
    let r = http_get(url, &dest, timeout_secs).and_then(|_| {
        std::fs::read_to_string(&dest).map_err(|e| format!("couldn't read the download ({e})"))
    });
    let _ = std::fs::remove_file(&dest);
    r
}

pub fn fetch_latest() -> Result<Release, String> {
    let text = http_get_text(RELEASES_API, API_TIMEOUT_SECS)?;
    parse_latest_json(&text)
}

#[cfg(windows)]
fn uninstall_install_location() -> Option<String> {
    const KEYS: &[&str] = &[
        r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Tweakinator5000",
        r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PrimeCrewTweakinator5000",
    ];
    for key in KEYS {
        if let Some(loc) = crate::sys::reg_get(key, "InstallLocation").as_text() {
            let loc = loc.trim().trim_matches('"').trim_end_matches('\\').to_string();
            if !loc.is_empty() {
                return Some(loc);
            }
        }
    }
    None
}

/// The uninstall key's InstallLocation matches the folder this exe is running from.
#[cfg(windows)]
pub fn is_installed_copy() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let Some(dir) = exe.parent() else { return false };
    let loc = uninstall_install_location();
    let Some(loc) = loc else { return false };
    let loc = loc.trim().trim_matches('"').trim_end_matches('\\');
    if loc.is_empty() {
        return false;
    }
    norm(dir) == norm(Path::new(loc))
}

#[cfg(not(windows))]
pub fn is_installed_copy() -> bool {
    false
}


fn norm(p: &Path) -> String {
    let s = p.to_string_lossy();
    let s = s.strip_prefix(r"\\?\").unwrap_or(&s);
    s.replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase()
}

pub fn temp_dir() -> PathBuf {
    std::env::temp_dir()
}

/// Download `asset` to %TEMP%, verify it against SHA256SUMS.txt from the same release.
pub fn download_and_verify(rel: &Release, asset_name: &str) -> Result<PathBuf, String> {
    let asset = rel.asset(asset_name).ok_or_else(|| format!("{asset_name} is not attached to {}.", rel.tag))?;
    let sums_asset = rel.asset(SHA256SUMS_NAME).ok_or_else(|| {
        format!("This release does not include {SHA256SUMS_NAME}, so the download cannot be verified. Open the releases page and install it yourself.")
    })?;
    let dest = temp_dir().join(asset_name);
    http_get(&asset.url, &dest, DOWNLOAD_TIMEOUT_SECS)?;
    let sums_path = temp_dir().join(format!("tweakinator-{}-{SHA256SUMS_NAME}", rel.tag.replace('/', "_")));
    http_get(&sums_asset.url, &sums_path, API_TIMEOUT_SECS)?;
    let text = std::fs::read_to_string(&sums_path).map_err(|e| format!("couldn't read {SHA256SUMS_NAME} ({e})"))?;
    let sums = parse_sha256sums(&text);
    let expected = lookup_sum(&sums, asset_name).ok_or_else(|| {
        format!("{SHA256SUMS_NAME} does not list {asset_name}, so the download cannot be verified.")
    })?;
    match verify_sha256(&dest, expected) {
        Ok(()) => {
            let _ = std::fs::remove_file(&sums_path);
            Ok(dest)
        }
        Err(e) => {
            let _ = std::fs::remove_file(&dest);
            Err(e)
        }
    }
}

/// Launch the verified setup.exe and return; the caller should close the app so the installer can overwrite the exe.
pub fn start_installer(setup: &Path) -> Result<(), String> {
    std::process::Command::new(setup)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("couldn't start the installer ({e})"))
}

/// Portable in-place swap: rename the running exe to .old, copy the new exe from the zip, relaunch, then exit.
/// Deletes of the .old file happen on the next start (`delete_stale_old_exe`).
pub fn apply_portable_zip(zip_path: &Path) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("couldn't find this program ({e})"))?;
    let dir = exe.parent().ok_or("couldn't find this program's folder")?.to_path_buf();
    if !crate::sys::folder_is_writable(&dir) {
        return Err("writable".into()); // caller opens the release page
    }
    let extract = temp_dir().join(format!("tweakinator-extract-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&extract);
    std::fs::create_dir_all(&extract).map_err(|e| format!("couldn't create a temporary folder ({e})"))?;
    extract_zip(zip_path, &extract)?;
    let new_exe = find_extracted_exe(&extract).ok_or("the zip did not contain Tweakinator5000.exe")?;
    let dest = dir.join(APP_EXE);
    let old = {
        let name = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| APP_EXE.to_string());
        dir.join(format!("{name}.old"))
    };
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old).map_err(|e| {
        format!("couldn't move the running program aside ({e}). Close any other copies and try again.")
    })?;
    if let Err(e) = std::fs::copy(&new_exe, &dest) {
        let _ = std::fs::rename(&old, &exe);
        return Err(format!("couldn't copy the new program into place ({e})"));
    }
    // Also refresh LICENSE / COPYRIGHT if they shipped in the zip (best-effort).
    for name in ["LICENSE", "COPYRIGHT", "README.md"] {
        if let Some(src) = find_extracted_named(&extract, name) {
            let _ = std::fs::copy(src, dir.join(name));
        }
    }
    let _ = std::fs::remove_dir_all(&extract);
    std::process::Command::new(&dest)
        .spawn()
        .map_err(|e| format!("the new version was installed but could not be started ({e}). Start it from its folder."))?;
    Ok(())
}

fn extract_zip(zip_path: &Path, dest: &Path) -> Result<(), String> {
    // tar.exe has shipped with Windows 10 since 1803 and can extract zip archives.
    let tar = {
        let sys = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let p = PathBuf::from(sys).join("System32").join("tar.exe");
        if p.is_file() { p } else { PathBuf::from("tar") }
    };
    let st = std::process::Command::new(&tar)
        .args(["-xf"])
        .arg(zip_path)
        .arg("-C")
        .arg(dest)
        .status()
        .map_err(|e| format!("couldn't extract the zip ({e})"))?;
    if !st.success() {
        return Err("couldn't extract the zip".into());
    }
    Ok(())
}

fn find_extracted_exe(root: &Path) -> Option<PathBuf> {
    find_extracted_named(root, APP_EXE).or_else(|| find_extracted_named(root, LEGACY_EXE))
}

fn find_extracted_named(root: &Path, want: &str) -> Option<PathBuf> {
    let want_low = want.to_ascii_lowercase();
    fn walk(dir: &Path, want_low: &str, depth: u8) -> Option<PathBuf> {
        if depth > 4 {
            return None;
        }
        let rd = std::fs::read_dir(dir).ok()?;
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(f) = walk(&p, want_low, depth + 1) {
                    return Some(f);
                }
            } else if p.file_name().and_then(|n| n.to_str()).map(|n| n.eq_ignore_ascii_case(want_low) || n.to_ascii_lowercase() == want_low) == Some(true) {
                // eq_ignore_ascii_case against want_low is wrong if want_low is already lower
                return Some(p);
            }
        }
        None
    }
    walk(root, &want_low, 0)
}

/// Call at startup: if a previous portable update left a *.exe.old, delete it.
pub fn delete_stale_old_exe() {
    let Ok(exe) = std::env::current_exe() else { return };
    let Some(dir) = exe.parent() else { return };
    for name in [format!("{APP_EXE}.old"), format!("{LEGACY_EXE}.old")] {
        let old = dir.join(name);
        if old.is_file() {
            let _ = std::fs::remove_file(&old);
        }
    }
}

/// Today in the user's local calendar (YYYY-MM-DD), for the once-a-day auto-check stamp.
#[derive(Debug)]
pub enum CheckOutcome {
    Newer(Release),
    Current,
    Failed(String),
}

pub fn check_now() -> CheckOutcome {
    match fetch_latest() {
        Ok(rel) => {
            if is_newer(&rel.tag, CURRENT_VERSION) {
                CheckOutcome::Newer(rel)
            } else {
                CheckOutcome::Current
            }
        }
        Err(e) => CheckOutcome::Failed(e),
    }
}

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_parses_and_compares() {
        assert_eq!(parse_semver("1.6.0"), Some((1, 6, 0)));
        assert_eq!(parse_semver("v1.6.0"), Some((1, 6, 0)));
        assert_eq!(parse_semver("V1.5.8"), Some((1, 5, 8)));
        assert_eq!(parse_semver("1.6.0-beta"), Some((1, 6, 0)));
        assert!(parse_semver("nope").is_none());
        assert!(parse_semver("1.6").is_none());
        assert!(is_newer("1.6.1", "1.6.0"));
        assert!(is_newer("v2.0.0", "1.9.9"));
        assert!(!is_newer("1.6.0", "1.6.0"));
        assert!(!is_newer("1.5.9", "1.6.0"));
        assert!(!is_newer("garbage", "1.6.0"));
    }

    #[test]
    fn sha256_known_vector_and_sums_parse() {
        // SHA-256("") = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let sums = parse_sha256sums(
            "# comment\n\
             BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD  PrimeCrewTweakinator5000-v1.6.0-setup.exe\n\
             e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 *PrimeCrewTweakinator5000-v1.6.0-win64.zip\n",
        );
        assert_eq!(
            lookup_sum(&sums, "PrimeCrewTweakinator5000-v1.6.0-setup.exe").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            lookup_sum(&sums, "PrimeCrewTweakinator5000-v1.6.0-win64.zip").unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert!(lookup_sum(&sums, "missing.exe").is_none());
        let dir = std::env::temp_dir();
        let p = dir.join("tweakinator-sha-test.bin");
        std::fs::write(&p, b"abc").unwrap();
        assert!(verify_sha256(&p, "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad").is_ok());
        assert!(verify_sha256(&p, "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855").is_err());
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn setup_and_zip_names_prefer_current_stem_then_legacy() {
        let rel = Release {
            tag: "v1.6.4".into(),
            name: "1.6.4".into(),
            body: String::new(),
            assets: vec![
                Asset { name: "PrimeCrewTweakinator5000-v1.6.4-setup.exe".into(), url: "https://example.com/old-setup".into() },
                Asset { name: "Tweakinator5000-v1.6.4-setup.exe".into(), url: "https://example.com/new-setup".into() },
                Asset { name: "PrimeCrewTweakinator5000-v1.6.4-win64.zip".into(), url: "https://example.com/old-zip".into() },
            ],
        };
        assert_eq!(rel.setup_name(), "Tweakinator5000-v1.6.4-setup.exe");
        assert_eq!(rel.zip_name(), "PrimeCrewTweakinator5000-v1.6.4-win64.zip");
        let legacy_only = Release {
            tag: "v1.6.4".into(),
            name: "1.6.4".into(),
            body: String::new(),
            assets: vec![Asset { name: "PrimeCrewTweakinator5000-v1.6.4-setup.exe".into(), url: "https://example.com/old-setup".into() }],
        };
        assert_eq!(legacy_only.setup_name(), "PrimeCrewTweakinator5000-v1.6.4-setup.exe");
    }

    #[test]
    fn latest_json_skips_drafts_and_prereleases() {
        let ok = r#"{"tag_name":"v1.6.1","name":"1.6.1","draft":false,"prerelease":false,"body":"Fixes.","assets":[{"name":"SHA256SUMS.txt","browser_download_url":"https://example.com/SHA256SUMS.txt"}]}"#;
        let r = parse_latest_json(ok).unwrap();
        assert_eq!(r.tag, "v1.6.1");
        assert_eq!(r.assets.len(), 1);
        assert!(is_newer(&r.tag, "1.6.0"));
        let draft = r#"{"tag_name":"v1.7.0","draft":true,"prerelease":false,"assets":[]}"#;
        assert!(parse_latest_json(draft).unwrap_err().contains("draft"));
        let pre = r#"{"tag_name":"v1.7.0","draft":false,"prerelease":true,"assets":[]}"#;
        assert!(parse_latest_json(pre).unwrap_err().contains("pre-release"));
    }
}
