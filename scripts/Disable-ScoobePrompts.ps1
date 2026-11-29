#requires -Version 5.1
<#
.SYNOPSIS
  Turns off the "Let's finish setting up your device" (SCOOBE) prompts on Windows 10 and 11.

.DESCRIPTION
  Per-user values only. Does not disable Windows Update, Search, or indexing.

  Core:
    HKCU\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement
      ScoobeSystemSettingEnabled = 0
    HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager
      SubscribedContent-310093Enabled = 0   (Windows welcome experience after updates)

  Related Settings suggestion values (SubscribedContent-338389, 338393, 353694, 353696)
  stay on Disable-LockScreenSpotlight.ps1 and are not written again here.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-ScoobePrompts'

$cat = 'Scoobe'
Write-TweakLog '--- Setup prompts: turn off "Let''s finish setting up your device" (SCOOBE) ---'
Set-TweakRegistry -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement' -Name 'ScoobeSystemSettingEnabled' -Type DWord -Value 0 -Category $cat -Note 'Suggest ways I can finish setting up my device'
Set-TweakRegistry -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' -Name 'SubscribedContent-310093Enabled' -Type DWord -Value 0 -Category $cat -Note 'Windows welcome experience after updates'

Write-TweakLog 'Related Settings suggestion values (338389 / 338393 / 353694 / 353696) stay on the Spotlight script and are not written again here.' 'INFO'
Write-TweakLog 'If the prompt is already on screen, dismiss it. It should stay away after a sign-out, or the next time Windows would have shown it.' 'INFO'
Write-TweakSummary -Name 'Disable-ScoobePrompts'
