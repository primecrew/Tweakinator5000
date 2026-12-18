//! In-app Help: topic list, beginner-friendly articles (catalog-driven for tweaks),
//! circled-? marks, and the About popup.
use crate::catalog::{Cat, Level, REG, DEAD_WSUS, FW_PREFIX, FW_SERVICES, GODMODE_NAME, SECURITY_NOTE, TEMP_LIFT_REG, TEMP_LIFT_SERVICES, WIN11_BUILD};
use crate::theme;
use eframe::egui::{self, RichText};
use std::cell::Cell;

thread_local! {
    static WANT: Cell<Option<&'static str>> = const { Cell::new(None) };
}

/// Ask the UI to open Help on this topic (consumed once per frame in `App::update`).
pub fn open(id: &'static str) {
    WANT.with(|c| c.set(Some(id)));
}

pub fn take() -> Option<&'static str> {
    WANT.with(|c| c.take())
}

pub const ID_START: &str = "getting-started";
pub const ID_EXPERT: &str = "beginner-expert";
pub const ID_ACTIONS: &str = "apply-verify-revert";
pub const ID_CLEANUP: &str = "tweak-cleanup";
pub const ID_UPDATES: &str = "tweak-updates";
pub const ID_TEMP: &str = "temp-allow";
pub const ID_NOTIF: &str = "tweak-notifications";
pub const ID_WIN11: &str = "tweak-blockwin11";
pub const ID_COPILOT: &str = "tweak-copilot";
pub const ID_SPOT: &str = "tweak-spotlight";
pub const ID_STARTSEARCH: &str = "tweak-startsearch";
pub const ID_SCOOBE: &str = "tweak-scoobe";
pub const ID_GOD: &str = "tweak-godmode";
pub const ID_ONEDRIVE: &str = "onedrive";
pub const ID_OD_CHECK: &str = "onedrive-check";
pub const ID_OD_STOP: &str = "onedrive-stop";
pub const ID_OD_REMOVE: &str = "onedrive-remove";
pub const ID_THEMES: &str = "themes";
pub const ID_PS: &str = "powershell";
pub const ID_LOGS: &str = "logs";
pub const ID_UNINSTALL: &str = "uninstall";
pub const ID_LIMITS: &str = "limits";
pub const ID_OPTIONS: &str = "options";
pub const ID_LOG_GUIDE: &str = "understanding-the-log";
pub const ID_PREFLIGHT: &str = "preflight";
pub const ID_TEMPCLEAN: &str = "clean-temp-files";
pub const ID_BROWSERCACHE: &str = "clean-browser-cache";

pub const ID_PINWIN11: &str = "tweak-pinwin11";
pub const ID_EXCLUDEDRIVERS: &str = "tweak-excludedrivers";
pub const ID_PAUSEUPDATES: &str = "tweak-pauseupdates";
pub const ID_STARTLEFT: &str = "tweak-startleft";
pub const ID_TASKBARSEARCH: &str = "tweak-taskbarsearch";
pub const ID_CLASSICMENU: &str = "tweak-classicmenu";
pub const ID_TASKVIEW: &str = "tweak-taskview";
pub const ID_STARTRECO: &str = "tweak-startreco";
pub const ID_TASKBARCOMBINE: &str = "tweak-taskbarcombine";
pub const ID_ENDTASK: &str = "tweak-endtask";
pub const ID_SNAPFLYOUT: &str = "tweak-snapflyout";
pub const ID_EXPLORER: &str = "tweak-explorer";
pub const ID_EXPLORERGALLERY: &str = "tweak-explorergallery";
pub const ID_ZIPFOLDERS: &str = "tweak-zipfolders";
pub const ID_ACCOUNTNAGS: &str = "tweak-accountnags";
pub const ID_LOCALACCOUNT: &str = "tweak-localaccount";
pub const ID_INSTALL_LOCAL: &str = "install-windows-11-local-account";
pub const ID_RECALL: &str = "tweak-recall";
pub const ID_ADVERTISINGID: &str = "tweak-advertisingid";
pub const ID_BLACKTASKBAR: &str = "tweak-blacktaskbar";
pub const ID_MENUDELAY: &str = "tweak-menudelay";
pub const ID_LASTACTIVECLICK: &str = "tweak-lastactiveclick";
pub const ID_TABS: &str = "topic-tabs";
pub const ID_WIN11OVERVIEW: &str = "windows-11";
pub const ID_DESKICONS: &str = "desktop-icon-layout";
pub const ID_ICONCACHE: &str = "quick-fix-icon-cache";
pub const ID_OSS: &str = "open-source-projects";
pub const ID_UPDATER: &str = "app-updates";

pub fn id_for(c: Cat) -> &'static str {
    match c {
        Cat::Cleanup => ID_CLEANUP,
        Cat::Updates => ID_UPDATES,
        Cat::Notifications => ID_NOTIF,
        Cat::BlockWin11 => ID_WIN11,
        Cat::PinWin11 => ID_PINWIN11,
        Cat::ExcludeDrivers => ID_EXCLUDEDRIVERS,
        Cat::PauseUpdates => ID_PAUSEUPDATES,
        Cat::Copilot => ID_COPILOT,
        Cat::Spotlight => ID_SPOT,
        Cat::StartSearch => ID_STARTSEARCH,
        Cat::Scoobe => ID_SCOOBE,
        Cat::StartLeft => ID_STARTLEFT,
        Cat::TaskbarSearch => ID_TASKBARSEARCH,
        Cat::ClassicMenu => ID_CLASSICMENU,
        Cat::TaskView => ID_TASKVIEW,
        Cat::StartReco => ID_STARTRECO,
        Cat::TaskbarCombine => ID_TASKBARCOMBINE,
        Cat::EndTask => ID_ENDTASK,
        Cat::SnapFlyout => ID_SNAPFLYOUT,
        Cat::GodMode => ID_GOD,
        Cat::ExplorerThisPC => ID_EXPLORER,
        Cat::ExplorerGallery => ID_EXPLORERGALLERY,
        Cat::ZipFolders => ID_ZIPFOLDERS,
        Cat::AccountNags => ID_ACCOUNTNAGS,
        Cat::LocalAccount => ID_LOCALACCOUNT,
        Cat::Recall => ID_RECALL,
        Cat::AdvertisingId => ID_ADVERTISINGID,
        Cat::BlackTaskbar => ID_BLACKTASKBAR,
        Cat::MenuDelay => ID_MENUDELAY,
        Cat::LastActiveClick => ID_LASTACTIVECLICK,
        Cat::AiHost => ID_AIHOST,
        Cat::UnifiedMemory => ID_UNIFIEDMEMORY,
        Cat::ChromeAI => ID_CHROMEAI,
        Cat::AcroTray => ID_ACROTRAY,
        Cat::EdgePdf => ID_EDGEPDF,
        Cat::OneDrive => ID_ONEDRIVE,
    }
}

pub fn tip_for(c: Cat) -> &'static str {
    match c {
        Cat::Cleanup => "Deletes leftover Windows Update download files. Off by default. Does not change your update settings. Click for details.",
        Cat::Updates => "Turns Windows Update off so it cannot phone home or turn itself back on. This also blocks security patches. On Windows 11 this is an Expert, high-risk choice. Click for details.",
        Cat::Notifications => "Stops Windows nagging you to restart or install updates. Click for details.",
        Cat::BlockWin11 => "Keeps this PC on Windows 10 22H2 and blocks the Windows 11 upgrade. Hidden on Windows 11. Click for details.",
        Cat::PinWin11 => "Stays on the installed Windows 11 feature version (for example 25H2). Monthly quality updates stay on. On Home the pin may be ignored. Click for details.",
        Cat::ExcludeDrivers => "Stops Windows Update from bundling driver packages with quality updates. Off by default. Click for details.",
        Cat::PauseUpdates => "Unofficial setting that can let Settings pause updates for longer than five weeks. A Home-friendly fallback if a version pin is ignored. Click for details.",
        Cat::Copilot => "Removes the Copilot app, hides the taskbar button, and makes it less likely to come back. Click for details.",
        Cat::Spotlight => "Turns off lock-screen ads, tips, the news feed and widgets. Click for details.",
        Cat::StartSearch => "Stops Start search showing Bing or other web results. Local search of apps, settings and files stays on. Click for details.",
        Cat::Scoobe => "Turns off the “Let’s finish setting up your device” prompts. Click for details.",
        Cat::StartLeft => "Moves the Start button and taskbar icons to the left, like Windows 10. Windows 11 only. Click for details.",
        Cat::TaskbarSearch => "Hides the search box or icon on the taskbar. Start search and Win+S still work. Click for details.",
        Cat::ClassicMenu => "Shows the classic right-click menu first. Unofficial, and a Windows update may break it. Click for details.",
        Cat::TaskView => "Hides the Task View button on the taskbar. Win+Tab still works. Click for details.",
        Cat::StartReco => "Turns off Start recommendations and ads, and gives pinned apps more room. Windows 11 only. Click for details.",
        Cat::TaskbarCombine => "Shows a separate labelled button for each window (Never combine). Click for details.",
        Cat::EndTask => "Adds End task to a taskbar app’s right-click menu. Optional, off by default. Click for details.",
        Cat::SnapFlyout => "Turns off the maximise-button snap layouts flyout. Win+arrow still works. Optional, off by default. Click for details.",
        Cat::GodMode => "Adds a folder on your Desktop that lists almost every Windows setting in one place. Click for details.",
        Cat::ExplorerThisPC => "Opens File Explorer on This PC, uses compact spacing, and shows file extensions. Click for details.",
        Cat::ExplorerGallery => "Hides Home and Gallery in the Explorer navigation pane. Windows 11 only, off by default. Click for details.",
        Cat::ZipFolders => "Stops Explorer opening .zip files as folders. Does not delete the system Compressed Folder component. Off by default. Click for details.",
        Cat::AccountNags => "Stops Start nagging about the Microsoft account, and turns off the Windows Backup reminder toast. Click for details.",
        Cat::LocalAccount => "Stops Settings from adding a Microsoft account or switching this Windows sign-in to one. Store, Xbox and OneDrive can still sign in per app. Click for details.",
        Cat::Recall => "Turns off Recall snapshot saving and Click to Do, when those features are present. Hidden otherwise. Click for details.",
        Cat::AdvertisingId => "Turns off the advertising ID so apps can't use it to target ads at you. Windows 10 and 11. Click for details.",
        Cat::BlackTaskbar => "Makes the taskbar solid black using dark mode, the accent color on the taskbar, and no transparency. Changes your accent color; Revert puts it back. Optional, off by default. Click for details.",
        Cat::MenuDelay => "Makes menus open sooner when you hover over them (200 ms instead of 400). Takes effect after you sign out and back in. Optional, off by default. Click for details.",
        Cat::LastActiveClick => "Clicking a taskbar button opens that app’s last active window instead of the thumbnail list. Works on Windows 10; some Windows 11 builds ignore it. Optional, off by default. Click for details.",
        Cat::AiHost => "Stops the Windows AI Components Host (WSAIFabricSvc) and sets it to Manual, so it does not preload AI models into memory. Windows 11 with that service only. Optional, off by default. Click for details.",
        Cat::UnifiedMemory => "Checks whether this PC has the hidden “Memory for graphics and AI acceleration” feature and reports it. Read-only: it changes nothing. Click for details.",
        Cat::ChromeAI => "Turns off Google Chrome's AI features (AI Mode, Gemini in Chrome, the on-device AI model, Help me write and others) with Chrome's own policies. Optional, off by default. Click for details.",
        Cat::AcroTray => "Stops Adobe Acrobat's AcroTray (Acrobat Assistant) tray helper and keeps it from coming back, without changing Acrobat itself. Optional, off by default. Click for details.",
        Cat::EdgePdf => "Stops Microsoft Edge recommending itself as the default PDF viewer. Optional, off by default. Click for details.",
        Cat::OneDrive => "A guided wizard to stop OneDrive and remove it. Your files are never deleted. Click for details.",
    }
}

struct Topic {
    id: &'static str,
    title: &'static str,
    /// Static intro; registry lists and a few generated bits are appended in `body()`.
    prose: &'static str,
    cat: Option<Cat>,
}

