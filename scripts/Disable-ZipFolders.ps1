#requires -Version 5.1
<#
.SYNOPSIS
  Don't open .zip files as folders in Explorer (per-user override).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Disable-ZipFolders'

$cat = 'ZipFolders'
Write-TweakLog '--- Don''t open .zip files as folders in Explorer (per-user override). ---'

# Per-user override only. Do not delete HKLM CompressedFolder CLSID {E88DCCE0-B7B3-11d1-A9F0-00AA0060FA31}.
$k = 'HKCU:\Software\Classes\CompressedFolder\CLSID'
if (-not (Test-Path -LiteralPath $k)) { New-Item -Path $k -Force | Out-Null }
New-ItemProperty -LiteralPath $k -Name '(default)' -PropertyType String -Value '' -Force | Out-Null
Write-TweakLog "[SET] $k\(default) -> empty (per-user; system zip support is not deleted)" 'SET'
Write-TweakLog 'Install 7-Zip, NanaZip, PeaZip, WinRAR, or Bandizip if you still need to open .zip files.' 'INFO'


Write-TweakSummary -Name 'Disable-ZipFolders'
