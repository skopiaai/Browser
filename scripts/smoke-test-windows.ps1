# Launch test used by CI: starts the browser, checks it is still running after a
# while (i.e. it didn't crash on startup), and takes a screenshot of the screen.
#
#   ./scripts/smoke-test-windows.ps1 -Exe dist\skopia-browser.exe
param([string]$Exe = "dist\skopia-browser.exe")

$process = Start-Process -FilePath $Exe -PassThru
Start-Sleep -Seconds 25

if ($process.HasExited) {
    Write-Host "::error::The browser exited during startup (exit code $($process.ExitCode))."
    exit 1
}
Write-Host "The browser started and is still running after 25 seconds."

try {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
    $bitmap.Save("screenshot.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
    Write-Host "::group::Screenshot (base64 JPEG)"
    Write-Host "SCREENSHOT-BEGIN"
    Write-Host ([Convert]::ToBase64String([IO.File]::ReadAllBytes("screenshot.jpg")))
    Write-Host "SCREENSHOT-END"
    Write-Host "::endgroup::"
} catch {
    Write-Host "Could not take a screenshot: $_"
}

Stop-Process -Id $process.Id
exit 0
