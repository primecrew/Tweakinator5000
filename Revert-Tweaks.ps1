#requires -Version 5.1
<#
.SYNOPSIS
  Undoes what this kit set. Self-elevates (UAC). Supports -WhatIf.
.DESCRIPTION
  Uses C:\ProgramData\Win10Tweaks\state.json (original values recorded the first time each item was touched):
    - value existed before  -> original data/type restored
    - value did not exist   -> deleted (back to "Not configured")
  Without a recorded original it falls back to deleting the value / stock 22H2 service start types.
  It cannot restore an unknown earlier state perfectly, and it cannot reinstall removed apps
  (reinstall Copilot / Microsoft 365 Copilot from the Microsoft Store if you want them back).
  No switch = revert everything. SoftwareDistribution cleanup has nothing to revert.
.EXAMPLE
  .\Revert-Tweaks.ps1 -Updates      # re-enable Windows Update only (e.g. to install ESU patches)
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param([switch]$Updates, [switch]$Notifications, [switch]$BlockWin11, [switch]$Copilot, [switch]$Spotlight, [switch]$StartSearch, [switch]$Scoobe, [switch]$GodMode, [switch]$AccountNags, [switch]$LocalAccount, [switch]$AdvertisingId, [switch]$BlackTaskbar, [switch]$MenuDelay, [switch]$LastActiveClick, [switch]$AiHost, [switch]$ChromeAI, [switch]$AcroTray, [switch]$EdgePdf, [switch]$ReapplyTask)

$here = Split-Path -Parent $PSCommandPath
. (Join-Path $here 'scripts\TweakCommon.ps1')
if (-not (Test-IsAdmin)) {
    $fwd = @{}; foreach ($k in $PSBoundParameters.Keys) { $fwd[$k] = $PSBoundParameters[$k] }
    if ($WhatIfPreference -and -not $fwd.ContainsKey('WhatIf')) { $fwd['WhatIf'] = [switch]$true }
    Invoke-SelfElevate -ScriptPath $PSCommandPath -BoundParameters $fwd | Out-Null
    exit
}
Initialize-TweakLog -Name 'Revert-Tweaks'

$cats = @()
if ($Updates) { $cats += 'Updates' }; if ($Notifications) { $cats += 'Notifications' }; if ($BlockWin11) { $cats += 'BlockWin11' }
if ($Copilot) { $cats += 'Copilot' }; if ($Spotlight) { $cats += 'Spotlight' }; if ($StartSearch) { $cats += 'StartSearch' }; if ($Scoobe) { $cats += 'Scoobe' }; if ($GodMode) { $cats += 'GodMode' }
if ($AccountNags) { $cats += 'AccountNags' }; if ($LocalAccount) { $cats += 'LocalAccount' }
if ($AdvertisingId) { $cats += 'AdvertisingId' }; if ($BlackTaskbar) { $cats += 'BlackTaskbar' }; if ($MenuDelay) { $cats += 'MenuDelay' }; if ($LastActiveClick) { $cats += 'LastActiveClick' }
if ($AiHost) { $cats += 'AiHost' }
if ($ChromeAI) { $cats += 'ChromeAI' }; if ($AcroTray) { $cats += 'AcroTray' }; if ($EdgePdf) { $cats += 'EdgePdf' }
$all = ($cats.Count -eq 0 -and -not $ReapplyTask)
if ($all) { $cats = @(Get-TweakManifest | ForEach-Object { $_.Category } | Select-Object -Unique); $ReapplyTask = [switch]$true }
if ($all) { $cats += 'AiHost' }   # service tweak, not in the registry manifest
if ($all) { $cats += 'AcroTray' } # startup entries + launch block, not in the registry manifest
Write-TweakLog "Reverting: $($cats -join ', ')$(if ($ReapplyTask) { ', ReapplyTask' })"

