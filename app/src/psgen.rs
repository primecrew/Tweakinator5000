//! PowerShell fallback: (1) a generated, self-contained script for the selected tweaks (clipboard),
//! (2) the full PowerShell kit embedded in the exe, exportable next to it.
use crate::catalog::*;
use crate::ops::Opts;

pub const KIT: &[(&str, &str)] = &[
    ("README.md", include_str!("../../README.md")),
    ("Apply-All-Tweaks.ps1", include_str!("../../Apply-All-Tweaks.ps1")),
    ("Apply-All-Tweaks.cmd", include_str!("../../Apply-All-Tweaks.cmd")),
    ("Verify-Tweaks.ps1", include_str!("../../Verify-Tweaks.ps1")),
    ("Revert-Tweaks.ps1", include_str!("../../Revert-Tweaks.ps1")),
    ("scripts/TweakCommon.ps1", include_str!("../../scripts/TweakCommon.ps1")),
    ("scripts/Disable-AutomaticUpdates.ps1", include_str!("../../scripts/Disable-AutomaticUpdates.ps1")),
    ("scripts/Disable-UpdateNotifications.ps1", include_str!("../../scripts/Disable-UpdateNotifications.ps1")),
    ("scripts/Block-Windows11Upgrade.ps1", include_str!("../../scripts/Block-Windows11Upgrade.ps1")),
    ("scripts/Remove-Copilot.ps1", include_str!("../../scripts/Remove-Copilot.ps1")),
    ("scripts/Disable-LockScreenSpotlight.ps1", include_str!("../../scripts/Disable-LockScreenSpotlight.ps1")),
    ("scripts/Disable-StartWebSearch.ps1", include_str!("../../scripts/Disable-StartWebSearch.ps1")),
    ("scripts/Disable-ScoobePrompts.ps1", include_str!("../../scripts/Disable-ScoobePrompts.ps1")),
    ("scripts/New-GodModeFolder.ps1", include_str!("../../scripts/New-GodModeFolder.ps1")),
    ("scripts/Pin-Windows11Version.ps1", include_str!("../../scripts/Pin-Windows11Version.ps1")),
    ("scripts/Exclude-WUDrivers.ps1", include_str!("../../scripts/Exclude-WUDrivers.ps1")),
    ("scripts/Set-PauseUpdatesDays.ps1", include_str!("../../scripts/Set-PauseUpdatesDays.ps1")),
    ("scripts/Set-StartButtonLeft.ps1", include_str!("../../scripts/Set-StartButtonLeft.ps1")),
    ("scripts/Hide-TaskbarSearch.ps1", include_str!("../../scripts/Hide-TaskbarSearch.ps1")),
    ("scripts/Set-ClassicContextMenu.ps1", include_str!("../../scripts/Set-ClassicContextMenu.ps1")),
    ("scripts/Hide-TaskViewButton.ps1", include_str!("../../scripts/Hide-TaskViewButton.ps1")),
    ("scripts/Disable-StartRecommendations.ps1", include_str!("../../scripts/Disable-StartRecommendations.ps1")),
    ("scripts/Set-NeverCombineTaskbar.ps1", include_str!("../../scripts/Set-NeverCombineTaskbar.ps1")),
    ("scripts/Enable-TaskbarEndTask.ps1", include_str!("../../scripts/Enable-TaskbarEndTask.ps1")),
    ("scripts/Disable-SnapAssistFlyout.ps1", include_str!("../../scripts/Disable-SnapAssistFlyout.ps1")),
    ("scripts/Set-ExplorerThisPC.ps1", include_str!("../../scripts/Set-ExplorerThisPC.ps1")),
    ("scripts/Hide-ExplorerHomeGallery.ps1", include_str!("../../scripts/Hide-ExplorerHomeGallery.ps1")),
    ("scripts/Disable-ZipFolders.ps1", include_str!("../../scripts/Disable-ZipFolders.ps1")),
    ("scripts/Disable-AccountNags.ps1", include_str!("../../scripts/Disable-AccountNags.ps1")),
    ("scripts/Set-LocalAccountOnly.ps1", include_str!("../../scripts/Set-LocalAccountOnly.ps1")),
    ("scripts/Disable-RecallClickToDo.ps1", include_str!("../../scripts/Disable-RecallClickToDo.ps1")),
    ("scripts/Disable-AdvertisingId.ps1", include_str!("../../scripts/Disable-AdvertisingId.ps1")),
    ("scripts/Set-BlackTaskbar.ps1", include_str!("../../scripts/Set-BlackTaskbar.ps1")),
    ("scripts/Set-MenuShowDelay.ps1", include_str!("../../scripts/Set-MenuShowDelay.ps1")),
    ("scripts/Enable-TaskbarLastActiveClick.ps1", include_str!("../../scripts/Enable-TaskbarLastActiveClick.ps1")),
    ("scripts/Set-AiComponentsHostManual.ps1", include_str!("../../scripts/Set-AiComponentsHostManual.ps1")),
    ("scripts/Get-UnifiedMemorySetting.ps1", include_str!("../../scripts/Get-UnifiedMemorySetting.ps1")),
    ("scripts/Disable-ChromeAI.ps1", include_str!("../../scripts/Disable-ChromeAI.ps1")),
    ("scripts/Disable-AcroTray.ps1", include_str!("../../scripts/Disable-AcroTray.ps1")),
    ("scripts/Disable-EdgePdfRecommendation.ps1", include_str!("../../scripts/Disable-EdgePdfRecommendation.ps1")),
    ("scripts/Clear-SoftwareDistribution.ps1", include_str!("../../scripts/Clear-SoftwareDistribution.ps1")),
    ("scripts/Set-UpdateWindow.ps1", include_str!("../../scripts/Set-UpdateWindow.ps1")),
    ("scripts/Remove-OneDrive.ps1", include_str!("../../scripts/Remove-OneDrive.ps1")),
    ("scripts/Repair-IconCache.ps1", include_str!("../../scripts/Repair-IconCache.ps1")),
    ("scripts/Repair-IconCache.bat", include_str!("../../scripts/Repair-IconCache.bat")),
];

