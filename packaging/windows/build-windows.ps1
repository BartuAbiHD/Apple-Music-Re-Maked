# Builds the release zip and setup program the in-app updater understands, plus checksums.txt and
# (when a signing key is given) checksums.txt.sig.
#
# Usage (from the repository root):
#   .\packaging\windows\build-windows.ps1
#   .\packaging\windows\build-windows.ps1 -SigningKey "$HOME\.apple-music-re-maked-update-signing-key.pem"
param([string]$SigningKey = $env:APPLE_MUSIC_SIGNING_KEY)
$ErrorActionPreference = 'Stop'
$root = Resolve-Path "$PSScriptRoot\..\.."
Set-Location $root

cargo build --release
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1).Matches.Groups[1].Value
# The updater looks for exactly <slug>-v<version>-<target>.zip, with a folder of
# the same name inside, holding apple-music-re-maked.exe next to apple-music-re-maked-portable.txt.
$stem = "apple-music-re-maked-v$version-x86_64-pc-windows-msvc"
$dist = Join-Path $root 'dist'
$stage = Join-Path $dist $stem
Remove-Item $stage -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stage -Force | Out-Null

Copy-Item target\release\apple-music-re-maked.exe $stage
Copy-Item packaging\windows\apple-music-re-maked-portable.txt $stage
Copy-Item README.md, LICENSE $stage
Copy-Item docs -Destination (Join-Path $stage 'docs') -Recurse

$zip = Join-Path $dist "$stem.zip"
Remove-Item $zip -Force -ErrorAction SilentlyContinue
Compress-Archive -Path $stage -DestinationPath $zip

Write-Host "Created $zip"

# Setup program (Inno Setup 6).
$iscc = @(
    (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
) | Where-Object { $_ -and (Test-Path $_) } | Select-Object -First 1
if (-not $iscc) { throw 'Inno Setup 6 is required (winget install JRSoftware.InnoSetup)' }
& $iscc /Qp "/DAppVersion=$version" "/DSourceDir=$stage" packaging\windows\installer.iss
if ($LASTEXITCODE -ne 0) { throw 'setup program build failed' }
$setup = Join-Path $dist "$stem-setup.exe"
Write-Host "Created $setup"

$lines = foreach ($file in $zip, $setup) {
    "$((Get-FileHash $file -Algorithm SHA256).Hash.ToLower())  $(Split-Path $file -Leaf)`n"
}
$checksums = Join-Path $dist 'checksums.txt'
[IO.File]::WriteAllText($checksums, -join $lines)

if ($SigningKey) {
    # Raw Ed25519 signature over the exact bytes of checksums.txt.
    openssl pkeyutl -sign -rawin -inkey $SigningKey -in $checksums -out (Join-Path $dist 'checksums.txt.sig')
    if ($LASTEXITCODE -ne 0) { throw 'signing failed' }
    Write-Host 'Signed checksums.txt'
} else {
    Write-Warning 'No signing key: checksums.txt.sig was not created, so installed copies will refuse this release.'
}
