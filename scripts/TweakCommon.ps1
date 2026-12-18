#requires -Version 5.1
<#
  TweakCommon.ps1 - shared helpers for the Win10 tweak kit.
  Dot-sourced by every script. PowerShell 5.1 compatible.
  - Self-elevation
  - Logging (console + C:\ProgramData\Win10Tweaks\Logs\*.log)
  - Registry / service / scheduled-task setters that record the ORIGINAL value
    the first time they touch something (C:\ProgramData\Win10Tweaks\state.json),
    so Revert-Tweaks.ps1 can put it back.
  All setters honour -WhatIf through SupportsShouldProcess.
#>

$script:TweakRoot  = Join-Path $env:ProgramData 'Win10Tweaks'
$script:StateFile  = Join-Path $script:TweakRoot 'state.json'
$script:LogDir     = Join-Path $script:TweakRoot 'Logs'
$script:TempAllowFile = Join-Path $script:TweakRoot 'tempallow.json'
$script:DeadWsus      = 'http://127.0.0.1:8530'          # local, non-routable "intranet update server"
$script:LockServices  = @('WaaSMedicSvc', 'wuauserv')     # service KEYS we take over (never binaries)
$script:LockDenyAce   = '(D;;0x2;;;SY)'                   # deny SYSTEM Set Value; Windows may render this as (D;;DC;;;SY)
$script:StockServiceSddl = 'O:SYG:SYD:P(A;;KA;;;SY)(A;;KA;;;BA)(A;;KR;;;BU)'
$script:AdminFullAce  = '(A;;KA;;;BA)'
$script:FwPrefix      = 'Win10Tweaks-NoWU-'
$script:FwServices    = @('wuauserv', 'UsoSvc', 'WaaSMedicSvc', 'uhssvc')
$script:TempLiftReg   = @('DoNotConnectToWindowsUpdateInternetLocations', 'DisableWindowsUpdateAccess', 'WUServer', 'WUStatusServer', 'UseWUServer')
$script:TempLiftSvc   = @('wuauserv', 'UsoSvc')
$script:RestoreTaskPath = '\Win10Tweaks\'
$script:RestoreTaskName = 'Win10Tweaks-RestoreWUKill'
if (-not (Get-Variable -Name TweakErrors -Scope Script -ErrorAction SilentlyContinue)) { $script:TweakErrors = 0 }
if (-not (Get-Variable -Name LogFile -Scope Script -ErrorAction SilentlyContinue)) { $script:LogFile = $null }

function Test-IsAdmin {
    $id = [Security.Principal.WindowsIdentity]::GetCurrent()
    return ([Security.Principal.WindowsPrincipal]$id).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Invoke-SelfElevate {
    <# Returns $true if it relaunched elevated (caller should exit). Forwards present switches and string params. #>
    param([Parameter(Mandatory)][string]$ScriptPath, [System.Collections.IDictionary]$BoundParameters = @{})
    if (Test-IsAdmin) { return $false }
    Write-Host 'Not elevated - relaunching as Administrator (UAC prompt)...' -ForegroundColor Yellow
    $argList = @('-NoProfile', '-NoExit', '-ExecutionPolicy', 'Bypass', '-File', ('"{0}"' -f $ScriptPath))
    foreach ($k in @($BoundParameters.Keys)) {
        $v = $BoundParameters[$k]
        if ($v -is [System.Management.Automation.SwitchParameter]) {
            if ($v.IsPresent) { $argList += "-$k" }
        } elseif ($v -is [bool]) {
            if ($v) { $argList += "-$k" }
        } else {
            $argList += "-$k"; $argList += ('"{0}"' -f $v)
        }
    }
    try {
        Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList ($argList -join ' ') -ErrorAction Stop | Out-Null
    } catch {
        Write-Host "Elevation was cancelled or failed: $($_.Exception.Message)" -ForegroundColor Red
    }
    return $true
}

function Initialize-TweakLog {
    param([Parameter(Mandatory)][string]$Name)
    foreach ($d in @($script:TweakRoot, $script:LogDir)) {
        if (-not (Test-Path -LiteralPath $d)) { New-Item -ItemType Directory -Path $d -Force -WhatIf:$false -Confirm:$false | Out-Null }
    }
    if ($env:WIN10TWEAKS_LOG) { $script:LogFile = $env:WIN10TWEAKS_LOG }
    else { $script:LogFile = Join-Path $script:LogDir ('{0}-{1:yyyyMMdd-HHmmss}.log' -f $Name, (Get-Date)) }
    Write-TweakLog "=== $Name started (user=$env:USERNAME, computer=$env:COMPUTERNAME, WhatIf=$WhatIfPreference) ===" 'INFO'
}

function Write-TweakLog {
    param([string]$Message, [ValidateSet('INFO','SET','SKIP','WARN','ERROR','WHATIF','OK','PASS','FAIL')][string]$Level = 'INFO')
    $line = '{0:yyyy-MM-dd HH:mm:ss} [{1}] {2}' -f (Get-Date), $Level, $Message
    $color = switch ($Level) {
        'SET' { 'Green' } 'OK' { 'Green' } 'PASS' { 'Green' } 'SKIP' { 'DarkGray' }
        'WARN' { 'Yellow' } 'WHATIF' { 'Cyan' } 'ERROR' { 'Red' } 'FAIL' { 'Red' } default { 'Gray' }
    }
    Write-Host $line -ForegroundColor $color
    if ($Level -eq 'ERROR') { $script:TweakErrors++ }
    if ($script:LogFile) {
        try { Add-Content -LiteralPath $script:LogFile -Value $line -WhatIf:$false -Confirm:$false -ErrorAction Stop } catch { }
    }
}

# ---------------- state (original values) ----------------
function Get-TweakState {
    $h = @{}
    if (Test-Path -LiteralPath $script:StateFile) {
        try {
            $o = Get-Content -LiteralPath $script:StateFile -Raw | ConvertFrom-Json
            foreach ($p in $o.PSObject.Properties) { $h[$p.Name] = $p.Value }
        } catch { Write-TweakLog "Could not read state file $($script:StateFile): $($_.Exception.Message)" 'WARN' }
    }
    return $h
}

function Save-TweakOriginal {
    <# Records the original value only the FIRST time an item is touched (re-runs never overwrite it). #>
    param([Parameter(Mandatory)][string]$Id, [Parameter(Mandatory)][hashtable]$Data)
    if ($WhatIfPreference) { return }
    $state = Get-TweakState
    if ($state.ContainsKey($Id)) { return }
    $Data['RecordedAt'] = (Get-Date).ToString('s')
    $state[$Id] = [pscustomobject]$Data
    if (-not (Test-Path -LiteralPath $script:TweakRoot)) { New-Item -ItemType Directory -Path $script:TweakRoot -Force | Out-Null }
    ($state | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $script:StateFile -Encoding UTF8 -WhatIf:$false -Confirm:$false
}

function Remove-TweakStateEntry {
    param([Parameter(Mandatory)][string]$Id)
    if ($WhatIfPreference) { return }
    $state = Get-TweakState
    if ($state.ContainsKey($Id)) {
        $state.Remove($Id)
        ($state | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $script:StateFile -Encoding UTF8 -WhatIf:$false -Confirm:$false
    }
}

# ---------------- registry ----------------
function Get-RegValueInfo {
    param([Parameter(Mandatory)][string]$Path, [Parameter(Mandatory)][string]$Name)
    $none = [pscustomobject]@{ Existed = $false; Kind = $null; Value = $null }
    if (-not (Test-Path -LiteralPath $Path)) { return $none }
    $key = Get-Item -LiteralPath $Path -ErrorAction SilentlyContinue
    if (-not $key) { return $none }
    if (-not ($key.GetValueNames() -contains $Name)) { return $none }
    $kind = $key.GetValueKind($Name).ToString()
    $val  = $key.GetValue($Name, $null, 'DoNotExpandEnvironmentNames')
    return [pscustomobject]@{ Existed = $true; Kind = $kind; Value = $val }
}

function Format-RegInfo {
    param($Info)
    if (-not $Info.Existed) { return '<absent>' }
    return ('{0} ({1})' -f $Info.Value, $Info.Kind)
}

function Set-TweakRegistry {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param(
        [Parameter(Mandatory)][string]$Path,
        [Parameter(Mandatory)][string]$Name,
        [Parameter(Mandatory)][ValidateSet('DWord','String','QWord','ExpandString')][string]$Type,
        [Parameter(Mandatory)]$Value,
        [string]$Category = 'General',
        [string]$Note = ''
    )
    $cur = Get-RegValueInfo -Path $Path -Name $Name
    $old = Format-RegInfo $cur
    $target = "$Path\$Name"
    if ($cur.Existed -and $cur.Kind -eq $Type -and ("$($cur.Value)" -eq "$Value")) {
        Write-TweakLog "$target already = $Value ($Type)" 'SKIP'; return
    }
    if ($PSCmdlet.ShouldProcess($target, "Set $Type = $Value (was $old)")) {
        try {
            Save-TweakOriginal -Id "REG|$Path|$Name" -Data @{ Category = $Category; Kind = 'Registry'; Path = $Path; Name = $Name; Existed = $cur.Existed; ValueKind = $cur.Kind; Value = $cur.Value }
            if (-not (Test-Path -LiteralPath $Path)) { New-Item -Path $Path -Force -ErrorAction Stop | Out-Null }
            New-ItemProperty -LiteralPath $Path -Name $Name -PropertyType $Type -Value $Value -Force -ErrorAction Stop | Out-Null
            $msg = "$target : $old -> $Value ($Type)"; if ($Note) { $msg += "  [$Note]" }
            Write-TweakLog $msg 'SET'
        } catch {
            Write-TweakLog "$target : failed to set ($($_.Exception.Message))" 'ERROR'
        }
    } else {
        Write-TweakLog "$target : $old -> $Value ($Type)" 'WHATIF'
    }
}

function New-TweakRegistryKey {
    <# Creates an (empty) key, e.g. AppxAllUserStore\Deprovisioned\<PFN>. #>
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory)][string]$Path, [string]$Category = 'General')
    if (Test-Path -LiteralPath $Path) { Write-TweakLog "$Path already exists" 'SKIP'; return }
    if ($PSCmdlet.ShouldProcess($Path, 'Create registry key')) {
        try {
            Save-TweakOriginal -Id "KEY|$Path" -Data @{ Category = $Category; Kind = 'RegistryKey'; Path = $Path; Existed = $false }
            New-Item -Path $Path -Force -ErrorAction Stop | Out-Null
            Write-TweakLog "$Path : <absent> -> key created" 'SET'
        } catch { Write-TweakLog "$Path : failed to create ($($_.Exception.Message))" 'ERROR' }
    } else { Write-TweakLog "$Path : <absent> -> key created" 'WHATIF' }
}

