//! Look & feel: System / Dark / Light / High-contrast, semantic colour tokens,
//! typography, spacing, text-size zoom and a keyboard focus ring.
//! Semantic text tokens follow WCAG AA (>= 4.5:1) on the backgrounds they are drawn on
//! (see `contrast` and the tests). Inspired by the FFMPEG Encoder app's theme design notes.
use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle, Theme, ThemePreference, Visuals};
use std::cell::Cell;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    System,
    Dark,
    Light,
    HighContrast,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::System, Look::Dark, Look::Light, Look::HighContrast];
    pub fn label(self) -> &'static str {
        match self {
            Look::System => "System",
            Look::Dark => "Dark",
            Look::Light => "Light",
            Look::HighContrast => "High contrast",
        }
    }
    fn key(self) -> &'static str {
        match self {
            Look::System => "system",
            Look::Dark => "dark",
            Look::Light => "light",
            Look::HighContrast => "high_contrast",
        }
    }
    fn from_key(s: &str) -> Look {
        Look::ALL.into_iter().find(|l| l.key() == s).unwrap_or(Look::System)
    }
}

/// Semantic colour tokens for the app's own UI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,
    pub info: Color32,
    pub muted: Color32,
    /// Non-text accent (focus ring, primary outline); >= 3:1.
    pub accent: Color32,
    pub focus_width: f32,
    pub pill_ok: Color32,
    pub pill_warn: Color32,
    pub pill_err: Color32,
    pub on_pill: Color32,
    pub primary_fill: Color32,
    pub on_primary: Color32,
    pub primary_stroke: Color32,
    pub card_fill: Color32,
    pub card_stroke: Color32,
    pub bar_fill: Color32,
    pub log_fill: Color32,
    pub high_contrast: bool,
}

const DARK: Tokens = Tokens {
    ok: Color32::from_rgb(110, 210, 120),
    warn: Color32::from_rgb(240, 190, 70),
    err: Color32::from_rgb(255, 128, 118),
    info: Color32::from_rgb(125, 185, 255),
    muted: Color32::from_gray(170),
    accent: Color32::from_rgb(90, 170, 255),
    focus_width: 2.0,
    pill_ok: Color32::from_rgb(20, 110, 40),
    pill_warn: Color32::from_rgb(150, 80, 0),
    pill_err: Color32::from_rgb(160, 30, 30),
    on_pill: Color32::WHITE,
    primary_fill: Color32::from_rgb(10, 90, 180),
    on_primary: Color32::WHITE,
    primary_stroke: Color32::from_rgb(120, 185, 255),
    card_fill: Color32::from_gray(32),
    card_stroke: Color32::from_gray(58),
    bar_fill: Color32::from_gray(21),
    log_fill: Color32::from_gray(16),
    high_contrast: false,
};

const LIGHT: Tokens = Tokens {
    ok: Color32::from_rgb(18, 110, 36),
    warn: Color32::from_rgb(140, 80, 0),
    err: Color32::from_rgb(185, 20, 20),
    info: Color32::from_rgb(0, 85, 170),
    muted: Color32::from_gray(88),
    accent: Color32::from_rgb(0, 95, 190),
    primary_fill: Color32::from_rgb(0, 86, 172),
    on_primary: Color32::WHITE,
    primary_stroke: Color32::from_rgb(0, 58, 118),
    card_fill: Color32::WHITE,
    card_stroke: Color32::from_gray(205),
    bar_fill: Color32::from_gray(235),
    log_fill: Color32::from_gray(250),
    ..DARK
};

