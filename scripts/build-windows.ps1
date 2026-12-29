# LEHA Snap v1.3.1 - Automated Windows Release Builder
# Copyright (c) 2026 Le Ha | Apache License 2.0

$ErrorActionPreference = "Continue"

$AppName     = "LEHA Snap"
$AppVersion  = "1.3.1"
$OrigDir     = Split-Path -Parent $PSScriptRoot
$OrigProfile = $env:USERPROFILE
$OrigTemp    = $env:TEMP
$OrigTmp     = $env:TMP
$OrigPath    = $env:PATH

Write-Host "====================================================================" -ForegroundColor Cyan
Write-Host "  $AppName v$AppVersion - Automated Windows Release Builder" -ForegroundColor White
Write-Host "  Copyright (c) 2026 Le Ha  |  Apache License 2.0" -ForegroundColor Gray
Write-Host "====================================================================" -ForegroundColor Cyan
Write-Host ""

function Mirror-Dir {
    param(
        [string]$Src,
        [string]$Dst,
        [string[]]$ExcludeDirs = @()
    )
    if (-not (Test-Path -LiteralPath $Dst)) {
        New-Item -ItemType Directory -Force -Path $Dst | Out-Null
    }
    $argsList = @($Src, $Dst, "/MIR", "/MT:16", "/NFL", "/NDL", "/NJH", "/NJS", "/NC", "/NS", "/NP", "/R:2", "/W:1")
    if ($ExcludeDirs.Count -gt 0) {
        $argsList += "/XD"
        $argsList += $ExcludeDirs
    }
    & robocopy @argsList | Out-Null
    if ($LASTEXITCODE -ge 8) {
        throw "robocopy failed ($LASTEXITCODE) mirroring '$Src' to '$Dst'"
    }
}

function Resolve-ToolPath {
    param([string]$ToolName)
    $cmd = Get-Command $ToolName -ErrorAction SilentlyContinue
    if (-not $cmd) { return $null }
    $src = $cmd.Source
    $shim = [System.IO.Path]::ChangeExtension($src, ".shim")
    if (Test-Path -LiteralPath $shim) {
        foreach ($line in (Get-Content -LiteralPath $shim)) {
            if ($line -match '^\s*path\s*=\s*"?([^"]+)"?\s*$') {
                return $Matches[1].Trim()
            }
        }
    }
    return $src
}

# 1. Locate or install Rust toolchain
$cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
if (-not $cargoCmd -and (Test-Path -LiteralPath "$OrigProfile\.cargo\bin\cargo.exe")) {
    $env:PATH = "$OrigProfile\.cargo\bin;$env:PATH"
    $cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
}

if (-not $cargoCmd) {
    Write-Host "[1/6] Rust toolchain not found. Installing via winget / rustup..." -ForegroundColor Yellow
    if (Get-Command winget -ErrorAction SilentlyContinue) {
        & winget install -e --id Rustlang.Rustup --accept-package-agreements --accept-source-agreements
    } else {
        $installer = Join-Path $OrigTemp "rustup-init.exe"
        Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $installer
        & $installer -y --default-toolchain stable
    }
    $env:PATH = "$OrigProfile\.cargo\bin;$env:PATH"
    $cargoCmd = Get-Command cargo -ErrorAction SilentlyContinue
}

if (-not $cargoCmd) {
    Write-Host "ERROR: Cargo not found in PATH. Restart your terminal after installing Rust and re-run BUILD-WINDOWS.bat." -ForegroundColor Red
    exit 1
}

# 2. Prepare 100% physically space-free workspace (NO junctions)
$WorkRoot  = if (Test-Path -LiteralPath "C:\Users\Public") { "C:\Users\Public\LEHA_Snap_Work" } else { "$($env:SystemDrive)\LEHA_Snap_Work" }
$StageSrc  = Join-Path $WorkRoot "src_$AppVersion"
$TargetDir = Join-Path $WorkRoot "target"
$TmpDir    = Join-Path $WorkRoot "tmp"
$HomeDir   = Join-Path $WorkRoot "home"
$CargoDir  = Join-Path $WorkRoot "cargo"
$TcCache   = Join-Path $WorkRoot "toolchain"
$MgCache   = Join-Path $WorkRoot "mingw"

Write-Host "[2/6] Resolving real toolchain paths and eliminating spaces..." -ForegroundColor Cyan

$sysrootOut = (& rustc --print sysroot) | Select-Object -Last 1
$RealSysroot = if ($sysrootOut) { $sysrootOut.Trim() } else { "" }
if (-not $RealSysroot -or -not (Test-Path -LiteralPath $RealSysroot)) {
    Write-Host "ERROR: Could not determine Rust sysroot via 'rustc --print sysroot'." -ForegroundColor Red
    exit 1
}
Write-Host "      Detected sysroot : $RealSysroot"

