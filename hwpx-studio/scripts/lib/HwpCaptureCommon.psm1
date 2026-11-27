Set-StrictMode -Version Latest

Add-Type -AssemblyName UIAutomationClient
Add-Type -AssemblyName UIAutomationTypes

if (-not ('HwpCaptureNative' -as [type])) {
    Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class HwpCaptureNative {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }

    public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);

    [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr value);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern void SwitchToThisWindow(IntPtr hWnd, bool fAltTab);
    [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hWnd, int X, int Y, int nWidth, int nHeight, bool bRepaint);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int nIndex);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint Msg, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int X, int Y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint dwFlags, uint dx, uint dy, uint dwData, UIntPtr dwExtraInfo);
    [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, UIntPtr dwExtraInfo);
    [DllImport("user32.dll")] public static extern IntPtr GetThreadDesktop(uint dwThreadId);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern bool GetUserObjectInformationW(IntPtr hObj, int nIndex, StringBuilder pvInfo, uint nLength, out uint lpnLengthNeeded);

    public const uint MOUSEEVENTF_LEFTDOWN = 0x0002;
    public const uint MOUSEEVENTF_LEFTUP   = 0x0004;
    public const uint KEYEVENTF_KEYUP      = 0x0002;
    public const uint WM_CLOSE             = 0x0010;

    public static void EnablePerMonitorDpi() {
        try { SetProcessDpiAwarenessContext(new IntPtr(-4)); } catch {}
    }

    public static string CurrentDesktopName() {
        var sb = new StringBuilder(256);
        uint need;
        GetUserObjectInformationW(GetThreadDesktop(GetCurrentThreadId()), 2, sb, 512, out need);
        return sb.ToString();
    }

    public static IntPtr FindHwpMain(HashSet<uint> pids, string classPrefix) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((hWnd, lParam) => {
            uint pid;
            GetWindowThreadProcessId(hWnd, out pid);
            if (pids.Contains(pid) && IsWindowVisible(hWnd)) {
                var sbT = new StringBuilder(256);
                var sbC = new StringBuilder(256);
                GetWindowText(hWnd, sbT, 256);
                GetClassName(hWnd, sbC, 256);
                if (sbC.ToString().StartsWith(classPrefix) && sbT.Length > 0) {
                    found = hWnd;
                    return false;
                }
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }

    public static int CloseSecondaryHwpWindows(IntPtr mainHwnd, HashSet<uint> pids, string[] ignorePrefixes, string[] ignoreSubstrings) {
        int closed = 0;
        EnumWindows((hWnd, lParam) => {
            if (hWnd == mainHwnd) return true;
            uint pid;
            GetWindowThreadProcessId(hWnd, out pid);
            if (pids.Contains(pid) && IsWindowVisible(hWnd)) {
                var sbC = new StringBuilder(256);
                GetClassName(hWnd, sbC, 256);
                string cls = sbC.ToString();
                foreach (var pfx in ignorePrefixes) {
                    if (cls.StartsWith(pfx)) return true;
                }
                foreach (var sub in ignoreSubstrings) {
                    if (cls.Contains(sub)) return true;
                }
                PostMessage(hWnd, WM_CLOSE, IntPtr.Zero, IntPtr.Zero);
                closed++;
            }
            return true;
        }, IntPtr.Zero);
        return closed;
    }

    public static void ClickAt(int x, int y, int moveSettleMs, int pressHoldMs) {
        SetCursorPos(x, y);
        System.Threading.Thread.Sleep(moveSettleMs);
        mouse_event(MOUSEEVENTF_LEFTDOWN, 0, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(pressHoldMs);
        mouse_event(MOUSEEVENTF_LEFTUP, 0, 0, 0, UIntPtr.Zero);
    }

    public static void TapKey(byte vk, int downMs, int afterMs) {
        keybd_event(vk, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(downMs);
        keybd_event(vk, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
        System.Threading.Thread.Sleep(afterMs);
    }

    public static void Chord(byte modVk, byte vk, int stepMs, int holdMs, int afterMs) {
        keybd_event(modVk, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(stepMs);
        keybd_event(vk, 0, 0, UIntPtr.Zero);
        System.Threading.Thread.Sleep(holdMs);
        keybd_event(vk, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
        System.Threading.Thread.Sleep(stepMs);
        keybd_event(modVk, 0, KEYEVENTF_KEYUP, UIntPtr.Zero);
        System.Threading.Thread.Sleep(afterMs);
    }
}
"@
}

function Get-HwpCaptureConfig {
    param([string]$ConfigPath)

    $scriptsDir = Split-Path -Parent $PSScriptRoot
    $studioRoot = Split-Path -Parent $scriptsDir
    if ([string]::IsNullOrWhiteSpace($ConfigPath)) {
        $ConfigPath = Join-Path $scriptsDir 'capture_config.psd1'
    }
    $cfg = Import-PowerShellDataFile -Path $ConfigPath
    $cfg['_StudioRoot'] = $studioRoot
    $cfg['_ScriptsDir'] = $scriptsDir
    return $cfg
}

function Resolve-HwpCapturePaths {
    param(
        [hashtable]$Config,
        [string]$HwpExe,
        [string]$DocPath,
        [string]$RefDir,
        [string]$OutRoot,
        [string]$CapExe
    )

    $root = $Config._StudioRoot
    $rel  = $Config.RelativePaths

    if ([string]::IsNullOrWhiteSpace($HwpExe)) {
        $HwpExe = ($Config.HwpExeCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1)
        if (-not $HwpExe) { $HwpExe = $Config.DefaultHwpExe }
    }
    if ([string]::IsNullOrWhiteSpace($DocPath)) { $DocPath = Join-Path $root $rel.DocPath }
    if ([string]::IsNullOrWhiteSpace($RefDir))  { $RefDir  = Join-Path $root $rel.RefDir }
    if ([string]::IsNullOrWhiteSpace($OutRoot)) { $OutRoot = Join-Path $root $rel.OutRoot }
    if ([string]::IsNullOrWhiteSpace($CapExe))  { $CapExe  = Join-Path $root $rel.CapExe }

    return [PSCustomObject]@{
        HwpExe  = $HwpExe
        DocPath = $DocPath
        RefDir  = $RefDir
        OutRoot = $OutRoot
        CapExe  = $CapExe
    }
}

function Initialize-CaptureEnvironment {
    param([string]$WarningLauncherHint)

    [HwpCaptureNative]::EnablePerMonitorDpi()
    $desk = [HwpCaptureNative]::CurrentDesktopName()
    Write-Host "Desktop: $desk"
    if ($desk -ne 'Default' -and $WarningLauncherHint) {
        Write-Warning "Desktop is '$desk' (expected 'Default'). Run from a normal Windows terminal or double-click $WarningLauncherHint."
    }
}

function Get-SafeFileSegment {
    param([string]$Name)
    $clean = ($Name -replace '[\\/:*?"<>|\r\n\t]+', '_' -replace '\s+', '_').Trim('_')
    if ($clean.Length -gt 40) { $clean = $clean.Substring(0, 40).Trim('_') }
    if ([string]::IsNullOrWhiteSpace($clean)) { $clean = 'tool' }
    return $clean
}

function Get-HwpProcessIdSet {
    param([string]$ProcessName = 'Hwp')
    $set = New-Object 'System.Collections.Generic.HashSet[uint32]'
    foreach ($p in (Get-Process -Name $ProcessName -ErrorAction SilentlyContinue)) {
        [void]$set.Add([uint32]$p.Id)
    }
    return $set
}

function Set-HwpForeground {
    param([IntPtr]$Hwnd)
    [HwpCaptureNative]::SwitchToThisWindow($Hwnd, $true)
    [HwpCaptureNative]::SetForegroundWindow($Hwnd) | Out-Null
}

function Invoke-HwpClick {
    param(
        [IntPtr]$Hwnd,
        [int]$X,
        [int]$Y,
        [int]$MoveSettleMs = 70,
        [int]$PressHoldMs = 50
    )
    Set-HwpForeground -Hwnd $Hwnd
    [HwpCaptureNative]::ClickAt($X, $Y, $MoveSettleMs, $PressHoldMs)
}

function Invoke-KeySequence {
    param([array]$Steps)
    foreach ($step in $Steps) {
        switch ($step.Kind) {
            'Tap'   { [HwpCaptureNative]::TapKey([byte]$step.Vk, 45, 60) }
            'Chord' { [HwpCaptureNative]::Chord([byte]$step.Mod, [byte]$step.Vk, 40, 50, 80) }
            'Wait'  { Start-Sleep -Milliseconds ([int]$step.Ms) }
            default { throw "Unknown key step kind: $($step.Kind)" }
        }
    }
}

function Invoke-WinCapture {
    param(
        [string]$CapExe,
        [IntPtr]$Hwnd,
        [string]$FilePath,
        [string]$Mode = 'mon',
        [string]$FallbackMode = 'mon',
        [switch]$VerboseOutput
    )
    $hwndDec = $Hwnd.ToInt64().ToString()
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    $out = & $CapExe $hwndDec $FilePath $Mode 2>&1
    $exitCode = $LASTEXITCODE
    $ErrorActionPreference = $prevEap

    if ($VerboseOutput) {
        foreach ($line in $out) { Write-Host "  $($line.ToString())" -ForegroundColor DarkGray }
    }
    if ($exitCode -ne 0 -and $FallbackMode -and $Mode -ne $FallbackMode) {
        $prevEap2 = $ErrorActionPreference
        $ErrorActionPreference = 'Continue'
        $fbOut = & $CapExe $hwndDec $FilePath $FallbackMode 2>&1
        $ErrorActionPreference = $prevEap2
        if ($VerboseOutput) {
            foreach ($line in $fbOut) { Write-Host "  $($line.ToString())" -ForegroundColor DarkGray }
        }
    }
}

function Invoke-DismissHwpPopups {
    param(
        [IntPtr]$MainHwnd,
        [hashtable]$Config,
        [bool]$ExitEditMode = $false
    )
    $uia = $Config.UIA
    [HwpCaptureNative]::TapKey(0x1B, 35, 50)
    Start-Sleep -Milliseconds 160
    [HwpCaptureNative]::TapKey(0x1B, 35, 50)
    Start-Sleep -Milliseconds 180

    $pids = Get-HwpProcessIdSet -ProcessName $Config.HwpProcessName
    for ($retry = 0; $retry -lt 3; $retry++) {
        $closed = [HwpCaptureNative]::CloseSecondaryHwpWindows(
            $MainHwnd,
            $pids,
            [string[]]$uia.SecondaryIgnorePrefixes,
            [string[]]$uia.SecondaryIgnoreSubstrings
        )
        if ($closed -eq 0) { break }
        Start-Sleep -Milliseconds 220
        [HwpCaptureNative]::TapKey(0x1B, 35, 50)
        Start-Sleep -Milliseconds 120
    }

    if ($ExitEditMode) {
        Set-HwpForeground -Hwnd $MainHwnd
        [HwpCaptureNative]::Chord(0x10, 0x1B, 30, 40, 80)
        Start-Sleep -Milliseconds ([int]$Config.DelaysMs.AfterDismiss)
    }
    Set-HwpForeground -Hwnd $MainHwnd
}

function Start-HwpDocumentSession {
    param(
        [string]$HwpExe,
        [string]$DocPath,
        [hashtable]$Config,
        [ValidateSet('Centered', 'Maximized')]
        [string]$WindowMode = 'Maximized'
    )
    $procName = $Config.HwpProcessName
    $winCfg   = $Config.Window
    $delays   = $Config.DelaysMs

    Get-Process -Name $procName -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds ([int]$delays.AfterKill)
    Start-Process -FilePath $HwpExe -ArgumentList "`"$DocPath`"" | Out-Null

    $hwnd = [IntPtr]::Zero
    for ($i = 0; $i -lt [int]$winCfg.StartupPollTries; $i++) {
        Start-Sleep -Milliseconds ([int]$winCfg.StartupPollMs)
        $pidSet = Get-HwpProcessIdSet -ProcessName $procName
        if ($pidSet.Count -eq 0) { continue }
        $hwnd = [HwpCaptureNative]::FindHwpMain($pidSet, $winCfg.MainClassPrefix)
        if ($hwnd -ne [IntPtr]::Zero) { break }
    }
    if ($hwnd -eq [IntPtr]::Zero) { throw "Could not find $procName main window" }

    Start-Sleep -Milliseconds ([int]$delays.StartupSettle)

    if ($WindowMode -eq 'Centered') {
        $sw = [HwpCaptureNative]::GetSystemMetrics(0)
        $sh = [HwpCaptureNative]::GetSystemMetrics(1)
        $ww = [Math]::Min([int]$winCfg.MaxWidth,  $sw - [int]$winCfg.ScreenMarginX)
        $wh = [Math]::Min([int]$winCfg.MaxHeight, $sh - [int]$winCfg.ScreenMarginY)
        $wx = [int](($sw - $ww) / 2)
        $wy = [int](($sh - $wh) / 2)
        [HwpCaptureNative]::ShowWindowAsync($hwnd, 9) | Out-Null
        Start-Sleep -Milliseconds 250
        [HwpCaptureNative]::MoveWindow($hwnd, $wx, $wy, $ww, $wh, $true) | Out-Null
        Set-HwpForeground -Hwnd $hwnd
        Start-Sleep -Milliseconds ([int]$delays.AfterResize)
    } else {
        Invoke-DismissHwpPopups -MainHwnd $hwnd -Config $Config -ExitEditMode $false
        [HwpCaptureNative]::ShowWindowAsync($hwnd, 3) | Out-Null
        Start-Sleep -Milliseconds ([int]$delays.AfterMaximize)
        Set-HwpForeground -Hwnd $hwnd
        Start-Sleep -Milliseconds ([int]$delays.AfterMaximize)
    }

    $rect = New-Object HwpCaptureNative+RECT
    [HwpCaptureNative]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
    return [PSCustomObject]@{ Hwnd = $hwnd; Rect = $rect }
}

function Stop-HwpDocumentSession {
    param(
        [IntPtr]$Hwnd,
        [hashtable]$Config
    )
    if ($Hwnd -and $Hwnd -ne [IntPtr]::Zero) {
        [HwpCaptureNative]::PostMessage($Hwnd, [HwpCaptureNative]::WM_CLOSE, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null
        Start-Sleep -Milliseconds ([int]$Config.DelaysMs.BeforeClose)
    }
    Get-Process -Name $Config.HwpProcessName -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}

function Get-AllUiaElements {
    param([IntPtr]$Hwnd)
    $root = [System.Windows.Automation.AutomationElement]::FromHandle($Hwnd)
    return $root.FindAll(
        [System.Windows.Automation.TreeScope]::Descendants,
        [System.Windows.Automation.Condition]::TrueCondition
    )
}

function Find-HwpTopTabs {
    param(
        [IntPtr]$Hwnd,
        [HwpCaptureNative+RECT]$WinRect,
        [hashtable]$Config,
        [string[]]$WantedNames
    )
    $uia = $Config.UIA
    $yMin = if ($WantedNames) { [int]$uia.MenuTabYMin } else { [int]$uia.TabBarYMin }
    $yMax = if ($WantedNames) { [int]$uia.MenuTabYMax } else { [int]$uia.TabBarYMax }
    $maxH = if ($WantedNames) { [int]$uia.MenuTabMaxHeight } else { [int]$uia.TabMaxHeight }

    $tabs = @{}
    $ordered = New-Object 'System.Collections.Generic.List[object]'
    foreach ($el in (Get-AllUiaElements -Hwnd $Hwnd)) {
        try {
            $name = $el.Current.Name
            if ([string]::IsNullOrWhiteSpace($name)) { continue }
            $br = $el.Current.BoundingRectangle
            if ($br.Width -le 8 -or $br.Height -le 8 -or $br.Height -gt $maxH) { continue }
            $relY = $br.Top - $WinRect.Top
            if ($relY -lt $yMin -or $relY -gt $yMax) { continue }

            $clean = ($name -replace '\s+', ' ').Trim()
            $matched = if ($WantedNames) { $WantedNames -contains $clean } else { $clean -match $uia.TopTabPattern }
            if ($matched -and -not $tabs.ContainsKey($clean)) {
                $info = [PSCustomObject]@{
                    Name   = $clean
                    Left   = [int]$br.Left
                    Top    = [int]$br.Top
                    Right  = [int]$br.Right
                    Bottom = [int]$br.Bottom
                    X      = [int]($br.Left + $br.Width / 2)
                    Y      = [int]($br.Top + $br.Height / 2)
                }
                $tabs[$clean] = $info
                [void]$ordered.Add($info)
            }
        } catch {}
    }
    return @{ Map = $tabs; Ordered = $ordered }
}

function Find-HwpContextualTabs {
    param(
        [IntPtr]$Hwnd,
        [HwpCaptureNative+RECT]$WinRect,
        [hashtable]$Config,
        [int]$AfterX
    )
    $uia = $Config.UIA
    $list = New-Object 'System.Collections.Generic.List[object]'
    $seenX = New-Object 'System.Collections.Generic.HashSet[int]'
    $xMin = $AfterX + [int]$uia.ContextTabOffsetMin
    $xMax = $AfterX + [int]$uia.ContextTabOffsetMax

    foreach ($el in (Get-AllUiaElements -Hwnd $Hwnd)) {
        try {
            if (-not $el.Current.IsEnabled) { continue }
            $br = $el.Current.BoundingRectangle
            if ($br.Width -lt $uia.ContextTabMinWidth -or $br.Width -gt $uia.ContextTabMaxWidth) { continue }
            if ($br.Height -lt $uia.ContextTabMinHeight -or $br.Height -gt $uia.ContextTabMaxHeight) { continue }
            $relY = $br.Top - $WinRect.Top
            if ($relY -ge $uia.TabBarYMin -and $relY -le $uia.TabBarYMax -and $br.Left -gt $xMin -and $br.Left -lt $xMax) {
                $cx = [int]($br.Left + $br.Width / 2)
                $cy = [int]($br.Top + $br.Height / 2)
                if ($seenX.Add([int]($cx / 25))) {
                    $nm = ($el.Current.Name -replace '\s+', ' ').Trim()
                    if ([string]::IsNullOrWhiteSpace($nm)) { $nm = "문맥탭_$($list.Count + 1)" }
                    [void]$list.Add([PSCustomObject]@{
                        Name = $nm; Left = [int]$br.Left; Right = [int]$br.Right
                        Top = [int]$br.Top; Bottom = [int]$br.Bottom; X = $cx; Y = $cy
                    })
                }
            }
        } catch {}
    }
    return ($list | Sort-Object X)
}

function Get-HwpRibbonControlSummary {
    param(
        [IntPtr]$Hwnd,
        [HwpCaptureNative+RECT]$WinRect,
        [hashtable]$Config
    )
    $uia = $Config.UIA
    $items = New-Object 'System.Collections.Generic.List[string]'
    $seen  = New-Object 'System.Collections.Generic.HashSet[string]'
    foreach ($el in (Get-AllUiaElements -Hwnd $Hwnd)) {
        try {
            $name = $el.Current.Name
            if ([string]::IsNullOrWhiteSpace($name)) { continue }
            $br = $el.Current.BoundingRectangle
            if ($br.Width -le 0 -or $br.Height -le 0) { continue }
            $relY = $br.Top - $WinRect.Top
            if ($relY -ge $uia.RibbonDumpYMin -and $relY -le $uia.RibbonDumpYMax) {
                $clean = ($name -replace '\s+', ' ').Trim()
                if ($clean.Length -gt 0 -and $seen.Add($clean)) {
                    [void]$items.Add($clean)
                }
            }
        } catch {}
    }
    return ($items -join ' | ')
}

function Find-HwpRibbonControls {
    param(
        [IntPtr]$Hwnd,
        [HwpCaptureNative+RECT]$WinRect,
        [hashtable]$Config,
        [string[]]$SkipNames
    )
    $uia  = $Config.UIA
    $btns = New-Object 'System.Collections.Generic.List[object]'
    $seen = New-Object 'System.Collections.Generic.HashSet[string]'
    $winW = $WinRect.Right - $WinRect.Left

    foreach ($el in (Get-AllUiaElements -Hwnd $Hwnd)) {
        try {
            if (-not $el.Current.IsEnabled) { continue }
            $name = $el.Current.Name
            if ([string]::IsNullOrWhiteSpace($name)) { continue }
            $clean = ($name -replace '\s+', ' ').Trim()
            if ($clean.Length -gt $uia.MaxControlNameLength -or $SkipNames -contains $clean) { continue }

            $ct = $el.Current.ControlType.ProgrammaticName
            if ($ct -notin $uia.RibbonControlTypes) { continue }

            $br = $el.Current.BoundingRectangle
            if ($br.Width -lt $uia.MinButtonSize -or $br.Height -lt $uia.MinButtonSize -or $br.Width -gt $uia.MaxButtonWidth) { continue }

            $relY = $br.Top - $WinRect.Top
            $relX = $br.Left - $WinRect.Left
            if ($relY -ge $uia.RibbonControlYMin -and $relY -le $uia.RibbonControlYMax -and $relX -ge 5 -and $relX -lt ($winW - 30)) {
                $cx = [int]($br.Left + $br.Width / 2)
                $cy = [int]($br.Top + $br.Height / 2)
                $bucket = "$([int]($cx / $uia.DedupeBucketPx))_$([int]($cy / $uia.DedupeBucketPx))"
                if ($seen.Add($bucket)) {
                    [void]$btns.Add([PSCustomObject]@{
                        Name   = $clean; Type = $ct; X = $cx; Y = $cy
                        Left   = [int]$br.Left; Right = [int]$br.Right
                        Top    = [int]$br.Top;  Bottom = [int]$br.Bottom
                    })
                }
            }
        } catch {}
    }
    return ($btns | Sort-Object X, Y)
}

function Invoke-CrawlHwpTab {
    param(
        [IntPtr]$Hwnd,
        [HwpCaptureNative+RECT]$WinRect,
        [hashtable]$Config,
        [string]$CapExe,
        [string]$OutRoot,
        [string]$FolderName,
        $TabInfo,
        [bool]$CaptureDropdown = $true,
        [string[]]$SkipNames = $Config.Crawl.RibbonSkipNames,
        [switch]$CleanFolder,
        [switch]$WriteToolLog
    )
    $delays = $Config.DelaysMs
    $crawl  = $Config.Crawl
    $tabDir = Join-Path $OutRoot $FolderName
    if ($CleanFolder -and (Test-Path $tabDir)) {
        Remove-Item -Path $tabDir -Recurse -Force -ErrorAction SilentlyContinue
    }
    New-Item -ItemType Directory -Force -Path $tabDir | Out-Null

    Write-Host ""
    Write-Host "==========================================" -ForegroundColor Yellow
    Write-Host "CRAWLING TAB: $($TabInfo.Name) -> $FolderName" -ForegroundColor Yellow
    Write-Host "==========================================" -ForegroundColor Yellow

    Invoke-HwpClick -Hwnd $Hwnd -X $TabInfo.X -Y $TabInfo.Y
    Start-Sleep -Milliseconds ([int]$delays.AfterCrawlTab)
    Invoke-WinCapture -CapExe $CapExe -Hwnd $Hwnd -FilePath (Join-Path $tabDir '00_ribbon.png') -Mode 'wgc' -FallbackMode 'mon'

    if ($CaptureDropdown) {
        $arrowX = [Math]::Min($TabInfo.Right - 6, $TabInfo.X + 26)
        Invoke-HwpClick -Hwnd $Hwnd -X $arrowX -Y $TabInfo.Y
        Start-Sleep -Milliseconds ([int]$delays.AfterDropdown)
        Invoke-WinCapture -CapExe $CapExe -Hwnd $Hwnd -FilePath (Join-Path $tabDir '00_tab_dropdown.png') -Mode 'mon' -FallbackMode 'mon'
        Invoke-DismissHwpPopups -MainHwnd $Hwnd -Config $Config -ExitEditMode $false
        [HwpCaptureNative]::ClickAt($TabInfo.X, $TabInfo.Y, 70, 50)
        Start-Sleep -Milliseconds ([int]$delays.AfterTabRestore)
    }

    $buttons = Find-HwpRibbonControls -Hwnd $Hwnd -WinRect $WinRect -Config $Config -SkipNames $SkipNames
    Write-Host "  Found $($buttons.Count) enabled ribbon controls." -ForegroundColor Cyan

    $logLines = New-Object 'System.Collections.Generic.List[string]'
    [void]$logLines.Add("TAB: $($TabInfo.Name) | Controls: $($buttons.Count)")

    $idx = 1
    foreach ($b in $buttons) {
        $safe  = Get-SafeFileSegment -Name $b.Name
        $fname = "{0:D2}_{1}.png" -f $idx, $safe
        $fpath = Join-Path $tabDir $fname
        Write-Host ("  [{0:D2}/{1:D2}] {2} ({3}) at ({4},{5})" -f $idx, $buttons.Count, $b.Name, $b.Type, $b.X, $b.Y)
        [void]$logLines.Add(("{0:D2} | {1} | {2} | {3}" -f $idx, $b.Name, $b.Type, $fname))

        Set-HwpForeground -Hwnd $Hwnd
        try {
            [HwpCaptureNative]::ClickAt($b.X, $b.Y, 70, 50)
            Start-Sleep -Milliseconds ([int]$delays.AfterToolClick)
            Invoke-WinCapture -CapExe $CapExe -Hwnd $Hwnd -FilePath $fpath -Mode 'mon' -FallbackMode 'mon'

            $isEditMode = ($crawl.EditModeTools -contains $b.Name)
            Invoke-DismissHwpPopups -MainHwnd $Hwnd -Config $Config -ExitEditMode $isEditMode

            if ($b.Type -eq 'ControlType.CheckBox' -or $b.Name -in $crawl.CheckboxExtraRestore) {
                Invoke-HwpClick -Hwnd $Hwnd -X $b.X -Y $b.Y
                Start-Sleep -Milliseconds ([int]$delays.AfterDismiss)
            }

            Invoke-HwpClick -Hwnd $Hwnd -X $TabInfo.X -Y $TabInfo.Y
            Start-Sleep -Milliseconds ([int]$delays.AfterDismiss)
        } catch {
            Write-Warning "  Tool '$($b.Name)' failed: $($_.Exception.Message)"
            Invoke-DismissHwpPopups -MainHwnd $Hwnd -Config $Config -ExitEditMode $true
        }
        $idx++
    }

    if ($WriteToolLog) {
        $logLines | Out-File -FilePath (Join-Path $tabDir 'tools_list.txt') -Encoding UTF8
    }
}

Export-ModuleMember -Function @(
    'Get-HwpCaptureConfig',
    'Resolve-HwpCapturePaths',
    'Initialize-CaptureEnvironment',
    'Get-SafeFileSegment',
    'Get-HwpProcessIdSet',
    'Set-HwpForeground',
    'Invoke-HwpClick',
    'Invoke-KeySequence',
    'Invoke-WinCapture',
    'Invoke-DismissHwpPopups',
    'Start-HwpDocumentSession',
    'Stop-HwpDocumentSession',
    'Find-HwpTopTabs',
    'Find-HwpContextualTabs',
    'Get-HwpRibbonControlSummary',
    'Find-HwpRibbonControls',
    'Invoke-CrawlHwpTab'
)