/// Writes the embedded kit to <dir>. Returns the folder written.
pub fn export_kit(dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let root = dir.join("Win10Tweaks-PowerShell");
    for (rel, text) in KIT {
        let p = root.join(rel.replace('/', "\\"));
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    Ok(root)
}

fn q(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

pub fn generate(cats: &[Cat], o: Opts) -> String {
    let mut s = String::new();
    s.push_str("# Tweakinator 5000 - generated PowerShell (Windows PowerShell 5.1). Paste into an ELEVATED PowerShell window.\n");
    s.push_str(&format!("# {SECURITY_NOTE}\n"));
    s.push_str("# This pasted version does not record originals; use the app or Revert-Tweaks.ps1 (exported kit) to undo.\n");
    s.push_str("& {\n");
    s.push_str("if (-not ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { Write-Warning 'Run this in an elevated (Administrator) PowerShell.'; return }\n");
    s.push_str(r#"function Set-Reg([string]$p,[string]$n,[string]$t,$v){ $o=(Get-ItemProperty -LiteralPath $p -Name $n -ErrorAction SilentlyContinue).$n; if("$o" -eq "$v"){ Write-Host "[SKIP] $p\$n already $v"; return }; if(-not (Test-Path -LiteralPath $p)){ New-Item -Path $p -Force | Out-Null }; New-ItemProperty -LiteralPath $p -Name $n -PropertyType $t -Value $v -Force | Out-Null; if($null -eq $o){$o='<absent>'}; Write-Host "[SET] $p\$n : $o -> $v ($t)" }
function Disable-Tasks([string]$f,[string]$only=''){ Get-ScheduledTask -TaskPath $f -ErrorAction SilentlyContinue | Where-Object { (-not $only -or $_.TaskName -eq $only) -and $_.State -ne 'Disabled' } | ForEach-Object { $t=$_; try { $t | Disable-ScheduledTask -ErrorAction Stop | Out-Null; Write-Host "[SET] Task $($t.TaskPath)$($t.TaskName) : $($t.State) -> Disabled" } catch { Write-Warning "Task $($t.TaskPath)$($t.TaskName): protected, left as-is" } } }
function Disable-Svc([string]$n){ $k="HKLM:\SYSTEM\CurrentControlSet\Services\$n"; if(-not (Test-Path $k)){return}; $o=(Get-ItemProperty $k).Start; try { Set-Service -Name $n -StartupType Disabled -ErrorAction Stop } catch { try { Set-ItemProperty $k -Name Start -Value 4 -Type DWord -ErrorAction Stop } catch { Write-Warning "Service ${n}: protected, not changed"; return } }; Write-Host "[SET] Service $n Start: $o -> 4"; Stop-Service -Name $n -Force -ErrorAction SilentlyContinue }
"#);
    if o.restore_point {
        s.push_str("try { Checkpoint-Computer -Description 'Win10Tweaks - before Apply (pasted)' -RestorePointType MODIFY_SETTINGS -ErrorAction Stop; Write-Host '[SET] Restore point created' } catch { Write-Warning \"Restore point failed: $($_.Exception.Message)\"; if ((Read-Host 'Continue without restore point? [y/N]') -notmatch '^y') { return } }\n");
    }
    for c in Cat::ALL {
        if !cats.contains(&c) {
            continue;
        }
        s.push_str(&format!("\n# ---- {} ----\n", c.title()));
        if c == Cat::Cleanup {
            let leave_wu = cats.contains(&Cat::Updates) && !o.policy_only;
            let restart = if leave_wu {
                r#"  foreach ($n in $run) { if ($n -eq 'wuauserv') { Write-Host '[SKIP] Service wuauserv left stopped (Windows Update kill is in the same paste; cleanup does not change Start)'; continue }; Start-Service $n }
"#
            } else {
                r#"  foreach ($n in $run) { Start-Service $n }
"#
            };
            s.push_str(r#"$sd = Join-Path $env:WINDIR 'SoftwareDistribution'
$busy = (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\Auto Update\RebootRequired') -or (Test-Path 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Component Based Servicing\RebootPending') -or ((Get-Service TrustedInstaller).Status -eq 'Running')
if ($busy) { Write-Warning 'Reboot pending / servicing in progress - cleanup skipped.' } else {
  $run = @(Get-Service wuauserv,bits | Where-Object Status -eq 'Running' | ForEach-Object Name)
  Stop-Service wuauserv,bits -Force
  foreach ($d in 'Download','PostRebootEventCache.V2') { $p = Join-Path $sd $d; if (Test-Path $p) { Get-ChildItem -LiteralPath $p -Force | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; Write-Host "[SET] $p\* deleted" } }
  $f = Join-Path $sd 'ReportingEvents.log'; if (Test-Path $f) { Remove-Item -LiteralPath $f -Force; Write-Host "[SET] $f deleted" }
"#);
            s.push_str(restart);
            s.push_str("}\n");
            continue;
        }
        for it in REG.iter().filter(|i| i.cat == c && !(o.policy_only && i.level == Level::Hard)) {
            let v = match it.val {
                // A DWord above 0x7FFFFFFF is passed as the signed 32-bit pattern (PowerShell's New-ItemProperty rejects the large unsigned number).
                Val::D(d) => (d as i32).to_string(),
                Val::S(t) => q(t),
            };
            let line = format!("Set-Reg {} {} {} {}\n", q(it.path), q(it.name), it.val.kind(), v);
            if it.min_build > 0 {
                s.push_str(&format!(
                    "$b=[int](Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion' -Name CurrentBuildNumber).CurrentBuildNumber; if($b -ge {mb}){{ {inner} }} else {{ Write-Host \"[SKIP] {target} is for Windows 11 (build {mb}+); skipped on this PC (build $b)\" }}\n",
                    mb = it.min_build,
                    inner = line.trim_end(),
                    target = format!("{}\\{}", it.path, it.name),
                ));
            } else {
                s.push_str(&line);
            }
        }
        match c {
            Cat::Updates if !o.policy_only => {
                for f in UPDATE_TASK_FOLDERS {
                    s.push_str(&format!("Disable-Tasks {}\n", q(f)));
                }
                for (n, _, _) in SERVICES {
                    s.push_str(&format!("Disable-Svc {}\n", q(n)));
                }
                for n in FW_SERVICES {
                    let r = format!("{FW_PREFIX}{n}");
                    s.push_str(&format!(
                        "$sv={sv}; $rn={r}; if(Get-Service -Name $sv -ErrorAction SilentlyContinue){{ $st=(Get-ItemProperty ('HKLM:\\SYSTEM\\CurrentControlSet\\Services\\'+$sv) -Name ServiceSidType -ErrorAction SilentlyContinue).ServiceSidType; if($st -ne 1 -and $st -ne 3){{ New-ItemProperty -Path ('HKLM:\\SYSTEM\\CurrentControlSet\\Services\\'+$sv) -Name ServiceSidType -PropertyType DWord -Value 1 -Force | Out-Null }}; $ok=$false; try {{ $r=(New-Object -ComObject HNetCfg.FwPolicy2).Rules.Item($rn); if($r -and $r.Enabled -and [int]$r.Direction -eq 2 -and [int]$r.Action -eq 0){{ $ok=$true }} }} catch {{}}; if(-not $ok){{ $ns = netsh advfirewall firewall show rule \"name=$rn\" verbose 2>&1 | Out-String; if($LASTEXITCODE -eq 0 -and $ns -match [regex]::Escape($rn)){{ $ok=$true }} }}; if($ok){{ Write-Host \"[SKIP] Firewall $rn already present\" }} else {{ $added=$false; try {{ $fw=New-Object -ComObject HNetCfg.FwPolicy2; $rule=New-Object -ComObject HNetCfg.FwRule; $rule.Name=$rn; $rule.DisplayName=$rn; $rule.Grouping='Win10Tweaks'; $rule.Direction=2; $rule.Action=0; $rule.Enabled=$true; $rule.Profiles=2147483647; $rule.ServiceName=$sv; $fw.Rules.Add($rule) | Out-Null; $added=$true }} catch {{}}; if(-not $added){{ $null = netsh advfirewall firewall add rule \"name=$rn\" dir=out action=block profile=any \"service=$sv\" enable=yes 2>&1; if($LASTEXITCODE -eq 0){{ $added=$true }} }}; if(-not $added){{ try {{ New-NetFirewallRule -Name $rn -DisplayName $rn -Group 'Win10Tweaks' -Direction Outbound -Action Block -Profile Any -Service $sv -PolicyStore PersistentStore -ErrorAction Stop | Out-Null; $added=$true }} catch {{ Write-Host \"[ERROR] Firewall $rn: $($_.Exception.Message)\" }} }}; if($added){{ Write-Host \"[SET] Firewall $rn created\" }} }} }}\n",
                        r = q(&r),
                        sv = q(n),
                    ));
                }
                s.push_str("# NOTE: this pasted version does NOT lock the WaaSMedicSvc or wuauserv registry keys or run tasks as SYSTEM; use the app or the exported kit (Disable-AutomaticUpdates.ps1) for the forced kill + revertable ACL. Firewall rules are added via COM, then netsh.\n");
            }
            Cat::Notifications => s.push_str("Disable-Tasks '\\Microsoft\\Windows\\UpdateOrchestrator\\' 'USO_UxBroker'\n"),
            Cat::Copilot => {
                s.push_str("Get-Process -Name Copilot,Microsoft.Copilot,M365Copilot -ErrorAction SilentlyContinue | Stop-Process -Force\n");
                let mut pk = vec![PKG_COPILOT];
                if !o.keep_m365 {
                    pk.push(PKG_M365);
                }
                for (name, fam) in pk {
                    s.push_str(&format!("Get-AppxPackage -AllUsers -Name {n} | ForEach-Object {{ Remove-AppxPackage -Package $_.PackageFullName -AllUsers; Write-Host \"[SET] Appx $($_.PackageFullName) removed\" }}\n", n = q(name)));
                    s.push_str(&format!("Get-AppxProvisionedPackage -Online | Where-Object DisplayName -eq {n} | ForEach-Object {{ Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName | Out-Null; Write-Host \"[SET] Provisioned $($_.PackageName) removed\" }}\n", n = q(name)));
                    s.push_str(&format!("New-Item -Path {} -Force | Out-Null\n", q(&format!(r"{DEPROV_ROOT}\{fam}"))));
                }
            }
            Cat::StartSearch => s.push_str("Write-Host '[INFO] Sign out or restart Explorer to see the change in Start search. Local search of apps, settings and files is not turned off.'\n"),
            Cat::Scoobe => s.push_str("Write-Host '[INFO] The Let''s finish setting up your device prompt may already be on screen; it should stay away after a sign-out or the next time Windows would have shown it.'\n"),
            Cat::PinWin11 => {
                s.push_str("$dv=(Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion' -Name DisplayVersion -EA SilentlyContinue).DisplayVersion; if($dv){ Set-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsUpdate' 'TargetReleaseVersionInfo' String $dv } else { Write-Warning 'DisplayVersion could not be read; pin not written' }\n");
            }
            Cat::ClassicMenu => {
                s.push_str(r#"foreach($k in @('HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32','HKCU:\Software\Classes\CLSID\{51668040-5e31-4023-bbe3-149163bd80f1}\InprocServer32')){ if(-not (Test-Path -LiteralPath $k)){ New-Item -Path $k -Force | Out-Null }; New-ItemProperty -LiteralPath $k -Name '(default)' -PropertyType String -Value '' -Force | Out-Null; Write-Host "[SET] $k\(default) -> empty" }
Write-Host '[INFO] Restart Explorer to see the classic menu. This may break after a Windows update.'
"#);
            }
            Cat::ZipFolders => {
                s.push_str(r#"$k='HKCU:\Software\Classes\CompressedFolder\CLSID'; if(-not (Test-Path -LiteralPath $k)){ New-Item -Path $k -Force | Out-Null }; New-ItemProperty -LiteralPath $k -Name '(default)' -PropertyType String -Value '' -Force | Out-Null; Write-Host "[SET] $k\(default) -> empty (system zip support is not deleted)"
"#);
            }
            Cat::BlackTaskbar => {
                s.push_str(r#"$k='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'; $b=(Get-ItemProperty -LiteralPath $k -Name AccentPalette -ErrorAction SilentlyContinue).AccentPalette
if($b -is [byte[]] -and $b.Length -eq 32){ $p=[byte[]]$b.Clone() } else { $p=[byte[]](0xb0,0xb2,0xb4,0xff,0xcc,0xce,0xd0,0xff,0,0,0,0xff,0x90,0x92,0x94,0xff,0,0,0,0xff,0,0,0,0xff,0,0,0,0xff,0,0,0,0xff) }
foreach($e in 4..6){ foreach($i in 0..2){ $p[$e*4+$i]=0 } }
if(-not (Test-Path -LiteralPath $k)){ New-Item -Path $k -Force | Out-Null }; New-ItemProperty -LiteralPath $k -Name AccentPalette -PropertyType Binary -Value $p -Force | Out-Null; Write-Host "[SET] $k\AccentPalette -> taskbar and Start shades black (entries 4-6; other colors kept)"
Write-Host '[INFO] Restart Explorer or sign out if the taskbar does not turn black. Settings > Personalization > Colors overwrites this.'
"#);
            }
            Cat::MenuDelay => s.push_str("Write-Host '[INFO] Sign out and back in for the new menu delay to take effect.'\n"),
            Cat::EdgePdf => s.push_str("Write-Host '[INFO] Restart Microsoft Edge to see the change (edge://policy). Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account. Use the app or the exported kit to save originals for Revert.'\n"),
            Cat::ChromeAI => s.push_str("Write-Host '[INFO] Chrome shows Managed by your organization while these policies are set. Check chrome://policy. Visiting gemini.google.com is not blocked.'\n"),
            Cat::AcroTray => {
                s.push_str(r#"Get-Process -Name AcroTray -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
foreach($k in 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run','HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'){ if(-not (Test-Path -LiteralPath $k)){continue}; $key=Get-Item -LiteralPath $k; foreach($n in @($key.GetValueNames())){ if($n -and ([string]$key.GetValue($n,$null,'DoNotExpandEnvironmentNames')).ToLowerInvariant().Contains('acrotray.exe')){ Remove-ItemProperty -LiteralPath $k -Name $n -Force; Write-Host "[SET] $k\$n : removed (started AcroTray.exe)" } } }
$ifeo='HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe'; $blk=Join-Path $env:SystemRoot 'System32\systray.exe'
if(-not (Test-Path -LiteralPath $ifeo)){ New-Item -Path $ifeo -Force | Out-Null }; New-ItemProperty -LiteralPath $ifeo -Name Debugger -PropertyType String -Value $blk -Force | Out-Null; Write-Host "[SET] $ifeo\Debugger -> $blk (AcroTray.exe launches blocked)"
Write-Host '[INFO] AcroTray.exe itself is not renamed or deleted. Acrobat, its updater and its services are not changed. Use the app or the exported kit to save originals for Revert.'
"#);
            }
            Cat::AiHost => {
                s.push_str(r#"$n='WSAIFabricSvc'; $k="HKLM:\SYSTEM\CurrentControlSet\Services\$n"
if(-not (Test-Path -LiteralPath $k)){ Write-Host "[SKIP] Service $n is not present on this PC" } else { $o=[int](Get-ItemProperty -LiteralPath $k).Start
if($o -eq 4){ Write-Host "[SKIP] Service $n is Disabled already; left alone" } elseif($o -eq 3){ Write-Host "[SKIP] Service $n start type already Manual" } else { try { Set-Service -Name $n -StartupType Manual -ErrorAction Stop; Write-Host "[SET] Service $n start type: $o -> Manual" } catch { Write-Warning "Service \${n}: could not set Manual ($($_.Exception.Message))" } }
try { $sv=Get-Service -Name $n -ErrorAction Stop; if($sv.Status -ne 'Stopped'){ Stop-Service -Name $n -Force -ErrorAction Stop; Write-Host "[SET] Service $n : stopped" } } catch { Write-Warning "Service \${n}: could not stop now ($($_.Exception.Message))" } }
Write-Host '[INFO] Recall, Click to Do, semantic search and similar AI features may stop working. Windows may start the service again or an update may reset it.'
"#);
            }
            Cat::UnifiedMemory => {
                s.push_str(r#"$f=$null; foreach($d in 'System32','SysWOW64'){ $p=Join-Path $env:SystemRoot "$d\SettingsHandlers_UnifiedMemory.dll"; if(-not $f -and (Test-Path -LiteralPath $p)){ $f=$p } }
if($f){ Write-Host "[INFO] $f is present (unified-memory Settings handler)." } else { Write-Host '[INFO] SettingsHandlers_UnifiedMemory.dll is not present.' }
Write-Host '[INFO] Detection only: where the "Memory for graphics and AI acceleration" setting is stored is not documented; nothing is changed.'
"#);
            }
            Cat::GodMode => {
                s.push_str(&format!(
                    "$clsid={};\n",
                    q(crate::catalog::GODMODE_CLSID)
                ));
                s.push_str(r#"function Test-GMName([string]$n){ $n -and (($n -ieq $clsid) -or $n.EndsWith('.'+$clsid, [StringComparison]::OrdinalIgnoreCase)) }
$dirs=@(); $d=[Environment]::GetFolderPath('Desktop'); if(-not $d){$d=Join-Path $env:USERPROFILE 'Desktop'}; $dirs+=$d
$p=[Environment]::GetFolderPath('CommonDesktopDirectory'); if(-not $p){ if($env:PUBLIC){$p=Join-Path $env:PUBLIC 'Desktop'} else {$p='C:\Users\Public\Desktop'} }; if($p -and $p -ne $d){$dirs+=$p}
$found=@(); foreach($dir in $dirs){ if(Test-Path -LiteralPath $dir){ Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | Where-Object { $_.PSIsContainer -and (Test-GMName $_.Name) } | ForEach-Object { $found+=$_.FullName } } }
if($found.Count -gt 0){ foreach($f in $found){ Write-Host "[SKIP] already present: $f" } } else { "#);
                s.push_str(&format!(
                    "$g=Join-Path $d {}; New-Item -ItemType Directory -Path $g | Out-Null; Write-Host \"[SET] $g created\" }}\n",
                    q(GODMODE_NAME)
                ));
            }
            _ => {}

        }
    }
    if o.restart_explorer {
        s.push_str("Write-Host '[INFO] Restarting Explorer...'; Stop-Process -Name explorer -Force -ErrorAction SilentlyContinue; Start-Process explorer\n");
    }
    s.push_str("\nWrite-Host 'Done. Reboot to finish.'\n}\n");
    s
}
