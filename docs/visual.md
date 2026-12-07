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

Use ícones SVG de traço na navegação, na barra superior e nos atalhos do Início. A cor acompanha o texto do controle nos estados ativo e desabilitado. Mantenha o rótulo visível junto do ícone. A lupa da busca compacta tem nome acessível e dica ao passar o cursor.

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
| **Abrir save** | Use um único botão **Abrir save** no conteúdo e oculte a navegação e a ação de abertura do cabeçalho até carregar uma carreira. Mostre até cinco recentes com nome e os últimos segmentos da pasta. Inclua mais segmentos para distinguir arquivos de mesmo nome e mostre o caminho completo no foco por teclado ou ao passar o mouse. A seleção reabre o arquivo. A ação **Remover** tira a entrada do histórico local e oferece **Desfazer** para a última remoção. Se um recente estiver indisponível, oriente a localizá-lo pelo seletor. |
| **Clubes** | Busca e filtro pesquisável de país ao lado do título, com cabeçalho e paginação visíveis enquanto a lista rola. Mostre o mesmo nome de país no filtro e abaixo do clube, no idioma da interface quando houver correspondência. Aceite variantes conhecidas nos dois idiomas e mantenha a seleção ao trocar o idioma. Se nome e localização coincidirem no catálogo, inclua a divisão disponível. Se a identidade exibida ainda coincidir, inclua o ID do clube no save. O nome abre a ficha e a ação **Elenco** abre a lista de jogadores. |
| **Clube** | Ficha dividida nas cinco seções do roadmap. Use campos compactos e reserve mais espaço para buscas de vínculos. Em **Identidade e vínculos**, dê acesso direto à identificação do clube e agrupe cores, rivalidades e preferências em blocos recolhíveis. Identifique os estádios pelo nome e expanda o alternativo ao seguir um campo pela revisão. Em **Elenco e comissão**, mantenha o acesso ao elenco e os contratos visíveis, com as operações de comissão agrupadas. Em **Competições e histórico**, mantenha os pódios à vista e separe recordes da temporada, históricos e financeiros. |
| **Finanças e diretoria** | Mantenha saldo, folha semanal e presidente na visão principal. Agrupe diretoria e metas, parcelas, crédito, avisos e demonstrativo em blocos recolhíveis. As parcelas ficam agrupadas por compromisso, com contraparte, valor e prazo. A tabela de cláusulas mostra jogador, direção, contraparte e condição. A ação **Editar** abre o percentual ou o valor da cláusula, e a revisão identifica os dois clubes. O demonstrativo agrupa receitas e despesas em libras. A ficha mantém os valores em preenchimento ao alternar períodos ou páginas de cláusulas. A revisão reabre o bloco e o período da rubrica selecionada. |
| **Elenco** | Nome do clube no cabeçalho, filtros de nome e equipe e tabela com jogador, CA, PA e a ação **Movimentações**. Essa ação abre o painel de contrato e leva o foco às operações da ficha do jogador. Ao voltar, a lista restaura a busca, a equipe e o controle de origem quando ele ainda está disponível. |
| **Jogadores** | Busca por nome e filtro pesquisável de clube junto ao título. Resultados com destaque para o nome, clube em texto secundário e CA e PA alinhados à direita. Os cabeçalhos de CA e PA ordenam todos os resultados filtrados pelo valor preparado ou pelo valor do save. Alterne entre maior primeiro, menor primeiro e ordem por nome. Mantenha o cabeçalho e a paginação visíveis enquanto os resultados rolam. A seleção abre a ficha. |
| **Jogador** | Cabeçalho com nome, clube, posição e navegação pelo elenco ou pela busca de origem. Mostre uma seção por vez e preserve os valores em preenchimento ao trocar de seção. Nos atributos, mantenha CA e PA acima da tabela e mostre o valor anterior nos campos editados. Em caso de erro, abra a seção e o grupo correspondentes e leve o foco ao campo. A barra de ações permite preparar alterações na própria ficha e abrir a revisão geral. Antes de sair com um rascunho, ofereça preparar e continuar, descartar o rascunho ou ficar na ficha. |
| **Revisar e exportar** | Agrupe as alterações por clube e jogador e mostre as contagens por grupo e na sessão. Mantenha os cabeçalhos das colunas e **Exportar cópia** visíveis enquanto a tabela rola. A busca combina nome do clube, nome do jogador e campo, mostra quantas alterações correspondem e expande os grupos encontrados. Permita recolher grupos individualmente ou em conjunto. Cada campo leva à ficha, e a volta restaura o foco e a posição na revisão. **Desfazer** atua na linha. Posicione **Descartar todas as alterações** longe de **Exportar cópia** e confirme o total antes de descartar. A exportação inclui todas as alterações preparadas. A confirmação mostra o caminho da cópia, **Abrir cópia** para torná-la o save ativo e **Mostrar na pasta** para selecioná-la no Explorador de Arquivos. |