const TOPICS: &[Topic] = &[
    Topic { id: ID_START, title: "Getting started", prose: START, cat: None },
    Topic { id: ID_EXPERT, title: "Beginner and Expert mode", prose: EXPERT, cat: None },
    Topic { id: ID_ACTIONS, title: "Apply, Verify and Revert", prose: ACTIONS, cat: None },
    Topic { id: ID_PREFLIGHT, title: "Pre-flight check", prose: PREFLIGHT, cat: None },
    Topic { id: ID_OPTIONS, title: "Apply options", prose: OPTIONS, cat: None },
    Topic { id: ID_CLEANUP, title: "SoftwareDistribution cleanup", prose: CLEANUP, cat: Some(Cat::Cleanup) },
    Topic { id: ID_UPDATES, title: "Hard Windows Update kill", prose: UPDATES, cat: Some(Cat::Updates) },
    Topic { id: ID_TEMP, title: "Temporary allow and Restore update kill", prose: TEMP, cat: None },
    Topic { id: ID_NOTIF, title: "Update notifications", prose: NOTIF, cat: Some(Cat::Notifications) },
    Topic { id: ID_WIN11, title: "Block the Windows 11 upgrade", prose: WIN11, cat: Some(Cat::BlockWin11) },
    Topic { id: ID_PINWIN11, title: "Pin to installed Windows 11 version", prose: PINWIN11, cat: Some(Cat::PinWin11) },
    Topic { id: ID_EXCLUDEDRIVERS, title: "Exclude drivers from Windows Update", prose: EXCLUDEDRIVERS, cat: Some(Cat::ExcludeDrivers) },
    Topic { id: ID_PAUSEUPDATES, title: "Extend the Pause updates slider", prose: PAUSEUPDATES, cat: Some(Cat::PauseUpdates) },
    Topic { id: ID_COPILOT, title: "Remove Copilot", prose: COPILOT, cat: Some(Cat::Copilot) },
    Topic { id: ID_SPOT, title: "Spotlight, tips, news and widgets", prose: SPOT, cat: Some(Cat::Spotlight) },
    Topic { id: ID_STARTSEARCH, title: "Remove Bing and web results from Start search", prose: STARTSEARCH, cat: Some(Cat::StartSearch) },
    Topic { id: ID_SCOOBE, title: "Turn off \"Let's finish setting up your device\" prompts", prose: SCOOBE, cat: Some(Cat::Scoobe) },
    Topic { id: ID_STARTLEFT, title: "Start button on the left", prose: STARTLEFT, cat: Some(Cat::StartLeft) },
    Topic { id: ID_TASKBARSEARCH, title: "Hide the taskbar search box", prose: TASKBARSEARCH, cat: Some(Cat::TaskbarSearch) },
    Topic { id: ID_CLASSICMENU, title: "Classic right-click menu", prose: CLASSICMENU, cat: Some(Cat::ClassicMenu) },
    Topic { id: ID_TASKVIEW, title: "Hide the Task View button", prose: TASKVIEW, cat: Some(Cat::TaskView) },
    Topic { id: ID_STARTRECO, title: "Start recommendations off, more pins", prose: STARTRECO, cat: Some(Cat::StartReco) },
    Topic { id: ID_TASKBARCOMBINE, title: "Never combine taskbar buttons", prose: TASKBARCOMBINE, cat: Some(Cat::TaskbarCombine) },
    Topic { id: ID_ENDTASK, title: "End task from the taskbar", prose: ENDTASK, cat: Some(Cat::EndTask) },
    Topic { id: ID_SNAPFLYOUT, title: "Turn off the snap layouts flyout", prose: SNAPFLYOUT, cat: Some(Cat::SnapFlyout) },
    Topic { id: ID_GOD, title: "God Mode folder", prose: GOD, cat: Some(Cat::GodMode) },
    Topic { id: ID_EXPLORER, title: "File Explorer: This PC, compact view, extensions", prose: EXPLORER, cat: Some(Cat::ExplorerThisPC) },
    Topic { id: ID_EXPLORERGALLERY, title: "Hide Home and Gallery in Explorer", prose: EXPLORERGALLERY, cat: Some(Cat::ExplorerGallery) },
    Topic { id: ID_ZIPFOLDERS, title: "Don't open .zip files as folders", prose: ZIPFOLDERS, cat: Some(Cat::ZipFolders) },
    Topic { id: ID_ACCOUNTNAGS, title: "Start account and backup nags", prose: ACCOUNTNAGS, cat: Some(Cat::AccountNags) },
    Topic { id: ID_LOCALACCOUNT, title: "Keep this a local account", prose: LOCALACCOUNT, cat: Some(Cat::LocalAccount) },
    Topic { id: ID_INSTALL_LOCAL, title: "Installing Windows 11 with a local account", prose: INSTALL_LOCAL, cat: None },
    Topic { id: ID_ADVERTISINGID, title: "Turn off the advertising ID", prose: ADVERTISINGID, cat: Some(Cat::AdvertisingId) },
    Topic { id: ID_BLACKTASKBAR, title: "Solid black taskbar", prose: BLACKTASKBAR, cat: Some(Cat::BlackTaskbar) },
    Topic { id: ID_MENUDELAY, title: "Faster menus (menu show delay)", prose: MENUDELAY, cat: Some(Cat::MenuDelay) },
    Topic { id: ID_LASTACTIVECLICK, title: "Taskbar click opens last active window", prose: LASTACTIVECLICK, cat: Some(Cat::LastActiveClick) },
    Topic { id: ID_AIHOST, title: "Stop the Windows AI Components Host preloading AI models", prose: AIHOST, cat: Some(Cat::AiHost) },
    Topic { id: ID_UNIFIEDMEMORY, title: "Memory for graphics and AI acceleration (detect only)", prose: UNIFIEDMEMORY, cat: Some(Cat::UnifiedMemory) },
    Topic { id: ID_CHROMEAI, title: "Turn off AI in Google Chrome", prose: CHROMEAI, cat: Some(Cat::ChromeAI) },
    Topic { id: ID_ACROTRAY, title: "Stop Adobe Acrobat's AcroTray tray helper", prose: ACROTRAY, cat: Some(Cat::AcroTray) },
    Topic { id: ID_EDGEPDF, title: "Stop Edge's default PDF viewer recommendation", prose: EDGEPDF, cat: Some(Cat::EdgePdf) },
    Topic { id: ID_RECALL, title: "Turn off Recall and Click to Do", prose: RECALL, cat: Some(Cat::Recall) },
    Topic { id: ID_TEMPCLEAN, title: "Clean temp files", prose: TEMPCLEAN, cat: None },
    Topic { id: ID_BROWSERCACHE, title: "Clean browser cache", prose: BROWSERCACHE, cat: None },
    Topic { id: ID_ONEDRIVE, title: "OneDrive removal wizard", prose: ONEDRIVE, cat: Some(Cat::OneDrive) },
    Topic { id: ID_OD_CHECK, title: "OneDrive: check files", prose: OD_CHECK, cat: None },
    Topic { id: ID_OD_STOP, title: "OneDrive: stop sync", prose: OD_STOP, cat: None },
    Topic { id: ID_OD_REMOVE, title: "OneDrive: remove and undo", prose: OD_REMOVE, cat: Some(Cat::OneDrive) },
    Topic { id: ID_TABS, title: "Topic tabs", prose: TABS, cat: None },
    Topic { id: ID_WIN11OVERVIEW, title: "Windows 11 in this app", prose: WIN11OVERVIEW, cat: None },
    Topic { id: ID_DESKICONS, title: "Save and restore the desktop icon layout", prose: DESKICONS, cat: None },
    Topic { id: ID_ICONCACHE, title: "Rebuild icon cache (Quick fix)", prose: ICONCACHE, cat: None },
    Topic { id: ID_OSS, title: "Recommended open-source projects", prose: OSS, cat: None },
    Topic { id: ID_UPDATER, title: "Checking for app updates", prose: UPDATER, cat: None },
    Topic { id: ID_THEMES, title: "Themes and text size", prose: THEMES, cat: None },
    Topic { id: ID_PS, title: "PowerShell fallback", prose: POWERSHELL, cat: None },
    Topic { id: ID_LOG_GUIDE, title: "Understanding the log", prose: LOG_GUIDE, cat: None },
    Topic { id: ID_LOGS, title: "Logs and saved state", prose: LOGS, cat: None },
    Topic { id: ID_UNINSTALL, title: "Uninstalling the app", prose: UNINSTALL, cat: None },
    Topic { id: ID_LIMITS, title: "Known limits and safety", prose: LIMITS, cat: None },
];

fn topic(id: &str) -> &'static Topic {
    TOPICS.iter().find(|t| t.id == id).unwrap_or(&TOPICS[0])
}

fn level_plain(l: Level) -> &'static str {
    match l {
        Level::Core => "always applied",
        Level::BestEffort => "written, but Verify may report WARN on this Windows edition",
        Level::Hard => "only when “Updates: policy values only” is off",
    }
}

fn registry_lines(cat: Cat) -> String {
    let items: Vec<_> = REG.iter().filter(|i| i.cat == cat).collect();
    if items.is_empty() {
        return String::new();
    }
    let mut s = String::from("\n\nThese registry values are set (this list comes from the same catalog the app uses, so it stays in sync):\n");
    for i in items {
        let mut extra = level_plain(i.level).to_string();
        if i.min_build >= WIN11_BUILD {
            extra.push_str(", Windows 11 only");
        }
        if i.covered_by.is_some() {
            extra.push_str(", Windows may lock this value — the matching policy is what counts");
        }
        s.push_str(&format!("\n• {}\\{} = {} ({}, {})", i.path, i.name, i.val.text(), i.val.kind(), extra));
    }
    s
}

fn body(id: &str) -> String {
    let t = topic(id);
    let mut s = t.prose.to_string();
    // Keep SECURITY_NOTE in sync with catalog.rs.
    if id == ID_UPDATES || id == ID_LIMITS {
        s = s.replace("{SECURITY_NOTE}", SECURITY_NOTE);
    }
    if id == ID_UPDATES {
        s = s.replace("{DEAD_WSUS}", DEAD_WSUS);
        s = s.replace("{FW_RULES}", &FW_SERVICES.iter().map(|n| format!("{FW_PREFIX}{n}")).collect::<Vec<_>>().join(", "));
    }
    if id == ID_TEMP {
        s = s.replace("{TEMP_REG}", &TEMP_LIFT_REG.join(", "));
        s = s.replace("{TEMP_SVC}", &TEMP_LIFT_SERVICES.join(", "));
    }
    if id == ID_GOD {
        s = s.replace("{GODMODE_NAME}", GODMODE_NAME);
    }
    if let Some(cat) = t.cat {
        s.push_str(&registry_lines(cat));
    }
    s
}

/// Circled question-mark help mark. Hover shows `tip`; click opens Help on `topic`.
/// In Expert mode the mark is a little smaller and uses the muted colour until hovered.
pub fn mark(ui: &mut egui::Ui, tip: &str, topic_id: &'static str, expert: bool) -> egui::Response {
    let k = theme::t();
    let d = if expert { 14.0 } else { 18.0 };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(d, d), egui::Sense::click());
    let hovered = resp.hovered() || resp.has_focus();
    let color = if hovered { k.info } else if expert { k.muted } else { k.info };
    let stroke_w = if k.high_contrast { 1.8 } else if expert { 1.0 } else { 1.25_f32 };
    let radius = (d * 0.40).max(5.0);
    let painter = ui.painter();
    painter.circle_stroke(rect.center(), radius, egui::Stroke::new(stroke_w, color));
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "?",
        egui::FontId::proportional(if expert { 9.0 } else { 11.0 }),
        color,
    );
    let resp = resp.on_hover_text(tip);
    if resp.clicked() {
        open(topic_id);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Help"));
    resp
}

/// Small “Help” text button that opens a topic.
pub fn link(ui: &mut egui::Ui, topic_id: &'static str) -> egui::Response {
    let k = theme::t();
    let resp = ui.add(egui::Button::new(RichText::new("Help").small().color(k.info)).frame(false));
    if resp.clicked() {
        open(topic_id);
    }
    resp.on_hover_text("Open the Help topic for this setting")
}

pub fn show_window(ctx: &egui::Context, open: &mut bool, selected: &mut &'static str) {
    if !*open {
        return;
    }
    let mut stay = true;
    egui::Window::new("Help")
        .open(&mut stay)
        .collapsible(false)
        .resizable(true)
        .default_width(920.0)
        .default_height(760.0)
        .min_width(560.0)
        .min_height(360.0)
        .show(ctx, |ui| {
            // SidePanel + remaining pane inside a Window, so the article fills the leftover space.
            // Both sides get an inner margin so topic labels and body text stay clear of the divider.
            egui::SidePanel::left("help-topics")
                .resizable(true)
                .default_width(268.0)
                .min_width(180.0)
                .frame(
                    egui::Frame::side_top_panel(ui.style()).inner_margin(egui::Margin {
                        left: 14,
                        right: 14,
                        top: 8,
                        bottom: 8,
                    }),
                )
                .show_inside(ui, |ui| {
                    ui.label(RichText::new("Topics").strong());
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().id_salt("help-topic-list").auto_shrink([false, false]).show(ui, |ui| {
                        theme::scroll_inset(ui);
                        for t in TOPICS {
                            if ui.selectable_label(*selected == t.id, t.title).clicked() {
                                *selected = t.id;
                            }
                        }
                    });
                });
            let t = topic(selected);
            egui::Frame::new()
                .inner_margin(egui::Margin { left: 14, right: 16, top: 0, bottom: 8 })
                .show(ui, |ui| {
                    ui.label(RichText::new(t.title).heading().strong());
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(8.0);
                    egui::ScrollArea::vertical().id_salt("help-body").auto_shrink([false, false]).show(ui, |ui| {
                        theme::scroll_inset(ui);
                        show_article(ui, t.id);
                    });
                });
        });
    if !stay {
        *open = false;
    }
}

pub fn show_about(ctx: &egui::Context, icon: &egui::TextureHandle, open: &mut bool) {
    if !*open {
        return;
    }
    let k = theme::t();
    let mut close = false;
    let mut stay = true;
    egui::Window::new("About Tweakinator 5000")
        .open(&mut stay)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .default_width(480.0)
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(72.0, 72.0)));
                ui.add_space(8.0);
                ui.label(RichText::new("Tweakinator 5000").heading().strong());
                ui.label(RichText::new(format!("Version {}", env!("CARGO_PKG_VERSION"))).color(k.muted));
                ui.label(RichText::new("Published by PrimeCrew Software").color(k.muted));
                ui.add_space(6.0);
                ui.hyperlink_to("github.com/primecrew/Tweakinator5000", "https://github.com/primecrew/Tweakinator5000");
                ui.add_space(8.0);
                ui.add(egui::Label::new("A conservative Windows 10 and Windows 11 tweak toolkit: nothing is applied silently, and every change can be verified or reverted.").wrap());
                ui.add_space(6.0);
                ui.add(egui::Label::new(RichText::new("Free software licensed under the GNU General Public License v3 or later (GPL-3.0-or-later). Use at your own risk — read Help > Known limits.").small().color(k.muted)).wrap());
                ui.add_space(12.0);
                if ui.add(theme::primary_button("Close")).clicked() {
                    close = true;
                }
            });
        });
    if close || !stay {
        *open = false;
    }
}

// ---------------------------------------------------------------------------
// Plain-language articles. Technical lists for tweaks are appended from REG.
// ---------------------------------------------------------------------------


const TABS: &str = "\
The main window groups tweaks into browser-style topic tabs:

• Updates — version pin, notifications, optional driver exclusion, the Pause updates fallback, and (on Windows 10, or in Expert mode on Windows 11) the hard Windows Update kill.
• Start & Taskbar — Start search, Start on the left, taskbar search, Task View, recommendations, taskbar buttons, the optional solid black taskbar and last-active-window click, and related Windows 11 desktop tweaks.
• Explorer & Desktop — God Mode, File Explorer behaviour, the optional zip-folders tweak, and the optional faster-menus tweak.
• Privacy & Clutter — Spotlight, Copilot, the advertising ID, the finish-setting-up prompt, account nags, keeping a local account, and Recall / Click to Do when those features are present.
• Cleanup — SoftwareDistribution cleanup and Clean temp files.
• Tools — Quick fixes (rebuild the icon cache), desktop icon layout save/restore, the OneDrive wizard, and the PowerShell fallback.

Cards that do not apply to the running OS are hidden entirely (for example “Block the Windows 11 upgrade” on Windows 11, or “Start button on the left” on Windows 10). Windows 11-only cards show a small “Windows 11” tag. Apply all, Verify, and the launch already-applied check skip hidden cards. Opt-in cards (off by default) are only applied when you tick them.

