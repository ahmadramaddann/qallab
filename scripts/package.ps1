# Builds the installer, the portable zip and SHA256SUMS into dist\.
# Run on Windows after `cargo build --release`. Used by CI and by releases.
$ErrorActionPreference = 'Stop'

$version = (cargo metadata --no-deps --format-version 1 | ConvertFrom-Json).packages |
    Where-Object name -eq 'qallap' | Select-Object -ExpandProperty version
if ($env:GITHUB_REF_TYPE -eq 'tag' -and $env:GITHUB_REF_NAME -ne "v$version") {
    throw "tag $env:GITHUB_REF_NAME does not match version $version in Cargo.toml"
}

$iscc = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $iscc)) { choco install innosetup -y --no-progress }
& $iscc "/DVersion=$version" installer\qallap.iss
if ($LASTEXITCODE -ne 0) { throw 'the installer did not build' }

New-Item -ItemType Directory -Force dist\portable | Out-Null
Copy-Item target\release\qallap.exe, LICENSE, README.md, suggestions\common.txt dist\portable
Compress-Archive -Force -Path dist\portable\* -DestinationPath "dist\qallap-$version-portable.zip"

# The same files under names that never change, for the download links in the README.
Copy-Item "dist\qallap-$version-setup.exe" dist\qallap-setup.exe
Copy-Item "dist\qallap-$version-portable.zip" dist\qallap-portable.zip

Get-ChildItem dist -File | Where-Object Name -ne 'SHA256SUMS' | ForEach-Object {
    '{0}  {1}' -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower(), $_.Name
} | Set-Content -Encoding ascii dist\SHA256SUMS
