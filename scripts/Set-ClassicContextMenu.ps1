#requires -Version 5.1
<#
.SYNOPSIS
  Show the classic right-click menu (unofficial; may break).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Set-ClassicContextMenu'

$cat = 'ClassicMenu'
Write-TweakLog '--- Show the classic right-click menu (unofficial; may break). ---'

# Not in the manifest: two per-user InprocServer32 keys with an empty default. Revert deletes keys this script created (recorded in state.json).
foreach ($k in @(
  'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32',
  'HKCU:\Software\Classes\CLSID\{51668040-5e31-4023-bbe3-149163bd80f1}\InprocServer32'
)) {
  if (-not (Test-Path -LiteralPath $k)) { New-Item -Path $k -Force | Out-Null }
  New-ItemProperty -LiteralPath $k -Name '(default)' -PropertyType String -Value '' -Force | Out-Null
  Write-TweakLog "[SET] $k\(default) -> empty (classic menu workaround)" 'SET'
}
Write-TweakLog 'Restart Explorer to see the classic menu. This may break after a Windows update.' 'INFO'


Write-TweakSummary -Name 'Set-ClassicContextMenu'
