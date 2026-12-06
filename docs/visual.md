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

## Seletores de opções fixas

Use o `<select>` nativo com a regra compartilhada de `src/style.css`, inclusive em filtros e no seletor de idioma. A largura acompanha o espaço disponível no formulário ou na barra.

| Estado | Estilo |
| --- | --- |
| Padrão | Altura mínima de 34 px, espaçamento interno de 5 px na vertical e 8 px na horizontal. Borda de 1 px em `#60758C`, cantos de 3 px, fundo de painel e texto principal. |
| Foco visível | Contorno azul-claro de 2 px, afastado 2 px da borda. |
| Desabilitado | Atributo `disabled`, fundo da janela, texto secundário e cursor padrão. |
| Erro | Atributo `aria-invalid="true"`, borda na cor de erro e mensagem junto ao campo, associada ao controle. O contorno azul-claro permanece visível quando o campo recebe foco pelo teclado. |

Nas cores dos uniformes, mostre uma amostra de 18 × 18 px com borda ao lado do nome, no campo fechado e na lista. Use o RGB do save e represente **Nenhuma** com uma amostra riscada. Os nomes continuam disponíveis em ambientes que exibem o seletor nativo sem personalização.

## Ajuda contextual dos campos

Use o componente compartilhado de `src/field-help.ts` para explicações opcionais nas fichas de clubes e jogadores. Coloque um botão `?` de 24 × 24 px ao lado do rótulo ou da legenda do grupo, com nome acessível que identifique o assunto. Associe a explicação ao campo ou grupo por `aria-describedby`.

A ajuda abre ao passar o mouse ou focar o botão com Tab. Um clique, toque ou Enter mantém a explicação aberta para leitura. Esc ou um clique fora fecha a ajuda. Mantenha visíveis junto ao campo as mensagens de validação e os avisos que orientam uma ação ou indicam um impedimento.

## Estrutura e telas

| Tela | Composição e comportamento |
| --- | --- |
| **Abrir save** | Botão **Abrir save** e até cinco saves recentes, com nome e pasta. A seleção reabre o arquivo. A ação **Remover** tira a entrada do histórico local. Se um recente estiver indisponível, oriente a localizá-lo pelo seletor. |
| **Clubes** | Busca ao lado do título, cabeçalho da tabela e paginação visíveis enquanto a lista rola. Mostre a cidade do estádio e o país do clube abaixo do nome, quando disponíveis. Se nome e localização coincidirem no catálogo, inclua a divisão disponível. Se a identidade exibida ainda coincidir, inclua o ID do clube no save. O nome abre a ficha e a ação **Elenco** abre a lista de jogadores. |
| **Clube** | Ficha dividida nas cinco seções do roadmap. **Estádio e instalações** identifica o registro principal e o alternativo pelo nome. A revisão mostra os vínculos afetados e devolve o foco ao campo do estádio editado. A seção **Elenco e comissão** leva à ficha dos jogadores pelo elenco. |
| **Finanças e diretoria** | Saldo, folha semanal e presidente acima do seletor de período. As parcelas de transferências ficam agrupadas por compromisso, com contraparte, valor e prazo. A tabela de cláusulas mostra jogador, direção, contraparte e condição. A ação **Editar** abre o percentual ou o valor da cláusula, e a revisão identifica os dois clubes. O demonstrativo agrupa receitas e despesas em libras. A ficha mantém os valores em preenchimento ao alternar períodos ou páginas de cláusulas e volta ao período da rubrica selecionada na revisão. |
| **Elenco** | Nome do clube no cabeçalho, filtros de nome e equipe e tabela com jogador, CA, PA e a ação **Movimentações**. Essa ação abre o painel de contrato e leva o foco às operações da ficha do jogador. Ao voltar, a lista restaura a busca, a equipe e o controle de origem quando ele ainda está disponível. |
| **Jogadores** | Busca por nome junto ao título. Resultados com destaque para o nome, clube em texto secundário e CA e PA alinhados à direita. Mantenha o cabeçalho da tabela e a paginação visíveis enquanto os resultados rolam. A seleção abre a ficha. |
| **Jogador** | Cabeçalho com nome, clube, posição e navegação pelo elenco ou pela busca de origem. Mostre uma seção por vez e preserve os valores em preenchimento ao trocar de seção. Nos atributos, mantenha CA e PA acima da tabela e mostre o valor anterior nos campos editados. Em caso de erro, abra a seção e o grupo correspondentes e leve o foco ao campo. A barra de ações permite preparar alterações na própria ficha e abrir a revisão geral. Antes de sair com um rascunho, ofereça preparar e continuar, descartar o rascunho ou ficar na ficha. |
| **Revisar e exportar** | Agrupe as alterações por clube e jogador e mostre o valor anterior e o novo. Cada campo leva à seção correspondente da ficha. Use **Desfazer** na linha para restaurar um campo. Mostre erros de dependência junto à ação. A ação **Exportar cópia** abre o seletor de destino. Após concluir, mostre o caminho gerado. |

