$ErrorActionPreference = "Stop"

$Repo = "rohitvaddepalli/leakguard"
$Target = "x86_64-pc-windows-msvc"
$Archive = "leakguard-$Target.zip"
$BaseUrl = "https://github.com/$Repo/releases/latest/download"
$InstallDir = if ($env:LEAKGUARD_INSTALL_DIR) { $env:LEAKGUARD_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "leakguard\bin" }

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("leakguard-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

try {
    $ArchivePath = Join-Path $TempDir $Archive
    $ShaPath = Join-Path $TempDir "$Archive.sha256"

    Write-Host "Downloading $Archive..."
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath
    Invoke-WebRequest -Uri "$BaseUrl/$Archive.sha256" -OutFile $ShaPath

    $ExpectedHash = ((Get-Content $ShaPath -Raw).Trim() -split '\s+')[0].ToLowerInvariant()
    $ActualHash = (Get-FileHash -Algorithm SHA256 $ArchivePath).Hash.ToLowerInvariant()
    if ($ExpectedHash -ne $ActualHash) {
        throw "Checksum mismatch! Expected $ExpectedHash, got $ActualHash"
    }

    $ExtractDir = Join-Path $TempDir "extract"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item (Join-Path $ExtractDir "leakguard.exe") (Join-Path $InstallDir "leakguard.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $PathParts = if ($UserPath) { $UserPath -split ';' } else { @() }
    if ($PathParts -notcontains $InstallDir) {
        $NewPath = if ([string]::IsNullOrWhiteSpace($UserPath)) { $InstallDir } else { "$UserPath;$InstallDir" }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        Write-Host "Added $InstallDir to your User PATH. Restart your terminal to use 'leakguard'."
    }

    Write-Host "Installed leakguard to $(Join-Path $InstallDir 'leakguard.exe')"
} finally {
    Remove-Item -Recurse -Force $TempDir -ErrorAction SilentlyContinue
}
