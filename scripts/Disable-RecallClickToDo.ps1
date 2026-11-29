#requires -Version 5.1
<#
.SYNOPSIS
  Turn off Recall and Click to Do when those features are present.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-RecallClickToDo'

$cat = 'Recall'
Write-TweakLog '--- Turn off Recall and Click to Do when those features are present. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Disable-RecallClickToDo'