# Remove the re-apply task first so it can't re-apply mid-revert
if ($ReapplyTask) {
    $rt = Get-ScheduledTask -TaskPath '\Win10Tweaks\' -TaskName 'Reapply-Tweaks' -ErrorAction SilentlyContinue
    if ($rt) {
        if ($PSCmdlet.ShouldProcess('Task \Win10Tweaks\Reapply-Tweaks', 'Unregister')) {
            try { Unregister-ScheduledTask -TaskPath '\Win10Tweaks\' -TaskName 'Reapply-Tweaks' -Confirm:$false -ErrorAction Stop; Write-TweakLog 'Task \Win10Tweaks\Reapply-Tweaks : registered -> removed' 'SET' }
            catch { Write-TweakLog "Could not remove re-apply task: $($_.Exception.Message)" 'ERROR' }
        } else { Write-TweakLog 'Task \Win10Tweaks\Reapply-Tweaks : registered -> removed' 'WHATIF' }
    } else { Write-TweakLog 'Re-apply task not registered' 'SKIP' }
}

$state = Get-TweakState

if ($cats -contains 'Updates') {
    Clear-TweakTempAllow
    Write-TweakLog '--- Firewall rules ---'
    Remove-TweakFirewallRules
    Write-TweakLog '--- Services ---'
    foreach ($svc in Get-TweakServiceManifest) {
        $id = "SVC|$($svc.Name)"
        if ($state.ContainsKey($id)) { $start = [int]$state[$id].Start; $del = $state[$id].DelayedAutostart }
        else {
            $cur = Get-ServiceStartInfo -Name $svc.Name
            if (-not $cur -or $cur.Start -ne 4) { Write-TweakLog "Service $($svc.Name) not disabled by this kit - left alone" 'SKIP'; continue }
            $start = $svc.DefaultStart; $del = $svc.DefaultDelayed; Write-TweakLog "No recorded original for $($svc.Name); using stock default Start=$start" 'WARN'
        }
        $d = $null; if ($null -ne $del) { $d = [int]$del }
        Set-TweakServiceStart -Name $svc.Name -Start $start -Category 'Revert' -DelayedAutostart $d
        if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $id; $state = Get-TweakState }
    }
    Write-TweakLog '--- Service key owner/permissions ---'
    if (-not $WhatIfPreference) { Restore-TweakKeyAcls; $state = Get-TweakState } else { Write-TweakLog 'Would restore recorded ACL|* owner + SDDL' 'WHATIF' }
    Write-TweakLog '--- Scheduled tasks ---'
    foreach ($id in @($state.Keys | Where-Object { $_ -like 'TASK|*' })) {
        $e = $state[$id]
        if ($e.Category -eq 'OneDrive') { continue }   # OneDrive tasks: scripts\Remove-OneDrive.ps1 -Revert
        if ($e.State -eq 'Disabled') { Remove-TweakStateEntry -Id $id; continue }
        $target = "Task $($e.TaskPath)$($e.TaskName)"
        if ($PSCmdlet.ShouldProcess($target, 'Enable')) {
            if (Enable-TweakTaskAny -TaskPath $e.TaskPath -TaskName $e.TaskName) { Write-TweakLog "$target : Disabled -> $($e.State)" 'SET'; Remove-TweakStateEntry -Id $id }
            else { Write-TweakLog "$target : enable failed" 'WARN' }
        } else { Write-TweakLog "$target : Disabled -> Ready" 'WHATIF' }
    }
    Remove-TweakStateEntry -Id 'MODE|Updates'
    $state = Get-TweakState
}

Write-TweakLog '--- Registry values ---'
foreach ($e in Get-TweakManifest | Where-Object { $cats -contains $_.Category }) {
    $id = "REG|$($e.Path)|$($e.Name)"
    if ($state.ContainsKey($id)) { Restore-TweakRegistryEntry -Entry $state[$id] -Id $id }
    else {
        $cur = Get-RegValueInfo -Path $e.Path -Name $e.Name
        if ($cur.Existed -and ("$($cur.Value)" -eq "$($e.Value)")) {
            Write-TweakLog "No recorded original for $($e.Path)\$($e.Name); deleting (Windows falls back to its default)" 'WARN'
            Remove-TweakRegistryValue -Path $e.Path -Name $e.Name
        } else { Write-TweakLog "$($e.Path)\$($e.Name) not set by this kit (now $(Format-RegInfo $cur)) - left alone" 'SKIP' }
    }
}

