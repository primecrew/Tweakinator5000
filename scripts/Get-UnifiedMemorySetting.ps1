#requires -Version 5.1
<#
.SYNOPSIS
  Read-only detection of the hidden "Memory for graphics and AI acceleration" feature (IntelligentCarveout).
  Reports whether this Windows build ships the unified-memory Settings handler. Changes nothing.
#>
[CmdletBinding()]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Get-UnifiedMemorySetting'

Write-TweakLog '--- Memory for graphics and AI acceleration (IntelligentCarveout): detection only. ---'
$found = $null
foreach ($d in 'System32', 'SysWOW64') {
    $p = Join-Path $env:SystemRoot "$d\SettingsHandlers_UnifiedMemory.dll"
    if (-not $found -and (Test-Path -LiteralPath $p)) { $found = $p }
}
if ($found) { Write-TweakLog "$found is present: this Windows build ships the unified-memory Settings handler." 'INFO' }
else { Write-TweakLog 'SettingsHandlers_UnifiedMemory.dll is not present.' 'INFO' }
Write-TweakLog 'Microsoft has not documented where the "Memory for graphics and AI acceleration" setting is stored, so its current value is not read and nothing is changed. Detection only.' 'INFO'

Write-TweakSummary -Name 'Get-UnifiedMemorySetting'
