#requires -Version 5.1
<#
.SYNOPSIS
  Add End task to the taskbar right-click menu.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Enable-TaskbarEndTask'

$cat = 'EndTask'
Write-TweakLog '--- Add End task to the taskbar right-click menu. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Enable-TaskbarEndTask'