Apply options still apply to the whole session, not to one tab: restore point, policy-only, keep Microsoft 365, cleanup override, and the optional Explorer restart.
";

const WIN11OVERVIEW: &str = "\
This app works on Windows 10 and Windows 11. It detects Windows 11 when the OS build is 22000 or higher.

On Windows 11
• “Block the Windows 11 upgrade” is hidden. Use “Pin to installed Windows 11 version” if you want to stay on the installed feature update (for example 25H2 or 26H2) while monthly quality updates stay on.
• The official version pin is documented for Pro, Enterprise, and Education. On Home the same registry values are often ignored. The app still writes them, and warns you that the pin may have no effect. On Home, consider the Pause updates slider or (in Expert mode, high risk) the hard update kill.
• Windows 11 24H2 Home and Pro reached end of updates on 13 October 2026. Prefer installing 25H2 or 26H2. Pinning an out-of-support version does not invent security updates.
• The hard Windows Update kill still works on Windows 11 (same services, WaaSMedic lock, tasks, and firewall rules), but it also blocks monthly security patches. On Windows 11 it is offered only in Expert mode, as a high-risk choice. Temporary allow updates still lifts the no-connect / WSUS values and starts wuauserv and UsoSvc, leaves a version pin in place, leaves Medic locked, and lifts the update firewall rules so Store and WinGet can work.
• Edge and the WebView2 runtime update on their own channel. This app does not block those updates, because doing so can break other software.

On Windows 10 the Windows 11-only cards are hidden. Shared cards such as Start search, Spotlight, Copilot, Explorer, and the hard update kill stay available.

A hardware bypass (for example a Rufus install that skipped TPM or Secure Boot) does not by itself block feature updates, and Microsoft does not guarantee updates on unsupported hardware.
";

const PINWIN11: &str = "\
This tweak pins the PC to the Windows 11 feature version that is already installed (the DisplayVersion, such as 25H2 or 26H2). Feature updates to a later version are held back. Monthly quality and security updates can still install.

What it changes
• HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate: TargetReleaseVersion=1, ProductVersion=Windows 11, and TargetReleaseVersionInfo set to the DisplayVersion read at Apply time.
• The pin is recorded so Verify and Revert can see the version that was pinned.

Edition
• Officially this policy is for Pro, Enterprise, and Education. On Home, Microsoft’s policy often ignores these values. The app still writes them, and warns you that the pin may have no effect. On Home, consider the Pause updates slider or (in Expert mode, high risk) the hard update kill.

Risks
• Low if you pin a still-supported version. Pinning 24H2 on Home or Pro leaves the PC with no security updates (24H2 Home/Pro ended on 13 October 2026). An out-of-service pin can start receiving the next feature update about 60 days after end of service.
• This does not turn quality updates off. For a full freeze, the hard kill is a separate, high-risk Expert choice.
• Do not also set a feature-update deferral; Microsoft says a deferral has no effect while a pin is set.

How to undo it
• Tick this tweak and click Revert selected…. Recorded values are restored.
";

const EXCLUDEDRIVERS: &str = "\
This optional tweak stops Windows Update quality updates from including driver packages, so OEM or vendor drivers are less likely to be overwritten. It works on Windows 10 and Windows 11, including Home.

What it changes
• HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate\\ExcludeWUDriversInQualityUpdate=1.

It is off by default and is not part of Apply all unless you tick it.

Risks
• Low. You will not get driver fixes from Windows Update; install drivers from the device vendor instead.

How to undo it
• Tick this tweak and click Revert selected….
";

const PAUSEUPDATES: &str = "\
This unofficial setting can make Settings > Windows Update offer a Pause period longer than the usual five weeks, by setting FlightSettingsMaxPauseDays to 365. You still use the Pause control in Settings afterwards.

It is a Home-friendly fallback if the official version pin is ignored. On Pro it is shown in Expert mode. It is off by default and is not a substitute for a pin or a hard kill.

What it changes
• HKLM\\SOFTWARE\\Microsoft\\WindowsUpdate\\UX\\Settings\\FlightSettingsMaxPauseDays=365.

Risks
• Unofficial. A Windows Update or a monthly cumulative update can reset it. While updates are paused, security patches are delayed. Sign out or reboot if the Settings page does not refresh.

How to undo it
• Tick this tweak and click Revert selected…. Then clear any pause in Settings if one is still in effect.
";

const STARTLEFT: &str = "\
Moves the Windows 11 taskbar icons to the left, like Windows 10. Hidden on Windows 10, where the button is already on the left.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\TaskbarAl=0 (1 is centered). The same toggle is in Settings > Personalization > Taskbar > Taskbar behaviors.

After you Apply
• Restart Explorer, or it often applies immediately. The app can restart Explorer for you if you tick that Apply option; it does not restart Explorer automatically.

How to undo it
• Tick this tweak and click Revert selected…, or set Taskbar alignment back to Center in Settings.
";

const TASKBARSEARCH: &str = "\
Hides the search box or icon on the taskbar. Searching from the Start menu or Win+S still works. This is separate from “Remove Bing and web results from Start search”.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Search\\SearchboxTaskbarMode=0 (hide). 1 is icon only, 2 is the box. The same toggle is in Settings > Personalization > Taskbar > Search.

Works on Windows 10 and Windows 11. Restart Explorer to see the change (optional Apply option).

How to undo it
• Tick this tweak and click Revert selected….
";

const CLASSICMENU: &str = "\
Skips the short Windows 11 context menu and “Show more options”, showing the classic menu first.

What it changes
• Creates an empty per-user key HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32 (default value empty).
• After the November 2026 update (KB5132061), also creates HKCU\\Software\\Classes\\CLSID\\{51668040-5e31-4023-bbe3-149163bd80f1}\\InprocServer32 the same way.
• Revert removes the keys this app created. The machine-wide Classes keys are not deleted.

Risks
• Unofficial, and it may break again after a Windows update. The single-key tweak broke in November 2026; the two-key workaround was confirmed on 25H2 and may not last. If it stops working, ExplorerPatcher or Windhawk are fallbacks (see Recommended open-source projects). This card is flagged “may break”.

Restart Explorer after Apply (optional Apply option).

How to undo it
• Tick this tweak and click Revert selected….
";

const TASKVIEW: &str = "\
Hides the Task View button on the taskbar. Win+Tab still opens Task View. Works on Windows 10 and Windows 11.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\ShowTaskViewButton=0. The same toggle is in Settings > Personalization > Taskbar.

Restart Explorer to see the change (optional Apply option).

How to undo it
• Tick this tweak and click Revert selected….
";

const STARTRECO: &str = "\
Turns off “Show recommendations for tips, shortcuts, new apps, and more” in the Windows 11 Start menu, and gives the pinned-apps area more room (more pins, fewer recommendations). Hidden on Windows 10.

What it changes
• HKCU\\...\\Explorer\\Advanced\\Start_IrisRecommendations=0.
• HKCU\\...\\Explorer\\Advanced\\Start_Layout=1 (more pins; 0 is the default, 2 is more recommendations).
• On Windows 11 24H2 and later, the official HideRecommendedSection policy (HKCU\\Software\\Policies\\Microsoft\\Windows\\Explorer) is also set, which can hide the whole Recommended area. This may be ignored on Home.

Restart Explorer or sign out (optional Apply option).

How to undo it
• Tick this tweak and click Revert selected….
";

const TASKBARCOMBINE: &str = "\
Shows a separate labelled button for each window, like Windows 10 “Never combine”. Native on Windows 10, and on Windows 11 from 24H2 onward. Hidden on earlier Windows 11 builds, where this setting did not exist.

What it changes
• HKCU\\...\\Explorer\\Advanced\\TaskbarGlomLevel=2 and MMTaskbarGlomLevel=2 (other monitors). The same toggle is in Settings > Personalization > Taskbar > Taskbar behaviors > Combine taskbar buttons and hide labels = Never.

Restart Explorer or sign out (optional Apply option).

How to undo it
• Tick this tweak and click Revert selected….
";

const ENDTASK: &str = "\
Adds End task to a taskbar app’s right-click menu (Settings > System > For developers). This is a Windows 11 quality-of-life option; Windows 10 did not have it. It is off by default and is not part of Apply all unless you tick it.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\TaskbarDeveloperSettings\\TaskbarEndTask=1.

Risks
• Low. It makes it easier to close a program, including one that still has unsaved work. Usually applies immediately; otherwise restart Explorer.

How to undo it
• Tick this tweak and click Revert selected….
";

const SNAPFLYOUT: &str = "\
Turns off the maximise-button snap layouts hover flyout. Win+arrow snap still works. This is optional and closer to Windows 10 snap; it is off by default and is not required for a Windows 10-like desktop.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\EnableSnapAssistFlyout=0. The same toggle is in Settings > System > Multitasking.

How to undo it
• Tick this tweak and click Revert selected….
";

const EXPLORER: &str = "\
Opens File Explorer on This PC instead of Home (or Quick access), uses compact item spacing, and shows file extensions — a typical Windows 10-style setup. Works on Windows 10 and Windows 11.

What it changes
• HKCU\\...\\Explorer\\Advanced\\LaunchTo=1 (This PC).
• UseCompactMode=1 (tighter spacing; mainly visible on Windows 11).
• HideFileExt=0 (show extensions).
• Hidden and SuperHidden (protected operating-system files) are not changed.

Restart Explorer or reopen Explorer windows (optional Apply option).

How to undo it
• Tick this tweak and click Revert selected….
";

const EXPLORERGALLERY: &str = "\
Hides Home and Gallery in the Windows 11 Explorer navigation pane. There is no supported Settings toggle. Off by default, Windows 11 only, and not part of Apply all unless you tick it.

What it changes
• HKCU\\Software\\Classes\\CLSID\\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}\\System.IsPinnedToNameSpaceTree=0 (Home).
• HKCU\\Software\\Classes\\CLSID\\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}\\System.IsPinnedToNameSpaceTree=0 (Gallery).

Risks
• Unofficial pin flags. A Windows update can put the nodes back. Hiding Home can also hide some Quick access links. Restart Explorer after Apply.

How to undo it
• Tick this tweak and click Revert selected….
";

const ZIPFOLDERS: &str = "\
Stops File Explorer opening .zip files as folders. Double-click then uses another registered archive app, if you have one. Works on Windows 10 and Windows 11. Off by default, and not part of Apply all unless you tick it.

What it changes
• A per-user override under HKCU\\Software\\Classes\\CompressedFolder so this account no longer treats a zip file as a shell folder. The system Compressed Folder CLSID under HKLM is not deleted.
• Before Apply, the app checks whether another archive program (such as 7-Zip, NanaZip, PeaZip, WinRAR, or Bandizip) is registered. If none is found, Apply warns that you may have no way to open zip files until you install one.

Revert restores the recorded per-user values. This is reversible and does not uninstall the system zip support.

How to undo it
• Tick this tweak and click Revert selected….
";

const LOCALACCOUNT: &str = "\
Keeps this Windows sign-in a local account, by blocking Settings from adding a Microsoft account or switching a local account to one. It uses the official “Accounts: Block Microsoft accounts” policy, set to “Users can’t add Microsoft accounts” (NoConnectedUser=1). It does not use the stricter “Users can’t add or log on with Microsoft accounts” option (value 3), which would also stop existing Microsoft accounts signing in to Windows.

The card also lists the user accounts on this PC and whether each one is a local account or is linked to a Microsoft account (or a work or school account). That check is read-only.

What it changes
• HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System\\NoConnectedUser=1 (DWORD).
• Verify checks that value. Revert restores the original (recorded the first time Apply writes it). If the value was not there before, Revert deletes it.

What this blocks
• Settings > Accounts > Your info > Sign in with a Microsoft account instead (converting this Windows sign-in).
• Using Settings to add a new Microsoft account for single sign-on, or to connect a local or domain account to a Microsoft account.

What this does not block
• Accounts already linked to a Microsoft account can still sign in to Windows and still appear on the sign-in screen.
• Signing in to an app with a Microsoft account: the Microsoft Store, Xbox, OneDrive, Mail, Office and similar can still use “Microsoft apps only” / “this app only”. Those sign-ins are not the same as converting the Windows account.
• Work or school accounts (Microsoft Entra ID / Azure AD) are a different path; this policy is about Microsoft accounts.

No restart is required. Microsoft documents this policy for Windows 10 and Windows 11.

If this account is already linked
• The policy does not convert it back to a local account. Use Settings > Accounts > Your info > Sign in with a local account instead, create a user name and password, then sign in with that local account. After that, Apply this tweak so Settings cannot switch it again.
• For a clean Windows 11 install that never uses a Microsoft account, see “Installing Windows 11 with a local account”.

How the account list is built
• The app never reads the SAM database. It looks at ProfileList, the logon domain from LookupAccountSid (MicrosoftAccount, AzureAD, or this PC), GetUserNameEx for the account this app runs as, and the IdentityStore / IdentityCRL caches when they are present.
• A linked email is shown only for the account this app is running as, and only on this card. It is not written to the log.

Risks
• Low. This is the official “Users can’t add Microsoft accounts” setting, not the stricter option that blocks sign-in with existing Microsoft accounts. You can still use Microsoft apps with a per-app sign-in.

How to undo it
• Tick this tweak and click Revert selected…. The recorded original is restored; if the value was not there before, it is deleted.
";

const INSTALL_LOCAL: &str = "\
Windows 11 still supports local accounts. What has changed is the setup screens (OOBE): they push a Microsoft account, and Microsoft has been closing in-setup shortcuts. This is the situation as of December 2026. Which method works depends on the build on your install media (around 26100 is 24H2, around 26200 is 25H2), not on Home vs Pro.

The reliable way: Rufus
If you are making a USB installer, this is the primary route.
1. Download the Windows 11 ISO from Microsoft and the current Rufus (a small, free USB writer).
2. In Rufus, select the USB drive and the ISO, then click Start.
3. In the Windows User Experience dialog, tick both “Remove requirement for an online Microsoft account” and “Create a local account with username”, and type the name you want.
4. Boot from the USB drive and install as usual. Setup should land on the desktop with that local account.

The second box matters on current builds. The first option alone mainly turns on the old offline path, which newer ISOs block more often. With the user name filled in, Rufus writes a small answer file (autounattend.xml) on the stick so setup creates the account and does not ask. Rufus may not set a password; after the first sign-in, use Settings > Accounts > Sign-in options to set one.