O cabeçalho identifica o arquivo ativo. O rodapé informa o estado das operações, como **Lendo save** ou **Exportando cópia**. Na navegação, **Revisar alterações** mostra em âmbar a quantidade de linhas preparadas para revisão. Nas fichas, indique **Rascunho por preparar** enquanto houver edições no formulário. O botão de exportação só fica disponível quando há alterações válidas. Junto a ele, informe que o editor gravará um novo arquivo e preservará o original. Ao trocar de arquivo com edições pendentes, ofereça cancelar, descartar ou exportar.

Mostre falhas de operação em um toast persistente no canto superior direito da área de trabalho. Ofereça **Dispensar** e uma ação de recuperação quando disponível. Se a exportação encontrar um arquivo existente, **Escolher outro nome** reabre o seletor com as alterações preparadas. O toast de sucesso desaparece após cinco segundos e a confirmação com o caminho da cópia continua na revisão. Use o modal para confirmar o descarte. Mantenha avisos de campo e de Configurações junto aos respectivos controles.

Use a mesma barra de ações no rodapé das fichas de clubes e jogadores, com **Revisar alterações** à esquerda de **Preparar alterações**. Mantenha o cabeçalho e a barra de ações visíveis enquanto os campos rolam. Confirme a preparação com o mesmo toast temporário da exportação. Mostre o estado do rascunho, a contagem preparada por ficha e por seção e o valor do save junto aos controles com alterações preparadas.

Na janela do Tauri, o cabeçalho funciona como barra de título. A área livre e a marca permitem arrastar a janela e alternar entre maximizar e restaurar com dois cliques. Os controles de minimizar, maximizar ou restaurar e fechar ficam na extremidade direita, com foco visível e rótulos acessíveis. Com uma carreira aberta, mostre **Abrir outro save** junto a esses controles.

O botão **Configurações** no rodapé abre o modal com **Idioma**, **Moeda** e **Pasta do jogo**. Escreva os nomes dos idiomas na própria língua. A troca atualiza as fichas, os campos da revisão e a tela Sobre e preserva o formulário aberto, a busca e as edições da sessão. Os catálogos da interface validam os parâmetros de interpolação em TypeScript. A ponte Tauri envia chaves de atributos, grupos e tipos de seleção. A apresentação dos clubes traduz o vocabulário conhecido do editor sem reinterpretar os nomes vindos do save.

Em **Moeda**, a opção **Automática** mostra a moeda lida do `game.cfg`. Quando há uma **Pasta do jogo** explícita, mostre seu caminho e ofereça **Detectar pelo save** para voltar a procurar na pasta do save e nas pastas superiores. Se a preferência estiver indisponível, use GBP. Ofereça também a seleção manual da moeda. Nas fichas e na revisão, mostre o valor convertido com o símbolo da moeda e ofereça o valor exato em libras no `?`. Indique a moeda selecionada no rótulo dos campos editáveis. Use os separadores do idioma ativo e aceite até duas casas decimais. Mostre embaixo quanto será gravado em libras inteiras sempre que houver conversão ou arredondamento. Ao trocar de moeda, recalcule a apresentação a partir do valor originalmente digitado.