const HIGH_CONTRAST: Tokens = Tokens {
    ok: Color32::from_rgb(80, 255, 120),
    warn: Color32::from_rgb(255, 230, 0),
    err: Color32::from_rgb(255, 130, 130),
    info: Color32::from_rgb(110, 220, 255),
    muted: Color32::from_gray(225),
    accent: Color32::from_rgb(255, 255, 0),
    focus_width: 3.0,
    pill_ok: Color32::BLACK,
    pill_warn: Color32::BLACK,
    pill_err: Color32::BLACK,
    on_pill: Color32::from_rgb(255, 255, 0),
    primary_fill: Color32::BLACK,
    on_primary: Color32::from_rgb(255, 255, 0),
    primary_stroke: Color32::from_rgb(255, 255, 0),
    card_fill: Color32::BLACK,
    card_stroke: Color32::WHITE,
    bar_fill: Color32::BLACK,
    log_fill: Color32::BLACK,
    high_contrast: true,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Skin {
    Dark,
    Light,
    Hc,
}

fn tokens(s: Skin) -> Tokens {
    match s {
        Skin::Dark => DARK,
        Skin::Light => LIGHT,
        Skin::Hc => HIGH_CONTRAST,
    }
}

thread_local! {
    static NOW: Cell<Tokens> = const { Cell::new(DARK) };
}

/// Tokens for the theme showing this frame.
pub fn t() -> Tokens {
    NOW.with(|c| c.get())
}

fn visuals(s: Skin) -> Visuals {
    let g = Color32::from_gray;
    match s {
        // Dark / Light: stock egui visuals, only text / link / selection retuned.
        Skin::Dark => {
            let mut v = Visuals::dark();
            v.widgets.noninteractive.fg_stroke.color = g(226);
            v.widgets.noninteractive.weak_bg_fill = g(60);
            v.widgets.inactive.fg_stroke.color = g(236);
            v.hyperlink_color = DARK.info;
            v.warn_fg_color = DARK.warn;
            v.error_fg_color = DARK.err;
            v.selection.stroke.color = Color32::from_rgb(212, 232, 255);
            v
        }
        Skin::Light => {
            let mut v = Visuals::light();
            v.widgets.noninteractive.fg_stroke.color = g(20);
            v.widgets.noninteractive.weak_bg_fill = g(180);
            v.widgets.inactive.fg_stroke.color = g(15);
            v.widgets.hovered.fg_stroke.color = g(0);
            v.widgets.active.fg_stroke.color = g(0);
            v.hyperlink_color = LIGHT.info;
            v.warn_fg_color = LIGHT.warn;
            v.error_fg_color = LIGHT.err;
            v.selection.stroke.color = Color32::from_rgb(0, 58, 110);
            v
        }
        // High contrast: fully custom chrome - black, white text, yellow accent, no shadows.
        Skin::Hc => {
            let (w, y, b) = (Color32::WHITE, HIGH_CONTRAST.accent, Color32::BLACK);
            let mut v = Visuals::dark();
            v.panel_fill = b;
            v.window_fill = b;
            v.extreme_bg_color = b;
            v.faint_bg_color = g(24);
            v.code_bg_color = g(30);
            v.window_stroke = Stroke::new(2.0_f32, w);
            v.window_shadow = egui::epaint::Shadow::NONE;
            v.popup_shadow = egui::epaint::Shadow::NONE;
            let wv = &mut v.widgets;
            for x in [&mut wv.noninteractive, &mut wv.inactive] {
                x.bg_fill = b;
                x.weak_bg_fill = b;
                x.bg_stroke = Stroke::new(1.5_f32, w);
                x.fg_stroke = Stroke::new(1.0_f32, w);
            }
            wv.noninteractive.weak_bg_fill = g(190);
            for x in [&mut wv.hovered, &mut wv.open] {
                x.bg_fill = g(40);
                x.weak_bg_fill = g(40);
                x.bg_stroke = Stroke::new(2.0_f32, y);
                x.fg_stroke = Stroke::new(1.5_f32, y);
            }
            wv.active.bg_fill = g(60);
            wv.active.weak_bg_fill = g(60);
            wv.active.bg_stroke = Stroke::new(3.0_f32, y);
            wv.active.fg_stroke = Stroke::new(2.0_f32, y);
            v.selection.bg_fill = Color32::from_rgb(0, 70, 170);
            v.selection.stroke = Stroke::new(2.0_f32, y);
            v.hyperlink_color = HIGH_CONTRAST.info;
            v.warn_fg_color = HIGH_CONTRAST.warn;
            v.error_fg_color = HIGH_CONTRAST.err;
            v.text_cursor.stroke = Stroke::new(2.0_f32, y);
            v
        }
    }
}

fn style(s: Skin, mono: f32) -> egui::Style {
    let mut st = egui::Style { visuals: visuals(s), ..Default::default() };
    st.text_styles = [
        (TextStyle::Small, FontId::new(10.5, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(13.5, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(13.5, FontFamily::Proportional)),
        (TextStyle::Heading, FontId::new(20.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(13.0 * mono, FontFamily::Monospace)),
    ]
    .into();
    let sp = &mut st.spacing;
    sp.item_spacing = egui::vec2(8.0, 6.0);
    sp.button_padding = egui::vec2(10.0, 4.0);
    sp.window_margin = egui::Margin::same(14);
    sp.menu_margin = egui::Margin::same(6);
    sp.indent = 16.0;
    sp.interact_size.y = 24.0;
    let v = &mut st.visuals;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = egui::CornerRadius::same(5);
    }
    v.window_corner_radius = egui::CornerRadius::same(9);
    v.menu_corner_radius = egui::CornerRadius::same(6);
    if s != Skin::Hc {
        v.widgets.noninteractive.bg_stroke.color = tokens(s).card_stroke;
    }
    st
}

// ---------------- preferences (theme + text size), persisted ----------------
pub const SCALE_STEPS: [f32; 10] = [0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0];
pub const MONO_STEPS: [f32; 7] = [0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 2.0];

#[derive(Debug, Clone, PartialEq)]
pub struct Prefs {
    pub look: Look,
    pub scale: f32,
    pub mono: f32,
    /// OneDrive wizard: compact + technical detail. Default OFF (beginner-friendly).
    pub expert: bool,
    /// Check GitHub Releases for a newer app version at most once a day. Default ON.
    pub auto_check_updates: bool,
    /// Tag the user chose to skip (empty = none).
    pub skip_version: String,
    /// Local calendar date (YYYY-MM-DD) of the last automatic update check.
    pub last_update_check: String,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            look: Look::System,
            scale: 1.0,
            mono: 1.0,
            expert: false,
            auto_check_updates: true,
            skip_version: String::new(),
            last_update_check: String::new(),
        }
    }
}

fn clamp(v: f64, lo: f32, hi: f32) -> f32 {
    let v = v as f32;
    if v.is_finite() {
        (v.clamp(lo, hi) * 100.0).round() / 100.0
    } else {
        1.0
    }
}

pub fn step(cur: f32, up: bool) -> f32 {
    if up {
        SCALE_STEPS.iter().copied().find(|s| *s > cur + 0.001).unwrap_or(3.0)
    } else {
        SCALE_STEPS.iter().rev().copied().find(|s| *s < cur - 0.001).unwrap_or(0.75)
    }
}

pub const INI_NAME: &str = "Tweakinator.ini";
pub const LEGACY_JSON: &str = "ui.json";

impl Prefs {
    fn from_json_value(v: &serde_json::Value) -> Prefs {
        let d = Prefs::default();
        Prefs {
            look: v["theme"].as_str().map(Look::from_key).unwrap_or(d.look),
            scale: v["scale"].as_f64().map(|x| clamp(x, 0.75, 3.0)).unwrap_or(1.0),
            mono: v["mono_scale"].as_f64().map(|x| clamp(x, 0.8, 2.0)).unwrap_or(1.0),
            expert: v["expert_mode"].as_bool().unwrap_or(false),
            auto_check_updates: v["auto_check_updates"].as_bool().unwrap_or(true),
            skip_version: v["skip_version"].as_str().unwrap_or("").to_string(),
            last_update_check: v["last_update_check"].as_str().unwrap_or("").to_string(),
        }
    }

    fn from_ini_text(raw: &str) -> Prefs {
        let mut p = Prefs::default();
        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') || line.starts_with('[') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let k = k.trim();
            let v = v.trim();
            match k {
                "theme" => p.look = Look::from_key(v),
                "scale" => {
                    if let Ok(x) = v.parse::<f64>() {
                        p.scale = clamp(x, 0.75, 3.0);
                    }
                }
                "mono_scale" | "mono" => {
                    if let Ok(x) = v.parse::<f64>() {
                        p.mono = clamp(x, 0.8, 2.0);
                    }
                }
                "expert_mode" | "expert" => p.expert = parse_bool(v, false),
                "auto_check_updates" => p.auto_check_updates = parse_bool(v, true),
                "skip_version" => p.skip_version = v.trim_matches('"').to_string(),
                "last_update_check" => p.last_update_check = v.trim_matches('"').to_string(),
                _ => {}
            }
        }
        p
    }

    fn to_ini(&self) -> String {
        format!(
            "; PrimeCrew Tweakinator 5000 settings. This file is the app's settings; they are not stored in the registry.\n[ui]\ntheme={}\nscale={}\nmono_scale={}\nexpert_mode={}\nauto_check_updates={}\nskip_version={}\nlast_update_check={}\n",
            self.look.key(),
            self.scale,
            self.mono,
            self.expert,
            self.auto_check_updates,
            self.skip_version,
            self.last_update_check,
        )
    }

    /// Load Tweakinator.ini from `dir`. If it is missing, migrate ui.json once (and keep ui.json as a fallback).
    pub fn load_dir(dir: &std::path::Path) -> (Prefs, std::path::PathBuf) {
        let ini = dir.join(INI_NAME);
        let json = dir.join(LEGACY_JSON);
        if let Ok(raw) = std::fs::read_to_string(&ini) {
            return (Self::from_ini_text(&raw), ini);
        }
        if let Ok(raw) = std::fs::read_to_string(&json) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(raw.trim_start_matches('\u{feff}')) {
                let p = Self::from_json_value(&v);
                p.save(&ini);
                return (p, ini);
            }
        }
        (Prefs::default(), ini)
    }

    /// Missing / unreadable / garbage file => defaults (never fails).
    /// `path` may be Tweakinator.ini or the legacy ui.json; the sibling file is used as a fallback.
    pub fn load(path: &std::path::Path) -> Prefs {
        if let Some(dir) = path.parent() {
            return Self::load_dir(dir).0;
        }
        Prefs::default()
    }

    /// Always writes Tweakinator.ini (never the registry, never ui.json).
    pub fn save(&self, path: &std::path::Path) {
        let path = if path.file_name().and_then(|n| n.to_str()) == Some(LEGACY_JSON) {
            path.with_file_name(INI_NAME)
        } else {
            path.to_path_buf()
        };
        if let Some(p) = path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&path, self.to_ini());
    }
}

