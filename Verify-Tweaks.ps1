#requires -Version 5.1
<#
.SYNOPSIS
  Read-only check of every tweak. Prints PASS / FAIL / WARN per item. Changes nothing.
.DESCRIPTION
  Self-elevates (UAC) so it can see all-user Appx packages; use -NoElevate to run as a normal user
  (HKCU checks then apply to that user).
  WARN = set as intended but Microsoft scopes it to another edition/OS, or Windows protects the item.
#>
[CmdletBinding()]
param([switch]$NoElevate)

$here = Split-Path -Parent $PSCommandPath
. (Join-Path $here 'scripts\TweakCommon.ps1')
if (-not $NoElevate) { if (Invoke-SelfElevate -ScriptPath $PSCommandPath -BoundParameters $PSBoundParameters) { exit } }

$results = New-Object System.Collections.Generic.List[object]
function Add-Result([string]$Category, [string]$Item, [string]$Status, [string]$Detail) {
    $results.Add([pscustomobject]@{ Category = $Category; Status = $Status; Item = $Item; Detail = $Detail })
}

$os = Get-OsSummary
Write-Host ("OS: {0} | Edition {1} | {2} | build {3} | {4}" -f $os.ProductName, $os.EditionID, $os.DisplayVersion, $os.Build, $env:COMPUTERNAME) -ForegroundColor Cyan
if ($os.DisplayVersion -ne '22H2') { Add-Result 'OS' 'Version' 'WARN' "DisplayVersion=$($os.DisplayVersion); kit targets 22H2" } else { Add-Result 'OS' 'Version' 'PASS' "22H2 build $($os.Build)" }

$st0 = Get-TweakState
$hard = -not ($st0.ContainsKey('MODE|Updates') -and $st0['MODE|Updates'].PolicyOnly)
$temp = Get-TweakTempAllow
if ($temp) { Add-Result 'Updates' 'Temporary allow' 'WARN' "UPDATES TEMPORARILY ALLOWED since $($temp.Since) - run scripts\Set-UpdateWindow.ps1 -Restore (or the app's Restore update kill)" }

# Registry values
foreach ($e in Get-TweakManifest) {
    $info = Get-RegValueInfo -Path $e.Path -Name $e.Name
    $item = "$($e.Path)\$($e.Name)"
    if ($e.MinBuild -and $os.CurrentBuild -lt $e.MinBuild) { Add-Result $e.Category $item 'SKIP' "Windows 11 (build $($e.MinBuild)+); skipped on this PC (build $($os.Build))"; continue }
    if ($e.Level -eq 'Hard' -and -not $hard) { Add-Result $e.Category $item 'SKIP' 'hard kill item; last apply was -PolicyOnly'; continue }
    if ($temp -and $script:TempLiftReg -contains $e.Name -and -not ($info.Existed -and ("$($info.Value)" -eq "$($e.Value)"))) { Add-Result $e.Category $item 'WARN' 'lifted by temporary allow'; continue }
    if ($info.Existed -and ("$($info.Value)" -eq "$($e.Value)")) {
        if ($e.Level -eq 'BestEffort') { Add-Result $e.Category $item 'WARN' "= $($e.Value) (set; may be ignored on this edition/OS)" }
        else { Add-Result $e.Category $item 'PASS' "= $($e.Value)" }
    } else {
        Add-Result $e.Category $item 'FAIL' ("expected $($e.Value), found " + (Format-RegInfo $info))
    }
}

# Solid black taskbar: AccentPalette entries 4-6 (only checked once the tweak has been applied by this kit)
if ((Get-TweakState).ContainsKey("BIN|$($script:AccentKey)|$($script:AccentPalette)")) {
    $pal = Get-RegValueInfo -Path $script:AccentKey -Name $script:AccentPalette
    $palItem = "$($script:AccentKey)\$($script:AccentPalette)"
    if ($pal.Existed -and $pal.Kind -eq 'Binary' -and (Test-TweakPaletteBlack ([byte[]]$pal.Value))) { Add-Result 'BlackTaskbar' $palItem 'PASS' 'entries 4-6 (Start and taskbar shades) are black' }
    else { Add-Result 'BlackTaskbar' $palItem 'FAIL' 'entries 4-6 are not black (Windows or a Settings color change reset them; re-run scripts\Set-BlackTaskbar.ps1)' }
}

