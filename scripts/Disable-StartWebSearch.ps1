#requires -Version 5.1
<#
.SYNOPSIS
  Removes Bing and web results from Start / taskbar search. Local search of apps, settings and files stays on.

.DESCRIPTION
  Does not disable the Windows Search service (WSearch) or indexing, and does not set AllowCloudSearch
  (that would also hide OneDrive / SharePoint cloud files from Search).

  Core (expected to work on Windows 10 2004+ and Windows 11):
    HKCU\Software\Policies\Microsoft\Windows\Explorer  DisableSearchBoxSuggestions = 1
    HKCU\Software\Microsoft\Windows\CurrentVersion\Search  BingSearchEnabled = 0, CortanaConsent = 0

  Best effort (Microsoft documents some of these as Enterprise/Education-scoped):
    HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Search
      DisableWebSearch = 1, ConnectedSearchUseWeb = 0, AllowSearchToUseLocation = 0

  Windows 11 only (skipped when CurrentBuild < 22000):
    HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings
      IsGlobalWebSearchProviderToggleEnabled = 0

  Search highlights (EnableDynamicContentInWSB) are handled by Disable-LockScreenSpotlight.ps1, not here.
  Sign out or restart Explorer to see the change. This script does not restart Explorer.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-StartWebSearch'

$cat = 'StartSearch'
$os = Get-OsSummary
$build = 0
if ($os.CurrentBuild) { $build = [int]$os.CurrentBuild }

Write-TweakLog '--- Start search: no Bing / web results ---'
Set-TweakRegistry -Path 'HKCU:\Software\Policies\Microsoft\Windows\Explorer' -Name 'DisableSearchBoxSuggestions' -Type DWord -Value 1 -Category $cat -Note 'primary switch on Windows 10 2004+ and Windows 11'
Set-TweakRegistry -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name 'DisableWebSearch' -Type DWord -Value 1 -Category $cat -Note 'may be ignored on some editions'
Set-TweakRegistry -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name 'ConnectedSearchUseWeb' -Type DWord -Value 0 -Category $cat -Note 'may be ignored on some editions'
Set-TweakRegistry -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search' -Name 'AllowSearchToUseLocation' -Type DWord -Value 0 -Category $cat -Note 'optional companion; does not turn off local search'
Set-TweakRegistry -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'BingSearchEnabled' -Type DWord -Value 0 -Category $cat
Set-TweakRegistry -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search' -Name 'CortanaConsent' -Type DWord -Value 0 -Category $cat

$wsb = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\SearchSettings'
$wname = 'IsGlobalWebSearchProviderToggleEnabled'
if ($build -gt 0 -and $build -lt 22000) {
    Write-TweakLog "$wsb\$wname is for Windows 11 (build 22000+); skipped on this PC (build $($os.Build))" 'SKIP'
} else {
    Set-TweakRegistry -Path $wsb -Name $wname -Type DWord -Value 0 -Category $cat -Note 'Windows 11 Settings toggle'
}

Write-TweakLog 'Search highlights stay on the Spotlight script (EnableDynamicContentInWSB). AllowCloudSearch is not set, so OneDrive/SharePoint cloud files can still appear in Search.' 'INFO'
Write-TweakLog 'Sign out or restart Explorer to see the change in Start search. Local search of apps, settings and files is not turned off.' 'INFO'
Write-TweakSummary -Name 'Disable-StartWebSearch'
