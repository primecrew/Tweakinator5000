#requires -Version 5.1
<#
.SYNOPSIS
  Keep this a local account: block adding or switching the Windows sign-in to a Microsoft account.
.DESCRIPTION
  Sets the official "Accounts: Block Microsoft accounts" policy to
  "Users can't add Microsoft accounts" (NoConnectedUser=1).
  It does not use value 3 (which would also block sign-in with existing Microsoft accounts).
  Store, Xbox, OneDrive and similar can still sign in per app. Existing linked accounts still sign in to Windows.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-LocalAccountOnly'

$cat = 'LocalAccount'
Write-TweakLog '--- Keep this a local account (NoConnectedUser=1; does not use strict mode 3). ---'
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
  Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

Write-TweakSummary -Name 'Set-LocalAccountOnly'
