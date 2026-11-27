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
New-Item -ItemType Directory -Force -Path $paths.OutRoot | Out-Null

Write-Host "Capturing the 3 remaining tabs (쪽 full, 도구 full, 표 디자인) — ~35 seconds..." -ForegroundColor Green

$hwnd = [IntPtr]::Zero
try {
    $session = Start-HwpDocumentSession -HwpExe $paths.HwpExe -DocPath $paths.DocPath -Config $config -WindowMode 'Maximized'
    $hwnd = $session.Hwnd
    $winRect = $session.Rect
    $skip = $config.Crawl.Missing3SkipNames

    $tabs = (Find-HwpTopTabs -Hwnd $hwnd -WinRect $winRect -Config $config -WantedNames @('쪽', '도구')).Map

    if ($tabs.ContainsKey('쪽')) {
        Invoke-CrawlHwpTab -Hwnd $hwnd -WinRect $winRect -Config $config -CapExe $paths.CapExe -OutRoot $paths.OutRoot -FolderName '06_쪽' -TabInfo $tabs['쪽'] -CaptureDropdown $true -SkipNames $skip -CleanFolder
    }
    if ($tabs.ContainsKey('도구')) {
        Invoke-CrawlHwpTab -Hwnd $hwnd -WinRect $winRect -Config $config -CapExe $paths.CapExe -OutRoot $paths.OutRoot -FolderName '09_도구' -TabInfo $tabs['도구'] -CaptureDropdown $true -SkipNames $skip -CleanFolder
    }

    $ww = $winRect.Right - $winRect.Left
    $wh = $winRect.Bottom - $winRect.Top
    Invoke-HwpClick -Hwnd $hwnd -X ($winRect.Left + [int]($ww * $config.ClickRatios.TablePrimaryX)) -Y ($winRect.Top + [int]($wh * $config.ClickRatios.TablePrimaryY))
    Start-Sleep -Milliseconds ([int]$config.DelaysMs.AfterTableClick)

    if ($tabs.ContainsKey('도구')) {
        $tTools = $tabs['도구']
        $tblDesign = [PSCustomObject]@{ Name = '표 디자인'; Left = ($tTools.Right + 8); Right = ($tTools.Right + 58); X = ($tTools.Right + 32); Y = $tTools.Y }
        Invoke-CrawlHwpTab -Hwnd $hwnd -WinRect $winRect -Config $config -CapExe $paths.CapExe -OutRoot $paths.OutRoot -FolderName '11_표_디자인' -TabInfo $tblDesign -CaptureDropdown $false -SkipNames $skip -CleanFolder
    }

    Write-Host "ALL 3 REMAINING TABS CAPTURED!" -ForegroundColor Green
} finally {
    Stop-HwpDocumentSession -Hwnd $hwnd -Config $config
}