$UseSysroot = $RealSysroot
if ($RealSysroot -match '\s') {
    Write-Host "      Sysroot contains spaces -> mirroring real copy to $TcCache ..." -ForegroundColor Yellow
    Mirror-Dir -Src $RealSysroot -Dst $TcCache
    $UseSysroot = $TcCache
}

$UseCargoExe = Join-Path $UseSysroot "bin\cargo.exe"
$UseRustcExe = Join-Path $UseSysroot "bin\rustc.exe"
if (-not (Test-Path -LiteralPath $UseCargoExe)) { $UseCargoExe = (Get-Command cargo).Source }
if (-not (Test-Path -LiteralPath $UseRustcExe)) { $UseRustcExe = (Get-Command rustc).Source }

# Locate MinGW GCC (for x86_64-pc-windows-gnu toolchains)
$RealGcc = Resolve-ToolPath "x86_64-w64-mingw32-gcc"
if (-not $RealGcc) { $RealGcc = Resolve-ToolPath "gcc" }
$ExtraBinDirs = @((Join-Path $UseSysroot "bin"))

if ($RealGcc) {
    Write-Host "      Detected GCC     : $RealGcc"
    $gccBinDir = Split-Path $RealGcc -Parent
    $isInsideSysroot = $RealGcc.StartsWith($RealSysroot, [System.StringComparison]::OrdinalIgnoreCase)
    if ($isInsideSysroot) {
        $relBin = $gccBinDir.Substring($RealSysroot.Length).TrimStart('\')
        $ExtraBinDirs += (Join-Path $UseSysroot $relBin)
    } elseif ($RealGcc -match '\s') {
        $mingwRoot = Split-Path $gccBinDir -Parent
        Write-Host "      MinGW contains spaces -> mirroring real copy to $MgCache ..." -ForegroundColor Yellow
        Mirror-Dir -Src $mingwRoot -Dst $MgCache
        $ExtraBinDirs += (Join-Path $MgCache "bin")
    } else {
        $ExtraBinDirs += $gccBinDir
    }
}

foreach ($d in @($TmpDir, $HomeDir, $CargoDir)) {
    if (Test-Path -LiteralPath $d) { Remove-Item -LiteralPath $d -Recurse -Force -ErrorAction SilentlyContinue }
    New-Item -ItemType Directory -Force -Path $d | Out-Null
}
if (Test-Path -LiteralPath $StageSrc) { Remove-Item -LiteralPath $StageSrc -Recurse -Force -ErrorAction SilentlyContinue }
Mirror-Dir -Src $OrigDir -Dst $StageSrc -ExcludeDirs @("target", "dist", ".git")

# Build sanitized PATH excluding spaced user profile entries
$cleanPathParts = @()
foreach ($b in $ExtraBinDirs) {
    if ($b -and (Test-Path -LiteralPath $b) -and ($cleanPathParts -notcontains $b)) {
        $cleanPathParts += $b
    }
}
foreach ($p in ($OrigPath -split ';')) {
    if (-not $p) { continue }
    if ($OrigProfile -match '\s' -and $p.IndexOf($OrigProfile, [System.StringComparison]::OrdinalIgnoreCase) -ge 0) {
        continue
    }
    if ($cleanPathParts -notcontains $p) {
        $cleanPathParts += $p
    }
}

$env:PATH             = ($cleanPathParts -join ';')
$env:RUSTC            = $UseRustcExe
$env:CARGO_HOME       = $CargoDir
$env:CARGO_TARGET_DIR = $TargetDir
$env:TEMP             = $TmpDir
$env:TMP              = $TmpDir
$env:TMPDIR           = $TmpDir
$env:HOME             = $HomeDir
$env:USERPROFILE      = $HomeDir

foreach ($clearVar in @("RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "LIBRARY_PATH", "LD_LIBRARY_PATH", "GCC_EXEC_PREFIX", "C_INCLUDE_PATH", "CPLUS_INCLUDE_PATH", "CPATH")) {
    Remove-Item "Env:$clearVar" -ErrorAction SilentlyContinue
}

Write-Host "      Active RUSTC     : $env:RUSTC"
Write-Host "      Active Workspace : $StageSrc"
Write-Host ""

Push-Location $StageSrc
try {
    Write-Host "[3/6] Running Rust unit tests..." -ForegroundColor Cyan
    & $UseCargoExe test
    if ($LASTEXITCODE -ne 0) {
        Write-Host ""
        Write-Host "ERROR: Unit tests failed! Linker diagnostics:" -ForegroundColor Red
        & $UseRustcExe --version --verbose
        & $UseRustcExe --print sysroot
        $activeGcc = Get-Command x86_64-w64-mingw32-gcc -ErrorAction SilentlyContinue
        if ($activeGcc) { Write-Host "Active GCC: $($activeGcc.Source)" }
        exit 1
    }

    Write-Host ""
    Write-Host "[4/6] Building optimized release binary (leha-snap.exe)..." -ForegroundColor Cyan
    & $UseCargoExe build --release
    if ($LASTEXITCODE -ne 0) {
        Write-Host "ERROR: Release build failed!" -ForegroundColor Red
        exit 1
    }

    $BuiltExe = Join-Path $TargetDir "release\leha-snap.exe"
    if (-not (Test-Path -LiteralPath $BuiltExe)) {
        Write-Host "ERROR: Expected binary not found at $BuiltExe" -ForegroundColor Red
        exit 1
    }
    $exeSizeKB = [Math]::Round((Get-Item -LiteralPath $BuiltExe).Length / 1KB, 1)
    Write-Host "      Built leha-snap.exe successfully ($exeSizeKB KB)!" -ForegroundColor Green

    # Restore original environment before packaging / Inno Setup
    $env:USERPROFILE = $OrigProfile
    $env:TEMP        = $OrigTemp
    $env:TMP         = $OrigTmp
    $env:PATH        = $OrigPath

    $OutDist = Join-Path $OrigDir "dist"
    if (-not (Test-Path -LiteralPath $OutDist)) { New-Item -ItemType Directory -Force -Path $OutDist | Out-Null }

    $PortStage = Join-Path $WorkRoot "portable_stage"
    if (Test-Path -LiteralPath $PortStage) { Remove-Item -LiteralPath $PortStage -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $PortStage | Out-Null

    Copy-Item -LiteralPath $BuiltExe -Destination (Join-Path $OutDist "leha-snap-$AppVersion-unsigned.exe") -Force
    Copy-Item -LiteralPath $BuiltExe -Destination (Join-Path $PortStage "leha-snap.exe") -Force
    foreach ($f in @("LEHA-Snap-Studio.html", "README.md", "CHANGELOG.md", "LICENSE", "NOTICE")) {
        Copy-Item -LiteralPath (Join-Path $StageSrc $f) -Destination $PortStage -Force
    }

    Write-Host "[5/6] Packaging Portable ZIP and Setup EXE (unsigned)..." -ForegroundColor Cyan
    $PortZip = Join-Path $OutDist "LEHA-Snap-$AppVersion-portable-unsigned.zip"
    Compress-Archive -Path (Join-Path $PortStage "*") -DestinationPath $PortZip -Force

    # Stage release binary where installer/leha-snap.iss expects ..\target\release\leha-snap.exe
    $IssRelDir = Join-Path $StageSrc "target\release"
    New-Item -ItemType Directory -Force -Path $IssRelDir | Out-Null
    Copy-Item -LiteralPath $BuiltExe -Destination (Join-Path $IssRelDir "leha-snap.exe") -Force

    $IsccCandidates = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
    )
    $IsccBin = $IsccCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1

    if (-not $IsccBin -and (Get-Command winget -ErrorAction SilentlyContinue)) {
        Write-Host "      Installing Inno Setup 6 via winget to create Setup EXE..." -ForegroundColor Yellow
        & winget install -e --id JRSoftware.InnoSetup --accept-package-agreements --accept-source-agreements | Out-Null
        $IsccBin = $IsccCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }

    if ($IsccBin) {
        & $IsccBin "/DMyAppVersion=$AppVersion" "/O$OutDist" (Join-Path $StageSrc "installer\leha-snap.iss")
        if ($LASTEXITCODE -ne 0) {
            Write-Host "WARNING: Inno Setup returned exit code $LASTEXITCODE. Portable EXE & ZIP are ready." -ForegroundColor Yellow
        }
    } else {
        Write-Host "WARNING: Inno Setup 6 not found. Portable EXE & ZIP were built cleanly." -ForegroundColor Yellow
    }

    Write-Host "[6/6] Generating dist\SHA256SUMS.txt..." -ForegroundColor Cyan
    $sumLines = Get-ChildItem -LiteralPath $OutDist -File |
        Where-Object { $_.Name -ne "SHA256SUMS.txt" } |
        Sort-Object Name |
        ForEach-Object {
            $h = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLower()
            "$h  $($_.Name)"
        }
    Set-Content -LiteralPath (Join-Path $OutDist "SHA256SUMS.txt") -Value $sumLines -Encoding UTF8

    Write-Host ""
    Write-Host "====================================================================" -ForegroundColor Green
    Write-Host "  BUILD COMPLETE! Output files in .\dist\:" -ForegroundColor Green
    Write-Host "  NOTE: Binaries are UNSIGNED unless signed with a code-signing cert." -ForegroundColor Yellow
    Write-Host "====================================================================" -ForegroundColor Green
    Get-ChildItem -LiteralPath $OutDist -File | Format-Table Name, @{N='KB';E={[Math]::Round($_.Length/1KB,1)}} -AutoSize
}
finally {
    Pop-Location
    foreach ($d in @($StageSrc, $TmpDir, $HomeDir, $CargoDir, (Join-Path $WorkRoot "portable_stage"))) {
        if (Test-Path -LiteralPath $d) { Remove-Item -LiteralPath $d -Recurse -Force -ErrorAction SilentlyContinue }
    }
}
exit 0
