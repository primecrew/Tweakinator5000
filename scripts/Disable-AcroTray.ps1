#requires -Version 5.1
<#
.SYNOPSIS
  Stop Adobe Acrobat's AcroTray.exe (Acrobat Assistant) tray helper and keep it from coming back. Opt-in.
  Windows 10 and 11, only when Adobe Acrobat / Acrobat Reader is installed. Revert: Revert-Tweaks.ps1 -AcroTray.
.DESCRIPTION
  1. Ends running AcroTray.exe processes.
  2. Saves and removes every Run value whose data starts AcroTray.exe (HKLM Run, HKLM WOW6432Node Run, HKCU Run),
     and moves Startup-folder shortcuts that start AcroTray.exe to C:\ProgramData\Win10Tweaks\AcroTray-StartupBackup.
  3. Blocks every launch of AcroTray.exe with a Debugger value under
     HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe
     pointing at the Windows stub systray.exe (does nothing and exits).
  AcroTray.exe itself is not renamed, deleted or modified, so Windows Installer repair is not triggered.
  Acrobat, its updater service and its tasks are not changed. Originals are saved in state.json (shared with the app).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-AcroTray'

$cat = 'AcroTray'
$runKeys = @('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run')
$ifeo = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe'
$ifeoId = 'IFEO|AcroTray.exe'
$backupId = 'ACROTRAY|StartupShortcuts'
$backupDir = Join-Path (Join-Path $env:ProgramData 'Win10Tweaks') 'AcroTray-StartupBackup'
$blocker = Join-Path $env:SystemRoot 'System32\systray.exe'

Write-TweakLog '--- Stop Adobe Acrobat''s AcroTray (Acrobat Assistant) tray helper. ---'

function Get-AcroRunEntries {
    $out = @()
    foreach ($k in $runKeys) {
        if (-not (Test-Path -LiteralPath $k)) { continue }
        $key = Get-Item -LiteralPath $k
        foreach ($n in $key.GetValueNames()) {
            if (-not $n) { continue }
            $kind = $key.GetValueKind($n).ToString()
            if ($kind -ne 'String' -and $kind -ne 'ExpandString') { continue }
            $v = [string]$key.GetValue($n, $null, 'DoNotExpandEnvironmentNames')
            if ($v.ToLowerInvariant().Contains('acrotray.exe')) { $out += [pscustomobject]@{ Path = $k; Name = $n; Kind = $kind; Value = $v } }
        }
    }
    return $out
}

