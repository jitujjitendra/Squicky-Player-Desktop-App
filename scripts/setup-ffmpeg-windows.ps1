# setup-ffmpeg-windows.ps1
# Squicky Player Desktop - FFmpeg Development Libraries Setup for Windows
# This script downloads and configures FFmpeg development libraries required for building.

param(
    [string]$InstallDir = "C:\ffmpeg",
    [switch]$Force
)

$ErrorActionPreference = "Stop"

Write-Host "============================================" -ForegroundColor Cyan
Write-Host "  Squicky Player - FFmpeg Setup (Windows)" -ForegroundColor Cyan
Write-Host "============================================" -ForegroundColor Cyan
Write-Host ""

# Check if already installed
if ((Test-Path "$InstallDir\lib\avcodec.lib") -and -not $Force) {
    Write-Host "FFmpeg development libraries already found at $InstallDir" -ForegroundColor Green
    Write-Host "Use -Force to reinstall." -ForegroundColor Yellow
    exit 0
}

# Configuration
$FFmpegVersion = "6.1"
$DownloadUrl = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-n${FFmpegVersion}-latest-win64-gpl-shared.zip"
$TempDir = "$env:TEMP\ffmpeg-setup"
$ZipFile = "$TempDir\ffmpeg.zip"

Write-Host "FFmpeg Version: $FFmpegVersion" -ForegroundColor White
Write-Host "Install Directory: $InstallDir" -ForegroundColor White
Write-Host "Download URL: $DownloadUrl" -ForegroundColor White
Write-Host ""

# Create temp directory
if (-not (Test-Path $TempDir)) {
    New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
}

# Download FFmpeg
Write-Host "Downloading FFmpeg shared build..." -ForegroundColor Yellow
try {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    $ProgressPreference = 'SilentlyContinue'
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $ZipFile -UseBasicParsing
    Write-Host "Download complete." -ForegroundColor Green
} catch {
    Write-Host "ERROR: Failed to download FFmpeg." -ForegroundColor Red
    Write-Host "Please download manually from:" -ForegroundColor Yellow
    Write-Host "  https://github.com/BtbN/FFmpeg-Builds/releases" -ForegroundColor White
    Write-Host ""
    Write-Host "Look for: ffmpeg-n${FFmpegVersion}-latest-win64-gpl-shared.zip" -ForegroundColor White
    exit 1
}

# Extract
Write-Host "Extracting FFmpeg..." -ForegroundColor Yellow
if (Test-Path "$TempDir\extracted") {
    Remove-Item -Recurse -Force "$TempDir\extracted"
}
Expand-Archive -Path $ZipFile -DestinationPath "$TempDir\extracted" -Force

# Find extracted directory (name varies)
$ExtractedDir = Get-ChildItem "$TempDir\extracted" -Directory | Select-Object -First 1

if (-not $ExtractedDir) {
    Write-Host "ERROR: Could not find extracted FFmpeg directory." -ForegroundColor Red
    exit 1
}

# Install to target directory
Write-Host "Installing to $InstallDir..." -ForegroundColor Yellow
if (Test-Path $InstallDir) {
    Remove-Item -Recurse -Force $InstallDir
}
Copy-Item -Path $ExtractedDir.FullName -Destination $InstallDir -Recurse

# Set environment variables
Write-Host "Setting environment variables..." -ForegroundColor Yellow

# Set FFMPEG_DIR for the current user
[Environment]::SetEnvironmentVariable("FFMPEG_DIR", $InstallDir, [EnvironmentVariableTarget]::User)
$env:FFMPEG_DIR = $InstallDir

# Add bin to PATH if not already there
$CurrentPath = [Environment]::GetEnvironmentVariable("PATH", [EnvironmentVariableTarget]::User)
$BinDir = "$InstallDir\bin"
if ($CurrentPath -notlike "*$BinDir*") {
    [Environment]::SetEnvironmentVariable("PATH", "$CurrentPath;$BinDir", [EnvironmentVariableTarget]::User)
    $env:PATH = "$env:PATH;$BinDir"
    Write-Host "Added $BinDir to PATH" -ForegroundColor Green
}

# Cleanup temp files
Write-Host "Cleaning up temporary files..." -ForegroundColor Yellow
Remove-Item -Recurse -Force $TempDir -ErrorAction SilentlyContinue

# Verify installation
Write-Host ""
Write-Host "Verifying installation..." -ForegroundColor Yellow

$RequiredLibs = @("avcodec", "avformat", "avutil", "avfilter", "swscale", "swresample")
$AllFound = $true

foreach ($lib in $RequiredLibs) {
    $libPath = "$InstallDir\lib\$lib.lib"
    if (Test-Path $libPath) {
        Write-Host "  [OK] $lib.lib" -ForegroundColor Green
    } else {
        # Try alternate naming
        $altPath = Get-ChildItem "$InstallDir\lib" -Filter "*$lib*" -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($altPath) {
            Write-Host "  [OK] $($altPath.Name)" -ForegroundColor Green
        } else {
            Write-Host "  [MISSING] $lib" -ForegroundColor Red
            $AllFound = $false
        }
    }
}

Write-Host ""
if ($AllFound) {
    Write-Host "============================================" -ForegroundColor Green
    Write-Host "  FFmpeg setup complete!" -ForegroundColor Green
    Write-Host "============================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Environment variables set:" -ForegroundColor White
    Write-Host "  FFMPEG_DIR = $InstallDir" -ForegroundColor White
    Write-Host "  PATH += $InstallDir\bin" -ForegroundColor White
    Write-Host ""
    Write-Host "You can now build Squicky Player:" -ForegroundColor Cyan
    Write-Host "  npm install" -ForegroundColor White
    Write-Host "  npm run tauri build" -ForegroundColor White
    Write-Host ""
    Write-Host "NOTE: You may need to restart your terminal" -ForegroundColor Yellow
    Write-Host "      for environment changes to take effect." -ForegroundColor Yellow
} else {
    Write-Host "WARNING: Some libraries were not found." -ForegroundColor Red
    Write-Host "The build may fail. Check the install directory:" -ForegroundColor Yellow
    Write-Host "  $InstallDir" -ForegroundColor White
    exit 1
}