fn parse_bool(v: &str, default: bool) -> bool {
    match v.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => true,
        "0" | "false" | "no" | "off" => false,
        _ => default,
    }
}

/// Apply theme + zoom + mono size. Call on start and when prefs change (not every frame).
pub fn apply(ctx: &egui::Context, p: &Prefs) {
    let dark_skin = if p.look == Look::HighContrast { Skin::Hc } else { Skin::Dark };
    ctx.set_style_of(Theme::Dark, style(dark_skin, p.mono));
    ctx.set_style_of(Theme::Light, style(Skin::Light, p.mono));
    ctx.options_mut(|o| {
        o.fallback_theme = Theme::Dark; // System with no OS answer => Dark
        o.zoom_with_keyboard = false; // Ctrl +/-/0 handled by the app (stepped, persisted)
    });
    ctx.set_theme(match p.look {
        Look::System => ThemePreference::System,
        Look::Dark | Look::HighContrast => ThemePreference::Dark,
        Look::Light => ThemePreference::Light,
    });
    ctx.set_zoom_factor(p.scale);
}

/// Pick this frame's tokens from the theme actually showing.
pub fn begin_frame(ctx: &egui::Context, p: &Prefs) {
    let s = if p.look == Look::HighContrast {
        Skin::Hc
    } else if ctx.style().visuals.dark_mode {
        Skin::Dark
    } else {
        Skin::Light
    };
    NOW.with(|c| c.set(tokens(s)));
}

