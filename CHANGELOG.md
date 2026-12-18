# Changelog

## [2.3.0] - 2026-12-17

Three new opt-in cards on the Privacy & Clutter tab, not part of Apply all.

### Turn off AI in Google Chrome

- New card, shown on Windows 10 and 11 only when Google Chrome is installed (or while this card's changes are still recorded, so Revert stays available).
- Writes 18 Chrome policies (REG_DWORD) under `HKLM\SOFTWARE\Policies\Google\Chrome`, natively. Off value 1: `AIModeSettings`, `GeminiSettings`, `GeminiActOnWebSettings`, `GeminiSparkSettings`, `GeminiChromeFileUploadSettings`, `SearchContentSharingSettings`, `SmartTabSharingSettings`, `ThirdPartyAiChatSettings`, `ChromeSuggestionsSettings`, `GenAILocalFoundationalModelSettings`. Off value 2: `HelpMeWriteSettings`, `CreateThemesSettings`, `DevToolsGenAiSettings`, `AutofillGenAiSettings`, `AutomatedPasswordChangeSettings`, `VoiceTypingSettings`, `TryOnYouSettings`. Off value 0: `BuiltInAIAPIsEnabled`.
- Each original value (or the fact that it was not set) is saved in `state.json`. Verify reads all 18 back and points to `chrome://policy`. Revert restores the originals, deletes only values this card added, and removes the Chrome policy key (and `Policies\Google`) only if it ends up empty.
- The card and its Help topic say that Chrome shows "Managed by your organization" while the policies are set, that the downloaded on-device AI model is deleted, that websites using Chrome's built-in AI APIs get errors, and that visiting gemini.google.com is not blocked.

### Stop Adobe Acrobat's AcroTray tray helper

- New card, shown on Windows 10 and 11 only when Adobe Acrobat or Acrobat Reader is installed (Adobe Acrobat / Acrobat Reader registry keys, `AcroTray.exe` in an Adobe folder, or a Run entry that starts it), or while this card's changes are still recorded.
- Ends running `AcroTray.exe` processes. Saves and removes every Run entry whose data starts `AcroTray.exe` in `HKLM\...\CurrentVersion\Run`, `HKLM\SOFTWARE\WOW6432Node\...\CurrentVersion\Run` and `HKCU\...\CurrentVersion\Run`, and moves Startup-folder shortcuts that start `AcroTray.exe` to a backup folder under `C:\ProgramData\Win10Tweaks`.
- Blocks every launch of `AcroTray.exe` with `Debugger` = `%SystemRoot%\System32\systray.exe` under `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe`. systray.exe is a Windows stub that does nothing and exits, so relaunches by an Adobe update that puts the Run entry back, by the Adobe right-click menu handlers, or by Acrobat itself do not start AcroTray.
- `AcroTray.exe` itself is not renamed, deleted or modified, so Windows Installer repair is not triggered. Acrobat, its updater service and its tasks are not changed.
- Verify checks that no Run entry or Startup shortcut starts `AcroTray.exe`, that the launch block is in place, and that `AcroTray.exe` is not running. Revert restores the saved Run entries and shortcuts and removes the launch block (or restores a Debugger value that was there before).

### Stop Microsoft Edge recommending itself as the default PDF viewer

- New card, right after **Remove Copilot** on the Privacy & Clutter tab, on Windows 10 and 11. Opt-in and not part of Apply all.
- Writes `ShowPDFDefaultRecommendationsEnabled` = 0 (REG_DWORD) under `HKLM\SOFTWARE\Policies\Microsoft\Edge`, creating the key if it is missing. 0 turns the "Set Microsoft Edge as your default PDF viewer" recommendations off; a missing value or 1 leaves them on. Supported by Edge 93 and later; restart Edge to see it.
- The original value (or its absence) is saved in `state.json`, and so is whether the Edge policy key existed before. Verify reads the value back and warns if the per-user value under `HKCU\Software\Policies\Microsoft\Edge` is 1. Revert restores the original or deletes the value if it was not set before, and removes the Edge policy key only if this card created it and it is empty afterwards.
- The Help topic notes that Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account.

### Kit

- New scripts `scripts\Disable-ChromeAI.ps1`, `scripts\Disable-AcroTray.ps1` and `scripts\Disable-EdgePdfRecommendation.ps1`, with originals saved in the shared `state.json`. `Apply-All-Tweaks.ps1` gains `-ChromeAI`, `-AcroTray` and `-EdgePdf` (not in the default set). `Verify-Tweaks.ps1` reports all three, and `Revert-Tweaks.ps1` gains `-ChromeAI`, `-AcroTray` and `-EdgePdf`.

## 2.2.0 - 2026-12-16

Two new Windows 11 cards on the Privacy & Clutter tab, both opt-in and not part of Apply all.

### Stop the Windows AI Components Host preloading AI models

- New card, shown only on Windows 11 when the service `WSAIFabricSvc` is installed (it exists from Windows 11 24H2).
- Stops the service and sets its start type to **Manual** (start= demand), **never Disabled**, through the Windows Service Control Manager directly (no PowerShell). The original start type, including delayed auto-start, is saved first.
- Warns that Recall, Click to Do, semantic search and similar AI features may stop working, and that Windows may start the service again or an update may reset its start type. Apply the card again if that happens.
- Verify checks that the start type is Manual and reports the number of `WorkloadsSessionHost.exe` processes and their memory. Revert restores the original start type and starts the service again if it was Automatic. If the service is already Disabled, it is left alone.
- Not tested on a real Windows 11 PC yet.

### Memory for graphics and AI acceleration (detect only)

- New card, shown only on Windows 11 when the unified-memory Settings handler (`SettingsHandlers_UnifiedMemory.dll`) is present.
- Detection only: Microsoft has not documented where the hidden IntelligentCarveout setting is stored, so the app reports whether that handler is present and does not read or change the setting. Nothing is written.

### Kit

- New scripts `scripts\Set-AiComponentsHostManual.ps1` (saves the original start type; undo with `Revert-Tweaks.ps1 -AiHost`) and `scripts\Get-UnifiedMemorySetting.ps1` (read-only detection). `Apply-All-Tweaks.ps1` gains `-AiHost` and `-UnifiedMemoryDetect`; `Verify-Tweaks.ps1` reports both.

### Documentation

- All documentation screenshots retaken for 2.2.0 (About, tabs, installer pages), with four new ones (41 to 44): the Privacy & Clutter tab scrolled to the two new cards, their confirm window, and their Help topics. The screenshot mode now shows the neutral sample path C:\ProgramData\Win10Tweaks for state and logs instead of a Linux temp path.

## 2.1.0 - 2026-12-14

Four new tweaks (one on by default, three opt-in) plus kit fixes.

### Four new tweaks

- **Turn off the advertising ID** (Privacy & Clutter, Windows 10 and 11, **on by default** and included in **Apply all**, like the other ads and suggestions cards). Sets `HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo\Enabled=0` and the machine policy `HKLM\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo\DisabledByGroupPolicy=1` (Microsoft scopes the policy to some editions, so Verify reports it as a warning rather than a failure).
- **Solid black taskbar (dark mode, no transparency)** (Start & Taskbar, Windows 10 22H2 and Windows 11, opt-in, **not** in Apply all). Sets Windows mode to dark (`SystemUsesLightTheme=0`; app mode is left alone), accent color on Start and taskbar (`ColorPrevalence=1`), transparency off (`EnableTransparency=0`), `Explorer\Accent` `StartColorMenu` and `AccentColorMenu` to black, and entries 4 to 6 of the binary `AccentPalette` (the Start and taskbar shades) to black while keeping the other palette colors and each entry's alpha. The original values, including the exact original palette bytes, are saved and Revert puts them back. The taskbar usually turns black at once; otherwise restart Explorer or sign out. This changes your current accent color, and picking a new one in Settings overwrites it.
- **Faster menus (menu show delay)** (Explorer & Desktop, Windows 10 and 11, opt-in). Sets `HKCU\Control Panel\Desktop\MenuShowDelay` to `"200"` (Windows default `"400"`). Takes effect after you sign out and back in. Revert restores the original value.
- **Taskbar click opens last active window** (Start & Taskbar, opt-in). Sets `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\LastActiveClick=1`. Works on Windows 10; some Windows 11 builds ignore it, so Verify reports it as a warning and the card says so. Revert removes the value or restores the original.
- Each has Apply, Verify, Revert, an already-applied tag, a confirm line, and an in-app Help topic.

### Kit

- New scripts `Disable-AdvertisingId.ps1`, `Set-BlackTaskbar.ps1`, `Set-MenuShowDelay.ps1` and `Enable-TaskbarLastActiveClick.ps1`, all recording originals in `state.json`. `Apply-All-Tweaks.ps1` gains `-AdvertisingId` (default-on); `Revert-Tweaks.ps1` gains `-AdvertisingId`, `-BlackTaskbar`, `-MenuDelay` and `-LastActiveClick`; `Verify-Tweaks.ps1` checks the palette once the black taskbar has been applied by the kit.
- `Disable-ZipFolders.ps1` no longer fails to parse (an unescaped apostrophe in a log line).
- A DWord above 0x7FFFFFFF recorded by one side (the app writes 4278190080, PowerShell reads -16777216) is now restored correctly by the other.

### Documentation

- All documentation screenshots retaken for 2.1.0 (About, tabs, installer pages), with five new ones (36 to 40): the confirm window for the four new tweaks and their Help topics. The screenshot mode now shows a neutral sample desktop path (C:\Users\Admin\Desktop) instead of the machine's own home folder.

## 2.0.0

A major release that treats Windows 11 as a first-class peer of Windows 10, and adds a first-class way to keep a local account.

### Keep this a local account

- New **Privacy & Clutter** card, on by default and included in **Apply all**, on Windows 10 and Windows 11.
- Sets the official **Accounts: Block Microsoft accounts** policy to **Users can’t add Microsoft accounts** (`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\NoConnectedUser=1`). The stricter value 3 (which would also block sign-in with existing Microsoft accounts) is never written.
- Blocks **Settings > Accounts > Your info > Sign in with a Microsoft account instead**, and adding or connecting a Microsoft account through Settings. Accounts already linked can still sign in to Windows. The Microsoft Store, Xbox, OneDrive, Mail and Office can still sign in per app. No restart is required.
- The card lists user accounts on this PC and whether each one is local or linked (read-only). Detection never reads the SAM database; a linked email is shown only for the running account, and only on the card, never in the log.
- PowerShell kit: `scripts/Set-LocalAccountOnly.ps1` and `-LocalAccount` on Apply / Revert.
- In-app Help topics **Keep this a local account** and **Installing Windows 11 with a local account**. The install guide (also in `docs/`) recommends Rufus with both “Remove requirement for an online Microsoft account” and “Create a local account with username” as of December 2026, and notes that Microsoft removed `OOBE\BYPASSNRO` in 2025 and blocks `start ms-cxh:localonly` on current builds.

### Help, About, and documentation

- **Help > About** shows the version (2.0.0), “Published by PrimeCrew Software”, a clickable link to https://github.com/primecrew/Tweakinator5000, Windows 10 and Windows 11 wording, and GPL-3.0-or-later.
- Menu paths use “>” instead of a triangle glyph that did not render in some fonts.
- New GitHub-facing guides under `docs/` (index, local-account policy, Windows 11 local-account install), plus `scripts/README.md` and `installer/README.md`. The root README, registry reference and kit switch list are updated for v2.0.0.
- Installer documentation screenshots retaken so they show Tweakinator 5000 v2.0.0 (not the older PrimeCrew Tweakinator 5000 name).

### Kit

- `Revert-Tweaks.ps1` with no category switch now reverts every unique category in `Get-TweakManifest` (it previously used a stale shorter list, so newer cards were skipped).


User-facing history for Tweakinator 5000 (published by PrimeCrew Software).

## 1.6.5

- New card on the Cleanup tab: **Clean browser cache**. It finds the browsers on this PC (Edge, Chrome, Chromium, Brave, Vivaldi, Opera, Opera GX, Yandex, Firefox, LibreWolf, Waterfox, Floorp, Zen, including Edge and Chrome Beta / Dev / Canary) and their profiles, and shows each cache's size. After a confirm, it empties only the cache folders (Cache, Code Cache, GPUCache, Service Worker CacheStorage, shader caches, Firefox cache2 / startupCache / thumbnails). Cookies, sign-ins, passwords, history, bookmarks, sessions, extensions, settings and site storage are never touched. Running browsers are skipped and files in use are left alone. The card measures again after cleaning. Logged like every other job.
- Clean temp files: new **Delete all temp files** choice (no age limit) beside the default **Old leftovers only**. It still only touches the standard Windows temp folders (your `AppData\Local\Temp` and `C:\Windows\Temp`). User-made temp files anywhere else are never touched, and the card, confirm windows and Help now say so explicitly.
- **Delete all temp files now…** deletes everything in those folders, skipping files in use. **Delete all at next restart…** registers a one-time SYSTEM startup task (`\Win10Tweaks\Win10Tweaks-BootTempClean`). It runs an admin-only copy of the app with `--boot-temp-clean` before you sign in, so tray apps such as Logitech Options+ have not grabbed their files yet, then removes itself. The folders are fixed when you schedule it and checked again at startup. The card shows the pending state with **Restart now…** (confirm, 20-second restart) and **Cancel startup cleanup…**, and the result after the restart.
- Both temp modes keep a folder that an installer is set to resume from after a restart (`RunOnce`).
- Help: new “Clean browser cache” topic; “Clean temp files” and “Logs and saved state” updated. README screenshots 27–32 added, and 07–09 retaken on the Cleanup tab (the screenshot pass had been capturing them on the Tools tab).

## 1.6.4

- Rename: the user-facing app name is now **Tweakinator 5000** (window title, About, Help, README, Start menu shortcut under PrimeCrew Software). The publisher stays PrimeCrew Software. The exe is `Tweakinator5000.exe`; installer and zip names are `Tweakinator5000-v1.6.4-setup.exe` and `Tweakinator5000-v1.6.4-win64.zip`. The GitHub repo is `https://github.com/primecrew/Tweakinator5000`. Settings still live under `C:\ProgramData\Win10Tweaks`. An upgrade from 1.6.3 (or earlier) stays in the existing folder, removes `PrimeCrewTweakinator5000.exe` and old shortcuts, and migrates the Add/Remove Programs entry. v1.6.3 clients can still update: this release also publishes the same files under the old `PrimeCrewTweakinator5000-` asset names. A portable update from an older exe writes `Tweakinator5000.exe` and renames the old exe to `.old`.
- Windows Update kill, firewall: looking the NoWU rules up with `Get-NetFirewallRule` can return Access denied even when elevated; that was treated as “missing.” The app now uses the Windows firewall COM interface (`HNetCfg.FwPolicy2`), then `netsh`, and treats a failed query as unknown, not missing. The same method is used to add, skip, and remove rules, and in the PowerShell kit.
- Windows Update kill, WaaSMedic lock: Windows renders the SYSTEM Set-Value deny ACE as `DC` (not the literal `0x2` the check looked for), so a lock that was already applied looked “not locked,” and a second Apply added a duplicate deny ACE. The check now parses the ACE mask (0x2 / DC / KEY_SET_VALUE). If the key is already locked, Apply skips and does not overwrite the recorded original. A lock SDDL is never recorded as the original. If Revert finds a recorded original that is already the lock, it restores a standard SYSTEM-owned service-key ACL instead. `Get-Acl` “path does not exist” on that key is a PowerShell provider quirk, not a missing key.
- Windows Update kill, wuauserv Start: after Apply set wuauserv to Disabled, Windows could write Start back to Manual because the wuauserv key was not locked (WaaSMedic stayed Disabled because its key was locked). SoftwareDistribution cleanup in the same Apply-all could also restart wuauserv before the kill (it did not change Start; the kill still ran after). Cleanup now leaves wuauserv stopped when the kill is in force or Start is already 4, and never changes Start. The wuauserv service key is locked the same way as WaaSMedic, so SYSTEM cannot write Start back; Temporary allow still works as an administrator. Verify and the card note “Windows reset this after Apply” when state shows the service was already set. Re-apply Updates after you install this version, then reboot and Verify.
- Other: after `sc.exe` sets a start type, the app re-reads it and falls through to the registry if it did not stick. WU agent NotificationLevel is informational only and is not counted on the card. Failing or unread sub-items are listed on the card. An unreadable ACL is unknown, not “not locked.”

## 1.6.3

- Help: the topic list and the article have an inner margin (~14 px) so text stays clear of the divider between them, and wrapped text stays clear of the scrollbar. Embedded screenshots sit in a padded frame, with space above and below each image and its caption, so body text does not run into them.
- The same kind of inset is applied so wrapped text in the main window's right-hand pane, the log, and the Apply confirm, result summary, app-update notes, and OneDrive wizard windows stays clear of scrollbars. The log panel's inner margin matches the 12 px used on cards. Left-hand topic cards already had that inner margin, so their width was left alone.

## 1.6.2

- Desktop icon layout: Help and the README now explain that Windows only writes icon positions to `HKCU\Software\Microsoft\Windows\Shell\Bags\1\Desktop` at certain moments (when Explorer refreshes or closes). If you just moved icons, press F5 on the desktop (or right-click the desktop and choose Refresh) before you click Save, so the snapshot has the newest positions.
- A short reminder of that F5 / Refresh step sits next to the Save button on the Tools tab.
- The in-app Help topic includes screenshots of the card (name field, Save, and the F5 hint) and of the Restore confirm window with the resolution warning. The same images are in the README.

## 1.6.1

- New **Quick fixes** card on the Tools tab. The first (and currently only) entry is **Rebuild icon cache (missing Start tile/icons)**. Use it when a pinned Start tile disappears (blank or missing) after you click it, but the app still launches from search — usually a ghost pin plus an icon cache glitch. This is a one-shot repair, not a tweak: it is not part of Apply all, has no Verify or Revert, and is not included in the already-applied check.
- A confirm dialog warns that Explorer will restart (the taskbar and desktop may flicker, and open File Explorer windows close). The app stops explorer.exe, deletes only `iconcache*` files in the signed-in account’s `%LOCALAPPDATA%\Microsoft\Windows\Explorer` folder (never `thumbcache*`, and never any other folder), then starts Explorer again even if some files could not be deleted. Files still in use are skipped and counted. The result is written to the GUI log and shown in the same problem-summary window as Apply (Show details, Open log folder, Copy details).
- If the app was elevated with a different administrator account, it tries to rebuild the signed-in user’s cache rather than the elevated account’s, and warns if it has to fall back.
- If the tile is still missing afterwards, the card, confirm window, and Help describe the ghost-pin workaround: search the app, right-click, Unpin from Start (even if the tile is gone), then Pin to Start again.
- PowerShell kit: `scripts/Repair-IconCache.ps1` and `scripts/Repair-IconCache.bat` (the batch file matches the confirmed Explorer icon-cache rebuild). Both include verification steps: new `iconcache*` files with fresh timestamps, `explorer` running, and the tile visible in Start.

## 1.6.0

- Windows 11 support is now first-class, alongside Windows 10. Tweaks are grouped into topic tabs: Updates, Start & Taskbar, Explorer & Desktop, Privacy & Clutter, Cleanup, and Tools. Apply all still covers every visible, default-on card across all tabs. Cards that do not apply to the running OS are hidden (for example “Block the Windows 11 upgrade” on Windows 11, and “Start button on the left” on Windows 10). Windows 11-only cards show a small tag. Verify and the launch already-applied check also skip hidden cards. Windows 11 is detected as build 22000 or later.
- New default Windows 11 freeze: **Pin to installed Windows 11 version**. It writes `TargetReleaseVersion=1`, `ProductVersion=Windows 11`, and `TargetReleaseVersionInfo` set at Apply to the installed `DisplayVersion` (for example 25H2). Monthly quality updates stay on. On Home the app warns that the official pin may be ignored. Pinning 24H2 also warns that 24H2 Home/Pro ended updates on 13 October 2026. The hard Windows Update kill still works on Windows 11 (same services, WaaSMedic lock, tasks, and firewall rules) but is Expert-only and high-risk there, because it also blocks monthly security patches. Temporary allow updates still lifts the no-connect / WSUS values and starts wuauserv and UsoSvc, leaves a version pin in place, leaves Medic locked, and lifts the update firewall rules. Those firewall rules are scoped to Windows Update services only and do not block this app from checking GitHub.
- Optional **Exclude drivers from Windows Update quality updates** (`ExcludeWUDriversInQualityUpdate=1`), off by default. Unofficial **Extend the Pause updates slider** (`FlightSettingsMaxPauseDays=365`) is shown on Home or in Expert mode, off by default.
- Windows 11 desktop cards (existing Start search, SCOOBE, Spotlight, and Copilot cards are reused, not duplicated): Start on the left (`TaskbarAl=0`); hide taskbar search (`SearchboxTaskbarMode=0`); classic right-click menu (both per-user InprocServer32 keys, flagged “may break”); hide Task View; Start recommendations off and more pins; never combine taskbar buttons (hidden on Windows 11 before 24H2); Explorer opens to This PC, compact view, show extensions; optional hide Home and Gallery; optional End task and snap-layouts flyout (off by default); account and backup nags; Recall / Click to Do only when those features are present. Spotlight now also writes `IsDynamicSearchBoxEnabled=0` and treats `AllowNewsAndInterests` as the widgets source of truth (`TaskbarDa` is covered by that policy). Copilot still removes the standalone app; `TurnOffWindowsCopilot` is a best-effort legacy policy only.
- New optional card: **Don't open .zip files as folders in Explorer** (Windows 10 and 11), a reversible per-user override. The system Compressed Folder CLSID is never deleted. The app warns if no other archive program is registered. Off by default.
- Tools tab: **Save and restore desktop icon layout** (from an earlier request). Save is read-only (the `Bags\1\Desktop` key plus screen resolution). Restore asks for confirmation, writes the values back, and restarts Explorer. You get a warning if the resolution or monitor count has changed. Snapshots are stored under this account's local app data, with dated default names (no personal names).
- Optional **Restart Explorer after Apply**, off by default.
- **App updates.** Settings move from `ui.json` to `Tweakinator.ini` in the same folder (`C:\ProgramData\Win10Tweaks`). An existing `ui.json` is migrated once and kept as a fallback. App settings are never stored in the registry. **Automatically check for updates** is on by default. The app checks the latest GitHub release at most once a day, in the background, over HTTPS with a User-Agent and a short timeout. Failures are silent on automatic checks; **Help > Check for updates…** shows an error. Drafts and pre-releases are skipped. A non-blocking banner offers Update now, Skip this version, or Later; nothing is installed until you click. An installed copy downloads and SHA256-verifies `setup.exe` against `SHA256SUMS.txt`, then runs the installer (which keeps the existing location) and closes the app. A portable copy verifies and swaps the exe in place (the running exe is renamed `.old` and deleted on the next start); if the folder is not writable, the releases page is opened instead. An update waits if an Apply or Clean temp files pass is still running. Settings and `state.json` are left alone.
- Help covers the new tabs, each new card, Windows 11, recommended open-source projects (ExplorerPatcher, Open-Shell, Windhawk, Win11Debloat, Chris Titus WinUtil, privacy.sexy, Sophia Script; WuMgr is not recommended), and app updates.

## 1.5.8


- New tweak: **Remove Bing and web results from Start search** (Windows 10 and 11). It turns off Bing suggestions and web results in Start / taskbar search. Local search of apps, settings and files stays on. The Windows Search service and indexing are not turned off. Search highlights stay on the Spotlight card. `AllowCloudSearch` is not set, so OneDrive and SharePoint cloud files can still appear in Search. Sign out or restart Explorer to see the change; the app does not restart Explorer for you. Included in Apply all. Revert restores the previous values.
- New tweak: **Turn off “Let’s finish setting up your device” prompts** (SCOOBE, Windows 10 and 11). It turns off `ScoobeSystemSettingEnabled` and the related post-update welcome experience (`SubscribedContent-310093Enabled`). Related Settings suggestion values stay on the Spotlight card and are not written again here. Included in Apply all. Revert restores the previous values. These two values were previously applied as part of Update notifications and Spotlight; they now have their own card so you can turn the prompt off without those other tweaks.
- God Mode detection: Verify, the launch check, and Apply now treat God Mode as present if any folder on your Desktop or the Public Desktop is named exactly `{ED7BA470-8E54-465E-825C-99712043E01C}`, or ends with that ID after a dot, regardless of capital letters. If one is already there, Apply does not create a second folder. Revert still removes only the folder this app created.

## 1.5.7

- The Apply finished summary (and the same window after Revert or Restore update kill) now names every real problem in plain words in Beginner and Expert mode: the tweak and the specific item, plus any Windows error code, for example “Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA)”. A short hint is added when the cause is known (the app is part of Windows and can't be uninstalled, it is in use, or a reboot is needed). The same line is written to the on-screen log and the log file.
- **Show details** under a problem reveals the raw technical text, in Beginner mode too. In Expert mode the details start open.
- **Open log folder** opens `C:\ProgramData\Win10Tweaks\Logs` in File Explorer. **Copy details** copies the problem list, including the raw text, to the clipboard.
- The heading no longer says “1 real problem(s)”: it is “1 real problem needs your attention” or “N real problems need your attention”.
- Help (Understanding the log, Getting started, and Apply, Verify and Revert) describes where the details live.

## 1.5.6

- New: the app now checks what is already in place before you apply anything. When it opens, after every Apply or Revert, and when you click the new **Re-check** button, it runs the same read-only checks as Verify for each tweak in the background (the window stays usable; each tweak shows “Checking…”). A tweak that is fully in place is unticked and tagged **Already applied**; one that is only partly in place stays ticked and is tagged **Partly applied**. Hover a tag for details. You can still tick a tweak again to re-apply it.
- Nothing is written during the check (no registry, service, task, log file or state.json changes).
- SoftwareDistribution cleanup and Clean temp files are actions, not settings: they get no tag and behave as before.
- Windows 11-only values are skipped on Windows 10 and never cause “Partly applied”.
- Checks that need Administrator rights (installed apps, firewall rules, the service key lock) report **Status unknown** if they cannot be read, instead of guessing.
- Apply all skips tweaks that are already applied, and its confirm window says how many were skipped. Apply selected tells you when a ticked tweak is already applied and will be applied again.
- Help describes the new behavior (Getting started and Apply, Verify and Revert).

## 1.5.5

- About now says “Free software. Use at your own risk — read Help ▸ Known limits. Licensed under GPL v3 or later.” The old “Free for personal use” wording did not match the GPL, which allows any use. The README description of About matches.
- No other changes.

## 1.5.4

- Relicensed from MIT to the GNU General Public License v3 or later (GPL-3.0-or-later). Releases v1.5.4 and later are GPL-3.0-or-later; earlier releases stay under MIT.
- LICENSE is now the unmodified GPL v3 text. A new COPYRIGHT file holds the copyright line and license notice.
- LICENSE and COPYRIGHT are installed next to the exe and included in the portable zip (and removed by the uninstaller).
- About now says “Licensed under GPL v3 or later.” Cargo license = GPL-3.0-or-later. README has a License section.
- No functional changes to the app or installer behavior.

## 1.5.3

- Branding alignment with the other PrimeCrew Software apps. The app name stays PrimeCrew Tweakinator 5000.
- New installations go to `C:\Program Files\PrimeCrew Tweakinator 5000\` by default (no PrimeCrew Software parent folder). Existing installations are found through their Add/Remove Programs entry and updated where they are, never moved; the “Updating existing installation” banner and read-only “Installed in:” path work for both layouts. The Start menu entry stays in the PrimeCrew Software folder and the Publisher stays PrimeCrew Software.
- Uninstall removes only the app's own folder, plus an empty `Program Files\PrimeCrew Software` parent folder only for an installation in the old layout.
- The Temporary allow restore timer finds the installed exe in either layout (the install location recorded by the installer, when it is under Program Files). A portable run still uses the staged copy.
- Download names: `PrimeCrewTweakinator5000-v1.5.3-setup.exe` and `PrimeCrewTweakinator5000-v1.5.3-win64.zip`.
- Copyright: LICENSE starts with “Copyright (C) 2026 PrimeCrew Software”, which is also the exe's LegalCopyright. Cargo authors = PrimeCrew Software.
- Unchanged on purpose: `C:\ProgramData\Win10Tweaks`, and the `Win10Tweaks-*` task and firewall rule names.

## 1.5.2

- Installer: the first page now says clearly whether this is a **New installation** (editable “Install to:” path with Browse) or an update. An update is detected from the existing Add/Remove Programs entry (version and install location, with the program still in that folder) and shows “Updating existing installation: PrimeCrew Tweakinator 5000 v<old> → v<new>” with a read-only “Installed in:” path. The same banner and path appear on a new Ready to Install page.
- An update always installs into the existing folder and is never moved (a silent `/D=` is ignored on an update).
- The last page repeats what happened: “Installed v<new> to <path>” or “Updated to v<new> in <path>”.
- PrimeCrew Software branding is unchanged: Start menu folder, Publisher, removing old shortcuts on upgrade, and removing the brand folder only if it is empty.
- The app itself is unchanged apart from the version number.

## 1.5.1

- Clean temp files now covers both usual places by default, in Beginner and Expert mode: your own temp folder (`%TMP%` / `%TEMP%`, normally `AppData\Local\Temp`) and `C:\Windows\Temp`. Other user accounts' temp folders stay Expert-only, and Expert mode can leave out `C:\Windows\Temp`.
- Your `%TMP%` / `%TEMP%` is cleaned only when it resolves to the standard `<profile>\AppData\Local\Temp`. If it points to a custom folder, it is left alone and the card and confirm window show a “Not used” note.

## 1.5.0

- New **Clean temp files** card (its own card, never part of Apply all, no Revert). **Scan temp files** is read-only and shows how many files and how much space can be cleaned. Beginner mode cleans only your own `%TEMP%`. Expert mode can add `C:\Windows\Temp` and other users' temp folders, and change the age limit (1 hour, 24 hours, 3 days, 7 days).
- **Clean temp files…** asks for confirmation with a required tick: deleted temp files cannot be restored (no Recycle Bin, no undo). Files changed in the last 24 hours are left alone by default. Files in use by other programs are skipped quietly and counted, not reported as errors; their names and the Windows reason are in the log file, and on screen in Expert mode. Empty folders left behind are removed.
- Safety rules: only paths strictly inside the temp folders are touched; symbolic links, junctions and other reparse points are never followed or deleted; a folder is used only if it is named Temp / Tmp and is not the top of a drive; the folder the app runs from is never touched; Clean checks everything again as it runs (the scan is only a preview).
- Optional **Finish cleanup at next restart…** adds only the files that were in use to Windows' delete-at-restart list (`MoveFileExW` + `MOVEFILE_DELAY_UNTIL_REBOOT`). What was scheduled is recorded in `C:\ProgramData\Win10Tweaks\tempclean-pending.json`; after the restart the card shows how many files were cleared and how much space came back. **Cancel scheduled cleanup…** removes only this app's entries and leaves entries from Windows or other programs untouched.
- Help topic: Clean temp files, plus a circled-? tip on the card. Logs and saved state, and Known limits, mention the new file and that temp cleanup cannot be undone.

## 1.4.0

- Pre-flight check (read-only) before Apply, also shown on the main window under This PC: administrator rights, whether the signed-in account is an administrator, the UAC level (info only — never changed), Microsoft Defender Tamper Protection and any third-party antivirus, a mismatch between the elevated and signed-in accounts, a pending reboot, and whether this is Windows 10 or 11. If the app is not elevated, a Restart as administrator button asks Windows for a UAC prompt. Each item has a Help link.
- After Apply, Beginner mode shows a summary dialog with counts of changes made, already done (skipped), and real problems, plus next steps (reboot, then Verify). If there were no real problems, it says “Everything worked.” Each real error gets a one-line explanation.
- Friendlier logs: a Beginner-mode legend explains that “Access denied” followed by SET means Windows resisted and the app handled it, and that only red ERROR lines need attention. Protected-task and WaaSMedicSvc lines use plain wording; the raw technical text is in the log file and, in Expert mode, on screen in a quieter style.
- False errors cleaned up: a leftover Store app version that is already gone (HRESULT 0x80073CF1, “Package was not found”) is logged as SKIP, not ERROR. Removing an app for the current user when the all-users remove fails is logged as a successful change with a calm note. The News and interests per-user taskbar value, which Windows often locks, is SKIP when the EnableFeeds policy is already off, and Verify checks that policy instead. Windows 11-only values (the taskbar widgets button, and widgets on the lock screen) are skipped on Windows 10 with no attempt and no error, and Verify does not fail on them.
- About says “Free for personal use. Use at your own risk — read Help ▸ Known limits,” plus the MIT license line. An MIT LICENSE file (copyright PrimeCrew Software) is in the repository.
- Help topics: Understanding the log, and Pre-flight check.

## 1.3.0

- Classic menu bar across the top: **File** (Copy PowerShell script, Open logs folder, Exit), **View** (Theme: System, Dark, Light, High contrast), **Options** (Expert mode, default off), and **Help** (Help contents / F1, About).
- In-app Help window (resizable, topic list plus article) covering every setting and feature in plain language. Tweak topics include a registry list generated from the same catalog the app uses. A Help link on each tweak and in the OneDrive wizard opens the matching topic.
- Circled question-mark tips next to settings, actions and wizard steps: hover for a short explanation, click to open Help. Shown in Beginner mode, and more quietly in Expert mode.
- About PrimeCrew Tweakinator 5000 popup under Help (icon, name, version, PrimeCrew Software, a one-line description, private-build / MIT note). About is no longer listed under Options.

## 1.2.0

- Rebranded to PrimeCrew Tweakinator 5000. Publisher / CompanyName is PrimeCrew Software.
- The exe is now `PrimeCrewTweakinator5000.exe`.
- Full x64 installer (`PrimeCrewTweakinator5000-v1.2.0-x64-Setup.exe`) installs to `C:\Program Files\PrimeCrew Software\PrimeCrew Tweakinator 5000\`, puts a Start menu shortcut in the PrimeCrew Software folder, and registers an Add/Remove Programs entry (Publisher PrimeCrew Software, DisplayVersion 1.2.0, app icon, uninstaller). It requires administrator rights and is 64-bit only. An upgrade removes previous shortcuts first so they do not duplicate. Uninstalling does not revert applied tweaks and does not delete `C:\ProgramData\Win10Tweaks`. The PrimeCrew Software Start menu folder is removed only if it is empty; the parent Program Files folder is left in place if other apps are there.
- Portable zip `PrimeCrewTweakinator5000-v1.2.0.zip` ships alongside the installer in every release.
- Temporary-allow restore timer: when running from the installed location, the SYSTEM task points at the installed exe; a portable run still stages a copy at the previous fixed path so a timer created by an older build still fires. Restore update kill clears the task and the staged copy, and never deletes the installed exe.

## 1.1.0

- Version numbers in the app (window title, header, and Options › About), in the exe version info (`FileVersion` / `ProductVersion`), and in the portable zip name.
- Source published to GitHub. Built binaries are attached to Releases, not committed.

## 1.0.0 (unversioned at the time)

The first builds shipped without a version number in the app or the zip name. In order:

- Initial PowerShell kit and portable Rust (eframe/egui) GUI: Apply / Verify / Revert, UAC self-elevation (`requireAdministrator`), confirmation before apply, System Restore point on by default, and a copy-to-clipboard / export PowerShell fallback.
- UI restyle: System, Dark, Light, and High contrast themes, plus text size 75–300%.
- Hard Windows Update kill (policies, no phone home, forced services including a locked WaaSMedicSvc key, protected tasks, outbound firewall rules) plus Temporary allow updates and Restore kill (timed or until restored).
- Guided OneDrive removal wizard (files local first, stop sync, uninstall, block; files are never deleted), with beginner explanations and warnings, and an Expert mode toggle (default off) in Options.
- App previously released under an earlier name, with the app icon on the exe and in the header. Machine-specific name references removed so the app can be shared with friends.