function Restore-TweakRegistryEntry {
    <# Restores a value from a state entry; deletes it if it did not exist originally. #>
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory)]$Entry, [Parameter(Mandatory)][string]$Id)
    $target = "$($Entry.Path)\$($Entry.Name)"
    $cur = Format-RegInfo (Get-RegValueInfo -Path $Entry.Path -Name $Entry.Name)
    if ($Entry.Existed) {
        $kind = $Entry.ValueKind; if ($kind -eq 'MultiString') { $kind = 'MultiString' }
        $val = $Entry.Value
        # A DWord above 0x7FFFFFFF (the Rust app records e.g. 4278190080 for 0xFF000000) must go in as the signed 32-bit pattern.
        if ($kind -eq 'DWord' -and [int64]$val -gt 2147483647) { $val = [int]([int64]$val - 4294967296) }
        if ($PSCmdlet.ShouldProcess($target, "Restore original $($Entry.Value) ($kind)")) {
            try {
                if (-not (Test-Path -LiteralPath $Entry.Path)) { New-Item -Path $Entry.Path -Force | Out-Null }
                New-ItemProperty -LiteralPath $Entry.Path -Name $Entry.Name -PropertyType $kind -Value $val -Force -ErrorAction Stop | Out-Null
                Write-TweakLog "$target : $cur -> $($Entry.Value) ($kind) [original restored]" 'SET'
                Remove-TweakStateEntry -Id $Id
            } catch { Write-TweakLog "$target : restore failed ($($_.Exception.Message))" 'ERROR' }
        } else { Write-TweakLog "$target : $cur -> $($Entry.Value) ($kind)" 'WHATIF' }
    } else {
        Remove-TweakRegistryValue -Path $Entry.Path -Name $Entry.Name
        if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $Id }
    }
}

function Remove-TweakRegistryValue {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory)][string]$Path, [Parameter(Mandatory)][string]$Name)
    $info = Get-RegValueInfo -Path $Path -Name $Name
    $target = "$Path\$Name"
    if (-not $info.Existed) { Write-TweakLog "$target already absent" 'SKIP'; return }
    if ($PSCmdlet.ShouldProcess($target, 'Delete value')) {
        try {
            Remove-ItemProperty -LiteralPath $Path -Name $Name -Force -ErrorAction Stop
            Write-TweakLog "$target : $(Format-RegInfo $info) -> <absent>" 'SET'
        } catch { Write-TweakLog "$target : delete failed ($($_.Exception.Message))" 'ERROR' }
    } else { Write-TweakLog "$target : $(Format-RegInfo $info) -> <absent>" 'WHATIF' }
}

# ---------------- solid black taskbar: AccentPalette (REG_BINARY) ----------------
# AccentPalette is 8 x RGBA (32 bytes). Entries 4, 5 and 6 (bytes 16..27) are the Start / taskbar shades.
# Only those three are changed (RGB -> 0, alpha kept); the original 32 bytes are saved as hex under BIN|<path>|<name>.
$script:AccentKey      = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Accent'
$script:AccentPalette  = 'AccentPalette'
$script:PaletteFallback = [byte[]](0xb0,0xb2,0xb4,0xff, 0xcc,0xce,0xd0,0xff, 0x00,0x00,0x00,0xff, 0x90,0x92,0x94,0xff, 0x00,0x00,0x00,0xff, 0x00,0x00,0x00,0xff, 0x00,0x00,0x00,0xff, 0x00,0x00,0x00,0xff)

function ConvertTo-TweakHex {
    param([byte[]]$Bytes)
    (($Bytes | ForEach-Object { $_.ToString('x2') }) -join '')
}

function ConvertFrom-TweakHex {
    param([string]$Hex)
    if (-not $Hex -or ($Hex.Length % 2) -ne 0) { return $null }
    $b = New-Object 'byte[]' ($Hex.Length / 2)
    for ($i = 0; $i -lt $b.Length; $i++) { $b[$i] = [Convert]::ToByte($Hex.Substring(2 * $i, 2), 16) }
    return ,$b
}

function Get-TweakBlackPalette {
    param([byte[]]$Original)
    $p = [byte[]]$script:PaletteFallback.Clone()
    if ($Original -and $Original.Length -eq 32) { $p = [byte[]]$Original.Clone() }
    foreach ($e in 4..6) { foreach ($i in 0..2) { $p[$e * 4 + $i] = 0 } }
    return ,$p
}

function Test-TweakPaletteBlack {
    param($Bytes)
    if (-not $Bytes -or $Bytes.Length -ne 32) { return $false }
    foreach ($e in 4..6) { foreach ($i in 0..2) { if ($Bytes[$e * 4 + $i] -ne 0) { return $false } } }
    return $true
}

