#requires -Version 5.1
<#
.SYNOPSIS
  Turn off Start account and Windows Backup reminder nags.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-AccountNags'

$cat = 'AccountNags'
Write-TweakLog '--- Turn off Start account and Windows Backup reminder nags. ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Disable-AccountNags'