You can also place an autounattend.xml answer file on the install USB yourself (that is what Rufus writes). That is useful for VMs or repeating the same install.

Windows 11 Pro, already in setup
On Pro, Enterprise and Education, “Set up for work or school” > Sign-in options > Domain join instead still creates a local account. This does not apply to Home.

Methods Microsoft has removed or blocked
• The old Shift+F10 command OOBE\\BYPASSNRO (the bypassnro script) was removed from Windows 11 in 2025. Do not expect it on a current ISO.
• start ms-cxh:localonly, which opened a local-user dialog for a while after that, is blocked on current builds (Microsoft announced the removal of “known mechanisms for creating a local account” in OOBE; on those builds the command just restarts setup).
• Setting the BypassNRO registry value by hand and rebooting offline has been reported to still work on some 26120 / 26220 builds, but Microsoft has said it intends to remove these bypasses. Do not rely on it for a current ISO.

Already installed with a Microsoft account
Use Settings > Accounts > Your info > Sign in with a local account instead, then Apply “Keep this a local account” in this app so Settings cannot switch it back. The card lists whether this account is local or linked.

This app cannot change setup that has already finished, and it cannot invent a local account during OOBE. It only sets the policy above after Windows is installed.
";

const ACCOUNTNAGS: &str = "\
Stops Windows 11 Start nagging about the Microsoft account, and turns off the Windows Backup reminder toast. This is a different prompt from “Let’s finish setting up your device” (that is the SCOOBE card).

What it changes
• HKCU\\...\\Explorer\\Advanced\\Start_AccountNotifications=0.
• HKCU\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings\\Windows.SystemToast.BackupReminder\\Enabled=0.

Risks
• Low. You can miss a backup reminder you actually wanted. Sign out or restart Explorer to see the Start change.

How to undo it
• Tick this tweak and click Revert selected….
";

const ADVERTISINGID: &str = "\
Turns off the advertising ID: a per-user number Windows gives apps so ad networks can recognise you across apps and show targeted ads. Nothing stops working. You may still see ads, just not ones tied to that ID. Same switch as Settings > Privacy (Privacy & security > General on Windows 11) > Let apps show me personalized ads by using my advertising ID. It is on by default in Apply all, like the other ads and suggestions cards.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo\\Enabled=0 (this account).
• HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\AdvertisingInfo\\DisabledByGroupPolicy=1 (the documented machine-wide policy; Microsoft scopes it to some editions, so Verify may show it as a warning on Home).

Risks
• Very low. Settings may show the toggle greyed out or managed once the policy is set.

How to undo it
• Tick this tweak and click Revert selected…. Recorded original values are put back.
";

const BLACKTASKBAR: &str = "\
Makes the taskbar (and Start and the notification area) solid black. This is cosmetic, off by default, and not part of Apply all. Windows 10 22H2 and Windows 11.

What it changes
• Windows (system) color mode becomes dark (SystemUsesLightTheme=0). App mode is not changed.
• Accent color on Start and taskbar is turned on (ColorPrevalence=1) and transparency is turned off (EnableTransparency=0).
• The accent color is set to black: StartColorMenu and AccentColorMenu under HKCU\\...\\Explorer\\Accent become black, and entries 4 to 6 of AccentPalette (the Start and taskbar shades) are set to black. The other palette colors are kept as they were.
• Note: this changes your current accent color (Settings > Personalization > Colors). Revert puts back the exact values that were there before, including the original palette bytes.

Good to know
• Settings does not offer pure black as an accent, so this writes the values directly. The taskbar usually turns black at once; if not, restart Explorer (optional Apply option) or sign out and back in. Windows 11 24H2 and later may keep some shades until the next sign-in.
• Picking a new accent color in Settings overwrites these values. Tick this again to re-apply.
• Title bars are not changed (the separate title-bar accent option is left alone).

How to undo it
• Tick this tweak and click Revert selected….
";

const MENUDELAY: &str = "\
Makes menus open sooner when you hover over them. Windows waits 400 ms by default; this sets 200 ms. Optional and off by default. Windows 10 and Windows 11.

What it changes
• HKCU\\Control Panel\\Desktop\\MenuShowDelay (text value) = 200. Windows reads it at sign-in, so sign out and back in to see it.

Risks
• Very low. Very small values can make submenus open when you only pass over them; 200 is a mild change.

How to undo it
• Tick this tweak and click Revert selected…. The original value (normally 400) is put back.
";

const LASTACTIVECLICK: &str = "\
Clicking a taskbar button for an app with several windows opens that app’s last active window straight away, instead of showing the thumbnail list first (you can still hover for thumbnails). Optional and off by default.

What it changes
• HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\LastActiveClick=1.

Good to know
• Works on Windows 10. This is an old undocumented setting: some Windows 11 builds ignore it, which is why Verify reports it as a warning rather than a failure. Nothing is harmed if it does nothing.
• Restart Explorer (optional Apply option) or sign out and back in to see it.

How to undo it
• Tick this tweak and click Revert selected…. The value is removed, or the original is put back.
";

const RECALL: &str = "\
Turns off Recall (local screen snapshots for later search) and Click to Do (on-screen AI actions) when those features are present. The card is hidden on a typical PC that does not have Recall or Click to Do (most machines without a Copilot+ NPU).

What it changes
• Official WindowsAI policies: HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI\\AllowRecallEnablement=0 (removes Recall; a restart is required), DisableAIDataAnalysis=1 (stops snapshot saving and can delete existing snapshots), and DisableClickToDo=1.

Risks
• Low when disabling. This tweak does not turn Recall on. A restart is needed to fully remove Recall.

How to undo it
• Tick this tweak and click Revert selected…. Recorded policy values are restored.
";

const DESKICONS: &str = "\
On the Tools tab you can save and restore the positions of icons on the desktop.

Windows only writes desktop icon positions to HKCU\\Software\\Microsoft\\Windows\\Shell\\Bags\\1\\Desktop at certain moments (when Explorer refreshes or closes). If you just moved icons, press F5 on the desktop (or right-click the desktop and choose Refresh) before you click Save, so the snapshot has the newest positions. The Tools tab shows a short reminder next to the Save button.

{IMG:deskicons-card}

Save is read-only for your desktop: it copies that same Bags\\1\\Desktop key (including IconLayouts and related values) and records the current screen resolution and monitor count. Nothing on the desktop is moved. You type the snapshot name on the card itself (there is no separate Save dialog); default names are dated (for example “Saved layout 2026-11-29 09-35”) and do not include account or computer names.

{IMG:deskicons-save}

Snapshots are stored under this account’s local app data (not in a shared machine folder).

Restore asks for confirmation, then writes the saved values back and offers an Explorer restart so the icons move. If the current screen resolution or monitor count differs from when the snapshot was saved, you get a warning first: the layout may not look right on a different display setup.

{IMG:deskicons-restore}

How to undo a restore
• Restore an earlier snapshot, or rearrange the icons by hand. This tool does not use the tweak Revert button.
";

/// In-app screenshots for the Desktop icon layout topic (PNG, decoded on first view).
struct HelpPic {
    id: &'static str,
    caption: &'static str,
    png: &'static [u8],
}

const DESKICONS_PICS: &[HelpPic] = &[
    HelpPic {
        id: "deskicons-card",
        caption: "The Desktop icon layout card on the Tools tab, with the name field, the Save button, and the F5 reminder. Save happens on this card — there is no separate Save dialog.",
        png: include_bytes!("../assets/help/deskicons-card.png"),
    },
    HelpPic {
        id: "deskicons-save",
        caption: "Name the snapshot, then click Save layout. Press F5 on the desktop first if you just moved icons.",
        png: include_bytes!("../assets/help/deskicons-save.png"),
    },
    HelpPic {
        id: "deskicons-restore",
        caption: "Restore asks for confirmation. If the screen resolution or monitor count has changed, you get a warning first.",
        png: include_bytes!("../assets/help/deskicons-restore.png"),
    },
];

fn pics_for(id: &str) -> &'static [HelpPic] {
    match id {
        ID_DESKICONS => DESKICONS_PICS,
        _ => &[],
    }
}

fn show_article(ui: &mut egui::Ui, id: &str) {
    let text = body(id);
    let pics = pics_for(id);
    if pics.is_empty() {
        ui.add(egui::Label::new(text).wrap());
        return;
    }
    let mut rest = text.as_str();
    while let Some(i) = rest.find("{IMG:") {
        let before = &rest[..i];
        if !before.trim().is_empty() {
            ui.add(egui::Label::new(before.trim_end()).wrap());
        }
        let after = &rest[i + 5..];
        if let Some(end) = after.find('}') {
            let key = &after[..end];
            if let Some(pic) = pics.iter().find(|p| p.id == key) {
                help_png(ui, pic);
            }
            rest = after[end + 1..].trim_start();
        } else {
            break;
        }
    }
    if !rest.trim().is_empty() {
        ui.add(egui::Label::new(rest).wrap());
    }
}

fn help_png(ui: &mut egui::Ui, pic: &HelpPic) {
    let k = theme::t();
    ui.add_space(14.0);
    ui.add(egui::Label::new(RichText::new(pic.caption).small().color(k.muted)).wrap());
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(k.card_fill)
        .stroke(egui::Stroke::new(if k.high_contrast { 1.5_f32 } else { 1.0_f32 }, k.card_stroke))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            match load_help_png(ui.ctx(), pic.id, pic.png) {
                Ok(tex) => {
                    let size = tex.size_vec2();
                    let max_w = (ui.available_width() - 4.0).clamp(160.0, 560.0);
                    let scale = (max_w / size.x).min(1.0);
                    ui.add(egui::Image::new(&tex).fit_to_exact_size(egui::vec2(size.x * scale, size.y * scale)));
                }
                Err(e) => {
                    ui.label(RichText::new(format!("(Help image could not be shown: {e})")).small().color(k.muted));
                }
            }
        });
    ui.add_space(14.0);
}

fn load_help_png(ctx: &egui::Context, id: &'static str, png: &'static [u8]) -> Result<egui::TextureHandle, String> {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<&'static str, egui::TextureHandle>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    CACHE.with(|c| {
        if let Some(t) = c.borrow().get(id) {
            return Ok(t.clone());
        }
        let img = image::load_from_memory(png).map_err(|e| format!("couldn't decode PNG ({e})"))?.into_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let tex = ctx.load_texture(format!("help-{id}"), color, egui::TextureOptions::LINEAR);
        c.borrow_mut().insert(id, tex.clone());
        Ok(tex)
    })
}


const ICONCACHE: &str = "\
On the Tools tab, Quick fixes are one-shot repairs. They are not tweaks: they are not part of Apply all, and there is no Verify or Revert for them. The already-applied check does not cover them.

Rebuild icon cache (missing Start tile/icons)
When to use: a pinned Start tile disappears (blank or missing) after you click it, but the app still launches from search. This is usually a ghost pin plus an icon cache glitch.

What it does
• Asks you to confirm. Explorer will restart: the taskbar and desktop may flicker, and any open File Explorer windows will close.
• Stops explorer.exe, deletes only iconcache* files in the signed-in account’s %LOCALAPPDATA%\\Microsoft\\Windows\\Explorer folder, then starts Explorer again. thumbcache* files and every other folder are left alone.
• Files that are still in use are skipped and counted; they are not treated as a hard failure. Explorer is always restarted, even if some files could not be deleted.
• The result is written to the on-screen log and the log file, and a summary uses the same Show details / Open log folder / Copy details layout as Apply.

If this app is running as a different administrator than the person signed in to Windows, it tries to rebuild the signed-in account’s cache (not the elevated account’s). A warning is shown if it has to fall back.

Ghost-pin workaround
If the tile is still missing after the cache is rebuilt: search for the app, right-click it, choose Unpin from Start (even if the tile is already gone), then Pin to Start again.

The same repair is in the PowerShell kit as scripts\\Repair-IconCache.ps1 and scripts\\Repair-IconCache.bat.

Verification
• Open Start and check the tile.
• In PowerShell: Get-ChildItem $env:LOCALAPPDATA\\Microsoft\\Windows\\Explorer\\iconcache* — new files with fresh timestamps mean the cache was recreated.
• Get-Process explorer — Explorer should be running.
";

const OSS: &str = "\
Recommended open-source tools (not bundled)

These are independent programs you can download yourself. Tweakinator does not install or bundle them. If a tool changes the same settings as this app (Windows Update, Copilot, widgets, Start search, or ads), use only one tool for those settings, or they can undo each other.

ExplorerPatcher (GPL-2.0) — https://github.com/valinet/ExplorerPatcher
Restores a Windows 10-style taskbar, Start menu, and classic right-click menu. Download only from that GitHub releases page. Turn off Smart App Control before installing, and do not install it on a PC that runs SentinelOne. Third-party antivirus may flag it because it loads into Explorer; Windows Defender no longer does. A Windows update can break Explorer until a new ExplorerPatcher release is installed.

Open-Shell (MIT) — https://github.com/Open-Shell/Open-Shell-Menu
A classic Start menu. It does not replace the Windows 11 taskbar, and it overlaps very little with Tweakinator.

Windhawk (GPL-3.0) — https://windhawk.net
A mod platform. Useful mods include Taskbar height and icon size, Classic context menu on Windows 11, Windows 11 Taskbar Styler, and Windows 11 Start Menu Styler. Mods load into Explorer and can break after a Windows update.

Win11Debloat (MIT) — https://github.com/Raphire/Win11Debloat
Removes preinstalled apps and can turn off ads, widgets, and related options. It overlaps with Tweakinator’s Copilot, Spotlight, and Start search cards. It is a good complement for app removal this app does not cover, if you do not apply the same tweaks twice.

Chris Titus WinUtil (MIT) — https://github.com/ChrisTitusTech/winutil
A large toolbox for installing apps and applying tweaks. Its update-disable options overlap and can conflict with Tweakinator’s hard update kill, including WaaSMedic protections. Do not run both update-kill methods on the same PC.

privacy.sexy (AGPL-3.0) — https://privacy.sexy
A script builder for privacy settings. Overlaps with notifications, Spotlight, and some update-related settings. Review each script before running it.

Sophia Script (MIT) — https://github.com/farag2/Sophia-Script-for-Windows
A maintained PowerShell toolkit for Windows 10 and Windows 11. Same overlap caution as Win11Debloat.

