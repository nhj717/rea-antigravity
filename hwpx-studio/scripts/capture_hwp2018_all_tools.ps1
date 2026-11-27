[CmdletBinding()]
param(
    [string]$HwpExe,
    [string]$DocPath,
    [string]$OutRoot,
    [string]$CapExe,
    [string]$ConfigPath
)

$ErrorActionPreference = 'Stop'
Import-Module (Join-Path $PSScriptRoot 'lib\HwpCaptureCommon.psm1') -Force

$config = Get-HwpCaptureConfig -ConfigPath $ConfigPath
$paths  = Resolve-HwpCapturePaths -Config $config -HwpExe $HwpExe -DocPath $DocPath -OutRoot $OutRoot -CapExe $CapExe

Write-Host "=== EXHAUSTIVE 한글 2018 ALL-TABS & ALL-TOOLS CRAWLER ===" -ForegroundColor Cyan
Initialize-CaptureEnvironment -WarningLauncherHint 'capture_hwp2018_all_tools.bat'

if (Test-Path $paths.OutRoot) { Remove-Item -Path $paths.OutRoot -Recurse -Force -ErrorAction SilentlyContinue }
New-Item -ItemType Directory -Force -Path $paths.OutRoot | Out-Null
try { Start-Transcript -Path (Join-Path $paths.OutRoot 'crawler.log') -Force | Out-Null } catch {}

Write-Host "Launching 한글 2018 maximized with sample.hwpx..." -ForegroundColor Green
Write-Host "Please keep hands off mouse/keyboard until finished (~90-120 seconds)." -ForegroundColor Yellow

$hwnd = [IntPtr]::Zero
try {
    $session = Start-HwpDocumentSession -HwpExe $paths.HwpExe -DocPath $paths.DocPath -Config $config -WindowMode 'Maximized'
    $hwnd = $session.Hwnd
    $winRect = $session.Rect
    Write-Host "Maximized RECT: ($($winRect.Left), $($winRect.Top))..($($winRect.Right), $($winRect.Bottom))"

    $tabMap = @{}
    for ($tryTab = 0; $tryTab -lt 5; $tryTab++) {
        $tabMap = (Find-HwpTopTabs -Hwnd $hwnd -WinRect $winRect -Config $config).Map
        if ($tabMap.Count -ge 6) { break }
        Write-Host "Waiting for top tabs (found $($tabMap.Count))..." -ForegroundColor DarkYellow
        Invoke-DismissHwpPopups -MainHwnd $hwnd -Config $config -ExitEditMode $false
        Start-Sleep -Seconds 1
    }
    Write-Host "Detected top tabs ($($tabMap.Count)): $(($tabMap.Keys | Sort-Object) -join ', ')" -ForegroundColor Cyan

    # 1. File tab dropdown
    if ($tabMap.ContainsKey('파일')) {
        $fDir = Join-Path $paths.OutRoot '01_파일'
        New-Item -ItemType Directory -Force -Path $fDir | Out-Null
        Write-Host "CRAWLING TAB: 파일 -> 01_파일" -ForegroundColor Yellow
        Invoke-HwpClick -Hwnd $hwnd -X $tabMap['파일'].X -Y $tabMap['파일'].Y
        Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTabClick)
        Invoke-WinCapture -CapExe $paths.CapExe -Hwnd $hwnd -FilePath (Join-Path $fDir '00_file_menu.png') -Mode 'mon' -FallbackMode 'mon'
        Invoke-DismissHwpPopups -MainHwnd $hwnd -Config $config -ExitEditMode $false
    }

    # 2. All standard ribbon tabs
    foreach ($st in $config.Crawl.StandardTabs) {
        if ($tabMap.ContainsKey($st.Key)) {
            Invoke-CrawlHwpTab -Hwnd $hwnd -WinRect $winRect -Config $config -CapExe $paths.CapExe -OutRoot $paths.OutRoot -FolderName $st.Folder -TabInfo $tabMap[$st.Key] -CaptureDropdown $true -WriteToolLog
        } else {
            Write-Warning "Standard tab not found: $($st.Key)"
        }
    }

    # 3. Contextual Table tabs activated by clicking inside the sample table
    Write-Host ""
    Write-Host "Activating contextual Table tabs (clicking inside table)..." -ForegroundColor Magenta
    $ww = $winRect.Right - $winRect.Left
    $wh = $winRect.Bottom - $winRect.Top
    Invoke-HwpClick -Hwnd $hwnd -X ($winRect.Left + [int]($ww * $config.ClickRatios.TablePrimaryX)) -Y ($winRect.Top + [int]($wh * $config.ClickRatios.TablePrimaryY))
    Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTableClick)

    $doGuRight = if ($tabMap.ContainsKey('도구')) { $tabMap['도구'].Right } else { $winRect.Left + 760 }
    $ctxTabs = Find-HwpContextualTabs -Hwnd $hwnd -WinRect $winRect -Config $config -AfterX $doGuRight
    $ctxIdx = 10
    foreach ($ct in $ctxTabs) {
        $folder = "{0:D2}_{1}" -f $ctxIdx, (Get-SafeFileSegment -Name $ct.Name)
        Invoke-CrawlHwpTab -Hwnd $hwnd -WinRect $winRect -Config $config -CapExe $paths.CapExe -OutRoot $paths.OutRoot -FolderName $folder -TabInfo $ct -CaptureDropdown $false -WriteToolLog
        $ctxIdx++
    }

    $totalPng = (Get-ChildItem -Path $paths.OutRoot -Recurse -Filter '*.png').Count
    Write-Host ""
    Write-Host "========================================================" -ForegroundColor Green
    Write-Host "ALL DONE! Captured $totalPng total PNGs across all tabs!" -ForegroundColor Green
    Write-Host "Saved under: $($paths.OutRoot)" -ForegroundColor White
    Write-Host "========================================================" -ForegroundColor Green
} finally {
    Stop-HwpDocumentSession -Hwnd $hwnd -Config $config
    try { Stop-Transcript | Out-Null } catch {}
}
