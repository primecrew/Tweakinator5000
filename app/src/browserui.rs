// "Clean browser cache" card and its confirm dialog (child of the gui module).
// Not part of Apply all. Scan is read-only; Clean needs an explicit tick; running browsers are skipped.
use super::{App, Pending};
use crate::browsers::{self as bc, CleanResult, Scan, NEVER};
use crate::help;
use crate::tempclean::{fmt_bytes, fmt_n};
use crate::theme;
use eframe::egui::{self, RichText};

pub const TIP: &str = "Finds the web browsers on this PC (Edge, Chrome, Firefox, Brave, Opera, Opera GX, Vivaldi, Chromium and more) and deletes only their cache: copies of pages, images and scripts the browser downloads again when needed. Cookies, sign-ins, passwords, history, bookmarks, open tabs, extensions and site data are never touched. Close the browser first. Not part of Apply all. Click for details.";

impl App {
    fn bc_scan_now(&self) -> Option<Scan> {
        self.bc_scan.lock().ok().and_then(|g| g.clone())
    }

    fn bc_result_now(&self) -> Option<CleanResult> {
        self.bc_result.lock().ok().and_then(|g| g.clone())
    }

    fn bc_start_scan(&mut self, ctx: &egui::Context) {
        let slot = self.bc_scan.clone();
        let expert = self.prefs.expert;
        if let Ok(mut g) = self.bc_result.lock() {
            *g = None;
        }
        self.start(ctx, "BrowserCacheScan", move |log| {
            let r = bc::scan(log, expert);
            if let Ok(mut g) = slot.lock() {
                *g = Some(r);
            }
        });
    }

    fn bc_selected(&self, s: &Scan) -> Vec<String> {
        s.browsers.iter().filter(|b| !b.running && b.bytes() > 0 && *self.bc_sel.get(&b.id).unwrap_or(&true)).map(|b| b.id.clone()).collect()
    }

    fn bc_start_clean(&mut self, ctx: &egui::Context, ids: Vec<String>) {
        let slot = self.bc_result.clone();
        let scan = self.bc_scan.clone();
        let expert = self.prefs.expert;
        self.start(ctx, "BrowserCacheClean", move |log| {
            let r = bc::clean(log, &ids, expert);
            if let Ok(mut g) = slot.lock() {
                *g = Some(r);
            }
            // Verify: measure again so the card shows what is left.
            let again = bc::discover(true);
            if let Ok(mut g) = scan.lock() {
                *g = Some(again);
            }
        });
    }

