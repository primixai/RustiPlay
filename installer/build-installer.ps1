# Builds dist\RustiPlay-Setup-<version>.exe
# The setup exe carries the app (RustiPlay.exe) and every tool the app needs
# (yt-dlp.exe, ffmpeg.exe, qjs.exe) as a zip payload appended to the file.
# Nothing else is needed on the target PC.
#
# Usage (from any folder):
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File installer\build-installer.ps1

$ErrorActionPreference = 'Stop'

$here = Split-Path -Parent $MyInvocation.MyCommand.Path
$root = Split-Path -Parent $here
$dist = Join-Path $root 'dist'
$vendor = Join-Path $here 'vendor'
$version = '1.0.0'

$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path $cargo)) { $cargo = 'cargo' }

Add-Type -AssemblyName System.IO.Compression.FileSystem

function Get-WebFile([string]$url, [string]$out) {
    try {
        Invoke-WebRequest -Uri $url -OutFile $out -UseBasicParsing
    } catch {
        & curl.exe -L --fail --retry 2 -o $out $url
    }
    if (-not (Test-Path $out)) { throw "Download failed: $url" }
}

function Ensure-Tool([string]$name, [string]$url, [long]$minSize, [string]$gzipUrl) {
    $out = Join-Path $vendor $name
    if ((Test-Path $out) -and ((Get-Item $out).Length -ge $minSize)) { return $out }
    Write-Host "Downloading $name..."
    if ($gzipUrl) {
        $gz = "$out.gz"
        Get-WebFile $gzipUrl $gz
        $in = [IO.File]::OpenRead($gz)
        $outF = [IO.File]::Create($out)
        try {
            $gzs = New-Object IO.Compression.GZipStream($in, [IO.Compression.CompressionMode]::Decompress)
            $gzs.CopyTo($outF)
            $gzs.Dispose()
        } finally {
            $outF.Dispose()
            $in.Dispose()
        }
        Remove-Item -Force $gz
    } else {
        Get-WebFile $url $out
    }
    if (-not (Test-Path $out) -or ((Get-Item $out).Length -lt $minSize)) { throw "Could not get $name" }
    return $out
}

# 1. Build the app (release). Cargo skips this when nothing changed.
Write-Host 'Building RustiPlay (release)...'
& $cargo build --release --manifest-path (Join-Path $root 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw 'cargo build (app) failed' }
$appExe = Join-Path $root 'target\release\rustiplay.exe'
if (-not (Test-Path $appExe)) { throw "App exe not found: $appExe" }

# 2. Build the setup app (release).
Write-Host 'Building RustiPlay Setup (release)...'
& $cargo build --release --manifest-path (Join-Path $here 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { throw 'cargo build (setup) failed' }
$setupExe = Join-Path $here 'target\release\rustiplay-setup.exe'
if (-not (Test-Path $setupExe)) { throw "Setup exe not found: $setupExe" }

# 3. Collect the payload files. They are kept in installer\vendor and are
#    downloaded once when they are missing.
New-Item -ItemType Directory -Force -Path $vendor | Out-Null
$ytdlp = Ensure-Tool 'yt-dlp.exe' 'https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe' 1000000 $null
$ffmpeg = Ensure-Tool 'ffmpeg.exe' $null 10000000 'https://github.com/eugeneware/ffmpeg-static/releases/latest/download/ffmpeg-win32-x64.gz'
$qjs = Ensure-Tool 'qjs.exe' 'https://github.com/quickjs-ng/quickjs/releases/download/v0.19.0/qjs-windows-x86_64.exe' 1000000 $null

New-Item -ItemType Directory -Force -Path $dist | Out-Null
$stage = Join-Path $dist 'payload'
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path $stage | Out-Null
Copy-Item $appExe (Join-Path $stage 'RustiPlay.exe')
Copy-Item $ytdlp (Join-Path $stage 'yt-dlp.exe')
Copy-Item $ffmpeg (Join-Path $stage 'ffmpeg.exe')
Copy-Item $qjs (Join-Path $stage 'qjs.exe')

# 4. Zip the payload with .NET (deflate, standard zip).
$zipPath = Join-Path $dist 'payload.zip'
if (Test-Path $zipPath) { Remove-Item -Force $zipPath }
[System.IO.Compression.ZipFile]::CreateFromDirectory($stage, $zipPath, [System.IO.Compression.CompressionLevel]::Optimal, $false)
Remove-Item -Recurse -Force $stage

# 5. Append the zip payload + footer to the setup exe:
#    [setup exe][zip bytes][zip length: 8 bytes little endian][RSPAYLOAD0000001]
$outPath = Join-Path $dist ("RustiPlay-Setup-{0}.exe" -f $version)
if (Test-Path $outPath) { Remove-Item -Force $outPath }
$out = [System.IO.File]::Create($outPath)
try {
    $setupBytes = [System.IO.File]::ReadAllBytes($setupExe)
    $out.Write($setupBytes, 0, $setupBytes.Length)
    $zipBytes = [System.IO.File]::ReadAllBytes($zipPath)
    $out.Write($zipBytes, 0, $zipBytes.Length)
    $lenBytes = [System.BitConverter]::GetBytes([System.UInt64]$zipBytes.Length)
    $out.Write($lenBytes, 0, $lenBytes.Length)
    $magic = [System.Text.Encoding]::ASCII.GetBytes('RSPAYLOAD0000001')
    $out.Write($magic, 0, $magic.Length)
} finally {
    $out.Close()
}
Remove-Item -Force $zipPath

# 6. Remove the raw setup exe. It has no payload, so it cannot install
#    RustiPlay. Leaving it around only causes confusion. Cargo creates it
#    again on the next build.
if (Test-Path $setupExe) { Remove-Item -Force $setupExe }

# 7. Check that the final setup carries the app files.
$verifyFile = Join-Path $dist 'verify.txt'
if (Test-Path $verifyFile) { Remove-Item -Force $verifyFile }
$proc = Start-Process -FilePath $outPath -ArgumentList @('--verify', ('"' + $verifyFile + '"')) -Wait -PassThru -WindowStyle Hidden
$verifyText = if (Test-Path $verifyFile) { Get-Content -Raw $verifyFile } else { '' }
Remove-Item -Force $verifyFile -ErrorAction SilentlyContinue
if ($proc.ExitCode -ne 0 -or $verifyText -notmatch 'RustiPlay\.exe=') { throw 'The setup file is missing the app files.' }

$sizeMb = [Math]::Round((Get-Item $outPath).Length / 1MB, 1)
Write-Host "Installer ready: $outPath ($sizeMb MB)"
