#requires -Version 5.1
<#
.SYNOPSIS
  Turn off the snap layouts hover flyout.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-SnapAssistFlyout'

$cat = 'SnapFlyout'
Write-TweakLog '--- Turn off the snap layouts hover flyout. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Disable-SnapAssistFlyout'