    pub(super) fn bc_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let k = theme::t();
        let expert = self.prefs.expert;
        let busy = self.busy();
        theme::card(ui, "Clean browser cache", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::Label::new(RichText::new("Finds the web browsers on this PC and frees space by deleting their cache (copies of pages, images and scripts they download again when needed). Scan first; nothing is deleted until you confirm. Not part of Apply all.").color(k.muted)).wrap());
                help::mark(ui, TIP, help::ID_BROWSERCACHE, expert);
                help::link(ui, help::ID_BROWSERCACHE);
            });
            ui.add(egui::Label::new(RichText::new(format!("Never touched: {NEVER}. You stay signed in to your sites.")).small().color(k.ok)).wrap());
            if let Some((me, who)) = &self.mismatch {
                ui.add(egui::Label::new(RichText::new(format!("Note: these are the browsers of {me} (the account this app runs as), not {who}.")).color(k.warn)).wrap());
            }
            ui.add_space(4.0);
            let scan = self.bc_scan_now();
            let result = self.bc_result_now();
            let sel = scan.as_ref().map(|s| self.bc_selected(s)).unwrap_or_default();
            ui.horizontal_wrapped(|ui| {
                let label = if scan.is_some() { "Scan again" } else { "Find browsers and scan cache" };
                if ui.add_enabled(!busy && self.confirm.is_none(), egui::Button::new(RichText::new(label).color(k.info)).min_size(egui::vec2(150.0, 30.0))).on_hover_text("Read-only: finds browsers and measures their cache. Deletes nothing.").clicked() {
                    self.bc_start_scan(ctx);
                }
                if ui
                    .add_enabled(!sel.is_empty() && self.admin && !busy && self.confirm.is_none(), theme::primary_button("Clean selected browser cache…"))
                    .on_hover_text("Review and confirm before anything is deleted")
                    .on_disabled_hover_text(if scan.is_none() { "Scan first." } else if !self.admin { "Needs administrator rights." } else { "Nothing selected (running browsers cannot be selected)." })
                    .clicked()
                {
                    self.bc_ack = false;
                    self.confirm = Some(Pending::Bc);
                }
            });
            if let Some(s) = &scan {
                ui.add_space(4.0);
                if s.browsers.is_empty() {
                    ui.label(RichText::new("No supported browser found for this account.").color(k.muted));
                }
                for b in &s.browsers {
                    let bytes = b.bytes();
                    ui.horizontal_wrapped(|ui| {
                        let mut on = *self.bc_sel.get(&b.id).unwrap_or(&true);
                        let can = !b.running && bytes > 0;
                        let mut shown = on && can;
                        let text = format!("{} — {} ({} files)", b.name, fmt_bytes(bytes), fmt_n(b.files()));
                        if ui.add_enabled(can && !busy, egui::Checkbox::new(&mut shown, RichText::new(text).strong())).changed() {
                            on = shown;
                            self.bc_sel.insert(b.id.clone(), on);
                        }
                        if b.running {
                            ui.label(RichText::new("running — close it, then Scan again").color(k.warn));
                        } else if bytes == 0 && b.data_dir.is_some() {
                            ui.label(RichText::new("cache is empty").small().color(k.muted));
                        }
                    });
                    ui.indent(("bc-browser", b.id.clone()), |ui| {
                        for p in &b.profiles {
                            ui.add(egui::Label::new(RichText::new(format!("• {}: {} ({} files)", p.shown(), fmt_bytes(p.bytes()), fmt_n(p.files()))).small().color(k.muted)).wrap());
                            if expert {
                                for c in &p.caches {
                                    ui.add(egui::Label::new(RichText::new(format!("    {} — {} ({} files)", crate::tempclean::display_path(&c.path), fmt_bytes(c.bytes), fmt_n(c.files))).small().monospace().color(k.muted)).wrap());
                                }
                            }
                        }
                        if !b.shared.is_empty() {
                            let sb: u64 = b.shared.iter().map(|c| c.bytes).sum();
                            ui.add(egui::Label::new(RichText::new(format!("• Shared graphics caches: {}", fmt_bytes(sb))).small().color(k.muted)).wrap());
                            if expert {
                                for c in &b.shared {
                                    ui.add(egui::Label::new(RichText::new(format!("    {} — {} ({} files)", crate::tempclean::display_path(&c.path), fmt_bytes(c.bytes), fmt_n(c.files))).small().monospace().color(k.muted)).wrap());
                                }
                            }
                        }
                        for n in &b.notes {
                            ui.add(egui::Label::new(RichText::new(n).small().color(k.muted)).wrap());
                        }
                    });
                }
                for o in &s.others {
                    ui.add(egui::Label::new(RichText::new(format!("Also found: {o} (not supported yet, left alone)")).small().color(k.muted)).wrap());
                }
                ui.label(RichText::new(format!("Scanned {}", s.when)).small().color(k.muted));
            }
            if let Some(r) = &result {
                ui.add_space(6.0);
                ui.separator();
                if r.preview_only {
                    ui.label(RichText::new("Preview build: nothing was deleted.").color(k.muted));
                }
                ui.label(RichText::new(format!("Done: {} files deleted, {} freed.", fmt_n(r.deleted_files()), fmt_bytes(r.deleted_bytes()))).strong().color(k.ok));
                for i in &r.items {
                    let line = match &i.skipped {
                        Some(why) => format!("• {}: skipped ({why})", i.name),
                        None => format!("• {}: {} freed", i.name, fmt_bytes(i.stats.deleted_bytes)),
                    };
                    ui.add(egui::Label::new(RichText::new(line).small().color(k.muted)).wrap());
                }
                if r.locked_files() > 0 {
                    ui.add(egui::Label::new(RichText::new(format!("{} files ({}) were in use and were left alone. Close the browser fully and clean again.", fmt_n(r.locked_files()), fmt_bytes(r.locked_bytes()))).small().color(k.muted)).wrap());
                }
                ui.add(egui::Label::new(RichText::new("The sizes above were measured again after cleaning. Browsers rebuild their cache as you browse.").small().color(k.muted)).wrap());
            }
        });
    }

    pub(super) fn bc_confirm(&mut self, ctx: &egui::Context) {
        let k = theme::t();
        let (mut go, mut close) = (false, false);
        let Some(s) = self.bc_scan_now() else {
            self.confirm = None;
            return;
        };
        let ids = self.bc_selected(&s);
        let chosen: Vec<&bc::Browser> = s.browsers.iter().filter(|b| ids.contains(&b.id)).collect();
        let total: u64 = chosen.iter().map(|b| b.bytes()).sum();
        egui::Window::new("Clean browser cache")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(620.0)
            .show(ctx, |ui| {
                theme::card(ui, "", |ui| {
                    ui.add(egui::Label::new(RichText::new("Only the browser cache is deleted.").heading().strong().color(k.warn)).wrap());
                    ui.add(egui::Label::new(format!("Never touched: {NEVER}. You stay signed in. Sites may load a little slower the first time while the browser downloads them again.")).wrap());
                });
                theme::card(ui, "", |ui| {
                    ui.label(RichText::new(format!("About {} will be deleted from:", fmt_bytes(total))).strong());
                    for b in &chosen {
                        let n = b.profiles.len();
                        ui.add(egui::Label::new(format!("• {} — {n} {}, {}", b.name, if n == 1 { "profile" } else { "profiles" }, fmt_bytes(b.bytes()))).wrap());
                    }
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(RichText::new("• Browsers that are running are skipped (nothing is closed for you). Files in use are skipped.").color(k.muted)).wrap());
                    ui.add(egui::Label::new(RichText::new("• Only folders named Cache, Code Cache, GPUCache, cache2 and similar inside each browser's own folder are emptied. Links and junctions are never followed.").color(k.muted)).wrap());
                    ui.add(egui::Label::new(RichText::new("• No Recycle Bin and no undo, but nothing personal is in a cache: the browser rebuilds it.").color(k.muted)).wrap());
                });
                ui.checkbox(&mut self.bc_ack, RichText::new("Delete the cache of these browsers").strong());
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(self.bc_ack && self.admin && !ids.is_empty(), theme::danger_button("Delete browser cache")).clicked() {
                        go = true;
                    }
                    if ui.add(egui::Button::new("Cancel").min_size(egui::vec2(90.0, 30.0))).clicked() {
                        close = true;
                    }
                });
            });
        if go {
            self.bc_start_clean(ctx, ids);
            close = true;
        }
        if close {
            self.confirm = None;
            self.bc_ack = false;
        }
    }
}

