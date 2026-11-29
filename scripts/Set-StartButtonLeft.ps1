#requires -Version 5.1
<#
.SYNOPSIS
  Move the Windows 11 Start button to the left.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-StartButtonLeft'

$cat = 'StartLeft'
Write-TweakLog '--- Move the Windows 11 Start button to the left. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Set-StartButtonLeft'
