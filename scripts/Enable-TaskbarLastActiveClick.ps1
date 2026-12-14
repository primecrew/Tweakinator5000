#requires -Version 5.1
<#
.SYNOPSIS
  Taskbar button click opens that app's last active window. Opt-in. Works on Windows 10; some Windows 11 builds ignore it. Revert: Revert-Tweaks.ps1 -LastActiveClick.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Enable-TaskbarLastActiveClick'

$cat = 'LastActiveClick'
Write-TweakLog '--- Taskbar click opens the last active window. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}
Write-TweakLog 'Restart Explorer or sign out and back in to see it. Some Windows 11 builds ignore this setting.' 'INFO'

Write-TweakSummary -Name 'Enable-TaskbarLastActiveClick'