Quando uma ficha de clube precisa do catálogo da instalação, use a pasta definida em **Configurações**. Sem uma pasta definida, procure na pasta do save e nas pastas superiores. Se o catálogo estiver indisponível, mostre **Selecionar pasta do jogo** junto à orientação sobre nome completo ou equipe vinculada. Guarde a pasta em **Configurações** após validar a escolha manual. A detecção vale para a carreira aberta.

O modal **Sobre** mostra a versão do aplicativo. O aviso de nova versão no rodapé usa âmbar e abre o mesmo modal sem interromper o editor. A seção **Atualizações** mostra o estado da consulta e a barra de progresso do download. Após a verificação do pacote, **Reiniciar e instalar** solicita a instalação.

## Densidade, teclado e estados

Ao abrir um save, mostre o nome do arquivo, a data da carreira quando disponível e a busca de jogadores e clubes na barra superior. A busca fica disponível em todas as telas do save e, em janelas estreitas, abre pelo botão de lupa. Mostre **Início** e **Revisar alterações** com o contador de pendências na barra lateral. No Início, quando o save identificar um único clube com treinador humano, mostre seu nome em uma faixa com atalhos de ficha, elenco e finanças. Quando identificar vários clubes com treinador humano, liste os nomes e mantenha a edição rápida indisponível.

Em **Edição rápida**, mantenha todas as ações visíveis e mostre a equipe e os campos da ação selecionada. **Preparar alterações** adiciona o lote às pendências e abre a revisão. Quando a edição não gera alterações, mostre o resultado no Início. Em CA e PA e nos atributos, ofereça **Escolher jogadores** em um diálogo com busca e rolagem própria. O padrão inclui todos os jogadores elegíveis da equipe selecionada. Na revisão, mostre os valores anteriores e propostos e ofereça **Desfazer lote** junto aos campos de jogador preparados pela edição rápida.

- Em 1024 × 768, mantenha navegação, busca, colunas principais e ações visíveis. Em janelas mais estreitas, compacte a barra lateral e permita rolagem dentro da tabela.
- Nas listas de jogadores e de elenco, aplique a mesma escala de CA e PA. Use vermelho suave de 1 a 59, dourado de 60 a 99, azul de 100 a 139, verde de 140 a 169 e roxo de 170 a 200. Mostre os números em todas as faixas e mantenha os valores fora da escala em cor neutra. Em uma edição pendente, a seta âmbar liga o valor no save ao valor proposto, cada um com a sua cor.
- Na seção de atributos, mantenha CA e PA juntos no topo e distribua o grupo ativo em duas tabelas compactas quando houver espaço. Em janelas estreitas, empilhe as tabelas na mesma ordem de leitura e de tabulação.
- Em Copiar atributos de outro jogador, identifique a origem pelo nome e clube. **Marcar todos** seleciona todos os grupos, CA e PA. Permita excluir campos na prévia, que mostra os valores atual, da origem e projetado no destino. Destaque em âmbar um valor ajustado à escala do destino.
- Em Identidade, agrupe os três campos de nome em uma linha e a data de nascimento e as nacionalidades na linha seguinte quando houver espaço. Em janelas estreitas, mantenha as nacionalidades juntas sempre que couberem. Na data de nascimento, indique a ordem dia, mês e ano e use o mesmo formato no campo, na referência do save e na revisão.
- Ao escolher outra seção de uma ficha, comece no topo sem perder o rascunho. Ao abrir uma alteração pela revisão, revele e focalize o controle correspondente quando disponível, ou a seção da operação. Na volta, restaure a rolagem e focalize a linha de origem quando ela ainda existir.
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
