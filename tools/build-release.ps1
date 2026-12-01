#Requires -Version 7.0
param(
    [Parameter(Mandatory)] [string] $Tag,
    [Parameter(Mandatory)] [string] $Repository,
    [Parameter(Mandatory)] [string] $OutputDirectory
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

# O NSIS usa a parte numérica da versão nos metadados do instalador.
$number = '(0|[1-9][0-9]*)'
$identifier = '(0|[1-9][0-9]*|[0-9A-Za-z-]*[A-Za-z-][0-9A-Za-z-]*)'
if ($Tag -cnotmatch "^v$number\.$number\.$number(-$identifier(\.$identifier)*)?\z") {
    throw "Tag inválida: $Tag. Use vMAJOR.MINOR.PATCH, com sufixo de prévia opcional."
}
$version = $Tag.Substring(1)
if ($Repository -notmatch '^[a-z0-9_.-]+/[a-z0-9_.-]+\z') {
    throw 'Informe o repositório como proprietário/nome.'
}

$package = Get-Content package.json -Raw | ConvertFrom-Json
$npmLock = Get-Content package-lock.json -Raw | ConvertFrom-Json -AsHashtable
$tauri = Get-Content src-tauri/tauri.conf.json -Raw | ConvertFrom-Json
$cargo = cargo metadata --locked --no-deps --format-version 1 --manifest-path src-tauri/Cargo.toml | ConvertFrom-Json
$desktop = $cargo.packages | Where-Object name -EQ $package.name
if ($version -cne $package.version -or $version -cne $npmLock.version -or
    $version -cne $npmLock.packages[''].version -or $version -cne $tauri.version -or $version -cne $desktop.version) {
    throw "A tag $Tag deve coincidir com as versões dos pacotes npm e Tauri."
}

$publicKey = ([string]$env:TAURI_UPDATER_PUBLIC_KEY).Trim()
if (!$publicKey -or !$env:TAURI_SIGNING_PRIVATE_KEY) {
    throw 'Configure TAURI_UPDATER_PUBLIC_KEY e TAURI_SIGNING_PRIVATE_KEY para assinar a release.'
}

function Get-MinisignKeyId([string] $EncodedEnvelope) {
    $envelope = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($EncodedEnvelope))
    $packet = [Convert]::FromBase64String(($envelope -split '\r?\n')[1])
    if ($packet.Length -lt 10) { throw 'Chave ou assinatura Minisign inválida.' }
    return [Convert]::ToHexString($packet, 2, 8)
}

$keyId = Get-MinisignKeyId $publicKey
$github = "https://github.com/$Repository"
$config = @{
    bundle = @{ createUpdaterArtifacts = $true }
    plugins = @{ updater = @{
        pubkey = $publicKey
        endpoints = @("$github/releases/latest/download/latest.json")
        requireSignedVersion = $true
        windows = @{ installMode = 'passive' }
    } }
}

$output = (New-Item -Path $OutputDirectory -ItemType Directory -Force).FullName
$configPath = Join-Path $output 'tauri-release.json'
$config | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath $configPath -Encoding utf8NoBOM

$target = 'x86_64-pc-windows-msvc'
$buildArgs = @('build', '--ci', '--target', $target, '--config', $configPath, '--', '--locked')
node node_modules/@tauri-apps/cli/tauri.js @buildArgs

$bundleDirectory = "src-tauri/target/$target/release/bundle/nsis"
$bundle = Get-ChildItem -LiteralPath $bundleDirectory -File |
    Where-Object Name -Like "*_${version}_x64-setup.exe"
if (@($bundle).Count -ne 1 -or $bundle.Length -eq 0) {
    throw "Esperava um único instalador NSIS Windows x64 para $Tag."
}
$signatureFile = "$($bundle.FullName).sig"
$signature = (Get-Content -LiteralPath $signatureFile -Raw).Trim()
if ((Get-MinisignKeyId $signature) -cne $keyId) {
    throw 'A assinatura do instalador não corresponde à chave pública do atualizador.'
}
$signatureComment = ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($signature)) -split '\r?\n')[2]
if (!$signatureComment.StartsWith('trusted comment:') -or "version:$version" -cnotin ($signatureComment -split "`t")) {
    throw 'A versão assinada do instalador não corresponde à tag.'
}

$name = "cm0102-save-editor_${version}_x64-setup.exe"
Copy-Item -LiteralPath $bundle.FullName -Destination (Join-Path $output $name)
Copy-Item -LiteralPath $signatureFile -Destination (Join-Path $output "$name.sig")
$manifest = @{
    version = $version
    pub_date = [DateTimeOffset]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    platforms = @{ 'windows-x86_64' = @{
        signature = $signature
        url = "$github/releases/download/$Tag/$name"
    } }
}
$manifest | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $output 'latest.json') -Encoding utf8NoBOM