function Set-TweakBlackPalette {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([string]$Category = 'BlackTaskbar')
    $name = $script:AccentPalette; $target = "$($script:AccentKey)\$name"
    $cur = Get-RegValueInfo -Path $script:AccentKey -Name $name
    if ($cur.Existed -and $cur.Kind -ne 'Binary') { Write-TweakLog "$target is not a binary value; left alone" 'WARN'; return }
    $orig = $null; if ($cur.Existed) { $orig = [byte[]]$cur.Value }
    if (Test-TweakPaletteBlack $orig) { Write-TweakLog "$target already black for the taskbar and Start" 'SKIP'; return }
    $new = Get-TweakBlackPalette -Original $orig
    if ($PSCmdlet.ShouldProcess($target, 'Set taskbar and Start shades (entries 4-6) to black; other colors kept')) {
        try {
            $hex = $null; if ($orig) { $hex = ConvertTo-TweakHex $orig }
            Save-TweakOriginal -Id "BIN|$($script:AccentKey)|$name" -Data @{ Category = $Category; Kind = 'RegistryBinary'; Path = $script:AccentKey; Name = $name; Existed = $cur.Existed; Hex = $hex }
            if (-not (Test-Path -LiteralPath $script:AccentKey)) { New-Item -Path $script:AccentKey -Force -ErrorAction Stop | Out-Null }
            New-ItemProperty -LiteralPath $script:AccentKey -Name $name -PropertyType Binary -Value $new -Force -ErrorAction Stop | Out-Null
            Write-TweakLog "$target : $(if ($cur.Existed) { '32 bytes' } else { '<absent>' }) -> taskbar and Start shades black (entries 4-6; other colors kept)" 'SET'
        } catch { Write-TweakLog "$target : failed to set ($($_.Exception.Message))" 'ERROR' }
    } else { Write-TweakLog "$target : -> taskbar and Start shades black" 'WHATIF' }
}

function Restore-TweakBlackPalette {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param()
    $name = $script:AccentPalette; $target = "$($script:AccentKey)\$name"; $id = "BIN|$($script:AccentKey)|$name"
    $state = Get-TweakState
    if (-not $state.ContainsKey($id)) { Write-TweakLog "$target not changed by this kit (no recorded original); left alone" 'SKIP'; return }
    $e = $state[$id]
    if ($e.Existed) {
        $bytes = ConvertFrom-TweakHex ([string]$e.Hex)
        if (-not $bytes) { Write-TweakLog "$target : saved original is unreadable; left alone" 'WARN'; return }
        if ($PSCmdlet.ShouldProcess($target, "Restore original $($bytes.Length) bytes")) {
            try {
                New-ItemProperty -LiteralPath $script:AccentKey -Name $name -PropertyType Binary -Value ([byte[]]$bytes) -Force -ErrorAction Stop | Out-Null
                Write-TweakLog "$target : restored original $($bytes.Length) bytes [original restored]" 'SET'
                Remove-TweakStateEntry -Id $id
            } catch { Write-TweakLog "$target : restore failed ($($_.Exception.Message))" 'ERROR' }
        } else { Write-TweakLog "$target : restore original $($bytes.Length) bytes" 'WHATIF' }
    } else {
        Remove-TweakRegistryValue -Path $script:AccentKey -Name $name
        if (-not $WhatIfPreference) { Remove-TweakStateEntry -Id $id }
    }
}

# ---------------- services ----------------
function Get-ServiceStartInfo {
    param([Parameter(Mandatory)][string]$Name)
    $p = "HKLM:\SYSTEM\CurrentControlSet\Services\$Name"
    if (-not (Test-Path -LiteralPath $p)) { return $null }
    $i = Get-ItemProperty -LiteralPath $p -ErrorAction SilentlyContinue
    $delayed = $null
    if ($i.PSObject.Properties.Name -contains 'DelayedAutostart') { $delayed = $i.DelayedAutostart }
    return [pscustomobject]@{ Start = $i.Start; DelayedAutostart = $delayed; RegPath = $p }
}

function Set-TweakServiceStart {
    <# Start: 2=Automatic 3=Manual 4=Disabled. Tries SCM (Set-Service) first, then the service's registry Start value. #>
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory)][string]$Name, [Parameter(Mandatory)][ValidateSet(2,3,4)][int]$Start,
          [string]$Category = 'General', [switch]$StopNow, [Nullable[int]]$DelayedAutostart = $null, [switch]$Force)
    $info = Get-ServiceStartInfo -Name $Name
    if (-not $info) { Write-TweakLog "Service $Name not present - skipped" 'SKIP'; return }
    if ($Force -and $Start -eq 4 -and ($script:LockServices -contains $Name) -and -not $WhatIfPreference) { Lock-TweakServiceKey -Name $Name -DenySystem | Out-Null }
    $names = @{ 2 = 'Automatic'; 3 = 'Manual'; 4 = 'Disabled' }
    $target = "Service $Name (Start)"
    if ($info.Start -eq $Start) {
        Write-TweakLog "$target already = $Start ($($names[$Start]))" 'SKIP'
    } elseif ($PSCmdlet.ShouldProcess($target, "Set Start = $Start ($($names[$Start])) (was $($info.Start))")) {
        Save-TweakOriginal -Id "SVC|$Name" -Data @{ Category = $Category; Kind = 'Service'; Name = $Name; Start = $info.Start; DelayedAutostart = $info.DelayedAutostart }
        $done = $false
        try {
            Set-Service -Name $Name -StartupType $names[$Start] -ErrorAction Stop
            $done = $true
            Write-TweakLog "$target : $($info.Start) -> $Start ($($names[$Start])) via SCM" 'SET'
        } catch {
            try {
                Set-ItemProperty -LiteralPath $info.RegPath -Name Start -Value $Start -Type DWord -ErrorAction Stop
                $done = $true
                Write-TweakLog "$target : $($info.Start) -> $Start ($($names[$Start])) via registry (SCM refused; effective after reboot)" 'SET'
            } catch {
                $err = $_.Exception.Message
                if ($Force -and (Lock-TweakServiceKey -Name $Name)) {
                    try {
                        Set-ItemProperty -LiteralPath $info.RegPath -Name Start -Value $Start -Type DWord -ErrorAction Stop
                        $done = $true
                        Write-TweakLog "$target : $($info.Start) -> $Start ($($names[$Start])) via registry after taking the service KEY (effective after reboot)" 'SET'
                    } catch { Write-TweakLog "$target : could not force ($($_.Exception.Message))" 'ERROR' }
                } elseif ($Force) {
                    Write-TweakLog "$target : could not force ($err)" 'ERROR'
                } else {
                    Write-TweakLog "$target : Windows refused the change (protected service: $err)." 'WARN'
                }
            }
        }
        if ($done -and $null -ne $DelayedAutostart) {
            try { Set-ItemProperty -LiteralPath $info.RegPath -Name DelayedAutostart -Value ([int]$DelayedAutostart) -Type DWord -ErrorAction Stop } catch { }
        }
    } else {
        Write-TweakLog "$target : $($info.Start) -> $Start ($($names[$Start]))" 'WHATIF'
    }
    if ($StopNow) {
        $svc = Get-Service -Name $Name -ErrorAction SilentlyContinue
        if ($svc -and $svc.Status -ne 'Stopped') {
            if ($PSCmdlet.ShouldProcess("Service $Name", 'Stop')) {
                try { Stop-Service -Name $Name -Force -ErrorAction Stop; Write-TweakLog "Service $Name : $($svc.Status) -> Stopped" 'SET' }
                catch { Write-TweakLog "Service $Name : could not stop now ($($_.Exception.Message)); it will stay down after reboot if Start=4 stuck" 'WARN' }
            } else { Write-TweakLog "Service $Name : $($svc.Status) -> Stopped" 'WHATIF' }
        }
    }
}

