#requires -Version 5.1
<#
.SYNOPSIS
  Pin to the installed Windows 11 feature version (DisplayVersion).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Pin-Windows11Version'

$cat = 'PinWin11'
Write-TweakLog '--- Pin to the installed Windows 11 feature version (DisplayVersion). ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

$dv = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -Name DisplayVersion -ErrorAction SilentlyContinue).DisplayVersion
if (-not $dv) { Write-Warning 'DisplayVersion could not be read; the pin value was not written.'; return }
Set-TweakRegistry -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate' -Name 'TargetReleaseVersionInfo' -Type String -Value $dv -Category $cat -Note 'Pinned to the installed DisplayVersion'
if ($dv -ieq '24H2') { Write-TweakLog 'Windows 11 24H2 Home/Pro ended updates on 13 October 2026. Pinning 24H2 does not invent security updates.' 'WARN' }


Write-TweakSummary -Name 'Pin-Windows11Version'