O cabeçalho identifica o arquivo ativo. O rodapé informa estados como **Lendo save** ou **2 alterações pendentes**. O botão de exportação só fica disponível quando há alterações válidas. Ao trocar de arquivo com edições pendentes, ofereça cancelar, descartar ou exportar.

Na janela do Tauri, o cabeçalho funciona como barra de título. A área livre e a marca permitem arrastar a janela e alternar entre maximizar e restaurar com dois cliques. Os controles de minimizar, maximizar ou restaurar e fechar ficam à direita de **Abrir save**, com foco visível e rótulos acessíveis.

O rodapé inclui o seletor **Idioma**, com os nomes dos idiomas escritos na própria língua. A troca atualiza as fichas, os campos da revisão e a tela Sobre e preserva o formulário aberto, a busca e as edições da sessão. Os catálogos da interface validam os parâmetros de interpolação em TypeScript. A ponte Tauri envia chaves de atributos, grupos e tipos de seleção. A apresentação dos clubes traduz o vocabulário conhecido do editor sem reinterpretar os nomes vindos do save.

O seletor **Moeda** fica no rodapé junto a **Idioma**. **Automática** mostra a moeda lida do `game.cfg` na pasta indicada ou em uma pasta superior à do save. Se a preferência estiver indisponível, use GBP. Ofereça também a seleção manual da moeda. Nas fichas e na revisão, mostre o valor convertido com o símbolo da moeda e ofereça o valor exato em libras no `?`. Indique a moeda selecionada no rótulo dos campos editáveis. Use os separadores do idioma ativo e aceite até duas casas decimais. Mostre embaixo quanto será gravado em libras inteiras sempre que houver conversão ou arredondamento. Ao trocar de moeda, recalcule a apresentação a partir do valor originalmente digitado.

O rodapé mostra a versão do aplicativo em texto secundário junto de **Sobre**. O aviso de nova versão usa âmbar e abre o mesmo modal sem interromper o editor. A seção **Atualizações** mostra o estado da consulta e a barra de progresso do download. Após a verificação do pacote, **Reiniciar e instalar** solicita a instalação.

## Densidade, teclado e estados