# ---------------- scheduled tasks ----------------
function Disable-TweakTask {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory)][string]$TaskPath, [Parameter(Mandatory)][string]$TaskName, [string]$Category = 'General', [switch]$Force)
    $t = Get-ScheduledTask -TaskPath $TaskPath -TaskName $TaskName -ErrorAction SilentlyContinue
    $target = "Task $TaskPath$TaskName"
    if (-not $t) { Write-TweakLog "$target not present - skipped" 'SKIP'; return }
    if ($t.State -eq 'Disabled') { Write-TweakLog "$target already Disabled" 'SKIP'; return }
    if ($PSCmdlet.ShouldProcess($target, "Disable (was $($t.State))")) {
        try {
            Disable-ScheduledTask -TaskPath $TaskPath -TaskName $TaskName -ErrorAction Stop | Out-Null
            Save-TweakOriginal -Id "TASK|$TaskPath$TaskName" -Data @{ Category = $Category; Kind = 'Task'; TaskPath = $TaskPath; TaskName = $TaskName; State = "$($t.State)" }
            Write-TweakLog "$target : $($t.State) -> Disabled" 'SET'
        } catch {
            $why = $_.Exception.Message
            if (-not $Force) { Write-TweakLog "$target : Windows refused (protected task: $why). Left as-is." 'WARN'; return }
            # Admins are denied on protected tasks, SYSTEM is not: run schtasks once as SYSTEM via a throw-away task. No ACL/file changes.
            Invoke-TweakAsSystem -Execute 'schtasks.exe' -Argument ('/Change /TN "{0}{1}" /DISABLE' -f $TaskPath, $TaskName) | Out-Null
            $now = (Get-ScheduledTask -TaskPath $TaskPath -TaskName $TaskName -ErrorAction SilentlyContinue).State
            if ("$now" -eq 'Disabled') {
                Save-TweakOriginal -Id "TASK|$TaskPath$TaskName" -Data @{ Category = $Category; Kind = 'Task'; TaskPath = $TaskPath; TaskName = $TaskName; State = "$($t.State)"; Method = 'System' }
                Write-TweakLog "$target : $($t.State) -> Disabled (as SYSTEM; admin was refused: $why)" 'SET'
            } else { Write-TweakLog "$target : refused even as SYSTEM (now $now). Harmless while the update services are Start=4." 'WARN' }
        }
    } else { Write-TweakLog "$target : $($t.State) -> Disabled" 'WHATIF' }
}

function Disable-TweakTaskFolder {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param([Parameter(Mandatory)][string]$TaskPath, [string]$Category = 'General', [switch]$Force)
    $tasks = @(Get-ScheduledTask -TaskPath $TaskPath -ErrorAction SilentlyContinue)
    if ($tasks.Count -eq 0) { Write-TweakLog "Task folder $TaskPath empty or not present" 'SKIP'; return }
    foreach ($t in $tasks) { Disable-TweakTask -TaskPath $t.TaskPath -TaskName $t.TaskName -Category $Category -Force:$Force }
}


$script:GodModeClsid = '{ED7BA470-8E54-465E-825C-99712043E01C}'
$script:GodModeName  = "God Mode.$($script:GodModeClsid)"

function Test-GodModeFolderName {
    param([string]$Name)
    if (-not $Name) { return $false }
    $id = $script:GodModeClsid
    $n = $Name.Trim()
    return $n.Equals($id, [StringComparison]::OrdinalIgnoreCase) -or $n.EndsWith(".$id", [StringComparison]::OrdinalIgnoreCase)
}

function Get-UserDesktopPath {
    $d = [Environment]::GetFolderPath('Desktop')
    if ($d) { return $d }
    return (Join-Path $env:USERPROFILE 'Desktop')
}

function Get-PublicDesktopPath {
    $p = [Environment]::GetFolderPath('CommonDesktopDirectory')
    if ($p) { return $p }
    if ($env:PUBLIC) { return (Join-Path $env:PUBLIC 'Desktop') }
    return 'C:\Users\Public\Desktop'
}

function Get-GodModeFolders {
    $found = New-Object System.Collections.Generic.List[string]
    $dirs = @((Get-UserDesktopPath), (Get-PublicDesktopPath)) | Where-Object { $_ } | Select-Object -Unique
    foreach ($dir in $dirs) {
        if (-not (Test-Path -LiteralPath $dir)) { continue }
        Get-ChildItem -LiteralPath $dir -Force -ErrorAction SilentlyContinue |
            Where-Object { $_.PSIsContainer -and (Test-GodModeFolderName $_.Name) } |
            ForEach-Object { $found.Add($_.FullName) }
    }
    return $found
}

function Get-OsSummary {
    $cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion' -ErrorAction SilentlyContinue
    return [pscustomobject]@{
        ProductName    = $cv.ProductName
        EditionID      = $cv.EditionID
        DisplayVersion = $cv.DisplayVersion
        Build          = ('{0}.{1}' -f $cv.CurrentBuild, $cv.UBR)
        CurrentBuild   = [int]$cv.CurrentBuild
    }
}

function Write-TweakSummary {
    param([string]$Name)
    if ($script:TweakErrors -gt 0) { Write-TweakLog "=== $Name finished with $($script:TweakErrors) error(s). Log: $($script:LogFile) ===" 'WARN' }
    else { Write-TweakLog "=== $Name finished. Log: $($script:LogFile) ===" 'OK' }
}

