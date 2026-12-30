# LEHA Snap v1.3.4 - High-Accuracy Vietnamese OCR Installer (Tesseract 5 + tessdata_best)
# Copyright (c) 2026 Le Ha - Licensed under Apache License 2.0

$ErrorActionPreference = 'Stop'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

Write-Host "=========================================================" -ForegroundColor Cyan
Write-Host "  LEHA Snap v1.3.4 - Vietnamese OCR Setup (tessdata_best)" -ForegroundColor Cyan
Write-Host "=========================================================" -ForegroundColor Cyan
Write-Host ""

$ocrDir = Join-Path $env:LOCALAPPDATA "LEHA-Snap\ocr\tessdata"
New-Item -ItemType Directory -Force -Path $ocrDir | Out-Null

$tessPaths = @(
    "C:\Program Files\Tesseract-OCR\tesseract.exe",
    "C:\Program Files (x86)\Tesseract-OCR\tesseract.exe",
    (Join-Path $env:LOCALAPPDATA "Programs\Tesseract-OCR\tesseract.exe"),
    (Join-Path $env:LOCALAPPDATA "Tesseract-OCR\tesseract.exe")
)
$tessExe = $tessPaths | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $tessExe) {
    $cmd = Get-Command tesseract -ErrorAction SilentlyContinue
    if ($cmd) { $tessExe = $cmd.Source }
}

if (-not $tessExe) {
    Write-Host "[1/3] Installing Tesseract OCR 5 (UB-Mannheim)..." -ForegroundColor Yellow
    $wingetCmd = Get-Command winget -ErrorAction SilentlyContinue
    if ($wingetCmd) {
        try {
            & winget install -e --id UB-Mannheim.TesseractOCR --accept-package-agreements --accept-source-agreements --silent
        } catch {}
    }
    $tessExe = $tessPaths | Where-Object { Test-Path $_ } | Select-Object -First 1
    if (-not $tessExe) {
        Write-Host "       Downloading official UB-Mannheim Tesseract 5 installer directly..." -ForegroundColor Yellow
        $instUrl = "https://github.com/UB-Mannheim/tesseract/releases/download/v5.4.0.20240606/tesseract-ocr-w64-setup-5.4.0.20240606.exe"
        $instExe = Join-Path $env:TEMP "tesseract-ocr-w64-setup.exe"
        curl.exe -L --fail --progress-bar -o $instExe $instUrl
        if (Test-Path $instExe) {
            Start-Process -FilePath $instExe -ArgumentList "/S" -Wait
        }
        $tessExe = $tessPaths | Where-Object { Test-Path $_ } | Select-Object -First 1
    }
    if (-not $tessExe) {
        Write-Host "ERROR: Tesseract OCR was not detected. Please finish the UAC/installer prompt and re-run." -ForegroundColor Red
        Read-Host "Press Enter to exit"
        exit 1
    }
} else {
    Write-Host "[1/3] Found Tesseract OCR: $tessExe" -ForegroundColor Green
}

$models = @(
    @{ Name = "vie.traineddata"; Url = "https://github.com/tesseract-ocr/tessdata_best/raw/main/vie.traineddata" },
    @{ Name = "eng.traineddata"; Url = "https://github.com/tesseract-ocr/tessdata_best/raw/main/eng.traineddata" }
)
$step = 2
foreach ($m in $models) {
    $dst = Join-Path $ocrDir $m.Name
    if ((Test-Path $dst) -and ((Get-Item $dst).Length -gt 500000)) {
        Write-Host "[$step/3] Model already installed: $dst" -ForegroundColor Green
    } else {
        Write-Host "[$step/3] Downloading $($m.Name) (tessdata_best LSTM)..." -ForegroundColor Yellow
        curl.exe -L --fail --progress-bar -o $dst $m.Url
        if (-not (Test-Path $dst) -or (Get-Item $dst).Length -lt 500000) {
            Invoke-WebRequest -Uri $m.Url -OutFile $dst -UseBasicParsing
        }
        $mb = [math]::Round((Get-Item $dst).Length / 1MB, 2)
        Write-Host "       Installed: $dst ($mb MB)" -ForegroundColor Green
    }
    $step++
}

Write-Host ""
Write-Host "Verifying Tesseract version..." -ForegroundColor Cyan
& $tessExe --version | Select-Object -First 2
Write-Host ""
Write-Host "=========================================================" -ForegroundColor Green
Write-Host "  READY! Press Alt+O in LEHA Snap for accurate VI/EN OCR." -ForegroundColor Green
Write-Host "=========================================================" -ForegroundColor Green
Read-Host "Press Enter to close"
