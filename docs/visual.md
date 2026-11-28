# Guia visual

A interface remete ao Championship Manager 01/02 pelo ritmo de navegação, pela densidade das tabelas e pelos painéis sóbrios. O editor terá identidade própria, com tipografia, cores, ícones e composição originais. Use as capturas para estudar a hierarquia e a disposição das informações. [Capturas do CM 01/02 no MobyGames](https://www.mobygames.com/game/5179/championship-manager-season-0102/screenshots/windows/) · [Arquivo de jogadores do CM0102.co.uk](https://cm0102.co.uk/about/)

## Paleta inicial

| Uso | Cor |
| --- | --- |
| Fundo da janela | `#101B2A` |
| Barra lateral e cabeçalho | `#17273A` |
| Painéis e linhas alternadas | `#1C2D42` / `#22354C` |
| Bordas e divisórias | `#40546B` |
| Texto principal | `#EDF2F7` |
| Texto secundário | `#B7C5D4` |
| Seleção e foco | `#9DD9EF` |
| Alterações pendentes | `#F2CA77` |
| Erro | `#FFB4AA` |

Use Segoe UI ou a fonte de sistema. Títulos de tela de 20–22 px, controles e texto de 14 px, metadados de 13 px. Use numerais tabulares e alinhamento à direita nas colunas de CA e PA. Prefira bordas de 1 px, cantos de 2 a 4 px e linhas de tabela com 32 px de altura. Use azul-claro para orientar a navegação e âmbar para indicar uma edição pendente, sempre com texto quando o estado tiver impacto no fluxo.

## Estrutura e telas

| Tela | Composição e comportamento |
| --- | --- |
| **Abrir save** | Nome do editor, botão **Abrir save** e, quando disponível, mensagem de validação do arquivo escolhido. |
| **Clubes** | Navegação lateral com **Clubes** e **Jogadores**, busca no topo do conteúdo e tabela de clubes. A seleção abre o elenco. |
| **Elenco** | Nome do clube no cabeçalho, filtro de nomes e tabela com jogador, CA e PA. A abertura da ficha oferece retorno ao elenco com filtro e seleção preservados. |
| **Jogadores** | Busca geral por nome, com resultados paginados e colunas de jogador, clube, CA e PA. A seleção abre a ficha. |
| **Jogador** | Nome e clube em destaque. Atalhos no topo levam às seções disponíveis da ficha e preservam os valores em preenchimento. Ao rejeitar uma alteração, mostre o erro junto ao campo ou grupo correspondente, abra a seção recolhida e leve o foco ao ponto de correção. Mostre a alteração pendente ao lado do valor salvo. |
| **Revisar e exportar** | Lista com jogador, campo, valor anterior e novo. Use **Desfazer** na linha para restaurar um campo. Mostre erros de dependência junto à ação. A ação **Exportar cópia** abre o seletor de destino. Após concluir, mostre o caminho gerado. |

O cabeçalho identifica o arquivo ativo. O rodapé informa estados como **Lendo save** ou **2 alterações pendentes**. O botão de exportação só fica disponível quando há alterações válidas. Ao trocar de arquivo com edições pendentes, ofereça cancelar, descartar ou exportar.

Na janela do Tauri, o cabeçalho funciona como barra de título. A área livre e a marca permitem arrastar a janela e alternar entre maximizar e restaurar com dois cliques. Os controles de minimizar, maximizar ou restaurar e fechar ficam à direita de **Abrir save**, com foco visível e rótulos acessíveis.

## Densidade, teclado e estados

- Em 1024 × 768, mantenha navegação, busca, colunas principais e ações visíveis. Em janelas mais estreitas, compacte a barra lateral e permita rolagem dentro da tabela.
- Use cabeçalhos de tabela semânticos, foco visível e ordem de tabulação previsível. A busca, a abertura de fichas e a exportação devem funcionar pelo teclado.
- Distinga seleção, foco e alteração pendente por uma combinação de texto, contorno e cor. Valide contraste de texto de pelo menos 4,5:1 nos estados implementados.
- Cubra os estados sem save, carregamento, busca sem resultados, save compactado, arquivo inválido e falha de exportação com mensagens em português que indiquem a próxima ação.
- Use ícones genéricos e superfícies em CSS. A aplicação usa uma marca própria e seus próprios elementos gráficos.
