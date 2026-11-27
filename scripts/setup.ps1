# Downloads stay local and ignored. No global PATH/default toolchain changes.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$toolsDir = Join-Path $root '.tools'
New-Item -ItemType Directory -Force $toolsDir | Out-Null
function Get-CheckedArchive([string]$Url, [string]$File, [string]$Hash) {
    if (-not (Test-Path -LiteralPath $File)) {
        & curl.exe --fail --location --retry 2 --output $File $Url
        if ($LASTEXITCODE -ne 0) { throw "Download failed: $Url" }
    }
    if ((Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash -ne $Hash) {
        throw "Checksum mismatch: $File. Remove this archive and rerun setup."
    }
}
$release = 'https://github.com/Open-Cascade-SAS/OCCT/releases/download/V7_9_3'
$occtArchive = Join-Path $toolsDir 'occt-7.9.3.zip'
Get-CheckedArchive "$release/opencascade-7.9.3-vc14-64.zip" $occtArchive '2A4F5E187992427674869E89477882D1ACE4D67695D4B27173830D93F8CF11BE'
$occtDestination = Join-Path $toolsDir 'occt-7.9.3'
if (-not (Test-Path (Join-Path $occtDestination '.extracted'))) {
    Expand-Archive -LiteralPath $occtArchive -DestinationPath $occtDestination -Force
    New-Item -ItemType File -Path (Join-Path $occtDestination '.extracted') -Force | Out-Null
}
$runtimeArchive = Join-Path $toolsDir 'occt-thirdparty.zip'
Get-CheckedArchive "$release/3rdparty-vc14-64.zip" $runtimeArchive 'F25BE51AF6160A2DB74D19A4ADC0C08728517822167B01459F8E775927A2A2F6'
Add-Type -AssemblyName System.IO.Compression.FileSystem
$runtimeRoot = [IO.Path]::GetFullPath((Join-Path $toolsDir 'occt-runtime')) + [IO.Path]::DirectorySeparatorChar
$archive = [IO.Compression.ZipFile]::OpenRead($runtimeArchive)
try {
    foreach ($entry in $archive.Entries) {
        if (-not ($entry.FullName.StartsWith('3rdparty-vc14-64/tbb-2021.13.0-x64/') -or $entry.FullName.StartsWith('3rdparty-vc14-64/jemalloc-vc14-64/'))) { continue }
        if (-not $entry.Name) { continue }
        $destination = [IO.Path]::GetFullPath((Join-Path $runtimeRoot $entry.FullName))
        if (-not $destination.StartsWith($runtimeRoot, [StringComparison]::OrdinalIgnoreCase)) { throw 'Unsafe archive path' }
        New-Item -ItemType Directory -Force (Split-Path $destination -Parent) | Out-Null
        [IO.Compression.ZipFileExtensions]::ExtractToFile($entry, $destination, $true)
    }
} finally { $archive.Dispose() }
. "$PSScriptRoot/environment.ps1"
& rustup toolchain install 1.100.0-x86_64-pc-windows-msvc --profile minimal --component rustfmt --component clippy
if ($LASTEXITCODE -ne 0) { throw 'Rust setup failed' }
& cargo fetch --locked
if ($LASTEXITCODE -ne 0) { throw 'Dependency download failed' }
Write-Host 'Arc dependencies ready. Run: .\scripts\arc.ps1 run'