WuMgr is open source but has not had a release since 2019, so it is not recommended. StartAllBack is paid and closed source (https://startallback.com/). Winaero Tweaker, O&O ShutUp10, and Sordum Windows Update Blocker are freeware and not open source.

A classic File Explorer ribbon is not available as a native Windows 11 setting. If you need the Windows 10 ribbon, ExplorerPatcher or StartAllBack are the usual fallbacks; this app does not bundle them. A true small/short taskbar is also best done with Windhawk or ExplorerPatcher unless your Windows 11 build already has a Settings option for smaller taskbar buttons. Drag and drop to the taskbar already works natively on current Windows 11.
";


const UPDATER: &str = "\
This app can check whether a newer version is on GitHub and offer to install it. It never installs an update unless you click Update now.

Automatically check for updates
• On by default. The setting is stored in Tweakinator.ini in the same folder as the app's logs and recorded originals (C:\\ProgramData\\Win10Tweaks), not in the registry. A previous ui.json is migrated once and kept as a fallback.
• When the box is ticked, the app asks https://api.github.com/repos/primecrew/Tweakinator5000/releases/latest at most once a day, in the background, over HTTPS, with a short timeout and a User-Agent that names this app. Drafts and pre-releases are skipped. If the check fails, nothing is shown.
• Help > Check for updates… runs the same check now and shows an error if it cannot reach GitHub, or tells you that you already have the latest version.

When a newer version is found
• A non-blocking banner shows the version and the release notes, with Update now, Skip this version, and Later.
• Installed copy (the uninstaller key's InstallLocation matches this exe's folder): the matching setup.exe is downloaded to your Temp folder and its SHA256 is checked against the SHA256SUMS.txt file published with that release. If the hash matches, the installer is started (it keeps the existing install location) and this app closes. Settings in Tweakinator.ini and the recorded originals in state.json are not touched.
• Portable copy: the win64 zip is downloaded and verified the same way, then the running exe is renamed to .old and replaced. The new copy is started, and the .old file is deleted the next time the app starts. If the folder is not writable, the releases page is opened instead and nothing is overwritten.

The hard Windows Update kill does not block this. Its firewall rules apply only to Windows Update services (wuauserv, UsoSvc, WaaSMedicSvc, uhssvc). This app's GitHub check uses ordinary HTTPS and is not one of those services.

If you click Update now while an Apply is running, or while a Clean temp files pass is still in progress, the update waits until that work finishes.

You can turn the automatic check off at any time under Options. This app sends no telemetry.
";

const START: &str = "\
Tweakinator 5000 is a small, offline toolkit for Windows 10 and Windows 11. It is meant to be shared with trusted friends, so it is deliberately cautious.

Tweaks are grouped into topic tabs (Updates, Start & Taskbar, Explorer & Desktop, Privacy & Clutter, Cleanup, and Tools). Cards that do not apply to the Windows version that is running are hidden. Windows 11-only cards show a small tag. Apply all still covers every visible, default-on tweak across all tabs, and skips hidden cards and tweaks that are already applied.

Nothing on your PC is changed until you tick the tweaks you want, click Apply, read the list of exact changes, and confirm. Verify is always read-only: it only reports whether each setting is in place. Revert puts recorded originals back.

The app asks for Administrator rights (a UAC prompt) when you start it. Apply, Revert, Temporary allow, and the OneDrive wizard need that. If the header says you are not elevated, right-click the exe and choose Run as administrator.

This app sends no telemetry. The only optional network use is an HTTPS check of GitHub Releases for a newer version of this app (off if you untick Automatically check for updates). The hard Windows Update kill does not block that check.

A typical first use:

1. Leave Beginner mode on (Expert mode is off by default, under Options in the menu).
2. When the app opens it looks (read-only) at which tweaks are already in place and unticks them, with an “Already applied” tag. Tick only the tweaks you actually want. SoftwareDistribution cleanup is off by default — leave it off unless you know you need it.
3. Leave “Create System Restore point before Apply” ticked.
4. Click Apply selected…, read the list, and confirm. If you chose the Windows Update kill, you must also tick that you understand security patches will be blocked.
5. Before anything is written, Apply shows a pre-flight check of this PC (administrator, UAC, antivirus, a pending reboot, and whether this is Windows 10 or 11). It only reports; it never changes those settings.
6. After Apply, a short summary tells you how many changes were made, how many were already done, and whether anything actually failed. If there were no real problems, it says “Everything worked.” A real problem names the tweak and the item (with Show details for the raw message, and Open log folder / Copy details). Reboot, then click Verify.
7. Click Verify (read-only) and read the log. PASS is good. FAIL means something did not stick. WARN is often expected on Windows 10 Pro for a few policies. In the log, a line that mentions “Access denied” and is tagged SET is normal — Windows resisted and the app handled it. Only red ERROR lines need attention.

Circled question marks next to settings show a short explanation when you hover them. Click a mark, or a Help link, to open the matching topic here. Press F1 any time to open this Help window.

If the header warns that the app is running as a different account than the person signed in to Windows, per-user tweaks (and the OneDrive wizard) would affect the wrong account. The wizard is locked in that case. Close the app and start it again while signed in as that person, using an administrator account for them.
";

const EXPERT: &str = "\
Beginner mode is the default, and it is the right choice for most people.

In Beginner mode the OneDrive wizard starts with a welcome screen, explains each step in plain language, and shows extra tips. Circled question marks next to settings are a little larger and easier to see.

Expert mode is a toggle under Options in the menu bar. It is off by default, and your choice is saved in C:\\ProgramData\\Win10Tweaks\\ui.json.

In Expert mode the OneDrive wizard skips the welcome screen and the long explanations, and shows technical detail such as registry paths, attrib flags and file counts. Circled question marks are still there, but they are smaller and quieter.

Expert mode does not weaken safety. The files check that gates the OneDrive wizard, every confirmation dialog, the account-mismatch lock, and Apply / Verify / Revert all stay exactly the same.
";

const ACTIONS: &str = "\
Apply, Verify and Revert are the three main actions. They only touch the tweaks you have ticked, except for “Apply all” / “Revert all”. Apply all covers every topic tab, but skips cards that are hidden on this Windows version, opt-in cards you have not ticked (for example SoftwareDistribution cleanup, or “Don’t open .zip files as folders”), and tweaks that are already applied. Verify and the launch check also skip hidden cards.

Already applied check (read-only)
• When the app opens, after every Apply or Revert, and whenever you click Re-check, the app runs the same read-only checks as Verify for each tweak, in the background. The window stays usable and each tweak shows “Checking…” until it is done. Nothing is ever written during this check.
• A tweak that is fully in place is unticked and tagged “Already applied”. A tweak that is only partly in place stays ticked and is tagged “Partly applied”, so Apply can finish the job. The tag lists what is not in place (hover for the same detail).
• You are still in charge. Tick an “Already applied” tweak again to apply it again, or to revert it (Revert selected only acts on ticked tweaks; Revert all still covers everything). A box you tick or untick yourself is left alone by the check until the next Apply or Revert, or until you click Re-check.
• Apply all skips tweaks that are already applied and says how many in the confirmation window. Apply selected does what is ticked.
• SoftwareDistribution cleanup and Clean temp files are actions, not settings, so they get no tag and behave as before. Windows 11-only values are not checked on Windows 10, so they never make a tweak “Partly applied”.
• Some checks need Administrator rights (installed apps, firewall rules). If a check cannot be read, the tweak is tagged “Status unknown” instead of guessing, and is left as it was. Starting the app as Administrator gives the full check.
• After a restart, Windows Update or a Store update may have put settings back. Click Re-check (or Verify) to see what came back.

Apply
• Shows a confirmation window with a read-only pre-flight check of this PC, then a list of every change that will be made (registry values, plus extra steps such as services or tasks).
• When Apply (or Revert, or Restore update kill) finishes, a summary shows changes made, already done, and real problems, plus what to do next (reboot, then Verify). If there were no real problems, it says “Everything worked.” Each real problem names the tweak and the specific item in plain words, in Beginner and Expert mode (for example “Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA)”), plus a short hint when the cause is known. Click Show details for the raw technical text (open by default in Expert mode). Open log folder opens C:\\ProgramData\\Win10Tweaks\\Logs; Copy details puts the list, including that raw text, on the clipboard.
• By default a System Restore point is created first. If that box is ticked and the restore point cannot be created, Apply stops and nothing else is written.
• The Windows Update kill also requires an “I understand” tick, because it blocks security and ESU patches.
• Apply all lists every tweak that is not already applied (the OneDrive wizard is never part of Apply all) and needs a second confirmation tick.
• Every change is logged as old → new, and originals are recorded once in state.json so Revert can put them back.

Verify
• Read-only. It changes nothing.
• Reports PASS, FAIL or WARN for every setting, including the hard update-kill checks (services, no-connect policies, the WaaSMedicSvc and wuauserv key locks, and firewall rules). An unread firewall rule or key ACL is reported as unknown, not as missing. If a service Start was applied and later changed, Verify notes that Windows reset it after Apply.
• Use it after Apply, after a Windows update, and any time you want to see whether something has come back.

Revert
• Restores the originals recorded in state.json (or, if nothing was recorded, removes the values this app wrote / returns services and tasks to stock Windows 10 22H2 defaults).
• Cleanup cannot be meaningfully reverted: deleted cache files stay deleted, so it is left out of Revert selected / Revert all.
• Revert cannot reinstall an app it removed (for example Copilot). Use the Microsoft Store for that, after Temporary allow if the update kill is still on.
• OneDrive is not part of Revert all. Use Undo inside the OneDrive wizard instead.

Nothing runs silently. If a confirm window is open, or a job is already running, Apply and Revert wait.
";

const OPTIONS: &str = "\
These options sit in the Options card (and Expert mode is also under Options in the menu). They affect the next Apply, or how the wizard behaves.

Create System Restore point before Apply (recommended)
• On by default. Apply creates a restore point first and aborts if that fails while the box is ticked. It does not touch your files.

Updates: policy values only (leave services/tasks)
• A conservative form of the update kill. It writes the basic policy values (no automatic updates, no auto-reboot, hide Check for updates, Store AutoDownload) but does not apply the no-phone-home policies, does not disable services or tasks, and does not add firewall rules. Use this only if you want a lighter touch. Verify skips the hard-kill checks in this mode.

Copilot: keep Microsoft 365 (OfficeHub) app
• By default, removing Copilot also removes the Microsoft 365 (OfficeHub) app. Tick this to leave that app installed.

Cleanup: run even if a reboot is pending (not recommended)
• SoftwareDistribution cleanup normally refuses to run if a reboot is pending or TrustedInstaller is busy. This override lets it run anyway. Leave it off unless you know why you need it.

Expert mode is described in “Beginner and Expert mode”.
";

const CLEANUP: &str = "\
SoftwareDistribution cleanup is optional and unticked by default. It is a disk-cleanup step, not an update setting.

What it does
• Stops the wuauserv and BITS services temporarily.
• Deletes only these items under C:\\Windows\\SoftwareDistribution: the Download folder’s contents, PostRebootEventCache.V2, and ReportingEvents.log.
• Restarts whichever of those services were running.

What it does not do
• It never touches DataStore (the Windows Update database).
• It does not change update policies, services’ start types, or the update kill.

Risks
• It refuses to run if a reboot is pending or TrustedInstaller is running, because interrupting an install can leave Windows Update in a bad state. The “run even if a reboot is pending” override exists but is not recommended.
• Deleted cache files cannot be brought back by Revert. That is why this tweak is left out of Revert selected and Revert all. Windows can download updates again later if updates are allowed.

When you might want it
• The Windows Update download cache has grown large, or a failed update left junk in Download.

How to undo it
• You can’t restore the deleted files. If you only wanted to free disk space, you are done. Your other tweaks are unchanged.
";

const UPDATES: &str = "\
“Kill Windows Update hard” turns Windows Update off so it cannot quietly phone home, re-enable itself, or keep nagging you. This is a strong change. Read the risks before you apply it.

Why you might want it
• You want this PC to stay as it is, without automatic OS updates, Store updates, or Windows Update turning itself back on.

What it changes (when “policy values only” is off)
• Policies that disable automatic updates, disable auto-reboot with a user logged on, hide Check for updates, and set Store AutoDownload to 2 (do not automatically download).
• No phone home: DoNotConnectToWindowsUpdateInternetLocations and DisableWindowsUpdateAccess. Microsoft documents that both of these only apply when an intranet update server is set, so WUServer and WUStatusServer are pointed at {DEAD_WSUS} (a local address that serves nothing) and UseWUServer is turned on. Delivery Optimization is set to mode 99.
• Services wuauserv, UsoSvc, WaaSMedicSvc and uhssvc (if installed) are set to Disabled and stopped. The app then takes ownership of the WaaSMedicSvc and wuauserv service registry keys only — never a file or binary — and adds a deny entry so SYSTEM cannot change values on those keys (Windows may show that deny as DC, which is the same as KEY_SET_VALUE / 0x2). Administrators keep full control, so Temporary allow can still write Start. The original owner and permissions are saved the first time only; a lock already in place is skipped and is never recorded as the original. If a recorded original is already the lock, Revert restores a standard SYSTEM-owned service-key ACL instead. SoftwareDistribution cleanup, if you run it in the same Apply, happens first and does not restart wuauserv or change Start when the kill is in force.
• Scheduled tasks under WaaSMedic, UpdateOrchestrator and WindowsUpdate are disabled. If Windows refuses the change even for an administrator, a temporary SYSTEM helper task is used, then removed.
• Outbound firewall rules block those update services: {FW_RULES}. They are scoped to those Windows Update services (and their binaries) only. They do not block this app from checking GitHub for its own updates, and they do not block ordinary HTTPS. The app looks the rules up with the Windows firewall COM interface, then netsh if needed. If a query is access-denied, Verify reports the rule as unread (unknown), not as missing.

If you tick “Updates: policy values only”, only the basic policy values are written. The no-phone-home policies, services, tasks, key lock and firewall rules are skipped.

