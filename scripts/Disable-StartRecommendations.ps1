#requires -Version 5.1
<#
.SYNOPSIS
  Turn off Start recommendations and show more pins.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-StartRecommendations'

$cat = 'StartReco'
Write-TweakLog '--- Turn off Start recommendations and show more pins. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Disable-StartRecommendations'
