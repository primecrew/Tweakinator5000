#requires -Version 5.1
<#
.SYNOPSIS
  Never combine taskbar buttons (show labels).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-NeverCombineTaskbar'

$cat = 'TaskbarCombine'
Write-TweakLog '--- Never combine taskbar buttons (show labels). ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Set-NeverCombineTaskbar'
