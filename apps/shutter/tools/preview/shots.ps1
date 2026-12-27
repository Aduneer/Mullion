<#
.SYNOPSIS
Renders the README's screenshots (docs/images) from the preview, on made-up nags.

.DESCRIPTION
Starts tools/preview/serve.py on a spare port, opens the page in headless Edge, Chrome or another
Chromium browser, saves each picture, and stops the server.

With -Icons it instead renders assets/shutter.svg and makes the app icons in src-tauri/icons
from it, and the tray icon from the same picture (needs Python with Pillow).

.EXAMPLE
powershell -ExecutionPolicy RemoteSigned -File tools\preview\shots.ps1
#>
param([switch]$Icons, [string]$Browser)

$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
# The scripts every app shares (Shots.psm1, icons.py) are in the repo's own tools folder.
$shared = (Resolve-Path (Join-Path $root "..\..\tools")).Path

Import-Module (Join-Path $shared "preview\Shots.psm1") -Force

if (-not $Browser) { $Browser = Find-Browser }
$userData = Join-Path $env:TEMP "shutter-shots"

function Shot($url, $file, $width = 920, $height = 720) {
    Save-Shot $Browser $userData $url $file $width $height "00000000" 6000
}

if ($Icons) {
    $logo = Join-Path $root "assets\shutter.svg"
    New-AppIcons $Browser $userData $logo (Join-Path $root "src-tauri\icons") "shutter" $logo
    return
}

$port = 5291
$server = Start-Process python -ArgumentList "-I", (Join-Path $PSScriptRoot "serve.py"), $port -PassThru -WindowStyle Hidden
try {
    Start-Sleep -Seconds 1
    $images = Join-Path $root "docs\images"
    New-Item -ItemType Directory -Force $images | Out-Null
    $base = "http://127.0.0.1:$port/ui/index.html?x=1"
    # The first run of a fresh browser profile can be cut short before the page loads: warm it up.
    Shot $base (Join-Path $env:TEMP "shutter-warmup.png")
    Shot "$base&mode=dark" (Join-Path $images "open-dark.png")
    Shot "$base&mode=light" (Join-Path $images "open-light.png")
    Shot "$base&mode=dark&state=quiet" (Join-Path $images "quiet-dark.png")
    Shot "$base&mode=light&state=quiet&palette=gruvbox" (Join-Path $images "quiet-light.png")

    # The repo's social preview (GitHub wants 1280x640), in the style of the other apps'.
    $raw = Join-Path $env:TEMP "shutter-social.png"
    Shot "$base&mode=dark&state=mixed" $raw 1380 1080
    New-SocialPreview $Browser $userData $raw (Join-Path $root "assets\shutter.svg") "Shutter" "Windows' nags, closed." `
        (Join-Path $images "social-preview.png") "420px" "96px" `
        "position:absolute;left:560px;top:96px;width:720px;height:560px;border-radius:16px 0 0 0" "position:absolute;left:0;top:0;width:920px" "#a84c66"
} finally {
    Stop-Process -Id $server.Id -ErrorAction SilentlyContinue
}
