# Builds target\condor.msi. Needs cargo and WiX 5 with WixToolset.Util.wixext (see README.md).
param([string]$Wix = 'wix')
$ErrorActionPreference = 'Stop'

# The list condor-apps ships, at one commit so a build can be repeated.
$listCommit = 'c2ca101a1db97cea0d3ec048e50aeca960e2cc21'

$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
Set-Location $root
cargo build --release --locked -p condor-service
if ($LASTEXITCODE) { throw 'cargo build failed' }
$metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
$version = ($metadata.packages | Where-Object name -EQ 'condor-service').version

New-Item -ItemType Directory -Force target\packaging | Out-Null
$list = Join-Path $root 'target\packaging\threat-list'
Invoke-WebRequest -UseBasicParsing -OutFile $list `
    "https://raw.githubusercontent.com/proyecto-condor/condor-apps/$listCommit/data/threat-list.txt"

& $Wix build packaging\windows\condor.wxs -arch x64 -ext WixToolset.Util.wixext `
    -culture es-ES -loc packaging\windows\es.wxl `
    -d "Version=$version" -d "Program=$root\target\release\condor-desktop.exe" -d "ThreatList=$list" `
    -o target\condor.msi
if ($LASTEXITCODE) { throw 'wix build failed' }
"target\condor.msi $version"
