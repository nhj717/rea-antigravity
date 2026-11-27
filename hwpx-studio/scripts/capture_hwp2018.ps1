[CmdletBinding()]
param(
    [string]$HwpExe,
    [string]$DocPath,
    [string]$RefDir,
    [string]$CapExe,
    [string]$ConfigPath
)

$ErrorActionPreference = 'Stop'
Import-Module (Join-Path $PSScriptRoot 'lib\HwpCaptureCommon.psm1') -Force

$config = Get-HwpCaptureConfig -ConfigPath $ConfigPath
$paths  = Resolve-HwpCapturePaths -Config $config -HwpExe $HwpExe -DocPath $DocPath -RefDir $RefDir -CapExe $CapExe

Write-Host "=== 야채한글 Reference Capture for Original 한글 2018 ===" -ForegroundColor Cyan
Initialize-CaptureEnvironment -WarningLauncherHint 'capture_hwp2018.bat'

New-Item -ItemType Directory -Force -Path $paths.RefDir | Out-Null
Get-ChildItem -Path $paths.RefDir -Filter '*.png' -ErrorAction SilentlyContinue | Remove-Item -Force -ErrorAction SilentlyContinue

Write-Host "Launching 한글 2018 with sample.hwpx... (please don't move mouse for ~25 seconds)" -ForegroundColor Yellow

$hwnd = [IntPtr]::Zero
try {
    $session = Start-HwpDocumentSession -HwpExe $paths.HwpExe -DocPath $paths.DocPath -Config $config -WindowMode 'Centered'
    $hwnd = $session.Hwnd
    $winRect = $session.Rect
    $ww = $winRect.Right - $winRect.Left
    $wh = $winRect.Bottom - $winRect.Top
    Write-Host "Window positioned at ($($winRect.Left), $($winRect.Top)) -> ${ww}x${wh}"

    $foundMap = (Find-HwpTopTabs -Hwnd $hwnd -WinRect $winRect -Config $config -WantedNames $config.Crawl.MenuTabNames).Map
    $uiaReport = New-Object 'System.Collections.Generic.List[string]'

    foreach ($t in $config.Crawl.TabTargets) {
        if ($foundMap.ContainsKey($t.Key)) {
            Write-Host "[Tab] $($t.Key) -> $($t.File)" -ForegroundColor Green
            Invoke-HwpClick -Hwnd $hwnd -X $foundMap[$t.Key].X -Y $foundMap[$t.Key].Y -MoveSettleMs 90 -PressHoldMs 60
            Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTabClick)
            $toolsLine = Get-HwpRibbonControlSummary -Hwnd $hwnd -WinRect $winRect -Config $config
            [void]$uiaReport.Add("TAB [$($t.Key)]: $toolsLine")
            Invoke-WinCapture -CapExe $paths.CapExe -Hwnd $hwnd -FilePath (Join-Path $paths.RefDir $t.File) -Mode 'wgc' -FallbackMode 'auto' -VerboseOutput
        } else {
            Write-Warning "Tab not found: $($t.Key)"
        }
    }

    # Click inside the sample table to reveal contextual '표' tab
    Write-Host "[Tab] Clicking inside table to reveal contextual 표 tab..." -ForegroundColor Green
    $ratios = $config.ClickRatios
    Invoke-HwpClick -Hwnd $hwnd -X ($winRect.Left + [int]($ww * $ratios.TablePrimaryX)) -Y ($winRect.Top + [int]($wh * $ratios.TablePrimaryY)) -MoveSettleMs 90 -PressHoldMs 60
    Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTableClick)
    $tableMap = (Find-HwpTopTabs -Hwnd $hwnd -WinRect $winRect -Config $config -WantedNames @('표')).Map
    if (-not $tableMap.ContainsKey('표')) {
        Invoke-HwpClick -Hwnd $hwnd -X ($winRect.Left + [int]($ww * $ratios.TableFallbackX)) -Y ($winRect.Top + [int]($wh * $ratios.TableFallbackY)) -MoveSettleMs 90 -PressHoldMs 60
        Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTableClick)
        $tableMap = (Find-HwpTopTabs -Hwnd $hwnd -WinRect $winRect -Config $config -WantedNames @('표')).Map
    }
    if ($tableMap.ContainsKey('표')) {
        Invoke-HwpClick -Hwnd $hwnd -X $tableMap['표'].X -Y $tableMap['표'].Y -MoveSettleMs 90 -PressHoldMs 60
        Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTabClick)
        $toolsLine = Get-HwpRibbonControlSummary -Hwnd $hwnd -WinRect $winRect -Config $config
        [void]$uiaReport.Add("TAB [표]: $toolsLine")
        Invoke-WinCapture -CapExe $paths.CapExe -Hwnd $hwnd -FilePath (Join-Path $paths.RefDir '11_tab_table.png') -Mode 'wgc' -FallbackMode 'auto' -VerboseOutput
    } else {
        Write-Warning "Contextual 표 tab was not detected."
    }

    # Capture '파일' dropdown menu
    if ($foundMap.ContainsKey('파일')) {
        Write-Host "[Tab] 파일 -> 01_tab_file.png" -ForegroundColor Green
        Invoke-HwpClick -Hwnd $hwnd -X $foundMap['파일'].X -Y $foundMap['파일'].Y -MoveSettleMs 90 -PressHoldMs 60
        Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterFileMenu)
        Invoke-WinCapture -CapExe $paths.CapExe -Hwnd $hwnd -FilePath (Join-Path $paths.RefDir '01_tab_file.png') -Mode 'mon' -FallbackMode 'auto' -VerboseOutput
        [HwpCaptureNative]::TapKey(0x1B, 45, 60); Start-Sleep -Milliseconds 250
        [HwpCaptureNative]::TapKey(0x1B, 45, 60); Start-Sleep -Milliseconds 350
    }

    # Click inside normal body text before opening tool dialogs
    Invoke-HwpClick -Hwnd $hwnd -X ($winRect.Left + [int]($ww * $ratios.BodyX)) -Y ($winRect.Top + [int]($wh * $ratios.BodyY)) -MoveSettleMs 90 -PressHoldMs 60
    Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterBodyClick)

    foreach ($job in $config.Dialogs) {
        Write-Host "[Dialog] $($job.Name) -> $($job.File)" -ForegroundColor Cyan
        Set-HwpForeground -Hwnd $hwnd
        Invoke-KeySequence -Steps $job.Steps
        Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterDialogOpen)
        Invoke-WinCapture -CapExe $paths.CapExe -Hwnd $hwnd -FilePath (Join-Path $paths.RefDir $job.File) -Mode 'mon' -FallbackMode 'auto' -VerboseOutput
        [HwpCaptureNative]::TapKey(0x1B, 45, 60); Start-Sleep -Milliseconds 250
        [HwpCaptureNative]::TapKey(0x1B, 45, 60); Start-Sleep -Milliseconds 350
    }

    $uiaReport | Out-File -FilePath (Join-Path $paths.RefDir 'hwp2018_uia_inventory.txt') -Encoding UTF8
    $count = (Get-ChildItem $paths.RefDir -Filter '*.png').Count
    Write-Host ""
    Write-Host "SUCCESS! Captured $count PNGs + UIA inventory into:" -ForegroundColor Green
    Write-Host "  $($paths.RefDir)" -ForegroundColor White
} finally {
    Stop-HwpDocumentSession -Hwnd $hwnd -Config $config
}
