#requires -Version 5.1
<#
.SYNOPSIS
  Solid black taskbar: dark Windows mode, accent color on Start and taskbar, transparency off, black accent (AccentPalette entries 4-6 only). Opt-in, cosmetic. Revert: Revert-Tweaks.ps1 -BlackTaskbar (restores the original values and palette bytes).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-BlackTaskbar'

$cat = 'BlackTaskbar'
Write-TweakLog '--- Solid black taskbar. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}
Set-TweakBlackPalette -Category $cat
Write-TweakLog 'The taskbar usually turns black right away; if not, restart Explorer or sign out and back in. This changes your current accent color; Revert-Tweaks.ps1 -BlackTaskbar puts it back.' 'INFO'

Write-TweakSummary -Name 'Set-BlackTaskbar'
