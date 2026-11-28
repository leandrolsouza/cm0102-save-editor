# Prepara uma sessão descartável com o candidato e a amostra oficial já validada.
[CmdletBinding()]
param(
    [string]$Version
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$tauriConfig = Get-Content -LiteralPath (Join-Path $root 'src-tauri/tauri.conf.json') -Raw | ConvertFrom-Json
if (-not $Version) {
    $Version = $tauriConfig.version
}
if ($Version -notmatch '\A\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\z') {
    throw 'Informe uma versão válida do instalador.'
}
$bundle = Join-Path $root "src-tauri/target/release/bundle/nsis/$($tauriConfig.productName)_${Version}_x64-setup.exe"
$original = Join-Path $root 'game/.editor-validation/vanilla/arsenal.sav'
$expected = Join-Path $root 'game/.editor-validation/vanilla/teste.sav'
$installerHash = (Get-FileHash -LiteralPath $bundle).Hash
$originalHash = (Get-FileHash -LiteralPath $original).Hash
$exportHash = (Get-FileHash -LiteralPath $expected).Hash
if ($originalHash -eq $exportHash) {
    throw 'A amostra de referência coincide com o original.'
}

$id = [Guid]::NewGuid().ToString('N')
$session = Join-Path $root "game/.clean-windows-validation/$id"
$inputFolder = (New-Item -ItemType Directory -Path (Join-Path $session 'entrada')).FullName
$outputFolder = (New-Item -ItemType Directory -Path (Join-Path $session 'resultado')).FullName
Copy-Item -LiteralPath $bundle -Destination (Join-Path $inputFolder 'instalador.exe')
Copy-Item -LiteralPath $original -Destination (Join-Path $inputFolder 'arsenal.sav')

[ordered]@{
    versao = $Version
    instaladorSha256 = $installerHash
    originalSha256 = $originalHash
    exportacaoEsperadaSha256 = $exportHash
    jogador = 'Robert Pires'
    caOriginal = 175
    paOriginal = 182
    paEditado = 190
} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $session 'referencia.json') -Encoding UTF8

[xml]$config = @'
<Configuration>
  <MappedFolders>
    <MappedFolder>
      <HostFolder />
      <SandboxFolder>C:\CMTestInput</SandboxFolder>
      <ReadOnly>true</ReadOnly>
    </MappedFolder>
    <MappedFolder>
      <HostFolder />
      <SandboxFolder>C:\CMTestResults</SandboxFolder>
      <ReadOnly>false</ReadOnly>
    </MappedFolder>
  </MappedFolders>
  <LogonCommand>
    <Command>explorer.exe C:\CMTestInput</Command>
  </LogonCommand>
</Configuration>
'@
$mappings = $config.SelectNodes('/Configuration/MappedFolders/MappedFolder/HostFolder')
$mappings[0].InnerText = $inputFolder
$mappings[1].InnerText = $outputFolder
$configPath = Join-Path $session "validar-v$Version.wsb"
$config.Save($configPath)
Write-Output $configPath