/// Made-up browsers for the documentation screenshots (no real profile or account names).
pub fn shot_samples(after_clean: bool) -> (Scan, Option<CleanResult>) {
    use bc::{Browser, CacheDir, Cleaned, Profile};
    use std::path::PathBuf;
    let la = r"C:\Users\You\AppData\Local";
    let cd = |p: &str, label: &str, bytes: u64, files: usize| CacheDir { label: label.into(), path: PathBuf::from(format!(r"{la}\{p}")), files, bytes };
    let scale = |b: u64| if after_clean { b / 200 } else { b };
    let sc = |n: usize| if after_clean { n / 150 } else { n };
    let browsers = vec![
        Browser {
            id: "chrome".into(),
            name: "Google Chrome".into(),
            registered: true,
            data_dir: Some(PathBuf::from(format!(r"{la}\Google\Chrome\User Data"))),
            profiles: vec![
                Profile { dir: "Default".into(), name: "Person 1".into(), caches: vec![cd(r"Google\Chrome\User Data\Default\Cache", "Cache", scale(612_000_000), sc(5210)), cd(r"Google\Chrome\User Data\Default\Code Cache", "Code Cache", scale(98_000_000), sc(1830))] },
                Profile { dir: "Profile 1".into(), name: "Work".into(), caches: vec![cd(r"Google\Chrome\User Data\Profile 1\Cache", "Cache", scale(241_000_000), sc(2104))] },
            ],
            shared: vec![cd(r"Google\Chrome\User Data\GrShaderCache", "GrShaderCache", scale(12_000_000), sc(40))],
            ..Default::default()
        },
        Browser {
            id: "edge".into(),
            name: "Microsoft Edge".into(),
            registered: true,
            running: true,
            data_dir: Some(PathBuf::from(format!(r"{la}\Microsoft\Edge\User Data"))),
            profiles: vec![Profile { dir: "Default".into(), name: "Profile 1".into(), caches: vec![cd(r"Microsoft\Edge\User Data\Default\Cache", "Cache", 188_000_000, 1650)] }],
            notes: vec!["Edge often keeps running in the background (Startup boost). Close it from the tray icon, or turn off Settings > System and performance > Startup boost, then scan again.".into()],
            ..Default::default()
        },
        Browser {
            id: "firefox".into(),
            name: "Mozilla Firefox".into(),
            registered: true,
            data_dir: Some(PathBuf::from(r"C:\Users\You\AppData\Roaming\Mozilla\Firefox")),
            profiles: vec![Profile { dir: "k3x9.default-release".into(), name: "default-release".into(), caches: vec![cd(r"Mozilla\Firefox\Profiles\k3x9.default-release\cache2", "cache2", scale(355_000_000), sc(4120))] }],
            ..Default::default()
        },
    ];
    let scan = Scan { when: "2026-12-01 09:41".into(), browsers, others: vec![], user: "You".into(), preview_only: false };
    let res = after_clean.then(|| {
        let st = |b: u64, f: usize| crate::tempclean::Stats { deleted_bytes: b, deleted_files: f, ..Default::default() };
        CleanResult {
            when: "2026-12-01 09:43".into(),
            items: vec![
                Cleaned { name: "Google Chrome".into(), skipped: None, stats: st(960_000_000, 9120) },
                Cleaned { name: "Microsoft Edge".into(), skipped: Some("running".into()), stats: Default::default() },
                Cleaned { name: "Mozilla Firefox".into(), skipped: None, stats: st(353_000_000, 4090) },
            ],
            preview_only: false,
        }
    });
    (scan, res)
}