/// Segoe UI first (Windows UI font), then symbol/CJK fallbacks, then egui's bundled fonts.
pub fn install_fonts(ctx: &egui::Context) {
    let dir = std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts");
    let read = |f: &str| std::fs::read(dir.join(f)).ok();
    let mut fonts = egui::FontDefinitions::default();
    if let Some(b) = read("segoeui.ttf") {
        fonts.font_data.insert("w10t-ui".into(), std::sync::Arc::new(egui::FontData::from_owned(b)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, "w10t-ui".into());
    }
    for (i, f) in ["seguisym.ttf", "msyh.ttc", "YuGothM.ttc", "malgun.ttf"].iter().enumerate() {
        if let Some(b) = read(f) {
            let n = format!("w10t-fb{i}");
            fonts.font_data.insert(n.clone(), std::sync::Arc::new(egui::FontData::from_owned(b)));
            for fam in [FontFamily::Proportional, FontFamily::Monospace] {
                fonts.families.entry(fam).or_default().push(n.clone());
            }
        }
    }
    ctx.set_fonts(fonts);
}

/// Visible outline around the widget with keyboard focus.
pub fn focus_ring(ctx: &egui::Context) {
    let Some(id) = ctx.memory(|m| m.focused()) else { return };
    let Some(r) = ctx.read_response(id) else { return };
    if !r.interact_rect.is_positive() {
        return;
    }
    let k = t();
    ctx.layer_painter(r.layer_id).rect_stroke(r.interact_rect.expand(2.0), 3.0, Stroke::new(k.focus_width, k.accent), egui::StrokeKind::Outside);
}

// ---------------- building blocks ----------------

/// Limit wrap width so text stays ~12 px clear of a vertical scrollbar.
pub fn scroll_inset(ui: &mut egui::Ui) {
    let w = (ui.available_width() - 12.0).max(160.0);
    ui.set_max_width(w);
}

pub fn card<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let k = t();
    egui::Frame::new()
        .fill(k.card_fill)
        .stroke(Stroke::new(if k.high_contrast { 1.5_f32 } else { 1.0_f32 }, k.card_stroke))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
        .outer_margin(egui::Margin::symmetric(0, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.label(egui::RichText::new(title).strong().size(14.5));
                ui.add_space(2.0);
            }
            add(ui)
        })
        .inner
}

