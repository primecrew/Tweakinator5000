#requires -Version 5.1
<#
.SYNOPSIS
  Hide the search box on the taskbar.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Hide-TaskbarSearch'

$cat = 'TaskbarSearch'
Write-TweakLog '--- Hide the search box on the taskbar. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Hide-TaskbarSearch'
