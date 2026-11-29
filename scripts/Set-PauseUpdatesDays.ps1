#requires -Version 5.1
<#
.SYNOPSIS
  Extend the Pause updates slider (FlightSettingsMaxPauseDays=365).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-PauseUpdatesDays'

$cat = 'PauseUpdates'
Write-TweakLog '--- Extend the Pause updates slider (FlightSettingsMaxPauseDays=365). ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Set-PauseUpdatesDays'
