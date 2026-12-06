# Prepara uma sessão descartável ou confere o resultado devolvido pelo convidado.
[CmdletBinding(DefaultParameterSetName = 'Prepare')]
param(
    [Parameter(ParameterSetName = 'Prepare')]
    [string]$Version,

    [Parameter(ParameterSetName = 'Prepare')]
    [string]$PreviousVersion,

    [Parameter(ParameterSetName = 'Prepare')]
    [string]$InstallerPath,

    [Parameter(ParameterSetName = 'Prepare')]
    [string]$PreviousInstallerPath,

    [Parameter(ParameterSetName = 'Prepare')]
    [ValidatePattern('\A[0-9a-fA-F]{64}\z')]
    [string]$PreviousInstallerSha256,

    [Parameter(Mandatory, ParameterSetName = 'Verify')]
    [string]$VerifySession,

    [Parameter(ParameterSetName = 'Verify')]
    [switch]$RequireGuestEvidence
)

$ErrorActionPreference = 'Stop'
$appUpdateSteps = @(
    'A versão de origem instalada correspondeu à versão declarada acima.'
    'O rodapé sinalizou a atualização após a detecção.'
    'A tela Sobre ofereceu a versão de destino e mostrou o progresso do download.'
    'Após o download, o editor continuou aberto até selecionar **Restart and install**.'
    'Uma tentativa de instalar com alterações pendentes exibiu a proteção prevista.'
    'Após instalar e reiniciar, o rodapé mostrou a versão de destino.'
    'Com a rede desconectada, a versão atualizada abriu o save de teste.'
)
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
    if ($RequireGuestEvidence -or $reference.originalDevolvidoObrigatorio -eq $true) {
        $checks['resultado/arsenal.sav'] = $reference.originalSha256
    }
    if ($reference.PSObject.Properties['versaoAnterior']) {
        if ($reference.versaoAnterior -isnot [string] -or
            $reference.versaoAnterior -notmatch '\A\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\z' -or
            $reference.versaoAnterior -eq $reference.versao) {
            throw 'A versão anterior no manifesto precisa ser válida e diferente da versão em teste.'
        }
        $checks['entrada/instalador-anterior.exe'] = $reference.instaladorAnteriorSha256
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
    if ($reference.originalSha256 -eq $reference.exportacaoEsperadaSha256) {
        throw 'A amostra de referência coincide com o original.'
    }
    $installer = Get-Item -LiteralPath (Join-Path $sessionFolder 'entrada/instalador.exe')
    if ($installer.VersionInfo.ProductVersion -ne $reference.versao) {
        throw 'A versão do instalador diverge do manifesto.'
    }
    if ($checks.Contains('entrada/instalador-anterior.exe')) {
        $previous = Get-Item -LiteralPath (Join-Path $sessionFolder 'entrada/instalador-anterior.exe')
        if ($previous.VersionInfo.ProductVersion -ne $reference.versaoAnterior) {
            throw 'A versão do instalador anterior diverge do manifesto.'
        }
    }
    if ($RequireGuestEvidence) {
        $checklistPath = Join-Path $sessionFolder 'resultado/validacao.md'
        $checklist = Get-Content -LiteralPath $checklistPath -Raw
        $mode = [regex]::Match($checklist, '(?im)^Modalidade[^:\r\n]*:[ \t]*(instalação limpa|atualização por instalador|atualização pelo aplicativo)[ \t]*\r?$')
        if (!$mode.Success) {
            throw 'Informe no relatório a modalidade do teste.'
        }
        $guestMode = $mode.Groups[1].Value
        $target = [regex]::Match($checklist, '(?im)^Versão de destino:[ \t]*v?(\S+)[ \t]*\r?$')
        if (!$target.Success -or $target.Groups[1].Value -cne $reference.versao) {
            throw 'A versão de destino no relatório precisa corresponder à versão em teste.'
        }
        $steps = @(
            'O editor abriu após a instalação.'
            'A versão em Sobre correspondeu à versão esperada.'
            'O save de teste abriu e mostrou os valores de referência.'
            'A cópia exportada reabriu com os valores editados.'
            'A desinstalação concluiu e preservou os dois saves.'
            'Os dois saves foram devolvidos para conferir os hashes.'
        )
        if ($guestMode -ne 'instalação limpa') {
            if (!$checks.Contains('entrada/instalador-anterior.exe')) {
                throw 'O ensaio de atualização precisa identificar o instalador anterior.'
            }
            $source = [regex]::Match($checklist, '(?im)^Versão de origem:[ \t]*v?(\S+)[ \t]*\r?$')
            if (!$source.Success -or $source.Groups[1].Value -cne $reference.versaoAnterior) {
                throw 'A versão de origem no relatório precisa corresponder ao instalador anterior.'
            }
            $steps += 'A versão atualizada reabriu o save (se aplicável).'
        }
        if ($guestMode -eq 'atualização pelo aplicativo') {
            $steps += $appUpdateSteps
        }
        foreach ($step in $steps) {
            if ($checklist -notmatch "(?m)^- \[[xX]\] $([regex]::Escape($step))\s*$") {
                throw "Etapa sem confirmação no relatório do convidado: $step"
            }
        }
        if ($checklist -notmatch '(?m)^Edição e build do Windows convidado:[ \t]*\S[^\r\n]*\r?$') {
            throw 'O relatório do convidado precisa identificar a edição e o build do Windows.'
        }
        if ($guestMode -eq 'atualização pelo aplicativo') {
            $offered = [regex]::Match($checklist, '(?im)^Versão oferecida pelo atualizador[^:\r\n]*:[ \t]*v?([^\s]+)[ \t]*\r?$')
            if (!$offered.Success -or $offered.Groups[1].Value -cne $reference.versao) {
                throw 'A versão oferecida pelo atualizador precisa corresponder à versão em teste.'
            }
        }
    }
    $result = [ordered]@{
        Versao = $reference.versao
        Sessao = $sessionFolder
        InstaladorSha256 = $reference.instaladorSha256
        OriginalSha256 = $reference.originalSha256
        ExportacaoSha256 = $reference.exportacaoEsperadaSha256
        EvidenciaDoConvidadoConferida = [bool]$RequireGuestEvidence
    }
    if ($checks.Contains('entrada/instalador-anterior.exe')) {
        $result['VersaoAnterior'] = $reference.versaoAnterior
        $result['InstaladorAnteriorSha256'] = $reference.instaladorAnteriorSha256
    }
    if ($RequireGuestEvidence) {
        $result['Modalidade'] = $guestMode
    }
    [pscustomobject]$result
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
if (($PreviousInstallerPath -or $PreviousInstallerSha256) -and -not $PreviousVersion) {
    throw 'Informe a versão anterior ao indicar seu instalador.'
}

function Get-ValidationInstaller([string]$ExpectedVersion, [string]$Path) {
    if (-not $Path) {
        $name = "$($tauriConfig.productName)_${ExpectedVersion}_x64-setup.exe"
        $Path = Join-Path $root "src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/$name"
        if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
            $Path = Join-Path $root "src-tauri/target/release/bundle/nsis/$name"
        }
    }
    $installer = Get-Item -LiteralPath $Path
    if ($installer -isnot [IO.FileInfo] -or $installer.Extension -ine '.exe' -or
        $installer.VersionInfo.ProductVersion -ne $ExpectedVersion) {
        throw "O instalador em $Path não corresponde à versão $ExpectedVersion."
    }
    $installer.FullName
}

