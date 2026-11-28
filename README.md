# CM 01/02 Save Editor

Editor desktop independente para carreiras do Championship Manager 01/02. A versão `2.0.0` inclui a edição da ficha do jogador e tem um instalador local para Windows x64. [Validação da v2.0.0 e matriz de compatibilidade](docs/release-validation.md#v200)

Abra um save descompactado, busque um clube ou jogador e prepare alterações de identidade, atributos, preferências, elenco, contrato ou histórico nos registros compatíveis. Confira os valores na tela de revisão e exporte um novo `.sav`. O editor abre a origem em modo somente leitura.

## Documentação

- [Roadmap até a v6.0.0](ROADMAP.md) — jogadores, clubes, competições, edição em lote e assistente de gestão.
- [Guia visual](docs/visual.md) — direção de arte, componentes e fluxo de telas.
- [Formato e referências](docs/save-format.md) — evidências do save local e fontes para implementar o leitor.
- [Validação de versões](docs/release-validation.md) — matriz de compatibilidade e provas de lançamento da v2.0.0 e da v1.0.0.
- [Notas de versão](CHANGELOG.md) — funcionalidades incluídas no pacote.
- [Instruções para agentes](AGENTS.md) — convenções de implementação e validação.

## Base técnica

Rust para leitura, interpretação e escrita do formato. Tauri 2 para o app desktop, com TypeScript e CSS no frontend. Windows 10/11 x64 é o alvo inicial. Os arquivos do jogo e os saves de desenvolvimento ficam locais e são ignorados pelo Git.

## Desenvolvimento

No Windows, use Rust MSVC, Microsoft C++ Build Tools, WebView2 e Node compatível com o Vite 7. [Pré-requisitos oficiais do Tauri](https://v2.tauri.app/start/prerequisites/)

```powershell
npm ci
npm run tauri -- dev
```

Para verificar o código e gerar o instalador NSIS, execute os comandos abaixo a partir da raiz.

```powershell
cargo test --manifest-path crates/cm-save/Cargo.toml
npm run check
npm run tauri -- build
```

O instalador é gerado em `src-tauri/target/release/bundle/nsis/`.

O crate Rust também oferece uma CLI. Use `-` no comando `export` para manter o CA ou PA original.

```powershell
cargo run --manifest-path crates/cm-save/Cargo.toml -- inspect game/Cruzeiro.sav
cargo run --manifest-path crates/cm-save/Cargo.toml -- roster game/Cruzeiro.sav "Cruzeiro Esporte Clube"
cargo run --manifest-path crates/cm-save/Cargo.toml -- export game/Cruzeiro.sav 11491 141 - game/Cruzeiro-editado.sav
```