pub fn pill(ui: &mut egui::Ui, text: &str, fill: Color32, tooltip: &str) -> egui::Response {
    let k = t();
    let r = egui::Frame::new()
        .fill(fill)
        .stroke(if k.high_contrast { Stroke::new(1.5_f32, k.on_pill) } else { Stroke::NONE })
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| ui.label(egui::RichText::new(text).color(k.on_pill).small().strong()))
        .response;
    if tooltip.is_empty() {
        r
    } else {
        r.on_hover_text(tooltip)
    }
}

/// Small "(i)" marker with a plain-language explanation on hover / focus.
#[allow(dead_code)]
pub fn info(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let k = t();
    ui.add(egui::Label::new(egui::RichText::new("(i)").strong().color(k.info)).sense(egui::Sense::hover())).on_hover_text(text)
}

/// Destructive / red-labelled button, same look as the existing Revert buttons.
pub fn danger_button(text: &str) -> egui::Button<'static> {
    let k = t();
    egui::Button::new(egui::RichText::new(text.to_string()).strong().color(k.err)).stroke(Stroke::new(1.5_f32, k.err)).min_size(egui::vec2(160.0, 30.0))
}

pub fn primary_button(text: &str) -> egui::Button<'static> {
    let k = t();
    egui::Button::new(egui::RichText::new(text.to_string()).strong().size(14.5).color(k.on_primary))
        .fill(k.primary_fill)
        .stroke(Stroke::new(1.5_f32, k.primary_stroke))
        .min_size(egui::vec2(180.0, 32.0))
}