if ($cats -contains 'AiHost') {
    Write-TweakLog '--- Windows AI Components Host (WSAIFabricSvc) ---'
    $aiName = 'WSAIFabricSvc'; $aiId = "SVC|$aiName"
    $aiInfo = Get-ServiceStartInfo -Name $aiName
    $aiState = Get-TweakState
    if (-not $aiInfo) { Write-TweakLog "Service $aiName is not present on this PC - nothing to revert" 'SKIP' }
    elseif (-not $aiState.ContainsKey($aiId)) { Write-TweakLog "Service $aiName was not changed by this kit (no recorded original) - left alone" 'SKIP' }
    else {
        $e = $aiState[$aiId]
        $orig = [int]$e.Start
        $del = $null; if ($null -ne $e.DelayedAutostart) { $del = [int]$e.DelayedAutostart }
        $names = @{ 2 = 'Automatic'; 3 = 'Manual'; 4 = 'Disabled' }
        if ([int]$aiInfo.Start -eq $orig -and -not ($orig -eq 2 -and $del -eq 1 -and $aiInfo.DelayedAutostart -ne 1)) {
            Write-TweakLog "Service $aiName start type already = $($names[$orig])" 'SKIP'
        } elseif ($PSCmdlet.ShouldProcess("Service $aiName", "Restore start type $($names[$orig])")) {
            try {
                Set-Service -Name $aiName -StartupType $names[$orig] -ErrorAction Stop
                if ($orig -eq 2 -and $null -ne $del) { Set-ItemProperty -LiteralPath $aiInfo.RegPath -Name DelayedAutostart -Value $del -Type DWord -ErrorAction SilentlyContinue }
                Write-TweakLog "Service $aiName start type : restored $($names[$orig])" 'SET'
            } catch { Write-TweakLog "Service $aiName : could not restore the start type ($($_.Exception.Message))" 'ERROR' }
        } else { Write-TweakLog "Service $aiName start type : restored $($names[$orig])" 'WHATIF' }
        if ($orig -eq 2 -and -not $WhatIfPreference) {
            try { Start-Service -Name $aiName -ErrorAction Stop; Write-TweakLog "Service $aiName : started again (it was Automatic before)" 'SET' }
            catch { Write-TweakLog "Service $aiName : could not start it now ($($_.Exception.Message)); it starts at the next boot" 'WARN' }
        }
        if (-not $WhatIfPreference -and [int](Get-ServiceStartInfo -Name $aiName).Start -eq $orig) { Remove-TweakStateEntry -Id $aiId }
    }
}

if ($cats -contains 'ChromeAI') {
    Write-TweakLog '--- Turn off AI in Google Chrome: remove the policy key if it is empty ---'
    foreach ($k in 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'HKLM:\SOFTWARE\Policies\Google') {
        if (-not (Test-Path -LiteralPath $k)) { continue }
        $key = Get-Item -LiteralPath $k
        if (@($key.GetValueNames()).Count -eq 0 -and @($key.GetSubKeyNames()).Count -eq 0) {
            if ($PSCmdlet.ShouldProcess($k, 'Delete empty key')) {
                try { Remove-Item -LiteralPath $k -ErrorAction Stop; Write-TweakLog "$k : empty -> deleted" 'SET' }
                catch { Write-TweakLog "$k : empty, but could not be removed ($($_.Exception.Message))" 'WARN' }
            } else { Write-TweakLog "$k : empty -> deleted" 'WHATIF' }
        }
    }
}

if ($cats -contains 'EdgePdf') {
    Write-TweakLog '--- Stop Edge default PDF viewer recommendation: remove the Edge policy key if this kit created it and it is empty ---'
    $edgeKey = 'HKLM:\SOFTWARE\Policies\Microsoft\Edge'
    $edgeId = 'KEY|EdgePdf|HKLM'
    $state = Get-TweakState
    $created = $state.ContainsKey($edgeId) -and -not [bool]$state[$edgeId].KeyExisted
    if ($created -and (Test-Path -LiteralPath $edgeKey)) {
        $k = Get-Item -LiteralPath $edgeKey
        if (@($k.GetValueNames()).Count -eq 0 -and @($k.GetSubKeyNames()).Count -eq 0) {
            if ($PSCmdlet.ShouldProcess($edgeKey, 'Delete empty key')) {
                try { Remove-Item -LiteralPath $edgeKey -ErrorAction Stop; Write-TweakLog "$edgeKey : empty -> deleted (created by this kit)" 'SET' }
                catch { Write-TweakLog "$edgeKey : empty, but could not be removed ($($_.Exception.Message))" 'WARN' }
            } else { Write-TweakLog "$edgeKey : empty -> deleted (created by this kit)" 'WHATIF' }
        } else { Write-TweakLog "$edgeKey still has other values or subkeys; kept" 'INFO' }
    }
    if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $edgeId }
}

