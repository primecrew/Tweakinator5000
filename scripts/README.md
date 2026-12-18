# PowerShell fallback kit

Part of **Tweakinator 5000 v2.2.0**, published by **PrimeCrew Software**.

The same tweaks the Tweakinator 5000 app applies are also available as PowerShell scripts in this folder, with `Apply-All-Tweaks.ps1`, `Verify-Tweaks.ps1` and `Revert-Tweaks.ps1` in the repository root (and at the root of a portable zip or an install). The app can **Export PS kit** or **Copy PowerShell (selected)**.

The scripts are the fallback when you cannot run the GUI. The app applies tweaks natively; it does not shell out to these scripts for Apply / Verify / Revert.

## Run it

Elevated PowerShell, from the folder that contains `Apply-All-Tweaks.ps1`:

```powershell
# Everything in the default set (a restore point is created first)
.\Apply-All-Tweaks.ps1

# Dry run
.\Apply-All-Tweaks.ps1 -WhatIf

# Only the local-account policy
.\Apply-All-Tweaks.ps1 -LocalAccount

# Read-only PASS / FAIL / WARN for every item in the shared manifest
.\Verify-Tweaks.ps1

# Undo recorded originals (no switch = every category in the manifest)
.\Revert-Tweaks.ps1
.\Revert-Tweaks.ps1 -LocalAccount
```

You can also double-click `Apply-All-Tweaks.cmd` for a UAC prompt. Downloaded or zip copies may be blocked: `Get-ChildItem -Recurse | Unblock-File`.

Logs and recorded originals go under `C:\ProgramData\Win10Tweaks\` (`Logs\` and `state.json`). That path is unchanged from earlier releases.

## Shared manifest

`TweakCommon.ps1` holds `Get-TweakManifest`: the registry paths, value names and expected data for every registry-backed tweak, including **LocalAccount** (`NoConnectedUser=1`). Apply, Verify and Revert all use that list. A “no switch” Revert walks the unique categories from the manifest, so newly added cards are included automatically.

## Category switches (`Apply-All-Tweaks.ps1`)

Default-on (used when you pass no category switch): `-Updates`, `-Notifications`, `-BlockWin11`, `-Copilot`, `-Spotlight`, `-StartSearch`, `-Scoobe`, `-GodMode`, `-PinWin11`, `-StartLeft`, `-TaskbarSearch`, `-ClassicMenu`, `-TaskView`, `-StartReco`, `-TaskbarCombine`, `-ExplorerThisPC`, `-AccountNags`, `-LocalAccount`, `-Recall`, `-AdvertisingId`, and `-CleanSoftwareDistribution` (cleanup is skipped with `-SkipCleanup` or `-Unattended`).

Opt-in cards in the app (End task, Snap flyout, Explorer Gallery, Zip folders, Exclude drivers, Pause updates, Solid black taskbar, Menu show delay, Taskbar last active click) have their own scripts in this folder but are not in the kit’s default “everything” set:

- `Set-BlackTaskbar.ps1` — dark Windows mode, accent on the taskbar, transparency off, black accent. Writes the manifest values plus `AccentPalette` entries 4 to 6 only, and saves the original palette bytes. Undo with `.\Revert-Tweaks.ps1 -BlackTaskbar`.
- `Set-MenuShowDelay.ps1` — `MenuShowDelay` = `200` (default `400`; sign out to see it). Undo with `.\Revert-Tweaks.ps1 -MenuDelay`.
- `Enable-TaskbarLastActiveClick.ps1` — `LastActiveClick=1` (works on Windows 10; some Windows 11 builds ignore it). Undo with `.\Revert-Tweaks.ps1 -LastActiveClick`.
- `Set-AiComponentsHostManual.ps1` — stops the Windows AI Components Host (`WSAIFabricSvc`) and sets it to Manual, never Disabled (opt-in, Windows 11 with that service only). Saves the original start type, including delayed auto-start. Undo with `.\Revert-Tweaks.ps1 -AiHost`. Also `Apply-All-Tweaks.ps1 -AiHost`.
- `Disable-ChromeAI.ps1` — turns off AI in Google Chrome with 18 Chrome policies under `HKLM\SOFTWARE\Policies\Google\Chrome` (opt-in, only when Chrome is installed). Saves originals. Undo with `.\Revert-Tweaks.ps1 -ChromeAI`, which also removes the Chrome policy key if it ends up empty. Also `Apply-All-Tweaks.ps1 -ChromeAI`.
- `Disable-AcroTray.ps1` — stops Adobe Acrobat's `AcroTray.exe`: ends it, saves and removes Run entries and Startup-folder shortcuts that start it, and blocks launches with an Image File Execution Options `Debugger` pointing to `systray.exe` (opt-in, only when Acrobat / Acrobat Reader is installed). `AcroTray.exe` is not renamed or deleted. Undo with `.\Revert-Tweaks.ps1 -AcroTray`. Also `Apply-All-Tweaks.ps1 -AcroTray`.
- `Disable-EdgePdfRecommendation.ps1` — stops Microsoft Edge recommending itself as the default PDF viewer: `ShowPDFDefaultRecommendationsEnabled` = 0 under `HKLM\SOFTWARE\Policies\Microsoft\Edge` (opt-in). Saves the original and whether the key existed. Undo with `.\Revert-Tweaks.ps1 -EdgePdf`, which removes the key only if this script created it and it is empty. Also `Apply-All-Tweaks.ps1 -EdgePdf`.
- `Get-UnifiedMemorySetting.ps1` — read-only: reports whether the unified-memory Settings handler (`SettingsHandlers_UnifiedMemory.dll`) is present. Changes nothing. Also `Apply-All-Tweaks.ps1 -UnifiedMemoryDetect`.

`Disable-AdvertisingId.ps1` (advertising ID off) is default-on and runs with `Apply-All-Tweaks.ps1`; undo with `.\Revert-Tweaks.ps1 -AdvertisingId`.

Other options: `-PolicyOnly`, `-KeepMicrosoft365App`, `-NoRestorePoint`, `-EnableSystemProtection`, `-RegisterReapplyTask`.

## Local account script

`Set-LocalAccountOnly.ps1` sets the official **Accounts: Block Microsoft accounts** policy to **Users can’t add Microsoft accounts** (`NoConnectedUser=1`). It does not use the stricter value 3. See [Keep this a local account](../docs/keep-local-account.md).

## Other one-off scripts

- `Set-UpdateWindow.ps1 -Allow` / `-Restore` — Temporary allow / Restore kill (no timer in the script).
- `Remove-OneDrive.ps1` — the wizard’s script equivalent (read-only check by default).
- `Repair-IconCache.ps1` and `Repair-IconCache.bat` — rebuild the icon cache (a one-shot repair, not part of Apply all).