Risks
• {SECURITY_NOTE}
• Side effects can include a blank Settings > Windows Update page, no Features on Demand / .NET 3.5 installs, and no Microsoft Store app installs or updates until you use Temporary allow.
• A manual .msu or a repair install / in-place upgrade can undo the kill (it rewrites services, tasks and the locked service keys). The SYSTEM-deny entry on those keys can also make a manual cumulative update fail. Revert the Updates tweak before you install updates by hand, then re-apply the kill if you still want it.
• If Verify later says a service Start was reset after Apply, Windows (servicing or an update remediation component) wrote Start back. Re-apply the Updates tweak; the wuauserv key lock is meant to stop that.
• This app is unsigned, so SmartScreen may warn you, and the toolkit has not been tested on a real Windows PC yet.

How to undo it
• Tick this tweak and click Revert selected… (or Revert all…). That restores recorded policies, service start types, the WaaSMedicSvc and wuauserv key owner and permissions, tasks, and it deletes the firewall rules.
• To update Store apps for a short time without a full revert, use Temporary allow updates, then Restore update kill.
";

const TEMP: &str = "\
Temporary allow updates lifts just enough of the hard update kill so the Microsoft Store (and WinGet’s msstore source) can update apps such as PowerToys or ChatGPT. It is not a full revert.

What it lifts
• The no-connect and dummy-server policies ({TEMP_REG}).
• The Win10Tweaks-NoWU-* firewall rules.
• The wuauserv and UsoSvc services ({TEMP_SVC}).

What stays in place
• Automatic OS updates stay off (NoAutoUpdate remains).
• WaaSMedic stays disabled and locked.
• Delivery Optimization mode, update tasks, and uhssvc are not lifted.
• Copilot, Spotlight and the Windows 11 block are not touched.

Durations
• Until you click Restore update kill, or 30, 60 or 120 minutes.
• A timed allow registers a one-shot SYSTEM task (\\Win10Tweaks\\Win10Tweaks-RestoreWUKill) that runs this app with --restore-wu-kill, even if the window is closed. When the app is installed, that task points at the installed exe. A portable run stages a copy at a fixed Program Files path so SYSTEM never runs a user-writable file.
• State is stored in C:\\ProgramData\\Win10Tweaks\\tempallow.json. A red banner and a countdown show while the allow is active.

Restore update kill
• Re-applies the Updates tweak the same way Apply does (policies, forced services including WaaSMedic, tasks, firewall, no-phone-home), then clears the timer task and any staged portable copy. It never deletes the installed exe.

Tips
• WinGet packages from the winget source often update without lifting the kill. Microsoft Store / msstore apps need Temporary allow.
• If a timer is still running, click Restore update kill before you uninstall the app, because the timer runs the installed exe.

How to undo it
• Click Restore update kill, or wait for a timed allow to expire (the app will restore it if it is open; otherwise the SYSTEM task will).
";

const NOTIF: &str = "\
This tweak stops Windows Update from nagging you with restart and update notifications. It does not by itself turn updates off — use the Windows Update kill for that.

What it changes
• Policies that set the update notification level so balloons and restart nags are suppressed.
• The “Let’s finish setting up your device” (SCOOBE) prompts are a separate card, not part of this tweak.
• The USO_UxBroker scheduled task, which is used for some update UI prompts, is disabled.

Risks
• You may not see a reminder when an update (if updates are allowed) wants a restart. That is the point of the tweak.

How to undo it
• Tick this tweak and click Revert selected…. Recorded policy values and the USO_UxBroker task are restored.
";

const WIN11: &str = "\
This tweak pins the PC to Windows 10, version 22H2 (the final Windows 10 release) and blocks a Windows 11 upgrade offer. It is hidden when the app is running on Windows 11; use “Pin to installed Windows 11 version” instead.

What it changes
• TargetReleaseVersion is turned on, ProductVersion is set to Windows 10, and TargetReleaseVersionInfo is set to 22H2.
• DisableOSUpgrade is set in Windows Update policy and in the Store policy.
• AllowOSUpgrade is set to 0.

Why you might want it
• You want to stay on Windows 10 and not be offered or pushed to Windows 11.

Risks
• You will not receive a Windows 11 upgrade through Windows Update (which is the goal). This does not by itself block all Windows 10 quality updates — the hard update kill does that.

How to undo it
• Tick this tweak and click Revert selected…. The recorded policy values are restored.
";

const COPILOT: &str = "\
This tweak removes the Copilot app and sets policies so it is less likely to come back.

What it changes
• The taskbar Copilot button is hidden (ShowCopilotButton=0), and the Edge Copilot sidebar is turned off.
• TurnOffWindowsCopilot is still written as a best-effort legacy policy. It does not control the standalone Microsoft Copilot app on Windows 11 25H2/26H2, so this tweak also removes that app. The old policy alone is not enough.
• Running Copilot processes are stopped.
• The Microsoft.Copilot app is removed for all users and as a provisioned package. Unless you tick “Copilot: keep Microsoft 365 (OfficeHub) app”, the Microsoft 365 (OfficeHub) app is removed the same way.
• A Deprovisioned key is written so a later Windows or Store update is less likely to put Copilot back.

Risks
• Copilot (and, unless you opted out, the OfficeHub app) will be gone. Revert cannot reinstall those apps — you would use the Microsoft Store, after Temporary allow if the update kill is on.
• A later cumulative or Store update can sometimes put values back. If that happens, run Verify and Apply again (it is safe to re-apply).

How to undo it
• Tick this tweak and click Revert selected… to restore the policy values. Then, if you want the app itself back, install it from the Microsoft Store.
";

const SPOT: &str = "\
This tweak turns off Windows Spotlight on the lock screen, suggestion tips, the news feed, and widgets.

What it changes
• Per-user Content Delivery Manager values that control rotating lock-screen pictures, fun facts, and suggested apps and tips.
• CloudContent policies for Spotlight and consumer features. Microsoft scopes several of these to Enterprise and Education. On Windows 10 Pro the Content Delivery Manager values do the real work, and Verify may report WARN on those CloudContent policies — that is expected.
• Policies and settings for news and interests, widgets (including the taskbar widgets button), and search highlights (including the per-user IsDynamicSearchBoxEnabled value). The Windows 11-only widgets values are skipped on Windows 10, with no error. The reliable switch for Widgets is the AllowNewsAndInterests policy. The per-user TaskbarDa value is often locked by Windows (UCPD.sys on 24H2 and later) and is not treated as a failure if the policy is already in place.

Risks
• The lock screen will no longer show Spotlight pictures and tips. The news/widgets flyout and the widgets button are turned off.
• There is no documented registry switch for the Windows 10 lock-screen Weather / Daily Wonder cards (2025 and later). A one-time manual fix: Settings > Personalization > Lock screen → set Background to Windows spotlight → set the status/widget app to None → set Background back to Picture.
• Some values can come back after a cumulative update. Verify, then re-apply if needed.

How to undo it
• Tick this tweak and click Revert selected…. Recorded values are restored. You may also want to revisit Settings > Personalization > Lock screen.
";

const STARTSEARCH: &str = "\
This tweak stops Start search (and the taskbar search box) showing Bing or other web results and web suggestions. Searching for apps, settings and files on this PC still works. The Windows Search service and indexing are not turned off.

What it does
• Turns off web results and Bing suggestions in Start / taskbar search.
• Uses the usual, documented or widely used registry settings (listed below). On Windows 11 it also turns off the “let search apps show results” / web-search toggle.
• Search highlights (the rotating pictures and tips in the search flyout) are already handled by the Spotlight, news and widgets card (EnableDynamicContentInWSB). They are not written again here.
• AllowCloudSearch is deliberately not set: that policy would also hide OneDrive and SharePoint cloud files from Search, and this tweak is only about web results.

What you lose
• Start search will no longer offer Bing or other internet results, or web suggestions as you type. It will not send those queries to the web through Search.
• File Explorer’s search box may also stop showing recent-query suggestions (that is what DisableSearchBoxSuggestions officially does). Searching files in Explorer still works.

What stays
• Local search of apps, settings and files on this PC.
• The Windows Search service (WSearch) and the search index.

After you Apply
• Sign out, or restart Explorer, to see the change. The app does not restart Explorer for you.

How to undo it
• Tick this tweak and click Revert selected… (or Revert all). Recorded values are restored; values this app added are removed.

This works on Windows 10 and Windows 11. Windows 11-only values are skipped on Windows 10.
";

const SCOOBE: &str = "\
This tweak turns off the “Let’s finish setting up your device” prompts (also called SCOOBE — Suggested Consent for Out of Box Experience). Those screens appear after sign-in or after an update and push Microsoft account, OneDrive, Microsoft 365, and other setup suggestions. This works on Windows 10 and Windows 11.

What it does
• Turns off the per-user “Suggest ways I can finish setting up my device” setting (ScoobeSystemSettingEnabled).
• Turns off the related “Windows welcome experience” content after updates (SubscribedContent-310093Enabled).
• Related Settings suggestion values (SubscribedContent-338389, 338393, 353694, 353696) stay on the Spotlight, news and widgets card. They are not written again here.
• Search highlights stay on the Spotlight card as well.

What you lose
• Windows will no longer nag you with “Let’s finish setting up your device” or the post-update welcome experience. You can still open Settings and set those things up yourself if you want them.

After you Apply
• If the prompt is already on screen, dismiss it. It should stay away after a sign-out, or the next time Windows would have shown it. The app does not restart Explorer or sign you out.

How to undo it
• Tick this tweak and click Revert selected… (or Revert all). Recorded values are restored; values this app added are removed.
";

const GOD: &str = "\
God Mode is a built-in Windows feature, not a hidden hack. This tweak just creates the special folder on the signed-in account’s Desktop.

What it does
• Creates a folder named {GODMODE_NAME} on the Desktop of the account that is running this app.
• Opening it shows a long, grouped list of Control Panel and settings links.
• Verify and the launch check treat God Mode as already present if any folder on your Desktop or the Public Desktop (C:\\Users\\Public\\Desktop) is named exactly {ED7BA470-8E54-465E-825C-99712043E01C}, or ends with that ID after a dot (for example God Mode.{ED7BA470-8E54-465E-825C-99712043E01C}), regardless of capital letters. If one is already there, Apply does not create a second folder.

Risks
• This is low risk. It is only a folder with a special name. You can delete the folder in File Explorer any time.
• If the app is running as a different administrator than the person signed in to Windows, the folder is created on the elevated account’s Desktop, not theirs. The header warns you when that happens.

How to undo it
• Tick this tweak and click Revert selected…. Revert removes only the folder this app created (the one recorded in state.json). A God Mode folder you made yourself is left alone. You can also delete the folder in File Explorer.
";

const ONEDRIVE: &str = "\
The OneDrive removal wizard is a separate, guided flow. It is never part of Apply all or Revert all. Your files are never deleted. The OneDrive folder stays on this PC as an ordinary folder.

Use it when you want to stop using OneDrive on this PC and take the app off, without losing the files that are already here.

The wizard has three steps:

1. Check files — a read-only scan. It looks for known folders (Desktop, Documents, Pictures, and also Music, Videos, Downloads) that still point into OneDrive, and for cloud-only files (Windows attributes that mean “content is not on this PC”). Next stays off while a known folder is inside OneDrive or any file is cloud-only, unless you explicitly skip the check (with a warning and a required tick). A mismatch between the elevated account and the signed-in user can never be overridden; the wizard is locked.
2. Stop sync — you unlink this PC in OneDrive yourself. Then, after a confirm, the app closes OneDrive, removes its “run at sign-in” entry, and disables OneDrive scheduled tasks. All of that is recorded for Undo.
3. Remove — after a warning and a required tick: optional restore point, uninstall the app, write block policies, optionally hide the Explorer side-bar entry and stop new user accounts getting OneDrive. Then a finish screen explains Undo and asks you to restart.

Helpers on the check step: Open OneDrive, open the folder, Download all files to this PC (asks OneDrive to keep a local copy of every file), and Copy my folders back (copy only, never deletes; name conflicts are skipped and logged).

See the next topics for a step-by-step walkthrough, and “OneDrive: remove and undo” for how to put things back.

Tips
• Make sure you know your Microsoft account password before you start, in case you later want files that only live at OneDrive.com.
• Run the app as the person who uses the PC. If the header says it is running as a different account, the wizard stays locked on purpose.
";

const OD_CHECK: &str = "\
Step 1 makes sure your files are actually on this PC before anything else happens. Checking changes nothing.

What the scan looks at
• Whether OneDrive is installed and running, and which account is linked.
• Your OneDrive folders.
• Whether Desktop, Documents, Pictures (and Music, Videos, Downloads) still point into OneDrive.
• How many files are cloud-only — placeholders whose content is only online. The app recognises the Windows attributes for “offline”, “recall on open” and “recall on data access”.
• OneNote-style web-link files, which live only online. If you use OneNote, open each notebook and use File > Export to save a copy here.

What you can do
• Open OneDrive (started as you, not as Administrator) and open your OneDrive folder in File Explorer.
• Download all files to this PC — after you confirm, the app asks OneDrive to “Always keep on this device” (attrib +P -U on each OneDrive folder) and then watches the cloud-only count. You need internet, free disk space, and OneDrive running.
• Copy my folders back — after you confirm, it copies Desktop / Documents / Pictures (and any other known folder still inside OneDrive) out to your normal user folders. It never moves or deletes anything from OneDrive. Files with the same name already in the destination are skipped and listed in the log. Folders that still have cloud-only files are skipped; download those first.
• The best way to take Desktop / Documents / Pictures out of OneDrive is often OneDrive’s own “Manage backup”: cloud icon near the clock > gear > Settings > Sync and backup > Manage backup, then choose to keep the files on this PC. Come back and click Check again.

The gate
• Next: Stop sync stays off while a known folder is still inside OneDrive or any file is still cloud-only.
• Beginners who are sure their files are safe somewhere else can skip that files check only through a separate warning with a required tick.
• If the app is running as the wrong Windows account, that is a hard block and cannot be skipped.

When the scan says all files are on this PC and no known folder is inside OneDrive, you can go on.
";

const OD_STOP: &str = "\
Step 2 stops OneDrive syncing on this PC. Your files stay exactly where they are.

Unlink this PC (you do this in OneDrive)
1. Click the OneDrive cloud icon near the clock (or press Open OneDrive in the wizard).
2. Click the gear, then Settings.
3. Open the Account tab and click Unlink this PC, then Unlink account.
4. Close the OneDrive sign-in window that appears. Don’t sign in again.

Unlinking only disconnects this PC. Your files stay on this PC and online at OneDrive.com. Click Check again afterwards. You can go on even if an account still shows as linked; removing OneDrive works either way.

