#requires -Version 5.1
<#
.SYNOPSIS
  Stop Microsoft Edge recommending itself as the default PDF viewer. Opt-in. Windows 10 and 11.
  Revert: Revert-Tweaks.ps1 -EdgePdf.
.DESCRIPTION
  Writes ShowPDFDefaultRecommendationsEnabled = 0 (REG_DWORD) under HKLM\SOFTWARE\Policies\Microsoft\Edge,
  creating the key if it is missing. 0 = no recommendations; missing or 1 = recommendations shown.
  The original value (or its absence) is saved in C:\ProgramData\Win10Tweaks\state.json (shared with the app),
  and so is whether the Edge policy key existed before, so Revert removes the key only if this script created it
  and it is empty afterwards. Restart Edge to see the change (edge://policy).
  Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-EdgePdfRecommendation'

$cat = 'EdgePdf'
$key = 'HKLM:\SOFTWARE\Policies\Microsoft\Edge'
$keyId = 'KEY|EdgePdf|HKLM'
Write-TweakLog '--- Stop Microsoft Edge recommending itself as the default PDF viewer. ---'

$keyExisted = Test-Path -LiteralPath $key
if (-not $WhatIfPreference) {
    Save-TweakOriginal -Id $keyId -Data @{ Category = $cat; Kind = 'KeyExisted'; Path = $key; KeyExisted = [bool]$keyExisted }
}
Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
    Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
}

$cu = 'HKCU:\Software\Policies\Microsoft\Edge'
if (Test-Path -LiteralPath $cu) {
    $v = (Get-Item -LiteralPath $cu).GetValue('ShowPDFDefaultRecommendationsEnabled', $null)
    if ($null -ne $v -and [int]$v -eq 1) {
        Write-TweakLog "$cu\ShowPDFDefaultRecommendationsEnabled = 1 (per-user policy turns the recommendations on). The machine policy normally wins, but check edge://policy after restarting Edge." 'WARN'
    }
}
Write-TweakLog 'Restart Microsoft Edge to see the change (edge://policy lists the policy).' 'INFO'
Write-TweakLog 'Microsoft says this policy does not apply to an Edge profile signed in with a Microsoft account.' 'INFO'

Write-TweakSummary -Name 'Disable-EdgePdfRecommendation'