function Get-AcroStartupLinks {
    $dirs = @()
    if ($env:ProgramData) { $dirs += Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\StartUp' }
    if ($env:APPDATA) { $dirs += Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Startup' }
    $out = @()
    foreach ($d in ($dirs | Select-Object -Unique)) {
        if (-not (Test-Path -LiteralPath $d)) { continue }
        foreach ($f in (Get-ChildItem -LiteralPath $d -Filter '*.lnk' -File -ErrorAction SilentlyContinue)) {
            try {
                $b = [IO.File]::ReadAllBytes($f.FullName)
                $t = ([Text.Encoding]::ASCII.GetString($b) + ' ' + [Text.Encoding]::Unicode.GetString($b)).ToLowerInvariant()
                if ($t.Contains('acrotray.exe')) { $out += $f.FullName }
            } catch { }
        }
    }
    return $out
}

function Test-AcrobatInstalled {
    foreach ($k in 'HKLM:\SOFTWARE\Adobe\Adobe Acrobat', 'HKLM:\SOFTWARE\WOW6432Node\Adobe\Adobe Acrobat', 'HKLM:\SOFTWARE\Adobe\Acrobat Reader', 'HKLM:\SOFTWARE\WOW6432Node\Adobe\Acrobat Reader') {
        if (Test-Path -LiteralPath $k) { return $true }
    }
    foreach ($d in @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramW6432)) {
        if (-not $d) { continue }
        foreach ($rel in 'Adobe\Acrobat DC\Acrobat\AcroTray.exe', 'Adobe\Acrobat\Acrobat\AcroTray.exe', 'Adobe\Acrobat Reader DC\Reader\AcroTray.exe', 'Adobe\Acrobat Reader\Reader\AcroTray.exe') {
            if (Test-Path -LiteralPath (Join-Path $d $rel)) { return $true }
        }
    }
    if (@(Get-AcroRunEntries).Count -gt 0) { return $true }
    $st = Get-TweakState
    if ($st.ContainsKey($ifeoId) -or $st.ContainsKey($backupId)) { return $true }
    return $false
}

if (-not (Test-AcrobatInstalled)) {
    Write-TweakLog 'Adobe Acrobat / Acrobat Reader is not installed on this PC - skipped' 'SKIP'
    Write-TweakSummary -Name 'Disable-AcroTray'
    return
}

# 1. Running processes
$procs = @(Get-Process -Name 'AcroTray' -ErrorAction SilentlyContinue)
if ($procs.Count -gt 0) {
    if ($PSCmdlet.ShouldProcess('AcroTray.exe', 'End process')) {
        $procs | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 500
        $left = @(Get-Process -Name 'AcroTray' -ErrorAction SilentlyContinue).Count
        if ($left -eq 0) { Write-TweakLog "AcroTray.exe : $($procs.Count) running -> ended" 'SET' }
        else { Write-TweakLog "AcroTray.exe : $left process(es) still running (could not be ended)" 'WARN' }
    } else { Write-TweakLog "AcroTray.exe : $($procs.Count) running -> ended" 'WHATIF' }
} else { Write-TweakLog 'AcroTray.exe was not running' 'SKIP' }

# 2a. Run entries
$runs = @(Get-AcroRunEntries)
if ($runs.Count -eq 0) { Write-TweakLog 'No Run entry starts AcroTray.exe' 'SKIP' }
foreach ($r in $runs) {
    $target = "$($r.Path)\$($r.Name)"
    if ($PSCmdlet.ShouldProcess($target, 'Remove startup entry')) {
        Save-TweakOriginal -Id "RUN|$($r.Path)|$($r.Name)" -Data @{ Category = $cat; Kind = 'RunEntry'; Path = $r.Path; Name = $r.Name; ValueKind = $r.Kind; Value = $r.Value }
        try {
            Remove-ItemProperty -LiteralPath $r.Path -Name $r.Name -Force -ErrorAction Stop
            Write-TweakLog "$target : `"$($r.Value)`" ($($r.Kind)) -> <absent> (startup entry removed; original saved)" 'SET'
        } catch { Write-TweakLog "$target : could not be removed ($($_.Exception.Message))" 'ERROR' }
    } else { Write-TweakLog "$target : `"$($r.Value)`" -> <absent>" 'WHATIF' }
}

# 2b. Startup-folder shortcuts
$links = @(Get-AcroStartupLinks)
if ($links.Count -gt 0) {
    $saved = @()
    $st = Get-TweakState
    if ($st.ContainsKey($backupId) -and $st[$backupId].Files) { $saved = @($st[$backupId].Files) }
    foreach ($l in $links) {
        $file = Split-Path -Leaf $l
        $dest = Join-Path $backupDir $file
        $i = 1
        while (Test-Path -LiteralPath $dest) { $dest = Join-Path $backupDir "$i-$file"; $i++ }
        if ($PSCmdlet.ShouldProcess($l, 'Move Startup shortcut to backup')) {
            try {
                if (-not (Test-Path -LiteralPath $backupDir)) { New-Item -ItemType Directory -Path $backupDir -Force | Out-Null }
                Move-Item -LiteralPath $l -Destination $dest -Force -ErrorAction Stop
                Write-TweakLog "Startup shortcut $l : moved to $dest (backup)" 'SET'
                $saved += [pscustomobject]@{ From = $l; Backup = $dest }
            } catch { Write-TweakLog "Startup shortcut $l : could not be moved ($($_.Exception.Message))" 'ERROR' }
        } else { Write-TweakLog "Startup shortcut $l : moved to backup" 'WHATIF' }
    }
    if (-not $WhatIfPreference) {
        $st = Get-TweakState
        $st[$backupId] = [pscustomobject]@{ Category = $cat; Kind = 'StartupShortcuts'; Files = $saved; RecordedAt = (Get-Date).ToString('s') }
        ($st | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $script:StateFile -Encoding UTF8
    }
}

# 3. Launch block (IFEO Debugger -> systray.exe)
if (-not (Test-Path -LiteralPath $blocker)) { Write-TweakLog "$blocker was not found; the launch block is still written, but check it on this PC" 'WARN' }
$keyExisted = Test-Path -LiteralPath $ifeo
$prev = Get-RegValueInfo -Path $ifeo -Name 'Debugger'
$curDbg = if ($prev.Existed) { [string]$prev.Value } else { $null }
if ($curDbg -and $curDbg.Trim('"') -ieq $blocker) {
    Write-TweakLog "$ifeo\Debugger already = $blocker" 'SKIP'
} elseif ($PSCmdlet.ShouldProcess("$ifeo\Debugger", "Set to $blocker")) {
    Save-TweakOriginal -Id $ifeoId -Data @{ Category = $cat; Kind = 'IfeoDebugger'; Path = $ifeo; KeyExisted = [bool]$keyExisted; DebuggerExisted = [bool]$prev.Existed; DebuggerKind = $prev.Kind; Debugger = $curDbg }
    try {
        if (-not $keyExisted) { New-Item -Path $ifeo -Force | Out-Null }
        New-ItemProperty -LiteralPath $ifeo -Name 'Debugger' -PropertyType String -Value $blocker -Force -ErrorAction Stop | Out-Null
        $before = if ($prev.Existed) { "`"$curDbg`"" } else { '<absent>' }
        Write-TweakLog "$ifeo\Debugger : $before -> `"$blocker`" (AcroTray.exe launches are redirected to the do-nothing stub)" 'SET'
    } catch { Write-TweakLog "$ifeo\Debugger : could not be written ($($_.Exception.Message))" 'ERROR' }
} else { Write-TweakLog "$ifeo\Debugger -> `"$blocker`"" 'WHATIF' }

Write-TweakLog 'Adobe Acrobat itself, its updater and its services are not changed. Features that use the AcroTray helper (some PDF conversion / tray actions) may not work while it is blocked.' 'INFO'

Write-TweakSummary -Name 'Disable-AcroTray'
