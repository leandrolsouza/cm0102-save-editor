# Guia visual

A interface remete ao Championship Manager 01/02 pelo ritmo de navegação, pela densidade das tabelas e pelos painéis sóbrios. O editor terá identidade própria, com tipografia, cores, ícones e composição originais. Use as capturas para estudar a hierarquia e a disposição das informações. [Capturas do CM 01/02 no MobyGames](https://www.mobygames.com/game/5179/championship-manager-season-0102/screenshots/windows/) · [Arquivo de jogadores do CM0102.co.uk](https://cm0102.co.uk/about/)

## Aparência

Em **Configurações → Aparência**, aplique o tema, a densidade e o tamanho do texto sem recriar a ficha aberta. Guarde as escolhas localmente. **Restaurar aparência** volta ao tema escuro, densidade compacta e texto de 14 px. Preserve idioma, moeda, pasta do jogo e rascunhos.

Ofereça texto de 14, 15 ou 16 px. Dimensione os metadados e títulos em relação ao tamanho escolhido. A densidade confortável amplia o espaço dos campos e usa linhas de pelo menos 40 px nas tabelas principais. Preserve a rolagem interna do conteúdo das configurações e o botão de fechar em janelas baixas.

No tema claro, use fundo `#F4F7FB`, painéis brancos, texto `#12273C` e destaque `#005581`. Preserve as faixas de nota e os grupos de posição com fundos claros e texto escuro. Mantenha contraste de pelo menos 4,5 para 1 entre o texto comum e o fundo. No modo de cores forçadas, sublinhe a seleção e preserve o contorno do foco pelo teclado.

Guarde o tamanho normal da janela e a posição relativa à área útil do monitor em pixels lógicos. Registre a maximização separadamente. Ao restaurar, limite a janela à área útil disponível e use o monitor principal se o anterior estiver ausente.

## Paleta escura

| Uso | Cor |
| --- | --- |
| Fundo da janela | `#0D1724` |
| Barra lateral e cabeçalho | `#142235` |
| Painéis e linhas alternadas | `#1B2D43` / `#21364E` |
| Bordas e divisórias | `#344B63` |
| Fundo de seleção | `#20415A` |
| Confirmação de sucesso | `#83DDB0` |
| Texto principal | `#EDF2F7` |
| Texto secundário | `#B7C5D4` |
| Seleção e foco | `#9DD9EF` |
| Alterações pendentes | `#F2CA77` |
| Erro | `#FFB4AA` |

Use Segoe UI ou a fonte de sistema. Títulos de tela de 20–22 px, controles e texto de 14 px, metadados de 13 px. Use numerais tabulares e alinhamento à direita nas colunas de CA e PA. Prefira bordas de 1 px, cantos de 2 a 4 px e linhas de tabela com 32 px de altura. Use azul-claro para orientar a navegação e âmbar para indicar uma edição pendente, sempre com texto quando o estado tiver impacto no fluxo.

Use ícones SVG de traço na navegação, na barra superior e nos atalhos do Início. A cor acompanha o texto do controle nos estados ativo e desabilitado. Mantenha o rótulo visível junto do ícone. A lupa da busca compacta tem nome acessível e dica ao passar o cursor.

## Hierarquia e estados de edição

Separe **Base de dados** e **Gestão** no menu lateral. Em janelas de até 650 px de altura, oculte apenas os títulos dos grupos e preserve as opções. A revisão tem uma divisória e um contador âmbar preenchido. Quando a revisão estiver vazia, explique como preparar alterações e ofereça o retorno ao Início. Após exportar, priorize a confirmação da cópia.

Nas fichas, use o nome em 24 px ou 20 px em modo compacto. Sublinhe a seção ativa em azul-claro. Use um contorno na categoria de atributos selecionada. Reserve o botão preenchido em azul-claro para a ação principal, mantenha ações auxiliares discretas e identifique descartes em vermelho.

Na ficha de jogador, atualize CA, PA e a diferença PA − CA durante a edição. Calcule a diferença apenas quando ambas as notas estiverem entre 1 e 200. Deixe os valores internos de atributos ocultos por padrão e guarde a preferência localmente. Na busca, permita remover cada critério aplicado, tratando os dois limites de uma faixa como um único filtro. Guarde as colunas escolhidas separadamente para a busca e o elenco, mantendo o nome e as ações disponíveis.

O rascunho usa borda e fundo levemente âmbar. A edição preparada usa uma faixa âmbar na borda interna esquerda. Preserve a indicação textual no rodapé, o foco por teclado e a prioridade visual dos erros. Mostre valores originais quando houver diferenças. Preserve referências que expliquem unidades, valores especiais e conversões, inclusive antes de editar.

## Seletores de opções fixas

Use o `<select>` nativo com a regra compartilhada de `src/style.css`, inclusive em filtros e no seletor de idioma. A largura acompanha o espaço disponível no formulário ou na barra.

| Estado | Estilo |
| --- | --- |
| Padrão | Altura mínima de 34 px, espaçamento interno de 5 px na vertical e 8 px na horizontal. Borda de 1 px em `#60758C`, cantos de 3 px, fundo de painel e texto principal. |
| Foco visível | Contorno azul-claro de 2 px, afastado 2 px da borda. |
| Desabilitado | Atributo `disabled`, fundo da janela, texto secundário e cursor padrão. |
| Erro | Atributo `aria-invalid="true"`, borda na cor de erro e mensagem junto ao campo, associada ao controle. O contorno azul-claro permanece visível quando o campo recebe foco pelo teclado. |

Nas cores dos uniformes, mostre uma amostra de 18 × 18 px com borda ao lado do nome, no campo fechado e na lista. Use o RGB do save e represente **Nenhuma** com uma amostra riscada. Os nomes continuam disponíveis em ambientes que exibem o seletor nativo sem personalização.

## Campos de data

Exiba e aceite datas completas em dia/mês/ano nos dois idiomas da interface. Ofereça um botão de calendário nos campos editáveis. Na digitação, aceite até oito dígitos e insira cada barra assim que o usuário preencher o dia ou o mês. Ao colar, aproveite os dígitos do texto. Indique o formato no campo e associe a mensagem de erro à data inválida. Converta a entrada para `AAAA-MM-DD` ao montar os dados enviados ao núcleo.

## Alinhamento dos formulários

Nas grades das fichas, reserve uma linha compartilhada para os rótulos. Alinhe o topo dos controles na mesma linha quando um rótulo quebrar. Use 34 px como altura mínima para os campos das grades e das barras de filtro. Mantenha referências, valores preparados e mensagens de erro abaixo do próprio controle. Nas tabelas de edição, preserve a densidade definida para cada tabela.

## Campos de dinheiro

Aceite dígitos e separadores do idioma da interface, com sinal negativo nos campos que permitem valores negativos. Formate a quantia válida ao sair do campo. Na transferência, mostre o preço pedido e o salário semanal do save como referências na moeda selecionada. Comece a nova proposta em branco e preencha o preço pedido apenas quando o usuário acionar o botão correspondente.

## Comportamento da janela

Na janela mínima de 640 × 480, mantenha a revisão com o contador visível sem rolagem horizontal na barra lateral. Até 650 px de altura, oculte o campo decorativo e limite a altura do cabeçalho das fichas para reservar espaço aos campos. Permita rolar cabeçalhos excepcionalmente altos. Confira nome, navegação entre registros e ações de preparo nos dois idiomas.

Até 950 px de largura ou 650 px de altura, ofereça **Filtros** na comissão e nas contratações. Recolher o grupo preserva os critérios e mostra quantos estão ativos. Mantenha a busca por nome da comissão sempre acessível. Na edição rápida, alinhe campos que compartilham a mesma linha e leve o foco ao formulário quando ele ficar abaixo da seleção e fora da área visível.

Nos campos convertidos, exiba o multiplicador da instalação junto ao código da moeda quando for diferente de 1. Use o mesmo formato de Configurações, como **GBP ×2,5**. Diferencie a quantia apresentada no jogo do valor gravado em libras.

Desative as sugestões de preenchimento do navegador nos formulários e nas buscas. Na janela do Tauri, desative o menu de contexto do navegador e preserve os atalhos de edição dos campos e as sugestões de busca do próprio app.

## Ajuda contextual dos campos

Use o componente compartilhado de `src/field-help.ts` para explicações opcionais nas fichas de clubes e jogadores. Coloque um botão `?` de 24 × 24 px ao lado do rótulo ou da legenda do grupo, com nome acessível que identifique o assunto. Associe a explicação ao campo ou grupo por `aria-describedby`.

A ajuda abre ao passar o mouse ou focar o botão com Tab. Um clique, toque ou Enter mantém a explicação aberta para leitura. Esc ou um clique fora fecha a ajuda. Mantenha visíveis junto ao campo as mensagens de validação e os avisos que orientam uma ação ou indicam um impedimento.

## Estrutura e telas

Adapte o Início à largura disponível depois da barra lateral. Disponha os grupos de Edição rápida em uma coluna, em duas colunas ou em uma fileira de quatro. Posicione o formulário abaixo dos grupos em janelas compactas e ao lado quando ambos tiverem espaço para os controles. Deixe diretórios, elencos, contratações, diagnóstico e revisão com mais largura para as tabelas. Mantenha a rolagem horizontal dentro das tabelas e preserve os campos compactos nas fichas.

Para um único clube comandado pelo usuário, mostre saldo, verba estimada, folha semanal registrada, tamanho do elenco e CA média. Use um travessão para dados ausentes e destaque saldos negativos em vermelho. Nas edições de jogadores em lote, mostre o total de jogadores e campos afetados antes de preparar o lote. Recalcule os totais ao mudar a seleção.

Nas fichas e no elenco, mostre o caminho de navegação acima do título. Use botões em azul-claro para as etapas anteriores, separadores discretos e texto principal para a tela atual. Em espaços estreitos, recolha as etapas mais antigas em **…** e mantenha o retorno imediato e a tela atual visíveis. Use o fluxo de saída da ficha para proteger rascunhos e restaure o contexto da lista ou da revisão ao retornar.

| Tela | Composição e comportamento |
| --- | --- |
| **Abrir save** | Use um único botão **Abrir save** no conteúdo e oculte a navegação e a ação de abertura do cabeçalho até carregar uma carreira. Mostre até cinco recentes com nome e os últimos segmentos da pasta. Inclua mais segmentos para distinguir arquivos de mesmo nome e mostre o caminho completo no foco por teclado ou ao passar o mouse. A seleção reabre o arquivo. A ação **Remover** tira a entrada do histórico local e oferece **Desfazer** para a última remoção. Se um recente estiver indisponível, oriente a localizá-lo pelo seletor. |
| **Clubes** | Busca e filtro pesquisável de país ao lado do título, com cabeçalho e paginação visíveis enquanto a lista rola. Mostre o mesmo nome de país no filtro e abaixo do clube, no idioma da interface quando houver correspondência. Aceite variantes conhecidas nos dois idiomas e mantenha a seleção ao trocar o idioma. Se nome e localização coincidirem no catálogo, inclua a divisão disponível. Se a identidade exibida ainda coincidir, inclua o ID do clube no save. O nome abre a ficha e a ação **Elenco** abre a lista de jogadores. |
| **Clube** | Ficha dividida nas cinco seções do roadmap. Use campos compactos e reserve mais espaço para buscas de vínculos. Em **Identidade e vínculos**, dê acesso direto à identificação do clube e agrupe cores, rivalidades e preferências em blocos recolhíveis. Identifique os estádios pelo nome e expanda o alternativo ao seguir um campo pela revisão. Em **Elenco e comissão**, mantenha o acesso ao elenco e os contratos visíveis, com as operações de comissão agrupadas. Em **Competições e histórico**, mantenha os pódios à vista e separe recordes da temporada, históricos e financeiros. |
| **Finanças e diretoria** | Mantenha saldo, folha semanal e presidente na visão principal. Agrupe diretoria e metas, parcelas, crédito, avisos e demonstrativo em blocos recolhíveis. As parcelas ficam agrupadas por compromisso, com contraparte, valor e prazo. A tabela de cláusulas mostra jogador, direção, contraparte e condição. A ação **Editar** abre o percentual ou o valor da cláusula, e a revisão identifica os dois clubes. O demonstrativo agrupa receitas e despesas em libras. A ficha mantém os valores em preenchimento ao alternar períodos ou páginas de cláusulas. A revisão reabre o bloco e o período da rubrica selecionada. |
| **Elenco** | Nome do clube no cabeçalho, filtros de nome e equipe e tabela com jogador, posição do CM, CA, PA e ações. Os cabeçalhos de jogador, posição, CA e PA alternam entre as duas direções. Em ordem crescente, as posições vão do gol ao ataque. Considere valores preparados na posição, no CA e no PA. **Movimentações** abre o painel de contrato e leva o foco às operações da ficha do jogador. Ao voltar, a lista restaura a busca, a equipe, a ordem e o controle de origem quando disponível. |
| **Movimentações do jogador** | Mostre o novo acordo e o novo empréstimo em grupos recolhíveis de largura total, um por linha. |
| **Jogadores** | Busca por nome e filtro pesquisável de clube junto ao título. Nos filtros avançados, use caixas de seleção para posições e lados. Nacionalidade usa a mesma busca por país de Clubes, com digitação, setas e Enter. Mostre jogador, posição do CM, clube e CA e PA alinhados à direita. Os cabeçalhos de jogador, posição, CA e PA alternam entre os dois sentidos e ordenam todos os resultados filtrados antes da paginação, como no elenco. Considere os valores preparados de posição, CA e PA. Mantenha o cabeçalho e a paginação visíveis enquanto os resultados rolam. A seleção abre a ficha. |
| **Jogador** | Cabeçalho com nome, clube, posição e navegação pelo elenco ou pela busca de origem. Mostre uma seção por vez e preserve os valores em preenchimento ao trocar de seção. Nos atributos, mantenha CA e PA acima da tabela e mostre o valor anterior nos campos editados. Em caso de erro, abra a seção e o grupo correspondentes e leve o foco ao campo. A barra de ações permite preparar alterações na própria ficha e abrir a revisão geral. Antes de sair com um rascunho, ofereça preparar e continuar, descartar o rascunho ou ficar na ficha. |
| **Comissão técnica** | Na ficha individual, use as seções Contrato, Atributos e Movimentações. Preserve o rascunho ao alternar entre as seções e mostre a contagem de alterações preparadas em Contrato e Atributos. A revisão revela a seção e leva o foco ao campo alterado. Use Anterior e Próximo para seguir os filtros e a ordem da lista de origem, inclusive entre páginas. Ao voltar, focalize o profissional ativo na lista. |
| **Revisar e exportar** | Agrupe as alterações por clube e jogador e mostre as contagens por grupo e na sessão. Mantenha os cabeçalhos das colunas e **Exportar cópia** visíveis enquanto a tabela rola. A busca combina nome do clube, nome do jogador e campo, mostra quantas alterações correspondem e expande os grupos encontrados. Permita recolher grupos individualmente ou em conjunto. Cada campo leva à ficha, e a volta restaura o foco e a posição na revisão. **Desfazer** atua na linha. Posicione **Descartar todas as alterações** longe de **Exportar cópia** e confirme o total antes de descartar. A exportação inclui todas as alterações preparadas. A confirmação mostra o caminho da cópia, **Abrir cópia** para torná-la o save ativo e **Mostrar na pasta** para selecioná-la no Explorador de Arquivos. |

O cabeçalho identifica o arquivo ativo. O rodapé informa o estado das operações, como **Lendo save** ou **Exportando cópia**. Na navegação, **Revisar alterações** mostra em âmbar a quantidade de linhas preparadas para revisão. Nas fichas, indique **Rascunho por preparar** enquanto houver edições no formulário. O botão de exportação só fica disponível quando há alterações válidas. Junto a ele, informe que o editor gravará um novo arquivo e preservará o original. Ao trocar de arquivo com edições pendentes, ofereça cancelar, descartar ou exportar.

Mostre falhas de operação em um toast persistente no canto superior direito da área de trabalho. Ofereça **Dispensar** e uma ação de recuperação quando disponível. Se a exportação encontrar um arquivo existente, **Escolher outro nome** reabre o seletor com as alterações preparadas. O toast de sucesso desaparece após cinco segundos e a confirmação com o caminho da cópia continua na revisão. Use o modal para confirmar o descarte. Mantenha avisos de campo e de Configurações junto aos respectivos controles.

Use a mesma barra de ações no rodapé das fichas de clubes e jogadores, com **Revisar alterações** à esquerda de **Preparar alterações**. Mantenha o cabeçalho e a barra de ações visíveis enquanto os campos rolam. Confirme a preparação com o mesmo toast temporário da exportação. Mostre o estado do rascunho, a contagem preparada por ficha e por seção e o valor do save junto aos controles com alterações preparadas.

Na janela do Tauri, o cabeçalho funciona como barra de título. A área livre e a marca permitem arrastar a janela e alternar entre maximizar e restaurar com dois cliques. Os controles de minimizar, maximizar ou restaurar e fechar ficam na extremidade direita, com foco visível e rótulos acessíveis. Com uma carreira aberta, mostre **Abrir outro save** junto a esses controles.

O botão **Configurações** no rodapé abre o modal com **Idioma**, **Moeda**, **Aparência** e **Pasta do jogo**. Escreva os nomes dos idiomas na própria língua. A troca atualiza as fichas, os campos da revisão e a tela Sobre e preserva o formulário aberto, a busca e as edições da sessão. Os catálogos da interface validam os parâmetros de interpolação em TypeScript. A ponte Tauri envia chaves de atributos, grupos e tipos de seleção. A apresentação dos clubes traduz o vocabulário conhecido do editor sem reinterpretar os nomes vindos do save.

Em **Moeda**, a opção **Automática** mostra a moeda lida do `game.cfg`. Quando há uma **Pasta do jogo** explícita, mostre seu caminho e ofereça **Detectar pelo save** para voltar a procurar na pasta do save e nas pastas superiores. Se a preferência estiver indisponível, use GBP. Ofereça também a seleção manual da moeda. Nas fichas e na revisão, mostre o valor convertido com o símbolo da moeda e ofereça o valor exato em libras no `?`. Indique a moeda selecionada no rótulo dos campos editáveis. Use os separadores do idioma ativo e aceite até duas casas decimais. Mostre embaixo quanto será gravado em libras inteiras sempre que houver conversão ou arredondamento. Ao trocar de moeda, recalcule a apresentação a partir do valor originalmente digitado.

Quando uma ficha de clube precisa do catálogo da instalação, use a pasta definida em **Configurações**. Sem uma pasta definida, procure na pasta do save e nas pastas superiores. Se o catálogo estiver indisponível, mostre **Selecionar pasta do jogo** junto à orientação sobre nome completo ou equipe vinculada. Guarde a pasta em **Configurações** após validar a escolha manual. A detecção vale para a carreira aberta.

O modal **Sobre** mostra a versão do aplicativo. O aviso de nova versão no rodapé usa âmbar e abre o mesmo modal sem interromper o editor. A seção **Atualizações** mostra o estado da consulta e a barra de progresso do download. Após a verificação do pacote, **Reiniciar e instalar** solicita a instalação.

## Densidade, teclado e estados

Ao abrir um save, mostre o nome do arquivo, a data da carreira quando disponível e a busca de jogadores e clubes na barra superior. A busca fica disponível em todas as telas do save e, em janelas estreitas, abre pelo botão de lupa. Mostre **Início** e **Revisar alterações** com o contador de pendências na barra lateral. No Início, quando o save identificar um único clube com treinador humano, mostre seu nome em uma faixa com atalhos de ficha, elenco e finanças. Quando identificar vários clubes com treinador humano, liste os nomes e mantenha a edição rápida indisponível.

Na faixa do clube, mostre o nome em destaque e os atalhos à direita quando houver espaço. Mantenha a data da carreira na barra superior. Use o estilo secundário em **Abrir outro save**.

Em **Edição rápida**, agrupe as ações em Recuperação, Desempenho, Contratos e Finanças. Mostre **Destruir rival** em uma linha própria ao final. Destaque a seleção em azul-claro e mostre o título da ação, os campos e o botão principal em um painel à direita, que passa para baixo da grade quando faltar espaço. **Preparar alterações** adiciona o lote às pendências e abre a revisão. Quando a edição não gera alterações, mostre o resultado no Início. Em CA e PA e nos atributos, ofereça **Escolher jogadores** em um diálogo com busca e rolagem própria. O padrão inclui todos os jogadores elegíveis da equipe selecionada. Na revisão, mostre os valores anteriores e propostos e ofereça **Desfazer lote** junto aos campos de jogador preparados pela edição rápida.

Para uma predefinição de atributos, **Conferir alterações** abre o diálogo com as notas atuais e propostas por jogador. Mostre primeiro os jogadores sugeridos pela posição, pré-selecionados e acompanhados das notas de aptidão que qualificaram a sugestão. Quando a função exigir aptidão lateral, mostre as notas de direita e esquerda que atingirem o mínimo. Em funções centrais com requisito de lado, mostre a nota de centro. Mantenha os demais jogadores com alterações disponíveis na lista, para inclusão manual. **Preparar alterações** aplica a seleção confirmada e fica disponível quando pelo menos um jogador está marcado.

Em Lateral, Ala, Meia aberto e Ponta, mostre **Lado para sugestões** antes de abrir a prévia. **Ambos** inclui sugestões que qualificam por qualquer um dos lados. **Direita** e **Esquerda** exigem aptidão no lado escolhido, e a prévia ainda mostra os dois valores quando ambos qualificam.

Na prévia de predefinições, deixe a busca e as ações de seleção acima da lista com rolagem própria. Separe nome, indicação de sugestão e aptidões das notas atuais e propostas. Use a cor de pendência na nota proposta. Mantenha a contagem e as ações de confirmação no rodapé do diálogo.

Mostre as aptidões que qualificaram cada sugestão com os mesmos indicadores de posição e lado das listas do app, acrescentando a nota de cada segmento.

Em **Melhorar comissão técnica**, use a mesma apresentação de antes e depois e mostre o cargo do profissional junto ao nome. Pré-selecione os cargos sugeridos para a área e deixe os demais profissionais elegíveis disponíveis para escolha. A nota mínima começa em 20.

Em **Renovar contratos de jogadores**, comece com três anos a acrescentar. Mostre o vencimento atual, o proposto e o salário semanal mantido. Pré-selecione os jogadores com vencimento em até um ano da carreira e deixe os demais contratos elegíveis disponíveis para seleção.

Em **Renovar contratos da comissão**, use a mesma prévia, com a função de cada profissional ao lado do nome. Mantenha disponíveis os demais profissionais com contrato elegível e permita ajustar a seleção antes de preparar o lote.

Em **Destruir rival**, use a busca paginada de clubes e mostre o clube no título da prévia. Exiba o caixa e os efeitos por jogador com valores antes e depois. Comece com os quatro efeitos disponíveis ativos e permita desativá-los em grupo ou ajustar os alvos individualmente.

Vincule a lesão e a inclusão do adversário na lista de clubes rejeitados à mesma caixa de seleção. Exiba a primeira vaga vazia ou, se a lista estiver cheia, peça a escolha da vaga e mostre qual clube será substituído antes de preparar o lote.

- Em 1024 × 768, mantenha navegação, busca, colunas principais e ações visíveis. Em janelas mais estreitas, compacte a barra lateral e permita rolagem dentro da tabela.
- Nas listas de jogadores e de elenco, aplique a mesma escala de CA e PA. Use vermelho suave de 1 a 59, dourado de 60 a 99, azul de 100 a 139, verde de 140 a 169 e roxo de 170 a 200. Mostre os números em todas as faixas e mantenha os valores fora da escala em cor neutra. Em uma edição pendente, a seta âmbar liga o valor no save ao valor proposto, cada um com a sua cor.
- Use o mesmo selo de posição nas listas de Jogadores, Elenco e oportunidades de Contratações, no diagnóstico do elenco e no cabeçalho da ficha do jogador. Aplique dourado aos goleiros, azul à defesa, verde ao meio-campo e coral ao ataque. Para jogadores versáteis, use um segmento por função, com a cor da respectiva linha. Mostre os lados em um segmento neutro. Localize as siglas e disponibilize a descrição completa ao passar o mouse e para leitores de tela. No diagnóstico, a descrição identifica a vaga tática, como lateral esquerdo ou ponta direita.
- Na seção de atributos, mantenha CA e PA juntos no topo e distribua o grupo ativo em duas tabelas compactas quando houver espaço. Em janelas estreitas, empilhe as tabelas na mesma ordem de leitura e de tabulação.
- Em Copiar atributos de outro jogador, identifique a origem pelo nome e clube. **Marcar todos** seleciona todos os grupos, CA e PA. Permita excluir campos na prévia, que mostra os valores atual, da origem e projetado no destino. Destaque em âmbar um valor ajustado à escala do destino.
- Em Identidade, agrupe os três campos de nome em uma linha e a data de nascimento e as nacionalidades na linha seguinte quando houver espaço. Em janelas estreitas, mantenha as nacionalidades juntas sempre que couberem. Na data de nascimento, indique a ordem dia, mês e ano e use o mesmo formato no campo, na referência do save e na revisão.
- Ao escolher outra seção de uma ficha, comece no topo sem perder o rascunho. Ao abrir uma alteração pela revisão, revele e focalize o controle correspondente quando disponível, ou a seção da operação. Na volta, restaure a rolagem e focalize a linha de origem quando ela ainda existir.
- Em Seleção, alinhe a convocação, as partidas e os gols quando houver espaço. Mantenha partidas e gols juntos em janelas estreitas e mostre a restrição à nacionalidade primária logo abaixo dos campos.
- Em Elenco e condição, identifique a equipe no clube e mantenha moral, condição física, ritmo e camisa juntos. Mostre os prazos de lesão em paralelo e use uma linha por suspensão, com data, total e jogos cumpridos quando aplicável. Quando os dois painéis estiverem presentes, coloque-os lado a lado se houver largura.
- Na seção Contrato, agrupe os termos, os bônus e as cláusulas em grades compactas. Alinhe o topo dos controles de cada linha mesmo quando os rótulos quebrarem. Mantenha referências e erros junto aos respectivos campos. Mostre Transferência e Novo empréstimo em linhas próprias. Reduza as colunas da transferência conforme a largura do painel e mantenha cada bônus junto à contagem de jogos sempre que couberem.
- Em Preferências, mostre favoritos e rejeitados lado a lado para clubes e, abaixo, para pessoas. Em janelas estreitas, empilhe as listas de cada par.
- Em **Rivalidades**, mostre a direção abaixo de cada vaga preenchida. A ação de referência inversa aparece junto à vaga, e a revisão identifica o clube em que a vaga foi alterada.
- Em Histórico, use linhas e campos numéricos compactos, com clube e categoria na mesma célula. Posicione a paginação no cabeçalho da seção e mantenha a rolagem horizontal dentro da tabela quando necessário.
- Em Competições e histórico do clube, a tabela mostra ano, competição e colocação. A ação **Editar pódio** abre o ano e as três colocações no mesmo formulário. Na revisão, mostre o pódio anterior, o novo e os clubes afetados.
- No mesmo painel, mostre a temporada e o andamento do calendário verificado. Em saves compatíveis com a troca de divisão, ofereça a escolha de um clube da outra divisão junto aos dados da divisão atual. A revisão mostra os dois clubes e permite desfazer a troca por qualquer uma das linhas.
- Em Elenco e comissão do clube, a tabela mostra integrantes, cargos, salários semanais e vencimentos. A edição salarial usa o valor gravado no save. O vencimento tem campo de data nos vínculos ativos de prazo fixo elegíveis. A revisão identifica o integrante e permite desfazer cada termo individualmente. Use a legenda de contrato sem prazo fixo e indique termos indisponíveis em cada célula.
- A troca de treinadores principais usa busca por clube ou treinador. Mostra o nome do treinador junto ao clube candidato e registra os dois clubes na revisão, com desfazer conjunto.
- Em Revisar alterações, use linhas compactas, reserve a mesma largura para os valores no save e os novos e mantenha as ações individuais de desfazer em uma coluna estreita. Para CA e PA entre 1 e 200, mostre a diferença com sinal ao lado do novo valor. Se todas as pendências forem de um único lote de edição rápida de jogadores, ofereça **Desfazer lote** uma única vez junto aos totais.
- Combine a busca da revisão com o filtro por campo. Mostre a quantidade de resultados, permita limpar ambos e destaque que a cópia inclui também as alterações ocultas. **Ctrl+F** leva à busca da revisão e **Ctrl+K** à busca global do save. Preserve o foco dos diálogos abertos.
- Em **Contratações** e no **Diagnóstico do elenco**, mostre junto ao título o clube comandado no save. Se o save tiver mais de um clube com treinador humano, use o primeiro clube identificado. Sem um clube comandado, mostre o motivo da indisponibilidade.
- Em **Contratações**, alinhe os quatro filtros principais se houver espaço. Mostre a quantidade de jogadores exibidos na categoria. **Limpar filtros** mantém a categoria, a ordenação e a opção de mostrar PA. No diagnóstico, indique com texto e cor se faltam titulares, faltam reservas ou a posição está coberta. Explique Δ CA junto ao cabeçalho e mantenha as restrições visíveis ao filtrar por disponibilidade.
- Em **Competições**, separe os controles do calendário da navegação. Centralize o placar entre os clubes. Ofereça ajuda sobre os códigos de fase junto ao seletor. Mantenha avisos de conflito e restrições de edição visíveis.
- Diferencie sucesso e erro por ícone, texto e cor. Nos diálogos de edição, separe as ações do conteúdo e destaque a ação principal. Ao carregar dados, acompanhe o texto com um indicador visual. Com movimento reduzido, mantenha o indicador estático e omita as transições.
- Em **Contratações**, mostre os seletores de posição e lado lado a lado. Logo abaixo, ofereça **Bons e baratos**, **Sem clube** e **Jovens promessas**. Mostre o limite de taxa e a referência salarial nas categorias que incluem jogadores com clube. Os cabeçalhos alternam o sentido de ordenação dos candidatos da lista e deixam os valores indisponíveis no fim. Ao voltar de uma ficha, restaure a categoria, os filtros, a ordenação e o foco na linha de origem. Mostre o PA dos jovens somente quando solicitado.
- Dê ao **Diagnóstico do elenco** um item próprio na barra lateral. Mostre a formação e as lacunas de titulares ou reservas. **Ver oportunidades** abre Contratações com a posição e o lado da vaga selecionados. Ao alternar entre os itens da barra lateral, preserve a formação e os filtros durante a carreira aberta.
- Na coluna **Posição no CM** e no cabeçalho da ficha do jogador, mostre as posições separadas por barras e os lados entre parênteses, como em **Defesa/Médio Defensivo (Esquerda)**. Na vitrine, **Posição no CM** e **Lado** são filtros independentes. O atalho no diagnóstico preenche os dois, e a formação escolhida no diagnóstico preserva a seleção de filtros.
- Em **Jogadores**, abra os filtros avançados em uma janela modal pelo botão junto à busca por nome e clube. Mostre no botão a quantidade de critérios aplicados. Agrupe os limites de idade, CA e PA em pares e mantenha as ações visíveis ao rolar o conteúdo. **Limpar filtros avançados** limpa o formulário. **Aplicar filtros** atualiza a lista e volta à primeira página. **Cancelar** e Esc descartam o rascunho. Preserve os critérios aplicados ao voltar de uma ficha.
- Na lista de **Jogadores**, mostre **CM Scout** com duas casas decimais e o símbolo de porcentagem. O primeiro clique no cabeçalho mostra as maiores notas primeiro. Use o percentual completo ao ordenar antes da paginação.
- Separe os critérios em **Geral**, **Contrato**, **Reputação** e **Atributos**. Agrupe os atributos pelas categorias das fichas e use a mesma escala de exibição. Mantenha os valores preenchidos ao trocar de aba e leve o foco à faixa inválida ao aplicar.
- Use cabeçalhos de tabela semânticos, foco visível e ordem de tabulação previsível. A busca, a abertura de fichas e a exportação devem funcionar pelo teclado.
- Quando a escolha exigir busca, use o campo de busca e seleção compartilhado. Exiba os resultados junto ao campo e permita navegar com as setas, confirmar com Enter e fechar com Esc. Use um seletor simples para opções fixas e curtas.
- Distinga seleção, foco e alteração pendente por uma combinação de texto, contorno e cor. Valide contraste de texto de pelo menos 4,5:1 nos estados implementados.
- Cubra os estados sem save, carregamento, busca sem resultados, save compactado, arquivo inválido e falha de exportação com mensagens localizadas que indiquem a próxima ação.
- Use ícones genéricos e superfícies em CSS. A aplicação usa uma marca própria e seus próprios elementos gráficos.
