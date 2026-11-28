# Instruções para trabalhar neste projeto

## Escopo e arquitetura

- Use o [roadmap](ROADMAP.md) para definir o escopo de cada marco e manter os critérios de aceite atualizados.
- Mantenha o parser e a escrita em Rust, em um crate independente de Tauri. Os comandos Tauri fazem a ponte entre o núcleo e a interface.
- Mantenha o arquivo e a sessão em Rust. Envie à interface apenas os metadados e resultados necessários, com busca e paginação para listas grandes.
- Use TypeScript e CSS na interface. Use o [guia visual](docs/visual.md) para cores, tipografia, estados e navegação.
- Documente decisões e referências em português. Mantenha identificadores de código em inglês e os nomes de blocos conforme o formato do jogo.

## Formato e integridade dos saves

- Leia o save de origem em modo somente leitura. Exporte alterações para um novo caminho e recuse sobrescrita de arquivos existentes.
- Valide contagens, tamanhos e posições antes de alocar memória ou ler blocos. Use aritmética checada ao calcular limites de segmentos.
- Preserve os bytes dos blocos e campos fora da edição. Use uma cópia de trabalho ao construir a saída e conclua a exportação somente após validar o arquivo gerado.
- Registre evidências, versões e suposições de formato em [Formato e referências](docs/save-format.md). Confira a licença antes de incorporar código de terceiros.
- Mantenha a instalação em `game/` e os saves reais fora do Git. Use dados binários sintéticos pequenos para testes automatizados e saves locais para validação manual.

## Validação

- Após mudanças no núcleo, rode `cargo fmt --check`, `cargo clippy` e `cargo test` no crate afetado.
- Após mudanças na interface, rode a verificação TypeScript e o build do frontend. No Windows, valide a abertura de um save pela janela do Tauri.
- Só registre compatibilidade de escrita após abrir a cópia exportada no jogo, confirmar a alteração e verificar que a carreira consegue avançar.