/// WCAG 2 contrast ratio.
#[cfg_attr(not(test), allow(dead_code))]
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semantic_text_is_aa_on_its_backgrounds() {
        for s in [Skin::Dark, Skin::Light, Skin::Hc] {
            let k = tokens(s);
            let v = visuals(s);
            for bg in [v.panel_fill, v.window_fill, k.card_fill, k.bar_fill, k.log_fill] {
                for fg in [k.ok, k.warn, k.err, k.info, k.muted, v.text_color()] {
                    assert!(contrast(fg, bg) >= 4.5, "{s:?} {fg:?} on {bg:?} = {:.2}", contrast(fg, bg));
                }
            }
            for p in [k.pill_ok, k.pill_warn, k.pill_err] {
                assert!(contrast(k.on_pill, p) >= 4.5, "{s:?} pill");
            }
            assert!(contrast(k.on_primary, k.primary_fill) >= 4.5, "{s:?} primary");
            assert!(contrast(k.accent, v.panel_fill) >= 3.0 && contrast(k.accent, k.card_fill) >= 3.0, "{s:?} accent");
        }
    }
    #[test]
    fn ini_roundtrip_and_json_migration() {
        let dir = std::env::temp_dir().join(format!("tweakinator-prefs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut p = Prefs::default();
        p.look = Look::Dark;
        p.scale = 1.25;
        p.expert = true;
        p.auto_check_updates = false;
        p.skip_version = "v1.6.1".into();
        p.last_update_check = "2026-11-29".into();
        let ini = dir.join(INI_NAME);
        p.save(&ini);
        let text = std::fs::read_to_string(&ini).unwrap();
        assert!(text.contains("theme=dark"));
        assert!(text.contains("auto_check_updates=false"));
        assert!(text.contains("skip_version=v1.6.1"));
        let loaded = Prefs::load(&ini);
        assert_eq!(loaded.look, Look::Dark);
        assert_eq!(loaded.scale, 1.25);
        assert!(loaded.expert);
        assert!(!loaded.auto_check_updates);
        assert_eq!(loaded.skip_version, "v1.6.1");
        // Legacy ui.json is used when the ini is missing, then migrated.
        let dir2 = dir.join("legacy");
        std::fs::create_dir_all(&dir2).unwrap();
        std::fs::write(dir2.join(LEGACY_JSON), r#"{ "theme": "light", "scale": 1.5, "mono_scale": 1.1, "expert_mode": true }"#).unwrap();
        let (migrated, path) = Prefs::load_dir(&dir2);
        assert_eq!(path.file_name().unwrap().to_str().unwrap(), INI_NAME);
        assert!(path.is_file());
        assert_eq!(migrated.look, Look::Light);
        assert_eq!(migrated.scale, 1.5);
        assert!(migrated.expert);
        assert!(migrated.auto_check_updates, "missing key defaults to on");
        // ini wins over leftover json
        std::fs::write(dir2.join(LEGACY_JSON), r#"{ "theme": "dark", "expert_mode": false }"#).unwrap();
        let again = Prefs::load(&path);
        assert_eq!(again.look, Look::Light);
        let _ = std::fs::remove_dir_all(&dir);
    }


}
