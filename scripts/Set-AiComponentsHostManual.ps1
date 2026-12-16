#requires -Version 5.1
<#
.SYNOPSIS
  Stops the Windows AI Components Host (WSAIFabricSvc) and sets it to Manual, so it does not preload AI models into memory.
  Opt-in. Windows 11 with that service only (24H2+). Never sets Disabled. Revert: Revert-Tweaks.ps1 -AiHost.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-AiComponentsHostManual'

$name = 'WSAIFabricSvc'
$id = "SVC|$name"
Write-TweakLog '--- Windows AI Components Host (WSAIFabricSvc): stop it and set it to Manual. ---'
$info = Get-ServiceStartInfo -Name $name
if (-not $info) {
    Write-TweakLog "Service $name is not present on this PC (Windows 11 24H2 or later only) - skipped" 'SKIP'
} else {
    $names = @{ 2 = 'Automatic'; 3 = 'Manual'; 4 = 'Disabled' }
    $cur = [int]$info.Start
    $curName = if ($names.ContainsKey($cur)) { $names[$cur] } else { "Start=$cur" }
    if ($cur -eq 2 -and $info.DelayedAutostart -eq 1) { $curName = 'Automatic (Delayed Start)' }
    if ($cur -eq 4) {
        Write-TweakLog "Service $name is Disabled already; left alone (this tweak never sets Disabled)" 'SKIP'
    } elseif ($cur -eq 3) {
        Write-TweakLog "Service $name start type already = Manual" 'SKIP'
    } elseif ($PSCmdlet.ShouldProcess("Service $name", "Set start type Manual (was $curName)")) {
        Save-TweakOriginal -Id $id -Data @{ Category = 'AiHost'; Kind = 'Service'; Name = $name; Start = $cur; DelayedAutostart = $info.DelayedAutostart }
        try {
            Set-Service -Name $name -StartupType Manual -ErrorAction Stop
            $now = [int](Get-ServiceStartInfo -Name $name).Start
            if ($now -eq 3) { Write-TweakLog "Service $name start type : $curName -> Manual" 'SET' }
            else { Write-TweakLog "Service $name : start type is still $now after the change" 'ERROR' }
        } catch { Write-TweakLog "Service $name : could not set Manual ($($_.Exception.Message))" 'ERROR' }
    } else {
        Write-TweakLog "Service $name start type : $curName -> Manual" 'WHATIF'
    }
    $svc = Get-Service -Name $name -ErrorAction SilentlyContinue
    if ($svc -and $svc.Status -ne 'Stopped') {
        if ($PSCmdlet.ShouldProcess("Service $name", 'Stop')) {
            try { Stop-Service -Name $name -Force -ErrorAction Stop; Write-TweakLog "Service $name : $($svc.Status) -> Stopped" 'SET' }
            catch { Write-TweakLog "Service $name : could not stop it now ($($_.Exception.Message)). With start type Manual it will not start by itself after the next restart." 'WARN' }
        } else { Write-TweakLog "Service $name : $($svc.Status) -> Stopped" 'WHATIF' }
    } elseif ($svc) { Write-TweakLog "Service $name was not running" 'SKIP' }
    $procs = @(Get-Process -Name 'WorkloadsSessionHost' -ErrorAction SilentlyContinue)
    $mb = 0; if ($procs.Count -gt 0) { $mb = [math]::Round((($procs | Measure-Object -Property WorkingSet64 -Sum).Sum) / 1MB) }
    Write-TweakLog "Now: $($procs.Count) WorkloadsSessionHost.exe process(es), $mb MB working set" 'INFO'
    Write-TweakLog 'Recall, Click to Do, semantic search and similar AI features may stop working while this service is stopped. Windows may start the service again, and an update may reset its start type; run this script again if that happens.' 'WARN'
}

Write-TweakSummary -Name 'Set-AiComponentsHostManual'
