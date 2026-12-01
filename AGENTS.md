# Instruções para trabalhar neste projeto

## Escopo e arquitetura

- Use o [roadmap](ROADMAP.md) para definir o escopo de cada marco e manter os critérios de aceite atualizados.
- Mantenha a leitura, a escrita, a sessão e as regras de edição em `crates/cm-save/`, independente de Tauri. Os comandos em `src-tauri/` fazem a ponte com a interface. Ao alterar um comando, confira o registro do comando e atualize a chamada e os tipos correspondentes em `src/`.
- Envie à interface apenas os metadados e resultados necessários. Faça busca e paginação de listas grandes no núcleo.
- Use TypeScript e CSS em `src/`. Siga o [guia visual](docs/visual.md) para cores, tipografia, estados e navegação.
- Escreva a documentação pública em inglês, incluindo o README, o roadmap e as notas de versão. Documente decisões de implementação, evidências e referências técnicas em português. Mantenha identificadores de código em inglês e os nomes de blocos conforme o formato do jogo.

## Formato e integridade dos saves

- Leia o save de origem em modo somente leitura. Exporte alterações para um novo caminho e recuse sobrescrita de arquivos existentes.
- Valide contagens, tamanhos e posições antes de alocar memória ou ler blocos. Use aritmética checada ao calcular limites de segmentos.
- Preserve os bytes dos blocos e campos fora da edição. Use uma cópia de trabalho ao construir a saída e conclua a exportação somente após validar o arquivo gerado.
- Trate as alterações em registros vinculados como uma operação única. Valide os vínculos antes de aplicar a edição e preserve as demais alterações pendentes ao desfazer a operação ou quando a exportação falhar.
- Registre evidências, versões e suposições de formato em [Formato e referências](docs/save-format.md). Confira a licença antes de incorporar código de terceiros.
- Mantenha a instalação em `game/` e os saves reais fora do Git. Use dados binários sintéticos pequenos para testes automatizados e saves locais para validação manual.

## Validação

Execute da raiz do repositório os comandos correspondentes às camadas alteradas.

- **Núcleo**
  - `cargo fmt --manifest-path crates/cm-save/Cargo.toml --check`
  - `cargo clippy --manifest-path crates/cm-save/Cargo.toml`
  - `cargo test --manifest-path crates/cm-save/Cargo.toml`
- **Ponte Tauri** — `cargo check --manifest-path src-tauri/Cargo.toml`. Se mudar um comando, exercite a ação correspondente pela interface.
- **Interface** — `npm run check` e `npm run build`. No Windows, inicie o aplicativo com `npm run tauri -- dev` e valide a abertura de um save pela janela do Tauri.

Só registre compatibilidade de escrita na [matriz de validação](docs/release-validation.md) para a versão ou o patch em que a cópia exportada foi aberta no jogo, a alteração foi confirmada e a carreira avançou. Regrave pelo jogo e releia a cópia regravada para conferir a persistência. Registre quais verificações ficaram pendentes quando não puder executá-las.
