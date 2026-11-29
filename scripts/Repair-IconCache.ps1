#requires -Version 5.1
<#
.SYNOPSIS
  Rebuilds the Windows icon cache for the signed-in account (Start menu / shortcut icons).
.DESCRIPTION
  When to use: a pinned Start tile disappears (blank or missing) after you click it,
  but the app still launches from search. This is usually a ghost pin plus an icon
  cache glitch.

  This is a one-shot repair, not a tweak. There is no Verify or Revert, and it is
  not part of Apply-All-Tweaks.ps1.

  What it does:
  1. Stops explorer.exe.
  2. Deletes only iconcache* files in %LOCALAPPDATA%\Microsoft\Windows\Explorer
     (the signed-in account's folder when this script can resolve it).
     thumbcache* and every other folder are left alone.
  3. Starts explorer.exe again, even if some files could not be deleted.

  Files that are still in use are skipped and counted; they are not treated as a
  hard failure. Explorer is always restarted.

  Ghost-pin workaround if the tile is still missing afterwards:
    search the app -> right-click -> Unpin from Start (even if the tile is gone)
    -> Pin to Start again.

  Verification (after the script finishes):
    Get-ChildItem $env:LOCALAPPDATA\Microsoft\Windows\Explorer\iconcache*
      New files with fresh timestamps mean the cache was recreated.
    Get-Process explorer
      Explorer should be running.
    Open Start and check the tile. If it is still missing, use the ghost-pin
    workaround above.

  Run this as the signed-in account. Do not elevate with a different
  administrator account, or the wrong profile's cache would be used (the script
  tries to follow the interactive user, and warns if it cannot).
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param()

. (Join-Path $PSScriptRoot 'TweakCommon.ps1')
Initialize-TweakLog -Name 'Repair-IconCache'

function Get-InteractiveLocalAppData {
    $local = $env:LOCALAPPDATA
    $sess = $null
    try { $sess = (Get-CimInstance -ClassName Win32_ComputerSystem -ErrorAction Stop).UserName } catch { $sess = $null }
    if (-not $sess) { return @{ Path = $local; Warning = $null } }
    $procUser = if ($env:USERDOMAIN) { "$env:USERDOMAIN\$env:USERNAME" } else { $env:USERNAME }
    $norm = { param($s) if (-not $s) { return '' }; $p = $s.Split('\'); ($p[-1]).ToLowerInvariant() }
    if ((& $norm $sess) -eq (& $norm $procUser)) {
        return @{ Path = $local; Warning = $null }
    }
    $short = ($sess.Split('\')[-1])
    $img = $null
    try {
        $acct = New-Object System.Security.Principal.NTAccount($sess)
        $sid = $acct.Translate([System.Security.Principal.SecurityIdentifier]).Value
        $key = "HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList\$sid"
        $img = (Get-ItemProperty -LiteralPath $key -ErrorAction Stop).ProfileImagePath
    } catch { $img = $null }
    if (-not $img) {
        $base = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList'
        Get-ChildItem -LiteralPath $base -ErrorAction SilentlyContinue | ForEach-Object {
            if ($_.PSChildName -notlike 'S-1-5-21-*') { return }
            try {
                $p = (Get-ItemProperty -LiteralPath $_.PSPath -ErrorAction Stop).ProfileImagePath
                if ($p -and ((Split-Path $p -Leaf) -ieq $short)) { $img = $p }
            } catch { }
        }
    }
    if ($img) {
        $resolved = [Environment]::ExpandEnvironmentVariables($img)
        $cand = Join-Path $resolved 'AppData\Local'
        if (Test-Path -LiteralPath $cand) {
            return @{ Path = $cand; Warning = "This process is $procUser, but $sess is signed in. Using ${cand}." }
        }
    }
    return @{
        Path = $local
        Warning = "This process is $procUser, but $sess is signed in, and the signed-in profile could not be resolved. Using this process's Local AppData ($local). Re-run the script while signed in as $sess."
    }
}

$target = Get-InteractiveLocalAppData
$dir = Join-Path $target.Path 'Microsoft\Windows\Explorer'
Write-TweakLog "Icon cache folder: $dir" 'INFO'
if ($target.Warning) { Write-TweakLog $target.Warning 'WARN' }

$deleted = 0
$skipped = 0
if ($PSCmdlet.ShouldProcess('explorer.exe', 'Stop then restart after deleting iconcache*')) {
    Write-TweakLog 'Stopping explorer.exe' 'INFO'
    Get-Process -Name explorer -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 400

    if (Test-Path -LiteralPath $dir) {
        Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | Where-Object {
            -not $_.PSIsContainer -and $_.Name.StartsWith('iconcache', [StringComparison]::OrdinalIgnoreCase)
        } | ForEach-Object {
            $name = $_.Name
            try {
                Remove-Item -LiteralPath $_.FullName -Force -ErrorAction Stop
                Write-TweakLog "$name : present -> deleted" 'SET'
                $deleted++
            } catch {
                Write-TweakLog "$name : in use or could not be deleted ($($_.Exception.Message)); left in place" 'SKIP'
                $skipped++
            }
        }
    } else {
        Write-TweakLog "Folder not found: $dir (Explorer will still be started)" 'WARN'
    }

    Write-TweakLog 'Starting explorer.exe' 'INFO'
    try {
        Start-Process -FilePath "$env:SystemRoot\explorer.exe" -ErrorAction Stop | Out-Null
        Write-TweakLog 'Explorer : running -> restarted' 'SET'
    } catch {
        try {
            Start-Process -FilePath 'explorer.exe' -ErrorAction Stop | Out-Null
            Write-TweakLog 'Explorer : running -> restarted' 'SET'
        } catch {
            Write-TweakLog "could not start Explorer again ($($_.Exception.Message)). Start it from Task Manager, or sign out." 'ERROR'
        }
    }
} else {
    Write-TweakLog "Would stop explorer.exe, delete iconcache* in $dir, then start explorer.exe" 'WHATIF'
}

Write-TweakLog "Deleted $deleted iconcache file(s); skipped $skipped (in use or not removable)." 'INFO'
Write-Host ''
Write-Host 'Verification:' -ForegroundColor Cyan
Write-Host "  Get-ChildItem `"$dir\iconcache*`""
Write-Host '    New files with fresh timestamps mean the cache was recreated.'
Write-Host '  Get-Process explorer'
Write-Host '    Explorer should be running.'
Write-Host '  Open Start and check the tile.'
Write-Host '  If the tile is still missing: search the app, right-click, Unpin from Start'
Write-Host '  (even if the tile is gone), then Pin to Start again.'
if (Test-Path -LiteralPath $dir) {
    Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue | Where-Object {
        $_.Name.StartsWith('iconcache', [StringComparison]::OrdinalIgnoreCase)
    } | ForEach-Object { Write-Host ("  {0}  {1}" -f $_.LastWriteTime.ToString('yyyy-MM-dd HH:mm:ss'), $_.Name) }
}
$proc = Get-Process -Name explorer -ErrorAction SilentlyContinue
if ($proc) { Write-Host ("  explorer is running (PID {0})" -f ($proc.Id -join ', ')) } else { Write-Host '  explorer is not running' -ForegroundColor Yellow }

Write-TweakSummary -Name 'Repair-IconCache'