Stop OneDrive now
• After a confirm (and an optional restore point), the app closes OneDrive, removes its “start when I sign in” entry, and disables scheduled tasks whose names start with OneDrive. Every change is recorded so Undo can put it back.
• Your files are not touched.

Then click Next: Remove, or Back if you want to return to the files check.
";

const OD_REMOVE: &str = "\
Step 3 uninstalls OneDrive and turns on Windows settings that stop it syncing or coming back. Your files in the OneDrive folder are not deleted.

You will be asked to confirm, and you must tick that you understand and that your files are safe.

What Remove does
• Optionally creates a System Restore point first.
• Closes OneDrive, removes the Run entry, and disables OneDrive tasks (the same as Stop, in case that was skipped).
• Uninstalls the app. It uses the registered uninstaller if present (per-user or all-users), otherwise the OneDriveSetup.exe in your user folder, then Program Files with /allusers, then the copy in System32 or SysWOW64, and only then winget as a last resort.
• Writes block policies so OneDrive cannot sync or quietly back up your folders again (Prevent the usage of OneDrive for file storage, block Known Folder Move opt-in, and prevent network traffic before sign-in, plus DisablePersonalSync for this user).
• Removes a leftover OneDriveSetup Run entry if present.
• Optionally stops new user accounts on this PC from getting OneDrive (edits the Default user hive, then unloads it).
• Optionally hides OneDrive from the File Explorer side bar.
• Every change is saved so Undo can put it back.

Afterward
• Please restart the PC to finish.
• The OneDrive folder is now an ordinary folder. You can delete it yourself later, once you are sure you have everything.
• To use OneDrive again later: click Undo OneDrive removal in this wizard, then install OneDrive from Microsoft and sign in. Undo restores every recorded setting, startup entry, task, side-bar entry and default-user value. It does not reinstall the OneDrive app, and it does not move folders back into OneDrive.

Verify (read-only) in the wizard footer shows the current OneDrive state in the log and changes nothing.
";

const THEMES: &str = "\
You can change the look of the app from the View menu, under Theme:

• System — follows Windows, and falls back to Dark if Windows does not say.
• Dark
• Light
• High contrast — black backgrounds, white text, yellow accents, thicker focus rings.

Text size (75% to 300%) is in the header, and also via Ctrl + / − / 0 or Ctrl+wheel. The log has its own font size control. The theme, text size, log size and Expert mode are saved in C:\\ProgramData\\Win10Tweaks\\ui.json so they come back next time.
";

const POWERSHELL: &str = "\
If you cannot use the GUI, the same tweaks are available as PowerShell.

From this app
• File > Copy PowerShell script (or the button in the PowerShell fallback card) puts a self-contained script for the currently ticked tweaks on the clipboard. Paste it into an elevated PowerShell window. This pasted script does not record originals, so it is a poor way to undo — use the app’s Revert, or the exported kit’s Revert-Tweaks.ps1.
• Copy Apply-All-Tweaks.ps1 copies the kit’s apply script. That script expects the scripts\\ folder beside it; use Export PS kit if you need the whole set.
• Export PS kit next to exe writes the full kit (apply / verify / revert, plus the individual scripts, including Temporary allow and Remove-OneDrive) into a Win10Tweaks-PowerShell folder.

From the kit
• Double-click Apply-All-Tweaks.cmd for a UAC prompt, or run the scripts from an elevated PowerShell window. -WhatIf is a dry run.
• scripts\\Set-UpdateWindow.ps1 -Allow / -Restore is Temporary allow / Restore kill (the script has no timer).
• scripts\\Remove-OneDrive.ps1 is the wizard’s script equivalent (a read-only check by default).
• scripts\\Repair-IconCache.ps1 (and scripts\\Repair-IconCache.bat) rebuilds the icon cache for a missing Start tile. It is a one-shot repair, not part of Apply-All-Tweaks.ps1.

The PowerShell kit and the GUI share the same state.json format and the same setting paths.
";

const TEMPCLEAN: &str = "\
Clean temp files frees disk space by deleting leftover temporary files. Programs and installers put files in a temp folder while they work and often forget to delete them. Over months this can add up to gigabytes.

It is its own card on the main window. It is not a tweak, and it is never part of Apply all.

How it works
1. Click Scan temp files. This is read-only. It counts the files that could be cleaned and how much space they use, for example “4,812 files, 2.3 GB can be cleaned”.
2. Click Clean temp files…, read the confirm window, tick “I understand deleted temp files cannot be restored”, and click Delete temp files.
3. Files that another program is using right now (mouse or keyboard software, Teams, a browser, an installer that is still running) cannot be deleted while Windows is running. They are left alone and counted. That is normal and is not an error.
4. If some files were in use, you can click Finish cleanup at next restart…. The app hands just those files to Windows' own delete-at-restart list. Windows deletes them very early in the next startup, before services and programs start and grab them again. Nothing happens until you restart.
5. After the restart, the card shows how many of those files were cleared and how much space came back. Click Dismiss when you have read it.

Only the standard Windows temp folders
• This card only ever touches the standard Windows temp folders: your own AppData\\Local\\Temp (%TEMP%) and C:\\Windows\\Temp (plus, in Expert mode, other accounts' AppData\\Local\\Temp).
• Temp files you made yourself anywhere else are never touched, in any mode: for example C:\\Temp, D:\\Scratch, a folder on your Desktop or in Documents, or a custom %TEMP% folder.

Old leftovers only, or Delete all temp files
• Old leftovers only (the default) leaves alone anything changed in the last 24 hours, so a half-finished install or update is not disturbed.
• Delete all temp files deletes everything inside those same folders, whatever its age. Close any installer or update that is still running first. Nothing outside those folders is touched.
• Delete all temp files now… works like Clean: files in use are skipped and counted, and you can finish them at the next restart.
• Delete all at next restart… sets up a one-time startup cleanup (see below). This is the best way to clear files that tray apps such as Logitech Options+, Teams or Discord keep open while Windows is running.
• Either way, a folder that an installer is set to resume from after a restart (listed in RunOnce) is kept.

Delete all at next restart
1. Pick Delete all temp files, then click Delete all at next restart…. The confirm window lists the exact folders. Tick “I understand deleted temp files cannot be restored” and click Schedule for next restart.
2. The card then says “Delete all temp files is set for the next restart”, with Restart now… (asks first, restarts in 20 seconds; shutdown /a stops it) and Cancel startup cleanup….
3. When Windows starts, before you sign in, a one-time task deletes everything inside those folders, then removes itself. Files still in use at that moment are skipped and counted.
4. Open the app again: the card shows “Startup cleanup finished” with how much was freed. Click Dismiss.
Technical details
• The task is \\Win10Tweaks\\Win10Tweaks-BootTempClean. It runs as SYSTEM, once, at startup. It runs a copy of this app at C:\\Program Files\\Win10Tweaks\\Tweakinator5000-bootclean.exe (only administrators can change files there) with --boot-temp-clean and the folders.
• Your own temp folder is worked out when you schedule it (SYSTEM has a different %TEMP%), and written into the task's command line. At startup each folder is checked again: it must be C:\\Windows\\Temp or the standard AppData\\Local\\Temp of a real account on this PC, or it is refused.
• The record is C:\\ProgramData\\Win10Tweaks\\tempclean-boot.json (kept as tempclean-boot-last.json after Dismiss). The startup run writes its own log, GUI-TempBootClean-<date>-<time>.log, in the Logs folder.
• After it runs, the task deletes itself, and the copied exe is removed at the following restart (or when you click Dismiss).

What is cleaned
• By default (Beginner and Expert mode): your own temp folder (%TMP% / %TEMP%, normally C:\\Users\\<you>\\AppData\\Local\\Temp) and the Windows temp folder, C:\\Windows\\Temp.
• Your %TMP% / %TEMP% is cleaned only when it is the standard AppData\\Local\\Temp folder. If it points to a custom folder (for example D:\\Scratch or C:\\Temp), it is left alone and the card shows a “Not used” note.
• Expert mode can also add the temp folders of other user accounts on this PC, or leave out C:\\Windows\\Temp.

Safety rules
• Deleted temp files cannot be restored. They do not go to the Recycle Bin, and there is no Revert. The confirm window says so and needs a tick.
• With Old leftovers only, files and folders changed in the last 24 hours are left alone, so a half-finished install or update is not disturbed. Expert mode can change this to 1 hour, 3 days, or 7 days. Delete all temp files has no age limit.
• Only files inside the temp folders are deleted. Shortcuts, symbolic links and junctions are never followed and never deleted, so nothing outside the temp folder can be reached.
• A folder is only used if its name is Temp (or Tmp) and it is not the top of a drive, and your own temp folder only if it is the standard AppData\\Local\\Temp. Anything else gets a “Not used” note and is left alone.
• The folder this app is running from is never touched (for example, if you opened the exe straight from a zip file).
• Empty folders left behind are removed, except recently changed ones.
• The scan is only a preview. Clean looks at the folders again and applies the same rules at the moment it runs.

Finish cleanup at next restart
• Uses MoveFileEx with MOVEFILE_DELAY_UNTIL_REBOOT, which adds entries to HKLM\\SYSTEM\\CurrentControlSet\\Control\\Session Manager\\PendingFileRenameOperations. This needs administrator rights.
• Each file is checked again first: still there, not a link, and inside a temp folder.
• What was scheduled is recorded in C:\\ProgramData\\Win10Tweaks\\tempclean-pending.json, so the card can report the result after the restart. When you click Dismiss it is kept as tempclean-last.json.
• Until you restart, the pre-flight check says “Windows has file renames waiting for a reboot”. That is expected, and it means the SoftwareDistribution cleanup tweak waits until after the restart.
• Cancel scheduled cleanup… removes only this app's entries from that list. Entries from Windows Update or other programs are left exactly as they are.
• A file a program opens again very early in startup can survive. The card counts those as “still there”.

In the log
• Each folder gets one line: how many files were deleted and how much space was freed, plus how many were in use and left alone.
• In Beginner mode the names of files that were in use are written to the log file only. Expert mode also shows them on screen, with the Windows reason (for example, “sharing violation”).
";

const BROWSERCACHE: &str = "\
Clean browser cache finds the web browsers on this PC and frees disk space by deleting their cache: copies of web pages, images, scripts and graphics the browser saved so sites load faster. The browser downloads them again when needed.

It is its own card on the Cleanup tab, under Clean temp files. It is not a tweak, and it is never part of Apply all.

Never touched
• Cookies and sign-ins, saved passwords, history, bookmarks, open tabs and sessions, extensions, settings, and site data (Local Storage, IndexedDB). You stay signed in to your sites.
• Only folders with a known cache name are ever opened. Everything else in the browser's folder is never read or changed.

How it works
1. Click Find browsers and scan cache. This is read-only. Each browser found is listed with its profiles and how much cache it has, for example “Google Chrome — 963.0 MB (9,184 files)”.
2. Untick any browser you want to leave alone. A browser that is running cannot be selected: close it, then click Scan again. Edge often keeps running in the background (Startup boost); close it from the tray icon or turn off Startup boost in Edge settings.
3. Click Clean selected browser cache…, read the confirm window, tick the box and click Delete browser cache.
4. The card shows what was freed per browser, and measures the cache again so you can see what is left (that is the Verify step). Files still in use are skipped, never forced.

Browsers and folders
• Chromium-based: Microsoft Edge (also Beta, Dev and Canary), Google Chrome (also Beta, Dev and Canary), Chromium, Brave, Vivaldi, Opera, Opera GX and Yandex. Profiles come from the browser's Local State file plus the Default and Profile N folders.
• In each profile: Cache, Code Cache, GPUCache, DawnCache, DawnGraphiteCache, DawnWebGPUCache, Media Cache, Application Cache, Service Worker\\CacheStorage and Service Worker\\ScriptCache. In the browser's User Data folder: ShaderCache, GrShaderCache and GraphiteDawnCache.
• Firefox-based: Mozilla Firefox, LibreWolf, Waterfox, Floorp and Zen. Profiles come from profiles.ini; the cache is cache2, startupCache and thumbnails in the profile's folder under AppData\\Local. A profile kept in a custom folder is left alone.
• Browsers are found from Windows' list of installed browsers (StartMenuInternet) and from their data folders. A browser Windows lists that this app does not know is shown as “Also found” and left alone.
• Service Worker\\CacheStorage is the offline copy some web apps keep. Those apps download it again the next time you open them online.

Safety rules
• Only cache folders inside the browser's own folder under AppData\\Local or AppData\\Roaming are used, and the cache folder itself is kept (only what is inside is deleted).
• Shortcuts, symbolic links and junctions are never followed. Running browsers are skipped; the app never closes a browser for you.
• This works on the account this app runs as (like Clean temp files). If you elevated with a different administrator account, the card says so.
• No Recycle Bin and no undo, but a cache holds nothing personal that the browser cannot download again.

In the log
• One line per browser: files deleted, space freed, and files in use left alone. The log file (GUI-BrowserCacheClean-<date>-<time>.log) also lists each cache folder and each file that was in use.
";

const LOGS: &str = "\
Everything the app writes is logged, and a small amount of state is saved so Revert and the wizard can undo their work.

In Beginner mode a short legend sits at the top of the on-screen log: “'Access denied' followed by SET means Windows resisted and the app handled it. Only red ERROR lines need attention.” See “Understanding the log” for a fuller explanation.

Locations (all under C:\\ProgramData\\Win10Tweaks\\)
• Logs\\ — one log file per Apply, Verify, Revert, Temporary allow, and wizard job. File > Open logs folder (or the button on the log panel) opens this folder. You can also Copy or Clear the on-screen log; that does not delete the files.
• state.json — recorded originals and other undo information. Shared with the PowerShell kit.
• ui.json — theme, text size, log size, and Expert mode.
• tempallow.json — whether a temporary update allow is active, and when it expires.
• tempclean-pending.json — temp files scheduled for deletion at the next restart (kept as tempclean-last.json after you dismiss the result).
• tempclean-boot.json — Delete all temp files at the next startup: the folders, and the result once it ran (kept as tempclean-boot-last.json after you dismiss it).

Scheduled task and firewall rule names still use the Win10Tweaks-* prefix, so this release can manage tweaks applied by earlier builds.

Uninstalling the app does not delete this folder. That is on purpose: Revert and your logs remain available if you install the app again, and your tweaks are left as they were.
";

const UNINSTALL: &str = "\
Uninstalling this app does not undo any tweaks you applied. It also does not delete C:\\ProgramData\\Win10Tweaks (logs, recorded originals, and backups stay).

Before you uninstall
• If you want your previous Windows settings back, run the app and click Revert first (and use Undo in the OneDrive wizard if you used that).
• If a Temporary allow timer is still running, click Restore update kill first. The timer’s SYSTEM task runs the installed exe; uninstalling without restoring can leave that task pointing at a missing file.

How to uninstall
• Use Add/Remove Programs, or uninstall.exe in the install folder (C:\\Program Files\\Tweakinator 5000\\ for new installs; installs from 1.5.3–1.6.3 stay in C:\\Program Files\\PrimeCrew Tweakinator 5000\\; installs from 1.5.2 or earlier stay in C:\\Program Files\\PrimeCrew Software\\PrimeCrew Tweakinator 5000\\). An upgrade keeps that folder, removes the old PrimeCrewTweakinator5000.exe and shortcuts, and migrates the Add/Remove Programs entry.
• That removes the app, its Start menu shortcut, and the Add/Remove Programs entry. The PrimeCrew Software Start menu folder is removed only if it is empty. For an older install in Program Files\\PrimeCrew Software, that parent folder is removed only if it is empty.

The portable zip has no uninstaller: delete the folder you unzipped. The same rule applies — deleting the exe does not revert tweaks. If a portable temporary-allow timer is still running, click Restore update kill first.
";

const LIMITS: &str = "\
Please read these before you rely on the hard update kill or share the app.

• {SECURITY_NOTE} Applying the Updates kill requires an explicit “I understand” tick.

• After Apply, click Verify, and keep the default restore-point option on.

• The exe is unsigned, so SmartScreen may say “unknown publisher”. Use More info > Run anyway only if you trust the copy you were given.

• A manual .msu, or a repair install / in-place upgrade, can undo the Updates kill because it rewrites services, tasks and the locked service-key permissions. The SYSTEM-deny entry on those keys can also make a manual cumulative update fail. Revert the Updates tweak before you install updates by hand, then re-apply the kill if you still want it. Run Verify afterwards.

• Run the app as the account that uses the PC. Per-user settings go to the account that elevates. If you elevate with a different admin account, the header shows a warning and the OneDrive wizard is locked.

• Revert cannot reinstall removed apps. Cleanup cannot bring back deleted cache files, and Clean temp files cannot bring back deleted temp files. Typical resets after a cumulative or Store update: Copilot or Spotlight values come back — Verify, then re-apply.

• Temporary allow is the supported way to update Store apps while the kill is in place. Click Restore update kill when you are done, and before uninstalling if a timer is still running.
";

const PREFLIGHT: &str = "\
Before Apply writes anything, the confirmation window shows a read-only pre-flight check of this PC. The same checklist also appears on the main window, under This PC. Nothing in this check changes Windows settings. This app never changes User Account Control.

What it looks at

Administrator rights
• Is this app running as administrator? Apply, Revert, Temporary allow, and the OneDrive wizard need that. If it is not elevated, use Restart as administrator — Windows will show a UAC prompt. The app already asks for administrator rights when it starts; this button is a fallback if that did not happen.
• Is the person signed in to Windows an administrator? If that account is a standard user, the UAC prompt will ask for an administrator’s password. Per-user tweaks would then go to that administrator’s account, not to the person sitting at the PC.

User Account Control (info only)
• The app reports the current UAC level (for example, the default “prompt for consent for non-Windows programs”). The UAC level does not change what this app can do once it is already running as administrator. The app never turns UAC up or down.

Antivirus
• Microsoft Defender Tamper Protection, if it is on, does not block the tweaks this app makes. That is just information.
• A third-party antivirus can sometimes block or quarantine this app or the changes it writes. If one is detected, consider adding Tweakinator5000.exe to that product’s allow list (sometimes called exclusions or whitelist) before you Apply. The app never changes your antivirus settings.

Wrong Windows account
• If the elevated account is not the person signed in to Windows, per-user tweaks (HKCU, the Desktop, and the OneDrive wizard) would affect the wrong profile. The OneDrive wizard stays locked in that case. Close the app and start it again while signed in as that person, with an administrator account for them.

Pending reboot
• If Windows is waiting for a reboot (for example after an update), finish that reboot first. A pending reboot can make service and file changes fail, and SoftwareDistribution cleanup will refuse to run unless you override it.

Windows version
• Windows 10 and Windows 11 are both supported. Cards that do not apply to the running version are hidden. Windows 11-only cards show a small tag.

Every item has a Help link. If something in the list looks wrong, read the matching topic and fix it yourself — the check will not change it for you.
";

const LOG_GUIDE: &str = "\
The log records every change as old → new. Colours and tags tell you what happened.

Tags
• SET (green) — a change was made, or Windows refused at first and the app still completed the change another way.
• SKIP (grey) — already the way it should be, not present, or not applicable on this PC (for example a Windows 11-only setting on Windows 10).
• INFO (blue) — context, not a problem.
• WARN (amber) — worth reading, but not a failed change. A few policies only apply on Enterprise / Education, so WARN can be expected on Windows 10 Pro.
• ERROR or FAIL (red) — something that should have worked did not. These are the lines that need your attention.

“Access denied” is often normal
Windows protects some update tasks and the WaaSMedic service. The app is designed to handle that:
• A task line that says it was disabled because Windows protects the task (using the built-in SYSTEM helper) is a successful SET, not a failure.
• A service line that says it was set via the registry because Windows protects the service is also a successful SET. That one takes effect after a reboot.
• If you still see the raw “Access is denied” text, it is extra technical detail (always in the log file; in Expert mode it is also shown on screen, quieter).

The same is true for a leftover Store app entry that is already gone (SKIP: old leftover entry, nothing to remove), and for a News and interests setting that Windows locks (SKIP: the policy already turns it off).

In Beginner mode a short legend sits at the top of the log: “'Access denied' followed by SET means Windows resisted and the app handled it. Only red ERROR lines need attention.”

When Apply (or Revert, or Restore update kill) finishes, a summary shows counts of changes made, already done, and real problems. If the real-problem count is 0, it says “Everything worked.” Each real problem names the tweak and the specific item in plain words — for example “Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA)” — and a short hint when the cause is known (for example that the app is part of Windows, is in use, or needs a reboot). That same line is written to the on-screen log and to the log file.

