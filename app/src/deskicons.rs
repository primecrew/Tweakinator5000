//! Save and restore desktop icon positions (Tools tab).
//! Read-only save of HKCU\...\Bags\1\Desktop plus the current screen setup.
//! Snapshots live under the signed-in account's local app data. Default names are dated, not personal.

use crate::catalog::DESKTOP_BAGS_KEY;
use crate::sys;
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Layout {
    pub name: String,
    pub saved_at: String,
    pub width: i32,
    pub height: i32,
    pub monitors: i32,
}

impl Layout {
    pub fn setup_label(&self) -> String {
        format!("{}×{} ({} monitor{})", self.width, self.height, self.monitors, if self.monitors == 1 { "" } else { "s" })
    }
    pub fn resolution_differs(&self) -> bool {
        let now = sys::display_setup();
        now.width != self.width || now.height != self.height || now.monitors != self.monitors
    }
}

fn layouts_dir() -> PathBuf {
    sys::app_data_dir().join("desktop-layouts")
}

/// Default snapshot name: dated, no account or computer name.
pub fn default_name() -> String {
    format!("Saved layout {}", chrono::Local::now().format("%Y-%m-%d %H-%M"))
}

fn safe_stem(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == ' ' { c } else { '-' })
        .collect::<String>()
        .trim()
        .chars()
        .take(80)
        .collect();
    if s.is_empty() { "layout".into() } else { s }
}

fn path_for(name: &str) -> PathBuf {
    layouts_dir().join(format!("{}.json", safe_stem(name)))
}

pub fn list() -> Vec<Layout> {
    let mut v = vec![];
    let Ok(rd) = std::fs::read_dir(layouts_dir()) else { return v };
    for e in rd.flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("json") {
            continue;
        }
        if let Some(l) = load_meta(&p) {
            v.push(l);
        }
    }
    v.sort_by(|a, b| b.saved_at.cmp(&a.saved_at).then(a.name.cmp(&b.name)));
    v
}

fn load_meta(p: &std::path::Path) -> Option<Layout> {
    let raw = std::fs::read_to_string(p).ok()?;
    let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).ok()?;
    Some(Layout {
        name: v["name"].as_str()?.to_string(),
        saved_at: v["saved_at"].as_str().unwrap_or("").to_string(),
        width: v["width"].as_i64().unwrap_or(0) as i32,
        height: v["height"].as_i64().unwrap_or(0) as i32,
        monitors: v["monitors"].as_i64().unwrap_or(0) as i32,
    })
}

/// Read-only copy of the current desktop bag and screen setup. Does not move any icons.
pub fn save(name: &str) -> Result<Layout, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Give the snapshot a name.".into());
    }
    if !sys::key_exists(DESKTOP_BAGS_KEY) {
        return Err("Windows has no desktop icon layout to save yet (the Bags\\1\\Desktop key is missing). Arrange the icons, then try again.".into());
    }
    let vals = sys::reg_enum_raw(DESKTOP_BAGS_KEY);
    if vals.is_empty() {
        return Err("The desktop icon layout is empty, so there is nothing to save.".into());
    }
    let setup = sys::display_setup();
    let saved_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let values: Vec<Value> = vals
        .into_iter()
        .map(|v| json!({ "name": v.name, "kind": v.kind, "hex": hex(&v.bytes) }))
        .collect();
    let doc = json!({
        "name": name,
        "saved_at": saved_at,
        "width": setup.width,
        "height": setup.height,
        "monitors": setup.monitors,
        "key": DESKTOP_BAGS_KEY,
        "values": values,
    });
    let dir = layouts_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("couldn't create the layouts folder ({e})"))?;
    let path = path_for(name);
    std::fs::write(&path, serde_json::to_string_pretty(&doc).unwrap_or_default())
        .map_err(|e| format!("couldn't write the snapshot ({e})"))?;
    Ok(Layout { name: name.into(), saved_at, width: setup.width, height: setup.height, monitors: setup.monitors })
}

/// Write the saved bag values back. Caller confirms, then should offer an Explorer restart.
pub fn restore(name: &str) -> Result<Layout, String> {
    let path = path_for(name);
    let raw = std::fs::read_to_string(&path).map_err(|_| "That snapshot could not be read.".to_string())?;
    let v: Value = serde_json::from_str(raw.trim_start_matches('\u{feff}')).map_err(|e| format!("the snapshot file is not valid ({e})"))?;
    let layout = Layout {
        name: v["name"].as_str().unwrap_or(name).to_string(),
        saved_at: v["saved_at"].as_str().unwrap_or("").to_string(),
        width: v["width"].as_i64().unwrap_or(0) as i32,
        height: v["height"].as_i64().unwrap_or(0) as i32,
        monitors: v["monitors"].as_i64().unwrap_or(0) as i32,
    };
    let Some(arr) = v["values"].as_array() else {
        return Err("The snapshot has no saved values.".into());
    };
    if arr.is_empty() {
        return Err("The snapshot has no saved values.".into());
    }
    // Creating the key is enough; we overwrite each recorded value.
    sys::reg_create_key(DESKTOP_BAGS_KEY).map_err(|e| format!("couldn't open the desktop layout key ({e})"))?;
    for item in arr {
        let n = item["name"].as_str().unwrap_or("");
        let kind = item["kind"].as_str().unwrap_or("Binary");
        let bytes = unhex(item["hex"].as_str().unwrap_or("")).map_err(|e| format!("the snapshot is damaged ({e})"))?;
        sys::reg_set_raw(DESKTOP_BAGS_KEY, n, kind, &bytes)
            .map_err(|e| format!("couldn't restore {n} ({e})"))?;
    }
    Ok(layout)
}

pub fn delete(name: &str) -> Result<(), String> {
    let p = path_for(name);
    if p.is_file() {
        std::fs::remove_file(&p).map_err(|e| format!("couldn't delete the snapshot ({e})"))?;
    }
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Err("odd hex length".into());
    }
    let mut out = Vec::with_capacity(s.len() / 2);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let h = val(b[i])?;
        let l = val(b[i + 1])?;
        out.push((h << 4) | l);
        i += 2;
    }
    Ok(out)
}

fn val(c: u8) -> Result<u8, String> {
    match c {
        b'0'..=b'9' => Ok(c - b'0'),
        b'a'..=b'f' => Ok(c - b'a' + 10),
        b'A'..=b'F' => Ok(c - b'A' + 10),
        _ => Err("bad hex".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{hex, safe_stem, unhex};

    #[test]
    fn hex_roundtrip() {
        let b = [0u8, 1, 0xab, 0xff];
        assert_eq!(hex(&b), "0001abff");
        assert_eq!(unhex("0001abff").unwrap(), b);
        assert_eq!(unhex("0001ABFF").unwrap(), b);
        assert!(unhex("0").is_err());
    }

    #[test]
    fn default_names_are_not_personal() {
        let n = super::default_name();
        assert!(n.starts_with("Saved layout "));
        let low = n.to_ascii_lowercase();
        assert!(!low.contains("tolwyn"));
        assert!(!low.contains("beast"));
        assert!(!low.contains(r"users\"));
        let s = safe_stem(r"..\..\evil / name");
        assert!(!s.contains('/') && !s.contains('\\') && !s.contains('.'));
    }
}
