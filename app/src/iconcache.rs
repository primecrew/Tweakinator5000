//! One-shot icon cache rebuild (Start menu / shortcut icons). Not a tweak: no Verify, no Revert,
//! not part of Apply all, and not included in the already-applied check.
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// True for `iconcache*` (any case). Never matches `thumbcache*`.
pub fn is_icon_cache_filename(name: &OsStr) -> bool {
    name.to_string_lossy().to_ascii_lowercase().starts_with("iconcache")
}

#[derive(Clone, Debug, Default)]
pub struct DeleteResult {
    pub deleted: usize,
    pub deleted_names: Vec<String>,
    /// (file name, reason) for files that could not be deleted (typically in use).
    pub skipped: Vec<(String, String)>,
    pub dir_missing: bool,
}

/// Delete regular `iconcache*` files in `dir`. Leaves `thumbcache*` and anything outside `dir` alone.
/// Files in use are skipped and counted. Symbolic links / directories are not followed or deleted.
pub fn delete_icon_cache_files(dir: &Path) -> DeleteResult {
    let mut r = DeleteResult::default();
    if !dir.is_dir() {
        r.dir_missing = true;
        return r;
    }
    let entries = match std::fs::read_dir(dir) {
        Ok(it) => it,
        Err(e) => {
            r.skipped.push((dir.display().to_string(), e.to_string()));
            return r;
        }
    };
    for ent in entries.flatten() {
        let name = ent.file_name();
        if !is_icon_cache_filename(&name) {
            continue;
        }
        let path = ent.path();
        // Stay strictly inside the cache folder; never follow a reparse point.
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(m) => m,
            Err(e) => {
                r.skipped.push((name.to_string_lossy().into_owned(), e.to_string()));
                continue;
            }
        };
        if meta.file_type().is_symlink() || meta.is_dir() {
            r.skipped.push((name.to_string_lossy().into_owned(), "not a regular file; left alone".into()));
            continue;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                r.deleted += 1;
                r.deleted_names.push(name.to_string_lossy().into_owned());
            }
            Err(e) => r.skipped.push((name.to_string_lossy().into_owned(), e.to_string())),
        }
    }
    r
}

/// Icon cache folder: `<LocalAppData>\Microsoft\Windows\Explorer`.
pub fn cache_dir_in(local_app_data: &Path) -> PathBuf {
    local_app_data.join("Microsoft").join("Windows").join("Explorer")
}

pub const NEXT_STEPS: &str = "Next: open Start and check the tile. If it is still missing, search for the app, right-click it, choose Unpin from Start (even if the tile is already gone), then Pin to Start again.";

pub const WHEN_TO_USE: &str = "When to use: a pinned Start tile disappears (blank or missing) after you click it, but the app still launches from search. This is usually a ghost pin plus an icon cache glitch.\n\nIf the tile is still missing after the cache is rebuilt: search for the app, right-click it, choose Unpin from Start (even if the tile is already gone), then Pin to Start again.";

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn matches_iconcache_only() {
        assert!(is_icon_cache_filename(OsStr::new("iconcache.db")));
        assert!(is_icon_cache_filename(OsStr::new("IconCache_32.db")));
        assert!(is_icon_cache_filename(OsStr::new("iconcache_idx.db")));
        assert!(is_icon_cache_filename(OsStr::new("iconcache")));
        assert!(!is_icon_cache_filename(OsStr::new("thumbcache_32.db")));
        assert!(!is_icon_cache_filename(OsStr::new("ThumbCache.db")));
        assert!(!is_icon_cache_filename(OsStr::new("something.db")));
        assert!(!is_icon_cache_filename(OsStr::new("")));
    }

    #[test]
    fn deletes_iconcache_leaves_thumbcache() {
        let dir = std::env::temp_dir().join(format!("tweakinator-iconcache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("iconcache.db"), b"a").unwrap();
        std::fs::write(dir.join("iconcache_32.db"), b"b").unwrap();
        std::fs::write(dir.join("thumbcache_32.db"), b"c").unwrap();
        std::fs::write(dir.join("other.txt"), b"d").unwrap();
        let r = delete_icon_cache_files(&dir);
        assert_eq!(r.deleted, 2);
        assert!(r.skipped.is_empty());
        assert!(!dir.join("iconcache.db").exists());
        assert!(!dir.join("iconcache_32.db").exists());
        assert!(dir.join("thumbcache_32.db").exists());
        assert!(dir.join("other.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_dir_is_reported() {
        let dir = std::env::temp_dir().join("tweakinator-iconcache-does-not-exist-xyz");
        let _ = std::fs::remove_dir_all(&dir);
        let r = delete_icon_cache_files(&dir);
        assert!(r.dir_missing);
        assert_eq!(r.deleted, 0);
    }

    #[test]
    fn cache_dir_is_explorer_folder() {
        let p = cache_dir_in(Path::new(r"C:\Users\Admin\AppData\Local"));
        assert!(p.ends_with("Microsoft/Windows/Explorer") || p.ends_with(r"Microsoft\Windows\Explorer"));
    }
}
