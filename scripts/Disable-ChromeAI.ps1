#requires -Version 5.1
<#
.SYNOPSIS
  Turn off AI in Google Chrome with Chrome's own policies (HKLM\SOFTWARE\Policies\Google\Chrome). Opt-in.
  Windows 10 and 11, only when Google Chrome is installed. Revert: Revert-Tweaks.ps1 -ChromeAI.
.DESCRIPTION
  Writes 18 REG_DWORD policies. The off value differs per policy: 1 for AIModeSettings, GeminiSettings,
  GeminiActOnWebSettings, GeminiSparkSettings, GeminiChromeFileUploadSettings, SearchContentSharingSettings,
  SmartTabSharingSettings, ThirdPartyAiChatSettings, ChromeSuggestionsSettings and GenAILocalFoundationalModelSettings;
  2 for HelpMeWriteSettings, CreateThemesSettings, DevToolsGenAiSettings, AutofillGenAiSettings,
  AutomatedPasswordChangeSettings, VoiceTypingSettings and TryOnYouSettings; 0 for BuiltInAIAPIsEnabled.
  Originals are saved in C:\ProgramData\Win10Tweaks\state.json (shared with the app).
  Chrome shows "Managed by your organization" while these policies are set; Revert removes that.
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-ChromeAI'

$cat = 'ChromeAI'
Write-TweakLog '--- Turn off AI in Google Chrome (Chrome policies). ---'

function Test-ChromeInstalled {
    foreach ($d in @($env:ProgramFiles, ${env:ProgramFiles(x86)}, $env:ProgramW6432, $env:LOCALAPPDATA)) {
        if ($d -and (Test-Path -LiteralPath (Join-Path $d 'Google\Chrome\Application\chrome.exe'))) { return $true }
    }
    foreach ($k in 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe', 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe') {
        if (Test-Path -LiteralPath $k) { return $true }
    }
    foreach ($k in 'HKLM:\SOFTWARE\Clients\StartMenuInternet', 'HKLM:\SOFTWARE\WOW6432Node\Clients\StartMenuInternet', 'HKCU:\Software\Clients\StartMenuInternet') {
        if (-not (Test-Path -LiteralPath $k)) { continue }
        foreach ($n in (Get-ChildItem -LiteralPath $k -ErrorAction SilentlyContinue)) {
            $disp = [string]$n.GetValue('')
            $s = "$disp $($n.PSChildName)".ToLowerInvariant()
            if ($s.Contains('google chrome') -and -not ($s.Contains('beta') -or $s.Contains('dev') -or $s.Contains('canary') -or $s.Contains('sxs'))) { return $true }
        }
    }
    return $false
}

$recorded = @((Get-TweakState).Keys | Where-Object { $_ -like 'REG|HKLM:\SOFTWARE\Policies\Google\Chrome|*' }).Count -gt 0
if (-not (Test-ChromeInstalled) -and -not $recorded) {
    Write-TweakLog 'Google Chrome is not installed on this PC - skipped' 'SKIP'
} else {
    Get-TweakManifest | Where-Object { $_.Category -eq $cat } | ForEach-Object {
        Set-TweakRegistry -Path $_.Path -Name $_.Name -Type $_.Type -Value $_.Value -Category $cat
    }
    Write-TweakLog 'Chrome shows "Managed by your organization" in its menu while these policies are set; Revert removes that. Restart Chrome if it is open.' 'INFO'
    Write-TweakLog 'The downloaded on-device AI model is deleted. Websites that use Chrome''s built-in AI APIs will get errors. Visiting gemini.google.com is not blocked.' 'INFO'
    Write-TweakLog 'Check the result in Chrome at chrome://policy.' 'INFO'
}

Write-TweakSummary -Name 'Disable-ChromeAI'