$bundle = Get-ValidationInstaller $Version $InstallerPath
$original = Join-Path $root 'game/.editor-validation/vanilla/arsenal.sav'
$installerHash = (Get-FileHash -LiteralPath $bundle).Hash
$previousBundle = $null
if ($PreviousVersion) {
    if ($PreviousVersion -notmatch '\A\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?\z' -or $PreviousVersion -eq $Version) {
        throw 'Informe uma versão anterior válida e diferente da versão em teste.'
    }
    $previousBundle = Get-ValidationInstaller $PreviousVersion $PreviousInstallerPath
    $previousHash = (Get-FileHash -LiteralPath $previousBundle).Hash
    if ($PreviousInstallerSha256 -and $previousHash -ine $PreviousInstallerSha256) {
        throw 'O SHA-256 do instalador anterior diverge do valor esperado.'
    }
}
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
    originalDevolvidoObrigatorio = $true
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
if ($previousBundle) {
    Copy-Item -LiteralPath $previousBundle -Destination (Join-Path $inputFolder 'instalador-anterior.exe')
    $reference['versaoAnterior'] = $PreviousVersion
    $reference['instaladorAnteriorSha256'] = $previousHash
}
$reference | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $session 'referencia.json') -Encoding UTF8

$appUpdateChecklist = ($appUpdateSteps | ForEach-Object { "- [ ] $_" }) -join [Environment]::NewLine
$resultsChecklist = @"
# Validação em Windows limpo

Versão de destino: $Version
Versão de origem: $PreviousVersion
Edição e build do Windows convidado:
Modalidade (instalação limpa, atualização por instalador ou pelo aplicativo):

- [ ] O editor abriu após a instalação.
- [ ] A versão em Sobre correspondeu à versão esperada.
- [ ] O save de teste abriu e mostrou os valores de referência.
- [ ] A cópia exportada reabriu com os valores editados.
- [ ] A versão atualizada reabriu o save (se aplicável).
- [ ] A desinstalação concluiu e preservou os dois saves.
- [ ] Os dois saves foram devolvidos para conferir os hashes.

## Atualização pelo aplicativo

Preencha esta seção quando a modalidade for atualização pelo aplicativo.

$appUpdateChecklist

Versão oferecida pelo atualizador:
Resultados e pendências:
"@
$resultsChecklist | Set-Content -LiteralPath (Join-Path $outputFolder 'validacao.md') -Encoding UTF8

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
