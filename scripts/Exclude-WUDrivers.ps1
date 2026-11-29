#requires -Version 5.1
<#
.SYNOPSIS
  Exclude drivers from Windows Update quality updates.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Exclude-WUDrivers'

$cat = 'ExcludeDrivers'
Write-TweakLog '--- Exclude drivers from Windows Update quality updates. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Exclude-WUDrivers'
