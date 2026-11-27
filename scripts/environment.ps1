$ErrorActionPreference = 'Stop'
$ArcRoot = Split-Path $PSScriptRoot -Parent
$rustBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (-not (Test-Path (Join-Path $rustBin 'cargo.exe'))) { throw 'Install Rust using rustup: https://rustup.rs/' }
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vsPath = if (Test-Path $vswhere) { & $vswhere -latest -prerelease -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath }
if (-not $vsPath -and (Test-Path 'C:\BuildTools\VC\Auxiliary\Build\vcvars64.bat')) { $vsPath = 'C:\BuildTools' }
if (-not $vsPath) { throw 'MSVC C++ Build Tools and Windows SDK are required. See docs/en/developer-guide.md.' }
$vcvars = Join-Path $vsPath 'VC\Auxiliary\Build\vcvars64.bat'
$compilerEnvironment = & $env:ComSpec /d /s /c "`"$vcvars`" >nul && set"
if ($LASTEXITCODE -ne 0) { throw 'MSVC environment initialization failed' }
foreach ($line in $compilerEnvironment) {
    if ($line -match '^([^=]+)=(.*)$') { [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process') }
}
if (-not $env:OCCT_ROOT) { $env:OCCT_ROOT = Join-Path $ArcRoot '.tools\occt-7.9.3\opencascade-7.9.3-vc14-64' }
$tbbBin = Join-Path $ArcRoot '.tools\occt-runtime\3rdparty-vc14-64\tbb-2021.13.0-x64\bin'
$jemallocBin = Join-Path $ArcRoot '.tools\occt-runtime\3rdparty-vc14-64\jemalloc-vc14-64\bin'
$env:PATH = "$rustBin;$env:OCCT_ROOT\win64\vc14\bin;$tbbBin;$jemallocBin;$env:PATH"
Set-Location $ArcRoot
