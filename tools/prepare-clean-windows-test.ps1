# Prepara uma sessão descartável ou confere o resultado devolvido pelo convidado.
[CmdletBinding(DefaultParameterSetName = 'Prepare')]
param(
    [Parameter(ParameterSetName = 'Prepare')]
    [string]$Version,

    [Parameter(Mandatory, ParameterSetName = 'Verify')]
    [string]$VerifySession
)

$ErrorActionPreference = 'Stop'
if ($PSCmdlet.ParameterSetName -eq 'Verify') {
    $sessionItem = Get-Item -LiteralPath $VerifySession
    if ($sessionItem -is [IO.FileInfo] -and $sessionItem.Extension -ieq '.wsb') {
        $sessionFolder = $sessionItem.Directory.FullName
    } elseif ($sessionItem -is [IO.DirectoryInfo]) {
        $sessionFolder = $sessionItem.FullName
    } else {
        throw 'Informe a pasta da sessão ou seu arquivo .wsb.'
    }

    $referencePath = Join-Path $sessionFolder 'referencia.json'
    $reference = Get-Content -LiteralPath $referencePath -Raw | ConvertFrom-Json
    if ($reference.versao -isnot [string] -or $reference.versao -notmatch '\A\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\z') {
        throw 'A versão no manifesto é inválida.'
    }
    $checks = [ordered]@{
        'entrada/instalador.exe' = $reference.instaladorSha256
        'entrada/arsenal.sav' = $reference.originalSha256
        'resultado/arsenal-editado.sav' = $reference.exportacaoEsperadaSha256
    }
    foreach ($check in $checks.GetEnumerator()) {
        $path = Join-Path $sessionFolder $check.Key
        if ($check.Value -isnot [string] -or $check.Value -notmatch '\A[0-9A-Fa-f]{64}\z') {
            throw "Hash esperado inválido para $($check.Key)."
        }
        if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
            throw "Arquivo da sessão ausente: $($check.Key)."
        }
        $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
        if ($hash -ne $check.Value) {
            throw "SHA-256 divergente para $($check.Key)."
        }
    }
    $installer = Get-Item -LiteralPath (Join-Path $sessionFolder 'entrada/instalador.exe')
    if ($installer.VersionInfo.ProductVersion -ne $reference.versao) {
        throw 'A versão do instalador diverge do manifesto.'
    }
    [pscustomobject]@{
        Versao = $reference.versao
        Sessao = $sessionFolder
        InstaladorSha256 = $reference.instaladorSha256
        OriginalSha256 = $reference.originalSha256
        ExportacaoSha256 = $reference.exportacaoEsperadaSha256
    }
    return
}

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
$installerHash = (Get-FileHash -LiteralPath $bundle).Hash
$originalHash = (Get-FileHash -LiteralPath $original).Hash
$jointEdit = $Version -match '\A3\.'
if ($jointEdit) {
    # Os hashes correspondem à prova da prévia v3.0 em docs/release-validation.md.
    if ($originalHash -ne '0399E7F4FD5A69EAC1CA86BCB16E0DA526E7EED3436797876E00EB7227E41B0E') {
        throw 'arsenal.sav diverge da amostra da prova conjunta da v3.0.'
    }
    $exportHash = '2DE5EC65884533DC54F6CAD54C5B9583272DA1E630C9BAF1D6883668320AF4CC'
} else {
    $expected = Join-Path $root 'game/.editor-validation/vanilla/teste.sav'
    $exportHash = (Get-FileHash -LiteralPath $expected).Hash
}
if ($originalHash -eq $exportHash) {
    throw 'A amostra de referência coincide com o original.'
}

$id = [Guid]::NewGuid().ToString('N')
$session = Join-Path $root "game/.clean-windows-validation/$id"
$inputFolder = (New-Item -ItemType Directory -Path (Join-Path $session 'entrada')).FullName
$outputFolder = (New-Item -ItemType Directory -Path (Join-Path $session 'resultado')).FullName
Copy-Item -LiteralPath $bundle -Destination (Join-Path $inputFolder 'instalador.exe')
Copy-Item -LiteralPath $original -Destination (Join-Path $inputFolder 'arsenal.sav')

$reference = [ordered]@{
    versao = $Version
    instaladorSha256 = $installerHash
    originalSha256 = $originalHash
    exportacaoEsperadaSha256 = $exportHash
    jogador = 'Robert Pires'
    caOriginal = 175
    paOriginal = 182
    paEditado = 190
}
if ($jointEdit) {
    $reference['clube'] = 'Arsenal'
    $reference['reputacaoOriginal'] = 9000
    $reference['reputacaoEditada'] = 9050
}
$reference | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $session 'referencia.json') -Encoding UTF8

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