Click Show details under a problem to see the raw technical text in a monospace type. This is available in Beginner mode; in Expert mode the details start open. Open log folder (on the summary, or File then Open logs folder) opens C:\\ProgramData\\Win10Tweaks\\Logs in File Explorer. Copy details copies the problem list, including the raw text, to the clipboard.

Reboot, then click Verify.

Log files live in C:\\ProgramData\\Win10Tweaks\\Logs. File > Open logs folder opens that folder. The on-screen Copy button on the log copies what you see (in Expert mode that includes the quieter technical detail on each line).
";


pub const ID_AIHOST: &str = "tweak-aihost";
pub const ID_UNIFIEDMEMORY: &str = "tweak-unifiedmemory";

const AIHOST: &str = "\
Stops the Windows AI Components Host (service name WSAIFabricSvc) from preloading AI models into memory. On some Windows 11 PCs it starts several WorkloadsSessionHost.exe processes that together can hold several GB of RAM even when no AI feature is in use. Optional and off by default; not part of Apply all.

Where it shows
• Privacy & Clutter tab. Only on Windows 11 when the service is installed (it exists from Windows 11 24H2; Manual by default on 24H2, Automatic on 25H2 and later). Hidden on Windows 10 and when the service is absent.

What it changes
• Stops the WSAIFabricSvc service now, through the Windows Service Control Manager.
• Sets its start type to Manual (start= demand), so it does not start by itself. It is never set to Disabled: Disabled has been reported to cause missing taskbar or tray icons.
• The original start type, including delayed auto-start, is saved first.

Good to know
• Recall, Click to Do, semantic search and similar AI features may stop working while the service is stopped.
• Windows may start the service again, and an update may reset its start type. If Verify shows it running or Automatic again, tick this card and Apply again.
• Verify checks that the start type is Manual and reports how many WorkloadsSessionHost.exe processes are running and how much memory they use.

How to undo it
• Tick this card and click Revert selected…. The original start type (and delayed auto-start) is put back, and the service is started again if it was Automatic.
";

const UNIFIEDMEMORY: &str = "\
“Memory for graphics and AI acceleration” is a hidden Windows 11 setting (internal name IntelligentCarveout) seen only in Insider Experimental build 29648.1000 (August 2026), on unified-memory PCs with an NPU. It lets Windows reserve extra unified memory for graphics and AI, and reserved memory is not available to other apps.

What this card does
• Detection only. It reports whether this Windows build ships the unified-memory Settings handler (SettingsHandlers_UnifiedMemory.dll).
• Microsoft has not documented where the setting is stored, so the app does not read or change its value. Nothing is written, so there is nothing to undo.

Where it shows
• Privacy & Clutter tab. Only on Windows 11 when that Settings handler is present. Apply, Verify and Revert only write the report to the log.
";

pub const ID_EDGEPDF: &str = "tweak-edgepdf";

const EDGEPDF: &str = "\\
Stops Microsoft Edge from recommending itself as the default PDF viewer (the “Set Microsoft Edge as your default PDF viewer” prompt). Optional and off by default; not part of Apply all.

Where it shows
• Privacy & Clutter tab, right after Remove Copilot, on Windows 10 and Windows 11.

What it changes
• Writes ShowPDFDefaultRecommendationsEnabled = 0 (REG_DWORD) under HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge. The Edge policy key is created if it is missing. 0 means no recommendations; a missing value or 1 means recommendations are shown.
• The original value (or the fact that it was not set) is saved first, and so is whether the Edge policy key already existed.
• Supported by Microsoft Edge 93 and later. Restart Edge to see the change.

Good to know
• Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account.
• The same policy can also be set per user under HKCU\\Software\\Policies\\Microsoft\\Edge. If that per-user value is 1 (recommendations on), Verify warns about it.
• edge://policy in Edge lists the policy after a restart.
• PDF files still open in whatever program is your default PDF viewer; only the recommendation is turned off.

How to undo it
• Tick this card and click Revert selected…. The value goes back to its saved original, or is deleted if it was not set before. If this card created HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge and it is empty afterwards, the key is removed too.
";

pub const ID_CHROMEAI: &str = "tweak-chromeai";
pub const ID_ACROTRAY: &str = "tweak-acrotray";

const CHROMEAI: &str = "\\
Turns off Google Chrome's built-in AI features with Chrome's own policies, written under HKLM\\SOFTWARE\\Policies\\Google\\Chrome. Optional and off by default; not part of Apply all, because Chrome then shows “Managed by your organization” in its menu.

Where it shows
• Privacy & Clutter tab, on Windows 10 and Windows 11. Shown only when Google Chrome is installed (or while this card's changes are still recorded, so Revert stays available).

What it changes
• 18 policy values, all REG_DWORD. The off value is not the same for every policy:
• Set to 1: AIModeSettings (AI Mode in the address bar and New Tab page), GeminiSettings (Gemini in Chrome), GeminiActOnWebSettings, GeminiSparkSettings, GeminiChromeFileUploadSettings, SearchContentSharingSettings, SmartTabSharingSettings, ThirdPartyAiChatSettings, ChromeSuggestionsSettings, and GenAILocalFoundationalModelSettings (also deletes the downloaded on-device AI model).
• Set to 2 (for these, 1 would still allow the feature): HelpMeWriteSettings, CreateThemesSettings, DevToolsGenAiSettings, AutofillGenAiSettings, AutomatedPasswordChangeSettings, VoiceTypingSettings, TryOnYouSettings.
• Set to 0: BuiltInAIAPIsEnabled, so websites cannot use Chrome's built-in AI APIs.
• Each value's original (or the fact that it was not set) is saved first.

Good to know
• Chrome shows “Managed by your organization” while any Chrome policy is set. That is harmless, and Revert removes it.
• The downloaded on-device AI model is deleted. Chrome downloads it again later if the AI features are turned back on and it needs it.
• Websites that use Chrome's built-in AI APIs will get errors from those APIs.
• Visiting gemini.google.com as a normal website is not blocked.
• The policies apply to the next Chrome start, or right away when Chrome reloads its policies. chrome://policy in Chrome lists them.

How to undo it
• Tick this card and click Revert selected…. Each value goes back to its saved original, and values this card added are deleted. If HKLM\\SOFTWARE\\Policies\\Google\\Chrome is then empty, it is removed (and Policies\\Google too, if that is empty).
";

const ACROTRAY: &str = "\\
Stops Adobe Acrobat's AcroTray.exe (the “Acrobat Assistant” tray helper) and keeps it from coming back. Optional and off by default; not part of Apply all.

Where it shows
• Privacy & Clutter tab, on Windows 10 and Windows 11. Shown only when Adobe Acrobat or Acrobat Reader is installed (Adobe Acrobat registry keys, AcroTray.exe in an Adobe folder, or a startup entry that starts it), or while this card's changes are still recorded.

What it changes
• Ends any running AcroTray.exe process.
• Saves and removes every startup (Run) entry whose command starts AcroTray.exe, in HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run, HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run and HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run (for example “Acrobat Assistant 8.0”).
• Saves and removes Startup-folder shortcuts that start AcroTray.exe, by moving them to a backup folder under C:\\ProgramData\\Win10Tweaks.
• Blocks every launch of AcroTray.exe: it adds a Debugger value under HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\AcroTray.exe that points to the Windows stub systray.exe, which does nothing and exits. So AcroTray cannot come back when an Adobe update puts its startup entry back, or when the Adobe right-click menu entries, Acrobat or another program try to start it.

Why this is safe for Acrobat
• AcroTray.exe itself is not renamed, deleted or modified, so Windows Installer does not see a missing file and does not start a repair.
• Adobe Acrobat, its updater service and its scheduled tasks are not changed. Acrobat still opens, views and prints PDFs.
• Side effects: features that rely on the tray helper (some PDF conversion actions and tray notifications) may not work while it is blocked. Revert brings them back.

Verify
• Checks that no Run entry or Startup shortcut starts AcroTray.exe, that the launch block is in place, and that AcroTray.exe is not running.

How to undo it
• Tick this card and click Revert selected…. The saved startup entries and shortcuts are put back, and the launch block is removed (a Debugger value that was there before is restored). AcroTray starts again at the next sign-in, or when Acrobat starts it.
";
