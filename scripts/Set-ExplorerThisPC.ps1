#requires -Version 5.1
<#
.SYNOPSIS
  File Explorer opens to This PC, compact view, show extensions.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-ExplorerThisPC'

$cat = 'ExplorerThisPC'
Write-TweakLog '--- File Explorer opens to This PC, compact view, show extensions. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Set-ExplorerThisPC'