# ---------------- manifest (used by Verify-Tweaks / Revert-Tweaks) ----------------
function Get-TweakManifest {
    <# Every registry value this kit writes. Level: Core = expected to work on Win10 Pro 22H2;
       BestEffort = written, but Microsoft scopes it to other editions/OS (WARN instead of FAIL). #>
    $WU  = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate'
    $AU  = "$WU\AU"
    $cdm = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager'
    $ccU = 'HKCU:\Software\Policies\Microsoft\Windows\CloudContent'
    $ccM = 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent'
    $adv = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
    $m = @(
        @('Updates', $AU, 'NoAutoUpdate', 'DWord', 1, 'Core'),
        @('Updates', $AU, 'AUOptions', 'DWord', 1, 'Core'),
        @('Updates', $AU, 'NoAutoRebootWithLoggedOnUsers', 'DWord', 1, 'Core'),
        @('Updates', $WU, 'SetDisableUXWUAccess', 'DWord', 1, 'Core'),
        @('Updates', 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore', 'AutoDownload', 'DWord', 2, 'Core'),
        # Hard kill (skipped with -PolicyOnly). DoNotConnect / DisableWindowsUpdateAccess only apply with an intranet server set,
        # so WU is pointed at a local address that serves nothing.
        @('Updates', $WU, 'DoNotConnectToWindowsUpdateInternetLocations', 'DWord', 1, 'Hard'),
        @('Updates', $WU, 'DisableWindowsUpdateAccess', 'DWord', 1, 'Hard'),
        @('Updates', $WU, 'WUServer', 'String', $script:DeadWsus, 'Hard'),
        @('Updates', $WU, 'WUStatusServer', 'String', $script:DeadWsus, 'Hard'),
        @('Updates', $AU, 'UseWUServer', 'DWord', 1, 'Hard'),
        @('Updates', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization', 'DODownloadMode', 'DWord', 99, 'Hard'),
        @('Notifications', $WU, 'SetUpdateNotificationLevel', 'DWord', 1, 'Core'),
        @('Notifications', $WU, 'UpdateNotificationLevel', 'DWord', 2, 'Core'),
        @('Notifications', 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings', 'RestartNotificationsAllowed2', 'DWord', 0, 'BestEffort'),
        # ScoobeSystemSettingEnabled is on the Scoobe card (not duplicated here).
        @('BlockWin11', $WU, 'TargetReleaseVersion', 'DWord', 1, 'Core'),
        @('BlockWin11', $WU, 'ProductVersion', 'String', 'Windows 10', 'Core'),
        @('BlockWin11', $WU, 'TargetReleaseVersionInfo', 'String', '22H2', 'Core'),
        @('BlockWin11', $WU, 'DisableOSUpgrade', 'DWord', 1, 'Core'),
        @('BlockWin11', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\WindowsUpdate\OSUpgrade', 'AllowOSUpgrade', 'DWord', 0, 'Core'),
        @('BlockWin11', 'HKLM:\SOFTWARE\Policies\Microsoft\WindowsStore', 'DisableOSUpgrade', 'DWord', 1, 'Core'),
        @('Copilot', 'HKCU:\Software\Policies\Microsoft\Windows\WindowsCopilot', 'TurnOffWindowsCopilot', 'DWord', 1, 'BestEffort'),
        @('Copilot', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot', 'TurnOffWindowsCopilot', 'DWord', 1, 'BestEffort'),
        @('Copilot', $adv, 'ShowCopilotButton', 'DWord', 0, 'Core'),
        @('Copilot', 'HKLM:\SOFTWARE\Policies\Microsoft\Edge', 'HubsSidebarEnabled', 'DWord', 0, 'Core')
    )
    foreach ($n in 'RotatingLockScreenEnabled','RotatingLockScreenOverlayEnabled','SubscribedContent-338387Enabled','SubscribedContent-338388Enabled','SubscribedContent-338389Enabled','SubscribedContent-338393Enabled','SubscribedContent-353694Enabled','SubscribedContent-353696Enabled','SystemPaneSuggestionsEnabled','SoftLandingEnabled','SilentInstalledAppsEnabled','PreInstalledAppsEnabled','OemPreInstalledAppsEnabled') {
        # SubscribedContent-310093Enabled is on the Scoobe card (Windows welcome / finish-setup experience).
        $m += ,@('Spotlight', $cdm, $n, 'DWord', 0, 'Core')
    }
    $m += @(
        @('Spotlight', $ccU, 'DisableWindowsSpotlightFeatures', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccU, 'ConfigureWindowsSpotlight', 'DWord', 2, 'BestEffort'),
        @('Spotlight', $ccU, 'DisableWindowsSpotlightOnActionCenter', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccU, 'DisableWindowsSpotlightOnSettings', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccU, 'DisableWindowsSpotlightWindowsWelcomeExperience', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccU, 'DisableThirdPartySuggestions', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccU, 'DisableTailoredExperiencesWithDiagnosticData', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccM, 'DisableWindowsConsumerFeatures', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccM, 'DisableSoftLanding', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $ccM, 'DisableCloudOptimizedContent', 'DWord', 1, 'BestEffort'),
        @('Spotlight', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds', 'EnableFeeds', 'DWord', 0, 'Core'),
        @('Spotlight', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Feeds', 'ShellFeedsTaskbarViewMode', 'DWord', 2, 'BestEffort'),
        @('Spotlight', 'HKLM:\SOFTWARE\Policies\Microsoft\Dsh', 'AllowNewsAndInterests', 'DWord', 0, 'BestEffort'),
        @('Spotlight', 'HKLM:\SOFTWARE\Policies\Microsoft\Dsh', 'DisableWidgetsOnLockScreen', 'DWord', 1, 'BestEffort'),
        @('Spotlight', $adv, 'TaskbarDa', 'DWord', 0, 'BestEffort'),
        @('Spotlight', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search', 'EnableDynamicContentInWSB', 'DWord', 0, 'Core'),
        @('Spotlight', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\SearchSettings', 'IsDynamicSearchBoxEnabled', 'DWord', 0, 'Core'),
        # Start search (no Bing / web results). AllowCloudSearch is omitted so OneDrive/SharePoint files stay searchable.
        # Search highlights stay on the Spotlight card above.
        @('StartSearch', 'HKCU:\Software\Policies\Microsoft\Windows\Explorer', 'DisableSearchBoxSuggestions', 'DWord', 1, 'Core'),
        @('StartSearch', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search', 'DisableWebSearch', 'DWord', 1, 'BestEffort'),
        @('StartSearch', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search', 'ConnectedSearchUseWeb', 'DWord', 0, 'BestEffort'),
        @('StartSearch', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\Windows Search', 'AllowSearchToUseLocation', 'DWord', 0, 'BestEffort'),
        @('StartSearch', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search', 'BingSearchEnabled', 'DWord', 0, 'Core'),
        @('StartSearch', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search', 'CortanaConsent', 'DWord', 0, 'Core'),
        @('StartSearch', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\SearchSettings', 'IsGlobalWebSearchProviderToggleEnabled', 'DWord', 0, 'Core', 22000),
        @('Scoobe', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement', 'ScoobeSystemSettingEnabled', 'DWord', 0, 'Core'),
        @('Scoobe', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager', 'SubscribedContent-310093Enabled', 'DWord', 0, 'Core'),
        # Pin TargetReleaseVersionInfo is written at Apply from DisplayVersion (not a fixed string).
        @('PinWin11', $WU, 'TargetReleaseVersion', 'DWord', 1, 'Core', 22000),
        @('PinWin11', $WU, 'ProductVersion', 'String', 'Windows 11', 'Core', 22000),
        @('ExcludeDrivers', $WU, 'ExcludeWUDriversInQualityUpdate', 'DWord', 1, 'Core'),
        @('PauseUpdates', 'HKLM:\SOFTWARE\Microsoft\WindowsUpdate\UX\Settings', 'FlightSettingsMaxPauseDays', 'DWord', 365, 'BestEffort'),
        @('StartLeft', $adv, 'TaskbarAl', 'DWord', 0, 'Core', 22000),
        @('TaskbarSearch', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Search', 'SearchboxTaskbarMode', 'DWord', 0, 'Core'),
        @('TaskView', $adv, 'ShowTaskViewButton', 'DWord', 0, 'Core'),
        @('StartReco', $adv, 'Start_IrisRecommendations', 'DWord', 0, 'Core', 22000),
        @('StartReco', $adv, 'Start_Layout', 'DWord', 1, 'Core', 22000),
        @('StartReco', 'HKCU:\Software\Policies\Microsoft\Windows\Explorer', 'HideRecommendedSection', 'DWord', 1, 'BestEffort', 26100),
        @('TaskbarCombine', $adv, 'TaskbarGlomLevel', 'DWord', 2, 'Core'),
        @('TaskbarCombine', $adv, 'MMTaskbarGlomLevel', 'DWord', 2, 'Core'),
        @('EndTask', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings', 'TaskbarEndTask', 'DWord', 1, 'Core', 22000),
        @('SnapFlyout', $adv, 'EnableSnapAssistFlyout', 'DWord', 0, 'Core', 22000),
        @('ExplorerThisPC', $adv, 'LaunchTo', 'DWord', 1, 'Core'),
        @('ExplorerThisPC', $adv, 'UseCompactMode', 'DWord', 1, 'Core'),
        @('ExplorerThisPC', $adv, 'HideFileExt', 'DWord', 0, 'Core'),
        @('ExplorerGallery', 'HKCU:\Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}', 'System.IsPinnedToNameSpaceTree', 'DWord', 0, 'BestEffort', 22000),
        @('ExplorerGallery', 'HKCU:\Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}', 'System.IsPinnedToNameSpaceTree', 'DWord', 0, 'BestEffort', 22000),
        @('AccountNags', $adv, 'Start_AccountNotifications', 'DWord', 0, 'Core', 22000),
        @('AccountNags', 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Notifications\Settings\Windows.SystemToast.BackupReminder', 'Enabled', 'DWord', 0, 'Core'),
        @('LocalAccount', 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System', 'NoConnectedUser', 'DWord', 1, 'Core'),
        # Advertising ID off (Windows 10 and 11). The policy is BestEffort: Microsoft scopes it to some editions.
        @('AdvertisingId', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo', 'Enabled', 'DWord', 0, 'Core'),
        @('AdvertisingId', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo', 'DisabledByGroupPolicy', 'DWord', 1, 'BestEffort'),
        # Solid black taskbar (opt-in). -16777216 is 0xFF000000 as the signed 32-bit DWord PowerShell reads back.
        # AccentPalette (binary) is handled by Set-TweakBlackPalette; apps mode (AppsUseLightTheme) is left alone.
        @('BlackTaskbar', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'SystemUsesLightTheme', 'DWord', 0, 'Core'),
        @('BlackTaskbar', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'ColorPrevalence', 'DWord', 1, 'Core'),
        @('BlackTaskbar', 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize', 'EnableTransparency', 'DWord', 0, 'Core'),
        @('BlackTaskbar', $script:AccentKey, 'StartColorMenu', 'DWord', -16777216, 'Core'),
        @('BlackTaskbar', $script:AccentKey, 'AccentColorMenu', 'DWord', -16777216, 'Core'),
        # Menu show delay (opt-in): REG_SZ milliseconds, Windows default '400'. Read at sign-in.
        @('MenuDelay', 'HKCU:\Control Panel\Desktop', 'MenuShowDelay', 'String', '200', 'Core'),
        # Taskbar click opens the last active window (opt-in). Works on Windows 10; some Windows 11 builds ignore it.
        @('LastActiveClick', $adv, 'LastActiveClick', 'DWord', 1, 'BestEffort'),
        @('Recall', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI', 'AllowRecallEnablement', 'DWord', 0, 'Core', 22000),
        @('Recall', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI', 'DisableAIDataAnalysis', 'DWord', 1, 'Core', 22000),
        @('Recall', 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI', 'DisableClickToDo', 'DWord', 1, 'Core', 22000),
        # Stop Edge's default PDF viewer recommendation (opt-in; scripts\Disable-EdgePdfRecommendation.ps1).
        @('EdgePdf', 'HKLM:\SOFTWARE\Policies\Microsoft\Edge', 'ShowPDFDefaultRecommendationsEnabled', 'DWord', 0, 'Core'),
        # Turn off AI in Google Chrome (opt-in; scripts\Disable-ChromeAI.ps1). The off value differs per policy: 1, 2 or 0.
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'AIModeSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'GeminiSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'GeminiActOnWebSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'GeminiSparkSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'GeminiChromeFileUploadSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'SearchContentSharingSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'SmartTabSharingSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'ThirdPartyAiChatSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'ChromeSuggestionsSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'GenAILocalFoundationalModelSettings', 'DWord', 1, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'HelpMeWriteSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'CreateThemesSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'DevToolsGenAiSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'AutofillGenAiSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'AutomatedPasswordChangeSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'VoiceTypingSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'TryOnYouSettings', 'DWord', 2, 'Core'),
        @('ChromeAI', 'HKLM:\SOFTWARE\Policies\Google\Chrome', 'BuiltInAIAPIsEnabled', 'DWord', 0, 'Core')
    )
    foreach ($r in $m) {
        $mb = 0
        if ($r.Count -ge 7 -and $r[6]) { $mb = [int]$r[6] }
        [pscustomobject]@{ Category = $r[0]; Path = $r[1]; Name = $r[2]; Type = $r[3]; Value = $r[4]; Level = $r[5]; MinBuild = $mb }
    }
}

function Get-TweakServiceManifest {
    # Default = stock Windows 10 22H2 start type, used by Revert only when no recorded original exists.
    @(
        [pscustomobject]@{ Name = 'wuauserv';     Target = 4; DefaultStart = 3; DefaultDelayed = $null },
        [pscustomobject]@{ Name = 'UsoSvc';       Target = 4; DefaultStart = 2; DefaultDelayed = 1 },
        [pscustomobject]@{ Name = 'WaaSMedicSvc'; Target = 4; DefaultStart = 3; DefaultDelayed = $null },
        [pscustomobject]@{ Name = 'uhssvc';       Target = 4; DefaultStart = 2; DefaultDelayed = 1 }   # Microsoft Update Health Service (KB4023057), if installed
    )
}
$script:UpdateTaskFolders = @('\Microsoft\Windows\WaaSMedic\', '\Microsoft\Windows\UpdateOrchestrator\', '\Microsoft\Windows\WindowsUpdate\')
$script:CopilotFamilies   = @('Microsoft.Copilot_8wekyb3d8bbwe', 'Microsoft.MicrosoftOfficeHub_8wekyb3d8bbwe')

# ---------------- hard kill helpers (Updates, not used with -PolicyOnly) ----------------
function Enable-TweakPrivilege {
    <# Enables SeTakeOwnershipPrivilege / SeRestorePrivilege that an elevated admin token already holds. #>
    param([Parameter(Mandatory)][string[]]$Name)
    if (-not ('W10TPriv' -as [type])) {
        Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class W10TPriv {
    [StructLayout(LayoutKind.Sequential, Pack = 4)]
    struct TP1 { public int Count; public long Luid; public int Attr; }
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool OpenProcessToken(IntPtr h, int acc, out IntPtr tok);
    [DllImport("advapi32.dll", SetLastError = true, CharSet = CharSet.Unicode)] static extern bool LookupPrivilegeValue(string sys, string name, out long luid);
    [DllImport("advapi32.dll", SetLastError = true)] static extern bool AdjustTokenPrivileges(IntPtr tok, bool all, ref TP1 ns, int len, IntPtr prev, IntPtr rl);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    public static void Enable(string name) {
        IntPtr t;
        if (!OpenProcessToken(GetCurrentProcess(), 0x28, out t)) throw new System.ComponentModel.Win32Exception();
        try {
            TP1 tp = new TP1(); tp.Count = 1; tp.Attr = 2;
            if (!LookupPrivilegeValue(null, name, out tp.Luid)) throw new System.ComponentModel.Win32Exception();
            bool ok = AdjustTokenPrivileges(t, false, ref tp, 0, IntPtr.Zero, IntPtr.Zero);
            int err = Marshal.GetLastWin32Error();
            if (!ok || err == 1300) throw new System.ComponentModel.Win32Exception(err);
        } finally { CloseHandle(t); }
    }
}
'@
    }
    foreach ($n in $Name) { [W10TPriv]::Enable($n) }
}

function Get-TweakKeySddl {
    param([Parameter(Mandatory)][string]$SubKey)   # under HKLM
    $k = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($SubKey, [Microsoft.Win32.RegistryKeyPermissionCheck]::Default, [System.Security.AccessControl.RegistryRights]::ReadPermissions)
    if (-not $k) { throw "HKLM\$SubKey not found" }
    try { return $k.GetAccessControl('Owner,Group,Access').GetSecurityDescriptorSddlForm('Owner,Group,Access') } finally { $k.Close() }
}

function Set-TweakKeySddl {
    param([Parameter(Mandatory)][string]$SubKey, [Parameter(Mandatory)][string]$Sddl, [Parameter(Mandatory)][System.Security.AccessControl.AccessControlSections]$Sections)
    $rights = [System.Security.AccessControl.RegistryRights]::ReadPermissions
    if ($Sections -band [System.Security.AccessControl.AccessControlSections]::Owner) { $rights = $rights -bor [System.Security.AccessControl.RegistryRights]::TakeOwnership }
    if ($Sections -band ([System.Security.AccessControl.AccessControlSections]::Access -bor [System.Security.AccessControl.AccessControlSections]::Group)) { $rights = $rights -bor [System.Security.AccessControl.RegistryRights]::ChangePermissions }
    $k = [Microsoft.Win32.Registry]::LocalMachine.OpenSubKey($SubKey, [Microsoft.Win32.RegistryKeyPermissionCheck]::ReadWriteSubTree, $rights)
    if (-not $k) { throw "HKLM\$SubKey not found" }
    try {
        $sec = New-Object System.Security.AccessControl.RegistrySecurity
        $sec.SetSecurityDescriptorSddlForm($Sddl, $Sections)
        $k.SetAccessControl($sec)
    } finally { $k.Close() }
}

function Test-TweakLockSddl {
    <# True when Administrators own the key and SYSTEM is denied KEY_SET_VALUE (0x2).
       Uses the .NET RawSecurityDescriptor (ACE mask), so the Windows alias DC counts. #>
    param([Parameter(Mandatory)][string]$Sddl)
    try {
        $sd = New-Object System.Security.AccessControl.RawSecurityDescriptor $Sddl
        $ba = New-Object System.Security.Principal.SecurityIdentifier 'S-1-5-32-544'
        if (-not $sd.Owner -or -not $sd.Owner.Equals($ba)) { return $false }
        $sy = New-Object System.Security.Principal.SecurityIdentifier 'S-1-5-18'
        if (-not $sd.DiscretionaryAcl) { return $false }
        foreach ($ace in $sd.DiscretionaryAcl) {
            if ($ace.AceType -eq [System.Security.AccessControl.AceType]::AccessDenied -and $ace.SecurityIdentifier.Equals($sy) -and (($ace.AccessMask -band 0x2) -ne 0)) {
                return $true
            }
        }
        return $false
    } catch { return $false }
}

function Get-TweakLockDenyCount {
    param([Parameter(Mandatory)][string]$Sddl)
    $n = 0
    try {
        $sd = New-Object System.Security.AccessControl.RawSecurityDescriptor $Sddl
        $sy = New-Object System.Security.Principal.SecurityIdentifier 'S-1-5-18'
        foreach ($ace in $sd.DiscretionaryAcl) {
            if ($ace.AceType -eq [System.Security.AccessControl.AceType]::AccessDenied -and $ace.SecurityIdentifier.Equals($sy) -and (($ace.AccessMask -band 0x2) -ne 0)) { $n++ }
        }
    } catch {}
    return $n
}

function Get-TweakFwRule {
    <# Look up one NoWU rule via INetFwPolicy2, then netsh. Throws on access-denied of both. Returns $null if absent. #>
    param([Parameter(Mandatory)][string]$Name)
    $comErr = $null
    try {
        $fw = New-Object -ComObject HNetCfg.FwPolicy2
        $r = $fw.Rules.Item($Name)
        if ($r) {
            return [pscustomobject]@{ Name = [string]$r.Name; DisplayName = [string]$r.DisplayName; Enabled = [bool]$r.Enabled; Direction = [int]$r.Direction; Action = [int]$r.Action; Source = 'COM' }
        }
    } catch { $comErr = $_.Exception.Message }
    $netsh = & netsh advfirewall firewall show rule "name=$Name" verbose 2>&1 | Out-String
    $denied = $netsh -match 'access is denied'
    if ($LASTEXITCODE -ne 0 -and $denied) {
        if ($comErr) { throw "Access is denied (COM: $comErr)" } else { throw 'Access is denied' }
    }
    if ($netsh -match [regex]::Escape($Name)) {
        $en = 'Yes'; $dir = 'Out'; $act = 'Block'
        if ($netsh -match '(?im)^\s*Enabled:\s+(\S+)') { $en = $Matches[1] }
        if ($netsh -match '(?im)^\s*Direction:\s+(\S+)') { $dir = $Matches[1] }
        if ($netsh -match '(?im)^\s*Action:\s+(\S+)') { $act = $Matches[1] }
        $on = $en -match '^(Yes|True|Enabled|1)$'
        $out = $dir -match '^(Out|Outbound|2)$'
        $blk = $act -match '^(Block|0)$'
        return [pscustomobject]@{ Name = $Name; DisplayName = $Name; Enabled = $on; Direction = $(if($out){2}else{1}); Action = $(if($blk){0}else{1}); Source = 'netsh' }
    }
    if ($comErr -and ($comErr -match 'access is denied') -and $denied) { throw "Access is denied (COM: $comErr)" }
    return $null
}

function Test-TweakFwRuleOk {
    param($Rule)
    if (-not $Rule) { return $false }
    return [bool]$Rule.Enabled -and ([int]$Rule.Direction -eq 2 -or "$($Rule.Direction)" -match 'Out') -and ([int]$Rule.Action -eq 0 -or "$($Rule.Action)" -match 'Block')
}

function Lock-TweakServiceKey {
    <# Owner -> Administrators + Administrators FullControl on HKLM\SYSTEM\CurrentControlSet\Services\<Name> (the KEY, never the binary).
       -DenySystem also denies SYSTEM "Set Value" on that key so WaaSMedic/servicing can't write Start back (SYSTEM can still read it).
       Original owner + SDDL go to state.json (ACL|<path>) the first time only, and never if the current SDDL is already the lock. Returns $true when the key is ours. #>
    param([Parameter(Mandatory)][string]$Name, [switch]$DenySystem)
    $sub = "SYSTEM\CurrentControlSet\Services\$Name"; $path = "HKLM:\$sub"
    try { $cur = Get-TweakKeySddl -SubKey $sub } catch { Write-TweakLog "$path ACL : cannot read ($($_.Exception.Message))" 'ERROR'; return $false }
    $already = $DenySystem -and (Test-TweakLockSddl -Sddl $cur)
    if ($already -and (Get-TweakLockDenyCount -Sddl $cur) -le 1) {
        Write-TweakLog "$path ACL already taken (owner Administrators, SYSTEM Set Value denied)" 'SKIP'; return $true
    }
    if ((-not $DenySystem) -and $cur.StartsWith('O:BA')) {
        Write-TweakLog "$path ACL already taken (owner Administrators)" 'SKIP'; return $true
    }
    $id = "ACL|$path"
    $state = Get-TweakState
    $had = $state.ContainsKey($id)
    if (-not $already) { Save-TweakOriginal -Id $id -Data @{ Category = 'Updates'; Kind = 'KeyAcl'; Path = $path; Sddl = $cur } }
    $recorded = (-not $had) -and ((Get-TweakState).ContainsKey($id))
    $i = $cur.IndexOf('D:'); $d = if ($i -ge 0) { $cur.Substring($i + 2) } else { '' }
    $si = $d.IndexOf('S:'); if ($si -ge 0) { $d = $d.Substring(0, $si) }
    $j = $d.IndexOf('('); if ($j -lt 0) { $j = $d.Length }
    $flags = $d.Substring(0, $j); $aces = $d.Substring($j)
    # Drop existing SYSTEM Set-Value denies and Administrators Full so we write one of each.
    $rest = ''
    foreach ($m in [regex]::Matches($aces, '\([^)]*\)')) {
        $body = $m.Value.Trim('()')
        $syn = "O:BAG:SYD:$($m.Value)"
        $parts = $body.Split(';')
        $sid = if ($parts.Length -ge 6) { $parts[5] } else { '' }
        if ($parts[0] -eq 'D' -and (Test-TweakLockSddl -Sddl $syn) -and ($sid -eq 'SY' -or $sid -eq 'S-1-5-18')) { continue }
        if ($parts[0] -eq 'A' -and ($sid -eq 'BA' -or $sid -eq 'S-1-5-32-544') -and $body -match 'KA') { continue }
        $rest += $m.Value
    }
    $deny = ''; if ($DenySystem) { $deny = $script:LockDenyAce }
    $dacl = "D:$flags$deny$($script:AdminFullAce)$rest"
    try {
        Enable-TweakPrivilege -Name 'SeTakeOwnershipPrivilege', 'SeRestorePrivilege', 'SeBackupPrivilege'
        Set-TweakKeySddl -SubKey $sub -Sddl 'O:BA' -Sections Owner
        Set-TweakKeySddl -SubKey $sub -Sddl $dacl -Sections Access
        $rec = if ($recorded) { 'original SDDL recorded for Revert' } elseif ($had) { 'original already on file; not overwritten' } else { 'already a lock ACL; not recorded as the original' }
        if ($already) { Write-TweakLog "$path ACL : duplicate SYSTEM deny ACE removed; DACL left canonical ($rec)" 'SET' }
        else { Write-TweakLog "$path ACL : $(($cur -split 'G:')[0]) -> O:BA; DACL + $($script:AdminFullAce)$(if ($DenySystem) { " + $($script:LockDenyAce) [SYSTEM may read, not write]" }) ($rec)" 'SET' }
        return $true
    } catch { Write-TweakLog "$path ACL : take ownership failed ($($_.Exception.Message))" 'ERROR'; return $false }
}

function Restore-TweakKeyAcls {
    $state = Get-TweakState
    foreach ($id in @($state.Keys | Where-Object { $_ -like 'ACL|*' })) {
        $e = $state[$id]; $sub = ($e.Path -replace '^HKLM:\\', ''); $sd = [string]$e.Sddl
        $target = $sd
        $note = 'original owner + permissions restored'
        if (Test-TweakLockSddl -Sddl $sd) {
            Write-TweakLog "$($e.Path) : recorded original is already the lock ACL; restoring a standard SYSTEM-owned service-key DACL instead" 'WARN'
            $target = $script:StockServiceSddl
            $note = 'stock service ACL; recorded original was already the lock'
        }
        try {
            Enable-TweakPrivilege -Name 'SeTakeOwnershipPrivilege', 'SeRestorePrivilege', 'SeBackupPrivilege'
            Set-TweakKeySddl -SubKey $sub -Sddl $target -Sections 'Owner,Group,Access'
            Write-TweakLog "$($e.Path) ACL : -> $target [$note]" 'SET'
            Remove-TweakStateEntry -Id $id
        } catch { Write-TweakLog "$($e.Path) ACL : restore failed ($($_.Exception.Message)); original kept in state.json" 'ERROR' }
    }
}

function Set-TweakFirewallBlock {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param()
    foreach ($s in $script:FwServices) {
        $n = "$($script:FwPrefix)$s"
        if (-not (Get-Service -Name $s -ErrorAction SilentlyContinue)) { Write-TweakLog "Firewall ${n}: service $s not present" 'SKIP'; continue }
        $qFailed = $false
        try { $r = Get-TweakFwRule -Name $n } catch { $qFailed = $true; $r = $null; Write-TweakLog "Firewall rule $n : could not query ($($_.Exception.Message)); will try to add" 'WARN' }
        if ((-not $qFailed) -and (Test-TweakFwRuleOk $r)) { Write-TweakLog "Firewall rule $n already present" 'SKIP'; continue }
        if (-not $PSCmdlet.ShouldProcess($n, "Block outbound for service $s")) { Write-TweakLog "Firewall rule $n : <absent> -> Block outbound ($s)" 'WHATIF'; continue }
        $err = $null
        try {
            $fw = New-Object -ComObject HNetCfg.FwPolicy2
            $rule = New-Object -ComObject HNetCfg.FwRule
            $rule.Name = $n; $rule.DisplayName = $n; $rule.Grouping = 'Win10Tweaks'
            $rule.Direction = 2; $rule.Action = 0; $rule.Enabled = $true; $rule.Profiles = 2147483647; $rule.ServiceName = $s
            $fw.Rules.Add($rule) | Out-Null
        } catch {
            $err = $_.Exception.Message
            $ns = & netsh advfirewall firewall add rule "name=$n" dir=out action=block profile=any "service=$s" enable=yes 2>&1 | Out-String
            if ($LASTEXITCODE -ne 0) {
                try {
                    New-NetFirewallRule -Name $n -DisplayName $n -Group 'Win10Tweaks' -Direction Outbound -Action Block -Profile Any -Service $s -PolicyStore PersistentStore -ErrorAction Stop | Out-Null
                } catch {
                    Write-TweakLog "Firewall rule $n : $err; netsh: $ns; New-NetFirewallRule: $($_.Exception.Message)" 'ERROR'
                    continue
                }
            }
        }
        Save-TweakOriginal -Id "FW|$n" -Data @{ Category = 'Updates'; Kind = 'Firewall'; Name = $n }
        Write-TweakLog "Firewall rule $n : <absent> -> Block outbound for service $s" 'SET'
    }
}

function Remove-TweakFirewallRules {
    [CmdletBinding(SupportsShouldProcess = $true)]
    param()
    $any = $false
    foreach ($s in $script:FwServices) {
        $n = "$($script:FwPrefix)$s"
        if (-not $PSCmdlet.ShouldProcess($n, 'Delete firewall rule')) { Write-TweakLog "Firewall rule $n : present -> deleted" 'WHATIF'; continue }
        $ok = $false
        try { $fw = New-Object -ComObject HNetCfg.FwPolicy2; $fw.Rules.Remove($n) | Out-Null; $ok = $true } catch {}
        if (-not $ok) {
            $ns = & netsh advfirewall firewall delete rule "name=$n" 2>&1 | Out-String
            if ($LASTEXITCODE -eq 0) { $ok = $true }
            elseif ($ns -match 'access is denied') { Write-TweakLog "Firewall rule $n : $ns" 'ERROR'; continue }
        }
        if ($ok) { $any = $true; Write-TweakLog "Firewall rule $n : present -> deleted" 'SET'; Remove-TweakStateEntry -Id "FW|$n" }
    }
    if (-not $any) { Write-TweakLog "No $($script:FwPrefix)* firewall rules present" 'SKIP' }
}

function Set-TweakUpdatesMode {
    param([bool]$PolicyOnly)
    if ($WhatIfPreference) { return }
    $state = Get-TweakState
    $state['MODE|Updates'] = [pscustomobject]@{ Category = 'Updates'; Kind = 'Mode'; PolicyOnly = $PolicyOnly; RecordedAt = (Get-Date).ToString('s') }
    if (-not (Test-Path -LiteralPath $script:TweakRoot)) { New-Item -ItemType Directory -Path $script:TweakRoot -Force | Out-Null }
    ($state | ConvertTo-Json -Depth 6) | Set-Content -LiteralPath $script:StateFile -Encoding UTF8 -WhatIf:$false -Confirm:$false
}

function Clear-TweakTempAllow {
    <# Ends a temporary allow: removes tempallow.json and the one-shot restore task (if the GUI created one). #>
    if ($WhatIfPreference) { return }
    if (Test-Path -LiteralPath $script:TempAllowFile) { Remove-Item -LiteralPath $script:TempAllowFile -Force; Write-TweakLog 'Temporary update allow : active -> ended' 'SET' }
    if (Get-ScheduledTask -TaskPath $script:RestoreTaskPath -TaskName $script:RestoreTaskName -ErrorAction SilentlyContinue) {
        Unregister-ScheduledTask -TaskPath $script:RestoreTaskPath -TaskName $script:RestoreTaskName -Confirm:$false
        Write-TweakLog "Task $($script:RestoreTaskPath)$($script:RestoreTaskName) : registered -> removed" 'SET'
    }
}

function Get-TweakTempAllow {
    if (-not (Test-Path -LiteralPath $script:TempAllowFile)) { return $null }
    try { $o = Get-Content -LiteralPath $script:TempAllowFile -Raw | ConvertFrom-Json; if ($o.Active) { return $o } } catch { }
    return $null
}