if ($cats -contains 'AcroTray') {
    Write-TweakLog '--- Adobe Acrobat AcroTray: restore startup entries and remove the launch block ---'
    $state = Get-TweakState
    $runs = @($state.Keys | Where-Object { $_ -like 'RUN|*' -and $state[$_].Category -eq 'AcroTray' })
    if ($runs.Count -eq 0) { Write-TweakLog 'No AcroTray Run entry was removed by this kit' 'SKIP' }
    foreach ($id in $runs) {
        $e = $state[$id]
        $target = "$($e.Path)\$($e.Name)"
        $cur = Get-RegValueInfo -Path $e.Path -Name $e.Name
        if ($cur.Existed) { Write-TweakLog "$target exists again (now $(Format-RegInfo $cur)); left alone" 'SKIP'; if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $id }; continue }
        if ($PSCmdlet.ShouldProcess($target, 'Restore startup entry')) {
            try {
                if (-not (Test-Path -LiteralPath $e.Path)) { New-Item -Path $e.Path -Force | Out-Null }
                New-ItemProperty -LiteralPath $e.Path -Name $e.Name -PropertyType $e.ValueKind -Value $e.Value -Force -ErrorAction Stop | Out-Null
                Write-TweakLog "$target : <absent> -> `"$($e.Value)`" ($($e.ValueKind)) [original restored]" 'SET'
                Remove-TweakStateEntry -Id $id
            } catch { Write-TweakLog "$target : restore failed ($($_.Exception.Message))" 'ERROR' }
        } else { Write-TweakLog "$target : restored" 'WHATIF' }
    }
    $backupId = 'ACROTRAY|StartupShortcuts'
    $state = Get-TweakState
    if ($state.ContainsKey($backupId)) {
        foreach ($f in @($state[$backupId].Files)) {
            if (-not $f) { continue }
            if (-not (Test-Path -LiteralPath $f.Backup)) { Write-TweakLog "Startup shortcut backup $($f.Backup) is missing; $($f.From) not restored" 'WARN' }
            elseif (Test-Path -LiteralPath $f.From) { Write-TweakLog "$($f.From) exists again; backup kept at $($f.Backup)" 'SKIP' }
            elseif ($PSCmdlet.ShouldProcess($f.From, 'Restore Startup shortcut')) {
                try { Move-Item -LiteralPath $f.Backup -Destination $f.From -Force -ErrorAction Stop; Write-TweakLog "Startup shortcut $($f.From) : restored" 'SET' }
                catch { Write-TweakLog "Startup shortcut $($f.From) : restore failed ($($_.Exception.Message))" 'ERROR' }
            }
        }
        if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $backupId }
    }
    $ifeoKey = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\AcroTray.exe'
    $ifeoId = 'IFEO|AcroTray.exe'
    $blocker = Join-Path $env:SystemRoot 'System32\systray.exe'
    $state = Get-TweakState
    $dbg = Get-RegValueInfo -Path $ifeoKey -Name 'Debugger'
    if ($state.ContainsKey($ifeoId)) {
        $e = $state[$ifeoId]
        if ($e.DebuggerExisted) {
            if ($PSCmdlet.ShouldProcess("$ifeoKey\Debugger", 'Restore original')) {
                try { New-ItemProperty -LiteralPath $ifeoKey -Name 'Debugger' -PropertyType $e.DebuggerKind -Value $e.Debugger -Force -ErrorAction Stop | Out-Null; Write-TweakLog "$ifeoKey\Debugger : restored original" 'SET'; Remove-TweakStateEntry -Id $ifeoId }
                catch { Write-TweakLog "$ifeoKey\Debugger : restore failed ($($_.Exception.Message))" 'ERROR' }
            }
        } else {
            if ($dbg.Existed) {
                if ($PSCmdlet.ShouldProcess("$ifeoKey\Debugger", 'Remove')) {
                    try { Remove-ItemProperty -LiteralPath $ifeoKey -Name 'Debugger' -Force -ErrorAction Stop; Write-TweakLog "$ifeoKey\Debugger : removed (was not set before)" 'SET' }
                    catch { Write-TweakLog "$ifeoKey\Debugger : could not be removed ($($_.Exception.Message))" 'ERROR' }
                }
            }
            if (-not $e.KeyExisted -and (Test-Path -LiteralPath $ifeoKey)) {
                $key = Get-Item -LiteralPath $ifeoKey
                if (@($key.GetValueNames()).Count -eq 0 -and @($key.GetSubKeyNames()).Count -eq 0 -and -not $WhatIfPreference) {
                    try { Remove-Item -LiteralPath $ifeoKey -ErrorAction Stop; Write-TweakLog "$ifeoKey : empty -> deleted (created by this kit)" 'SET' } catch { }
                }
            }
            if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $ifeoId }
        }
    } elseif ($dbg.Existed -and ([string]$dbg.Value).Trim('"') -ieq $blocker) {
        if ($PSCmdlet.ShouldProcess("$ifeoKey\Debugger", 'Remove')) {
            Remove-ItemProperty -LiteralPath $ifeoKey -Name 'Debugger' -Force -ErrorAction SilentlyContinue
            Write-TweakLog "$ifeoKey\Debugger : removed [no recorded original; it was this kit's block]" 'SET'
        }
    } else { Write-TweakLog "$ifeoKey\Debugger not set by this kit; left alone" 'SKIP' }
    Write-TweakLog 'AcroTray starts again at the next sign-in (or when Acrobat starts it).' 'INFO'
}

if ($cats -contains 'BlackTaskbar') {
    Write-TweakLog '--- Solid black taskbar: AccentPalette ---'
    Restore-TweakBlackPalette
}

if ($cats -contains 'Copilot') {
    Write-TweakLog '--- Copilot deprovision markers ---'
    foreach ($fam in $script:CopilotFamilies) {
        $k = "HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Appx\AppxAllUserStore\Deprovisioned\$fam"
        if (Test-Path -LiteralPath $k) {
            if ($PSCmdlet.ShouldProcess($k, 'Delete key')) {
                try { Remove-Item -LiteralPath $k -Force -ErrorAction Stop; Write-TweakLog "$k : present -> deleted" 'SET'; Remove-TweakStateEntry -Id "KEY|$k" }
                catch { Write-TweakLog "$k : $($_.Exception.Message)" 'ERROR' }
            } else { Write-TweakLog "$k : present -> deleted" 'WHATIF' }
        }
    }
    Write-TweakLog 'Removed apps are NOT reinstalled. Get Copilot / Microsoft 365 Copilot from the Microsoft Store if wanted (needs wuauserv enabled).' 'INFO'
}

if ($cats -contains 'GodMode') {
    $st = Get-TweakState
    $ids = @($st.Keys | Where-Object { $_ -like 'GODMODE|*' })
    if ($ids.Count -eq 0) {
        Write-TweakLog 'No God Mode folder recorded by this app; a user-made folder is left alone.' 'SKIP'
    } else {
        foreach ($id in $ids) {
            $gm = [string]$st[$id].Path
            $name = if ($gm) { [IO.Path]::GetFileName($gm) } else { '' }
            if (-not (Test-GodModeFolderName $name)) {
                Write-TweakLog "Recorded God Mode path is not a God Mode folder; left alone: $gm" 'WARN'
                Remove-TweakStateEntry -Id $id
                continue
            }
            if (Test-Path -LiteralPath $gm) {
                if ($PSCmdlet.ShouldProcess($gm, 'Remove folder created by this app')) {
                    try { Remove-Item -LiteralPath $gm -Force -Recurse -ErrorAction Stop; Write-TweakLog "$gm : present -> removed (created by this app)" 'SET' }
                    catch { Write-TweakLog "$gm : $($_.Exception.Message)" 'ERROR' }
                } else { Write-TweakLog "$gm : present -> removed (created by this app)" 'WHATIF' }
            } else { Write-TweakLog "$gm not present" 'SKIP' }
            Remove-TweakStateEntry -Id $id
        }
    }
}

Write-TweakLog 'Reboot to finish. Lock-screen background: re-pick Windows spotlight in Settings if you want it back.' 'INFO'
Write-TweakSummary -Name 'Revert-Tweaks'
