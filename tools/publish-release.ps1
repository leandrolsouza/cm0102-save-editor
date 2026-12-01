#Requires -Version 7.0
param(
    [Parameter(Mandatory)] [string] $Tag,
    [Parameter(Mandatory)] [string] $Repository,
    [Parameter(Mandatory)] [string] $AssetsDirectory
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$version = $Tag.Substring(1)
$name = "cm0102-save-editor_${version}_x64-setup.exe"
$installerPath = Join-Path $AssetsDirectory $name
$signaturePath = Join-Path $AssetsDirectory "$name.sig"
$manifestPath = Join-Path $AssetsDirectory 'latest.json'
$manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
$platform = $manifest.platforms.'windows-x86_64'
$signature = (Get-Content -LiteralPath $signaturePath -Raw).Trim()
if ((Get-Item -LiteralPath $installerPath).Length -eq 0 -or !$signature -or
    $manifest.version -cne $version -or $platform.signature -cne $signature -or
    $platform.url -cne "https://github.com/$Repository/releases/download/$Tag/$name") {
    throw 'O instalador, a assinatura e o manifesto não correspondem à release solicitada.'
}

$releaseFlags = @()
if ($version.Contains('-')) { $releaseFlags = @('--prerelease', '--latest=false') }

# O GitHub CLI cria um rascunho, carrega os três arquivos e só então publica.
$changelog = "[Release notes in CHANGELOG.md](https://github.com/$Repository/blob/$Tag/CHANGELOG.md)"
gh release create $Tag $installerPath $signaturePath $manifestPath --repo $Repository `
    --verify-tag --generate-notes --notes $changelog --title "CM 01/02 Save Editor $Tag" @releaseFlags