# Windows AI Components Host (only when the service is installed) and the unified-memory Settings handler (detection only)
$ai = Get-ServiceStartInfo -Name 'WSAIFabricSvc'
if ($ai) {
    $st = [int]$ai.Start
    $svcNow = Get-Service -Name 'WSAIFabricSvc' -ErrorAction SilentlyContinue
    $status = if ($svcNow) { "$($svcNow.Status)" } else { 'unknown' }
    if ($st -eq 3) { Add-Result 'AiHost' 'Service WSAIFabricSvc' 'PASS' "start type = Manual, status $status" }
    elseif ($st -eq 4) { Add-Result 'AiHost' 'Service WSAIFabricSvc' 'PASS' "start type = Disabled (set outside this kit), status $status" }
    else { Add-Result 'AiHost' 'Service WSAIFabricSvc' 'FAIL' "start type = $st (not Manual), status $status; run scripts\Set-AiComponentsHostManual.ps1" }
    $procs = @(Get-Process -Name 'WorkloadsSessionHost' -ErrorAction SilentlyContinue)
    $mb = 0; if ($procs.Count -gt 0) { $mb = [math]::Round((($procs | Measure-Object -Property WorkingSet64 -Sum).Sum) / 1MB) }
    if ($procs.Count -eq 0) { Add-Result 'AiHost' 'WorkloadsSessionHost.exe' 'PASS' '0 processes' }
    else { Add-Result 'AiHost' 'WorkloadsSessionHost.exe' 'WARN' "$($procs.Count) process(es), $mb MB working set (still running or started again)" }
}
# Turn off AI in Google Chrome (only when Chrome is installed or the policies were set by this kit)
$chromeKey = 'HKLM:\SOFTWARE\Policies\Google\Chrome'
$chromeThere = $false
foreach ($d in @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:LOCALAPPDATA)) { if ($d -and (Test-Path -LiteralPath (Join-Path $d 'Google\Chrome\Application\chrome.exe'))) { $chromeThere = $true } }
if ((Test-Path -LiteralPath 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe') -or (Test-Path -LiteralPath $chromeKey)) { $chromeThere = $true }
if ($chromeThere) { Add-Result 'ChromeAI' 'chrome://policy' 'INFO' 'Chrome lists the policies below at chrome://policy (restart Chrome or reload policies there)' }

# Stop Edge's default PDF viewer recommendation
$edgeCu = 'HKCU:\Software\Policies\Microsoft\Edge'
if (Test-Path -LiteralPath $edgeCu) {
    $ev = (Get-Item -LiteralPath $edgeCu).GetValue('ShowPDFDefaultRecommendationsEnabled', $null)
    if ($null -ne $ev -and [int]$ev -eq 1) { Add-Result 'EdgePdf' "$edgeCu\ShowPDFDefaultRecommendationsEnabled" 'WARN' '1 (per-user policy turns the recommendations on); check edge://policy after restarting Edge' }
}

# Stop Adobe Acrobat's AcroTray (only when Acrobat / Reader is installed or this kit recorded AcroTray changes)
$acroThere = $false
foreach ($k in 'HKLM:\SOFTWARE\Adobe\Adobe Acrobat', 'HKLM:\SOFTWARE\WOW6432Node\Adobe\Adobe Acrobat', 'HKLM:\SOFTWARE\Adobe\Acrobat Reader', 'HKLM:\SOFTWARE\WOW6432Node\Adobe\Acrobat Reader') { if (Test-Path -LiteralPath $k) { $acroThere = $true } }
$stA = Get-TweakState
if ($stA.ContainsKey('IFEO|AcroTray.exe') -or $stA.ContainsKey('ACROTRAY|StartupShortcuts') -or @($stA.Keys | Where-Object { $_ -like 'RUN|*' -and $stA[$_].Category -eq 'AcroTray' }).Count -gt 0) { $acroThere = $true }
$acroRuns = @()
foreach ($k in 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run') {
    if (-not (Test-Path -LiteralPath $k)) { continue }
    $key = Get-Item -LiteralPath $k
    foreach ($n in $key.GetValueNames()) {
        if ($n -and ([string]$key.GetValue($n, $null, 'DoNotExpandEnvironmentNames')).ToLowerInvariant().Contains('acrotray.exe')) { $acroRuns += "$k\$n"; $acroThere = $true }
    }
}
if ($acroThere) {
    if ($acroRuns.Count -eq 0) { Add-Result 'AcroTray' 'Run entries' 'PASS' 'no Run entry starts AcroTray.exe' }
    else { foreach ($r in $acroRuns) { Add-Result 'AcroTray' $r 'FAIL' 'starts AcroTray.exe' } }
    $ifeoKey = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe'
    $blocker = Join-Path $env:SystemRoot 'System32\systray.exe'
    $dbg = Get-RegValueInfo -Path $ifeoKey -Name 'Debugger'
    if ($dbg.Existed -and ([string]$dbg.Value).Trim('"') -ieq $blocker) { Add-Result 'AcroTray' "$ifeoKey\Debugger" 'PASS' "= $blocker (launches blocked)" }
    else { Add-Result 'AcroTray' "$ifeoKey\Debugger" 'FAIL' ("launch block not in place (now " + (Format-RegInfo $dbg) + ")") }
    $ap = @(Get-Process -Name 'AcroTray' -ErrorAction SilentlyContinue)
    if ($ap.Count -eq 0) { Add-Result 'AcroTray' 'AcroTray.exe' 'PASS' 'not running' }
    else { Add-Result 'AcroTray' 'AcroTray.exe' 'FAIL' "$($ap.Count) process(es) running" }
}

$um = $null
foreach ($d in 'System32', 'SysWOW64') { $p = Join-Path $env:SystemRoot "$d\SettingsHandlers_UnifiedMemory.dll"; if (-not $um -and (Test-Path -LiteralPath $p)) { $um = $p } }
if ($um) { Add-Result 'UnifiedMemory' $um 'INFO' 'unified-memory Settings handler present; where the setting is stored is not documented, so its value is not read (detection only)' }

# Services
foreach ($svc in Get-TweakServiceManifest) {
    $i = Get-ServiceStartInfo -Name $svc.Name
    $st = (Get-Service -Name $svc.Name -ErrorAction SilentlyContinue).Status
    if (-not $i) { if ($svc.Name -eq 'uhssvc') { Add-Result 'Updates' "Service uhssvc" 'PASS' 'not installed' } else { Add-Result 'Updates' "Service $($svc.Name)" 'WARN' 'not present' }; continue }
    if ($i.Start -eq 4) { Add-Result 'Updates' "Service $($svc.Name)" 'PASS' "Start=4 (Disabled), status=$st" }
    elseif (-not $hard) { Add-Result 'Updates' "Service $($svc.Name)" 'SKIP' "Start=$($i.Start) (-PolicyOnly)" }
    elseif ($temp -and $script:TempLiftSvc -contains $svc.Name) { Add-Result 'Updates' "Service $($svc.Name)" 'WARN' "Start=$($i.Start), status=$st (temporarily allowed)" }
    else {
        $reset = (Get-TweakState).ContainsKey("SVC|$($svc.Name)")
        $hint = if ($reset) { 'Windows reset this after Apply; re-run Disable-AutomaticUpdates.ps1' } else { 'expected 4; re-run Disable-AutomaticUpdates.ps1' }
        Add-Result 'Updates' "Service $($svc.Name)" 'FAIL' "Start=$($i.Start), status=$st ($hint)"
    }
}
if ($hard) {
    foreach ($n in $script:LockServices) {
        try {
            $sd = Get-TweakKeySddl -SubKey "SYSTEM\CurrentControlSet\Services\$n"
            if (Test-TweakLockSddl -Sddl $sd) { Add-Result 'Updates' "Key Services\$n" 'PASS' 'locked (owner Administrators, SYSTEM may not set values)' }
            else { Add-Result 'Updates' "Key Services\$n" 'FAIL' "not locked: $sd" }
        } catch { Add-Result 'Updates' "Key Services\$n" 'WARN' "could not read the ACL ($($_.Exception.Message)); not counted as missing" }
    }
    $fwDenied = $null
    foreach ($s in $script:FwServices) {
        if (-not (Get-Service -Name $s -ErrorAction SilentlyContinue)) { continue }
        $n = "$($script:FwPrefix)$s"
        try { $r = Get-TweakFwRule -Name $n } catch { $fwDenied = $_.Exception.Message; $r = $null }
        if ($fwDenied -and -not $r) { Add-Result 'Updates' "Firewall $n" 'WARN' "could not be read ($fwDenied); not counted as missing" }
        elseif (Test-TweakFwRuleOk $r) { Add-Result 'Updates' "Firewall $n" 'PASS' "outbound block enabled ($($r.Source))" }
        elseif (-not $r -and $temp) { Add-Result 'Updates' "Firewall $n" 'WARN' 'absent (temporarily allowed)' }
        else { Add-Result 'Updates' "Firewall $n" 'FAIL' $(if ($r) { "Enabled=$($r.Enabled) Direction=$($r.Direction) Action=$($r.Action)" } else { 'missing' }) }
        $sid = (Get-ItemProperty -LiteralPath "HKLM:\SYSTEM\CurrentControlSet\Services\$s" -Name ServiceSidType -ErrorAction SilentlyContinue).ServiceSidType
        if ($sid -ne 1 -and $sid -ne 3) { Add-Result 'Updates' "Firewall $n" 'WARN' "$s has no service SID (ServiceSidType=$sid); the service-scoped rule may not match" }
    }
}

# Scheduled tasks
foreach ($f in $script:UpdateTaskFolders) {
    foreach ($t in @(Get-ScheduledTask -TaskPath $f -ErrorAction SilentlyContinue)) {
        $n = "Task $($t.TaskPath)$($t.TaskName)"
        if ($t.State -eq 'Disabled') { Add-Result 'Updates' $n 'PASS' 'Disabled' }
        else { Add-Result 'Updates' $n 'WARN' "$($t.State) (refused even as SYSTEM, or -PolicyOnly; harmless while the update services are Start=4)" }
    }
}

# WU agent view
try {
    $au = (New-Object -ComObject Microsoft.Update.AutoUpdate).Settings
    if ($au.NotificationLevel -eq 1) { Add-Result 'Updates' 'WU agent NotificationLevel' 'WARN' '1 = automatic updates disabled (informational; the app does not set this)' }
    else { Add-Result 'Updates' 'WU agent NotificationLevel' 'WARN' "$($au.NotificationLevel) (informational; 1 = disabled; the app does not set this)" }
} catch { Add-Result 'Updates' 'WU agent NotificationLevel' 'WARN' "could not query ($($_.Exception.Message))" }

# Copilot
$all = $false; if (Test-IsAdmin) { $all = $true }
$pk = if ($all) { @(Get-AppxPackage -AllUsers -Name '*Copilot*' -ErrorAction SilentlyContinue) } else { @(Get-AppxPackage -Name '*Copilot*' -ErrorAction SilentlyContinue) }
if ($pk.Count -eq 0) { Add-Result 'Copilot' 'Appx *Copilot*' 'PASS' ("none installed" + $(if ($all) { ' (all users)' } else { ' (current user)' })) }
else { Add-Result 'Copilot' 'Appx *Copilot*' 'FAIL' (($pk | ForEach-Object { $_.PackageFullName }) -join ', ') }
$hub = @(Get-AppxPackage -Name 'Microsoft.MicrosoftOfficeHub' -ErrorAction SilentlyContinue)
if ($hub.Count -eq 0) { Add-Result 'Copilot' 'Appx Microsoft.MicrosoftOfficeHub' 'PASS' 'not installed' } else { Add-Result 'Copilot' 'Appx Microsoft.MicrosoftOfficeHub' 'WARN' 'installed (expected if -KeepMicrosoft365App)' }
$prov = @(Get-AppxProvisionedPackage -Online -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*Copilot*' })
if ($all) { if ($prov.Count -eq 0) { Add-Result 'Copilot' 'Provisioned *Copilot*' 'PASS' 'none' } else { Add-Result 'Copilot' 'Provisioned *Copilot*' 'FAIL' (($prov | ForEach-Object { $_.PackageName }) -join ', ') } }
foreach ($fam in $script:CopilotFamilies) {
    $k = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Deprovisioned\$fam"
    if (Test-Path -LiteralPath $k) { Add-Result 'Copilot' "Deprovisioned\$fam" 'PASS' 'present' }
    elseif ($fam -like '*OfficeHub*') { Add-Result 'Copilot' "Deprovisioned\$fam" 'WARN' 'absent (expected if -KeepMicrosoft365App)' }
    else { Add-Result 'Copilot' "Deprovisioned\$fam" 'FAIL' 'absent' }
}
if (@(Get-Process -Name 'Copilot','Microsoft.Copilot' -ErrorAction SilentlyContinue).Count -gt 0) { Add-Result 'Copilot' 'Copilot process' 'FAIL' 'running' } else { Add-Result 'Copilot' 'Copilot process' 'PASS' 'not running' }

# God Mode (user Desktop or Public Desktop; any matching folder name)
$gms = @(Get-GodModeFolders)
if ($gms.Count -eq 0) { Add-Result 'GodMode' 'God Mode folder' 'FAIL' 'no God Mode folder on the Desktop or Public Desktop' }
else { foreach ($gm in $gms) { Add-Result 'GodMode' $gm 'PASS' 'exists' } }

# Re-apply task (optional)
$rt = Get-ScheduledTask -TaskPath '\Win10Tweaks\' -TaskName 'Reapply-Tweaks' -ErrorAction SilentlyContinue
if ($rt) { Add-Result 'Reapply' 'Task \Win10Tweaks\Reapply-Tweaks' 'PASS' "$($rt.State)" } else { Add-Result 'Reapply' 'Task \Win10Tweaks\Reapply-Tweaks' 'WARN' 'not registered (optional: -RegisterReapplyTask)' }

# Output
foreach ($r in $results) {
    $c = switch ($r.Status) { 'PASS' { 'Green' } 'FAIL' { 'Red' } default { 'Yellow' } }
    Write-Host ('[{0}] {1,-13} {2} {3}' -f $r.Status, $r.Category, $r.Item, $r.Detail) -ForegroundColor $c
}
$p = @($results | Where-Object Status -eq 'PASS').Count; $f = @($results | Where-Object Status -eq 'FAIL').Count; $w = @($results | Where-Object Status -eq 'WARN').Count
Write-Host ''
Write-Host "PASS $p  FAIL $f  WARN $w" -ForegroundColor Cyan
Write-Host ''
Write-Host 'Last 5 installed updates (Get-HotFix):' -ForegroundColor Cyan
try { Get-HotFix | Sort-Object { $_.InstalledOn } -Descending | Select-Object -First 5 HotFixID, Description, InstalledOn | Format-Table -AutoSize | Out-String | Write-Host } catch { Write-Host "Get-HotFix failed: $($_.Exception.Message)" }
Write-Host 'Note: gpresult /r lists GPO-delivered policy only; values written by this kit are local registry policy and will not show there as an applied GPO.' -ForegroundColor DarkGray
