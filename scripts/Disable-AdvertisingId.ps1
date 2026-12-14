#requires -Version 5.1
<#
.SYNOPSIS
  Turn off the advertising ID (per-user value and the documented policy). Windows 10 and 11. Revert: Revert-Tweaks.ps1 -AdvertisingId.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-AdvertisingId'

$cat = 'AdvertisingId'
Write-TweakLog '--- Turn off the advertising ID. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Disable-AdvertisingId'