- Em 1024 × 768, mantenha navegação, busca, colunas principais e ações visíveis. Em janelas mais estreitas, compacte a barra lateral e permita rolagem dentro da tabela.
- Nas listas de jogadores e de elenco, aplique a mesma escala de CA e PA. Use vermelho suave de 1 a 59, dourado de 60 a 99, azul de 100 a 139, verde de 140 a 169 e roxo de 170 a 200. Mostre os números em todas as faixas e mantenha os valores fora da escala em cor neutra. Em uma edição pendente, a seta âmbar liga o valor no save ao valor proposto, cada um com a sua cor.
- Na seção de atributos, mantenha CA e PA juntos no topo e distribua o grupo ativo em duas tabelas compactas quando houver espaço. Em janelas estreitas, empilhe as tabelas na mesma ordem de leitura e de tabulação.
- Em Copiar atributos de outro jogador, identifique a origem pelo nome e clube. **Marcar todos** seleciona todos os grupos, CA e PA. Permita excluir campos na prévia, que mostra os valores atual, da origem e projetado no destino. Destaque em âmbar um valor ajustado à escala do destino.
- Em Identidade, agrupe os três campos de nome em uma linha e a data de nascimento e as nacionalidades na linha seguinte quando houver espaço. Em janelas estreitas, mantenha as nacionalidades juntas sempre que couberem.
- Em Seleção, alinhe a convocação, as partidas e os gols quando houver espaço. Mantenha partidas e gols juntos em janelas estreitas e mostre a restrição à nacionalidade primária logo abaixo dos campos.
- Em Elenco e condição, identifique a equipe no clube e mantenha moral, condição física, ritmo e camisa juntos. Mostre os prazos de lesão em paralelo e use uma linha por suspensão, com data, total e jogos cumpridos quando aplicável. Quando os dois painéis estiverem presentes, coloque-os lado a lado se houver largura.
- Na seção Contrato, agrupe os termos, os bônus e as cláusulas em grades compactas. Mostre Transferência e Novo empréstimo lado a lado quando ambos estiverem disponíveis e couberem. Empilhe os painéis em janelas estreitas.
- Em Preferências, mostre favoritos e rejeitados lado a lado para clubes e, abaixo, para pessoas. Em janelas estreitas, empilhe as listas de cada par.
- Em **Rivalidades**, mostre a direção abaixo de cada vaga preenchida. A ação de referência inversa aparece junto à vaga, e a revisão identifica o clube em que a vaga foi alterada.
- Em Histórico, use linhas e campos numéricos compactos, com clube e categoria na mesma célula. Posicione a paginação no cabeçalho da seção e mantenha a rolagem horizontal dentro da tabela quando necessário.
- Em Competições e histórico do clube, a tabela mostra ano, competição e colocação. A ação **Editar pódio** abre o ano e as três colocações no mesmo formulário. Na revisão, mostre o pódio anterior, o novo e os clubes afetados.
- No mesmo painel, mostre a temporada e o andamento do calendário verificado. Em saves compatíveis com a troca de divisão, ofereça a escolha de um clube da outra divisão junto aos dados da divisão atual. A revisão mostra os dois clubes e permite desfazer a troca por qualquer uma das linhas.
- Em Elenco e comissão do clube, a tabela mostra integrantes, cargos, salários semanais e vencimentos. A edição salarial usa o valor gravado no save. O vencimento tem campo de data nos vínculos ativos de prazo fixo elegíveis. A revisão identifica o integrante e permite desfazer cada termo individualmente. Use a legenda de contrato sem prazo fixo e indique termos indisponíveis em cada célula.
- A troca de treinadores principais usa busca por clube ou treinador. Mostra o nome do treinador junto ao clube candidato e registra os dois clubes na revisão, com desfazer conjunto.
- Em Revisar alterações, use linhas compactas, reserve a mesma largura para os valores no save e os novos e mantenha as ações de desfazer em uma coluna estreita.
- Use cabeçalhos de tabela semânticos, foco visível e ordem de tabulação previsível. A busca, a abertura de fichas e a exportação devem funcionar pelo teclado.
- Quando a escolha exigir busca, use o campo de busca e seleção compartilhado. Exiba os resultados junto ao campo e permita navegar com as setas, confirmar com Enter e fechar com Esc. Use um seletor simples para opções fixas e curtas.
- Distinga seleção, foco e alteração pendente por uma combinação de texto, contorno e cor. Valide contraste de texto de pelo menos 4,5:1 nos estados implementados.
- Cubra os estados sem save, carregamento, busca sem resultados, save compactado, arquivo inválido e falha de exportação com mensagens localizadas que indiquem a próxima ação.
- Use ícones genéricos e superfícies em CSS. A aplicação usa uma marca própria e seus próprios elementos gráficos.
