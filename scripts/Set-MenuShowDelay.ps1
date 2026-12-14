#requires -Version 5.1
<#
.SYNOPSIS
  Menu show delay 200 ms (Windows default 400). Opt-in. Revert: Revert-Tweaks.ps1 -MenuDelay.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-MenuShowDelay'

$cat = 'MenuDelay'
Write-TweakLog '--- Faster menus: MenuShowDelay = 200 (default 400). ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}
Write-TweakLog 'Sign out and back in for the new menu delay to take effect.' 'INFO'

Write-TweakSummary -Name 'Set-MenuShowDelay'
