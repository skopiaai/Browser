# Collects everything needed to run the browser on Windows into one folder.
#
#   ./scripts/package-windows.ps1                       # after `cargo build --release`
#   ./scripts/package-windows.ps1 -TargetDir target\debug  # after a debug build
#
# Servo draws with ANGLE (OpenGL ES on top of Direct3D), which is built as two DLLs
# somewhere inside the build folder. They must sit next to skopia-browser.exe.
param(
    [string]$TargetDir = "target\release",
    [string]$OutDir = "dist"
)
$ErrorActionPreference = "Stop"

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Copy-Item (Join-Path $TargetDir "skopia-browser.exe") $OutDir

foreach ($dll in @("libEGL.dll", "libGLESv2.dll")) {
    $found = Get-ChildItem -Path (Join-Path $TargetDir "build") -Recurse -Filter $dll -ErrorAction SilentlyContinue |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($null -eq $found) { throw "Could not find $dll under $TargetDir\build" }
    Copy-Item $found.FullName $OutDir
    # Also put a copy next to the built exe so that `cargo run` works.
    Copy-Item $found.FullName $TargetDir
}

Copy-Item README.md, LICENSE $OutDir
Write-Host "Done. Run $OutDir\skopia-browser.exe"
