#requires -Version 5.1
<#
.SYNOPSIS
  Hide Home and Gallery in the Explorer navigation pane.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Hide-ExplorerHomeGallery'

$cat = 'ExplorerGallery'
Write-TweakLog '--- Hide Home and Gallery in the Explorer navigation pane. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Hide-ExplorerHomeGallery'
