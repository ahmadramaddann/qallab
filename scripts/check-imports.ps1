# Fails if the program imports any Windows networking library.
#   pwsh scripts/check-imports.ps1 target/release/qallab.exe
param([Parameter(Mandatory)][string]$Exe)
$ErrorActionPreference = 'Stop'

$forbidden = 'ws2_32', 'wsock32', 'mswsock', 'winhttp', 'wininet', 'urlmon', 'webio', 'dnsapi'

# llvm-readobj comes with `rustup component add llvm-tools`.
$sysroot = rustc --print sysroot
$readobj = Get-ChildItem -Path (Join-Path $sysroot 'lib/rustlib') -Recurse -Filter 'llvm-readobj*' |
    Select-Object -First 1 -ExpandProperty FullName
if (-not $readobj) { throw 'llvm-readobj not found: run rustup component add llvm-tools' }

$imports = & $readobj --coff-imports $Exe
if ($LASTEXITCODE -ne 0) { throw "llvm-readobj could not read $Exe" }
$libraries = $imports | Select-String -Pattern '^\s*Name:\s*(\S+\.dll)\s*$' |
    ForEach-Object { $_.Matches[0].Groups[1].Value.ToLowerInvariant() } | Sort-Object -Unique
# An empty list would mean the output was not understood, not that all is well.
if ($libraries -notcontains 'kernel32.dll') { throw 'no imports found: check the parsing' }

$libraries | ForEach-Object { Write-Host "imports $_" }
$bad = $libraries | Where-Object { $forbidden -contains ($_ -replace '\.dll$', '') }
if ($bad) { throw "networking libraries imported: $($bad -join ', ')" }
Write-Host 'No networking library is imported.'
