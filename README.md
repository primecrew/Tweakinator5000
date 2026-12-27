# Tweakinator 5000

**Tweakinator 5000** is a free, open-source **Windows 10 and Windows 11 tweaking and debloating utility** (portable GUI + PowerShell kit) from **PrimeCrew Software**. Use it for conservative, reversible tweaks: disable automatic Windows Updates, block the Windows 11 upgrade (pinned to 22H2), remove Copilot and OneDrive, disable Recall and Click to Do, remove Bing web results from Start search, turn off Spotlight, lock-screen widgets and the advertising ID, restore the classic Windows 11 right-click menu, keep a local Windows account, stop the Windows 11 AI Components Host (`WSAIFabricSvc`) preloading AI models, turn off AI in Google Chrome, stop Microsoft Edge recommending itself as the default PDF viewer, stop Adobe Acrobat's AcroTray tray helper, save/restore desktop icon layouts, and clean temp files and browser caches. Nothing changes until you confirm, and you can **Verify** or **Revert** anytime.

![Tweakinator 5000, with the menu bar and circled question-mark tips](docs/screenshots/01-main-menu-bar.png)

## Download

Get the latest files from the **[Releases page](https://github.com/primecrew/Tweakinator5000/releases/latest)** (no GitHub account needed). The current release is **v2.3.0**.

- **Installer version (recommended)** — [Tweakinator5000-v2.3.0-setup.exe](https://github.com/primecrew/Tweakinator5000/releases/download/v2.3.0/Tweakinator5000-v2.3.0-setup.exe)  
  A normal setup. It adds a Start menu entry under PrimeCrew Software and appears in Add/Remove Programs.

- **Portable version (no install) — [Tweakinator5000-v2.3.0-win64.zip](https://github.com/primecrew/Tweakinator5000/releases/download/v2.3.0/Tweakinator5000-v2.3.0-win64.zip)**  
  Unzip anywhere, run `Tweakinator5000.exe`. Nothing gets installed, and you can run it from a USB stick.

Each release also includes a `SHA256SUMS.txt` of the setup and the zip, which the in-app updater checks before installing an update.

**Requirements:** Windows 10 or Windows 11, 64-bit (Windows 10 aimed at Pro 22H2). The app asks for administrator permission (a UAC prompt) when you run it. The GUI needs a GPU/driver with OpenGL 2+ (normal on real hardware; may fail in a bare VM or some RDP sessions). No extra runtime. The app sends no telemetry. An optional HTTPS check of GitHub Releases can look for a newer version of this app (on by default; turn it off under Options, or in Tweakinator.ini). The hard Windows Update kill does not block that check.

The exe is unsigned, so Windows SmartScreen may say “Windows protected your PC.” Click **More info**, then **Run anyway**.

**Installer details:** the setup is 64-bit only. A new installation goes to `C:\Program Files\Tweakinator 5000\` by default. An existing installation (including one from 1.5.3–1.6.3 in `C:\Program Files\PrimeCrew Tweakinator 5000\`, or from 1.5.2 or earlier in `C:\Program Files\PrimeCrew Software\PrimeCrew Tweakinator 5000\`) is updated where it is and never moved. The Start menu entry stays in the **PrimeCrew Software** folder, now labelled **Tweakinator 5000**. An upgrade removes the old `PrimeCrewTweakinator5000.exe` and previous shortcuts, and migrates the Add/Remove Programs entry so there is no leftover name.

The installer says plainly what it is about to do. A **new installation** shows “New installation” with an editable **Install to:** path and a Browse button. When the app is already installed (found through its Add/Remove Programs entry: version and install location), the first page and the Ready to Install page show **“Updating existing installation: Tweakinator 5000 v<old> → v<new>”** with a read-only **Installed in:** path. An update is never moved; it always goes into the existing folder (a silent `/D=` is ignored on an update). The last page says “Installed v<new> to <path>” or “Updated to v<new> in <path>”.

| New installation | Updating an existing installation |
|---|---|
| ![New installation page with an editable Install to path and Browse button](docs/screenshots/10-installer-new.png) | ![Updating existing installation banner with a read-only Installed in path](docs/screenshots/12-installer-update.png) |
| ![Installation complete: the installed version and the chosen path](docs/screenshots/11-installer-new-finish.png) | ![Update complete: the updated version and the existing path](docs/screenshots/14-installer-update-finish.png) |

**Portable details:** unzip and run `Tweakinator5000.exe` from any folder (for example `C:\Apps\Tweakinator5000\` or a USB stick). An in-app update of an older portable copy downloads the new exe name, renames `PrimeCrewTweakinator5000.exe` to `.old`, and starts `Tweakinator5000.exe`.

**Uninstall:** use Add/Remove Programs or `uninstall.exe` in the install folder. Uninstalling removes the app, its Start menu shortcut, and the Add/Remove Programs entry. It does **not** revert any tweaks you applied, and it does **not** delete logs, recorded originals, or backups under `C:\ProgramData\Win10Tweaks`. Revert stays an in-app action: if you want your previous Windows settings back, run the app and click **Revert** before uninstalling. The uninstaller also shows this note. The **PrimeCrew Software** Start menu folder is removed only if it is empty. For an older install that lives in `C:\Program Files\PrimeCrew Software\`, that parent folder is removed only if it is empty (other PrimeCrew Software apps may be there).

**Compatibility:** state, logs and backups stay under `C:\ProgramData\Win10Tweaks\` (logs in `Logs\`, state in `state.json`, UI prefs in `ui.json`, temporary-allow state in `tempallow.json`, temp files scheduled for the next restart in `tempclean-pending.json`). Scheduled task and firewall rule names still use the `Win10Tweaks-*` prefix, so this release continues to manage tweaks applied by earlier builds. Version history is in [CHANGELOG.md](CHANGELOG.md).

## Documentation

Guides that also appear in **Help** (F1) live under [docs/](docs/README.md):

- [Keep this a local account](docs/keep-local-account.md)
- [Installing Windows 11 with a local account](docs/install-windows-11-local-account.md) (December 2026)
- [PowerShell kit](scripts/README.md)
- [Installer notes](installer/README.md)

## What it is

A portable, admin-only GUI (Rust, eframe/egui) for a small set of Windows 10 and Windows 11 tweaks, with the same actions available as PowerShell scripts. The app sends no telemetry; an optional HTTPS check of GitHub Releases can look for a newer version. It is not a "tweaker" that silently writes dozens of undocumented keys. Each tweak is listed, confirmed, logged (old → new), and can be verified or reverted.

## What it does

You tick the tweaks you want, review the exact changes, and confirm. The default path creates a System Restore point first (Apply aborts if that fails while the box is ticked). Afterward you can **Verify** (read-only PASS / FAIL / WARN) or **Revert** (restores the values recorded in `state.json`). A **Copy PowerShell** button puts an equivalent self-contained script on the clipboard, and **Export PS kit** writes the script folder next to the exe.

The OneDrive removal wizard, **Clean temp files**, **Clean browser cache**, and **Quick fixes** (on the Tools tab) are separate, guided tools. None of them is ever part of Apply all.

## Feature summary

### Hard Windows Update kill, Temporary allow, and Restore kill

**Kill Windows Update hard** (default; the conservative **policy only** option skips services, tasks, the firewall and the no-connect policies):

- Policies: `NoAutoUpdate=1`, `AUOptions=1`, `NoAutoRebootWithLoggedOnUsers=1`, `SetDisableUXWUAccess=1` (hides *Check for updates*), Store `AutoDownload=2`.
- No phone home: `DoNotConnectToWindowsUpdateInternetLocations=1` and `DisableWindowsUpdateAccess=1`. Microsoft documents that both apply only when an intranet update server is set, so `WUServer` / `WUStatusServer` are set to `http://127.0.0.1:8530` (a local address that serves nothing) and `AU\UseWUServer=1`. Delivery Optimization: `DODownloadMode=99`.
- Services `wuauserv`, `UsoSvc`, `WaaSMedicSvc` and `uhssvc` (if installed) are set to Start=4 and stopped. If a normal write is refused, the app takes ownership of the **service registry key only** (never a file or binary). For `WaaSMedicSvc` it also adds a deny ACE so SYSTEM cannot Set Value on that one key. The original owner and SDDL are saved in `state.json`. No `sc sdset`, no replaced binaries.
- Protected tasks under `\Microsoft\Windows\WaaSMedic\`, `\UpdateOrchestrator\` and `\WindowsUpdate\` are disabled, using a temporary SYSTEM task `\Win10Tweaks\Win10Tweaks-SysHelper` when an administrator is refused.
- Outbound firewall rules `Win10Tweaks-NoWU-{wuauserv,UsoSvc,WaaSMedicSvc,uhssvc}`.

Side effects: no cumulative or consumer-ESU patches, no Store installs or updates, no Features on Demand / .NET 3.5 installs, Defender definitions not via Windows Update (use `Update-MpSignature -UpdateSource MMPC`), and the Settings > Windows Update page may be blank.

**Temporarily allow updates** lifts only what the Microsoft Store needs: the no-connect and dummy-server policies, the `Win10Tweaks-NoWU-*` firewall rules, and `wuauserv` / `UsoSvc`. `NoAutoUpdate` and the WaaSMedic lock stay, so Windows does not auto-install OS updates in the window. Durations: until you click **Restore update kill**, or 30 / 60 / 120 minutes. State is in `C:\ProgramData\Win10Tweaks\tempallow.json`. A timed allow also registers a one-shot SYSTEM task `\Win10Tweaks\Win10Tweaks-RestoreWUKill`. When the app is running from the installed location, that task points at the installed exe. When it is running as a portable copy, the exe is staged at `C:\Program Files\Win10Tweaks\win10_tweaks.exe` (the same path earlier builds used) so SYSTEM never runs a user-writable file, and a timer created by an older build still fires. **Restore update kill** re-applies Updates exactly like Apply, and clears the task and any staged copy (it never deletes the installed exe).

WinGet packages from the `winget` source (for example PowerToys) usually update without lifting the kill. Microsoft Store / `msstore` apps (for example the ChatGPT app) need Temporary allow.

### Already applied check

When the app opens (and after every Apply or Revert, or when you click **Re-check**), it runs the same read-only checks as Verify for each tweak, in the background, and **unticks tweaks that are already fully in place**. Each one gets an **Already applied** tag; a tweak that is only partly in place stays ticked with a **Partly applied** tag so Apply can finish the job. Hover a tag to see what is in place and what is missing. Nothing is written during the check.

- Tick an already-applied tweak again to re-apply it (or to revert it with Revert selected). A box you changed by hand is left alone by the check.
- **Apply all** skips tweaks that are already applied and the confirm window says how many.
- SoftwareDistribution cleanup, Clean temp files, and Quick fixes are actions, not settings, so they get no tag and behave as before.
- Windows 11-only values are not checked on Windows 10, so they never cause “Partly applied”.
- A check that needs Administrator rights (installed apps, firewall rules) and cannot be read shows **Status unknown** instead of guessing.

![Main window with Already applied and Partly applied tags (sample data)](docs/screenshots/01-main-menu-bar.png)

![Apply all confirm window: 3 already applied, skipped (sample data)](docs/screenshots/15-apply-all-skipped.png)

### Verify and Revert

**Verify** is read-only and reports PASS / FAIL / WARN for every setting. With the hard kill, it **FAIL**s on gaps (a service not Start=4, a missing no-connect policy, an unlocked WaaSMedicSvc key, or a missing firewall rule).

**Revert** restores recorded originals (policies, service start types, the WaaSMedicSvc key owner and SDDL, tasks, firewall rules). It cannot recreate an unknown prior state and does not reinstall removed apps.

### Windows 11 upgrade block (pinned to 22H2)

`TargetReleaseVersion=1`, `ProductVersion="Windows 10"`, `TargetReleaseVersionInfo="22H2"` (22H2 is the final Windows 10 release), `DisableOSUpgrade=1`, plus `AllowOSUpgrade=0` and the Store `DisableOSUpgrade=1` policy.

### Copilot removal

Policies `TurnOffWindowsCopilot=1` (HKCU and HKLM), hide the taskbar button, disable the Edge Copilot sidebar, stop Copilot processes, and remove the `Microsoft.Copilot` Appx (and `Microsoft.MicrosoftOfficeHub` unless you tick "keep Microsoft 365"). Provisioned packages are removed and a Deprovisioned key is written so updates are less likely to put it back.

### Lock screen Spotlight, widgets and news

Content Delivery Manager values, CloudContent policies, Feeds / widgets / news-and-interests policies, and the taskbar Widgets button. CloudContent Spotlight policies are scoped by Microsoft to Enterprise/Education; on Pro the ContentDeliveryManager values do the real work (Verify may WARN on those policies).

There is no documented registry switch for the Windows 10 lock-screen Weather / Daily Wonder cards (2025+). One-time manual fix: Settings > Personalization > Lock screen → Background = *Windows spotlight* → status/widget app = *None* → Background back to *Picture*.

### Remove Bing and web results from Start search

Stops Start search (and the taskbar search box) showing Bing or other web results and web suggestions. Searching for apps, settings and files on this PC still works. The Windows Search service and indexing are not turned off. `AllowCloudSearch` is not set, so OneDrive and SharePoint cloud files can still appear in Search. Search highlights stay on the Spotlight card (`EnableDynamicContentInWSB`). Sign out or restart Explorer to see the change; the app does not restart Explorer for you. Works on Windows 10 and Windows 11; the Windows 11-only Settings toggle is skipped on Windows 10.

### Turn off “Let’s finish setting up your device” prompts

Turns off the SCOOBE (“Let’s finish setting up your device”) prompts on Windows 10 and 11, including the related post-update Windows welcome experience. Related Settings suggestion values stay on the Spotlight card and are not written again here. If the prompt is already on screen, dismiss it; it should stay away after a sign-out, or the next time Windows would have shown it.

### Start account and backup nags (Windows 11)

Stops Start nagging about a Microsoft account, and turns off the Windows Backup reminder toast. Windows 11 only (the card is hidden on Windows 10). `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_AccountNotifications=0`, and the Windows Backup reminder toast (`Windows.SystemToast.BackupReminder\Enabled=0`). See the in-app Help topic.

### Keep this a local account

Stops Settings from adding a Microsoft account or switching this Windows sign-in to one. It sets the official **Accounts: Block Microsoft accounts** policy to **Users can’t add Microsoft accounts** (`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\NoConnectedUser=1`). It does **not** use the stricter value 3, which would also stop existing Microsoft accounts signing in to Windows.

Accounts already linked to a Microsoft account can still sign in to Windows. The Microsoft Store, Xbox, OneDrive, Mail and Office can still sign in per app. No restart is required. The card is on the **Privacy & Clutter** tab, is included in **Apply all**, and works on Windows 10 and Windows 11.

The card also lists the user accounts on this PC and whether each one is a local account or is linked to a Microsoft account. That check never reads the SAM database. A linked email is shown only for the account the app is running as, and only on the card — never in the log.

If this account is already linked, use **Settings > Accounts > Your info > Sign in with a local account instead**, then Apply this tweak. For a clean Windows 11 install that never uses a Microsoft account, see [Installing Windows 11 with a local account](docs/install-windows-11-local-account.md). Full details: [Keep this a local account](docs/keep-local-account.md), or **Help > Keep this a local account** in the app.

![Privacy & Clutter tab, scrolled to Keep this a local account](docs/screenshots/35-tab-privacy-local-account.png)

![Help topic: Keep this a local account](docs/screenshots/33-help-local-account.png)

### Installing Windows 11 with a local account

Windows 11 still supports local accounts; the setup screens (OOBE) have been closing in-setup shortcuts. As of December 2026, the reliable route is [Rufus](https://rufus.ie/): tick both **Remove requirement for an online Microsoft account** and **Create a local account with username**. Microsoft removed the `OOBE\BYPASSNRO` script in 2025, and `start ms-cxh:localonly` is blocked on current builds. Step-by-step: [Installing Windows 11 with a local account](docs/install-windows-11-local-account.md), or the matching in-app Help topic.

![Help topic: Installing Windows 11 with a local account](docs/screenshots/34-help-install-local-account.png)

### Turn off the advertising ID

Turns off the advertising ID that apps can use for targeted ads: `HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo\Enabled=0`, plus the machine policy `HKLM\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo\DisabledByGroupPolicy=1` (Microsoft scopes the policy to some editions, so Verify may show it as a warning). Windows 10 and 11. On the **Privacy & Clutter** tab and **on by default**, like the other ads and suggestions cards.

![Help topic: Turn off the advertising ID](docs/screenshots/37-help-advertising-id.png)

### Solid black taskbar (optional)

Cosmetic, **off by default** and not part of Apply all (Start & Taskbar tab, Windows 10 22H2 and Windows 11). Sets Windows mode to dark (`SystemUsesLightTheme=0`; app mode is not changed), accent color on Start and taskbar (`ColorPrevalence=1`), transparency off (`EnableTransparency=0`), `StartColorMenu` and `AccentColorMenu` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent` to black, and entries 4 to 6 of the binary `AccentPalette` (the Start and taskbar shades) to black, keeping the other palette colors. Settings does not offer pure black, which is why the values are written directly. The taskbar usually turns black at once; otherwise restart Explorer or sign out. It changes your current accent color. Revert restores the original values and the exact original palette bytes. Picking a new accent color in Settings overwrites it.

![Help topic: Solid black taskbar](docs/screenshots/38-help-black-taskbar.png)

### Faster menus (optional)

Sets `HKCU\Control Panel\Desktop\MenuShowDelay` to `200` (Windows default `400`) so menus open sooner on hover. Explorer & Desktop tab, off by default, Windows 10 and 11. Sign out and back in to see it. Revert restores the original value.

![Help topic: Faster menus](docs/screenshots/40-help-faster-menus.png)

### Taskbar click opens last active window (optional)

Sets `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\LastActiveClick=1`, so clicking a taskbar button opens that app's last active window instead of the thumbnail list. Start & Taskbar tab, off by default. Works on Windows 10; some Windows 11 builds ignore it (Verify shows a warning, not a failure). Revert removes it or restores the original.

![Help topic: Taskbar click opens last active window](docs/screenshots/39-help-last-active-click.png)

The four new cards are on the Start & Taskbar, Explorer & Desktop and Privacy & Clutter tabs (see the tab screenshots above). Apply selected shows exactly what each one will write before anything changes:

![Confirm apply listing the four new v2.1.0 tweaks](docs/screenshots/36-apply-confirm-new-tweaks.png)

### Stop the Windows AI Components Host preloading AI models (optional)

![Privacy & Clutter tab, scrolled to the two v2.2.0 Windows 11 cards](docs/screenshots/41-tab-privacy-ai-cards.png)

On some Windows 11 PCs the **Windows AI Components Host** service (`WSAIFabricSvc`) starts several `WorkloadsSessionHost.exe` processes that preload AI models and can hold several GB of RAM even when no AI feature is in use. This card stops the service and sets its start type to **Manual**, so it does not start by itself. It is **never set to Disabled** (Disabled has been reported to cause missing taskbar or tray icons).

The card is on the **Privacy & Clutter** tab, is **off by default** and not part of Apply all. It is shown only on Windows 11 when the service is installed (the service exists from Windows 11 24H2; Manual by default on 24H2, Automatic on 25H2 and later). The app uses the Windows Service Control Manager directly, with no PowerShell. The original start type, including delayed auto-start, is saved, and Revert puts it back (and starts the service again if it was Automatic).

**Warning:** Recall, Click to Do, semantic search and similar AI features may stop working while the service is stopped. Windows may start the service again, and an update may reset its start type. If Verify shows it running or Automatic again, tick the card and Apply again. Verify checks that the start type is Manual and reports how many `WorkloadsSessionHost.exe` processes are running and how much memory they use.

### Memory for graphics and AI acceleration (detect only)

"Memory for graphics and AI acceleration" is a hidden Windows 11 setting (internal name IntelligentCarveout) seen only in Insider Experimental build 29648.1000 (August 2026), on unified-memory PCs with an NPU. Microsoft has not documented where it is stored, so this card is **detection only** and changes nothing. It is on the **Privacy & Clutter** tab and is shown only on Windows 11 when the unified-memory Settings handler (`SettingsHandlers_UnifiedMemory.dll`) is present. Apply, Verify and Revert only write a report to the log: whether that file is present. The setting's current value is not read.

Apply selected shows exactly what each of the two cards will do before anything changes:

![Confirm apply listing the two new v2.2.0 Windows 11 cards](docs/screenshots/42-apply-confirm-ai-cards.png)

![Help topic: Stop the Windows AI Components Host preloading AI models](docs/screenshots/43-help-ai-components-host.png)

![Help topic: Memory for graphics and AI acceleration (detect only)](docs/screenshots/44-help-unified-memory.png)

### Turn off AI in Google Chrome (optional)

Turns off Google Chrome's built-in AI features with Chrome's own policies under `HKLM\SOFTWARE\Policies\Google\Chrome`: 18 REG_DWORD values. The off value is 1 for `AIModeSettings`, `GeminiSettings`, `GeminiActOnWebSettings`, `GeminiSparkSettings`, `GeminiChromeFileUploadSettings`, `SearchContentSharingSettings`, `SmartTabSharingSettings`, `ThirdPartyAiChatSettings`, `ChromeSuggestionsSettings` and `GenAILocalFoundationalModelSettings`; 2 for `HelpMeWriteSettings`, `CreateThemesSettings`, `DevToolsGenAiSettings`, `AutofillGenAiSettings`, `AutomatedPasswordChangeSettings`, `VoiceTypingSettings` and `TryOnYouSettings`; and 0 for `BuiltInAIAPIsEnabled`. It is on the **Privacy & Clutter** tab, opt-in and not part of Apply all, on Windows 10 and 11, and shown only when Google Chrome is installed. Originals are saved first. Verify reads all 18 back; `chrome://policy` in Chrome lists them. Revert restores the originals, deletes only the values this card added, and removes the Chrome policy key only if it is then empty.

Chrome shows **Managed by your organization** while these policies are set (Revert removes it). The downloaded on-device AI model is deleted. Websites that use Chrome's built-in AI APIs get errors. Visiting gemini.google.com on the web is not blocked.

### Stop Edge's default PDF viewer recommendation (optional)

Stops Microsoft Edge from recommending itself as the default PDF viewer. It is on the **Privacy & Clutter** tab, right after **Remove Copilot**, opt-in and not part of Apply all, on Windows 10 and 11.

Apply writes `ShowPDFDefaultRecommendationsEnabled` = 0 (REG_DWORD) under `HKLM\SOFTWARE\Policies\Microsoft\Edge`, creating the key if it is missing, after saving the original value or its absence. 0 means no recommendations; a missing value or 1 means they are shown. Supported by Edge 93 and later; restart Edge to see it. Verify reads the value back and warns if the per-user value under `HKCU\Software\Policies\Microsoft\Edge` is 1. Revert restores the original or deletes the value if it was not set before, and removes the Edge policy key only if this card created it and it is empty afterwards. Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account. The kit script is `scripts\Disable-EdgePdfRecommendation.ps1`.

### Stop Adobe Acrobat's AcroTray tray helper (optional)

Stops Adobe Acrobat's `AcroTray.exe` ("Acrobat Assistant") and keeps it from coming back. It is on the **Privacy & Clutter** tab, opt-in and not part of Apply all, on Windows 10 and 11, and shown only when Adobe Acrobat or Acrobat Reader is installed.

Apply ends running `AcroTray.exe` processes, saves and removes every Run entry (HKLM, WOW6432Node and HKCU) whose command starts `AcroTray.exe`, moves Startup-folder shortcuts that start it to a backup folder under `C:\ProgramData\Win10Tweaks`, and blocks every launch of `AcroTray.exe` with an Image File Execution Options `Debugger` that points to the Windows stub `systray.exe` (which does nothing and exits). That block also covers relaunches by an Adobe update that puts the startup entry back, by the Adobe right-click menu entries, or by Acrobat itself. `AcroTray.exe` itself is not renamed, deleted or modified, so Windows Installer repair is not triggered, and Acrobat, its updater and its services are not changed. Features that use the tray helper may not work while it is blocked. Verify checks the startup entries, the launch block and that `AcroTray.exe` is not running. Revert restores the saved entries and shortcuts and removes the block.

### Turn off Recall and Click to Do

When Recall or Click to Do is present (typically a Copilot+ PC), this card turns off snapshot saving and Click to Do through the official WindowsAI policies. The card is hidden when those features are not present. A restart is needed to fully remove Recall.

### SoftwareDistribution cleanup

Optional and unticked by default. Deletes only `Download\*`, `PostRebootEventCache.V2\*` and `ReportingEvents.log` under `SoftwareDistribution`. Never touches `DataStore`. Refuses if a reboot is pending or TrustedInstaller is running (override is available, not recommended).

### God Mode

Creates a God Mode folder on the running account's Desktop (`God Mode.{ED7BA470-8E54-465E-825C-99712043E01C}`). Verify and the launch check treat God Mode as already present if any folder on your Desktop or the Public Desktop is named exactly `{ED7BA470-8E54-465E-825C-99712043E01C}`, or ends with that ID after a dot (for example `God Mode.{ED7BA470-8E54-465E-825C-99712043E01C}`), regardless of capital letters. If one is already there, Apply does not create a second folder. Revert removes only the folder this app created.

### OneDrive removal wizard (beginner and Expert modes)

A step-by-step wizard, never part of Apply all. **Your files are never deleted**; the OneDrive folder stays on the PC.

1. **Check files** (read-only): installation, linked accounts, OneDrive folders, whether Desktop / Documents / Pictures (and Music / Videos / Downloads) still point into OneDrive, and how many files are cloud-only. Helpers: open OneDrive, open the folder, **Download all files to this PC**, **Copy my folders back** (copy only, never deletes; name conflicts are skipped and logged). Next stays disabled while a known folder is in OneDrive or any file is cloud-only. Beginners can skip the check only through a separate warning with a required tick. A mismatch between the elevated account and the signed-in user can never be overridden; the wizard is locked.
2. **Stop sync**: guided Unlink this PC, then (after a confirm) close OneDrive, remove the Run entry, disable `OneDrive*` scheduled tasks. All recorded.
3. **Remove** (warning + required tick): optional restore point, uninstall (`OneDriveSetup.exe`, `winget` only as a last resort), block policies, optionally hide the Explorer side-bar entry and stop new user accounts getting OneDrive. Then a finish screen with Undo instructions.

**Undo** restores every recorded value and explains how to reinstall OneDrive. It does not move folders back into OneDrive.

**Expert mode** (Options, off by default, saved in `ui.json`): skips the welcome screen and the explanations / (i) tips, and shows registry paths, attrib flags and counts. It keeps the files gate, every destructive confirm, and all Apply / Revert confirmations.

### Clean temp files

![Clean temp files card after a scan: 4,812 files, 2.3 GB can be cleaned](docs/screenshots/07-clean-temp-scan.png)

Its own card on the main window, never part of Apply all, and there is no Revert for it.

1. **Scan temp files** (read-only) counts what could be cleaned, for example “4,812 files, 2.3 GB can be cleaned”. By default it looks at the two usual places: your own temp folder (`%TMP%` / `%TEMP%`, normally `AppData\Local\Temp`) and `C:\Windows\Temp`. Your `%TMP%` / `%TEMP%` is cleaned only when it is the standard `AppData\Local\Temp`; if it points to a custom folder, it is left alone and the card shows a note. Expert mode can also add other user accounts' `AppData\Local\Temp` folders, leave out `C:\Windows\Temp`, and change the age limit.
2. **Clean temp files…** opens a confirm window that says plainly that **deleted temp files cannot be restored** (no Recycle Bin, no undo) and needs a tick. Then the app deletes what it can.
3. Files that another program has open (mouse or keyboard software, Teams, a browser, a running installer) are skipped quietly and counted, not reported as errors. In Beginner mode their names go to the log file only; Expert mode also shows them on screen with the Windows reason.
4. Optional **Finish cleanup at next restart…** hands just those leftover files to Windows' own delete-at-restart list (`MoveFileExW` with `MOVEFILE_DELAY_UNTIL_REBOOT`, stored in `PendingFileRenameOperations`). Windows deletes them early in startup, before services and programs start. What was scheduled is recorded in `C:\ProgramData\Win10Tweaks\tempclean-pending.json`, so after the restart the card shows how many files were cleared and how much space came back. **Cancel scheduled cleanup…** removes only this app's entries from that list before you restart.

![Confirm window: deleted temp files cannot be restored](docs/screenshots/08-clean-temp-confirm.png)

Safety rules: files and folders changed in the last 24 hours are left alone (Expert: 1 hour, 3 days, or 7 days). Only paths strictly inside the temp folders are touched; symbolic links, junctions and other reparse points are never followed or deleted. A folder is used only if it is named `Temp` / `Tmp` and is not the top of a drive, and your own temp folder only if it is the standard `AppData\Local\Temp`, so a custom `TEMP` setting such as `C:\` or `D:\Scratch` is left alone. The folder the app is running from is never touched. Empty folders left behind are removed. The scan is only a preview: Clean checks everything again as it runs. Until you restart after scheduling, the pre-flight check reports a pending reboot.

![After cleaning: files in use can be finished at the next restart](docs/screenshots/09-clean-temp-restart.png)

#### Delete all temp files (now, or at the next restart)

The card has two choices: **Old leftovers only** (the default, with the 24-hour rule above) and **Delete all temp files**. Delete all deletes everything inside the same standard temp folders, whatever its age. It never touches anything outside them: only your own `AppData\Local\Temp` (`%TEMP%`) and `C:\Windows\Temp` (plus other accounts' `AppData\Local\Temp` in Expert mode). Temp files you made yourself anywhere else, such as `C:\Temp`, `D:\Scratch`, your Desktop or Documents, or a custom `%TEMP%`, are never touched in any mode. A folder that an installer is set to resume from after a restart (listed in `RunOnce`) is kept.

- **Delete all temp files now…** works like Clean (same confirm and tick): files in use are skipped and counted.
- **Delete all at next restart…** clears the folders as Windows starts, before you sign in, so tray apps like Logitech Options+, Teams or Discord have not opened their temp files yet. It registers a one-time SYSTEM task, `\Win10Tweaks\Win10Tweaks-BootTempClean`. The task runs an admin-only copy of the app (`C:\Program Files\Win10Tweaks\Tweakinator5000-bootclean.exe --boot-temp-clean --root "…"`), then deletes itself. Your own temp folder is worked out when you schedule it (SYSTEM has a different `%TEMP%`) and written into the task's command line. At startup each folder is checked again: it must be `C:\Windows\Temp` or the standard `AppData\Local\Temp` of a real account on the PC, or it is refused. While it is pending, the card offers **Restart now…** (asks first, then restarts in 20 seconds; `shutdown /a` stops it) and **Cancel startup cleanup…**. After the restart, the card shows what was freed (record: `C:\ProgramData\Win10Tweaks\tempclean-boot.json`; log: `Logs\GUI-TempBootClean-<date>-<time>.log`).

![Delete all temp files selected, with Delete all temp files now and Delete all at next restart](docs/screenshots/27-clean-temp-delete-all.png)

![Confirm window for Delete all temp files at next restart, listing the exact folders](docs/screenshots/28-clean-temp-boot-confirm.png)

![Card after scheduling: set for the next restart, with Restart now and Cancel startup cleanup](docs/screenshots/29-clean-temp-boot-pending.png)

### Clean browser cache

Its own card on the Cleanup tab, under Clean temp files. It is never part of Apply all.

1. **Find browsers and scan cache** (read-only) finds the browsers on this PC, from Windows' list of installed browsers (`StartMenuInternet`) and their data folders. It lists each one with its profiles and cache size. Supported: Microsoft Edge (and Beta / Dev / Canary), Google Chrome (and Beta / Dev / Canary), Chromium, Brave, Vivaldi, Opera, Opera GX, Yandex, Mozilla Firefox, LibreWolf, Waterfox, Floorp and Zen. Chromium profiles come from `Local State` plus the `Default` / `Profile N` folders; Firefox-family profiles come from `profiles.ini`.
2. Only cache folders are ever opened. In a Chromium profile, that means `Cache`, `Code Cache`, `GPUCache`, `DawnCache`, `DawnGraphiteCache`, `DawnWebGPUCache`, `Media Cache`, `Application Cache`, `Service Worker\CacheStorage` and `Service Worker\ScriptCache`, plus `ShaderCache`, `GrShaderCache` and `GraphiteDawnCache` in `User Data`. In a Firefox-family profile, it means `cache2`, `startupCache` and `thumbnails` under `AppData\Local`. **Never touched:** cookies and sign-ins, saved passwords, history, bookmarks, open tabs and sessions, extensions, settings, and site data (Local Storage, IndexedDB).
3. A browser that is running cannot be selected. Close it and scan again; the app never closes a browser for you. Edge often keeps running in the background (Startup boost), and the card says so.
4. **Clean selected browser cache…** confirms, with a tick, then empties those folders. The folders themselves stay, files in use are skipped, and links and junctions are never followed. The card then measures again (Verify) and shows what was freed for each browser. Everything is logged in `Logs\GUI-BrowserCacheClean-<date>-<time>.log`.

This works on the account the app runs as, like Clean temp files. If you elevated with a different administrator account, the card says so.

![Clean browser cache after a scan: Chrome and Firefox selected, Edge running and skipped](docs/screenshots/30-browser-cache-scan.png)

![Confirm window: only the browser cache is deleted, with the list of things never touched](docs/screenshots/31-browser-cache-confirm.png)

![After cleaning: freed per browser, measured again](docs/screenshots/32-browser-cache-done.png)

### Quick fixes (icon cache)

![Tools tab: Quick fixes, with Rebuild icon cache selected](docs/screenshots/21-tab-tools.png)

On the **Tools** tab, **Quick fixes** are one-shot repairs. They are not tweaks: they are not part of Apply all, and there is no Verify or Revert for them.

**Rebuild icon cache (missing Start tile/icons)** is for when a pinned Start tile disappears (blank or missing) after you click it, but the app still launches from search. This is usually a ghost pin plus an icon cache glitch. A confirm dialog warns that Explorer will restart (the taskbar and desktop may flicker, and open File Explorer windows close). The app then stops `explorer.exe`, deletes only `iconcache*` files in the signed-in account’s `%LOCALAPPDATA%\Microsoft\Windows\Explorer` folder (never `thumbcache*`, and never any other folder), and starts Explorer again even if some files could not be deleted. Files still in use are skipped and counted. The result is written to the GUI log and shown in the same problem-summary style as Apply.

![Confirm: Explorer will restart before the icon cache is rebuilt](docs/screenshots/22-quick-fix-icon-cache.png)

If the tile is still missing afterwards: search the app, right-click, **Unpin from Start** (even if the tile is already gone), then **Pin to Start** again.

The same repair is in the PowerShell kit as `scripts\Repair-IconCache.ps1` and `scripts\Repair-IconCache.bat`. Verification after running either script: `Get-ChildItem $env:LOCALAPPDATA\Microsoft\Windows\Explorer\iconcache*` should show new files with fresh timestamps (the cache was recreated), `Get-Process explorer` should show Explorer running, and the tile should appear again in Start. If it does not, use the ghost-pin workaround above.

### Desktop icon layout

On the **Tools** tab you can save and restore the positions of icons on the desktop. Save is read-only: it copies `HKCU\Software\Microsoft\Windows\Shell\Bags\1\Desktop` and records the current screen resolution and monitor count. You type the snapshot name on the card (there is no separate Save dialog). Default names are dated and do not include account or computer names. Snapshots are stored under this account’s local app data.

**Before you Save:** Windows only writes icon positions to that registry key at certain moments (when Explorer refreshes or closes). If you just moved icons, press **F5** on the desktop (or right-click the desktop and choose **Refresh**) so the snapshot has the newest positions. The card shows a short reminder next to the Save button.

![Desktop icon layout card on the Tools tab, with the F5 reminder next to Save](docs/screenshots/23-tab-tools-deskicons.png)

Restore asks for confirmation, writes the saved values back, and restarts Explorer so the icons move. If the current screen resolution or monitor count differs from when the snapshot was saved, you get a warning first.

![Restore confirmation with a warning that the screen resolution has changed](docs/screenshots/24-deskicons-restore-confirm.png)

The same disclaimer, and these screenshots, are in **Help > Save and restore the desktop icon layout**.

![Help topic for desktop icon layouts, including the F5 disclaimer and screenshots](docs/screenshots/26-help-deskicons.png)

### Menu bar, Help, and About

A classic menu bar sits across the top:

- **File** — Copy PowerShell script, Open logs folder (`C:\ProgramData\Win10Tweaks\Logs`), Exit.
- **View** — Theme (System, Dark, Light, High contrast). Text size stays in the header (and **Ctrl +/−/0**, **Ctrl+wheel**).
- **Options** — Expert mode (off by default, saved in `ui.json`). Apply-time checkboxes (restore point, policy only, keep Microsoft 365, cleanup override) stay in the Apply options card.
- **Help** — Help contents (F1), and **About Tweakinator 5000…**

The Help window is resizable, with a topic list on the left and readable text on the right. It covers getting started, the pre-flight check, Clean temp files, Clean browser cache, Quick fixes (rebuild the icon cache), desktop icon layouts (with screenshots in that topic), every tweak (what it changes, why you might want it, risks, and how to undo it — registry lists are generated from the same catalog the app uses), keeping a local account, installing Windows 11 with a local account, Temporary allow, the OneDrive wizard step by step, themes, the PowerShell fallback, how to read the log, logs and saved state, uninstalling, and known limits. A small “Help” link on each tweak and in the wizard opens the matching topic. The same guides are also in [docs/](docs/README.md).

Circled question marks (a “?” inside a circle, not a “(?)” label) sit next to settings, actions and wizard steps. Hover for a short explanation; click to open that Help topic. They are shown in Beginner mode and, more quietly, in Expert mode.

The About popup (**Help > About Tweakinator 5000…**) shows the app icon, the name, the version (2.3.0 in this release), “Published by PrimeCrew Software”, a clickable link to the GitHub project ([github.com/primecrew/Tweakinator5000](https://github.com/primecrew/Tweakinator5000)), a one-line description of this Windows 10 and Windows 11 toolkit, and “Free software licensed under the GNU General Public License v3 or later (GPL-3.0-or-later). Use at your own risk — read Help > Known limits.” See [License](#license). About is not listed under Options.

![About Tweakinator 5000: version number, PrimeCrew Software, GitHub link, GPL-3.0-or-later](docs/screenshots/04-about-popup.png)

### Pre-flight check, Apply summary, and friendlier logs

Before Apply writes anything, a read-only **pre-flight check** reports (in plain language, with a Help link for each item): whether the app is elevated (with a **Restart as administrator** button if it is not), whether the signed-in account is an administrator, the UAC level (info only — the app never changes UAC), Microsoft Defender Tamper Protection (info; it does not block these tweaks), any third-party antivirus (which may block or quarantine the app — a whitelist tip is shown), a mismatch between the elevated and signed-in accounts, a pending reboot, and whether this is Windows 10 or 11. The same checklist sits on the main window under **This PC**. Nothing in the check is changed automatically.

After Apply (and after Revert or Restore update kill), a **summary** shows counts of changes made, already done (skipped), and real problems, plus next steps (reboot, then Verify). If there were no real problems, it says “Everything worked.” Each real problem names the tweak and the specific item in plain words, in Beginner and Expert mode (for example “Copilot: couldn't remove Microsoft.Copilot (error 0x80073CFA)”), with a short hint when the cause is known. **Show details** reveals the raw technical text (open by default in Expert mode). **Open log folder** and **Copy details** are on the same window.

![Apply finished: 1 real problem names Copilot and the package, with Show details, Open log folder and Copy details (sample data)](docs/screenshots/06-apply-summary.png)

The log has a Beginner-mode legend: “'Access denied' followed by SET means Windows resisted and the app handled it. Only red ERROR lines need attention.” Lines where Windows protects a task or the WaaSMedic service use plain wording; the raw text is kept in the log file and, in Expert mode, on screen in a quieter style. A leftover Store app version that is already gone, a News and interests value that Windows locks, and Windows 11-only widget values on Windows 10 are no longer reported as errors, and Verify does not fail on them.

### Themes

**System** (follows Windows; default), **Dark**, **Light**, and **High contrast**, chosen from **View > Theme**. Text size 75–300 % via the header buttons, **Ctrl +/−/0**, or **Ctrl+wheel**. Log font size is separate. Saved in `ui.json`.

### PowerShell fallback kit

The same tweaks as scripts in this folder (`Apply-All-Tweaks.ps1` / `.cmd`, `Verify-Tweaks.ps1`, `Revert-Tweaks.ps1`, and `scripts\`). Double-click `Apply-All-Tweaks.cmd` for a UAC prompt, or run from an elevated PowerShell window. `-WhatIf` is a dry run. `scripts\Set-UpdateWindow.ps1 -Allow` / `-Restore` is the Temporary allow / Restore kill path (no timer in the script). `scripts\Remove-OneDrive.ps1` is the wizard's script equivalent (read-only check by default). `scripts\Repair-IconCache.ps1` and `scripts\Repair-IconCache.bat` rebuild the icon cache for a missing Start tile (a one-shot repair, not part of Apply all). From the GUI: **Copy PowerShell (selected)** and **Export PS kit**.

## Safety notes and known limits

- Windows 10 is past end of support (October 14, 2025). Blocking Windows Update also blocks security and consumer-ESU patches (ESU runs through October 12, 2027), which leaves the PC exposed to unpatched vulnerabilities. Applying the Updates kill requires an explicit "I understand" tick; Apply all needs a second tick.
- After Apply, click Verify, and keep the default restore-point option on.
- A manual MSU or a repair install / in-place upgrade can undo the Updates kill (it rewrites services, tasks and the WaaSMedicSvc key ACL). The SYSTEM-deny ACE on that key can also make a manual cumulative update fail — **Revert the Updates tweak before installing updates by hand**, then re-apply if you still want the kill. Run Verify after any manual update.
- Run the app (or scripts) as the account that uses the PC: HKCU values go to the account that elevates. If you elevate with a different admin account, the header shows a red "RUNNING AS … NOT …" warning and the OneDrive wizard is locked.
- Revert cannot reinstall removed Appx packages (use the Store, after Temporary allow if the kill is on). Cleanup cannot be meaningfully reverted (deleted cache files stay deleted). **Clean temp files** has no undo either: deleted temp files do not go to the Recycle Bin.
- Typical resets after a cumulative update or a Store update: Copilot or ContentDeliveryManager values come back. Fix: Verify, then re-apply (idempotent). Optional: `Apply-All-Tweaks.ps1 -RegisterReapplyTask` re-applies at each logon (don't move the script folder).

## Run the PowerShell kit

| How | What happens |
|---|---|
| Double-click `Apply-All-Tweaks.cmd` | UAC prompt → elevated window runs `Apply-All-Tweaks.ps1` |
| Right-click `Apply-All-Tweaks.ps1` → *Run with PowerShell* | script self-elevates (UAC) |
| Elevated prompt: `powershell -ExecutionPolicy Bypass -File .\Apply-All-Tweaks.ps1` | direct |

Downloaded or zip copies may be blocked: `Get-ChildItem -Recurse | Unblock-File`.

Pick tweaks with category switches, including `-LocalAccount` (keep a local Windows sign-in; see [the kit README](scripts/README.md) for the full list). Options: `-PolicyOnly`, `-KeepMicrosoft365App`, `-NoRestorePoint`, `-EnableSystemProtection`, `-RegisterReapplyTask`. A “no switch” Apply runs the default-on set (cleanup is included unless you pass `-SkipCleanup`).

## What gets set

The lists below are the same settings the GUI applies. See the scripts under `scripts\` for the exact writes.

**Updates – hard kill** (`scripts\Disable-AutomaticUpdates.ps1`)

Layer 1 – policies (always): `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU`: `NoAutoUpdate=1`, `AUOptions=1`, `NoAutoRebootWithLoggedOnUsers=1`. `...\WindowsUpdate`: `SetDisableUXWUAccess=1`. `HKLM\SOFTWARE\Policies\Microsoft\WindowsStore\AutoDownload=2`.

Layer 2 – default; skipped with **policy only** / `-PolicyOnly`:

- No phone home as described above (`DoNotConnect…`, `DisableWindowsUpdateAccess`, dummy WSUS, `DODownloadMode=99`). `dosvc` itself is not disabled.
- Tasks: every task in `\Microsoft\Windows\WaaSMedic\`, `\UpdateOrchestrator\`, `\WindowsUpdate\` disabled. Task XML files under `System32\Tasks` are not touched.
- Services (forced): `WaaSMedicSvc`, `uhssvc` (Microsoft Update Health Service from KB4023057 — skipped if not installed), `UsoSvc`, `wuauserv` → Start=4 + stopped, with the WaaSMedicSvc key lock described above.
- Firewall: outbound **Block** rules `Win10Tweaks-NoWU-wuauserv`, `Win10Tweaks-NoWU-UsoSvc`, `Win10Tweaks-NoWU-WaaSMedicSvc`, `Win10Tweaks-NoWU-uhssvc` (group `Win10Tweaks`, service-scoped; no IP/hostname lists). BITS, TrustedInstaller/msiserver, cryptsvc, and Edge/Office updaters are not touched.

**Notifications:** `SetUpdateNotificationLevel=1`, `UpdateNotificationLevel=2`, `RestartNotificationsAllowed2=0`, task `USO_UxBroker` disabled. (The SCOOBE “finish setting up” prompt is a separate card.)

**Block Windows 11:** as in the feature summary.

**Copilot:** as in the feature summary.

**Spotlight / news / widgets:** `HKCU\...\ContentDeliveryManager` values set to 0 (`RotatingLockScreenEnabled`, `RotatingLockScreenOverlayEnabled`, `SubscribedContent-338387/338388/338389/338393/353694/353696Enabled`, `SystemPaneSuggestionsEnabled`, `SoftLandingEnabled`, `SilentInstalledAppsEnabled`, `PreInstalledAppsEnabled`, `OemPreInstalledAppsEnabled`). CloudContent policies (HKCU: `DisableWindowsSpotlightFeatures=1`, `ConfigureWindowsSpotlight=2`, `...OnActionCenter/OnSettings/WindowsWelcomeExperience=1`, `DisableThirdPartySuggestions=1`, `DisableTailoredExperiencesWithDiagnosticData=1`; HKLM: `DisableWindowsConsumerFeatures`, `DisableSoftLanding`, `DisableCloudOptimizedContent=1`). `EnableFeeds=0`, `ShellFeedsTaskbarViewMode=2`, `AllowNewsAndInterests=0`, `DisableWidgetsOnLockScreen=1`, `TaskbarDa=0`, `EnableDynamicContentInWSB=0`.

**Start search (no Bing / web results)** (`scripts\Disable-StartWebSearch.ps1`): `HKCU\Software\Policies\Microsoft\Windows\Explorer\DisableSearchBoxSuggestions=1`. `HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search`: `DisableWebSearch=1`, `ConnectedSearchUseWeb=0`, `AllowSearchToUseLocation=0` (BestEffort; Microsoft scopes some of these to Enterprise/Education). `HKCU\Software\Microsoft\Windows\CurrentVersion\Search`: `BingSearchEnabled=0`, `CortanaConsent=0`. Windows 11 only (build 22000+): `HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsGlobalWebSearchProviderToggleEnabled=0`. `AllowCloudSearch` is not set. Search highlights stay on the Spotlight card.

**Setup prompts / SCOOBE** (`scripts\Disable-ScoobePrompts.ps1`): `HKCU\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement\ScoobeSystemSettingEnabled=0`. `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-310093Enabled=0`. Related Settings suggestion values (338389 / 338393 / 353694 / 353696) stay on the Spotlight card and are not written again here.

**God Mode** and **SoftwareDistribution cleanup:** as in the feature summary.

**Start account and backup nags** (`scripts\Disable-AccountNags.ps1`, Windows 11): `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_AccountNotifications=0`. `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.BackupReminder\Enabled=0`.

**Keep this a local account** (`scripts\Set-LocalAccountOnly.ps1`): `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\NoConnectedUser=1`. Value 3 is never written. See [Keep this a local account](docs/keep-local-account.md).

**Recall / Click to Do** (`scripts\Disable-RecallClickToDo.ps1`, when present): `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI\AllowRecallEnablement=0`, `DisableAIDataAnalysis=1`, `DisableClickToDo=1`.

**Advertising ID** (`scripts\Disable-AdvertisingId.ps1`): `HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo\Enabled=0`; `HKLM\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo\DisabledByGroupPolicy=1` (BestEffort).

**Solid black taskbar** (`scripts\Set-BlackTaskbar.ps1`, opt-in): `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize`: `SystemUsesLightTheme=0`, `ColorPrevalence=1`, `EnableTransparency=0`. `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent`: `StartColorMenu` and `AccentColorMenu` = `0xFF000000`; `AccentPalette` entries 4 to 6 (bytes 16 to 27) set to black, rest kept. The original palette bytes are saved in `state.json` (`BIN|...`) and restored by `Revert-Tweaks.ps1 -BlackTaskbar`.

**Menu show delay** (`scripts\Set-MenuShowDelay.ps1`, opt-in): `HKCU\Control Panel\Desktop\MenuShowDelay` (String) = `200`.

**Taskbar last active click** (`scripts\Enable-TaskbarLastActiveClick.ps1`, opt-in): `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\LastActiveClick=1` (BestEffort; some Windows 11 builds ignore it).

**Windows AI Components Host** (`scripts\Set-AiComponentsHostManual.ps1`, opt-in; `Apply-All-Tweaks.ps1 -AiHost`): stops the `WSAIFabricSvc` service and sets it to Manual, never Disabled. The original start type, including delayed auto-start, is saved in `state.json`; undo with `.\Revert-Tweaks.ps1 -AiHost`. Skipped when the service is not installed.

**Memory for graphics and AI acceleration** (`scripts\Get-UnifiedMemorySetting.ps1`, read-only; `Apply-All-Tweaks.ps1 -UnifiedMemoryDetect`): reports whether `SettingsHandlers_UnifiedMemory.dll` is present. Changes nothing.

**Windows 11 pin, Start, taskbar and Explorer** (as on the matching cards): pin the installed DisplayVersion; Start on the left; hide taskbar search; classic context menu; hide Task View; Start recommendations off; never combine taskbar buttons (Windows 10, and Windows 11 24H2+); File Explorer opens This PC with compact view and file extensions shown. Opt-in cards (End task, Snap flyout, hide Home/Gallery, zip folders, exclude drivers, pause updates, solid black taskbar, faster menus, taskbar last active click) are documented in in-app Help and have scripts under `scripts\`.

## Verify

```powershell
.\Verify-Tweaks.ps1                      # PASS / FAIL / WARN per item (read-only)
Get-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate','HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU'
Get-ItemProperty 'HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot','HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager'
Get-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds'
Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' | Select-Object NoConnectedUser
Get-AppxPackage -AllUsers *Copilot*
Get-Service wuauserv,UsoSvc,WaaSMedicSvc | Select Name,Status,StartType
Get-ScheduledTask -TaskPath '\Microsoft\Windows\UpdateOrchestrator\' | Select TaskName,State
Get-HotFix | Sort InstalledOn -Desc | Select -First 5
gpresult /r
```

`gpresult /r` only lists GPOs; registry-written local policy will not appear as an applied GPO — use the `Get-ItemProperty` lines.

WARN is expected for: CloudContent Spotlight policies on Pro, Win11-only widget values, tasks Windows refuses even to SYSTEM, and lifted items while updates are temporarily allowed.

## Patch manually / revert

```powershell
.\Revert-Tweaks.ps1 -Updates     # full re-enable: services, WaaSMedicSvc key owner+SDDL restored, tasks, firewall rules deleted, policies restored
.\Revert-Tweaks.ps1              # undo everything (restores recorded originals, else deletes our values)
```

Revert order for Updates: cancel any temporary allow / restore task → delete every `Win10Tweaks-NoWU-*` rule → service start types back → original owner + permissions of the WaaSMedicSvc key → tasks re-enabled → policy values restored/deleted. A restore point named "Win10Tweaks - before Apply-All-Tweaks" is created by default on Apply.

## Build

This repository holds **source only**. Built exes, the portable zip and the installer are attached to GitHub Releases, not committed. Every release ships both the installer and the portable zip.

**Linux (this project's usual path):** `scripts/build-release.sh` cross-compiles with llvm-mingw (https://github.com/mstorsjo/llvm-mingw), then builds the portable zip and the NSIS installer (`makensis`). Needs the `x86_64-pc-windows-gnullvm` Rust target and NSIS 3.

```bash
PATH="<llvm-mingw>/bin:$PATH" ./scripts/build-release.sh
```

**Windows:** install Rust (MSVC toolchain, https://rustup.rs). In `app\`:

```bat
build.cmd
```

Output: `app\target\release\Tweakinator5000.exe`.

**Linux cross-compile (exe only):**

```bash
cd app
PATH="<llvm-mingw>/bin:$PATH" cargo build --release --target x86_64-pc-windows-gnullvm
```

Output: `app/target/x86_64-pc-windows-gnullvm/release/Tweakinator5000.exe`.

Release artifacts:

```
Tweakinator5000-v2.3.0-setup.exe
Tweakinator5000-v2.3.0-win64.zip
SHA256SUMS.txt
  Tweakinator5000/Tweakinator5000.exe
  Tweakinator5000/README.md
```

Every build must carry the version in the window title / About, in the exe version info (`FileVersion` / `ProductVersion`), in the installer filename, and in the zip filename.

## License

Copyright (C) 2026 PrimeCrew Software

Tweakinator 5000 is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version (GPL-3.0-or-later). See [LICENSE](LICENSE) and [COPYRIGHT](COPYRIGHT). Releases v1.5.4 and later are GPL-3.0-or-later; earlier releases (v1.5.3 and before) remain under the MIT License. The installer and the portable zip include both files.

## Sources (fetched November–December 2026)

- https://learn.microsoft.com/en-us/windows/deployment/update/waas-wu-settings (NoAutoUpdate, AUOptions, NoAutoRebootWithLoggedOnUsers; DoNotConnect… needs an intranet server; WUServer / WUStatusServer / UseWUServer)
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-update (ProductVersion, TargetReleaseVersion, SetDisableUXWUAccess, UpdateNotificationLevel)
- https://admx.newyard.nl/gpo/display-options-for-update-notifications/ (SetUpdateNotificationLevel / UpdateNotificationLevel registry mapping)
- https://learn.microsoft.com/en-us/windows/whats-new/whats-new-windows-10-version-22h2 , https://learn.microsoft.com/en-gb/windows/release-health/status-windows-10-22h2
- https://www.microsoft.com/en-us/windows/extended-security-updates (consumer ESU through Oct 12, 2027)
- https://learn.microsoft.com/en-us/windows/client-management/manage-windows-copilot (Microsoft.Copilot removal, AppLocker, policy deprecation)
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai (TurnOffWindowsCopilot)
- https://learn.microsoft.com/en-us/windows/application-management/remove-provisioned-apps-during-update (Deprovisioned keys)
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-experience , https://learn.microsoft.com/en-us/windows/configuration/windows-spotlight/ (CloudContent, edition scope)
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests (Dsh widgets policies)
- https://learn.microsoft.com/en-us/answers/questions/4013378/news-and-interests-keeps-turning-itself-back-on (EnableFeeds)
- https://learn.microsoft.com/en-us/answers/questions/3180457/turn-off-windows-spotlight-fun-facts , https://superuser.com/questions/1327459 (ContentDeliveryManager values — community-documented, not Microsoft policy)
- https://learn.microsoft.com/en-us/answers/questions/5527181/windows-10-showing-me-weather-news-and-other-widge (Win10 lock-screen widgets workaround)
- https://superuser.com/questions/1705378 , https://www.kapilarya.com/windows-update-medic-service-in-windows-10 (WaaSMedicSvc / PerformRemediation — community)
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-icm (DisableWindowsUpdateAccess, intranet-only note)
- https://learn.microsoft.com/en-us/troubleshoot/mem/configmgr/os-deployment/check-online-updates-unavailable (DoNotConnect… registry value)
- https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-deliveryoptimization (DODownloadMode 99)
- https://support.microsoft.com/en-us/servicing/os/windows-10/2020/11/kb4023057-update-health-tools-windows-update-service-components (uhssvc)
- https://learn.microsoft.com/en-us/archive/msdn-technet-forums/8706fda2-f7cd-4dab-814b-72283b17c423 , https://learn.microsoft.com/en-us/answers/questions/4119490 (WaaSMedicSvc Start=4 needs key ownership; SYSTEM resets it otherwise — community)
- https://michaelhorowitz.com/KillingWindowsUpdate.php , https://learn.microsoft.com/en-ca/answers/questions/2782698 (protected UpdateOrchestrator/WaaSMedic tasks; SYSTEM can disable — community)
- https://learn.microsoft.com/en-us/troubleshoot/windows-client/shell-experience/troubleshooting-microsoft-store-apps-download-failure , https://learn.microsoft.com/en-us/answers/questions/3960509 (Store needs WU endpoints + wuauserv/UsoSvc)
- https://learn.microsoft.com/sharepoint/use-group-policy , https://learn.microsoft.com/sharepoint/files-on-demand-windows , https://learn.microsoft.com/sharepoint/per-machine-installation
- https://learn.microsoft.com/windows/client-management/mdm/policy-csp-system (DisableOneDriveFileSync)
- https://support.microsoft.com (search: "Turn off, disable, or uninstall OneDrive", "Back up your folders with OneDrive")
- https://learn.microsoft.com/en-us/windows/security/threat-protection/security-policy-settings/accounts-block-microsoft-accounts (Accounts: Block Microsoft accounts / NoConnectedUser; values 0, 1 and 3)
