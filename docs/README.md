# Tweakinator 5000 documentation

This folder is the GitHub-facing help for [Tweakinator 5000](https://github.com/primecrew/Tweakinator5000). The same topics also live in the app under **Help** (F1). Start there when you have the app open; use these pages when you are reading the repository or a release.

Published by **PrimeCrew Software**. The current release is **v2.3.0**, licensed under **GPL-3.0-or-later**. See the [root README](../README.md), [CHANGELOG](../CHANGELOG.md), [LICENSE](../LICENSE) and [COPYRIGHT](../COPYRIGHT).

## Guides

- [Keep this a local account](keep-local-account.md) — the v2.0.0 Privacy & Clutter card: official `NoConnectedUser=1` policy, what it does and does not block, how the account list is built, and the PowerShell kit switch.
- [Installing Windows 11 with a local account](install-windows-11-local-account.md) — December 2026 guidance. Rufus (both checkboxes) is the primary route; notes on methods Microsoft has removed, and how to convert an existing Microsoft-linked sign-in.

## Also in this repository

- [PowerShell kit](../scripts/README.md) — `Apply-All-Tweaks.ps1`, Verify, Revert, and the per-tweak scripts under `scripts\`.
- [Installer notes](../installer/README.md) — how the NSIS setup is built and what a new vs updating install does.
- [Screenshots](screenshots/) — used in the README and in some in-app Help topics.

## In-app Help

Open **Help > Help contents** (or press F1) for getting started, every tweak (what it changes, risks, and how to undo it), Clean temp files, Clean browser cache, Quick fixes, desktop icon layouts, Temporary allow, the OneDrive wizard, themes, the PowerShell fallback, logs, uninstalling, and known limits. **Help > About Tweakinator 5000…** shows the version, publisher, a link to this GitHub project, and the license.

A small Help link on each tweak card opens the matching topic.

## New cards in v2.1.0

Version 2.1.0 adds four cards: **Turn off the advertising ID** (on by default), and the opt-in **Solid black taskbar**, **Faster menus** and **Taskbar click opens last active window**. They are described in the [root README](../README.md) and the [CHANGELOG](../CHANGELOG.md) (2.1.0), each has an in-app Help topic, and the kit scripts are listed in the [PowerShell kit](../scripts/README.md).

## New cards in v2.3.0

Version 2.3.0 adds three opt-in cards on the **Privacy & Clutter** tab, none of them part of Apply all. **Turn off AI in Google Chrome** writes 18 Chrome policies under `HKLM\SOFTWARE\Policies\Google\Chrome` (shown only when Chrome is installed; Chrome then shows "Managed by your organization"). **Stop Adobe Acrobat's AcroTray tray helper** ends `AcroTray.exe`, removes its Run and Startup-folder entries, and blocks relaunches with an Image File Execution Options redirect to `systray.exe`, without renaming or deleting `AcroTray.exe` (shown only when Acrobat or Acrobat Reader is installed). Both have Verify, Revert and Help topics. Also new: **Stop Microsoft Edge recommending itself as the default PDF viewer**, an opt-in card right after Remove Copilot that sets `ShowPDFDefaultRecommendationsEnabled` = 0 under `HKLM\SOFTWARE\Policies\Microsoft\Edge`, with Verify and Revert (Revert removes the Edge policy key only if the card created it and it is empty).

## New cards in v2.2.0

Version 2.2.0 adds two opt-in cards on the **Privacy & Clutter** tab: **Stop the Windows AI Components Host preloading AI models** (stops `WSAIFabricSvc` and sets it to Manual, never Disabled; shown only when the service is installed) and **Memory for graphics and AI acceleration (detect only)** (reports whether the unified-memory Settings handler is present and changes nothing). See the [root README](../README.md) and the 2.2.0 section of the [CHANGELOG](../CHANGELOG.md).
