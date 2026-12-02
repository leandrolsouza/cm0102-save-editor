# Validação de versões

## Distribuição pública

| Verificação | Resultado |
| --- | --- |
| Empacotamento Windows x64 | O empacotamento local da `v3.0.0-beta.11` gerou o instalador NSIS, a assinatura e o `latest.json` com uma chave descartável. O script rejeitou uma tag com identificador numérico inválido e a chamada de publicação da prévia foi conferida com o GitHub CLI simulado. |
| Aplicativo Tauri | A versão dos metadados apareceu no rodapé e no Sobre. A verificação manual mostrou uma mensagem quando o feed estava indisponível. O save local do Arsenal abriu pela lista de recentes e exibiu a lista de clubes. |
| Atualização local | Duas instalações descartáveis avançaram da `3.0.0-beta.10` para a `3.0.0-beta.11` pelo atualizador do Tauri. O feed local serviu o mesmo instalador NSIS assinado nos dois testes. O aplicativo exibiu o progresso, liberou a ação de instalar e reabriu na versão nova em português do Brasil e inglês britânico. [Evidência](#segunda-etapa-de-internacionalização) |
| Validação após a primeira publicação | Executar o workflow remoto, conferir os três anexos e o acesso anônimo à release estável, confirmar a abertura dos destinos do Sobre, testar o bloqueio com edições pendentes e concluir a instalação com reabertura entre duas releases públicas. |

[Procedimento de distribuição](distribution.md)

## Primeira etapa de internacionalização

Na janela do Tauri em Windows, o seletor alternou entre inglês britânico e português do Brasil com o save local do Arsenal aberto. A busca por Thierry Henry foi preservada. O rascunho de Habilidade atual permaneceu na ficha ao trocar para português e a edição preparada de 181 para 182 permaneceu na revisão ao voltar para inglês. A exportação abriu o diálogo em inglês, sugeriu o sufixo `-edited.sav` e gerou uma cópia. A releitura confirmou CA 182 e PA 189 na cópia. A origem manteve CA 181 e o mesmo SHA-256.

Um arquivo sintético truncado foi rejeitado e a mensagem acompanhou a troca de idioma, com a carreira ativa preservada. Após reiniciar o processo do Tauri, o editor abriu em português conforme a escolha anterior. O teste automatizado do núcleo confirmou a recusa de um destino existente e a preservação das edições após falha. A mensagem de destino existente ainda precisa ser exercitada pelo fluxo nativo. As verificações desta etapa cobrem o editor. A cópia não foi aberta, avançada ou regravada no CM.

## Segunda etapa de internacionalização

Na janela do Tauri em Windows, a ficha do Arsenal mostrou os campos de identidade e finanças em inglês. Ao trocar para português, o formulário manteve a reputação em preenchimento de 9.001. A revisão exibiu a alteração de 9.000 para 9.001 em português e de 9,000 para 9,001 em inglês. A prévia de atributos de Dennis Bergkamp para Thierry Henry carregou pelos identificadores de grupo, foi aplicada à ficha e preparou 30 campos. A revisão em inglês mostrou os atributos junto com a edição do Arsenal. A consulta de rótulos de clubes em saves locais do Arsenal e do Cruzeiro também foi conferida.

O Sobre foi aberto nos dois idiomas. Com um feed local e uma chave descartável, a versão `3.0.0-beta.10` baixou o instalador de 5.492.251 bytes, mostrou progresso, exibiu o estado de instalação no idioma escolhido e encerrou. Em ambos os testes, um novo processo abriu na versão `3.0.0-beta.11` e mostrou a versão no rodapé e no Sobre. Os dois executáveis instalados tiveram SHA-256 `6C56ECDF51107A909C2A2446B9196BF82056D070760D8E0C7FF13D99AC2698B7`.

O editor traduz os diagnósticos de leitura, edição e exportação, incluindo parâmetros como nome de bloco, campo e limites. Dois saves sintéticos confirmaram no WebView, em português e inglês, os diagnósticos de formato incompatível e de entrada inválida no índice com o nome `fixture.dat`. O feed que anunciou a `3.0.0-beta.12` para o pacote assinado como `3.0.0-beta.11` bloqueou a instalação e exibiu as duas versões nos dois idiomas. Em modo de desenvolvimento, o editor abriu o save do Arsenal e a busca retornou o clube. `npm run check` verificou a cobertura e a paridade dos parâmetros em 376 chamadas literais e formatadas do núcleo.

## v3.0 em desenvolvimento

### Matriz de compatibilidade da v3.0

**Consulta** indica leitura disponível. **Edição mapeada** indica que o editor oferece edição em registros reconhecidos. **Exportação conferida** indica que a cópia foi comparada com a origem. **Regravação no jogo** indica que o CM abriu a cópia, avançou a carreira e gravou um novo save conferido. **Fluxo no Tauri** indica prova da interface. **Sem suporte** indica operação indisponível nessa versão. **Pendente** indica mapeamento ou validação por concluir.

As provas cobrem os campos e cenários descritos em cada linha. A disponibilidade depende da estrutura e dos vínculos do save. As duas versões da tabela usam saves descompactados.

#### Identidade e vínculos

| Campo ou operação | CM 3.9.68 oficial | Restructures 26/27 V1.1 | Cobertura no editor | Evidência e limites |
| --- | --- | --- | --- | --- |
| Nome curto e nome completo elegível | Regravação no jogo | Regravação no jogo | Edição e desfazer por campo. | As provas do Arsenal e do Fulham cobriram os dois nomes. [CM oficial](#edição-de-nomes-no-arsenal-e-no-fulham) · [Restructures](#edição-de-nomes-no-restructures) |
| Reputação e cores de texto, fundo e uniformes | Regravação no jogo para reputação e cor de fundo | Edição mapeada | Edição por campo, com três pares de cores de uniformes. | A contraprova do Arsenal preservou reputação e cor principal de fundo. As demais combinações seguem em validação. [Prova no Arsenal](#exportação-conjunta-no-cm-3968) |
| Vagas de rivais | Regravação no jogo | Edição mapeada | Inclusão, substituição e remoção por vaga. | Vagas do Arsenal e Tottenham regravadas no CM oficial. [Prova da rivalidade](#rivalidades-do-arsenal-e-do-liverpool) |
| Estatuto profissional | Regravação no jogo | Regravação no jogo | Edição entre profissional, semiprofissional e amador em formatos reconhecidos. Revisão e desfazer por campo. | A mudança para semiprofissional foi exibida e regravada no CM 3.9.68 oficial e no Restructures 26/27 V1.1. [Prova no Arsenal](#estatuto-profissional-do-arsenal) · [Prova no PSG](#exportação-conjunta-no-restructures) |
| Proteção de nomes completos referenciados pelo jogo | 366 nomes reservados | Catálogo da instalação | A ficha restringe o nome completo quando o jogo depende dele para localizar o clube. O nome curto continua editável. | A contraprova do Arsenal isolou o aviso de índice na alteração do nome completo. [CM oficial](#exportação-conjunta-no-cm-3968) · [Restructures](#edição-de-nomes-no-restructures) |
| Direção das rivalidades | Regravação no jogo | Edição mapeada | A ficha indica se o outro clube também registra o vínculo e permite preparar a inclusão ou remoção da referência inversa. A revisão identifica a vaga alterada e permite desfazer. | Vínculo recíproco Arsenal–Liverpool e remoção Tottenham–Arsenal regravados no CM 3.9.68 oficial. Inclusão em vaga livre verificada em save sintético. Consulta dos dois sentidos identificada nos executáveis dos dois formatos. [Provas da rivalidade](#rivalidades-do-arsenal-e-do-liverpool) |
| País | Consulta | Consulta | Consulta do país cadastrado no clube. | Cadastro de clubes reconhecido nas duas versões. |
| Pessoas favoritas e rejeitadas pelo clube | Regravação no jogo | Edição mapeada | Busca paginada em jogadores e comissão, substituição e remoção por vaga, com revisão e desfazer. | Regravadas no CM 3.9.68 oficial. Formato mapeado no Restructures 26/27 V1.1. |
| Apelido, ano de fundação e outros afiliados | Pendente | Pendente | Mapeamento ou validação por campo. | Consulte o escopo e os critérios no [roadmap](../ROADMAP.md#v300--club-editing). |

#### Estádio e instalações

| Campo ou operação | CM 3.9.68 oficial | Restructures 26/27 V1.1 | Cobertura no editor | Evidência e limites |
| --- | --- | --- | --- | --- |
| Vínculo principal, vínculo alternativo e capacidade | Edição mapeada | Regravação no jogo | Revisão por campo e dos vínculos compartilhados. | O Cruzeiro manteve o vínculo principal com a Arena MRV e regravou o vínculo alternativo e a capacidade editada do Mineirão. [Arena MRV](#arena-mrv-e-capacidade-de-expansão) · [Mineirão](#estádio-e-histórico-do-cruzeiro) |
| Assentos | Regravação no jogo | Edição mapeada | Edição na ficha do estádio, com verificação da capacidade. | O CM oficial preservou 37.700 assentos em Highbury após jogos em casa. [Prova de Highbury](#assentos-de-highbury) |
| Público médio, mínimo e máximo cadastrados | Regravação no jogo para público médio | Edição mapeada | Edição das três contagens em separado. | A contraprova do Arsenal confirmou o público médio cadastrado. [Prova no Arsenal](#exportação-conjunta-no-cm-3968) |
| Cidade do estádio principal | Regravação no jogo | Edição mapeada | Busca por cidade, edição e desfazer no registro compartilhado, com revisão dos vínculos afetados. | Regravada no CM 3.9.68 oficial. Formato mapeado no Restructures 26/27 V1.1. |
| Dados do estádio alternativo | Edição mapeada | Regravação no jogo para capacidade | Edição do mesmo registro compartilhado usado na ficha do estádio principal, com revisão e desfazer por campo. | O Restructures 26/27 V1.1 exibiu e regravou a capacidade editada em amostras do Georges Lefèvre. [Prova do estádio alternativo](#estádio-alternativo-do-psg) |
| Propriedade do estádio principal | Regravação no jogo | Regravação no jogo | Edição por clube, com nome do estádio na revisão e desfazer individual. | Regravada nos dois sentidos no CM 3.9.68 e no Restructures 26/27 V1.1. [Provas de propriedade](#propriedade-do-estádio-principal) |
| Estádio próximo | Edição mapeada | Regravação no jogo | Busca, substituição, remoção e desfazer no registro compartilhado do estádio. A revisão lista os vínculos envolvidos. | Regravado no Restructures 26/27 V1.1. A geração de uma nova tabela com o vínculo editado segue em validação. [Prova do Mineirão](#estádio-próximo-do-mineirão) |
| Dia preferido dos jogos em casa | Regravação no jogo · nova tabela | Regravação no jogo | Edição entre sexta-feira, sábado, domingo e sem preferência, com revisão e desfazer. | O CM oficial gerou 17 jogos do Arsenal em casa no domingo após a mudança. O Restructures preservou a preferência do PSG. [Prova no Arsenal](#dia-preferido-dos-jogos-do-arsenal) · [Prova no PSG](#exportação-conjunta-no-restructures) |
| Cobertura e aquecimento do gramado | Regravação no jogo | Edição mapeada | Edição e desfazer por campo no registro compartilhado do estádio, com os clubes e seleções vinculados na revisão. | Regravados no CM 3.9.68 oficial após partida em casa. Formato mapeado no Restructures 26/27 V1.1. [Prova de Highbury](#cobertura-e-aquecimento-de-highbury) |
| Instalações de treino e da base | Regravação no jogo | Edição mapeada | Edição do nível de 1 a 20. A revisão indica academia a partir do nível 16. | Mudança exibida e regravada no CM 3.9.68 oficial. Mesmo limite identificado na rotina do Restructures 26/27 V1.1. [Prova da academia](#instalações-de-treino-e-academia-do-arsenal) |
| Carnês vendidos | Regravação no jogo | Regravação no jogo | Edição da quantidade conforme a capacidade conhecida do estádio principal. | O CM 3.9.68 somou novas vendas após carregar a edição. O Restructures 26/27 V1.1 zerou a quantidade na prova de avanço. |
| Preço-base do ingresso | Consulta · fluxo no Tauri | Consulta · fluxo no Tauri | Calculado pela reputação e pelo estatuto profissional com as alterações preparadas. | A ficha mostrou o valor-base no Arsenal e no PSG, inclusive após preparar um novo estatuto no PSG. [Prova na ficha](#preço-base-do-ingresso) |
| Proporção de carnês na bilheteria | Regravação no jogo | Regravação no jogo | Edição do percentual de 0 a 87,5%, com revisão e desfazer. | O CM oficial preservou 0% no Arsenal e o Restructures preservou 37,5% no PSG após o período de vendas. O jogo pode recalcular o percentual ao vender carnês. [Prova da proporção](#proporção-de-carnês-na-bilheteria) |
| Capacidade compartilhada e carnês gravados | Edição mapeada | Regravação no jogo | A validação considera os carnês dos clubes que usam o estádio como principal ao preparar ou desfazer a edição. | O Restructures 26/27 V1.1 exibiu e regravou a lotação do Elland Road após partida da Championship, com os vínculos do Leeds United e da equipe sub-21 preservados. [Prova no Elland Road](#carnês-em-estádio-compartilhado) |
| Capacidade de expansão do estádio principal | Edição mapeada | Regravação no jogo | Edição no registro do estádio, com revisão dos vínculos afetados. | Regravado no Restructures 26/27 V1.1. Formato mapeado no CM 3.9.68. |
| Dimensões do gramado | Pendente | Pendente | Sem campo identificado nos blocos examinados. | O registro de estádio e a rotina de informações do clube foram examinados. [Formato do estádio](save-format.md#dimensões-do-gramado) |
| Preço unitário de ingressos e carnês | Consulta do valor-base do carnê | Consulta do valor-base do carnê | O valor-base acompanha a reputação gravada ou preparada. Carnês vendidos, proporção na bilheteria e totais do demonstrativo têm edição própria. | O Tauri exibiu o valor-base nos dois formatos. O Restructures regravou a receita correspondente à quantidade adicional de carnês, com o fator do Arsenal. A bilheteria depende dos fatores da partida. [Cálculo dos valores](save-format.md#cálculo-do-preço-de-ingressos-e-carnês) · [Prova do valor-base](#preço-base-do-carnê-do-arsenal) |

#### Finanças e diretoria

| Campo ou operação | CM 3.9.68 oficial | Restructures 26/27 V1.1 | Cobertura no editor | Evidência e limites |
| --- | --- | --- | --- | --- |
| Saldo e folha salarial | Regravação no jogo para saldo<br>Consulta da folha | Regravação no jogo para saldo<br>Consulta da folha | Edição de saldo em libras e consulta da folha semanal gravada. | As provas acompanharam o saldo recalculado após o avanço. [CM oficial](#exportação-conjunta-no-cm-3968) · [Restructures](#situação-financeira-e-intervenção-dos-credores) |
| Ações em bolsa | Regravação no jogo · fechamento financeiro | Regravação no jogo · ativação | Edição de Sim ou Não em formatos reconhecidos, com revisão e desfazer por campo. | O CM oficial registrou o pagamento de fim de temporada do Arsenal dentro da faixa de cada condição. O Restructures preservou a ativação no PSG. [Prova no PSG](#regravação-conjunta-do-histórico-do-psg) · [Controle do Arsenal](#exportações-de-ações-em-bolsa) |
| Avisos de patrocínio e outros eventos financeiros | Consulta no núcleo | Consulta · fluxo no Tauri | Data e valor do último aviso de cada tipo ainda presente no save, inclusive pagamentos de fim de temporada. | Releitura da troca de diretoria e dos pagamentos do Arsenal e da abertura de capital do Middlesbrough. Variante de patrocínio verificada em amostra sintética. [Prova dos avisos](#notícias-de-patrocínio-e-outros-eventos-financeiros) |
| Presidência e diretoria | Regravação no jogo | Regravação no jogo | Troca de cargos no mesmo clube, com prévia, revisão e desfazer conjunto. | O CM oficial preservou a troca do Arsenal e o Restructures preservou a do Cruzeiro após o avanço. [Provas da diretoria](#troca-na-diretoria-do-arsenal-e-do-cruzeiro) |
| Receitas e despesas de transferências do mês e da temporada atuais | Regravação no jogo | Regravação no jogo | Edição e desfazer por valor e período. | Regravadas após o fechamento do mês no CM 3.9.68 e no Restructures 26/27 V1.1. [Prova no Arsenal](#fechamento-financeiro-do-arsenal) · [Prova no Cruzeiro](#fechamento-financeiro-do-cruzeiro) |
| Demonstrativos de receitas e despesas dos quatro períodos | Regravação no jogo | Regravação no jogo | Nove receitas e nove despesas por período, com edição, revisão e desfazer por rubrica. | Edições dos quatro períodos exibidas e regravadas no CM 3.9.68 e no Restructures 26/27 V1.1. [Prova no Arsenal](#fechamento-financeiro-do-arsenal) · [Prova no Cruzeiro](#demonstrativos-financeiros-por-período) |
| Objetivo da temporada e meta financeira da diretoria | Regravação no jogo | Regravação no jogo | Edição, revisão e desfazer por meta. | As duas metas foram regravadas no CM 3.9.68 e no Restructures 26/27 V1.1. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) · [Prova no Cruzeiro](#metas-da-diretoria-do-cruzeiro) |
| Colocação esperada pela diretoria | Regravação no jogo | Regravação no jogo | Edição, revisão e desfazer da posição registrada em divisões reconhecidas. | Arsenal no CM 3.9.68 oficial e PSG no Restructures 26/27 V1.1 regravados após partidas. [Provas da colocação](#colocação-esperada-pela-diretoria) |
| Situação financeira e intervenção dos credores | Regravação no jogo · intervenção encerrada após troca da diretoria | Regravação no jogo · intervenção mantida | Classificação pelo saldo e pela reputação preparados. Edição do indicador de intervenção, com desfazer separado do saldo. | O CM 3.9.68 abriu o Arsenal como **Falido** e encerrou a intervenção durante o avanço. O Restructures abriu o América-MG como **Falido** e regravou a intervenção ativa. [Provas da situação financeira](#situação-financeira-e-intervenção-dos-credores) |
| Parcelas de transferências concluídas | Regravação no jogo | Regravação no jogo | Consulta por compromisso, com previsão do último fechamento. Edição, revisão e desfazer por compromisso quando as reservas dos dois clubes conferem. | O CM 3.9.68 processou um compromisso isolado e dois simultâneos. O Restructures processou a parcela editada entre Cruzeiro e Palmeiras em um save com outros compromissos ativos. [Prova das parcelas pendentes](#parcelas-de-transferências-concluídas) |
| Cláusulas de transferências concluídas | Regravação no jogo | Edição mapeada | Consulta paginada em **Finanças e diretoria**, com edição de percentuais, valores e marcos de partidas, revisão e desfazer por cláusula. | O CM 3.9.68 processou os dois pagamentos por partidas nos gatilhos editados pelo Tauri e preservou a cláusula de revenda. [Prova com Luzhny](#cláusulas-pendentes-da-transferência-de-luzhny) |
| Limite salarial registrado para propostas à comissão | Regravação no jogo · limite recalculado | Regravação no jogo · limite recalculado | Edição em libras por semana. A folha fica disponível para consulta. | Os dois jogos exibiram o efeito na prévia de contrato para treinador adjunto e recalcularam o valor gravado ao atualizar a folha. [Provas do limite salarial](#limite-salarial-e-carnês-vendidos) |
| Maior salário registrado para propostas a jogadores | Regravação no jogo · valor recalculado | Regravação no jogo · valor recalculado | Edição temporária em libras por semana, com revisão e desfazer por campo. | Zerar o campo reduziu o teto exibido para Thierry Henry e Jérémie Aliadière no Arsenal e para Cássio no Cruzeiro. Os dois jogos restauraram o maior salário após o avanço. [Provas das propostas a jogadores](#maior-salário-registrado-e-propostas-a-jogadores) |
| Salários contratuais na ficha do clube | Consulta | Consulta | Consulta por grupo e variação semanal de edições preparadas nos contratos. | Consulta validada nos saves do Arsenal e do América-MG. Valores conferidos na janela do Tauri no Restructures 26/27 V1.1. [Provas da consulta salarial](#salários-contratuais-na-ficha-do-clube) |
| Ajuste da verba de transferências | Regravação no jogo | Regravação no jogo | Edição em libras na unidade do save, com revisão e desfazer por campo. | O Restructures 26/27 V1.1 e o CM 3.9.68 oficial exibiram o efeito e preservaram o ajuste após avanço e regravação. [Prova da verba](#ajuste-da-verba-de-transferências-do-psg) |
| Taxa de juros mensal | Consulta mapeada | Consulta verificada no Tauri | Taxa calculada pelo saldo e pela reputação atuais ou preparados. As rubricas de juros dos quatro períodos continuam editáveis. | As taxas e limites coincidem nos dois executáveis locais. O Tauri exibiu a mudança de faixa do América-MG durante a preparação do saldo. [Prova no América-MG](#situação-financeira-e-intervenção-dos-credores) |
| Créditos de patrocínio e aportes da diretoria | Regravação no jogo | Regravação no jogo | Lançamento conjunto no saldo e nos acumuladores de Investimentos do mês e da temporada. Revisão dos três campos. | O CM oficial e o Restructures exibiram o lançamento e regravaram os acumuladores após o fechamento mensal. [Prova no Arsenal](#crédito-de-investimentos-do-arsenal) · [Prova no Cruzeiro](#crédito-de-investimentos-do-cruzeiro) |
| Demais campos de orçamento, vencimentos de dívidas e contratos de patrocínio | Pendente | Pendente | Mapeamento ou validação por campo. | Consulte o escopo e os critérios no [roadmap](../ROADMAP.md#v300--club-editing). |

#### Elenco e comissão

| Campo ou operação | CM 3.9.68 oficial | Restructures 26/27 V1.1 | Cobertura no editor | Evidência e limites |
| --- | --- | --- | --- | --- |
| Elenco principal, reservas, comissão e cargos de diretoria | Consulta | Consulta | Consulta dos vínculos reconhecidos. | A navegação abre os elencos reais da carreira nas duas versões. As operações de edição têm linhas próprias. |
| Equipes vinculadas | Consulta | Consulta | Consulta pelo catálogo do CM 3.9.68 ou pelos arquivos da instalação do Restructures, identificação do clube principal e acesso direto ao elenco. | O Tauri abriu os elencos vinculados do Barcelona B no CM 3.9.68 e do PSG B no Restructures 26/27 V1.1. [Prova oficial](#equipes-vinculadas-no-cm-3968) · [Prova no Restructures](#equipes-vinculadas-do-restructures) |
| Salários e vencimentos da comissão | Consulta | Consulta | Consulta dos termos ligados à pessoa e ao clube. | Conferidos no CM 3.9.68 com o Arsenal e no Tauri com o América-MG do Restructures. |
| Salário semanal da comissão | Regravação no jogo | Regravação no jogo | Edição do salário armazenado quando o contrato ativo é reconhecido e pertence ao clube. | Regravado nas duas versões. [Prova no América-MG](#salário-da-comissão-do-américa-mg) · [Prova no Arsenal](#contrato-de-pat-rice-no-arsenal) |
| Vencimento da comissão | Regravação no jogo | Regravação no jogo | Edição da data em contratos ativos de prazo fixo reconhecidos, com revisão e desfazer por campo. | Regravado nas duas versões. [Prova no América-MG](#vencimento-do-contrato-no-américa-mg) · [Prova no Arsenal](#contrato-de-pat-rice-no-arsenal) |
| Troca de cargos na comissão do mesmo clube | Regravação no jogo | Regravação no jogo | Seleção de dois integrantes de cargos diferentes entre auxiliar técnico, preparador físico, olheiro e fisioterapeuta, com revisão e desfazer conjunto. Em clubes com equipes vinculadas, o vínculo precisa estar confirmado e cada integrante precisa ocupar uma única vaga na equipe editada. | Os dois jogos regravaram trocas com auxiliar. A troca direta entre preparador e olheiro foi regravada no Bayern pelo CM 3.9.68 e no América-MG e PSG pelo Restructures 26/27 V1.1. [Provas com o auxiliar](#troca-de-olheiro-e-fisioterapeuta) · [Prova no América-MG](#troca-entre-preparador-físico-e-olheiro) · [Prova no PSG](#troca-na-comissão-do-psg) · [Prova no Bayern](#troca-na-comissão-do-bayern) |
| Mudança para vaga livre na comissão | Regravação no jogo | Regravação no jogo | Edição entre os quatro cargos reconhecidos. Em clubes com equipe vinculada, exige vínculo confirmado e respeita a capacidade das vagas compartilhadas. A revisão mostra as duas vagas e permite desfazer a mudança. | O Restructures 26/27 V1.1 regravou Diogo Giacomini como olheiro do América-MG. O CM 3.9.68 regravou Mick Docherty como fisioterapeuta do Burnley e Wolfgang Dremmler como fisioterapeuta do Bayern, vinculado à sua equipe amadora. Os contratos foram preservados. [Provas de vagas livres](#mudança-para-vaga-livre-na-comissão) · [Prova no Bayern](#vaga-livre-na-comissão-do-bayern) |
| Troca de treinadores principais entre clubes | Regravação no jogo | Regravação no jogo | Edição dos dois vínculos entre clubes elegíveis do mesmo país, com busca, revisão e desfazer conjunto. Inclui clubes principais com vínculo confirmado e sem treinador na equipe B. | Validada no CM 3.9.68 com Chelsea e Fulham e no Restructures 26/27 V1.1 com América-MG e Athletico e com PSG e Marseille. [Prova oficial](#troca-de-treinadores-entre-chelsea-e-fulham) · [Prova brasileira](#troca-de-treinadores-entre-américa-mg-e-athletico) · [Prova francesa](#troca-de-treinadores-entre-psg-e-marseille) |
| Remanejamento entre principal e reservas | Regravação no jogo | Regravação no jogo | Edição, revisão por campo e atualização da escalação de origem. | O CM 3.9.68 regravou dois movimentos no Arsenal sob controle humano. Em férias, o jogo reorganizou os elencos. O Restructures regravou os dois movimentos no Cruzeiro. [Prova oficial](#remanejamento-entre-principal-e-reservas-do-arsenal) · [Prova no Cruzeiro](#remanejamento-no-cruzeiro) |
| Remanejamento entre clubes vinculados | Regravação no jogo | Regravação no jogo | Edição de equipe para jogadores com contrato no principal, revisão por campo e atualização dos dois elencos. | Os dois sentidos foram regravados no CM 3.9.68 e no Restructures 26/27 V1.1. Limpeza de escalação verificada em amostra sintética. [Prova oficial](#remanejamento-entre-barcelona-e-barcelona-b) · [Prova no Restructures](#remanejamento-entre-psg-e-psg-b) |
| Atalho de movimentações no elenco | Fluxo no Tauri e regravação da dispensa | Operações da ficha do jogador | Acesso direto às operações disponíveis na ficha de contrato, com retorno à busca e à equipe de origem. | Validação no Tauri e regravação de uma dispensa no CM 3.9.68 oficial. [Prova do atalho](#movimentações-a-partir-do-elenco-do-arsenal) |
| Remanejamento pela linha do elenco | Regravação no jogo | Exportação conferida | Usa as regras da ficha do jogador e permite retornar à equipe original. | O CM 3.9.68 regravou a exportação do Arsenal. No Restructures, o fluxo exportou as operações nas carreiras do Cruzeiro e do PSG. [Prova oficial](#remanejamento-entre-principal-e-reservas-do-arsenal) · [Provas no Restructures](#remanejamento-a-partir-do-elenco) |
| Demais operações de base e da comissão | Pendente | Pendente | Mapeamento ou validação por campo. | Consulte o escopo e os critérios no [roadmap](../ROADMAP.md#v300--club-editing). |

#### Competições e histórico

| Campo ou operação | CM 3.9.68 oficial | Restructures 26/27 V1.1 | Cobertura no editor | Evidência e limites |
| --- | --- | --- | --- | --- |
| Temporadas, títulos e pódios | Regravação no jogo · ano<br>Edição mapeada · colocações | Regravação no jogo | Edição de ano e das três colocações, com revisão dos clubes afetados. | O CM oficial regravou o ano corrigido de um pódio. O Restructures regravou ano e colocações na Série A. [Prova no Arsenal](#ano-de-um-pódio-do-arsenal) · [Prova no Cruzeiro](#temporadas-e-pódios-no-cruzeiro) |
| Colocação anterior | Regravação no jogo | Regravação no jogo | Edição de uma posição preenchida quando a divisão anterior é reconhecida. A revisão mostra os dois valores e permite desfazer por campo. | A alteração do Chelsea foi preservada após avanço e regravação no CM 3.9.68 e no Restructures 26/27 V1.1. [Prova da colocação](#colocação-anterior-do-chelsea) |
| Divisão anterior | Regravação no jogo | Regravação no jogo | Edição da referência entre divisões nacionais reconhecidas, com revisão e desfazer por campo. | O CM oficial regravou a divisão anterior do Arsenal e o Restructures preservou a do PSG. [Prova no PSG](#regravação-conjunta-do-histórico-do-psg) · [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal) · [Provas de exportação](#divisão-anterior-do-arsenal-e-do-cruzeiro) |
| Competição secundária cadastrada | Consulta | Consulta | Mostra o nome da competição que consta no cadastro do clube, quando a referência é reconhecida. | O Tauri exibiu o estadual paulista do Corinthians e o Mineiro do Cruzeiro. [Formato do vínculo](save-format.md#competição-secundária-cadastrada) |
| Troca entre Campeonato Mineiro e Paranaense | Sem suporte | Regravação no jogo | Troca os dois vínculos após o fim dos estaduais e antes da geração das partidas da temporada seguinte. | A cópia exportada pelo Tauri coincide com a que o jogo usou para inscrever Cruzeiro e Athletico nos estaduais trocados e disputar as primeiras rodadas, preservando os jogos de 2027. [Prova da virada](#geração-do-mineiro-e-do-paranaense) |
| Inclusão de pódios | Regravação no jogo | Regravação no jogo | Inclusão em anos anteriores sem registro, com busca de competição, revisão e desfazer. | O CM oficial regravou o título de teste do Arsenal de 1941, e o Restructures, o do PSG de 1901. [Prova no PSG](#regravação-conjunta-do-histórico-do-psg) · [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal) · [Provas de exportação](#inclusão-de-pódios-no-arsenal-e-no-cruzeiro) |
| Remoção de pódios | Regravação no jogo | Regravação no jogo | Remoção de um resultado completo, com revisão dos clubes afetados e desfazer. | O CM oficial regravou o histórico sem a classificação inglesa de 1998, e o Restructures preservou a remoção do pódio francês de 2026. [Prova no PSG](#regravação-conjunta-do-histórico-do-psg) · [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal) · [Provas de exportação](#remoção-de-pódios-no-arsenal-e-no-cruzeiro) |
| Melhor e pior colocação | Regravação no jogo | Regravação no jogo | Edição dos recordes gerais e da temporada, com revisão e desfazer por campo. | Os quatro valores foram regravados no CM 3.9.68 oficial e no Restructures 26/27 V1.1. [Prova no Arsenal](#recordes-de-colocação-do-arsenal) · [Prova no PSG](#exportação-conjunta-no-restructures) |
| Ano dos recordes gerais de colocação | Regravação no jogo | Regravação no jogo | Edição do ano da melhor e da pior marca, com revisão e desfazer por campo. | O Arsenal e o PSG conservaram os dois anos após partidas e regravação. [Provas dos recordes](#recordes-de-colocação-do-arsenal) |
| Competição dos recordes gerais de colocação | Regravação no jogo · melhor marca | Regravação no jogo | Seleção de uma divisão nacional reconhecida para a melhor ou a pior marca, com revisão e desfazer por campo. | O CM oficial regravou a competição da melhor marca do Arsenal e o Restructures regravou a competição das duas marcas do PSG. [Provas dos recordes](#recordes-de-colocação-do-arsenal) |
| Anos da maior média de público e dos totais históricos de transferências | Regravação no jogo | Regravação no jogo · público e gastos<br>Receitas substituídas por novo recorde | Edição por campo em marcas preenchidas, com limite no ano da carreira. | O CM oficial regravou os três anos no Arsenal. O Restructures preservou os anos de público e gastos do PSG e substituiu a marca de receitas. [Prova no PSG](#regravação-conjunta-do-histórico-do-psg) · [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal) · [Provas de exportação](#anos-das-marcas-de-público-e-transferências) |
| Recordes de maior e menor público | Regravação no jogo · maior público geral<br>Exportação conferida · demais marcas | Regravação no jogo · quantidade e adversário do maior público geral<br>Edição mapeada · demais datas e adversários | Edição da quantidade, data e adversário em recordes gerais e da temporada quando há partida identificada, com revisão e desfazer por campo. | O CM oficial preservou os três campos do maior público geral. O Restructures regravou as contagens e o adversário do maior público geral. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) · [Provas no Cruzeiro](#recordes-de-público-do-cruzeiro) |
| Média de público e recorde de média | Regravação no jogo · temporada<br>Edição mapeada · histórica | Edição mapeada · temporada<br>Regravação no jogo · histórica | Edição da média e de seu acumulador na temporada. Edição da marca histórica com o ano preservado. | O CM 3.9.68 oficial exibiu e recalculou a média editada após três partidas em casa. O Restructures 26/27 V1.1 exibiu e regravou a marca histórica editada. [Provas da média de público](#média-de-público) |
| Placares, datas e adversários em recordes de resultados | Regravação no jogo · maior vitória geral e da temporada<br>Edição mapeada ou exportação conferida · demais categorias | Regravação no jogo · nove placares, duas datas e um adversário<br>Edição mapeada · demais campos | Edição de cinco categorias gerais e da temporada atual, com busca de adversário, revisão e desfazer por campo. | O CM oficial preservou placar, data e adversário nas duas maiores vitórias do Arsenal. O Restructures regravou as datas da maior vitória geral e do jogo de campeonato com mais gols da temporada, além do adversário da maior derrota geral. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) · [Provas no Cruzeiro](#recordes-de-resultados-do-cruzeiro) |
| Recordes de sequências | Regravação no jogo · vitórias seguidas gerais<br>Edição mapeada · demais sequências | Regravação no jogo | Edição de quatro contagens e de suas datas nos dois períodos, com revisão e desfazer por campo. | O CM oficial preservou a contagem e as duas datas das vitórias seguidas. O Restructures regravou oito contagens e quatro datas. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) |
| Artilharia, assistências e prêmios de melhor em campo | Regravação no jogo | Regravação no jogo | Edição da marca e busca do jogador nas quatro categorias gerais e da temporada, com revisão e desfazer por campo. | Oito contagens e três titulares regravados no Restructures 26/27 V1.1. Oito contagens e um titular regravados no CM 3.9.68 oficial. [Prova no Arsenal](#recordes-individuais-e-de-carreira-do-arsenal) |
| Recordes de carreira de jogos e gols no campeonato pelo clube | Regravação no jogo | Regravação no jogo | Edição da marca e busca do jogador no registro geral, com revisão e desfazer por campo. | As duas marcas foram regravadas nas duas versões. A troca do titular foi regravada no recorde de jogos no Restructures 26/27 V1.1 e no recorde de gols no CM 3.9.68 oficial. [Prova no Arsenal](#recordes-individuais-e-de-carreira-do-arsenal) |
| Mais gols em uma partida e pior disciplina | Edição mapeada | Regravação no jogo | Edição dos gols, dos cartões amarelos e vermelhos e dos titulares dos recordes gerais e da temporada. | Cinco contagens e quatro titulares regravados no Restructures 26/27 V1.1. Formato mapeado no CM 3.9.68. |
| Melhor nota média | Regravação no jogo · geral<br>Edição mapeada · temporada | Regravação no jogo · geral<br>Edição mapeada · temporada | Edição da nota decimal, das partidas e do jogador em registros preenchidos. | O recorde geral foi regravado nos dois formatos. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) |
| Maior compra e maior venda | Regravação no jogo · valores gerais<br>Edição mapeada · demais campos | Regravação no jogo | Edição do valor gravado, jogador, clube da contraparte e data nos dois períodos. | O CM oficial preservou os dois valores gerais. O Restructures regravou os valores e os demais campos da compra nos dois períodos. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) |
| Jogador mais jovem e mais velho a atuar | Exportação conferida | Regravação no jogo | Troca do titular nos dois períodos, com a idade calculada na partida registrada. | O núcleo releu as quatro alterações no save oficial. No Restructures, o recorde de mais jovem persistiu após regravação e o de mais velho foi superado em campo. [Exportação do Arsenal](#exportação-dos-recordes-de-idade-do-arsenal) · [Prova no Cruzeiro](#recordes-de-idade-do-cruzeiro) |
| Maior bilheteria e totais de transferências no histórico | Regravação no jogo · maior bilheteria geral<br>Edição mapeada ou exportação conferida · demais campos | Regravação no jogo · valores e data da maior bilheteria da temporada<br>Edição mapeada · demais campos | Edição dos três valores gerais e da temporada atual, com data e adversário editáveis na bilheteria. | O CM oficial preservou a maior bilheteria geral, a data e o adversário. O Restructures regravou seis valores e a data da maior bilheteria da temporada. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal) · [Prova no Cruzeiro](#regravação-de-datas-e-adversários-no-cruzeiro) |
| Temporada da divisão e inscritos | Consulta | Consulta | Consulta quando a lista de clubes confere com as tabelas de estatísticas e classificação da divisão. | Conferido no Tauri com as duas primeiras divisões inglesas e brasileiras. |
| Calendário da divisão | Consulta | Consulta | Contagem de partidas disputadas após verificar um confronto por par ordenado para toda a temporada. | Conferido no Tauri com 17 de 380 na Primeira Liga e 24 de 552 na 1ª Divisão Inglesa. |
| Calendário dos grupos na Argentina | Sem suporte a grupos | Consulta | Na Primera División, mostra as duas fases do grupo do clube. Na Primera Nacional, mostra a fase regular do grupo. | Conferido nas duas divisões com saves de pré-temporada e com partidas disputadas. [Prova nos saves argentinos](#calendário-dos-grupos-na-argentina) |
| Posição e campanha dos grupos na Argentina | Sem suporte a grupos | Consulta | Posição gravada, pontos, resultados e gols da última fase com partidas no grupo. A campanha inclui os recortes em casa e fora. | A releitura confirmou o Boca Juniors em 5º com 17 pontos e o Acassuso em 10º com 10 pontos na primeira gravação de abril. [Classificações argentinas](#calendário-dos-grupos-na-argentina) |
| Troca entre Primera División e Primera Nacional argentinas | Sem suporte | Regravação no jogo · virada de temporada | Troca de pré-temporada com revisão dos dois clubes e desfazer conjunto. | O Restructures regravou Boca Juniors–Acassuso após partidas nas novas divisões e depois da virada. Os inscritos e os calendários de 2028 conferiram. Os resultados de 2027 e o registro da divisão e da colocação anterior dos dois clubes também conferiram. [Primeiras rodadas](#cópia-experimental-da-troca-argentina) · [Virada argentina](#virada-da-temporada-argentina) |
| Primeira divisão uruguaia | Sem suporte a esse formato | Consulta | Calendário das duas fases principais, com posição e campanha da última fase com partidas. | O Tauri mostrou `120 de 120` na primeira fase e `16 de 120` na segunda na ficha do Montevideo City Torque. [Validação no Restructures e prova de remarcações no CM oficial](#primeira-divisão-uruguaia) |
| Segunda divisão uruguaia | Sem suporte a esse formato | Consulta | Calendário do grupo inicial e da fase de liga. Campanha e posição no grupo durante a primeira fase e na tabela acumulada durante a fase de liga. | Três gravações confirmaram a transição da fase de grupos até o fechamento da tabela. [Validação com o Fénix](#segunda-divisão-uruguaia) |
| Troca entre as divisões uruguaias | Sem suporte | Regravação no jogo · virada de temporada | Troca de pré-temporada quando os inscritos, as estatísticas iniciais e os calendários conferem. | Torque–Fénix passou pela virada de temporada com 464 resultados arquivados e 464 jogos gerados. Torque–Plaza Colonia e Torque–Cerro foram regravadas após os dois clubes de cada troca jogarem nas novas divisões. A exportação com o Cerro preservou as 18 linhas de estatísticas herdadas. [Provas da troca](#cópias-experimentais-da-troca-uruguaia) |
| Série C brasileira | Sem suporte | Consulta | Consulta dos inscritos, calendário, campanha e posição da fase regular. Contagem de partidas dos grupos de acesso e da final. | Leitura conferida antes e depois das partidas no Restructures 26/27 V1.1. [Provas da Série C](#fase-regular-da-série-c-brasileira) |
| Troca entre as Séries B e C brasileiras | Sem suporte | Regravação no jogo · virada de temporada | Edição de pré-temporada, com revisão dos dois clubes e desfazer conjunto. | O Amazonas completou a Série B e subiu à A. O Athletico completou a Série C e subiu à B. [Prova da troca](#troca-entre-as-séries-b-e-c-brasileiras) |
| Campanha no campeonato | Consulta | Consulta | Mostra a pontuação geral e os jogos, resultados e gols no total, em casa e fora. | Os recortes foram conferidos no Arsenal e no PSG. O Tauri exibiu o desconto de −4 pontos do Southampton antes da primeira rodada. [Prova em casa e fora](#campanha-em-casa-e-fora) · [Formato da classificação](save-format.md#inscrições-e-calendário-em-ligas-de-grupo-único) |
| Posição no campeonato | Consulta | Consulta | Consulta da posição gravada na tabela ativa após o primeiro resultado da divisão. | O Tauri exibiu o Arsenal em 8º na Primeira Liga no CM 3.9.68 e o Gateshead em 3º na National League North no Restructures. [Formato da classificação](save-format.md#inscrições-e-calendário-em-ligas-de-grupo-único) |
| Troca de clubes entre as duas primeiras divisões inglesas | Regravação no jogo | Edição mapeada | Edição antes da primeira rodada, com revisão dos dois clubes, desfazer conjunto e exportação em cópia. Disponível com os nomes dos blocos do CM 3.9.68 em inglês ou português. | O CM 3.9.68 passou pela virada com os blocos originais e regravou a troca com os blocos em português após as primeiras rodadas. [Prova inglesa](#troca-de-divisão-antes-da-primeira-rodada-inglesa) · [Prova com o save em português](#troca-inglesa-em-save-gravado-em-português) |
| Troca nas divisões inferiores inglesas | Regravação no jogo | Regravação no jogo | Troca entre vizinhas até a Third Division no CM oficial e até a National League no Restructures. | O CM 3.9.68 passou pela virada de 2002/03 após a troca entre Second Division e Third Division. O Restructures 26/27 V1.1 disputou as primeiras rodadas após a troca entre League Two e National League. A troca entre First Division e Second Division foi validada no núcleo. [Prova no CM 3.9.68](#troca-entre-segunda-e-terceira-divisões-inglesas) · [Prova no Restructures](#troca-entre-league-two-e-national-league) |
| Troca entre National League e National League North ou South | Sem suporte | Regravação no jogo | Edição antes da primeira rodada entre o nível nacional e cada divisão regional. | O Restructures 26/27 V1.1 regravou as duas trocas após as primeiras rodadas e gerou os três calendários de 2027/28, após o rebaixamento do Telford. [Prova das divisões regionais](#trocas-nas-divisões-regionais-inglesas) |
| Filtro de possíveis trocas de divisão | Consulta | Fluxo no Tauri | A ficha exige tabelas iniciais e calendário de pré-temporada nas duas divisões. A lista exclui candidatos com conflitos de calendário, estádio explícito nos jogos a trocar ou entrada diferente em `club_dates.tmp`. | No Tauri, o desconto do Southampton ocultou a troca. Uma segunda prova, com um conflito controlado, confirmou que o Gateshead deixou de listar o Telford e continuou oferecendo o Accrington Stanley. [Prova do filtro](#filtro-de-calendário-das-trocas) |
| Troca de clubes entre as Séries A e B do Brasil | Sem suporte | Regravação no jogo | Edição antes da primeira rodada, com a atualização dos confrontos diretos. | Abertura, regravação e virada verificadas no Restructures 26/27 V1.1. [Prova brasileira](#troca-de-divisão-antes-da-primeira-rodada-brasileira) |
| Troca de clubes entre a Ligue 1 e a Ligue 2 | Sem suporte | Regravação no jogo | Edição antes da primeira rodada, com a atualização dos confrontos diretos. | O Restructures 26/27 V1.1 disputou as duas ligas, processou o acesso do Lens e o rebaixamento do Annecy e regravou os calendários de 2027/28. [Prova francesa](#troca-entre-ligue-1-e-ligue-2) |
| Troca de clubes entre a Ligue 2 e a Ligue 3 e entre a Liga Portugal 1 e 2 | Sem suporte | Regravação no jogo | Edição antes da primeira rodada, com atualização das listas de adversários. | O Restructures 26/27 V1.1 regravou a carreira após as primeiras rodadas e gerou os quatro calendários de 2027/28 após o acesso do Annecy e os descensos de Cannes e Vizela. [Prova francesa e portuguesa](#trocas-na-ligue-3-e-em-portugal) |
| Troca entre Liga Portugal 2 e Liga 3 | Sem suporte | Exportação conferida | Troca de pré-temporada entre um clube da tabela única e um clube de um dos dois grupos. | A comparação isolou 84 campos na troca entre Vizela e Belenenses. A abertura, o avanço e a regravação no jogo seguem pendentes. [Troca portuguesa](#troca-entre-liga-portugal-2-e-liga-3) |
| Troca de clubes entre Bundesliga e 2. Bundesliga ou entre 2. Bundesliga e 3. Liga | Sem suporte | Regravação no jogo | Edição antes da primeira rodada entre divisões vizinhas, com atualização dos confrontos diretos. | O Restructures 26/27 V1.1 regravou as duas trocas após as primeiras rodadas e após a virada, com acessos, descensos e os três calendários de 2027/28. [Prova alemã](#trocas-nas-três-primeiras-divisões-alemãs) |
| Troca entre as duas primeiras divisões chilenas | Sem suporte | Regravação no jogo · virada de temporada | Edição de pré-temporada em tabelas iniciais reconhecidas. Quando há um único choque com a Taça da Liga no sábado, a revisão pode propor mover a partida de liga para domingo. | O jogo processou acessos e descensos após a troca de 2027. Em 2028, regravou a troca entre Audax e La Serena com os 20 registros estatísticos dos outros clubes vinculados aos clubes de origem. [Calendários do Chile](#calendários-das-divisões-chilenas) |
| Demais recordes, estatísticas e trocas em outras divisões | Pendente | Pendente | Mapeamento ou validação por campo. | Consulte o escopo e os critérios no [roadmap](../ROADMAP.md#v300--club-editing). |

### Aceite do lançamento da v3.0

| Critério | Evidência atual |
| --- | --- |
| Ficha com as cinco seções e matriz de campos por versão | As cinco seções estão disponíveis na ficha de clube. A matriz acima registra o estado de edição, consulta e validação por versão. |
| Revisão e desfazer sem perder alterações de outros campos | Exportação conjunta do Arsenal e Robert Pires. Provas adicionais cobrem operações que afetam dois clubes ou um estádio compartilhado. [Revisão do Arsenal](#exportação-conjunta-no-cm-3968) · [Estádio compartilhado](#carnês-em-estádio-compartilhado) |
| Exportação conjunta de clube e jogador, avanço e regravação | As duas versões regravaram cópias conjuntas. No CM oficial, a contraprova preservou o nome completo original do Arsenal para evitar o aviso de índice. [CM oficial](#exportação-conjunta-no-cm-3968) · [Restructures](#exportação-conjunta-no-restructures) |
| Proteção contra sobrescrita na exportação | No Windows, o teste sintético confirmou que a publicação recusa um arquivo criado no destino durante a exportação, preserva seu conteúdo e remove a cópia temporária ao encerrar a tentativa. |
| Cobertura dos marcos de clubes | A matriz indica os campos que ainda precisam de mapeamento ou de prova no jogo. A troca entre as Séries B e C foi regravada após a primeira rodada, o fechamento e a virada da temporada. [Troca brasileira](#troca-entre-as-séries-b-e-c-brasileiras) |
| Pacote Windows e teste do instalador | O executável extraído do instalador da beta.12 abriu o save argentino regravado. A beta.10 foi testada em uma atualização local da beta.9. O teste de instalação em Windows limpo está previsto para a versão candidata. [Pacote da beta.12](#v300-beta12) · [Atualização da beta.10](#v300-beta10) |

### v3.0.0-beta.12

O instalador NSIS local para Windows x64 teve SHA-256 `f4e532312660f490a02d5202bbca72891b0f88eaca38ca4e2cb1fd043510b05f`. O executável extraído declarou a versão `3.0.0-beta.12` e coincidiu byte a byte com o build empacotado, com SHA-256 `ebdbb5083b8db5dbe59100023af2342e9de46aaecfc7288feac40263e7b490cc`.

O executável abriu pelo seletor nativo a regravação de Boca Juniors–Acassuso de 28 de fevereiro de 2027. A ficha mostrou o Boca em terceiro no grupo da Primera Nacional, com dez pontos em quatro jogos. O teste de instalação em Windows limpo está previsto para a versão candidata. [Provas da troca argentina](#cópia-experimental-da-troca-argentina)

Os 75 testes do núcleo Rust, a formatação, o Clippy do núcleo e do Tauri, a verificação TypeScript, o catálogo de diagnósticos e o build de produção passaram.

### v3.0.0-beta.11

O instalador NSIS para Windows x64 teve SHA-256 `1cdc7ee3e5b30d369c2c5027a9a3ece770b0706e7e897e492e19a12f05a6a0dd`. O executável extraído declarou a versão `3.0.0-beta.11` e coincidiu byte a byte com o build empacotado, com SHA-256 `6ccc3def62988bc63422dc36297267d9484f9cf32f71ba010faaba3b77f69092`.

O executável extraído abriu pelo seletor nativo a regravação de Torque–Cerro de 23 de março de 2028. A ficha de competições mostrou o Torque na Segunda División Uruguaia em quinto no grupo inicial, com um ponto em dois jogos. O teste de instalação em Windows limpo está previsto para a versão candidata. [Provas da troca uruguaia](#cópias-experimentais-da-troca-uruguaia)

Os 75 testes do núcleo Rust, a formatação, o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção passaram.

### v3.0.0-beta.10

O instalador NSIS para Windows x64 teve SHA-256 `da1bf2fe72efa0dc84bf0942b2c270e754c6dfc446756ca81f057323a499519f`. No Windows local, o instalador encontrou a beta.9 descartável e atualizou a pasta existente. O Windows registrou `3.0.0-beta.10`. O novo executável instalado teve SHA-256 `0815c32e5eb75f46c687960c913a4eb21168fd0cca8bda25c1ba4712aaf32997`.

O aplicativo atualizado abriu pelo seletor nativo o save que já estava na pasta de teste antes da atualização. A ficha mostrou o Vizela na Liga 3, com dois grupos de dez clubes e `0 de 90 partidas disputadas` no grupo. O save teve SHA-256 `d7b4e3244744d343e2498b76a52be7e0ee52ed4b8646b590b640cfe29396486e` antes e depois da atualização e após a desinstalação. A desinstalação removeu o executável e a entrada do Windows. [Validação da troca portuguesa](#troca-entre-liga-portugal-2-e-liga-3)

Os 74 testes Rust, a formatação, o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção passaram. A sessão para Windows limpo foi preparada, e os hashes do instalador e da amostra oficial conferiram com o manifesto. O Windows Sandbox continua indisponível nesta máquina. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.9

O instalador NSIS para Windows x64 teve SHA-256 `8582a031c515d2e1834e3ae0bc69b8d0c85f6ce7ac3d041337f2434025d36485`. O Windows registrou `3.0.0-beta.9` na instalação de teste, e o executável instalado teve SHA-256 `c4d37d8c4932c78a96f0845df10a405e8002959aec3e57f48eebec5312c60099`.

O editor instalado abriu a amostra oficial pelo seletor nativo. Na ficha de estádio, `Highbury London` retornou apenas Highbury, com London como cidade. A revisão reuniu a reputação 9.050 do Arsenal e o PA 190 de Robert Pires. A exportação alterou um byte em `club.dat` e um em `player.dat`. A releitura confirmou CA 175 e PA 190. O SHA-256 da cópia foi `2de5ec65884533dc54f6cad54c5b9583272da1e630c9baf1d6883668320af4cc`, igual ao da amostra que o jogo abriu, avançou e regravou na prova da beta.3. O hash da origem permaneceu igual. A desinstalação removeu o executável e a entrada do Windows e preservou a cópia com o mesmo hash. [Prova no CM oficial](#v300-beta3)

Os 72 testes Rust, a formatação, o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção passaram. Os hashes do instalador, da amostra e da exportação conferiram com o manifesto da sessão para Windows limpo. O Windows Sandbox segue indisponível nesta máquina, e a sessão em Windows limpo permanece pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.8

O instalador NSIS para Windows x64 teve SHA-256 `e6296b53de121476875840c2b7f03f1e85b590e49a35996f2f61311b018e34d3`. A instalação em uma pasta de teste registrou `3.0.0-beta.8` no Windows. O executável instalado teve SHA-256 `af829d9e9904b1954eb3184423888ab7d8468b456f19378fea30e08737cbae50`.

O executável instalado abriu a amostra oficial pelo seletor do Windows. Com reputação 9.050 preparada para o Arsenal, a ficha mostrou os preços-base de £22 por ingresso e £442 por carnê. A revisão reuniu essa edição de reputação com o PA 190 de Robert Pires. A reabertura da exportação mostrou CA 175 e PA 190. A comparação integral conferiu um byte alterado em `club.dat` e outro em `player.dat`. A exportação teve SHA-256 `2de5ec65884533dc54f6cad54c5b9583272da1e630c9baf1d6883668320af4cc`, igual ao arquivo aberto, avançado e regravado na prova da beta.3. A origem manteve o SHA-256 `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e`. A desinstalação removeu o executável e a entrada do Windows e preservou a cópia exportada. [Prova no CM oficial](#v300-beta3)

Os 70 testes do núcleo, a formatação, o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção passaram. O roteiro para Windows limpo foi gerado, e os hashes do instalador, da amostra e da exportação local conferiram com o manifesto. O Windows Sandbox estava indisponível nesta máquina. A execução no convidado segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.7

O instalador NSIS para Windows x64 teve SHA-256 `f90c09f43fab371f759048eb3174bd86a6c2261b20ae4c5425e8480a8648ec66`. A instalação em uma pasta de teste registrou a versão `3.0.0-beta.7`. O executável instalado teve SHA-256 `990aafe912a63eb7d885a0be6a8ada2b023f6571501d611a5bda6891ffaf15f3` e diferiu da compilação de produção pelos três bytes do marcador de pacote NSIS.

Pelo seletor nativo, a versão instalada abriu a amostra oficial, preparou a reputação 9.050 para o Arsenal e o PA 190 para Robert Pires e reabriu a cópia exportada. A releitura confirmou a reputação, o PA e o CA 175. A comparação integral isolou um byte de cada edição. O SHA-256 `2de5ec65884533dc54f6cad54c5b9583272da1e630c9baf1d6883668320af4cc` coincide com o da cópia aberta e regravada no CM oficial na validação da beta.3. A origem manteve o hash de referência. A desinstalação removeu o executável e a entrada do Windows e preservou a exportação. [Prova no CM oficial](#v300-beta3)

Os 70 testes Rust, a formatação, o Clippy do núcleo e do Tauri, o TypeScript e o build de produção passaram. O roteiro para Windows limpo foi gerado e os hashes do instalador e da amostra conferiram com o manifesto. O executável do Windows Sandbox estava ausente e a consulta ao Hyper-V retornou falta de permissão. A execução no convidado segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.6

O instalador NSIS para Windows x64 teve SHA-256 `6e9056181cecc94f6decc2a4cb1202201fdcbb2d93160aa452b06e4bfba0a2d7`. A instalação de teste local registrou a versão `3.0.0-beta.6`. O executável instalado teve SHA-256 `ac30506256e2fe1fc8d8aed79e5e11333c503ac2a061248ee5243c0d73973cd8`. A comparação com a compilação de produção encontrou três bytes diferentes no marcador do tipo de pacote que o Tauri ajusta para NSIS.

O executável instalado abriu o save chileno no seletor nativo do Windows, exibiu as datas na revisão e exportou uma cópia idêntica à validada no jogo. A desinstalação removeu o executável e a entrada do Windows e preservou o arquivo exportado. [Prova dos calendários chilenos](#calendários-das-divisões-chilenas)

Os 67 testes Rust, a formatação, o Clippy, a verificação TypeScript e o build de produção passaram. O roteiro para Windows limpo foi gerado com hashes conferidos do instalador e do save de referência. O teste no sistema convidado segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.5

O instalador NSIS para Windows x64 teve SHA-256 `1d4826d00d9cb7a42868a96c3190436b3c479f9f9d47d20adcff839fcac4ef15`. A instalação local em uma pasta nova registrou a versão `3.0.0-beta.5`. O executável instalado coincidiu byte a byte com o build empacotado e teve SHA-256 `0d0257cc85ce4ed55028f8501960935b364b8fad35f17215075fc7edd7ad1a31`.

O aplicativo instalado abriu a carreira de dezembro de 2027 do Restructures, preparou a troca na aba **Competições e histórico**, mostrou os dois clubes na revisão e exportou a cópia. O SHA-256 `569235bcb2781eca6d2c9ba5bc1b6b12b106853726c3f4cece02386041057c98` coincide com o do arquivo que o jogo abriu antes de avançar a carreira. A desinstalação removeu o aplicativo e a entrada do Windows, preservando a cópia exportada. O save de origem manteve seu hash. [Prova da virada dos estaduais](#geração-do-mineiro-e-do-paranaense)

Os 65 testes do núcleo, a formatação, o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção passaram. O roteiro para Windows limpo foi gerado com a beta.5 e a amostra da edição conjunta. Os hashes copiados conferiram com o manifesto. A execução em um sistema convidado segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.4

O instalador NSIS para Windows x64 teve SHA-256 `02e687836a7ae8a994f4a7981328fea48dda29b0d759f265f9b01a855b93f8e0`. O executável extraído declarou `3.0.0-beta.4` e teve SHA-256 `f6dc9495436e058acb4b62a910e96c7a87c735f19ff7496c3dbacfe7d32174e5`. Em relação à compilação anterior ao empacotamento, os três bytes diferentes são o marcador de tipo de pacote que o Tauri ajusta para NSIS.

No Windows local, o instalador atualizou a beta.1 na pasta descartável de validação. A versão registrada mudou para beta.4 e o executável instalado coincidiu byte a byte com o executável extraído. A beta.4 instalada preparou a mudança de £80.000 para zero no maior salário registrado do Arsenal, exportou a cópia e a reabriu pelo seletor nativo. A exportação teve SHA-256 `293f2ac5c898008b6ea8de60fa3af084818bc56121c5eb87b0ea349557ebe054`, igual ao da amostra aberta, avançada e regravada no CM oficial. O desinstalador removeu o executável e a entrada da instalação no Windows e preservou o hash do save exportado. [Prova no Arsenal](#maior-salário-registrado-e-propostas-a-jogadores)

O roteiro de Windows limpo foi gerado com o instalador da beta.4 e a amostra da edição conjunta. A sessão do Windows Sandbox segue pendente. O executável do Sandbox está ausente e a consulta ao Hyper-V retornou falta de permissão. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.3

O NSIS gerou o instalador Windows x64 com SHA-256 `34a9a160cedca3a815d12ca6d70da78ece9209a58a1d7885b02790c70fe4809e` usando o cache local. O executável extraído declarou `3.0.0-beta.3` e coincidiu byte a byte com o build de produção, com SHA-256 `98e8b0c8caba37fb7ba55f09f08410772a4c04f4d5cb02b48afeb444558af548`.

Passaram os 64 testes Rust do núcleo, a formatação e o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção. No Windows local, o executável extraído abriu a amostra oficial pelo seletor nativo. A ficha exibiu a proporção de carnês na bilheteria e a orientação sobre o dia preferido em casa. A revisão mostrou a reputação do Arsenal de 9.000 para 9.050 e o PA de Robert Pires de 182 para 190. O aplicativo exportou as duas mudanças e reabriu a cópia. O SHA-256 da exportação coincidiu com a referência, `2de5ec65884533dc54f6cad54c5b9583272da1e630c9baf1d6883668320af4cc`. O SHA-256 da origem permaneceu `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e`.

Uma comparação independente confirmou que a exportação alterou somente a reputação e o PA. O CM 3.9.68 abriu a cópia de 14 de julho de 2001, disputou amistosos e regravou a carreira em 8 de agosto, com PA 190, CA 175 e reputação 9.052. No controle regravado em 9 de agosto, Pires manteve PA 182 e CA 175, e a reputação chegou a 9.002. O jogo somou dois pontos nas duas carreiras e a diferença de 50 pontos da edição persistiu. Os SHA-256 da regravação editada e da regravação de controle foram `b45c71af03f683e8b05552bf3308a688748710be93861c26be82c8a1cfa72fdf` e `96939ee846e183b1a12435adc6c09fb1455463e58282bd965a97fb1dc1903aaf`.

O roteiro para Windows limpo foi gerado com o instalador da beta.3, a amostra e os hashes de referência. A pasta de entrada foi mapeada como somente leitura. Nesta máquina, o executável do Windows Sandbox e a associação de `.wsb` estão ausentes. O teste no convidado e a desinstalação continuam pendentes. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.2

O NSIS gerou o instalador Windows x64 com SHA-256 `d72baea35c221cb505462caf8e63a1c86c613b5daabc500886e6dace1e71e2fd`. O empacotamento reutilizou o cache local depois que a tentativa de baixar o NSIS falhou. O executável extraído declarou a versão 3.0.0-beta.2 e coincidiu byte a byte com o build de produção, com SHA-256 `8097188d64f3c519b7e131e19e79fc41ab9ccee6f9952fd4438de63675990b4f`.

Os 62 testes Rust, a formatação e o Clippy do núcleo e do Tauri, a verificação TypeScript e o build de produção passaram. No Windows local, o executável extraído abriu a amostra oficial pelo seletor nativo. A revisão mostrou a reputação do Arsenal de 9.000 para 9.050 e o PA de Robert Pires de 182 para 190. O editor exportou as duas mudanças e reabriu a cópia. A exportação teve o mesmo SHA-256 da referência da beta.1, `2de5ec65884533dc54f6cad54c5b9583272da1e630c9baf1d6883668320af4cc`. A origem manteve o SHA-256 registrado no manifesto.

A sessão para Windows limpo foi gerada com o pacote da beta.2 e a referência da exportação conjunta. O perfil de teste do Windows não tem associação para `.wsb` nem o pacote Windows Sandbox. A consulta a máquinas do Hyper-V exigiu permissões administrativas. A instalação em um convidado limpo segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### v3.0.0-beta.1

O NSIS gerou o instalador Windows x64 com SHA-256 `4642f0a9ea3f44d150028fc876802ba0a83a4ad463bda4fe704a767bcc8fe429`. O empacotamento reutilizou o cache local do NSIS e executou fora do sandbox após um erro de carregamento de DLL. O executável instalado em uma pasta de teste coincidiu com o build de produção.

No Windows local, o aplicativo instalado abriu o save oficial do Arsenal pelo seletor nativo. A revisão mostrou a reputação do Arsenal de 9.000 para 9.050 e o PA de Robert Pires de 182 para 190. A exportação pelo seletor nativo teve SHA-256 `2de5ec65884533dc54f6cad54c5b9583272da1e630c9baf1d6883668320af4cc`. A comparação integral confirmou apenas os campos esperados. O SHA-256 da origem permaneceu `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e`.

O roteiro de instalação em Windows limpo usa a edição conjunta do Arsenal e de Robert Pires. O manifesto inclui os hashes do pacote, do save de origem e da exportação de referência. A política de automação do desktop bloqueou a execução do desinstalador local. O teste em Windows limpo e o avanço no jogo desta cópia da prévia seguem pendentes. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

### Exportação conjunta no CM 3.9.68

No Tauri do Windows, a revisão reuniu as alterações do Arsenal e de Robert Pires. Desfazer o nome curto preservou o nome completo editado. A exportação recusou o caminho de origem, gravou em outro caminho e a reabertura do editor confirmou os valores. A comparação dos 96.093.762 bytes encontrou diferenças apenas em `club.dat`, `finance.dat` e `player.dat`. A origem manteve o SHA-256 `334bcf86dc6e0593162902bb731797c4a044658f3062f21cbb71f720e010cd62`.

O CM 3.9.68 mostrou o aviso `index..cpp 5809` no carregamento. Após os avisos, exibiu a carreira e o nome Arsenal União, avançou de 14 a 18 de julho de 2001 e gravou a carreira em outro arquivo. A releitura confirmou o nome completo, o nome curto Arsenal, reputação 9.050, cor principal de fundo de ID 5, Liverpool na primeira vaga de rival, público médio 48.051 e PA 193 de Robert Pires. O saldo inicial de −£125.000 foi atualizado pelo jogo para −£404.857. O seletor nativo do Windows abriu a cópia regravada no Tauri e exibiu a tela Clubes.

No mesmo executável e diretório, o controle com o SHA-256 de origem abriu sem o aviso de índice. A exportação conjunta e a cópia que alterou apenas o nome completo para Arsenal União reproduziram `index..cpp 5809`. A cópia com as demais edições e o nome completo original abriu sem esse aviso. Ela avançou de 14 de julho a 9 de agosto e a regravação preservou a reputação, a cor, a rivalidade, o público e o PA. O jogo recalculou o saldo para −£8.899.730. O SHA-256 da cópia que alterou só o nome foi `44b6dcbb96eb231f3eb53e2e3afab9653d6673e87af3db0e96d9ab6f63c2ec5d`. A contraprova teve SHA-256 `beedda8401a3c6f29bd2b2796a1c0d7a102b67725297bfe2409ac1b17e78c342` e a respectiva regravação `687d2019e4cfab03b69f7f4c694b89b25180791b817cd40b8954059caab26267`. [Busca do índice pelo nome completo](save-format.md#nomes-de-clubes-referenciados-pelo-executável)

### Exportação conjunta no Restructures

Na carreira de 15 de julho de 2027, o núcleo Rust exportou seis edições do Paris Saint-Germain e uma de Warren Zaïre-Emery na mesma cópia.

| Campo | Origem | Exportação e regravação |
| --- | --- | --- |
| Estatuto profissional | Profissional | Semiprofissional |
| Dia preferido dos jogos em casa | Sem preferência | Domingo |
| Melhor colocação geral | 1ª | 2ª |
| Pior colocação geral | 1ª | 16ª |
| Melhor colocação da temporada | 1ª | 2ª |
| Pior colocação da temporada | 1ª | 17ª |
| PA de Warren Zaïre-Emery | 185 | 197 |

Uma comparação integral confirmou que a exportação alterou somente os sete campos em `club.dat`, `club records.dat` e `player.dat`. O Restructures 26/27 V1.1 exibiu o estatuto semiprofissional e os dois recordes gerais na Ligue 1 de 2026/27. A carreira avançou até 22 de julho de 2027 e foi regravada pelo jogo. A releitura confirmou os sete valores e o CA de 160. A geração de uma nova tabela com a preferência de domingo segue em validação.

O SHA-256 da origem permaneceu `67300df63514839cf89407a105266834df059494214de56205e7183ba77e6d8c`. A exportação teve SHA-256 `0662ecd826244f8d32af8b7b2ea0bcbd714468ec25645430a2ee49a91f85d9f5` e a regravação `237284cdc8618cdc91cce659634fb28915cb3c16c56284f6efe1a92897e5a726`.

### Edição de nomes no Arsenal e no Fulham

No Tauri, o nome completo do Arsenal apareceu em somente leitura com a explicação sobre as referências internas. A ficha do Fulham recusou `Arsenal` como nome completo. A revisão aceitou `Arsenal União` como nome curto do Arsenal e `Fulham União` como nome completo do Fulham. A comparação com a origem encontrou exatamente 12 bytes alterados nesses dois campos de `club.dat`. O SHA-256 da origem permaneceu `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e` e a exportação teve SHA-256 `16471cc62e7d82fc353ded14046379f8a5ba08b3207b6204583af34a37ff7b87`.

O CM 3.9.68 abriu a exportação sem o aviso de índice e mostrou `Arsenal União` nos resultados da liga. A carreira avançou de 14 de julho a 21 de agosto de 2001, com uma partida de liga de cada clube. A regravação preservou os dois nomes editados e os nomes `Arsenal` no campo completo e `Fulham` no campo curto. O SHA-256 da regravação foi `c9a1010f1941dadb1de2738c47263aa7dcfaa2c61e06c2bf920222edb059217a`.

### Edição de nomes no Restructures

No Tauri, a ficha do Fulham FC orientou a carregar a instalação antes de editar o nome completo. O carregamento reconheceu 327 vínculos de equipes. O editor recusou `Arsenal` como novo nome completo do Fulham FC e manteve o campo de nome completo do Arsenal em somente leitura. A revisão aceitou `Fulham União` como nome completo e `Arsenal União` como nome curto. A exportação alterou 11 bytes nesses dois campos de `club.dat`. A origem manteve o SHA-256 `d171d603cabe86a8a137407c4aa460dfdc50516d6978039435922beaf5bd3b1f`, e o SHA-256 da exportação foi `3a086abcb32e76ff3dafc6b5cb4715c2327e910ced230bec9826ee7837f4d681`.

O Restructures 26/27 V1.1 abriu a exportação em 27 de junho e regravou em 27 de agosto de 2026, após uma partida de liga de cada clube. A regravação preservou os nomes editados e os 327 pares reconhecíveis pelos arquivos da instalação. Seu SHA-256 foi `948c5f4ad7711915191f355f45cd3e7628a8a76fa04d0b8a330431ad07159e04`.

### Rivalidades do Arsenal e do Liverpool

No Tauri, Tottenham e Chelsea apareceram como rivais recíprocos do Arsenal, e o Manchester United como rival em um só sentido. Ao trocar a terceira vaga por Liverpool, a ficha identificou a referência já existente do Liverpool ao Arsenal. O teste sintético confirmou que preparar ou desfazer a vaga da outra equipe atualiza a indicação. A exportação alterou apenas a terceira referência do Arsenal. O CM 3.9.68 oficial abriu a cópia, avançou de 14 a 18 de julho de 2001 e regravou a carreira com o vínculo nos dois sentidos. A cópia exportada teve SHA-256 `dc69fe02087a831ee30ecd5b9348b73e9051d31dd8b0ff262b47f37e0dcbaffd`.

Na carreira de 1º de setembro de 2001, o Tauri recusou registrar a referência ao Arsenal no Manchester United porque as três vagas estavam preenchidas. Na ficha do Arsenal, **Remover referência inversa** preparou a remoção da primeira vaga do Tottenham. A revisão mostrou `Arsenal → Nenhum` no Tottenham. A comparação integral com a cópia exportada, de SHA-256 `e9a00a4365b7aa27a1814b74005e294dd2a873778b6047e9a3725fc3ba1ab4a5`, confirmou que somente essa vaga mudou. O CM 3.9.68 abriu a cópia, disputou partidas do Arsenal e do Tottenham e regravou a carreira em 9 de setembro de 2001. A releitura verificou as seis vagas dos dois clubes e confirmou a rivalidade na direção Arsenal–Tottenham. O SHA-256 da regravação foi `a3c47fc676f371dc77bc5b511eb9628c6e2be8e5708cf2a4aa6869f41f0a0680`.

### Diretoria e contratos da comissão do América-MG

No Tauri do Windows, a ficha mostrou Marco Antonio Batista como presidente, e Ângelo Pimentel e Mauro Gonçalves da Costa como diretores. Em **Elenco e comissão**, o auxiliar Diogo Giacomini aparecia com £2.430 por semana e término em 27 de dezembro de 2032. O preparador William Batista aparecia com £935 por semana e término em 14 de dezembro de 2030. A leitura binária de `contract.dat` confirmou os valores e as datas. A ficha listou Moacir Júnior como treinador principal com termos indisponíveis na amostra.

### Metas da diretoria do Cruzeiro

O Tauri mostrou **Obter uma boa colocação** e **Não** como valores de origem. Na revisão, as metas passaram a **Sucesso em todas as áreas** e **Sim**. O teste direto do núcleo rejeitou códigos fora das opções e confirmou que desfazer o objetivo da temporada preserva a meta financeira preparada. A exportação pelo Tauri teve SHA-256 `76ddd931e2832524ed2ac45a2267640e99dd98ab9e1a037953df59f21850efaf`, idêntico ao da cópia aberta no jogo. Apenas os bytes 14 e 15 da linha do Cruzeiro em `man_conf.dat` mudaram. O SHA-256 da origem permaneceu igual.

O Restructures abriu a carreira em 3 de janeiro de 2027, disputou partidas e regravou em 2 de março. A releitura confirmou o código `0x0802` e a posição numérica original. No período, o saldo passou de £9.427.431 a £9.166.646 e o acumulador mensal de salários pagos passou de zero a £1.009.233. Esses valores mostram que a carreira continuou processando as finanças. A notícia de expectativas já publicada em 3 de janeiro manteve o texto original.

### Colocação esperada pela diretoria

Na ficha do Arsenal, o núcleo reconheceu a faixa de 1 a 19 e alterou a posição de 1 para 14. O CM 3.9.68 oficial abriu a cópia de SHA-256 `31df68a72f8f5a87321d211fbcc730b6430631e65024f0b3b65b2acca6565cce` em 1º de setembro de 2001 e regravou em 16 de outubro de 2001 depois de disputar partidas. A releitura confirmou a posição 14.

Na ficha do PSG, o Tauri no Windows mostrou a faixa de 1 a 17, preparou a alteração de 1 para 7 e exportou a cópia de SHA-256 `eaa370762afdc9bbb831cf18982f6de8b85238c1f304dcb03cfb3dceb25176c2`. O Restructures 26/27 V1.1 abriu a mesma cópia em 6 de setembro de 2026 e regravou em 17 de setembro de 2026 depois de disputar partidas. A releitura confirmou a posição 7.

Em ambas as amostras, o teste do núcleo rejeitou valores não inteiros e posições fora da faixa, verificou a revisão e o desfazer e confirmou byte a byte que a exportação alterou somente o campo da posição em `man_conf.dat`. A validação cobriu a persistência da posição gravada. O efeito na avaliação do treinador durante a temporada segue em estudo.

Em uma amostra oficial de pré-temporada, o núcleo recusou a troca entre Burnley e Bolton com a posição 22 preparada para o Burnley. Ao preparar primeiro a troca, o editor limitou a posição a 19. A posição 18 continuou preparada ao desfazer a troca, e a faixa voltou a terminar em 23.

### Movimentações a partir do elenco do Arsenal

No Tauri, **Ficha do clube → Elenco e comissão → Abrir elenco** abriu a lista do Arsenal. Com a equipe **Principal** e a busca por `Luzhny`, a ação **Movimentações** abriu a ficha do jogador nas operações de transferência, empréstimo e dispensa. Voltar manteve os dois filtros e o atalho pôde ser reaberto com Enter. A entrada pela ação **Elenco** da lista de clubes também exibiu as três opções na área visível.

A prova preparou uma dispensa sem indenização e exportou a cópia pelo Tauri. A comparação dos blocos encontrou alterações em `transfer.dat`. O CM 3.9.68 oficial avançou de 14 a 18 de julho de 2001 e regravou a carreira. A releitura de `staff.dat` e dos elencos de `club.dat` confirmou que Luzhny ficou sem clube e saiu do elenco do Arsenal. A cópia exportada teve SHA-256 `a98ee3f98db17dd5cec54e4ec209dab91a0c4c066c090c77859c0ddda40f650c`.

### Equipes vinculadas no CM 3.9.68

O Tauri abriu a carreira oficial do Arsenal e mostrou o vínculo do F.C. Barcelona na ficha. O atalho abriu o elenco do F.C. Barcelona B com Albert Jorquera, Andrés Iniesta, Fábio Rochemback e Geovanni. A volta recuperou a ficha do clube principal. A releitura em Rust confirmou a direção dos vínculos no Barcelona, no Bayern e no Benfica, bem como a reciprocidade dos 80 pares reconhecidos na carreira. A consulta ficou disponível assim que o save foi aberto e a sessão ficou sem alterações preparadas.

### Equipes vinculadas do Restructures

O Tauri abriu a carreira do Restructures 26/27 V1.1 e carregou a pasta da instalação pelo seletor do Windows. A sessão reconheceu 327 dos 330 pares da configuração. A ficha do Paris Saint-Germain abriu o elenco do Paris Saint-Germain B, que tinha cinco jogadores. O retorno recuperou a ficha do clube principal.

A releitura em Rust conferiu os vínculos em ambos os sentidos no PSG, Barcelona, Bayern e Benfica. Os cinco jogadores do PSG B tinham vínculo contratual com o principal. No Barcelona B e no Benfica B também apareceram atletas emprestados de outros clubes. Essa distinção será necessária para validar o remanejamento. O carregamento da instalação não criou alterações para exportar.

### Remanejamento entre Barcelona e Barcelona B

Na carreira oficial do Arsenal, a exportação promoveu Andrés Iniesta do Barcelona B ao Barcelona e moveu Roberto Trashorras na direção inversa. A comparação com a origem encontrou apenas as duas referências de equipe em `staff.dat` e as quatro vagas de elenco correspondentes em `club.dat`. No Tauri do Windows, a ficha de Iniesta ofereceu a promoção a partir do catálogo oficial. A revisão mostrou **Equipe B vinculada** e **Principal**, e desfazer removeu a alteração preparada.

O CM 3.9.68 exibiu os dois destinos na busca de jogadores. A carreira avançou de 14 a 25 de julho de 2001 e regravou após partidas da fase preliminar da Liga dos Campeões. A releitura encontrou cada atleta uma única vez nos elencos e confirmou os contratos com o Barcelona. Iniesta manteve £1.605 por semana e vencimento em 15 de junho de 2006, e Trashorras manteve £13.072 por semana e vencimento em 18 de junho de 2005. A carreira de teste tinha a Inglaterra ativa. Os SHA-256 da exportação e da regravação foram `3392b1aa3bebc2791148af1997c5c84fb0cdd6e9b9f467d29e39f38044de9e71` e `6fe9d4005bd1328c5f0cb2cb481c38d374a0242105c2368475ae5803cdaa6bfd`.

### Remanejamento entre PSG e PSG B

No Restructures 26/27 V1.1, o treinador de teste assumiu o PSG em 27 de junho de 2026. O jogo gravou no mesmo dia a situação inicial de Lucas Batbedat, a promoção ao PSG e o retorno ao PSG B. As três gravações registraram o contrato com o PSG, o salário semanal de £100 e o vencimento de 30 de junho de 2028. O jogador pertencia ao ordinal 5576 na situação inicial e no retorno e ao 5575 depois da promoção.

O Restructures abriu a cópia que promoveu Batbedat, avançou até 1º de julho e regravou. A releitura confirmou Batbedat somente no PSG, com o mesmo salário, vencimento e clube contratual. A exportação do núcleo Rust coincidiu byte a byte com a amostra jogada, com SHA-256 `049372347d1cfe3b8085b3e89cb310ab9cec121a2cbf59e02e905224fc3fa3f9`.

No sentido inverso, o Tauri exibiu **Principal → Equipe B vinculada**, mostrou o destino na ficha e exportou a cópia com SHA-256 `fa9d570fee94d59e765d0140b547eae2d1392eb0aefe023fdd37158e266fd341`. O Restructures abriu esse arquivo, avançou até 1º de julho e regravou Batbedat somente no PSG B, com as mesmas condições de contrato. O núcleo também foi exercitado com uma entrada sintética na escalação do PSG. Após remanejar, o arquivo exportado coincidiu byte a byte com a exportação da origem sem essa entrada. Desfazer recolocou o atleta no elenco de origem na sessão.

### Cobertura e aquecimento de Highbury

O Tauri abriu uma carreira do Arsenal de 4 de setembro de 2001 e preparou cobertura de Não para Sim e aquecimento do gramado de Sim para Não. A revisão mostrou os dois campos no registro de Highbury. A comparação binária confirmou a alteração de dois bytes, de `00 ff` para `ff 00`, em todo o save exportado. A origem manteve o SHA-256 `a787d11f8abab8d47a19d88e297c926b77703d693d73c6be961021f4994dfa61` e a cópia exportada manteve `bb17bab306802842a1a4635ecf11f5cec5e2fd37b6e8a8501a71de19e0805e55`.

O CM 3.9.68 oficial abriu a cópia, disputou Arsenal 3 × 0 Fulham em 15 de setembro e gravou outra cópia em 17 de setembro. A visão geral mostrou Highbury, Londres e 38.371 espectadores, dentro dos 38.420 lugares cadastrados. A releitura confirmou `ff 00` no registro regravado. A prova de escrita no Restructures e os efeitos das opções sobre o clima ou os adiamentos seguem em aberto.

### Assentos de Highbury

Na carreira de 22 de setembro de 2001, o núcleo reduziu de 38.420 para 37.700 os assentos de Highbury e manteve a capacidade total de 38.420. A comparação integral isolou o inteiro em `stadium.dat+64` do registro de Highbury. O SHA-256 da exportação foi `52e7588bc08ba09b38e6d88ac6100ea53a86efe8f8b0519b88a52f87917ddee6`.

O CM 3.9.68 oficial avançou até 3 de outubro e regravou os dois valores. A releitura encontrou Arsenal 3 × 1 Boavista e Arsenal 2 × 0 Leeds. A visão geral do segundo jogo mostrou Highbury e 38.414 espectadores, acima dos 37.700 assentos e dentro da capacidade total. O SHA-256 da regravação foi `f57b2f221a97c416a9378aa64798f3a7a331a6f56a196d23f0b46a51ab236322`. O hash da exportação permaneceu igual.

### Proporção de carnês na bilheteria

Na carreira oficial do Arsenal de 3 de outubro de 2001, o Tauri abriu a ficha e mostrou zero carnês vendidos e uma proporção de 67,72961%. A preparação recusou 90% com um erro junto ao campo. A revisão exibiu 67,72961% e 0%. A comparação integral da exportação confirmou apenas a troca da fração de 32 bits em `finance.dat+352`, com SHA-256 `610a31fbca67102e281570691058261b0d1d8ea12c0047fabde5005f09896397`.

O CM 3.9.68 oficial abriu a carreira de origem e a exportação e regravou as duas em 21 de outubro de 2001. Cada simulação incluiu uma partida em casa contra o Middlesbrough pela copa e outra contra o Birmingham pela liga. A cópia editada manteve a proporção em 0%, e Arsenal 2 × 0 Birmingham teve 38.346 espectadores em Highbury. A rubrica mensal de bilheteria ficou em £355.896 no controle e £1.098.618 na cópia editada. As duas regravações mantiveram zero carnês vendidos. Os respectivos SHA-256 foram `76d3efa40184614709dbd5f20b96ab8f8df4429eaff29a5cd159ff8ef0ac5fb1` e `d00d7455e6a37406961fb28e161346582f3e4a871be20d2c7d2f6ef0eea74f07`. O SHA-256 da origem permaneceu `f57b2f221a97c416a9378aa64798f3a7a331a6f56a196d23f0b46a51ab236322`.

No Restructures 26/27 V1.1, a exportação do PSG de 21 de julho de 2027 reduziu a proporção de 76,57755% para 0%. A comparação integral confirmou apenas a edição em `finance.dat+352`. A regravação de 25 de agosto, após PSG 1 × 0 Nancy na Ligue 1, trouxe a proporção recalculada de 80,00882% e a quantidade de carnês zerada. Os SHA-256 da exportação e da regravação foram `7136dd6b180c3578a62acd1c2046e482a71eaeb4a553af27ed42164482d7efa8` e `5304191af01f69976e581d907a2d3e13382133284b455f9d1f38142b4c054a9f`.

A partir da regravação de 25 de agosto, o núcleo exportou 37,5%. O Restructures avançou até 8 de setembro, com PSG 2 × 0 Rennes na Ligue 1. A releitura confirmou 37,5%, zero carnês vendidos e £1.347.165 de bilheteria no mês. Os SHA-256 da exportação e da regravação foram `6566a4cd7af78e4aa80be144219cf67554cfefad882c2d3a3aee3401652c503e` e `76926d68893eaf3f4761674cd8cbdd82295b7880d3f9666b02c0b6e984532ebd`.

### Preço-base do ingresso

No Tauri para Windows, a ficha do Arsenal no CM 3.9.68 mostrou £21 por espectador com reputação 8.801 e estatuto profissional. No Restructures 26/27 V1.1, a ficha do PSG mostrou £22 com reputação 9.201 e estatuto profissional. Preparar reputação 9.500 e estatuto semiprofissional fez a ficha mostrar £23 contra profissional e £22 contra semiprofissional ou amador. A revisão mostrou as duas edições e o desfazer deixou a sessão sem pendências. Os SHA-256 das amostras permaneceram `7aa7fa8e27bc1a56caccf212d130791f8b4685bb3f984a67bbf45daa9022b1e2` e `74b621a261dd01a8131209dfc686b40e4ac2abf6e6ef8d369813bd63ddc98ae1`.

### Preço-base do carnê do Arsenal

No Tauri para Windows, o save oficial mostrou £440 por unidade com reputação 9.000. Na carreira do Restructures de 15 de julho de 2027, a ficha mostrou £454 com reputação 9.370 e passou a £460 ao preparar reputação de 9.500. A revisão mostrou apenas a reputação e o teste desfez a mudança. O SHA-256 da origem do Restructures permaneceu `0662ecd826244f8d32af8b7b2ea0bcbd714468ec25645430a2ee49a91f85d9f5`.

Na regravação do jogo de 22 de julho, a reputação permaneceu em 9.370 e os carnês do Arsenal passaram de 37.154 para 40.346. A receita da temporada passou de £21.973.654 para £23.857.572. A diferença de £1.883.918 coincide com a parte inteira de 3.192 carnês a £454 vezes o fator de 1,3. O SHA-256 da regravação foi `237284cdc8618cdc91cce659634fb28915cb3c16c56284f6efe1a92897e5a726`.

### Instalações de treino e academia do Arsenal

No Tauri, a revisão mostrou o nível 20 com academia e a alteração para 15 sem academia. Na cópia aberta no CM 3.9.68 oficial, o campo de treino passou de condições de topo com academia para condições adequadas. A carreira avançou de 14 a 18 de julho de 2001. A exportação alterou apenas o byte 127 do registro do Arsenal em `club.dat`, e a regravação no jogo preservou o nível 15. A cópia exportada teve SHA-256 `b6be32554a88b810e37d4d8aaf380f4dd11a9740ace42f062ea004423023db1a`.

### Cláusulas pendentes da transferência de Luzhny

O CM 3.9.68 concluiu a compra de Oleg Luzhny pelo Manchester United em 16 de julho de 2001. A regravação de 21 de julho continha três registros para a pessoa de ordinal 14.020. O núcleo retornou os mesmos termos na consulta dos dois clubes, paginada com um registro por página. O Manchester United devia ao Arsenal 25% da próxima venda, £500.000 após dez jogos de liga e £250.000 após dez internacionalizações, conforme os gatilhos de cada cláusula. Os três registros ainda estavam pendentes nessa data. A regravação teve SHA-256 `e3cfb06e48fe0b6d078ae71d1d738c689b6fbf07cfd62bd125e7c228f2d53e78`.

O Tauri abriu a regravação pelo seletor do Windows. A ficha do Arsenal mostrou as três condições como valores a receber do Manchester United. A do Manchester United mostrou os mesmos termos a pagar ao Arsenal. Em uma cópia de diagnóstico com 27 cláusulas, **Próxima** e **Anterior** alternaram entre as duas páginas e preservaram o ajuste da verba em preenchimento.

O núcleo preparou 35% de revenda, £620.000 por jogos na liga e £300.000 por internacionalizações. A consulta mostrou a mesma edição nos dois clubes e permitiu desfazer uma cláusula pelo outro clube. A exportação alterou sete bytes em `transfer.dat` e manteve os gatilhos de dez partidas. A releitura também confirmou os três novos valores em uma exportação separada que deslocou o bloco ao incluir uma dispensa. No CM 3.9.68, a primeira cópia avançou de 21 de julho a 9 de agosto de 2001 e foi regravada com as três cláusulas pendentes e editadas. Os SHA-256 da exportação e da regravação foram `947815df5f75748dcc70712d286db117f8ee74fa43afdedcf827c8f905d779e6` e `3d4b452c3615c637d06abe43abe848ee489fa1ba9aa77c484bfadabec55fb679`.

No Tauri do Windows, o formulário recusou 101% e preparou os três valores válidos. A revisão mostrou os termos anteriores, os novos e os clubes envolvidos. Desfazer a cláusula por internacionalizações restaurou £250.000 e preservou as outras duas edições. Após reaplicar £300.000, a exportação pela janela teve o mesmo SHA-256 da cópia testada no jogo. O SHA-256 da origem permaneceu igual.

Em uma segunda prova, o Tauri abriu a cópia de 21 de julho pelo seletor do Windows e preparou os dois gatilhos de uma partida. A comparação com a origem encontrou duas mudanças de byte em `transfer.dat`, ambas de 10 para 1. O arquivo exportado pela janela teve SHA-256 `06fa6c52b18bd46d2ec6da1ed5a6e7b3ab6cf024caef4b48a351c1ab5ff7fb22`, igual ao da cópia carregada no CM.

O CM 3.9.68 avançou até 8 de setembro de 2001. Em `news.dat`, o jogo registrou £620.000 pela primeira partida de liga em 18 de agosto e £300.000 pela primeira internacionalização desde a transferência em 1º de setembro. Os dois registros identificam Luzhny, o Manchester United e o Arsenal. Na regravação, o contador da liga passou de zero a quatro, o total de internacionalizações passou de 24 a 25 e apenas a cláusula de 35% da próxima venda continuou pendente. O SHA-256 da regravação foi `0722fb088058fa87159c6e139bb397aeb0962a0c8938d83b770d98c3285e408e`. A prova de pagamento no Restructures segue pendente.

### Parcelas de transferências concluídas

O CM 3.9.68 oficial concluiu a transferência de Oleg Luzhny do Arsenal para o Manchester United em 16 de julho de 2001 por £3.500.000 em dez parcelas. Antes da transferência, a consulta mostrou zero para os dois clubes. Na regravação de 18 de julho, o Tauri mostrou £3.150.000 a receber para o Arsenal, dos quais £350.000 seriam pagos no próximo fechamento. A releitura em Rust confirmou os mesmos valores a pagar para o Manchester United.

O jogo avançou para 7 de agosto de 2001 e gravou uma nova cópia. A releitura confirmou £2.800.000 pendentes de cada lado, com £350.000 previstos para o fechamento seguinte. A cópia entregue ao jogo manteve o SHA-256 `6d4c42caca1c2adafa1a2ba42e8e69e18502ed7d5c891e955815552fe1ef51e7`.

A partir da regravação de agosto, a ficha do Arsenal alterou oito parcelas de £350.000 para sete de £500.000. A revisão vinculou a mudança aos dois clubes e a exportação atualizou apenas a linha do parcelamento e as duas reservas, de ±£83.333 para ±£119.047. O arquivo exportado teve SHA-256 `04702cd87ff0ce7859d1f0aeca43b69918856f447747e6a1da972c6c6effd81f` e a origem manteve `100deff3aa04d81a99289f715f1345fabb2c77e7b1b58b94e8f7327d905b0bd8`.

O CM abriu essa exportação, avançou até 4 de setembro e regravou a carreira. O demonstrativo do mês anterior registrou £500.000 como venda para o Arsenal e como compra para o Manchester United. A fila ficou com seis parcelas de £500.000 e as reservas passaram a ±£69.047. Em prova separada que mudou somente o valor mensal, a carreira avançou dois fechamentos até 3 de outubro e regravou seis parcelas e reservas de ±£19.047.

Em um controle derivado da gravação de 7 de agosto, acrescentei um segundo compromisso de teste entre os mesmos clubes e ajustei as reservas de origem para ±£133.332. O Tauri preparou oito parcelas de £420.000 e nove de £315.000, mostrou os dois compromissos na revisão e totalizou £735.000 para o próximo fechamento. O teste do núcleo desfez o segundo compromisso preservando o primeiro. As exportações pelo núcleo e pelo Tauri foram idênticas. Apenas os valores mensais das duas linhas e as reservas dos dois clubes mudaram na exportação. As reservas passaram a ±£174.998. A cópia teve SHA-256 `57def97c3090f626e78b18c848620fc58a462214a1a89029b24352e8eea219c1`.

O CM 3.9.68 oficial avançou a carreira até 9 de setembro e a regravou. O demonstrativo registrou £735.000 de receita de transferências no Arsenal e de despesa no Manchester United. A comparação do arquivo regravado confirmou sete parcelas de £420.000, oito de £315.000 e reservas de ±£132.998.

No Restructures 26/27 V1.1, o save de 18 de janeiro de 2028 registrava 11 parcelas de £131.220 do Cruzeiro para o Palmeiras e um recebimento separado do Fluminense. Preparei e desfiz a edição pelo Cruzeiro, depois exportei pelo Palmeiras com sete parcelas de £210.000. A comparação integral confirmou mudanças somente na linha do compromisso e nas duas reservas. A reserva líquida do Cruzeiro passou de £9.271 para −£9.486, e a do Palmeiras passou de £31.242 para £49.999. O SHA-256 da origem permaneceu `75ce754207ef3536ef436d4b5a91519ce25f5e09fe66e0f91ff9954b09b48c95`, e o da exportação foi `c8fccfb06c132154ef01697ccc6e2f814272a766a71eecc316108bc318c59260`.

O jogo abriu a exportação, avançou até 8 de fevereiro de 2028 e regravou seis parcelas de £210.000. As despesas com compras de jogadores do Cruzeiro em janeiro passaram de £270.363 para £480.363 após o pagamento. A reserva do compromisso caiu £21.000 nos dois lados, com os sinais de débito e crédito correspondentes. As reservas líquidas regravadas também incluem novos compromissos com Red Bull Bragantino e Fluminense. A releitura confirmou £1.260.000 ainda a pagar pelo Cruzeiro e o recebimento original do Fluminense com dez parcelas restantes. O SHA-256 da regravação foi `393b3818ee066a2ea0cd055adeb1b0abf933b7310859bfb481e998d51c234a37`.

O Tauri abriu a regravação de fevereiro e voltou a oferecer a edição do compromisso porque os demais pagamentos e recebimentos dos dois clubes ainda tinham contribuições fixas. A segunda edição manteve seis parcelas e passou o valor para £315.000. A exportação alterou somente a parcela e as reservas líquidas, que passaram de £23.370 para £8.870 no Cruzeiro e de £58.551 para £73.051 no Palmeiras. O SHA-256 exportado pelo Tauri e pelo Rust coincidiu com o arquivo aberto no jogo, `7233866ac32213d1d84c4ec0ec15b3da0a1531e2e649a1733d2381946d798ee4`.

Após avançar até 28 de março, o Restructures regravou cinco parcelas de £315.000, com saldo de £1.575.000, e aplicou nova redução de £31.500 à contribuição do compromisso. O Palmeiras registrou £439.120 em vendas de jogadores no mês anterior, soma das duas parcelas de £315.000 e £124.120 previstas para o fechamento. A releitura confirmou que o compromisso entre Cruzeiro e Palmeiras ainda podia ser editado. O SHA-256 da regravação foi `d79a454ca6fdd435d69d4379d040f92f4ddb85821945e28825502aef8096a247`.

Na janela do Tauri para Windows, o save de 8 de fevereiro mostrou julho de 2028 como último fechamento previsto das seis parcelas para o Palmeiras. Preparar sete parcelas mudou a previsão para agosto de 2028. A revisão mostrou a mudança de prazo e o desfazer removeu a edição. A previsão também apareceu nos dois compromissos disponíveis para consulta. A amostra manteve o SHA-256 `7233866ac32213d1d84c4ec0ec15b3da0a1531e2e649a1733d2381946d798ee4`.

No Tauri para Windows, o save de 8 de fevereiro com seis parcelas de £315.000 mostrou a reserva líquida de £8.870 no Cruzeiro. Preparar seis parcelas de £420.000 fez a reserva do Cruzeiro cair para −£5.630 e a do Palmeiras subir de £73.051 para £87.551. A revisão mostrou a edição pelo Cruzeiro e o desfazer deixou a sessão sem pendências. O SHA-256 da origem permaneceu `7233866ac32213d1d84c4ec0ec15b3da0a1531e2e649a1733d2381946d798ee4`.

### Ajuste da verba de transferências do PSG

No Tauri, o ajuste do PSG passou de zero para £5.000.000 na unidade do save. A exportação alterou somente o campo de quatro bytes em `man_conf.dat`. Na tela de finanças do Restructures 26/27 V1.1, a verba exibida passou de £131 milhões para £143 milhões, com o mesmo saldo. A carreira avançou de 1º a 8 de julho de 2026, e o arquivo regravado pelo jogo manteve os £5.000.000 no campo. A cópia exportada teve SHA-256 `0eb0c3b09be9f9b796f8c8c665c3cf3e49a78f65db6cc12fa1beb6a9997e772f`.

No save oficial do Arsenal, o núcleo recusou valores fora da faixa, desfez a edição e exportou novamente com um ajuste de −£2.000.000. A comparação isolou os quatro bytes do campo. No CM 3.9.68, a verba exibida passou de £14.500.000 para £12.500.000, com o mesmo saldo. A carreira avançou de 14 a 18 de julho de 2001. O arquivo regravado manteve −£2.000.000 no campo. A cópia exportada teve SHA-256 `3a639cb35437d1e8a76e67c1b15191a5c5031322637dd7e907a1ad141204a887`.

### Crédito de investimentos do Cruzeiro

No Tauri para Windows, o Cruzeiro recebeu um crédito de teste de £1.234.567 na carreira de 3 de janeiro de 2027. A revisão mostrou a mudança do saldo de £9.427.431 para £10.661.998 e os dois acumuladores de Investimentos de zero para £1.234.567. A comparação integral da exportação isolou os três campos em `finance.dat`. A origem preservou o SHA-256 `85e1d892c533c851add6954663ef08672e63dd73e9526d3c00f349b8a0f66678`. A exportação teve SHA-256 `6ec2659efba05b90bed19fb108b086cee29537a4d6dfee76a5af1465bb3dbe66`.

O Restructures 26/27 V1.1 abriu a exportação e exibiu £3.086.417 em Investimentos no mês e no ano, com a conversão de moeda dessa instalação. O teste sintético do núcleo validou os limites, a rejeição de uma edição direta conflitante e a soma a um valor já preparado.

A carreira disputou partidas do Mineiro e da Série A e foi regravada em 6 de fevereiro de 2027. Na releitura, fevereiro estava zerado e a coluna do mês anterior e a da temporada continham £1.245.942 cada. O acréscimo de £11.375 coincide com o valor máximo calculado pela rotina mensal para um clube com ações em bolsa e reputação 6.500 na origem. O saldo regravado foi £11.037.138. O SHA-256 da regravação foi `cac81f30251fafdcb5c312a0ac69c70cc91846f4b8fb60ff10b24afb80a84059`.

### Crédito de investimentos do Arsenal

O núcleo lançou £87.654 em uma cópia da carreira de 30 de setembro de 2001 usada na prova do fechamento do Arsenal. Na reabertura, o saldo passou de £5.567.604 para £5.655.258, Investimentos do mês passou de £123.456 para £211.110 e o acumulador da temporada passou de £456.789 para £544.443. A comparação integral isolou os três campos em `finance.dat`. A origem manteve o SHA-256 `8fceb6fde50087d7cedca5981becaac327758ed40818b36a6f9623dfdc50390c`. A exportação teve SHA-256 `627ce219ae474555483165b36bbc9fb4cb544fa27b4df0075617fac3467778ab`.

O CM 3.9.68 oficial exibiu £211.110 em Investimentos do mês e £544.443 no acumulador da temporada. Depois de avançar até 6 de outubro e regravar, a releitura confirmou £0 em outubro, £211.110 no mês anterior e £544.443 na temporada. O saldo atualizado foi £5.370.678. A regravação teve SHA-256 `739a231c722b54068ef26893ee41eb9609a02b5fe20ccc087b42bc6baadd3654`.

### Situação financeira e intervenção dos credores

No Tauri para Windows, o Cruzeiro passou de £9.427.431 para £25.000.000 e apareceu como **Rico**. O América-MG passou de £1.884.541 para −£15.000.000, recebeu intervenção ativa e apareceu como **Falido**. A revisão mostrou os três campos. O teste direto do núcleo desfez apenas a intervenção e confirmou que o América-MG passou a **Inseguro** com o saldo negativo preservado. A exportação pelo Tauri alterou somente `finance.dat`, com SHA-256 `37ecbc31c6e7cff20856f12ab44b8319d5ff7e51538d599ffa352410ac5a6234`, idêntico ao da cópia aberta no Restructures. O SHA-256 da origem permaneceu igual.

O jogo exibiu **Rico** e **Falido** em **Informação Geral** e regravou a carreira em 13 de abril de 2027, após avançar de 3 de janeiro. A intervenção permaneceu ativa no América-MG. O saldo do clube terminou em −£15.736.805, diferença explicada pelos £1.011.598 de receitas e £1.748.403 de despesas da temporada, incluindo £1.080.130 de juros pagos. No Cruzeiro, o saldo terminou em £25.124.097, diferença explicada por £6.099.998 de receitas e £5.975.901 de despesas, com £188.123 de juros recebidos.

Ao reabrir a exportação de janeiro no Tauri para Windows, o América-MG, com reputação 4.500, exibiu 2,40% ao mês a pagar com saldo de −£15.000.000. Preparar −£4.500.000 exibiu 1,80% a pagar. Preparar £1.000.000 exibiu 0,25% a receber. A revisão listou somente o saldo. A edição foi desfeita e o SHA-256 da amostra permaneceu `37ecbc31c6e7cff20856f12ab44b8319d5ff7e51538d599ffa352410ac5a6234`. Uma releitura da regravação de abril confirmou os juros da temporada comparados acima.

No CM 3.9.68 oficial, a cópia do Arsenal de 16 de agosto de 2001 passou de £5.497.801 para −£45.000.000 e recebeu intervenção ativa. Ao desfazer somente a intervenção, o núcleo voltou a indicar **Inseguro** com a dívida preservada. A comparação integral confirmou que a exportação alterou somente os campos de saldo e intervenção em `finance.dat`. A cópia aberta no jogo teve SHA-256 `2a7e9d895e583e365de1284bf7406069bb9f576376e9a2761ae98f842543996e` e exibiu **Falido** em **Informação Geral**.

A carreira avançou até 6 de setembro com partidas da Primeira Liga. A notícia de 25 de agosto registrou a entrada de uma nova direção e a quitação das dívidas. O jogo exibiu Warren Hodgson como presidente e a situação financeira como **Regular**. A regravação confirmou o código de intervenção zero e £9.006.269 de saldo. As receitas da temporada aumentaram £56.324.800, incluindo £53.049.622 em **Investimentos**, e as despesas aumentaram £2.318.531. A diferença de £54.006.269 coincidiu com a variação do saldo. O SHA-256 da regravação foi `391dee83373076ca67b3b8397170a73c1add092ca31c4abedeb51fa095dc314d`. A origem e a exportação mantiveram seus hashes.

### Notícias de patrocínio e outros eventos financeiros

A varredura dos registros completos de `news.dat` leu 867 arquivos locais, entre origens, exportações e regravações. Todos ajustaram ao tamanho do vetor de notícias, seguido pela tabela de caixas de entrada. Desses arquivos, 821 tinham 100 posições para notícias e 46 tinham 200. A consulta confirmou 14 eventos distintos de tipo `0x1779`, nas variantes 2 e 7, e nenhum da variante 6, usada para patrocínio.

No CM 3.9.68, a notícia de 25 de agosto de 2001 confirmou a troca de diretoria do Arsenal com £53.049.622, variante 2. No Restructures, o registro de 31 de julho de 2026 confirmou a abertura de capital do Middlesbrough com £15.194.439, variante 7. A data vem do byte 205 de cada notícia. Na amostra do Middlesbrough, os bytes imediatamente anteriores ao tipo pertencem à notícia precedente, de 25 de julho. O SHA-256 da amostra foi `bc976635b8d10dcd64d0076140bd80fb72d4791eed4ffbd4c0775433470c0b8c`. O evento de patrocínio é enviado ao treinador humano do clube e pode sair da caixa de entrada com o avanço da carreira. O demonstrativo usa a rubrica Investimentos para os créditos. [Formato de notícias e créditos](save-format.md#situação-financeira)

Na consulta do editor, o núcleo reproduziu os valores e as datas do Arsenal e do Middlesbrough. O Tauri para Windows abriu a carreira do Restructures e exibiu £15.194.439 em **Abertura de capital**, com a data de 31 de julho de 2026. O teste sintético confirmou a seleção do patrocínio de maior identificador entre avisos da mesma data, o descarte de datas futuras e de clubes fora do cadastro e a rejeição do bloco com tamanho incompatível.

A conferência das caixas de entrada nos mesmos 867 arquivos reconheceu todas as áreas de 100 posições e encontrou 174 ocorrências ativas dos tipos `0x1779` e `0x177c`, incluindo repetições entre saves. O teste sintético confirmou a leitura após a volta ao fim da área, ignorou um patrocínio residual de £1.000.000 além do primeiro identificador vazio e rejeitou um cursor fora da caixa. Com a leitura atualizada, o Tauri para Windows voltou a exibir o aviso válido do Middlesbrough de £15.194.439. A amostra manteve seu SHA-256.

### Exportações de ações em bolsa

O núcleo ativou ações em bolsa para o Arsenal em uma carreira do CM 3.9.68 de 17 de setembro de 2001 e removeu a condição do Cruzeiro em uma carreira do Restructures 26/27 V1.1 de 3 de janeiro de 2027. As cópias reabriram no editor. A comparação integral verificou uma única alteração em cada arquivo, em `club.dat+130` no clube escolhido. O Arsenal passou de `0x00` para `0x01` e o Cruzeiro de `0xff` para `0x00`. Os SHA-256 das exportações foram `04c0af882129d3ced2dc78264fc59457b1e5c34746a3ed1cc1401198934abd47` e `1066875c6d7ebd1819dd0b78141c109558f3dacb767145445a1eb33c0309c016`, respectivamente. Uma cópia separada foi regravada no CM oficial. [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal)

Na exportação de 25 de junho de 2002, a notícia de 19 de junho registrava £6.807.000 para o Arsenal, com código zero de ações em bolsa. A rubrica **Dividendos** do mês e da temporada anterior já continha o mesmo valor. A cópia exportada em 28 de junho com a opção ativada conservou a notícia e o lançamento. Até a gravação de 2 de julho, o jogo transferiu £6.807.000 para o mês anterior e conservou o acumulador da temporada anterior. A notícia continuou com o código zero e o cadastro do clube, com o código um. [Exportação de junho e avanço](#regravação-conjunta-do-histórico-do-arsenal)

Em uma prova controlada, as duas exportações da carreira de 15 de junho de 2002 receberam saldo de £200.000.000 e diferiram entre si somente no byte de ações em bolsa. As duas partiram de reputação 8.801 e sem lançamento na rubrica **Dividendos**. Na cópia com a opção ativada, o CM 3.9.68 registrou £21.676.863 em 19 de junho. O valor corresponde a `8.801 × 2.463`, dentro da faixa observada no executável. A releitura de 22 de junho confirmou o valor no mês e na temporada anterior, com zero na temporada atual, e a notícia registrou o código um. O SHA-256 da regravação foi `75664e0489b6255a0a6c11e1166411064e2364e7ba45f61fd81acd197b1d034a`.

Na cópia de controle, o jogo registrou £17.258.761 na mesma data, com código zero na notícia. O valor corresponde a `8.801 × 1.961`, dentro da faixa do ramo sem ações em bolsa. A releitura de 24 de junho confirmou o valor no mês e na temporada anterior, com zero na temporada atual. O SHA-256 da regravação foi `f2e8c5f6633042946b6bbcd436732563c2af2a1e58d6e1751535d8480444d8a7`. As duas exportações mantiveram seus hashes após o avanço e a origem manteve `7aa7fa8e27bc1a56caccf212d130791f8b4685bb3f984a67bbf45daa9022b1e2`.

No CM oficial, a consulta do núcleo classificou £21.676.863 como dividendos a acionistas, e £17.258.761 e £6.807.000 como pagamentos de fim de temporada. No Restructures, o Tauri exibiu **Dividendos a acionistas** de £24.316.354 para o Arsenal em 19 de junho de 2027, a partir de um aviso com código `−1`. Preparar **Não** no cadastro atual preservou o rótulo e o valor do aviso. O teste desfez a edição e a amostra manteve o SHA-256 `274a91d134598dbb928f4c9bba812da97b1861d1e35d04e346b88099186488ed`. A prova de um novo pagamento após alterar a condição no Restructures segue pendente.

Para repetir o controle no Restructures 26/27 V1.1, o núcleo exportou duas cópias da regravação francesa de 29 de novembro de 2026. O PSG partiu de reputação 9.201, sem despesas de dividendos nos quatro períodos e com saldo de teste de £500.000.000. O editor reabriu as duas cópias. A comparação integral confirmou que só o saldo do PSG mudou na cópia de controle e que entre as duas exportações só mudou `club.dat+130`. Os SHA-256 da origem, da cópia com a opção desligada e da cópia com a opção ligada foram `4f949f9d0320f2f2a5c8097e14a9562897b02d414ce0b7163b39c81af696488a`, `28ad052b66823cbbf9ac58f55993e752cbfa6b8b8169fb38b56f0fc39082612c` e `74b621a261dd01a8131209dfc686b40e4ac2abf6e6ef8d369813bd63ddc98ae1`. O avanço no jogo continua pendente.

### Troca na diretoria do Arsenal e do Cruzeiro

No save oficial do Arsenal, Ken Friar assumiu a presidência e Peter Hill-Wood recebeu o código 2 na vaga que Friar ocupava. No Restructures, Joaquim Pinto assumiu a presidência do Cruzeiro e Pedro Lourenço recebeu o código 3 na vaga de Pinto. O núcleo reabriu ambas as cópias. A comparação integral encontrou mudanças apenas em `club.dat+191`, `club.dat+195` e no byte `staff.dat+61` das duas pessoas de cada clube. Os SHA-256 das exportações foram `c73ba75e7408825bce59e5a6155d9b78a4b993ea26f60d29fa37573417658a38` e `e8c08aa5d4c3041a77108abbc66343d10f642f292141c19cd4c79192aa9d6f7e`, respectivamente.

O CM 3.9.68 oficial abriu a exportação em 17 de setembro de 2001, disputou partidas da liga e da Liga dos Campeões e regravou a carreira em 22 de setembro. A leitura independente confirmou Ken Friar na presidência, Peter Hill-Wood na vaga de diretor e as duas vagas restantes vazias. O SHA-256 da regravação foi `08f5e692082d8ef76cb1b0f3443e908e83bfc651c1a9664bb8c4ba4078058b3a` e o da exportação permaneceu igual.

O Restructures abriu a exportação em 3 de janeiro e regravou a carreira em 9 de janeiro de 2027. Uma leitura independente confirmou Joaquim Pinto na presidência, Pedro Lourenço no cargo de diretor e as demais vagas preservadas. O SHA-256 da regravação foi `82ac187b6d802b0dab9fb87bf929f46f1e6453a3523fa36d07125405aed92282` e o da exportação permaneceu igual.

### Troca de cargos na comissão do América-MG

O Tauri mostrou William Batista como auxiliar e Diogo Giacomini como preparador na prévia e na revisão. A exportação teve SHA-256 `8d7b71665b7b07d75d013b0cd1dcecd7ce3010c266aff1937e0786479eed79c7`, igual ao arquivo da prova binária que alterou duas vagas em `club.dat` e dois bytes de cargo em `staff.dat`. O Restructures exibiu os cargos ajustados e regravou a exportação do editor após avançar de 3 a 5 de janeiro de 2027. A releitura confirmou cargos, salários e vencimentos dos dois integrantes.

### Mudança para vaga livre na comissão

O Tauri abriu a carreira do América-MG de 3 de janeiro de 2027, selecionou Diogo Giacomini e preparou sua mudança de preparador físico para uma vaga livre de olheiro. A revisão indicou a vaga de preparador desocupada e o novo titular da vaga de olheiro. A comparação integral da exportação confirmou alterações apenas em `club.dat+415`, `club.dat+447` e `staff.dat+61`, nos registros do clube e do integrante. O SHA-256 da origem permaneceu `8d7b71665b7b07d75d013b0cd1dcecd7ce3010c266aff1937e0786479eed79c7`. O da exportação foi `916d59738f182554148c5d039adea8837fa158c55240f7ffa023a3fc947b8c82`.

O Restructures 26/27 V1.1 exibiu Giacomini como olheiro na ficha da pessoa, avançou até 30 de janeiro de 2027 e regravou a carreira após América-MG 2 × 1 Villa Nova pelo Campeonato Mineiro. A releitura do save confirmou Giacomini na quarta vaga de olheiro, a primeira vaga de preparador livre e os demais titulares nas mesmas vagas. O vínculo continuou com o América-MG, com salário de £2.430 por semana no registro, vencimento em 27 de dezembro de 2032 e data de início preservada. O SHA-256 da regravação foi `f041fdeaeb1f367879b95e05f51e72c7aee57558e61f5d62409423141db720e6`.

Na prova oficial de 17 de setembro de 2001, o Tauri exportou Mick Docherty de preparador físico para a terceira vaga de fisioterapeuta do Burnley. A comparação integral confirmou alterações apenas nas duas vagas em `club.dat+415` e `club.dat+471` e no cargo em `staff.dat+61`. O CM 3.9.68 exibiu Docherty como fisioterapeuta e regravou em 26 de setembro, após duas partidas do Burnley pela Primeira Liga. A releitura preservou todos os demais integrantes dos dois cargos, o vínculo com o Burnley, seu início, o salário semanal de £275 e o vencimento em 21 de junho de 2005. Os SHA-256 da origem, da exportação e da regravação foram `6f9e32fab1c0c666a51c24432bb97ced7968892f5896b40a329b4865e5945705`, `b05473beeff6b77ddcb73443f4212be3e02b31601b78b5c337e3df25236dc638` e `e9e6fd270814e7a95fb6cb193ccb2abd4fea26e12f6f97358854123a1b0ec80f`.

### Vaga livre na comissão do Bayern

Em 17 de setembro de 2001, o Tauri mostrou a equipe amadora vinculada ao Bayern e exportou Wolfgang Dremmler de preparador físico para a terceira vaga de fisioterapeuta. A comparação integral confirmou mudanças apenas nas duas vagas do Bayern em `club.dat+415` e `club.dat+471` e no cargo de Dremmler em `staff.dat+61`. O CM 3.9.68 exibiu o novo cargo na ficha, processou Bayern 3 × 0 Maiorca em 18 de setembro e regravou a carreira em 22 de setembro.

A releitura confirmou Dremmler como fisioterapeuta, as vagas da comissão da equipe amadora intactas e o contrato preservado, inclusive o início e o salário semanal de £833. Os SHA-256 da origem, da exportação e da regravação foram `6f9e32fab1c0c666a51c24432bb97ced7968892f5896b40a329b4865e5945705`, `2785753339702a929f1a1fbd39635a017de1f8208ab7eb819185578def365ac2` e `2f60a7f95229d2eb96d4b8a7b30c2b3143cf4a4e8d6c7d95053b923a656b1176`.

### Exportação de vaga livre na comissão do Magdeburg

Em uma carreira do Restructures 26/27 V1.1 de 27 de junho de 2026, o núcleo carregou os vínculos da instalação e exportou Erwin Bradasch de preparador físico para a sétima vaga de olheiro do 1. FC Magdeburg. A comparação integral confirmou mudanças somente em `club.dat+415`, `club.dat+459` e `staff.dat+61`. Ela confirmou o contrato de £206 por semana e o registro do 1. FC Magdeburg II preservados. A origem tem SHA-256 `4a147141b5b8380c237b31a1c6dac54776c594d6de8e5758447fa7a5eb233589` e a exportação, `d981b69393bef380b4fd044b5349f0d924867ea43cdba00ef1f193ca39fdc82e`. A abertura e a regravação no jogo seguem pendentes.

### Troca entre preparador físico e olheiro

No Tauri para Windows, a revisão da ficha do América-MG mostrou Ivan Schneider passando de olheiro a preparador físico e William Batista de preparador físico a olheiro. O núcleo também confirmou que desfazer restaura as duas vagas. A exportação da janela teve o mesmo SHA-256 da cópia aberta no Restructures 26/27 V1.1, `555a9431dc148ab1f49b8d9c6c0552aae770a3ef569d7e5244a75f41d9683edf`. Só mudaram as duas referências em `club.dat` e os dois bytes de cargo em `staff.dat`.

O jogo avançou de 3 de abril a 12 de maio de 2027 e mostrou os cargos novos na informação geral do América-MG. A releitura confirmou que William continuou com £935 por semana e vencimento em 14 de dezembro de 2030. Ivan continuou com £112 por semana e vencimento em 19 de dezembro de 2029. O auxiliar Diogo Giacomini manteve o cargo. A regravação teve SHA-256 `5c05affd48d3dad4b7f6428163b895c155c1a710460d9676e71afcfb7d653467`.

### Troca na comissão do PSG

O Tauri para Windows habilitou a troca após carregar o catálogo da instalação e reconhecer o vínculo com o PSG B. A revisão mostrou Quentin Billy passando a preparador físico e Pedro Gómez a olheiro. A exportação alterou somente as duas referências nas vagas do PSG em `club.dat` e os dois bytes de cargo em `staff.dat`. O arquivo exportado pela janela e o que foi aberto no jogo tiveram SHA-256 `4ab391922099a37a767a0b44657ba55c0527ba1982632cbe0b0c181c4f09ba57`.

O Restructures 26/27 V1.1 avançou de 28 de agosto a 17 de outubro de 2026 e regravou a carreira. A releitura confirmou as vagas, o salário de £4.500 e o vencimento em 7 de junho de 2028 de Pedro, além do salário de £273 e do vencimento em 14 de junho de 2028 de Quentin. As vagas de comissão do PSG B continuaram vazias. O SHA-256 da origem foi `22c0cc865b780658ea2be7717c31fd9e65003b59d6a64f47f7cbd48f7606cc42` e o da regravação foi `0c7aa315bd043126c19edf9a4c185a15561aad8a7cdf59c00a3997a61f2c985c`.

### Troca na comissão do Bayern

O núcleo reconheceu o vínculo do Bayern com sua equipe amadora e exportou a troca de Sepp Maier, de preparador físico a olheiro, e Wolfgang Dremmler, de olheiro a preparador físico. A exportação alterou somente as duas referências nas vagas do Bayern em `club.dat` e os dois bytes de cargo em `staff.dat`. O CM 3.9.68 abriu a cópia, avançou de 14 a 18 de julho de 2001 e regravou a carreira. A releitura confirmou os cargos, as £4.166 semanais e o vencimento em 30 de junho de 2006 de Maier, além das £833 semanais e do vencimento em 30 de junho de 2004 de Dremmler.

Ao gravar em português, o jogo passou a registrar os clubes como FC Bayern Munique e FC Bayern Munique (A). Os registros conservaram os IDs 1636 e 1637, a nacionalidade e o indicador de equipe vinculada. O catálogo passou a reconhecer os nomes gravados em português. A releitura confirmou o vínculo nos dois sentidos, e o Tauri mostrou a equipe amadora e os cargos novos ao abrir a regravação. Os SHA-256 da origem, da exportação e da regravação foram `3392b1aa3bebc2791148af1997c5c84fb0cdd6e9b9f467d29e39f38044de9e71`, `5f846df0bba20daa654b143f9ee0c7a77f9eb7a240219242d775b18f46f10fed` e `06e7d6f566b9dd34c1d7052d7d0a6ba08b60527cb37d92b66c1fa0245f9d0c6f`.

### Troca de olheiro e fisioterapeuta

O núcleo preparou duas trocas na mesma cópia. No América-MG, Ivan Schneider assumiu como auxiliar técnico e Diogo Giacomini passou a olheiro. No Athletico, Luiz Martins assumiu como auxiliar técnico e Fabio Moreno passou a fisioterapeuta. A prévia e a revisão refletiram os cargos novos, e desfazer cada troca restaurou as opções da ficha.

O Restructures 26/27 V1.1 abriu a cópia, avançou de 3 a 9 de janeiro de 2027 e regravou a carreira. A releitura confirmou as quatro vagas, os códigos de cargo, os vínculos, os salários e os vencimentos. A exportação coincidiu byte a byte com uma cópia da origem em que só foram aplicadas as quatro referências em `club.dat` e os quatro bytes de cargo em `staff.dat`. Os SHA-256 da origem, da exportação e da regravação foram, respectivamente, `85e1d892c533c851add6954663ef08672e63dd73e9526d3c00f349b8a0f66678`, `05443716a519de5ff90da36d932e0b8c80d167abdadc885621b17ad033e73b91` e `3ed4518f8c7e3bdb74f73c63a29ecd53388c1037a1c6bc7c17cdcfe1af828b18`.

O CM 3.9.68 regravou as trocas entre Giorgio Ciaschini e o olheiro Cesare Maldini no Milan, entre Lee Harwood e o fisioterapeuta John Harris no AFC Wimbledon e entre Ruud Krol e o preparador Wil Coort no Ajax. A carreira avançou de 14 a 18 de julho de 2001 e disputou partidas da fase preliminar da Liga dos Campeões. A comparação da exportação com a origem encontrou alterações somente nas seis vagas e nos seis bytes de cargo. A releitura da regravação confirmou vínculos, salários e vencimentos. Os SHA-256 da origem, da exportação e da regravação foram `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e`, `b93726a751657b9dddaba1e047ce4f878d16a7d549af25cba9949439a54487c3` e `9530bb84764148389028f3feb6a1c0ccc040fa0bd5615e43475cc089edea0089`.

### Contrato de Pat Rice no Arsenal

O núcleo preparou o salário semanal de £1.484 para £2.300 e o vencimento de 4 de junho de 2006 para 29 de junho de 2007. A prévia e a revisão mostraram as duas alterações. Desfazer cada campo preservou a edição do outro. A exportação mudou quatro bytes, nas posições 12, 13, 45 e 47 do contrato de Pat Rice em `contract.dat`.

O CM 3.9.68 mostrou £2.300 por semana e vencimento em 29 de junho de 2007 na tela de contrato. A carreira avançou de 14 de julho a 4 de agosto de 2001. A releitura da gravação do jogo confirmou os dois valores, o Arsenal e o cargo de auxiliar técnico. Os SHA-256 da origem, da exportação e da regravação foram `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e`, `627b639fb7df77c896b78ed6ec5ef18b962353f0c5ea575fe771d5efb2098529` e `9bf8c0238107824745591fd92702b0407f0c5ec1d21f2345319123dff16e4977`.

### Troca de treinadores entre Chelsea e Fulham

O Tauri abriu a carreira oficial de 14 de julho de 2001, encontrou o Fulham pelo sobrenome Tigana e mostrou a troca na revisão. O núcleo confirmou o desfazer pelo Fulham e a exportação do Tauri coincidiu com a cópia gerada pelo núcleo. Dos 96.093.762 bytes, 15 mudaram nas vagas de treinador em `club.dat` e nos vínculos e datas de início em `staff.dat`. A origem manteve o SHA-256 `0399e7f4fd5a69eac1ca86bcb16e0da526e7eed3436797876e00eb7227e41b0e`. O SHA-256 da exportação foi `68ed2e843a2b659f38762edb4e395a3ea0f611a8a5f192c3223e9d853375d0b0`.

O CM 3.9.68 abriu a exportação e regravou em 22 de agosto de 2001, após dois jogos de liga de cada clube. A releitura confirmou Jean Tigana no Chelsea e Claudio Ranieri no Fulham, com início em 14 de julho, datas de término, salários e cargos dos treinadores preservados e os auxiliares nos clubes de origem. O jogo preencheu duas vagas de olheiro em cada clube e trocou um preparador no Fulham durante a simulação. O SHA-256 da regravação foi `281ddc7a365a9593575b4c07d106f58033f8871e86750b336a25401ab9b07aad`.

### Troca de treinadores entre América-MG e Athletico

O Tauri encontrou o Athletico pelo sobrenome Hellmann, exibiu Odair Hellmann na prévia do América-MG e mostrou os dois clubes na revisão. A exportação foi idêntica à cópia testada diretamente no jogo, com SHA-256 `d35e9817a7d98281a5b8812b7c78f20130a8c7dbb6d5071cea583d72dcd9f55f`. A comparação com a origem encontrou diferenças somente nas duas vagas de treinador em `club.dat` e nos dois vínculos e datas de início em `staff.dat`. O teste direto do núcleo rejeitou o próprio clube e o Cruzeiro sob controle humano. Desfazer pelo Athletico removeu as duas alterações.

O Restructures abriu a cópia em 3 de janeiro de 2027 e exibiu Odair como treinador do América-MG. O jogo disputou partidas estaduais e nacionais e regravou em 30 de janeiro. A releitura confirmou Odair no América-MG e Moacir Júnior no Athletico, com data de início em 3 de janeiro, cargos e datas de término preservados e os dois auxiliares nos clubes de origem. O Athletico preencheu uma vaga de olheiro durante a simulação. Uma carreira local que preservou os treinadores originais também preencheu essa vaga, com outro candidato. O SHA-256 do save de origem permaneceu igual.

### Troca de treinadores entre PSG e Marseille

No Tauri, o carregamento da instalação do Restructures reconheceu 327 vínculos. A ficha do PSG passou a oferecer a troca em **Elenco e comissão**, a busca por `Genesio` encontrou o Marseille e a revisão mostrou os dois novos vínculos. O núcleo recusou a troca sem a configuração da instalação e a seleção do PSG B. Também impediu remover o vínculo do PSG por meio de outra configuração enquanto a troca estava preparada. Desfazer pelo Marseille retirou as duas alterações.

A exportação do Tauri foi idêntica à cópia aberta no Restructures 26/27 V1.1. A comparação isolou 11 bytes nos vínculos e nas datas de início de `club.dat` e `staff.dat`. A origem manteve o SHA-256 `d171d603cabe86a8a137407c4aa460dfdc50516d6978039435922beaf5bd3b1f` e a exportação teve SHA-256 `ea2c3df083dc4596f259286b9e46496e5b5427fed26d1e20976a5ba4fc514e44`.

A carreira avançou de 27 de junho a 28 de agosto de 2026. O PSG disputou um jogo de Ligue 1 e o Marseille disputou dois. O jogo regravou Bruno Génésio no PSG e Luis Enrique no Marseille, com os dois auxiliares nos clubes de origem e os cargos, datas de término e salários dos treinadores preservados. As duas equipes B continuaram vinculadas, com as vagas de treinador e auxiliar vazias. O SHA-256 da regravação foi `22c0cc865b780658ea2be7717c31fd9e65003b59d6a64f47f7cbd48f7606cc42`.

### Salário da comissão do América-MG

Na janela do Tauri, o salário semanal gravado de Diogo Giacomini passou de £2.430 para £3.200. A revisão identificou o auxiliar e permitiu desfazer a edição. A exportação teve SHA-256 `65245a57aa774c53825d2cf588b48e07e2a003b0ca474f47ccc2e85f72f22686`, idêntico ao da cópia usada na prova binária que restringiu a escrita ao campo de quatro bytes em `contract.dat`. O jogo abriu a exportação do Tauri, mostrou £8.000 por semana na interface, avançou de 3 a 5 de janeiro de 2027 e regravou em outro arquivo. A cópia de mesmo hash avançou até 23 de janeiro e também foi regravada. As duas releituras confirmaram o valor armazenado de £3.200 e o vencimento original em 27 de dezembro de 2032.

### Vencimento do contrato no América-MG

Na janela do Tauri, o vencimento de Diogo Giacomini mudou de 27 de dezembro de 2032 para 27 de dezembro de 2033. A revisão exibiu as duas datas e identificou o integrante. A exportação coincidiu integralmente com a do teste direto do núcleo, com SHA-256 `e422ef0c624593849c13b0dc26a16055d71485d7bbae44ee7cc7e16782c59057`. A comparação com a origem encontrou diferenças nos bytes 45, 47 e 49 do contrato de Diogo, todos no campo de vencimento. O SHA-256 da origem permaneceu igual.

O Restructures exibiu o novo vencimento na aba **Contrato**, avançou de 3 a 5 de janeiro de 2027 e regravou em outro arquivo. A releitura confirmou o término em 27 de dezembro de 2033, o código de prazo fixo, o salário semanal gravado de £2.430 e o vínculo com o América-MG. No teste direto, o núcleo rejeitou datas passadas, o dia atual, uma data inválida e um prazo acima do limite. Também rejeitou editar o integrante em outro clube e preservou o salário preparado ao desfazer somente a data.

### Troca de divisão antes da primeira rodada inglesa

Uma preparação experimental em cópia do save de 14 de julho de 2001 trocou Burnley e Bolton. O CM 3.9.68 mostrou Burnley entre os inscritos da Primeira Liga e apresentou o calendário da nova divisão. O aviso `index..cpp 5809` apareceu tanto no carregamento da cópia editada quanto no controle sem a troca, no mesmo ambiente. Ambos abriram após o aviso.

A carreira chegou a 22 de agosto de 2001 e foi gravada em outro arquivo. A releitura encontrou uma partida disputada pelo Burnley na Primeira Liga e duas pelo Bolton na 1ª Divisão Inglesa. Os blocos ativos das ligas e o cadastro dos clubes ainda coincidiam, com 20 e 24 inscritos. O Tauri abriu a regravação e confirmou os totais de 17 partidas disputadas na Primeira Liga e 24 na 1ª Divisão Inglesa.

Na gravação de 2 de julho de 2002, os clubes cadastrados coincidiam com a classificação, as estatísticas e os calendários de 2002/03. A Primeira Liga tinha 20 inscritos e 380 confrontos. A 1ª Divisão Inglesa tinha 24 inscritos e 552 confrontos. Os calendários anteriores preservaram 38 partidas do Burnley na Primeira Liga e 48 do Bolton na 1ª Divisão. O Burnley terminou em 20º e foi rebaixado. O Bolton terminou em 6º e permaneceu na 1ª Divisão.

A revisão do Tauri mostrou as duas mudanças de divisão. A exportação teve o mesmo SHA-256 do arquivo da prova de virada, `f82be9aef82385425fe68a18abf4a5465e87416817d2fee8727d3b45b1c7820f`. O jogo abriu o arquivo exportado, exibiu o Burnley na tabela inicial da Primeira Liga e regravou a carreira em 22 de agosto. Nessa gravação, o Burnley tinha disputado uma partida na Primeira Liga e o Bolton duas na 1ª Divisão. A origem manteve o SHA-256 `23e66c0303e100599bcf6745974d9c615b668cdd70fcd39e1c23a1910c85b836`.

### Troca inglesa em save gravado em português

A carreira oficial de 18 de julho de 2001 continha os blocos de liga nos dois idiomas. O Tauri mostrou o Burnley passando à Primeira Liga Inglesa e o Bolton à 1ª Divisão Inglesa. A cópia exportada alterou os dois vínculos em `club.dat`, os participantes nos calendários de 2001 e 2002 e as tabelas ativas em português. Os blocos ingleses permaneceram idênticos à origem.

O CM 3.9.68 abriu a cópia, avançou até 1 de setembro de 2001 e regravou a carreira. A releitura confirmou duas partidas do Burnley na Primeira Liga Inglesa e quatro do Bolton na 1ª Divisão Inglesa. As duas divisões mantiveram 380 e 552 confrontos, respectivamente. Os SHA-256 da origem, da exportação e da regravação foram `06e7d6f566b9dd34c1d7052d7d0a6ba08b60527cb37d92b66c1fa0245f9d0c6f`, `7b35f93e5fe19d132a99a738db11f86bbad39ae69a04856d6b7e7a932f305d6f` e `f7b1b42a0d45eb498a0ff3d81ffa86bb4454b5bcdaa08626e46126e172765b8e`.

### Troca entre segunda e terceira divisões inglesas

No Tauri, a ficha do Barnsley ofereceu clubes da divisão de cima e da divisão de baixo, com a divisão indicada ao lado de cada clube. A revisão registrou a troca com o AFC Bournemouth. A exportação coincidiu com a cópia gerada pelo núcleo e alterou os dois vínculos de `club.dat`, as duas tabelas de cada divisão e 92 referências em partidas. Cada calendário manteve 552 confrontos. O SHA-256 da cópia foi `65cec7c87b0e91c3777d0f14b4b0dd9b56ad6244711624917026268a65dbb30f`.

O CM 3.9.68 abriu a carreira de 14 de julho de 2001. Na regravação de 18 de agosto, o Bournemouth já tinha uma partida na Second Division e o Barnsley uma partida na Third Division. A lista de inscritos e os 552 confrontos de cada campeonato continuaram coerentes.

A regravação de 25 de junho de 2002 incluiu os calendários de 2002/03. As tabelas de classificação, as estatísticas e os calendários das quatro divisões inglesas reproduziram os inscritos de `club.dat`. O Bournemouth terminou em 24º na Second Division e caiu para a Third Division. O Barnsley terminou em 7º e permaneceu na Third Division. A Second Division e a Third Division tinham 552 confrontos cada na nova temporada. O SHA-256 da regravação foi `6382b29f4bd6fa6a5fecf1812e8a0aef08510e632b4cc944812906398a79f8f5`.

### Troca entre League Two e National League

Na carreira de 27 de junho de 2026, a ficha do Accrington Stanley mostrou candidatos da League One e da National League. A tentativa com o AFC Fylde foi recusada por conflito de datas com um jogo de outra competição. A revisão do Tauri mostrou as duas alterações da troca com o Aldershot Town. A cópia coincidiu com a exportação do núcleo e alterou cinco blocos, `club.dat`, `fixtures_2026.tmp`, `fixtures_2027.tmp` e as tabelas das duas ligas. A origem manteve o SHA-256 `d171d603cabe86a8a137407c4aa460dfdc50516d6978039435922beaf5bd3b1f`. O SHA-256 da exportação foi `b47037b97668331509b5585de4bf8703f9e1295ed5b9b72b5b1c99129dcc6508`.

O Restructures 26/27 V1.1 carregou a exportação do Tauri e regravou a carreira em 19 de agosto de 2026. O Accrington Stanley tinha disputado uma partida na National League e o Aldershot Town uma partida na League Two. Em cada divisão, os 24 inscritos coincidiam com as estatísticas, a classificação e as listas de adversários. O calendário manteve 552 confrontos por divisão. O SHA-256 da regravação foi `222b3e65b010d220aa4862b073b1885900acf8ff3e78c67487aad9de2f38b172`.

### Fase regular da Série C brasileira

Em três saves do Restructures 26/27 V1.1, a contagem direta dos confrontos confirmou 190 partidas distintas para os 20 inscritos. A ficha leu 0 partidas disputadas em 3 de janeiro de 2027, 10 em 6 de abril e 80 em 25 de maio. Na última amostra, o calendário registrava oito partidas do Amazonas e a tabela mostrava 20 pontos e a primeira posição. O Anápolis aparecia em 18º, com cinco pontos em oito partidas.

Na regravação de 25 de dezembro de 2027, a leitura confirmou 216 partidas distribuídas em 190 da fase regular, 24 dos dois grupos de acesso e duas da final. O seletor nativo do Tauri abriu o save no Windows. Em **Competições e histórico**, a ficha do Amazonas exibiu as três contagens e o 7º lugar na fase regular, com 32 pontos em 19 jogos.

### Troca entre as Séries B e C brasileiras

Na carreira de 3 de janeiro de 2027 do Restructures 26/27 V1.1, a revisão do Tauri mostrou o Amazonas na Série B e o Athletico Paranaense na Série C. Desfazer pelo núcleo removeu os dois lados. Na releitura da cópia, as duas divisões mantiveram 20 inscritos, com 380 jogos na Série B e 190 na Série C. A comparação integral confirmou a alteração de duas referências no cadastro, 21 em cada bloco de liga e 57 nos calendários. A exportação do Tauri coincidiu com a do núcleo, com SHA-256 `390779f13d4b707b63678c6f4a1bd925857f0bf6b4b1c7479f41dbbe8250a676`. O núcleo recusou a troca direta entre A e C e a tentativa de troca após o início da temporada.

O Restructures abriu a exportação e regravou a carreira em 5 de janeiro de 2027. A releitura independente confirmou o Amazonas na Série B e o Athletico Paranaense na Série C, com 20 inscritos e calendários de 380 e 190 confrontos, respectivamente. As estreias estavam marcadas para 20 de março e 4 de abril. O SHA-256 da regravação foi `df48dc81d99f4b20f92984d2b5b8b3c4b871e117452accb8da3168582ba6b621`.

Em 10 de abril, o Amazonas tinha disputado três partidas na Série B e somava cinco pontos. O Athletico havia empatado sua estreia na Série C por 3 a 3. Uma leitura independente identificou 30 resultados em 380 confrontos na Série B e 10 em 190 na Série C, com 20 inscritos em cada divisão. O editor mostrou os mesmos totais e bloqueou novas trocas nas duas divisões após a primeira rodada. O SHA-256 da regravação foi `f89445e3485d9150325b2489dc5015eb06c91d861f86ee66b22697276f740812`.

Em 7 de dezembro de 2027, o Amazonas terminou a Série B em 2º, com 73 pontos em 38 jogos regulares. O Athletico terminou a fase regular da Série C em 1º, com 51 pontos em 19 jogos. A releitura confirmou os 380 jogos da fase regular e os quatro dos playoffs de acesso da Série B, além dos 190 jogos regulares, 24 dos grupos de acesso e dois da final da Série C. O SHA-256 da regravação foi `b01da3f1302bfbc925a1b398d301a8982149dc6a1a11dc0fb039a5f311157315`.

No Windows, o seletor nativo do Tauri abriu a regravação de dezembro. A ficha do Amazonas exibiu a 2ª colocação, os 73 pontos em 38 jogos, os 380 jogos da fase regular e os quatro jogos dos playoffs de acesso.

Em 18 de janeiro de 2028, o jogo regravou o Amazonas na Série A e o Athletico na Série B. A releitura conferiu a divisão anterior de ambos, os calendários de 2027 com os resultados regulares e os calendários de 2028 com 20 inscritos em cada série e 380 e 190 partidas nas Séries B e C, respectivamente. O SHA-256 foi `75ce754207ef3536ef436d4b5a91519ce25f5e09fe66e0f91ff9954b09b48c95`.

O teste sintético confirmou que a troca aceita os dois calendários completos e recusa tanto um índice de rodada fora do intervalo na Série C quanto a substituição de um confronto regular por uma volta do mesmo par. A exportação da amostra real com as verificações adicionais produziu o mesmo SHA-256.

### Geração do Mineiro e do Paranaense

Na carreira do Restructures 26/27 V1.1 de 7 de dezembro de 2027, os 52 jogos do Mineiro e os 48 do Paranaense estavam concluídos. A cópia diagnóstica trocou somente as duas referências em `club.dat+96`, do Cruzeiro para o Paranaense (266) e do Athletico para o Mineiro (262). A comparação integral confirmou a preservação dos calendários, dos resultados e das divisões nacionais na cópia. Os SHA-256 da origem e da cópia foram `b01da3f1302bfbc925a1b398d301a8982149dc6a1a11dc0fb039a5f311157315` e `569235bcb2781eca6d2c9ba5bc1b6b12b106853726c3f4cece02386041057c98`.

O jogo avançou até 25 de janeiro de 2028 e regravou a carreira. As estatísticas e o calendário registraram 12 inscritos em cada estadual, com o Cruzeiro apenas no Paranaense e o Athletico apenas no Mineiro. O Cruzeiro já tinha disputado cinco partidas no estadual e o Athletico, quatro. A leitura dos jogos de 2028 para os dois clubes encontrou zero datas com mais de uma partida por clube. Os dois conservaram as mesmas divisões nacionais da carreira de controle de janeiro. Os 100 jogos estaduais de 2027 preservaram datas, mandos, adversários e os campos finais dos registros dos jogos. O SHA-256 da regravação foi `74f3761c44dd4f7fd1146dd7145f62d72b5b7b963db581280e53bd219f4100bd`.

O executável Tauri abriu a origem pelo seletor nativo do Windows e preparou a troca na aba **Competições e histórico** do Cruzeiro. A revisão exibiu os dois clubes com os estaduais de origem e destino. A exportação pelo Tauri e a exportação pelo núcleo Rust produziram o mesmo SHA-256 do arquivo aberto e validado no jogo. O núcleo reabriu a cópia, confirmou as duas referências trocadas, recusou a operação antes do encerramento dos estaduais e desfez os dois vínculos a partir da ação de desfazer de um dos clubes. A origem manteve seu SHA-256.

### Troca de divisão antes da primeira rodada brasileira

Na carreira de 3 de janeiro de 2027, o Restructures 26/27 V1.1 abriu a cópia de prova e exibiu o América-MG na Série A. A revisão do Tauri mostrou a troca de divisão dos dois clubes, e a cópia exportada teve o mesmo SHA-256 da cópia de prova, `9aa9978157d8bce54414fefc24badcb245dcf798ccbe87bc7c2b7563f5241722`. O jogo abriu a exportação do Tauri e a regravou em 5 de janeiro com as inscrições e os dois calendários conferidos.

Na gravação de 13 de abril de 2027, o América-MG tinha disputado nove jogos na Série A e o Athletico Paranaense dois na Série B. O cadastro, as tabelas e os 380 confrontos de cada divisão ainda coincidiam. Os 103 resultados da Série A e os 38 da Série B preenchiam as entradas de confrontos diretos correspondentes. O Tauri abriu a gravação e confirmou o total da Série A e a indisponibilidade da troca após a primeira rodada. A origem manteve o SHA-256 `85e1d892c533c851add6954663ef08672e63dd73e9526d3c00f349b8a0f66678`.

Na gravação de 16 de janeiro de 2028, o Athletico aparecia na Série A após terminar em primeiro na Série B. O América-MG aparecia na Série B após o 20º lugar na Série A. Cada divisão tinha 20 clubes e 380 confrontos na nova temporada. As tabelas de confrontos diretos foram reiniciadas para os novos participantes, e os calendários de 2027 preservaram os 38 jogos de cada clube na divisão em que disputou o campeonato.

### Trocas nas divisões regionais inglesas

Em 27 de junho de 2026, o núcleo preparou a troca do AFC Telford United com o Gateshead entre a National League North e a National League. A primeira exportação foi reaberta para trocar o Torquay United com o Worthing entre a National League South e a National League. A revisão registrou os dois destinos de cada troca e o desfazer removeu os dois lados em conjunto.

A comparação integral da segunda cópia com a origem confirmou 288 referências de quatro bytes alteradas no cadastro dos clubes, nas três tabelas de liga e nos calendários de 2026 e 2027. Cada divisão tinha 24 clubes e 552 partidas, com os mesmos inscritos em estatísticas, classificação e confrontos diretos. O SHA-256 da origem permaneceu `ea2c3df083dc4596f259286b9e46496e5b5427fed26d1e20976a5ba4fc514e44`, e o da exportação conjunta foi `a9dc64e18d91a98dfc6791fdd431ad54fe62c5d15397acfaf7121cdcde1927a8`.

O Restructures 26/27 V1.1 abriu a cópia, avançou até 16 de agosto de 2026 e regravou a carreira. Telford e Torquay disputaram duas partidas cada na National League, Gateshead disputou duas na National League North e Worthing disputou duas na National League South. As tabelas e o calendário de cada divisão mantiveram os 24 inscritos. O SHA-256 da regravação foi `d841f4b7935b71f6bd6a46bd8cd4a4708059c57c89ffbceba710e34c2a064b31`.

Após aplicar à lista de candidatos a verificação de tabelas iniciais, o núcleo exportou novamente as duas trocas. O SHA-256 da nova cópia coincidiu com o da exportação conjunta já aberta no jogo. No Tauri, a ficha do Gateshead também preparou a troca com o Telford e desfez os dois lados pela revisão.

O jogo regravou a carreira em 22 de julho de 2027. O Telford terminou em 24º na National League e voltou à North. O Torquay terminou em 12º e permaneceu na National League. Gateshead e Worthing ficaram em 8º na North e 6º na South e permaneceram nas divisões regionais. O calendário arquivado manteve os resultados dos 46 confrontos da fase regular de cada clube. Em 2027/28, o cadastro, a classificação, as estatísticas e os confrontos diretos coincidiram para os 24 inscritos de cada divisão. O jogo gerou 552 partidas de ida e volta por divisão. O SHA-256 da regravação foi `dfcf9a56f35a05d16816928b0f80134455664d5d5dcffc64e1598aa6075c059072`.

### Filtro de calendário das trocas

Na carreira de 27 de junho de 2026, a ficha do Gateshead ofereceu 72 candidatos à troca. Em uma cópia de teste, um jogo adicional do Gateshead foi colocado na data em que ele herdaria uma partida do Telford. O Tauri abriu a cópia e exibiu 24 clubes compatíveis, incluindo o Accrington Stanley. O Telford foi retirado da lista e o núcleo aceitou preparar e desfazer cada uma das 24 opções exibidas. Na origem sem o conflito, a exportação das duas trocas regionais continuou produzindo o mesmo SHA-256 da exportação que havia sido aberta no jogo.

### Calendários das divisões chilenas

Na carreira do Restructures 26/27 V1.1 de 3 de janeiro de 2027, as duas divisões tinham 16 inscritos e 0 de 240 partidas disputadas. A leitura confirmou os mesmos inscritos em `club.dat`, nas estatísticas e na classificação. O Audax Italiano herdaria do Deportes Antofagasta a partida contra o Rangers de Talca em 1º de maio, data em que o Audax já tinha jogo da Taça da Liga contra o Cobresal.

O Tauri preparou a troca entre Audax e Antofagasta a partir desse save. A revisão mostrou os dois clubes, o Rangers de Talca e a mudança de 1º para 2 de maio. As exportações pelo Tauri e pelo núcleo Rust, nos dois sentidos da troca, tiveram SHA-256 `35a32a15402859145ccbe6ca55d244266f9bdc4b36a834f48514a96e8d924720`. O comparador isolou as duas referências de divisão, quatro referências nas tabelas, 60 referências a participantes nos jogos de liga e uma única data. Os jogos da Taça da Liga e o SHA-256 `85e1d892c533c851add6954663ef08672e63dd73e9526d3c00f349b8a0f66678` da origem permaneceram iguais. Desfazer a troca por qualquer um dos clubes remove a alteração de data junto com as inscrições preparadas.

O jogo abriu uma cópia idêntica à exportada pelo Tauri, avançou até 8 de maio de 2027 e regravou a carreira. O calendário registrou o jogo do Audax contra o Cobresal na Taça da Liga em 1º de maio e contra o Rangers de Talca na Liga de Ascenso em 2 de maio, ambos com resultado gravado. O Audax disputou 13 jogos na segunda divisão e o Antofagasta disputou 12 na primeira. A releitura encontrou zero datas com dois jogos disputados para qualquer um dos dois clubes, confirmou 16 inscritos em cada divisão e recusou preparar outra troca após o início das rodadas. A regravação teve SHA-256 `08371dc418c9c0b49df96d8acedfc06a73eccff1e721cd82e133eb6a9351897f`.

Na mesma carreira, a regravação de 9 de janeiro de 2028 preservou os 240 resultados da primeira divisão e os 252 jogos concluídos da segunda, incluindo os playoffs. O Antofagasta terminou os 30 jogos da primeira divisão em 16º e foi rebaixado com o Huachipato. O Audax completou 30 jogos na Liga de Ascenso e permaneceu na divisão após terminar em 14º. San Luis de Quillota e Deportes Temuco subiram. Deportes Recoleta saiu da segunda divisão, e Deportes Valdivia entrou. O cadastro, as estatísticas, as classificações e os calendários de 2028 concordaram em 16 inscritos e 240 jogos por divisão. O SHA-256 da regravação foi `3e598f546c1848fb45b98309ecea50c1af52b9d6e10d317f8fce4a01e0b39e3f`.

Em uma carreira de controle de 18 de janeiro de 2028, o Tauri listou cinco parceiros de troca para o Deportes La Serena. A revisão da troca com o Audax mostrou a mudança do jogo contra o Atlético Colina de 29 para 30 de abril. O núcleo recusou trocas que substituiriam uma linha preenchida, como as do Colo Colo e do Deportes Antofagasta. A comparação integral preservou as 20 linhas de estatísticas preenchidas dos outros clubes e isolou a escrita às referências de divisão, às referências de inscrição nas tabelas e nos jogos de liga e à data remarcada. As exportações pelo Tauri e pelo núcleo foram idênticas ao arquivo aberto no jogo, com SHA-256 `788757453fad2a0e70942dfb12cd39cfe20e9cc82d9533362182f141f069265b`. O SHA-256 da origem permaneceu `75ce754207ef3536ef436d4b5a91519ce25f5e09fe66e0f91ff9954b09b48c95`.

O Restructures avançou até 2 de maio de 2028 e regravou as partidas de La Serena contra o Deportes Concepción pela Taça da Liga em 29 de abril e contra o Atlético Colina pela Liga de Ascenso em 30 de abril. La Serena completou 14 jogos na segunda divisão, e o Audax completou 12 na primeira, sem sobreposição de datas para nenhum dos dois. A releitura confirmou 16 inscritos e 240 confrontos em cada divisão. As 20 linhas de estatísticas que a exportação havia preservado continuaram vinculadas aos clubes de origem. Durante o avanço, o jogo passou de 2027 para 2028 nos quatro campos de data inspecionados em cada linha. A carreira de controle sem troca chilena já tinha atualizado 75 desses 80 campos até 28 de março. O SHA-256 da regravação foi `31a6dfb9466c12f5fcdc941edd1d69459d946765455a41884e14f902c0177b50`.

### Calendário dos grupos na Argentina

No Restructures 26/27 V1.1, a ficha do Boca Juniors consultou os dois grupos de 15 clubes da Primera División. Em 3 de janeiro de 2027, as duas fases do grupo estavam em `0 de 105`. Em 1º de abril, a primeira fase chegou a `70 de 105` e a segunda continuou em `0 de 105`. Na mesma data, a ficha do Acassuso consultou os dois grupos de 18 clubes da Primera Nacional e mostrou `72 de 306` partidas no grupo do clube. Uma contagem independente dos confrontos em `fixtures_2027.tmp` confirmou os totais. O Tauri no Windows abriu o save de abril pelo seletor nativo e exibiu os mesmos valores nas fichas dos dois clubes.

Numa gravação de 1º de abril de 2027, o Tauri exibiu o Boca Juniors em 5º no grupo da primeira fase, com 17 pontos, 10 jogos, 14 gols marcados e 11 sofridos. A releitura do Acassuso confirmou o 10º lugar com 10 pontos, oito jogos, 12 gols marcados e 15 sofridos. Em outra gravação da mesma data, o Acassuso estava em 3º com 17 pontos. Nas duas gravações, a contagem independente dos placares confirmou os jogos, resultados e gols de todos os clubes nas seis tabelas de grupo.

O teste sintético confirmou o isolamento entre grupos e a passagem da campanha para a segunda fase quando o grupo tem uma partida nessa fase. Quando o placar divergiu da tabela, a campanha ficou indisponível e o calendário continuou visível.

### Cópia experimental da troca argentina

Em 3 de janeiro de 2027, a amostra do Restructures 26/27 V1.1 tinha 28 jogos de liga futuros para o Boca Juniors e 34 para o Acassuso. As duas entradas em `club_dates.tmp` coincidiam. A prova local em Rust trocou os clubes nessas vagas e nos confrontos, sem alterar datas ou mandos. A releitura reconheceu o Boca Juniors na Primera Nacional e o Acassuso na Primera División. Uma conferência independente validou os inscritos e as listas de adversários nas sete tabelas da cópia.

A comparação integral encontrou alterações nos 144 campos previstos. Foram dois em `club.dat`, 61 em `Primera División Argentina_63.tmp`, 19 em `Primera Nacional Argentina_64.tmp` e 62 em `fixtures_2027.tmp`. O SHA-256 da origem permaneceu `501dd5e576974fb350cf73dfb019c614e0445d4be2023891d5f40894d8dbd155`. A cópia local `00-arg-swap-probe.sav` tem SHA-256 `fe6f839a58538f888dfda8c88084f1ecea1af50eae68f19047425adee5b0ee83`.

O núcleo exportou a troca com o mesmo SHA-256 da cópia experimental e recusou a preparação na carreira de abril. No Tauri para Windows, a prévia mostrou o Boca Juniors na Primera Nacional, com o calendário do grupo de destino. A revisão mostrou as duas mudanças e desfazer pela linha do Acassuso retirou também a do Boca Juniors.

O núcleo atual reproduziu a exportação byte a byte. O Restructures 26/27 V1.1 abriu `00-arg-swap-editor.sav` em 3 de janeiro de 2027 e regravou a carreira em 28 de fevereiro como `00-arg-swap-editor-feb.sav`, com SHA-256 `a928c94a3c06f4402628a563287716d49b419b35236304f77c99769610897df6`. A origem e a exportação conservaram seus hashes.

O Boca Juniors ficou em terceiro no grupo 1 da Primera Nacional, com dez pontos em quatro partidas (três vitórias e um empate). O Acassuso ficou em 13º no grupo 2 da primeira fase da Primera División, com quatro pontos em sete partidas (uma vitória, um empate e cinco derrotas). A conferência independente validou os inscritos e os 1.032 confrontos nas seis tabelas de grupo, com 95 resultados na primeira fase da Primera División e 70 na Primera Nacional. Os jogos, resultados e gols das classificações conferiram no total, em casa e fora. O núcleo exibiu as mesmas campanhas ao reler o save e só ofereceu a troca na amostra de pré-temporada.

#### Virada da temporada argentina

O Restructures retomou a gravação de fevereiro e gravou `00-arg-swap-editor-feb-d.sav` em 26 de dezembro de 2027. O Boca terminou em primeiro no grupo 1 da Primera Nacional, com 91 pontos. O Acassuso terminou em 29º na classificação acumulada da Primera División. Os 1.032 jogos de grupo e os 52 jogos das fases eliminatórias ou finais tinham placar. O SHA-256 da gravação foi `0b43b568e91b3620cf2dc168e3040f9f596bc874f3e93190ce54a7aaa1f7e17f`.

Em 9 de janeiro de 2028, o jogo gravou `00-arg-swap-editor-feb-d-j.sav` com SHA-256 `01168be9b31f4640c91473f1239a8961097d169bddc442d46707d9e58a8b1db3`. O Boca subiu para a Primera División e o Acassuso desceu para a Primera Nacional. Os campos de divisão e colocação anteriores em `club.dat` passaram a indicar o 1º lugar do Boca na Primera Nacional e o 29º do Acassuso na Primera División, conforme as tabelas de dezembro.

A conferência independente encontrou as mesmas datas, mandos e placares para as 1.084 partidas de 2027. Para 2028, os dois blocos de liga passaram a registrar o novo ano. Os calendários continham 420 jogos pendentes para 30 clubes da Primera División e 612 jogos pendentes para 36 clubes da Primera Nacional. Os inscritos dos seis grupos conferiram com as tabelas e com `club.dat`. O núcleo releu as duas divisões e os campos de temporada anterior. A origem, a exportação e a gravação de fevereiro conservaram seus hashes.

### Primeira divisão uruguaia

Na Liga AUF Uruguaia do Restructures 26/27 V1.1, o Montevideo City Torque terminou a primeira fase em 4º com 25 pontos em 15 jogos. No save de 21 de agosto de 2027, aberto no Tauri para Windows, a ficha mostrou `120 de 120` partidas na primeira fase e `16 de 120` na segunda. O clube aparecia em 9º na segunda fase, com dois pontos, um empate em casa e outro fora. Em 25 de dezembro, a leitura mostrou as duas fases completas e o clube em 9º na segunda, com 21 pontos em 15 jogos.

A contagem independente reproduziu os acumulados total, em casa e fora dos 16 clubes nas tabelas das duas fases em maio, agosto e dezembro. Quatro registros conservavam a data anterior de um jogo da primeira fase. A consulta contabilizou apenas os 120 confrontos distintos. Em um save do CM 3.9.68 oficial, a contagem independente também encontrou duas datas antigas na divisão do Cardiff City e confirmou os `345 de 552` confrontos disputados exibidos pelo núcleo.

### Segunda divisão uruguaia

No Restructures 26/27 V1.1, a ficha do CA Fénix mostrou `12 de 21` partidas no grupo inicial em 1º de abril de 2027, com o clube em 4º e quatro pontos. Em 21 de agosto, o grupo estava completo, e a fase de liga tinha `113 de 182` partidas. O Fénix aparecia em 11º na tabela acumulada, com 26 pontos e 22 jogos. Em 25 de dezembro, a fase de liga estava completa e o clube terminou em 9º, com 44 pontos e 32 jogos.

A contagem independente confirmou os jogos, resultados e gols das duas fases nos registros acumulados de todos os clubes em maio, agosto e dezembro. O Tauri no Windows abriu o save de agosto pelo seletor nativo e exibiu os mesmos números na ficha do Fénix. Um teste sintético confirmou que a final do grupo fica fora da soma. A consulta permanece disponível após os playoffs de acesso.

### Cópias experimentais da troca uruguaia

No save de 3 de janeiro de 2027 do Restructures 26/27 V1.1, as 464 partidas das duas divisões estavam pendentes. Foram preparadas duas cópias independentes, trocando o Montevideo City Torque primeiro com o CA Fénix, que já constava da tabela de estatísticas da Segunda División, e em outra cópia com o Plaza Colonia, que constava apenas nas tabelas da competição e no calendário. As trocas conservaram os horários, os mandos e os jogos de outras competições.

A primeira cópia alterou 135 referências, incluindo 62 mandantes ou visitantes do calendário. A segunda alterou 134 referências. Em ambas, a comparação limitou a escrita a `club.dat`, `fixtures_2027.tmp` e aos dois blocos de liga. A releitura independente conferiu as estatísticas iniciais, as seis classificações, todas as listas de adversários e os pares das 464 partidas pendentes. A origem conservou o SHA-256 `506efff79e87d077526d0a068863e0b8b5f87c4f63f9d0bccebff757fe30579f`. As cópias tiveram SHA-256 `e11c6726df4b1449aa57995ab7c3601735e178c45c0174a11280421fc5e8868e` e `7629f50fe61fdd1a6d76cad7bd7a703410da12dfd37656e48bfa74d74c7aaa1e`, respectivamente.

O núcleo Rust preparou as trocas a partir da ficha, registrou os dois clubes para revisão e exportou os mesmos bytes das duas cópias experimentais. A reabertura no editor confirmou as novas divisões e os calendários correspondentes. A preparação foi recusada em uma amostra com partidas da primeira fase já disputadas.

No Tauri para Windows, o seletor nativo abriu a origem e a ficha mostrou a prévia do Torque na Segunda División, com `0 de 21` partidas no grupo e `0 de 182` na fase de liga. A revisão listou as duas mudanças, sem mudanças de data. A exportação teve o mesmo SHA-256 da primeira prova independente, e a conferência dos 464 confrontos passou. O editor reabriu o arquivo exportado pelo seletor nativo e mostrou o Fénix na Liga AUF, com 16 inscritos e `0 de 120` partidas em cada fase. A partir da cópia, a troca inversa mostrou os dois clubes na revisão. Desfazer pela linha do Torque removeu as duas alterações pendentes.

O Restructures 26/27 V1.1 abriu a exportação do Tauri em 3 de janeiro de 2027 e gravou uma nova cópia em 17 de março. O Fénix tinha sete partidas na primeira divisão, e o Torque venceu por 1 a 0 na estreia na segunda. A releitura cruzou os inscritos e as classificações com os 464 pares de mandante e visitante dos calendários, com 57 resultados na primeira divisão e 12 na segunda. A regravação teve SHA-256 `dc247ce5355c5a96512bc71fa7a9fe67cb9d9620f06d33efe6e368b14e3f81c5`. A origem e a exportação conservaram os hashes.

Em 26 de dezembro, o jogo regravou os 464 confrontos inicialmente previstos com resultado. O Fénix disputou 30 partidas nas duas fases da Liga AUF, e o Torque disputou 32 no grupo inicial e na fase de liga da Segunda División. O SHA-256 da regravação foi `f08b9045ef43c6cacbe72b333302c26eb441f8dc13715254a0b1cb8002f3bee4`. A regravação de 16 de janeiro de 2028 preservou os resultados arquivados e gerou outros 464 confrontos. As cinco tabelas de fase de 2028 coincidiram com os inscritos e os calendários. O cadastro registrou o Fénix em 13º na Liga AUF e o Torque em 6º na Segunda División na temporada anterior. Os dois permaneceram nas respectivas divisões em 2028. O SHA-256 da regravação foi `656c8f55c0dc0c9b4b2119db21b6d8ee1b73ff284b76309a0e18124341ff82c8`.

O Restructures abriu a cópia Torque–Plaza Colonia em 3 de janeiro de 2027 e gravou `00-uruplaza-mar.sav` em 14 de março. O Plaza Colonia tinha sete jogos e quatro pontos na Liga AUF, incluindo um empate por 3 a 3 na estreia, fora de casa, contra o Deportivo Maldonado. Na Segunda División, o Torque empatou por 2 a 2 fora contra o Huracán e venceu o Paysandú por 2 a 0 em casa, chegando a quatro pontos no grupo inicial. A tabela de estatísticas da Segunda División passou de sete para 14 linhas e incluiu o Torque. A releitura independente conferiu inscrições, classificações e os 464 confrontos, com 56 resultados na primeira divisão e 12 na segunda. A origem e a cópia de entrada conservaram seus hashes. A nova gravação teve SHA-256 `68c11cf4f009d28400475d26ef1991aaff2f4bd67c2ecbe59c1e1bc2e51c8f3e`.

Na pré-temporada de 2028 de outra carreira, a ficha do Torque no Tauri mostrou seis candidatos com estatísticas zeradas. O núcleo recusou uma troca direta com o Fénix, cuja linha continha dados de 2027. As exportações do Tauri e do núcleo para Torque–Cerro coincidiram com a cópia independente e preservaram as 18 linhas de estatísticas herdadas. As saídas tiveram SHA-256 `73282ef7c560f1fac2534c7963d6c932176227d40ec42ca91adfd0e0c71b2a5c`, e a origem manteve o SHA-256 `d7790cf64c291abad5521820d0ad94dce4cb79f81b72e857b3514989a47fad61`.

O Restructures 26/27 V1.1 abriu a cópia exportada pelo Tauri em 8 de janeiro de 2028 e gravou `00-urutc28-tauri-mar.sav` em 23 de março. O Cerro estava em 16º na Liga AUF, com dois pontos em oito partidas. O Torque estava em quinto no grupo inicial da Segunda División, com um ponto em dois jogos. Perdeu por 3 a 0 fora contra o Nacional de Montevideo em 5 de março e empatou por 3 a 3 em casa contra o Rentistas em 19 de março. A releitura independente conferiu os inscritos, os 464 confrontos e as campanhas dos dois clubes. Encontrou 63 resultados na primeira divisão e 18 nos grupos da segunda. A origem e a cópia exportada conservaram seus hashes. A regravação teve SHA-256 `efffb4aecc42dde85b67206f87f7fd9fc761d3af33798a1cf7c90c5d7215a9ca`.

### Campanha em casa e fora

No Tauri para Windows, a regravação do Restructures de 29 de novembro de 2026 mostrou o PSG com 26 pontos em 13 partidas da Ligue 1. Em casa, foram cinco vitórias e um empate, com 18 gols marcados e nenhum sofrido. Fora, foram duas vitórias, quatro empates e uma derrota, com 10 gols marcados e seis sofridos. A leitura independente da tabela confirmou cada contador, e o calendário confirmou seis partidas com mando e sete como visitante. O SHA-256 da amostra permaneceu `4f949f9d0320f2f2a5c8097e14a9562897b02d414ce0b7163b39c81af696488a`.

No CM 3.9.68 oficial, o núcleo leu os recortes do Arsenal em 3 de outubro de 2001. A tabela ativa e o calendário confirmaram quatro partidas de cada lado. Em casa, foram três vitórias e um empate, com seis gols marcados e dois sofridos. Fora, foram duas vitórias, um empate e uma derrota, com seis gols marcados e seis sofridos. O save trazia uma tabela antiga com nome em inglês e outra em português. O editor usou a tabela com o nome cadastrado na competição, **Primeira Liga Inglesa**. O SHA-256 da amostra foi `610a31fbca67102e281570691058261b0d1d8ea12c0047fabde5005f09896397`.

### Troca entre Ligue 1 e Ligue 2

No Tauri, a ficha do Lens abriu a carreira de 27 de junho de 2026 e mostrou zero de 306 partidas disputadas na Ligue 1. A revisão mostrou o Lens passando à Ligue 2 e o Annecy à Ligue 1. O núcleo confirmou o desfazer conjunto. A exportação do Tauri foi idêntica à cópia aberta no jogo. A comparação integral limitou a escrita a `club.dat`, aos dois blocos de liga e aos calendários de 2026 e 2027.

O Restructures 26/27 V1.1 avançou de 27 de junho a 29 de novembro de 2026 e regravou a carreira. O Annecy disputou 12 partidas na Ligue 1 e o Lens disputou 14 na Ligue 2. A releitura confirmou os 18 inscritos de cada liga por cadastro, classificação e confrontos diretos. Cada divisão manteve 306 confrontos, com 115 resultados na Ligue 1 e 125 na Ligue 2. A ação de troca ficou indisponível após o início dos campeonatos.

Os SHA-256 da origem, da exportação e da regravação foram `d171d603cabe86a8a137407c4aa460dfdc50516d6978039435922beaf5bd3b1f`, `7f2b156224bb60f572a9495e395dd42d66389e8bec7e5665026f011fd68b7004` e `4f949f9d0320f2f2a5c8097e14a9562897b02d414ce0b7163b39c81af696488a`.

Na gravação de 15 de julho de 2027, o Lens voltou à Ligue 1 como campeão da Ligue 2 e o Annecy retornou à Ligue 2 após terminar em 18º na Ligue 1. O jogo preservou os 34 resultados de cada clube na fase regular de 2026/27 e gerou 306 partidas em cada liga para 2027/28. A releitura verificou os 18 inscritos e as novas tabelas de classificação, estatísticas e confrontos diretos. O SHA-256 da gravação após a virada foi `67300df63514839cf89407a105266834df059494214de56205e7183ba77e6d8c`.

### Trocas na Ligue 3 e em Portugal

No Tauri, a revisão mostrou o Annecy passando à Ligue 3 e o Cannes à Ligue 2. A primeira exportação foi reaberta para preparar a troca entre Arouca e Vizela nas duas primeiras divisões de Portugal. O SHA-256 das duas exportações coincidiu com o das cópias geradas separadamente pelo núcleo. A comparação com a origem limitou as alterações a `club.dat`, às quatro tabelas de liga envolvidas e aos dois blocos anuais de calendário.

O Restructures 26/27 V1.1 abriu a cópia conjunta, avançou de 27 de junho a 6 de setembro de 2026 e regravou a carreira. A releitura encontrou cinco jogos do Annecy na Ligue 3, quatro do Cannes na Ligue 2, cinco do Arouca na Liga Portugal 2 e quatro do Vizela na Liga Portugal 1. Em cada divisão, o cadastro, a classificação, as estatísticas e os confrontos diretos tinham os mesmos 18 clubes. Os SHA-256 da cópia conjunta e da regravação foram `008d2a1a1df54089c5771eafd08d0cf9de61d37db22c836a2fd6b6ca5554dbb4` e `d35d24f868aef517c26f3cf44e46d2b56dd7c889d68eecae9ebbb4e789118c4d`.

Na regravação de 26 de julho de 2027, o Annecy subiu para a Ligue 2 após terminar em 4º na Ligue 3. Cannes e Vizela terminaram em 18º e retornaram às divisões de origem. O Arouca terminou em 3º e permaneceu na Liga Portugal 2. As quatro divisões arquivaram os 34 resultados de cada clube e preservaram os 164 placares já registrados na gravação de setembro. Para 2027/28, cada divisão voltou a ter 306 partidas e os mesmos 18 clubes no cadastro, na classificação, nas estatísticas e nos confrontos diretos. O SHA-256 da regravação após a virada foi `b283ccf21f923906dab3cbec24029d12bdb6676c8cf16525aff27a0021618ab3`.

### Troca entre Liga Portugal 2 e Liga 3

No Restructures 26/27 V1.1, a carreira de 27 de junho de 2026 permitiu trocar FC Vizela e CF Os Belenenses. A prévia e a releitura mostraram o Vizela na Liga 3, com 90 jogos no calendário do grupo, e o Belenenses na Liga Portugal 2, com 306 jogos na divisão. O Vizela assumiu os 18 confrontos do grupo que pertenciam ao Belenenses. O Belenenses assumiu os 34 confrontos do Vizela. Na carreira de 12 de setembro, a ficha do Belenenses mostrava 20 de 90 partidas disputadas no grupo e já não oferecia a troca.

O Tauri abriu o save de pré-temporada pelo seletor do Windows, exibiu os dois destinos na revisão e produziu uma cópia idêntica à do núcleo. A comparação independente isolou 84 campos de quatro bytes. Foram dois em `club.dat`, 19 em `Liga Portugal 2_47.tmp`, 11 em `Liga 3_106.tmp`, 30 em `fixtures_2026.tmp` e 22 em `fixtures_2027.tmp`. A origem manteve o SHA-256 `d981b69393bef380b4fd044b5349f0d924867ea43cdba00ef1f193ca39fdc82e`. O SHA-256 das duas cópias foi `d7b4e3244744d343e2498b76a52be7e0ee52ed4b8646b590b640cfe29396486e`. A prova argentina manteve o mesmo hash após o reaproveitamento da leitura de grupos. O avanço e a virada no CM continuam pendentes.

### Trocas nas três primeiras divisões alemãs

Na carreira de 27 de junho de 2026, a ficha do Tauri permitiu trocar o SV 07 Elversberg pelo 1.FC Heidenheim 1846 entre Bundesliga e 2. Bundesliga. A primeira exportação foi reaberta no Tauri para trocar o VfL Osnabrück pelo Alemannia Aachen entre 2. Bundesliga e 3. Liga. A revisão mostrou o destino de cada clube. O núcleo Rust confirmou o desfazer conjunto das duas mudanças de cada troca e produziu cópias idênticas às duas exportações da interface.

A comparação integral da segunda exportação com a origem identificou 222 campos de quatro bytes alterados em `club.dat`, nos três blocos de liga e nos calendários de 2026 e 2027. A releitura confirmou os mesmos inscritos no cadastro, na classificação, nas estatísticas e nos confrontos diretos. As duas primeiras divisões tinham 306 partidas cada e a terceira tinha 380, todas por disputar. O SHA-256 da origem foi `c5b0551943f64aac53a839d4b9f615ac84bf49b8e83c4cbcc1fa12e47cf955f5` e o da exportação conjunta foi `4a147141b5b8380c237b31a1c6dac54776c594d6de8e5758447fa7a5eb233589`.

O Restructures abriu a exportação, avançou até 8 de setembro de 2026 e regravou a carreira. O Heidenheim disputou dois jogos na Bundesliga, Elversberg e Aachen disputaram quatro cada na 2. Bundesliga e Osnabrück disputou quatro na 3. Liga. A releitura confirmou os inscritos, os confrontos diretos de cada clube e o calendário completo de cada divisão. A troca ficou indisponível após a rodada inicial. O SHA-256 da origem permaneceu igual e o da regravação foi `63ba80ff2c87672aacc7eea1d86f7ab1df37986070d8c999f2cd4a271fbf292d`.

Em 17 de setembro de 2027, o jogo regravou os calendários de 2027/28 com 306, 306 e 380 partidas. A releitura confirmou os inscritos no cadastro, na classificação, nas estatísticas e nos confrontos diretos das três divisões. Em 2026/27, Heidenheim, Elversberg e Aachen completaram 34 partidas da fase regular, e Osnabrück, 38. O Heidenheim terminou em 16º e caiu após o playoff com o Holstein Kiel, que subiu. O Aachen terminou em 16º e permaneceu na 2. Bundesliga após o playoff com o Preußen Münster. O Elversberg ficou em 9º na 2. Bundesliga e o Osnabrück em 7º na 3. Liga, ambos na mesma divisão em 2027/28. O jogo também registrou os acessos de Fortuna Düsseldorf e MSV Duisburg à 2. Bundesliga e os descensos de Magdeburg e Nürnberg à 3. Liga. O SHA-256 da regravação foi `072d8492bd2073a0b4ca806007d7be14ec6a02ac512418b5f8840caa21c47933`.

### Bilheteria e totais de transferências do Cruzeiro

No Tauri do Windows, a revisão mostrou seis mudanças nos valores gravados. A bilheteria passou para 800.000 no geral e 760.000 na temporada. Os gastos em transferências passaram para 8.000.000 no geral e 7.000.000 na temporada. As receitas de transferências passaram para 12.000.000 no geral e 11.000.000 na temporada. A comparação binária confirmou que só esses seis campos mudaram.

Em **Historial → Registos → Recente**, o Restructures 26/27 V1.1 exibiu £2.000.000 de bilheteria contra o Aymorés, £20.000.000 de gastos em transferências e £30.000.000 de receitas em transferências em 2027. A carreira avançou de 10 a 13 de março de 2027. A gravação preservou os seis valores nos dois períodos e os anos associados aos totais.

### Recordes de idade do Cruzeiro

No Tauri do Windows, a revisão registrou Lorran no lugar de Zé Lucas e Fagner no lugar de Cássio nos dois períodos. A comparação binária confirmou que a cópia exportada mudou somente as identidades e as cópias das datas de nascimento.

Em **Historial → Registos → Recente**, o Restructures 26/27 V1.1 exibiu Lorran, 20 anos, contra o Aymorés em 10 de janeiro de 2027, e Fagner, 37 anos, contra o Internacional em 11 de fevereiro. A carreira avançou de 10 a 13 de março de 2027. A gravação preservou Lorran e, nos dois períodos, registrou Cássio aos 39 anos a partir de uma nova partida em 10 de março.

### Maior compra e maior venda do Cruzeiro

No Tauri do Windows, a maior compra passou de 1.603.480 para 2.400.000 no save. Matheus Henrique e São Paulo substituíram Lorran e Sharjah, com a data de 8 de fevereiro de 2027. O valor da venda de Wanderson passou de 6.000.000 para 9.000.000. A comparação confirmou que a exportação alterou apenas os dez campos preparados nos dois períodos.

Em **Historial → Registos → Recente**, o Restructures 26/27 V1.1 exibiu a compra de Matheus Henrique do São Paulo por £6.000.000 em 8 de fevereiro e a venda de Wanderson ao Flamengo por £22.500.000. A carreira avançou de 10 a 13 de março de 2027. O save gravado pelo jogo preservou os dez campos editados.

### Melhor nota média do Flamengo

No Tauri do Windows, o recorde geral do Flamengo mostrou nota 8 em uma partida para Agustín Rossi. A revisão registrou nota 9,25 em 12 partidas para Erick Pulgar. A comparação binária confirmou que apenas a nota, as partidas e a identidade selecionada mudaram.

Em **Historial → Registos → Recente**, o Restructures 26/27 V1.1 exibiu 9,25 para Erick Pulgar em 12 partidas, na temporada de 2026. A carreira avançou de 10 a 13 de março de 2027, incluindo uma partida do Flamengo. A releitura do arquivo gravado pelo jogo confirmou a nota, as partidas, o titular e a temporada. A amostra usada tinha o campo da temporada vazio.

### Gols em uma partida e disciplina no Cruzeiro

No Tauri do Windows, os recordes de gols em uma partida dos dois períodos mostraram dois gols de Kaio Prova contra o Betim em 31 de janeiro de 2027. O editor preparou três gols para Matheus Henrique nos dois períodos. Na pior disciplina, Fabrício Bruno passou a titular com cinco amarelos nos dois períodos e dois vermelhos no geral. Desfazer a mudança dos vermelhos da temporada manteve um vermelho nesse período. A cópia exportada mudou apenas as cinco contagens e quatro identidades preparadas.

Em **Historial → Registos → Recente**, o Restructures 26/27 V1.1 exibiu os três gols de Matheus Henrique contra o Betim e os cinco amarelos e dois vermelhos de Fabrício Bruno. A carreira avançou de 10 a 13 de março de 2027. A releitura da gravação do jogo confirmou as contagens e os titulares nos dois períodos. A prova de escrita no CM oficial segue pendente.

### Recordes de carreira pelo Cruzeiro

No Tauri do Windows, a ficha mostrou 733 jogos para Fábio e 43 gols para Kaio Prova. A revisão registrou a troca de Fábio por Matheus Henrique e as marcas de 812 jogos e 91 gols. A comparação byte a byte confirmou que a cópia exportada alterou apenas as duas contagens e a identidade selecionada em `club records.dat`.

Em **Historial → Registos → Recente**, o Restructures 26/27 V1.1 exibiu 812 presenças para Matheus Henrique e 91 gols para Kaio Prova. A carreira avançou de 10 a 12 de março de 2027. A releitura do arquivo regravado pelo jogo confirmou os dois valores e os titulares.

### Recordes individuais e de carreira do Arsenal

No CM 3.9.68 oficial, o histórico exibiu Thierry Henry com 44 gols no recorde geral, 39 no campeonato e 43 no registro da temporada. A carreira avançou de 1º a 9 de setembro de 2001 e completou a rodada em que o Arsenal enfrentou o Liverpool.

A comparação integral entre o save de origem e a cópia exportada confirmou alterações restritas a dois registros do Arsenal em `club records.dat`. A releitura após a gravação pelo jogo confirmou as oito marcas gerais e da temporada (44 e 43 gols, 39 e 38 gols no campeonato, 34 e 33 assistências, 26 e 25 prêmios de melhor em campo), as duas marcas de carreira (481 jogos e 155 gols no campeonato) e Thierry Henry como titular dos recordes gerais de assistências e de gols de carreira.

A cópia exportada teve SHA-256 `b673fbadbe9f077c60580278a3e89895205548d5b5e5414a3da9a5ba8c65c224`. O jogo regravou a cópia com SHA-256 `59ac84a573a3f99825b6df92e31f50de6826443d735011c396042766fd9e7d67`. O SHA-256 da origem permaneceu `f7b1b42a0d45eb498a0ff3d81ffa86bb4454b5bcdaa08626e46126e172765b8e`.

### Exportação dos recordes de idade do Arsenal

Na carreira oficial de 1º de setembro de 2001, o núcleo trocou Alexander Farnerud por Ashley Cole, com 20 anos, e David Seaman por Martin Keown, com 35, nos recordes gerais e da temporada. A releitura confirmou as quatro trocas. A comparação integral confirmou que as diferenças se limitam à identidade e às duas cópias da data de nascimento em cada registro de `club records.dat`. As partidas que definem as idades foram preservadas.

O SHA-256 da origem permaneceu `b673fbadbe9f077c60580278a3e89895205548d5b5e5414a3da9a5ba8c65c224`. A cópia local `00-v3ars-age.sav` tem SHA-256 `014b66a968fb1a6bae0ea348df2fa073758edbee42006d70e440bd3c0d2910b1`. O CM exibiu o aviso de instância já em execução antes da abertura da cópia. O avanço e a regravação no CM oficial seguem pendentes.

### Recordes individuais do Cruzeiro

No Tauri do Windows, a ficha do Cruzeiro mostrou os titulares dos quatro recordes gerais e da temporada. A edição preparou as oito contagens. Matheus Henrique substituiu Kaio Prova na artilharia nos dois períodos, e Fabrício Bruno substituiu Matheus Henrique nas assistências gerais. Desfazer a substituição da temporada manteve Matheus Henrique nas assistências e preservou a nova contagem. A comparação binária confirmou diferenças somente nas contagens e identidades selecionadas em `club records.dat`.

O Restructures 26/27 V1.1 exibiu 12 gols para Matheus Henrique, 10 no campeonato para Kaio Prova, 8 assistências para Fabrício Bruno e 5 prêmios de melhor em campo para Kaio Prova em **Historial → Registos → Recente**. O vínculo de artilharia abriu a ficha de Matheus Henrique. A carreira avançou de 10 a 13 de março de 2027 e foi regravada. A releitura confirmou as oito contagens e os titulares dos dois períodos.

### Recordes de sequências do Cruzeiro

No Tauri do Windows, a ficha de 10 de março de 2027 mostrou as quatro sequências gerais e as quatro da temporada. O editor recusou um início posterior ao fim e uma série de vitórias maior que a série sem perder. Preparei as oito contagens e cinco datas. Desfazer o fim da série de derrotas da temporada manteve as outras alterações. A comparação binária da cópia encontrou diferenças apenas nos doze campos preparados de `club records.dat`.

O Restructures 26/27 V1.1 mostrou 5 vitórias seguidas, 4 derrotas seguidas, 6 jogos sem perder e 5 jogos sem ganhar em **Historial → Registos → Recente**. Em **Sequências**, o jogo mostrou a série de 5 vitórias de 28 de janeiro a 3 de fevereiro de 2027. O jogo avançou de 10 a 11 de março e gravou a carreira em outra cópia. A releitura confirmou as oito contagens e as datas nos dois períodos. O CM oficial também regravou a contagem e as duas datas da maior sequência de vitórias gerais. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal)

### Recordes de resultados do Cruzeiro

No Tauri do Windows, a ficha mostrou cinco recordes de resultados para cada período, com data e adversário. A edição recusou uma derrota no campo de maior vitória. A revisão permitiu desfazer a maior derrota da temporada e exportar os outros nove placares. A comparação binária confirmou que a cópia mudou apenas os pares de gols preparados em `club records.dat`.

O Restructures 26/27 V1.1 mostrou 5–0 contra o Betim, 0–4 contra o Athletic e 3–4 contra o Pouso Alegre em **Historial → Registos → Recente**. A aba **Resultados** mostrou 5–0 como maior vitória de 2027. A carreira avançou de 10 a 11 de março e foi regravada pelo jogo. A releitura confirmou os nove placares editados e o 0–3 mantido como maior derrota da temporada. A maior vitória geral e da temporada foi regravada em uma cópia do CM oficial. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal)

O núcleo exportou mudanças de data na maior vitória geral e no jogo de campeonato com mais gols na temporada para o Cruzeiro e o Arsenal. A releitura confirmou as duas datas em cada cópia. A comparação integral encontrou diferenças apenas nas datas das duas partidas em `club records.dat`. Os SHA-256 das exportações do Restructures 26/27 V1.1 e do CM 3.9.68 foram `8b6bb83e9d85c095211261299ca59bca3b84c5431d1c516d6427e802e8ca572a` e `0e3658892373ccaa3f065d349eac17843c3dbbf740dbc969274bd2e0011975fc`. Uma exportação conjunta do Cruzeiro confirmou as duas datas após regravação. [Prova no Cruzeiro](#regravação-de-datas-e-adversários-no-cruzeiro)

Em provas separadas, o núcleo trocou o Athletic Club pelo Betim na maior derrota geral do Cruzeiro e o West Ham pelo Liverpool no recorde do Arsenal de mais gols em um jogo do campeonato na temporada. As duas cópias reabriram no editor com os novos adversários. A comparação integral encontrou diferenças apenas na referência do adversário de cada recorde. Os SHA-256 das exportações do Restructures e do CM oficial foram `1b1d576cd2af753f3ab740172e95c9b036b4ace323680a5f75f8d0bf4531429d` e `66dd7dc425001eefc3cc071fb58d407133641334d25b357a621a9c1f9b41595f`. O Restructures regravou a troca em uma exportação conjunta. A regravação da troca no recorde do Arsenal segue pendente. [Prova no Cruzeiro](#regravação-de-datas-e-adversários-no-cruzeiro)

### Estatuto profissional do Arsenal

O Tauri abriu a carreira oficial do Arsenal e preparou a troca de **Profissional** para **Semiprofissional**. A comparação integral confirmou que somente o byte 100 do registro do Arsenal em `club.dat` mudou. A exportação do Tauri e a cópia aberta no jogo tiveram SHA-256 `8875d813c1d5deb4d23d4b9f1addc081ca245493620eb5badc2038074f7ffc3a`.

Em 1º de setembro de 2001, o CM 3.9.68 exibiu o novo estatuto em **Informação Geral**. A carreira disputou partidas e foi regravada em 17 de setembro. O save regravado manteve o código 2 e teve SHA-256 `84f1c714243f699e9f34f95d3a435425930ab25cb5222a565e1670f6778c80bf`. A opção **Amador**, o desfazer e a rejeição do código 0 foram exercitados no teste sintético.

### Regravação dos recordes e das metas do Arsenal

Em 2 de julho de 2002, o núcleo preparou 22 alterações no Arsenal. As duas metas da diretoria passaram para **Obter uma boa colocação** e **Sim** para melhorar as finanças. A maior vitória geral e da temporada passou para 6–0 sobre o Galatasaray SK em 16 de outubro de 2001. O maior público geral passou para 38.300 contra o Middlesbrough em 19 de agosto de 2001. O valor gravado da maior bilheteria geral passou para 1.100.000 contra o Sparta de Praga em 12 de março de 2002.

O recorde geral de vitórias seguidas passou para seis, de 24 de setembro a 21 de outubro de 2001. A melhor nota média geral passou para 7,75 em 46 partidas com David Seaman. Os valores gravados de maior compra e maior venda passaram para 1.200.000 e 39.000.000. A comparação integral isolou as alterações nos dois bytes de metas em `man_conf.dat` e nos campos selecionados dos dois períodos de `club records.dat`. O SHA-256 da exportação foi `21741ee92e5a1399a1fd0033f017114dacf80a11ff7c039f44de30bb08188e84`.

O CM 3.9.68 abriu a cópia, avançou com partidas da Copa do Mundo e regravou a carreira em 5 de julho. A releitura no editor e a comparação independente dos campos nas tabelas confirmaram as 22 alterações. O SHA-256 da regravação foi `262605e91d32559f9a30a1b5acf3ea89dcd9968204c83687cd65a9bc340303e9`.

### Recordes de colocação do Arsenal

Na carreira oficial de 25 de junho de 2002, o Tauri preparou 2º e 18º como melhor e pior colocação geral e 2º e 19º na temporada. Os quatro valores de origem eram 1º. A comparação integral confirmou que a exportação alterou apenas os quatro bytes das posições do Arsenal em `club records.dat`. A exportação pelo Tauri teve o mesmo SHA-256 da cópia aberta no jogo, `8a189deab5e5624adb4f4a94f29c7453e5ed23e04a889205265f19f77a4e3348`.

O CM 3.9.68 exibiu a melhor e a pior marca geral em **Historial → Registos → Recente** e a pior colocação da temporada em **Classificações**. A carreira avançou até 1º de julho, com partidas da Copa do Mundo. A regravação de SHA-256 `bd7dc7e05a7b968a89393118a9bb6c255bb33f139314330dd7faedcc28ef69fb` preservou os quatro valores, o vínculo com a Primeira Liga Inglesa e o ano de 2001 das duas marcas gerais.

O teste sintético verificou a ordem das posições em uma mesma liga, a rejeição de valores fora da faixa e o desfazer por campo. Em outra carreira do Arsenal, o núcleo reconheceu 20 inscritos e recusou a 21ª posição como recorde da temporada.

O núcleo exportou os anos de 2000 e 1999 para a melhor e a pior marca geral do Arsenal, e 2025 e 2024 para as do PSG. As cópias reabriram no editor, e a comparação integral isolou os dois campos de ano em cada arquivo. As exportações tiveram SHA-256 `04eded8796b8f625fa94342fd4d50349382789a1ce8f8c27599a7fef56d5d727` e `619c424ac30b198e444643646089640596353d5182a9215bf3eade3a1cab92a1`. No Windows, o Tauri abriu a cópia do Arsenal, exibiu os dois anos e permitiu preparar e desfazer uma nova correção de ano.

Com a imagem do CD montada em modo somente leitura, o CM 3.9.68 abriu a cópia com os anos editados. Após as partidas da Copa do Mundo, a carreira foi regravada em 26 de junho de 2002. A releitura da regravação de SHA-256 `002848fc8abb3b99ee1273b89fee1bce526280760bd806c30a8baa3737896625d` confirmou os dois anos, as posições e as referências das competições. A instância de teste do Restructures abriu uma janela de erro antes da tela principal.

O núcleo mudou a competição da melhor marca do Arsenal da Primeira Liga Inglesa para a 1ª Divisão Inglesa e a do PSG da Ligue 1 Francesa para a Ligue 2 Francesa. A reabertura no editor confirmou as duas referências. A comparação integral isolou o ID da competição em cada arquivo, com SHA-256 `10239e942404214f82ab5061fa73066986511899af62cf4b78ea7786e4e4bbfe` e `207f664a3c1292f5d8d0c92516063bef1c5572165647785f3a5f138b2b9316ea`, respectivamente. No Tauri, a cópia do Arsenal exibiu a nova competição da melhor marca e permitiu preparar, revisar e desfazer uma alteração à competição da pior marca.

A prova de avanço no CM oficial partiu da regravação de 26 de junho. O núcleo exportou a troca da melhor marca para a 1ª Divisão Inglesa, com SHA-256 `6bb91a2aea168bf452067450cf9c3b43299beefc7153931043a5ed1277678a8c`. O jogo avançou até 28 de junho de 2002 e regravou a carreira. A releitura confirmou a posição 2 na 1ª Divisão Inglesa em 2000 e a posição 18 na Primeira Liga Inglesa em 1999. Os recordes da temporada conservaram a Primeira Liga Inglesa e as posições 2 e 19. A regravação teve SHA-256 `91106c298c9b26ea4ee110389ebb029b9581abbea47ab5e48ac7ef2dbedea0e3`.

### Regravação conjunta do histórico do PSG

Em uma cópia conjunta do PSG de 15 de julho de 2027, o núcleo preparou a Ligue 2 Francesa como divisão anterior e competição das duas marcas gerais. Corrigiu os dois anos das marcas para 2025 e 2024, os três anos históricos de público e transferências para 2023, 2022 e 2021, e ativou ações em bolsa. A cópia também incluiu um título de teste na Taça de França de 1901 e removeu o pódio de teste da Ligue 1 de 2026. A comparação integral conferiu os nove campos e as duas linhas de pódio. O SHA-256 da exportação foi `274a91d134598dbb928f4c9bba812da97b1861d1e35d04e346b88099186488ed`.

O Restructures abriu a exportação em 15 de julho e regravou a carreira em 21 de julho de 2027, após partidas europeias e amistosos. A releitura confirmou oito campos e as duas mudanças de pódio. O jogo atualizou o recorde de receitas de transferências de £2.785.553 para £6.047.481 e o ano passou a 2027. O recorde de gastos permaneceu em £7.602.808, com o ano corrigido para 2022. O SHA-256 da regravação foi `7b08c7581e4bc9e40c4a87fb81df141af42d96b0bf968b4b7ebd9518abc6c894` e o da exportação permaneceu igual.

### Anos das marcas de público e transferências

O núcleo mudou para 2000 o ano da maior média de público do Arsenal e para 1999 e 1998 os anos dos recordes de gastos e receitas em transferências. No Cruzeiro, os anos dos dois totais mudaram para 2026 e 2025. A comparação integral e a reabertura confirmaram que apenas os campos de ano foram alterados. As exportações tiveram SHA-256 `0382b13657068c53aea00b9cade387f83811838dd88aeaf0ec13ae4730d85977` e `1848c63d64735a2580b09776298a189eecd890d67846cde114a71b13352febc6`. O teste sintético rejeitou ano futuro e edição em marca ausente. Uma cópia separada foi regravada no CM oficial. [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal)

### Média de público

Na carreira oficial do Arsenal, o Tauri mostrou 38.390 com duas partidas contabilizadas. A revisão mostrou a mudança para 34.000 em uma linha. A exportação, de SHA-256 `327d4b9c950819e4c691c472c9b3fe806a13bf16632a2f3e4aed076cc243596f`, alterou somente a média e a soma de 76.780 para 68.000. A cópia de mesmo SHA-256 exibiu 34.000 em **Historial → Registos → Assistência Média** no CM 3.9.68. Após o avanço de 1º a 30 de setembro de 2001, a regravação registrou mais 111.197 espectadores em três partidas. A divisão inteira de 179.197 por cinco produziu os 35.839 registrados pelo jogo. A regravação teve SHA-256 `e448323eb64a1c01904a802e385dadea7b7c24550eed05ece696f07fd0391f90`.

No Restructures 26/27 V1.1, a cópia alterou a maior média de público do Auckland City de 4.979 para 6.300. A comparação binária confirmou que somente a quantidade mudou. O jogo exibiu 6.300 com o ano de 2026 em **Historial → Registos → Recente**, avançou de 3 a 23 de janeiro de 2027 com rodadas do Campeonato Mineiro e regravou a mesma marca e o mesmo ano. A exportação e a regravação tiveram SHA-256 `1647ddf74e9864d2704bc4f7be47afad336751bfcd89268b491109f4c9bffa31` e `446bf1e7a48d9be01ad05ffc76ffd1ace0f12323cfe4fec90006e31bdfe6e017`, respectivamente.

O teste sintético confirmou que a revisão mostra a edição da média uma vez, que desfazer também restaura a soma e que a exportação preserva o resto da divisão, a contagem de jogos e o ano do recorde. Uma edição que faria a soma exceder o limite de 32 bits foi recusada.

### Recordes de público do Cruzeiro

No Tauri do Windows, a ficha de 10 de março de 2027 mostrou 39.784 contra o Aymorés em 10 de janeiro e 29.377 contra o Mirassol em 27 de janeiro. Preparei maior público de 41.000 nos dois períodos e menor público de 28.000. Desfazer o menor público da temporada conservou as outras três alterações. A comparação da cópia encontrou diferenças somente nas três quantidades em `club records.dat`.

O Restructures 26/27 V1.1 exibiu 41.000 e 28.000 em **Historial → Registos → Recente** e 41.000 na aba **Assistências** em 2027. O jogo avançou de 10 a 11 de março e gravou a carreira. A releitura confirmou os três números editados e os 29.377 mantidos como menor público da temporada. O CM oficial regravou o maior público geral em uma cópia separada. [Prova no Arsenal](#regravação-dos-recordes-e-das-metas-do-arsenal)

Nas exportações pelo núcleo, o maior público geral do Cruzeiro passou a indicar o Betim no lugar do Aymorés, e a data da maior bilheteria da temporada passou de 10 para 30 de janeiro de 2027. No Arsenal, a data do maior público geral passou de 26 para 23 de agosto de 2001, e a maior bilheteria da temporada passou a indicar Liverpool no lugar do Newcastle. A releitura confirmou os novos campos. A comparação integral encontrou diferenças apenas na data e no adversário preparados em cada cópia. Os SHA-256 das exportações foram `3c2a06f51fc1b3f126ad2825c365a6a5599e458f3099feef2d33df6368cf887f` e `1dc272b577ae2a10447d63db5629523dafd13cee9dbca6ec36b73888164d9c2c`. O Restructures regravou os dois campos do Cruzeiro em uma exportação conjunta. [Prova no Cruzeiro](#regravação-de-datas-e-adversários-no-cruzeiro)

### Regravação de datas e adversários no Cruzeiro

A prova conjunta partiu da cópia de 10 de março de 2027 com os nove placares já editados. O núcleo preparou o dia 30 de janeiro para a maior vitória geral e para a maior bilheteria da temporada, e 6 de março para o jogo com mais gols no campeonato na temporada. O Betim passou a constar como adversário da maior derrota geral e da partida de maior público geral. A comparação integral confirmou somente essas cinco alterações em `club records.dat`. A exportação teve SHA-256 `af75fbae558befde2e82338db71c9da00113036e7306d6edda53b5d2d2e57dd3`.

O Restructures 26/27 V1.1 mostrou o Betim nas linhas de maior derrota e maior público e a data de 30 de janeiro na maior vitória de 5–0 em **Historial → Registos → Recente**. A carreira avançou até 13 de março com partidas da Série A. O Tauri abriu a cópia regravada no Windows e exibiu as três datas e os dois adversários na ficha do Cruzeiro. A releitura pelo núcleo e a conferência independente em bytes confirmaram os cinco valores. A cópia regravada teve SHA-256 `ec1703e0e16fb31ab3a74b630b8e396a1ee1fb9b5843bb49e3c947e946370bb8`. Os hashes da origem e da exportação permaneceram iguais.

### Preferências do Arsenal

O seletor nativo do Tauri abriu a carreira de 25 de julho de 2001. A ficha recusou repetir Sir Alex Ferguson na lista de rejeitados. Na revisão, Ian Wright deu lugar a Robert Pires entre os favoritos e Teddy Sheringham deu lugar a Bryan Robson entre os rejeitados. Desfazer a remoção de Roy Keane preservou as duas substituições. A comparação binária da cópia encontrou diferenças apenas nas duas referências de `club.dat`.

O CM 3.9.68 oficial abriu a cópia, avançou até 26 de julho e gravou a carreira. A releitura confirmou as duas novas referências e as quatro outras vagas do Arsenal. O efeito sobre decisões do clube e a prova de escrita no Restructures seguem pendentes.

### Localização do estádio principal

O seletor nativo do Tauri abriu uma carreira do Arsenal em 25 de julho de 2001. A busca selecionou Birmingham na ficha do Highbury. A seção **Identidade e vínculos** refletiu a cidade preparada, e a revisão mostrou Londres e Birmingham na linha de cidade do estádio do Arsenal. A comparação binária da cópia limitou as diferenças à referência da cidade do Highbury em `stadium.dat`, de 1008 para 1009.

O CM 3.9.68 oficial exibiu **Highbury, Birmingham** em **Finanças e Info**. A carreira avançou de 25 a 26 de julho de 2001 e foi regravada pelo jogo. A releitura confirmou Highbury como estádio principal e Birmingham como sua cidade. O teste automatizado cobre dois clubes no mesmo estádio, busca com acentos, desfazer e rejeição de uma referência inexistente. A prova de escrita no Restructures segue pendente.

### Estádio e histórico do Cruzeiro

No Tauri, o save do Restructures 26/27 V1.1 exibiu o terceiro lugar do Cruzeiro na Série A de 2025 e abriu a segunda página de colocações. A revisão mostrou Arena MRV como estádio alternativo e a capacidade do Mineirão de 62.547 para 63.000. O editor confirmou os valores ao reabrir a cópia. A comparação isolou as mudanças em `club.dat` e `stadium.dat`.

O Restructures 26/27 V1.1 abriu a cópia, avançou de 3 a 5 de janeiro de 2027 e gravou a carreira. A releitura confirmou Arena MRV como estádio alternativo, Mineirão como principal, capacidade de 63.000 e 62.547 assentos.

Na cópia regravada, o Tauri mostrou 32 jogadores do Cruzeiro, com 20 na equipe principal e 12 nas reservas. Ao abrir uma ficha e voltar ao elenco, o filtro **Reservas** permaneceu selecionado.

### Estádio alternativo do PSG

No Tauri para Windows, a ficha do PSG abriu o Parc des Princes como principal e o Georges Lefèvre como alternativo. A edição de 100 para 180 lugares apareceu na revisão com PSG e PSG B entre os vínculos. O atalho da revisão voltou ao campo de capacidade do alternativo. A comparação binária encontrou a mudança em um único byte do campo de capacidade de `stadium.dat`, no registro 5306.

O Restructures 26/27 V1.1 abriu a exportação, avançou de 28 de agosto a 5 de setembro de 2026 e regravou a carreira. A releitura encontrou os 180 lugares, 50 assentos e os mesmos vínculos nos dois clubes. Na informação geral do PSG B, o jogo exibiu 100 lugares para a amostra de 180. Uma segunda cópia do mesmo save com 1.200 lugares gravados exibiu 1.200 na tela do jogo, com 50 assentos. Os SHA-256 da primeira exportação e da regravação foram `bd9e2005e55b63035a2a0312bca8193abd90eb27e0a40dd874681ca23d7d8245` e `9a3b11a6bfda78925fc3c0dc88b6cab9e15e7a38f218222619b872363a609a35`.

### Propriedade do estádio principal

Em 8 de setembro de 2001, Fulham e Queens Park Rangers tinham o Loftus Road como estádio principal e os dois registros marcavam estádio próprio. A cópia de prova mudou a propriedade do Fulham para Não. Na mesma exportação, o vínculo do Wimbledon com Selhurst Park mudou de Não para Sim. A comparação com a origem encontrou só as duas mudanças em `club.dat+109`. No Tauri do Windows, a abertura pelo seletor nativo e a edição do Fulham exibiram o Loftus Road na revisão.

O CM 3.9.68 mostrou, na informação geral do Fulham, que o Loftus Road pertence ao Q.P.R. A carreira avançou de 8 a 25 de setembro. A regravação manteve os dois vínculos e as novas propriedades do Fulham e do Wimbledon, além da propriedade do Queens Park Rangers. Os SHA-256 da exportação e da regravação foram `faad8db58c7cbd38c6e67a13026867af76e938f4917f171a2c107f2e6231c6ba` e `4ff829355cac3adfc687b6160525cd9a5e56d64d52ea3f90412f1726ac4f3466`.

No Restructures 26/27 V1.1, a cópia marcou o Mineirão como estádio próprio do Cruzeiro e retirou a propriedade do Emirates Stadium do Arsenal. A comparação encontrou só as duas mudanças em `club.dat+109`, de `0x00` para `0xff` no Cruzeiro e de `0xff` para `0x00` no Arsenal. O jogo abriu a cópia, mostrou o Mineirão na ficha do Cruzeiro, avançou de 2 a 16 de março de 2027 e regravou os dois valores e os vínculos principais. Os SHA-256 da exportação e da regravação foram `b44512574fcc0755238e2f1092047f40fcfba474729d2ba9a1b9e32642de30b7` e `eaa751a3cfeb86bf335b2915add62b62962a5dc68fde0d0a719568dc017a8460`.

### Dia preferido dos jogos do Arsenal

O Tauri abriu a carreira oficial do Arsenal e mostrou **Sábado → Sexta-feira** na revisão. A comparação integral confirmou que a exportação alterou somente o byte 114 da linha do Arsenal em `club.dat`. A exportação pela janela e a cópia aberta pelo jogo tiveram SHA-256 `e17115ca945ef3366e910b8cf4854f2ecc511e33ac741af05beeb4c86ec1845c`. O CM 3.9.68 avançou de 1º a 17 de setembro de 2001 e regravou a preferência de sexta-feira. O jogo disputou a partida que já tinha sido processada para o sábado, 15 de setembro, na data original. A regravação teve SHA-256 `6f9e32fab1c0c666a51c24432bb97ced7968892f5896b40a329b4865e5945705`.

Em uma cópia diagnóstica separada, a alteração limpou apenas o bit `0x0800` dessa partida. A nova simulação também disputou o jogo no sábado e regravou o bit ainda limpo.

Em 15 de junho de 2002, a carreira ainda não tinha partidas da temporada 2002/03. O núcleo exportou a mudança de sábado para domingo. A comparação integral encontrou somente a troca de `5` por `6` em `club.dat+114`. Os SHA-256 da origem e da exportação foram `975902414c01c1771a435ed5d598327c801e073845d91cd454a815537b588d3d` e `7aa7fa8e27bc1a56caccf212d130791f8b4685bb3f984a67bbf45daa9022b1e2`.

O CM 3.9.68 oficial gerou as duas tabelas e regravou o controle em 22 de junho e a cópia editada em 23 de junho. Cada tabela tinha os 19 adversários em casa. No controle, foram 17 jogos aos sábados, um no domingo e um na quarta-feira. Na cópia editada, foram 17 aos domingos e dois nas quartas-feiras. Os jogos contra Chelsea, Tottenham e Manchester United passaram do sábado ao domingo do mesmo fim de semana. O sorteio também mudou a ordem de alguns confrontos. O Tauri reabriu a cópia editada e exibiu a preferência de domingo. Os SHA-256 das regravações foram `6874c8152735b48b5a46431eed8ae389df9f46f16bfe1533131263667b8cc272` e `6518fa5c608c9b671763a50ec4f8ea9e7a8ca690dfe13c06e7769466a3ef3741`.

### Estádio próximo do Mineirão

O Tauri abriu pelo seletor do Windows a carreira do Cruzeiro de 16 de março de 2027. Em **Estádio e instalações**, a busca encontrou a Arena MRV e a revisão mostrou a alteração de Nenhum para Arena MRV, com América-MG, Atlético Mineiro e Cruzeiro entre os vínculos envolvidos. O núcleo recusou selecionar o próprio Mineirão. A remoção feita em uma sessão reaberta restaurou o SHA-256 do save de origem.

A exportação do Tauri alterou quatro bytes no registro do Mineirão, de `−1` para `1509`, e teve o mesmo SHA-256 da cópia aberta no jogo, `4a3399982be96470a1e0f42a74fef1ff010dda0ff59c8302c8094ae40d7a5931`. O Restructures avançou até 3 de abril de 2027 e regravou a nova referência. Na releitura, a Arena MRV continuou sem referência inversa. A regravação teve SHA-256 `39839e220014bd716cf3ea622dd02e7bfc738e27d392ed387d047faba3af83a5`. A prova cobre a persistência do campo com um calendário em andamento.

### Arena MRV e capacidade de expansão

No seletor nativo do Tauri, abri uma cópia do Cruzeiro e preparei a troca do estádio principal de Mineirão para Arena MRV. O editor mostrou 55.000 como limite de expansão da arena, recusou um novo limite negativo e exibiu na revisão a alteração para 58.000. A revisão listou América (MG), Atlético Mineiro e Cruzeiro. Desfazer o limite restaurou 55.000 e manteve a troca de estádio preparada. A comparação da cópia exportada encontrou mudanças apenas na referência principal em `club.dat` e no limite de expansão em `stadium.dat`.

O Restructures exibiu Arena MRV e 47.465 assentos em **Finanças e Info** do Cruzeiro. Uma segunda cópia com os mesmos campos editados avançou de 9 a 16 de janeiro de 2027. A releitura após gravação no jogo manteve o vínculo principal, a capacidade, os assentos e o limite de 58.000. A partida de 10 de janeiro, já agendada, terminou em 3 a 0 contra o Aymorés no Mineirão, com 30.472 espectadores.

O amistoso em casa marcado depois da troca foi disputado em 25 de janeiro. O relatório registrou a vitória por 2 a 1 contra o 12 de Junio na Arena MRV, com 32.608 espectadores. A prova de escrita no CM oficial segue pendente.

### Remanejamento no Cruzeiro

Em uma cópia de prova de 5 de janeiro de 2027, as duas escalações receberam referências conhecidas antes do teste. O Tauri enviou Cássio às reservas e promoveu Otávio à equipe principal. O filtro refletiu as mudanças preparadas, e desfazer a promoção na revisão preservou o remanejamento de Cássio. A nova preparação dos dois jogadores foi exportada e reaberta no editor. A comparação binária encontrou mudanças em dois bytes de `staff.dat` e quatro referências de `tactics.dat`. Cássio saiu da vaga e da função de armador, com Fabrício Bruno promovido de segunda para primeira opção. Otávio saiu da escalação privada das reservas.

O Restructures abriu a cópia com Otávio no elenco principal, avançou de 5 a 9 de janeiro de 2027 e gravou a carreira. A releitura confirmou Cássio nas reservas, Otávio na principal, a convocação de Otávio, os contratos originais e as quatro referências táticas nos valores esperados.

### Remanejamento a partir do elenco

Na carreira de teste do Cruzeiro, a ação do elenco preparou Cássio para as reservas. Na carreira do PSG, promoveu Lucas Batbedat do PSG B para o PSG. O retorno pelo elenco de destino cancelou a alteração de Batbedat na sessão. Nos dois casos, a comparação integral confirmou que a exportação pela ação do elenco é idêntica à exportação pela ficha individual. Os SHA-256 das cópias foram `6e573ac6a11852feb4bfa82ade9a07c0a89677f53f6fd7355e02f54239326de4` e `4e8830322de9b40308b7982447dfa19bdc2420b9d2ca93dbdaeded71ebc7a3c6`, respectivamente. A prova sintética também confirmou a atualização do filtro e a preservação da moral preparada ao retornar de equipe.

### Remanejamento entre principal e reservas do Arsenal

No Tauri do Windows, o elenco de 9 de agosto de 2001 promoveu Sylvain Wiltord das reservas à principal e enviou Oleg Luzhny à equipe reserva. A revisão mostrou as duas linhas com os destinos independentes. A comparação integral da exportação isolou os dois bytes de `staff.dat`. As escalações estavam livres de referências aos jogadores nas respectivas equipes de origem e ficaram iguais. O SHA-256 da exportação foi `78efebe545ce84c557b6b6b30ef9ffbd4d5a108da99a413c60a340b1a0a924d8`.

O CM 3.9.68 exibiu Wiltord na equipe principal e Luzhny nas reservas. Em uma simulação de férias, o jogo reorganizou o elenco e os dois voltaram às equipes que ocupavam antes da edição. Na repetição com controle humano, o Arsenal venceu o Liverpool por 3 a 1 na Supertaça da Inglaterra e a carreira foi gravada em 16 de agosto. A releitura e a conferência independente dos bytes confirmaram os dois remanejamentos. Os contratos permaneceram com o Arsenal, com os mesmos salários e vencimentos. O SHA-256 da cópia regravada sob controle humano foi `348a7866b5540bf766cd6f3b7687d8ab8bd754706983c68491bc512cea8d68ea`. A origem e a exportação mantiveram seus hashes.

### Fechamento financeiro do Cruzeiro

No Tauri do Windows, o seletor nativo abriu uma carreira de 27 de fevereiro de 2027. A receita de transferências passou de £6.000.000 para £6.250.000 no mês e para £7.250.000 na temporada. A despesa passou de £520.048 para £710.048 no mês e de £545.806 para £900.000 na temporada. A revisão permitiu desfazer a receita mensal e conservar a receita da temporada. Após preparar a edição novamente e exportar, a comparação byte a byte confirmou alterações apenas nas quatro posições de `finance.dat`.

O Restructures mostrou os novos valores nas telas de receitas e despesas. Nesta instalação, os valores exibidos das quatro rubricas correspondiam a 2,5 vezes os valores gravados. A carreira avançou até 2 de março e foi gravada em outro arquivo. Na releitura, os acumuladores de março estavam zerados. Fevereiro passou para o mês anterior com receita de £6.250.000 e despesa de £799.130. A temporada conservou a receita de £7.250.000 e registrou £989.082 em despesas. O jogo acrescentou £89.082 aos dois acumuladores de despesa durante o avanço, antes de fechar o mês. Na tela de março, o total exibido de receitas da temporada foi £25.768.530, correspondente a 2,5 vezes a soma das rubricas gravadas. A reabertura pelo seletor nativo do Tauri confirmou os quatro acumuladores atuais.

### Demonstrativos financeiros por período

O Tauri abriu a carreira de 2 de março pelo seletor nativo e mostrou 18 rubricas em cada período. A prova verificou rascunhos ao trocar de período, retorno da revisão à rubrica escolhida e foco no campo que recebeu um valor inválido, mesmo com outro período selecionado. A comparação byte a byte da cópia verificou quatro edições em `finance.dat`: direitos de TV do mês de £0 para £111.111, compras do mês anterior de £799.130 para £801.234, premiações da temporada de £0 para £123.456 e dividendos da temporada anterior de £0 para £15.000.

No Restructures, as telas de receitas e despesas mostraram os valores nas quatro colunas correspondentes, com a conversão usada pela instalação. O jogo avançou até 10 de março de 2027 e gravou os quatro valores editados. O Tauri reabriu a gravação pelo seletor nativo e confirmou os quatro valores.

### Fechamento financeiro do Arsenal

No save oficial de 30 de setembro de 2001, o núcleo Rust editou oito acumuladores do Arsenal. A comparação integral conferiu que os outros bytes do save permaneceram iguais. O CM 3.9.68 abriu a cópia e exibiu os valores nas telas de receitas e despesas em libras.

| Rubrica | Setembro | Agosto | Temporada atual | Temporada anterior |
| --- | ---: | ---: | ---: | ---: |
| Investimentos | £123.456 | £234.567 | £456.789 | £567.890 |
| Jogadores vendidos | £322.000 | £0 | £722.000 | £0 |
| Jogadores comprados | £144.000 | £1.472.236 | £1.616.236 | £0 |

A carreira disputou Arsenal 3 × 0 Leeds e avançou até 3 de outubro. O jogo regravou as três rubricas de outubro zeradas e moveu para a coluna anterior os valores de setembro. Os acumuladores da temporada e da temporada anterior conservaram os valores da exportação.

O SHA-256 da origem permaneceu `e448323eb64a1c01904a802e385dadea7b7c24550eed05ece696f07fd0391f90`. A exportação teve SHA-256 `8fceb6fde50087d7cedca5981becaac327758ed40818b36a6f9623dfdc50390c`, e a regravação `6fe4452f73026629f343db3ed29d908ea73f6085afb8ff58f28fc54cb501cca3`.

### Carnês em estádio compartilhado

No save do Restructures de 22 de julho de 2027, Leeds United e Leeds United U21 usavam Elland Road como estádio principal. Ao preparar a redução de 37.890 para 25.000 lugares pela ficha da equipe sub-21, o núcleo recusou a mudança e identificou os 25.153 carnês já registrados para o Leeds United. A tentativa ficou sem alterações pendentes.

A redução para 26.000 lugares foi exportada. A releitura confirmou a nova capacidade para os dois clubes, e a comparação integral encontrou alterações somente na capacidade e nos assentos do Elland Road. O SHA-256 da origem permaneceu `237284cdc8618cdc91cce659634fb28915cb3c16c56284f6efe1a92897e5a726`. A prova sintética também confirmou a validação ao trocar o estádio principal e ao desfazer uma edição.

O Restructures 26/27 V1.1 exibiu 26.000 lugares, todos sentados, na ficha do Leeds United. Em 16 de agosto de 2027, o Leeds venceu o Wrexham por 2 a 1 no Elland Road diante de 23.556 espectadores. O jogo avançou até 20 de agosto e regravou a carreira com a capacidade, os assentos e os vínculos de ambas as equipes preservados. O jogo zerou a contagem de carnês durante o avanço. O SHA-256 da exportação foi `a7853c8300ddb0c7dcf28315ced75b45bbdccc5128976be0da7947d9c4132ce2`, e o da regravação, `0bc40ea85f4f3f9e300dccf55ebc4c10ed28dd820c225e1d2fdbb65a39cee629`.

### Salários contratuais na ficha do clube

No Tauri para Windows, a ficha financeira do América-MG exibiu £13.300 por semana em salários do elenco e £3.926 nas vagas de preparadores, olheiros e fisioterapeutas. A folha gravada pelo jogo era £21.391. Pelo núcleo, a preparação de um aumento de £100 para William Batista apareceu como variação da comissão. No save oficial do Arsenal, o núcleo exibiu £627.441 e £15.278 nos mesmos grupos. A preparação de £250 adicionais por semana no contrato de Robert Pires apareceu como variação do elenco e sumiu ao descartar as edições.

### Limite salarial e carnês vendidos

No Tauri, preparei o limite salarial do Cruzeiro de £27.320 para £400 por semana e os carnês de zero para 18.000. A ficha recusou 62.548 carnês para o Mineirão de 62.547 lugares. Desfazer os carnês preservou o limite salarial preparado. A comparação byte a byte da cópia verificou que a exportação alterou apenas esses dois campos.

No Restructures, a tela de proposta para o mesmo treinador-adjunto mostrou um máximo autorizado de £50.000 por semana na carreira de controle e de £1.300 na cópia editada, conforme os valores apresentados pelo jogo. A carreira avançou de 10 a 25 de março de 2027. Na regravação, os salários pagos na temporada passaram de £2.479.906 para £2.988.326, o limite registrado voltou a £27.320 e os carnês passaram a zero.

No CM 3.9.68 oficial, o limite registrado do Arsenal de 6 de setembro de 2001 passou de £91.737 para £400. A comparação integral confirmou que somente o campo de quatro bytes em `finance.dat+20` mudou. A prévia de contrato de Pat Rice como treinador adjunto exibiu £20.000 por semana na origem e £1.500 na cópia, sem envio de proposta. A carreira disputou partidas e foi regravada em 15 de setembro. Os salários pagos na temporada aumentaram £682.414 e o limite registrado voltou a £91.737. Os SHA-256 da exportação e da regravação foram `12616a6fc2c2f5f1c1a4bd53423646c81a84ec4d2e90b3430b8b7fbb84c83392` e `da7b2e794a3b629ca5b96f48d7a2b082be75ceaaf50afb3e8e1efe8348a0a7fa`. A origem e a exportação mantiveram seus hashes.

No CM 3.9.68 oficial, a cópia de 14 de julho de 2001 alterou os carnês do Arsenal de zero para 30.000. A comparação isolou a escrita no campo de contagem. A carreira avançou até 25 de julho e o Tauri reabriu a gravação com 32.205 carnês para o Highbury de 38.420 lugares. O jogo incorporou 2.205 vendas à contagem editada.

O teste sintético com dois clubes no mesmo estádio verificou que o núcleo impede reduzir a capacidade abaixo dos carnês preparados pelo outro clube e preserva a revisão quando a operação é recusada. O teste também impediu desfazer uma troca que devolveria o clube a um estádio menor e aceitou reduzir a capacidade e os carnês na mesma operação. Em uma carreira oficial do Arsenal, o núcleo recusou desfazer a capacidade preparada de 38.520 enquanto havia 38.520 carnês preparados. A operação foi aceita após reduzir a quantidade a 38.419, dentro da capacidade original de 38.420.

### Maior salário registrado e propostas a jogadores

Na carreira oficial do Arsenal de 15 de setembro de 2001, o maior salário registrado era £80.000 por semana. As duas cópias alteraram somente o campo de quatro bytes no offset 16 de `finance.dat`. Na origem, a prévia de Thierry Henry exibia teto de £90.000. Na cópia de £300.000 no campo gravado, o teto de Henry continuou em £90.000 e o de Jérémie Aliadière chegou a £12.500. Com o campo zerado, os tetos foram £80.000 e £1.300, respectivamente. A primeira cópia foi regravada no mesmo dia e conservou £300.000 no campo. Nenhuma proposta foi enviada.

A cópia com zero avançou até 27 de setembro com partidas da liga e da Liga dos Campeões. A regravação restabeleceu £80.000 como maior salário registrado e manteve £91.737 no campo separado do limite para comissão. Os SHA-256 da cópia zerada e de sua regravação foram `293f2ac5c898008b6ea8de60fa3af084818bc56121c5eb87b0ea349557ebe054` e `fae1ff704b08f6a6c9b65a293f9769d6a07b78501abdfe00f8182fd55dbb5856`.

O Tauri no Windows abriu a origem, mostrou a alteração individual de £80.000 para zero na revisão e exportou uma cópia com o mesmo SHA-256 da amostra aberta no jogo. O teste sintético verificou a rejeição de valores fora da faixa, o desfazer independente e a preservação dos demais bytes.

No Restructures 26/27 V1.1, o núcleo zerou os £25.000 semanais registrados para o Cruzeiro em 3 de janeiro de 2027. A revisão mostrou uma edição e o desfazer recuperou o valor. Depois de reaplicar a edição, a comparação integral isolou a alteração em `finance.dat+16`, com o limite da comissão em £26.589. Na mesma data e com Cássio escolhido como jogador indispensável, o teto exibido caiu de £65.000 para £2.900 por semana. O salário pedido caiu de £14.000 para £3.200 e ambas as prévias foram canceladas.

A cópia editada avançou até 12 de janeiro de 2027. Em 10 de janeiro, o Cruzeiro venceu o Aymorés por 3–2 no Campeonato Mineiro. O jogo gravou a carreira em outro arquivo e a releitura confirmou £25.000 no maior salário registrado e £26.589 no limite da comissão. A origem preservou o SHA-256 `85e1d892c533c851add6954663ef08672e63dd73e9526d3c00f349b8a0f66678`. Os SHA-256 da exportação e da regravação foram `49b4d444d02c01dae1d77189f3457409bc294660a2f6d3b4391ba08158ec0db6` e `5a97d28adff2d914e95c837ffdb94b86a7f5afd68136e4d7396294d30cbdb04f`.

### Divisão anterior do Arsenal e do Cruzeiro

Na carreira do CM 3.9.68, a divisão anterior do Arsenal passou de Primeira Liga Inglesa para 1ª Divisão Inglesa, com o 1º lugar preservado. No Restructures 26/27 V1.1, a divisão anterior do Cruzeiro passou da Série A para a Série B, com o 14º lugar preservado. O núcleo reabriu as duas exportações e a comparação integral confirmou que cada edição alterou somente `club.dat+91`. Os SHA-256 das cópias foram `b919bd932a4f4e1c1284763b726205ce7a3418118c74444c8d6c072b684c3f1d` e `02833778e2dc19e46b7cf737fedbcfa460d7749719ecadbf2cd9c50f7451a0e1`, respectivamente. Uma cópia separada foi regravada no CM oficial. [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal)

### Colocação anterior do Chelsea

No Tauri, a ficha do Chelsea abriu a carreira de 27 de junho de 2026 do Restructures 26/27 V1.1. A revisão mostrou a colocação anterior de 10 para 9. A exportação alterou somente o byte no registro do Chelsea, com SHA-256 `265df99e6c2606f35ca1c2ca13cad16a420ace9cb67db5e9089e54be76bb569e`. A origem conservou o SHA-256 `d171d603cabe86a8a137407c4aa460dfdc50516d6978039435922beaf5bd3b1f`. O jogo abriu a cópia e avançou até 8 de julho. A regravação manteve o 9º lugar e as duas referências de divisão do Chelsea, com SHA-256 `7a7c281f69be3bf795b69f1dd0a43a0474edcb183074a9a6a35a9d06ac083238`.

O núcleo exportou a alteração de 6 para 9 na carreira oficial de 14 de julho de 2001. A comparação com a origem isolou um único byte no registro do Chelsea. O CM 3.9.68 carregou a cópia e avançou até 18 de julho. Na releitura da regravação, a colocação permanecia em 9 e as duas referências de divisão eram as mesmas da origem. O SHA-256 da exportação foi `02734c1d2e64ca0f44fdc5234f8409c9266edeb04906a96e456f4d4ff076321d` e o da regravação foi `f0688b89716c2d458b11131cf80e1001b3c775aa70706df7d0d3f004e1945036`.

### Inclusão de pódios no Arsenal e no Cruzeiro

Em cópias de teste, o núcleo incluiu o Arsenal como campeão em 1941 na Taça de Inglaterra do CM 3.9.68 e o Cruzeiro como campeão em 1979 na Série A do Restructures 26/27 V1.1. Os anos foram escolhidos por estarem vazios nas amostras. As cópias reabriram no editor. A contagem passou de 1.026 para 1.027 e de 3.618 para 3.619, respectivamente. Cada bloco ampliado preservou todos os registros originais por ID. Antes do bloco acrescentado, a comparação integral encontrou somente as alterações de posição, tamanho e contagem. Os SHA-256 das exportações foram `2db62dd7a5aa30016e38f62e193a6e10cf5394f130322405992de0cc67e12749` e `4e25c7675d804d5154f59796321c855bc58cfa13b705216431d3110de495830b`. Uma cópia separada foi regravada no CM oficial. [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal)

### Remoção de pódios no Arsenal e no Cruzeiro

Em cópias de teste, o núcleo removeu o resultado da Primeira Liga Inglesa de 1998 no CM 3.9.68 e o da Série A de 2025 no Restructures 26/27 V1.1. A releitura confirmou a retirada dos resultados nas fichas do Arsenal e do Cruzeiro. As contagens passaram de 1.026 para 1.025 e de 3.618 para 3.617. A comparação integral encontrou apenas a linha removida na tabela regravada e as atualizações de posição, tamanho e contagem nos índices. Os SHA-256 das exportações foram `7717ec3067171af63c03a6f2316895a3f50ecc45308def32fa0ea87abd36edf9` e `112d63a825a0dd5ec7e56608a53932825c7ab2d02a3c7abee13ff786d6abdefd`, respectivamente. Uma cópia separada foi regravada no CM oficial. [Prova no Arsenal](#regravação-conjunta-do-histórico-do-arsenal)

### Regravação conjunta do histórico do Arsenal

Na carreira de teste do CM 3.9.68 de 28 de junho de 2002, o núcleo ativou ações em bolsa e mudou a divisão anterior do Arsenal para a 1ª Divisão Inglesa. Corrigiu para 1998, 1997 e 1996 os anos dos recordes de média de público, gastos e receitas em transferências, respectivamente. A mesma cópia incluiu um título de teste na Taça de Inglaterra de 1941 e removeu o resultado da Primeira Liga Inglesa de 1998. A comparação integral verificou as cinco mudanças de campo, o deslocamento do bloco de histórico e somente duas diferenças nas suas linhas. O SHA-256 da exportação foi `4c0e0b47e5182e6d54bbae4134bcf5444d969c6d93d90ca8ea759032270fd9b7`.

O jogo disputou partidas da Copa do Mundo e regravou a carreira em 30 de junho e 2 de julho de 2002. Uma leitura independente confirmou as sete alterações nas duas regravações. A divisão atual e o primeiro lugar anterior foram preservados, assim como as marcas de público e transferências e os recordes históricos de colocação. Os SHA-256 das regravações foram `cdacf3578722887ab2402c6822651bdd89779fea283247c26291b521792c52bc` e `7aaddc4380b5ab754889f3c11121423521886904929060889f759f67fd69dffa`. [Prova no Restructures](#regravação-conjunta-do-histórico-do-psg)

### Ano de um pódio do Arsenal

No Tauri em desenvolvimento, o seletor nativo abriu a carreira oficial de 5 de julho de 2002. No pódio da Taça de Inglaterra, o formulário recusou 2003 e mostrou o limite de 2002. A correção de 1941 para 1942 foi aceita e apareceu na revisão com as mesmas colocações. A exportação pelo seletor nativo teve SHA-256 `ddb8ee9f37952c1a3020fbc2ab7583f559d2d73b69e328eb394e7cc6be95b2bc`, igual ao da cópia preparada pelo núcleo. A comparação integral mostrou que somente o ano mudou.

O CM oficial abriu a exportação, disputou partidas da Copa do Mundo e regravou a carreira em 9 de julho de 2002. Uma releitura independente do registro de ID 10.170 confirmou a linha inteira com o ano de 1942. O SHA-256 da gravação foi `baebdb5f853e0a860fd37b4d99e33cda6ab8f47800d288455ea9e654458fde51`.

### Temporadas e pódios no Cruzeiro

No Tauri, a edição do pódio da Série A recusou 2024 por já existir no histórico. A prova moveu o registro de 2025 para 1979, trocou Cruzeiro e Flamengo de posição e manteve Palmeiras em segundo. A revisão mostrou os três clubes afetados e permitiu abrir a edição, desfazer e preparar a mudança novamente. A reabertura da cópia exibiu o Cruzeiro campeão em 1979. A comparação binária isolou a mudança em `club_comp_history.dat` e confirmou, por ID, que somente o registro alterado mudou de conteúdo.

O Restructures 26/27 V1.1 abriu a cópia, avançou de 9 a 10 de janeiro de 2027 e mostrou 1979 entre os títulos do Cruzeiro na Série A. Após gravar no jogo, a releitura confirmou o novo pódio e os mesmos 3.618 registros, com os bytes de cada registro iguais aos da cópia exportada. O CM oficial regravou uma correção de ano em outra carreira. [Prova no Arsenal](#ano-de-um-pódio-do-arsenal)

## v2.0.0

O pacote local NSIS para Windows x64 é `CM 01-02 Save Editor_2.0.0_x64-setup.exe`. Seu SHA-256 é `70eb6c72b223e53704e9b52ce7e37a9237f14c88c751df53b7a1ab3d0cda17a3`.

- **Aplicativo instalado.** O instalador foi executado em uma pasta isolada no Windows com um novo perfil WebView2. O cabeçalho permitiu arrastar, minimizar, maximizar, restaurar e fechar a janela. O encaixe do Windows redimensionou a janela. O seletor nativo recusou um save compactado com uma mensagem orientando a descompactação no jogo. Ao abrir um save oficial, o editor levou à tela Clubes. O desinstalador removeu o executável e o registro da instalação de teste.
- **Save oficial.** A revisão mostrou o PA de Robert Pires de 182 para 190. A reabertura da cópia no editor instalado mostrou CA 175 e PA 190. A comparação dos 96.093.762 bytes encontrou apenas a mudança de 182 para 190 na posição 16.587.807, contada a partir de zero. O hash da origem permaneceu igual. O CM 3.9.68 oficial abriu essa cópia, avançou de 14 de julho a 18 de setembro de 2001 e gravou a carreira em outro arquivo. O Arsenal manteve Pires com CA 175 e PA 190 na cópia regravada.
- **Restructures 26/27 V1.1.** No editor instalado, a dispensa de Lucas Digne exibiu o aviso de possível veto da direção. A revisão permitiu desfazer a edição de PA de Matvey Safonov e exportar a dispensa de Digne por £500.000. A origem manteve seu hash. A comparação encontrou mudanças em apenas 11 bytes de `transfer.dat`, correspondentes à contagem da fila e à mesma entrada de dispensa já processada no jogo na prova combinada. [Inscrições europeias no Restructures](#inscrições-europeias-no-restructures)
- **Verificações de build.** Passaram a formatação Rust, o Clippy do núcleo e do Tauri, os 39 testes Rust, a verificação TypeScript e o build de produção do frontend.

A matriz liga os grupos de edição do roadmap às provas por campo no CM 3.9.68 oficial e no Restructures 26/27 V1.1. A prova da revisão em uma única exportação com alterações de dois jogadores complementa a validação do pacote final. [Matriz de compatibilidade](#matriz-de-compatibilidade) · [Prova da revisão](save-format.md#revisão-de-alterações-na-v20)

A sessão opcional para Windows limpo foi preparada e os hashes do pacote e da amostra foram conferidos. A execução dessa sessão segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

## v2.0.0-beta.4

O pacote NSIS x64 é `CM 01-02 Save Editor_2.0.0-beta.4_x64-setup.exe`. O SHA-256 é `42dc51ebd7f6cbceabb8e3c61da85336083e52ffee9bb7bedb3abd9431d8da8c`.

O instalador foi executado em uma pasta isolada no Windows local. Com um perfil novo do WebView2, o aplicativo instalado abriu o save oficial pelo seletor nativo e preparou o empréstimo de Stuart Taylor do Arsenal ao Ipswich Town. A revisão exibiu as permissões para copas e jogos contra o clube de origem. A cópia exportada pelo seletor nativo coincidiu com a referência que já avançou e foi regravada no CM 3.9.68. O SHA-256 da origem permaneceu igual. A reabertura da cópia no editor instalado confirmou ambas as permissões no contrato temporário. Os controles do cabeçalho maximizaram, restauraram e fecharam a janela. O desinstalador removeu a instalação de teste e seu registro. [Prova em partidas no CM oficial](save-format.md#condições-de-participação-em-partidas)

Os 39 testes do núcleo Rust, a formatação, o Clippy do núcleo e do aplicativo Tauri, a verificação TypeScript e o build de produção passaram. A sessão para o Windows limpo foi gerada e os hashes do instalador e da amostra copiados foram conferidos. A execução em um Windows limpo segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

## v2.0.0-beta.3

O pacote NSIS x64 é `CM 01-02 Save Editor_2.0.0-beta.3_x64-setup.exe`. O SHA-256 é `41ee3fc41b99bce992aad5a56b3ca16705f63c3b251eff5f2c5a3621096d081a`.

O instalador foi executado em uma pasta isolada no Windows local. Com um perfil novo do WebView2, o editor instalado abriu o save oficial do Arsenal pelo seletor nativo, preparou a mudança de PA de Robert Pires de 182 para 190 e exportou uma cópia. A reabertura pelo seletor confirmou CA 175 e PA 190. O SHA-256 da cópia coincidiu com o da referência validada no CM 3.9.68, e o da origem permaneceu igual. No save do Cruzeiro, o editor instalado exibiu a transferência acertada de Hugo Larsson para o Fulham, com £35.391 por semana e vencimento em 30 de junho de 2031. O desinstalador removeu a instalação de teste e seu registro.

Os 38 testes do núcleo Rust, a formatação, o Clippy do núcleo e do aplicativo Tauri, a verificação TypeScript e o build de produção passaram. A sessão para Windows limpo foi gerada e os hashes do instalador e da amostra copiados foram conferidos. A prova em um Windows limpo segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

## v2.0.0-beta.2

O pacote NSIS x64 é `CM 01-02 Save Editor_2.0.0-beta.2_x64-setup.exe`. O SHA-256 é `6c08e6494bc6184fed8057d59b514d94f737987484160aefb7bfdd1c5ecafcfb`.

O executável extraído do instalador abriu os saves pelo seletor nativo com um perfil novo do WebView2. A exportação da convocação de Philippe Mexès para a França B coincidiu byte a byte com a cópia que avançou no CM 3.9.68. No Restructures, a ficha de Kaio Jorge ofereceu a equipe B no save de 24 de março e voltou a oferecer a principal no de 4 de abril. A edição de PA de Robert Pires, de 182 para 190, também reproduziu o arquivo de referência e preservou o SHA-256 da origem.

Os 33 testes Rust, o Clippy, a verificação TypeScript e o build do frontend passaram. O roteiro para Windows limpo foi gerado com os hashes da beta. A execução do instalador em Windows limpo segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

## v2.0.0-beta.1

### Pacote local da beta

O build Windows x64 gerou `CM 01-02 Save Editor_2.0.0-beta.1_x64-setup.exe`, com SHA-256 `770c1867c8590da4fe199639783f6bc4fabb91d4a112fbcce898a30db5277ee1`. O executável compilado abriu a amostra oficial pelo seletor nativo. A revisão mostrou PA 182 → 190 em Robert Pires, e a exportação coincidiu byte a byte com a referência que já havia avançado no CM 3.9.68. A verificação confirmou o SHA-256 da origem antes e depois da exportação.

Para preparar a sessão de instalação em Windows limpo, execute `./tools/prepare-clean-windows-test.ps1` na raiz. O script seleciona o instalador pela versão configurada, copia a amostra e gera a sessão e o manifesto com os hashes. O mesmo roteiro da v1.0.0 usa a edição do PA de Pires e a comparação com a referência. A instalação da beta no Windows limpo segue pendente. [Roteiro de verificação](#verificação-opcional-em-um-windows-limpo)

## Compatibilidade da v2.0.0

### Matriz de compatibilidade

**Escrita validada** indica que uma cópia com o campo editado abriu no CM, avançou no calendário, foi regravada e teve o resultado conferido. **Edição em prova** indica que o editor aceita o campo em registros compatíveis e o teste de escrita no jogo ainda está pendente. **Consulta** indica os campos lidos pelo editor nessa amostra. **Pendente** indica trabalho de implementação, mapeamento ou reprodução da amostra. A validação se aplica ao cenário descrito em cada referência.

As amostras principais são o Arsenal no CM 3.9.68 oficial e o Cruzeiro no patch Restructures 26/27 V1.1. Ambas usam o contêiner descompactado com marcador `3` e segundo inteiro `22`. A estrutura dos blocos e os vínculos da ficha determinam a disponibilidade de edição. Registros de jogador compartilhados ficam para consulta. O GS Mod 2020 tem cobertura de leitura do elenco, incluindo vínculos ambíguos, e de detecção de saves compactados.

| Campo ou operação | CM 3.9.68 oficial | Restructures 26/27 V1.1 | Evidência ou limite |
| --- | --- | --- | --- |
| Clubes, elencos e busca de jogadores | Consulta | Consulta | [Inspeção de formato](save-format.md#inspeção-local) |
| Primeiro nome e sobrenome | Escrita validada, incluindo nomes inéditos | Escrita validada com nomes inéditos e acentuados | [Identidade](save-format.md#identidade-na-v20) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Nome comum | Escrita validada, incluindo nome inédito | Escrita validada com nome inédito | [Prova no Cruzeiro](#prova-no-cruzeiro) |
| Data de nascimento | Escrita validada | Escrita validada com data bissexta | [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Nacionalidade primária | Escrita validada | Escrita validada na troca de Brasil para Japão | [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Nacionalidade secundária | Escrita validada | Escrita validada com inclusão de Portugal | [Prova no Cruzeiro](#prova-no-cruzeiro) |
| Local de nascimento | Indisponível na ficha | Indisponível na ficha | As estruturas do jogador e os vínculos resolvidos no catálogo de cidades foram conferidos nos dois formatos. [Local de nascimento](save-format.md#local-de-nascimento) |
| Restrição à nacionalidade primária | Escrita validada para ativação e desativação em jogador sem partidas e com dupla nacionalidade | Ativação e desativação regravadas com Kaique Kenji. A desativação restaurou as opções do Brasil | [Restrição à nacionalidade primária](save-format.md#restrição-à-nacionalidade-primária) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Habilidade atual e potencial | Escrita validada | Escrita validada na v1.0.0 | [Validação da v1.0.0](#v100) |
| Atributos, posições, lados, aptidão e preferência de pé, personalidade e reputação | Escrita validada por amostragem | Escrita validada para passe, resistência, trabalho em equipe, lado direito, pé direito, profissionalismo, cruzamento, decisão, pênaltis e um contra um. Jogo de mãos e reflexos conferidos na abertura e na regravação do mesmo dia | Os bytes de jogo de mãos, reflexos e reputação mundial mudaram durante a simulação. [Atributos](save-format.md#atributos-na-v20) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) · [Escalas na ficha do Cruzeiro](#escalas-na-ficha-do-cruzeiro) |
| Arremessos laterais | Escrita validada por releitura do valor interno após avanço | Escrita validada para Cássio por releitura do valor interno após avanço | A ficha do jogo omite o campo nessas duas versões. [Arremessos laterais no Arsenal](#arremessos-laterais-no-arsenal) · [Arremessos laterais no Cruzeiro](#arremessos-laterais-no-cruzeiro) |
| Quatro listas de preferências | Escrita validada por amostragem | Escrita validada com edição nas quatro listas | [Preferências](save-format.md#preferências-na-v20) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Moral, condição física, ritmo de jogo, camisa, status do elenco e disponibilidade | Escrita validada por amostragem | Escrita validada para camisa, rodízio e disponibilidade para empréstimo. Moral e condição aferidas na abertura | O jogo recalculou moral, condição e ritmo durante a simulação. [Estado e elenco](save-format.md#estado-e-elenco-na-v20) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Recuperação de lesões e suspensões ativas | Escrita validada para os casos testados | Escrita validada para a lesão ativa de Matheus Pereira, a suspensão por jogos com partida já cumprida e a suspensão por dias em cópia de teste | Os dois jogos regravaram os históricos ao encerrar as suspensões. [Estado e elenco](save-format.md#estado-e-elenco-na-v20) · [Lesão no Cruzeiro](#lesão-no-cruzeiro) · [Suspensões no Restructures](#suspensões-no-restructures) |
| Contratos de prazo fixo, incluindo tempo integral e parcial | Escrita validada por amostragem, incluindo salário com o bit 6 e empréstimo em curso | Escrita validada para salário, bônus, cláusula, término e troca de jornada nos dois sentidos | O código `3` de expirado segue em estudo. [Contratos](save-format.md#contratos-na-v20) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) |
| Alteração de vigência entre prazo fixo e sem prazo fixo | Escrita validada nos dois sentidos | Escrita validada para prazo indeterminado com Evanilson e para retorno ao prazo fixo com Bukayo Saka | O jogo regravou a carreira após avançar nos dois casos. [Vigência sem prazo fixo](save-format.md#vigência-sem-prazo-fixo-e-contratos-com-o-bit-6) |
| Término do período de teste | Escrita validada para antecipação e prorrogação | Escrita validada para antecipação e prorrogação no Cruzeiro | As regravações confirmaram os encerramentos nas datas editadas. [Período de teste](save-format.md#período-de-teste) |
| Empréstimo nacional, mudança de prazo e retorno | Escrita validada na Inglaterra e na Argentina. O empréstimo do Boca Juniors ao Almagro confirmou o ano da temporada e o retorno no vencimento | Escrita validada para criação durante a temporada no Brasil e na Argentina, prorrogação e retorno antecipado ou no vencimento | O jogo preservou os históricos dos clubes no ano da liga de origem. As regras formais de inscrição seguem em validação. [Estatísticas no empréstimo](save-format.md#estatísticas-ao-iniciar-o-empréstimo) · [Empréstimo e dispensa no Cruzeiro](#empréstimo-e-dispensa-no-cruzeiro) |
| Criação de empréstimo internacional | Escrita validada da Inglaterra para a França e da França para a Inglaterra, com retorno no vencimento. No segundo caso, a nacionalidade francesa de Mansouri dispensou a licença de trabalho e o jogo arquivou duas partidas pelo West Ham | Escrita validada do Brasil para a Argentina e da França para a Inglaterra. A nacionalidade espanhola de Hakimi permitiu o empréstimo ao Brighton, com duas partidas de liga e duas continentais arquivadas no retorno | Outros destinos, calendários e inscrições seguem em validação. [Empréstimo internacional](save-format.md#empréstimo-internacional) · [Isenção na Inglaterra](save-format.md#isenção-de-licença-de-trabalho-na-inglaterra) · [Prova no Restructures](#empréstimos-para-a-inglaterra-no-restructures) |
| Empréstimo com licença já concedida | Escrita validada do Southampton para o West Ham. A carreira arquivou quatro partidas de liga e preservou a licença inglesa no retorno de Agustín Delgado | Escrita validada do Bournemouth para o Sunderland, com uma partida de liga e a licença inglesa de Evanilson preservada no retorno | A exportação mantém a tabela de licenças intacta. O jogo continua responsável pelos pedidos de licença. [Licença já concedida](save-format.md#licença-de-trabalho-já-concedida) · [Prova no Restructures](#empréstimos-para-a-inglaterra-no-restructures) |
| Admissão de proposta para a Inglaterra sem licença | O menu do CM recusou o pedido do Arsenal por Kameni no controle e gravou o pedido na cópia com isenção francesa | Consulta confirmou a licença em empréstimo pré-configurado de Bruno Alves para o Norwich | A importação de configuração do jogo inclui uma etapa de concessão. Na carreira em curso, o editor valida a isenção ou a licença já concedida antes de iniciar o empréstimo. [Proposta nativa e empréstimo pré-configurado](save-format.md#proposta-nativa-e-empréstimo-pré-configurado) |
| Contador e cotas de empréstimos na Inglaterra | O jogo preservou o quinto empréstimo do Wrexham após o retorno de Delgado. O editor recusou um clube já com dois empréstimos ativos, a terceira inclusão no mesmo lote e o empréstimo entre clubes da primeira divisão | O Crystal Palace continuou com 2 após o retorno de Doué e Chevalier. O teste sintético confirmou a cota sazonal de 9. O jogo regravou o empréstimo de Evanilson entre clubes de primeira divisão e preservou o contador do Sunderland após o retorno | As cotas dependem da versão registrada em `general.dat`. [Cotas na Inglaterra](save-format.md#cotas-de-empréstimos-na-inglaterra) · [Prova no Restructures](#empréstimos-para-a-inglaterra-no-restructures) |
| Janela de empréstimos na Inglaterra | O editor recusou o empréstimo de Ashley Cole ao Reading em maio e exportou a mesma operação em junho. O jogo regravou o retorno ao Arsenal | O editor exportou o empréstimo de Evanilson ao Sunderland em julho. O jogo regravou o retorno ao Bournemouth e preservou a licença inglesa | O teste de calendário cobre os limites inclusivos da janela nas versões reconhecidas. [Janela na Inglaterra](save-format.md#janela-de-empréstimos-na-inglaterra) |
| Alocação no elenco principal ao iniciar empréstimo | Transição identificada na rotina nativa | Escrita confirmada no empréstimo de Tevis ao Acassuso e retorno às reservas do Cruzeiro após o vencimento | O teste sintético verifica a preservação dos bits de convocação. [Criação de empréstimo](save-format.md#criação-de-empréstimo) · [Empréstimo internacional](save-format.md#empréstimo-internacional) |
| Preservação do treino personalizado no empréstimo | Atribuição e treino posicional confirmados no empréstimo e após o retorno | Atribuição e treino posicional confirmados no empréstimo ao América-MG e após o retorno ao Cruzeiro | A exportação preservou `training.dat` byte a byte nas duas amostras. [Treino personalizado durante o empréstimo](save-format.md#treino-personalizado-durante-o-empréstimo) |
| Inscrição europeia durante o empréstimo | Transições `2 → 16 → 4` confirmadas no empréstimo de Henry ao Le Havre e no retorno ao Arsenal | As mesmas transições foram confirmadas no empréstimo de Zaïre-Emery ao Le Havre e no retorno ao PSG | As regravações também confirmaram os elencos e a baixa do vínculo temporário. [Inscrição europeia durante o empréstimo](save-format.md#inscrição-europeia-durante-o-empréstimo) |
| Empréstimo durante a Libertadores | Sem amostra dedicada | Matheus Pereira jogou pelo Cruzeiro, pelo Flamengo durante o empréstimo e pelo Cruzeiro após retornar. Cássio voltou a disputar a fase de grupos pelo Cruzeiro após o retorno do Palmeiras | A prova cobre participação e históricos na fase de grupos das amostras. [Empréstimos na Libertadores](#empréstimos-na-libertadores) |
| Permissões para copas e jogos contra o clube de origem durante empréstimo | Escrita validada com três cópias. Stuart Taylor registrou zero, uma ou duas titularidades em copas conforme as permissões | O jogo regravou as duas permissões e registrou partidas de Matheus Pereira na Libertadores | O CM oficial confirmou o efeito de cada permissão nas três cópias. [Condições de participação em partidas](save-format.md#condições-de-participação-em-partidas) · [Empréstimos na Libertadores](#empréstimos-na-libertadores) |
| Transferência acertada | Escrita validada para Luzhny no West Ham e para Ashley Cole no Reading com a janela fechada | Escrita validada para a transferência nacional de Wanderson, com partidas pelo destino | O vínculo nas posições nativas foi regravado pelos dois jogos. Inscrições formais em outras competições seguem em validação. [Transferência acertada](save-format.md#transferência-acertada) · [Transferência para o Flamengo](#transferência-para-o-flamengo) |
| Inscrição europeia em transferência definitiva | O CM regravou a transição `2 → 8` na transferência de Luzhny ao Manchester United e arquivou os dois jogos continentais pelo Arsenal | O jogo regravou `2 → 8` para Ndjantou e `2 → 0` para Safonov. Ndjantou entrou como suplente pelo Rennes na Liga Europa com o marcador `8` preservado | [Inscrição europeia em transferência definitiva](save-format.md#inscrição-europeia-em-transferência-definitiva) · [Inscrições europeias no Restructures](#inscrições-europeias-no-restructures) |
| Termos do novo contrato em transferência acertada | Consulta no Tauri em cópias do editor com as duas disposições dos campos, incluindo abertura pelo seletor nativo | Consulta no Tauri dos termos já acertados entre Hugo Larsson e Fulham | O jogo oficial confirmou os termos do novo contrato após a transferência de Ashley Cole. [Transferência acertada](save-format.md#transferência-acertada) |
| Condições financeiras em transferência acertada | O jogo regravou a transferência de Luzhny com a primeira parcela paga, nove ainda a pagar e as três cláusulas registradas | A releitura no Tauri confirmou as quatro condições editadas no acordo de Kaio Jorge | A prova confirmou o registro das cláusulas após a transferência. A liquidação por partidas ou por revenda e o avanço no Restructures seguem pendentes. [Condições financeiras](save-format.md#condições-financeiras-da-transferência) |
| Jogador como parte do pagamento | O jogo concluiu e regravou a transferência de Luzhny ao Manchester United com Chadwick e £3.500.000 para o Arsenal. Elencos, contratos e despesa conferidos | Avanço no jogo pendente | Inclusão de um jogador do comprador ao agendar a transferência. [Troca de jogadores](save-format.md#troca-de-jogadores) |
| Licença de trabalho em transferência agendada | O jogo regravou três resultados para Kameni ao Arsenal, com recusa, isenção e concessão de licença conforme a nacionalidade e os termos da oferta | A chamada de verificação foi identificada no executável-base | O jogo resolve a licença ao processar o acordo na data escolhida e grava a concessão quando exigida. [Licença em transferências](save-format.md#licença-de-trabalho-em-transferências-agendadas) |
| Dispensa para ficar sem clube | Escrita validada para a dispensa de Luzhny | Escrita validada para Léo Aragão, que depois assinou com o Águia de Marabá. A comparação com indenização zero confirmou o débito de £30.000 no Cruzeiro | [Dispensa para ficar sem clube](save-format.md#dispensa-para-ficar-sem-clube) · [Empréstimo e dispensa no Cruzeiro](#empréstimo-e-dispensa-no-cruzeiro) |
| Inscrição europeia na dispensa | O CM regravou a inscrição de Luzhny de `2` para `0`, sem clube e com as duas partidas continentais pelo Arsenal no histórico | O jogo regravou a mesma transição para Digne, sem clube, com oito partidas continentais pelo PSG no histórico | [Dispensa para ficar sem clube](save-format.md#dispensa-para-ficar-sem-clube) · [Inscrições europeias no Restructures](#inscrições-europeias-no-restructures) |
| Histórico arquivado | Escrita validada por amostragem, com edição simultânea de dois clubes e atualização do acumulado pelo clube atual | Escrita validada na liga do Frosinone e no total oficial | [Acumulados de liga](save-format.md#acumulados-de-liga-pelo-clube) · [Prova no Cruzeiro](#prova-no-cruzeiro) |
| Estatísticas da temporada em curso | Escrita validada por amostragem e na virada de temporada | Escrita validada com criação de categorias e na virada da temporada argentina | [Virada no Arsenal e no Acassuso](save-format.md#virada-de-temporada) · [Prova no Cruzeiro](#prova-no-cruzeiro) |
| Partidas e gols pela seleção | Escrita validada | Escrita validada | [Prova no Cruzeiro](#prova-no-cruzeiro) |
| Convocação para a principal, equipe B e sub-21 | Inclusão e retirada validadas fora de compromissos registrados | Inclusão e retirada validadas fora de compromissos registrados no Brasil | [Convocação](save-format.md#convocação-atual) · [França sub-21](save-format.md#frança-sub-21-no-cm-3968) · [França B](save-format.md#frança-b-no-cm-3968) · [Convocações no Restructures](#convocações-no-restructures) |
| Convocação durante compromissos | Inclusão e retirada na principal validadas em julho de 2001 e na equipe B em abril de 2002. Proteção validada na Copa de 2002 | Inclusão e retirada na principal e na sub-21 validadas em março de 2027, com atualização e criação de contagens por clube | A prova da equipe B durante sua própria janela cobre o CM oficial. [Convocação](save-format.md#convocação-atual) · [França B](save-format.md#frança-b-no-cm-3968) |
| Amistoso da equipe B | Alteração do elenco e das contagens regravada após França x Alemanha em abril de 2002 | O executável local desativa a geração automática desses amistosos | A edição do elenco B no Restructures tem provas entre janelas e durante o serviço da principal. [Formato e calendário da equipe B](save-format.md#brasil-no-restructures-2627-v11) |
| Efeito das contagens no calendário de clubes | Cheltenham Town x Peterborough United ocorreu na data prevista tanto com duas quanto com três convocações do Peterborough | Remarcação confirmada com três convocados. Com dois, os mesmos jogos oficiais ocorreram na data prevista | A prova controlada de remarcação cobre a liga uruguaia no Restructures. [Remarcações por convocação](#remarcações-por-convocação) |
| Equipe B com a principal em serviço | Inclusão e retirada de Pascal Cygan regravadas durante a Copa de 2002 | Inclusão de Yuma Suzuki regravada durante a Copa da Ásia | A edição também considera a janela de partidas da própria equipe B. [França B](save-format.md#frança-b-no-cm-3968) · [Japão B no Restructures](#convocações-no-restructures) |
| Revisão, desfazer campo e exportação de vários jogadores | Cópia validada com dois jogadores após desfazer um campo | Núcleo validado com três jogadores após desfazer PA. Revisão no Tauri validada com um jogador | [Revisão](save-format.md#revisão-de-alterações-na-v20) · [Ficha no Cruzeiro](#ficha-no-cruzeiro) |

### Empréstimos para a Inglaterra no Restructures

A carreira de 27 de junho de 2026 foi criada no Restructures 26/27 V1.1 com Inglaterra, França e Portugal ativos. O núcleo recusou Lucas Beraldo, brasileiro sem segunda nacionalidade ou licença inglesa registrada, para o Brighton. Na mesma origem, uma exportação emprestou Achraf Hakimi, marroquino com nacionalidade espanhola, do PSG ao Brighton e Evanilson, brasileiro com licença de trabalho inglesa concedida em 2024, do Bournemouth ao Sunderland. Os dois empréstimos venceram em 4 de setembro.

Apenas cinco dos 145 blocos diferiram entre a origem e a exportação, `club.dat`, `staff.dat`, `general.dat`, `player stats.dat` e `contract.dat`. O bloco `transfer.dat` permaneceu idêntico. Os contratos principais continuaram a apontar para os clubes de origem.

O Restructures abriu a cópia e regravou em 27 de agosto. Hakimi e Evanilson já tinham disputado uma partida como titulares na Premier League pelos clubes de destino. Hakimi também jogou duas partidas continentais. A releitura confirmou os vínculos com os dois elencos e a licença inglesa de Evanilson, com o ano de concessão preservado.

A regravação de 8 de setembro confirmou Hakimi de volta ao PSG e Evanilson ao Bournemouth, ambos somente no elenco de origem e com o contrato temporário baixado. O histórico arquivou duas partidas de liga e duas continentais de Hakimi pelo Brighton, além de uma partida de liga de Evanilson pelo Sunderland. Os registros anteriores, as nacionalidades e o ano e país da licença de Evanilson foram preservados. O SHA-256 da origem permaneceu igual.

Na primeira prova, os contadores da temporada permaneceram em zero para Brighton e Sunderland. Depois da correção, outra exportação emprestou Désiré Doué e Lucas Chevalier do PSG ao Crystal Palace em 27 de agosto. Em `transfer.dat`, somente o contador do Crystal Palace mudou, de 0 para 2. O Restructures regravou em 12 de setembro, com ambos de volta ao PSG, uma partida de liga arquivada para cada jogador e o contador do Crystal Palace ainda em 2. [Cotas na Inglaterra](save-format.md#cotas-de-empréstimos-na-inglaterra)

Após a inclusão das cotas por versão, uma exportação separada da carreira de junho emprestou Evanilson do Bournemouth ao Sunderland até 4 de julho. O Restructures abriu a cópia, avançou e regravou em 18 de julho. O save confirmou Evanilson apenas no Bournemouth, o contrato temporário baixado, a licença inglesa preservada e o contador do Sunderland em 1. O SHA-256 da origem permaneceu igual.

### Empréstimos na Libertadores

No Restructures 26/27 V1.1, a carreira de 18 de abril de 2027 já registrava duas partidas de Libertadores pelo Cruzeiro para Matheus Pereira e Cássio. O núcleo exportou Matheus Pereira para o Flamengo e Cássio para o Palmeiras, com as permissões para copas e jogos contra o clube de origem e vencimento em 6 de maio. A comparação encontrou diferenças em seis dos 164 blocos, `club.dat`, `contract.dat`, `general.dat`, `player stats history.tmp`, `player stats.dat` e `staff.dat`. O calendário e o marcador europeu `0` foram preservados.

O jogo regravou a carreira em 1º de maio, após Palmeiras x Rosario Central e Lanús x Flamengo. Os dois contratos principais permaneceram no Cruzeiro e os contratos temporários mantiveram o destino, o prazo e as permissões. Matheus Pereira entrou como suplente contra o Lanús. O histórico preservou sua titularidade, sua entrada como suplente e seus dois gols pelo Cruzeiro na mesma edição. Cássio ainda estava sem partidas pelo Palmeiras.

A regravação de 25 de maio, antes da partida com o Junior, mostrou os dois jogadores apenas no elenco do Cruzeiro, com os contratos temporários baixados e o marcador europeu ainda em `0`. O histórico manteve as duas participações de Matheus Pereira pelo Flamengo, uma como titular e outra como suplente. A passagem de Cássio pelo Palmeiras ficou arquivada com zero partidas. Matheus e Cássio fizeram uma titularidade cada pelo Cruzeiro contra o Independiente Santa Fe após o retorno. Matheus registrou um gol e uma assistência nesse jogo. Os hashes da origem, da exportação e da regravação de 1º de maio permaneceram iguais.

### Inscrições europeias no Restructures

Na carreira de 24 de março de 2027, Quentin Ndjantou, Matvey Safonov e Lucas Digne tinham inscrição europeia `2` pelo PSG. O núcleo agendou para 26 de março a transferência de Ndjantou ao Rennes por £5.000.000 e a de Safonov ao Monaco por £4.000.000. Na mesma cópia, agendou a dispensa de Digne com £500.000 de indenização. Os blocos alterados foram `contract.dat` e `transfer.dat`. A comparação confirmou o SHA-256 da origem e a preservação dos marcadores na exportação.

O Restructures regravou a carreira em 31 de março. Ndjantou apareceu somente no elenco do Rennes e Safonov, somente no do Monaco, ambos com o contrato principal no destino. Os marcadores passaram de `2` para `8` em Ndjantou, com uma entrada como suplente em competição continental pelo PSG, e de `2` para `0` em Safonov, sem partidas continentais na temporada. Digne ficou sem clube e sem contrato, com o marcador em `0`. Suas oito partidas continentais permaneceram no histórico do PSG, assim como a de Ndjantou.

O Rennes enfrentou a Juventus pela Liga Europa nos dias 8 e 15 de abril. A regravação de 18 de abril manteve a inscrição `8` de Ndjantou e registrou uma entrada como suplente pelo Rennes em competição continental. Safonov manteve `0` e registrou duas titularidades na liga pelo Monaco. Digne continuava sem clube, com `0` e um acordo futuro com o Lyon. A regravação de abril substituiu o arquivo intermediário de março após a primeira conferência. O save de origem e a exportação permaneceram com os mesmos hashes.

### Convocações no Restructures

Na carreira do Cruzeiro, o núcleo substituiu Endrick por Kaio Jorge na principal, substituiu Vitor Roque por Da Mata na sub-21 e convocou Japa para a equipe B. A exportação alterou 36 bytes em `staff.dat` e oito em `nat_club.dat`. A comparação confirmou a preservação dos outros 156 blocos. O patch exibiu Kaio Jorge e Da Mata nos respectivos elencos, avançou de 3 a 9 de janeiro de 2027 e regravou o save. A releitura confirmou os cinco vínculos, com 30 convocados na principal, um na B e 30 na sub-21.

Uma segunda exportação retirou Japa da equipe B. O patch abriu a cópia, avançou as mesmas datas e a regravou. A releitura confirmou a equipe B vazia, Japa sem vínculo internacional e as outras duas convocações preservadas.

Com a seleção principal do Japão em serviço na Copa da Ásia, a exportação convocou Yuma Suzuki para a equipe B em 5 de janeiro de 2027. O Restructures avançou até 10 de janeiro e regravou a convocação. A releitura confirmou os mesmos 26 convocados da principal e sua entrada de serviço. A exportação alterou apenas `staff.dat` e `nat_club.dat`. O SHA-256 da origem permaneceu igual.

Na carreira de 24 de março, a principal e a sub-21 estavam protegidas pelas datas de seus compromissos. O CM avançou até 4 de abril e regravou a carreira. Nesse save, o editor permitiu retirar Alexsandro da principal e Ângelo Candido da sub-21. A exportação alterou 28 bytes entre `staff.dat`, `nat_club.dat` e `tactics.dat`, incluindo uma referência de escalação em cada equipe. A carreira avançou até 10 de abril, com uma rodada da Libertadores. A regravação mostrou 29 convocados em cada elenco, ambos os jogadores sem convocação e as contagens de março do Argentinos Juniors preservadas.

Uma cópia binária de 24 de março retirou Brayan Cortés da principal do Chile e zerou as contagens do Argentinos Juniors de 25 e 30 de março. O Restructures disputou os dois amistosos e regravou em 31 de março com 29 convocados. A exportação do núcleo Rust reproduziu essa cópia byte a byte.

Uma segunda exportação do núcleo substituiu Cortés por Sebastián Pérez. O bloco `national_teams.dat` ganhou duas entradas de nove bytes, com um convocado do CD Puerto Montt em cada data. As contagens do Argentinos Juniors de 24 e 29 de março permaneceram em dois, com Ryoga Kida e Franco Vázquez nas respectivas sub-21. Dos blocos do save, somente `staff.dat`, `nat_club.dat` e `national_teams.dat` mudaram. O Restructures abriu a exportação, avançou de 24 de março a 1º de abril de 2027 e regravou a carreira. A releitura confirmou os vínculos dos quatro jogadores e as seis contagens esperadas. O SHA-256 da origem permaneceu `6f2cbc7eaa90dda36a3ffc4bdac4d6fdff7f721bd317cacaa61a250c83cad15b`.

Na mesma origem, outra exportação substituiu Ryoga Kida por Shoei Sasaki na sub-21 do Japão e Franco Vázquez por Pablo Aguiar na sub-21 do Paraguai. Nos dias 24 e 29 de março, as contagens do Argentinos Juniors passaram de dois a zero, as do CD Everton de um a dois e foram criadas duas entradas com um convocado para o Cañuelas FC. As contagens de 25 e 30 de março do Argentinos Juniors, referentes à principal do Chile, permaneceram em um. A comparação encontrou alterações somente em `staff.dat`, `nat_club.dat` e `national_teams.dat`. O Restructures disputou os quatro amistosos da sub-21, regravou a carreira em 31 de março e preservou os quatro vínculos editados e as oito contagens verificadas. O SHA-256 da origem permaneceu igual.

### Remarcações por convocação

Na carreira de 13 de março de 2027, o controle manteve Lucas Agazzi e Juan Pablo Bosca na sub-21 do Uruguai. A exportação retirou os dois e reduziu de três para dois os convocados do Defensor e do Racing em 24 de março. Para criar o mesmo conflito nas duas cópias, a preparação de teste moveu dois jogos oficiais de 17 para 29 de março, data da segunda partida da sub-21. A preparação mudou somente dois bytes de `fixtures_2027.tmp` em cada cópia. As duas entradas diferiam apenas nos 22 bytes da edição de convocação em `staff.dat`, `nat_club.dat` e `national_teams.dat`.

O Restructures 26/27 V1.1 avançou e regravou as duas cópias em 1º de abril. A releitura confirmou a contagem de 29 de março criada pelo jogo e um único resultado para cada confronto em cada cópia.

| Jogo da Liga AUF Uruguaia | Controle com três convocados | Edição com dois convocados |
| --- | --- | --- |
| Central Español x Racing Club de Montevideo | Disputado em 31 de março | Disputado em 29 de março |
| Defensor Sporting x Montevideo City Torque | Disputado em 31 de março | Disputado em 29 de março |

Na simulação da cópia editada, o jogo exibiu um aviso sobre o número de jogadores em uma partida simulada entre Chelsea e PAOK. Após confirmar o aviso, a carreira prosseguiu até a regravação. Os hashes das duas entradas permaneceram iguais após a simulação.

### Prova no Cruzeiro

O seletor do jogo identificou o save como **Restructures 26/27 V1.1**. O Tauri abriu a carreira de 3 de janeiro de 2027 e exportou o nome comum inédito **Kaio Prova**, Portugal como nacionalidade secundária, quatro partidas e dois gols pela seleção. Na temporada atual, a exportação criou as linhas de taça e total oficial com duas titularidades e um gol. A temporada 2023/24 pelo Frosinone passou a exibir 20 titularidades, uma entrada como suplente e sete gols, também no total oficial.

O jogo mostrou o novo nome, os totais internacionais e as duas temporadas editadas. A carreira avançou até 9 de janeiro de 2027 e foi regravada pelo próprio CM. A releitura confirmou também a referência 150 de Portugal. Dos 158 blocos, cinco foram alterados para a prova, `common_names.dat`, `staff.dat`, `index.dat`, `player stats.dat` e `player stats history.tmp`. A comparação verificou todos os blocos e o SHA-256 da origem.

| Arquivo local de referência | SHA-256 |
| --- | --- |
| Save de origem do Cruzeiro | `506efff79e87d077526d0a068863e0b8b5f87c4f63f9d0bccebff757fe30579f` |
| Executável do patch usado na validação | `5d2a789337b94f33bdd1f3bcf1d6b178256cff70845c114aae54c25c8c39e6c` |
| `NickDLL.dll` da instalação de prova | `e85c32ffc606a8b6ee70445b620938199a39fbae6731b009efe24fd1af8f980f` |

### Ficha no Cruzeiro

O núcleo Rust exportou mudanças de três jogadores na carreira de 9 de janeiro de 2027. O Restructures 26/27 V1.1 abriu a cópia, avançou até 24 de janeiro com rodadas do Campeonato Mineiro e regravou a carreira. A comparação entre origem e exportação encontrou mudanças em nove dos 160 blocos, `Preferences.dat`, `contract.dat`, `first_names.dat`, `general.dat`, `index.dat`, `injury.dat`, `player.dat`, `second_names.dat` e `staff.dat`.

- **Kaique Kenji** manteve o nome comum. O jogo exibiu a data de nascimento de 29 de fevereiro de 2004 e a nacionalidade japonesa. A releitura confirmou os nomes inéditos **Álvaro Kenji** e **Takamura Coração**, Brasil como segunda nacionalidade e a restrição à nacionalidade primária ativada.
- **Matheus Pereira** manteve o valor gravado de passe `16`, o lado direito `20`, o pé direito `18`, a resistência `18` e o trabalho em equipe `17`. O valor de passe convertido pelo editor foi de 18 na exportação para 17 na regravação, quando a habilidade atual passou de 138 para 136. O PA voltou a 144 ao desfazer a edição no núcleo e permaneceu com esse valor.
- **Cássio** manteve as quatro listas de preferências, com Corinthians e Cruzeiro entre os clubes favoritos, Atlético Mineiro entre os rejeitados, Leandro Souza como pessoa favorita e Kaique Kenji entre as pessoas rejeitadas. A camisa 49, o status de rodízio, a disponibilidade para empréstimo e o profissionalismo 17 persistiram. O contrato de tempo integral conservou o salário semanal bruto de £1.800, os bônus de £101, £102 e £150, a cláusula de não promoção com valor bruto de £1.600.000 e o término em 31 de maio de 2028. Nesta instalação, o jogo exibiu £4.500 de salário e £4.000.000 para a cláusula.

Na abertura, Cássio apareceu com moral excelente, condição de 61%, jogo de mãos 18 e reflexos 19. Uma segunda abertura com uma cópia de controle confirmou a leitura da tela. Com CA 140 e aptidão 20 para goleiro, alterar apenas o byte 42 de `15` para `−37` fez a ficha exibir 10 em amarelo, enquanto a exportação exibiu 18 em laranja. Uma regravação da exportação em 9 de janeiro preservou CA 140 e os bytes `15` e `21` de jogo de mãos e reflexos. Na regravação após simular até 24 de janeiro, a CA passou a 128 e esses bytes ficaram em `3` e `−3`. A reputação mundial também mudou.

A exportação guardava condição base de 82% e ritmo de 75%. Após a simulação, o jogo gravou moral 15, condição base de 93,97% e ritmo de 98,39%.

### Escalas na ficha do Cruzeiro

Em 9 de janeiro de 2027, o núcleo exportou uma cópia com aptidão 14 para goleiro em Cássio. A comparação integral encontrou apenas cinco bytes alterados em `player.dat`, nos campos de aptidão para goleiro, cruzamento, decisão, um contra um e pênaltis. A segunda cópia mudou apenas a aptidão para 13.

| Campo | Byte no registro | Valor bruto nas duas cópias | Ficha com aptidão 13 | Ficha com aptidão 14 |
| --- | --- | --- | --- | --- |
| Cruzamento | 35 | 2 | 16 | 16 |
| Decisão | 36 | 9 | 17 | 17 |
| Um contra um | 53 | 2 | 8 | 16 |
| Pênaltis | 56 | 9 | 17 | 17 |

O jogo abriu as duas cópias. Na carreira com aptidão 14, o Cruzeiro jogou contra Aymorés e Atlético Mineiro. O jogo avançou até 14 de janeiro e regravou a carreira. A releitura confirmou a aptidão 14 e os quatro bytes editados. A CA mudou de 140 para 138. Com essa CA, o editor calculou cruzamento 15, decisão 16, um contra um 15 e pênaltis 16.

### Lesão no Cruzeiro

Em 24 de janeiro de 2027, Matheus Pereira tinha oito dias até treino leve e 22 até recuperação completa. O Tauri exportou a redução para um e três dias. A comparação dos arquivos encontrou mudanças apenas em `injury.dat`. O jogo abriu a cópia e exibiu a lesão na virilha com treino leve. Em 28 de janeiro, após uma partida da Série A, a ficha mostrou **Nenhuma** e **Treino completo**. A releitura do save gravado pelo jogo confirmou a referência ativa em `−1`. A lesão de tipo `35`, com data de 12 de janeiro e as durações totais editadas de 14 e 12 dias, ficou em `injury_history.tmp`.

### Arremessos laterais no Arsenal

Em 14 de julho de 2001, o núcleo exportou uma cópia que mudou apenas o byte 65 nos registros de Robert Pires (de −38 para −30) e Ashley Cole (de −16 para 25). O CM 3.9.68 abriu a cópia, avançou até 25 de julho e regravou em outro arquivo. A releitura confirmou −30 em Pires, com CA 175. Em Cole, o jogo gravou 21 e a CA passou de 160 para 162.

O Tauri abriu a regravação pelo seletor nativo. A ficha mostrou −30 em Pires, a revisão exibiu a troca para −31 e a nova exportação alterou apenas o byte 65 do registro de Pires. O SHA-256 do save regravado pelo CM foi conferido antes e depois da exportação.

### Suspensões no Restructures

No save de 28 de janeiro de 2027, Nicolás Aedo, do Audax Italiano, tinha uma suspensão chilena de quatro jogos com um já cumprido. O editor reduziu o total para dois e preservou o jogo cumprido. Na mesma exportação, a suspensão de Nico Schlotterbeck, do Borussia Dortmund, foi reduzida de dois jogos para um. A comparação integral encontrou dois bytes diferentes, ambos no campo de total em `discipline.dat`.

O Restructures 26/27 V1.1 abriu a cópia e mostrou a Aedo um jogo restante por cartão vermelho. Em 10 de fevereiro, a ficha mostrou **Nenhuma** em suspensões. O save regravado pelo próprio jogo deixou de listar a pena como ativa e vinculou ao jogador um registro em `ban_history.tmp` com dois jogos previstos e dois cumpridos. O save também preservou o novo total de um jogo para Schlotterbeck, cuja suspensão seguia ativa sem jogos cumpridos nessa data.

Para a prova por dias, uma cópia de teste de 28 de janeiro recebeu uma suspensão de 30 dias para Aedo, com início em 20 de janeiro. O editor reduziu o total para 12 dias. Na abertura, o jogo mostrou **Suspensão Chilena de 4 dias (Cartão vermelho)**. Depois de avançar até 7 de fevereiro, o jogo regravou a carreira sem a suspensão ativa e com um novo nó em `ban_history.tmp` ligado ao jogador. O nó preservou o início em 20 de janeiro, o órgão 47 e a duração de 12 dias.

### Arremessos laterais no Cruzeiro

A mesma exportação da prova por dias mudou o byte 65 do registro de Cássio de −55 para −20. A comparação integral encontrou apenas dois bytes alterados, o total de dias em `discipline.dat` e o atributo em `player.dat`. Depois de avançar de 28 de janeiro a 7 de fevereiro, a releitura do save gravado pelo jogo confirmou −20 no registro de Cássio, com CA 128.

### Transferência para o Flamengo

Em 7 de fevereiro de 2027, o núcleo agendou a transferência de Wanderson do Cruzeiro para o Flamengo em 9 de fevereiro. O acordo usou taxa bruta de £6.000.000 e contrato de tempo integral por £15.000 semanais até 31 de dezembro de 2029. A comparação dos blocos da exportação apontou mudanças em `contract.dat` e `transfer.dat`. A ficha no Restructures exibiu o clube e a data do acordo.

A carreira avançou até 24 de fevereiro e foi regravada pelo jogo. A releitura encontrou apenas uma posição de Wanderson entre os elencos, no Flamengo. O contrato principal tinha início em 9 de fevereiro e manteve os termos preparados. O registro de transferência concluída e a receita do Cruzeiro guardaram £6.000.000. O histórico de Wanderson pelo Cruzeiro preservou duas titularidades, duas entradas como suplente e três assistências na liga. Os contadores da temporada pelo Flamengo registraram três entradas na liga e uma em competição continental.

A exportação com as posições nativas da data de controle e do vínculo contratual recriou o mesmo acordo a partir do save de 7 de fevereiro. Entre os blocos da primeira exportação e os da corrigida, apenas `contract.dat` mudou. O Restructures abriu a nova cópia, concluiu o acordo em 9 de fevereiro e regravou a carreira em 25 de fevereiro. Wanderson estava somente no elenco do Flamengo, com salário semanal bruto de £15.000, vencimento em 31 de dezembro de 2029, uma participação na liga e uma continental. O histórico preservou as quatro participações e três assistências na liga pelo Cruzeiro. O histórico de transferências registrou £6.000.000, com o mesmo valor na receita do Cruzeiro e na despesa do Flamengo. O SHA-256 da origem permaneceu igual.

### Empréstimo e dispensa no Cruzeiro

Em 24 de fevereiro de 2027, o núcleo exportou o empréstimo de Japa do Cruzeiro ao América-MG até 18 de março, com contribuição semanal de £800, e agendou a dispensa de Léo Aragão com indenização de £30.000. A comparação dos blocos da exportação encontrou mudanças em `club.dat`, `contract.dat`, `general.dat`, `player stats history.tmp`, `player stats.dat`, `staff.dat` e `transfer.dat`. O SHA-256 do save de origem coincidiu antes e depois da exportação.

- **Japa** manteve o contrato principal de £2.000 por semana no Cruzeiro, até 31 de dezembro de 2030. Na regravação de 2 de março, o América-MG era seu clube atual e havia uma vaga em cada elenco. O contrato temporário preservou o prazo e a contribuição. A regravação de 24 de março confirmou Japa apenas no Cruzeiro, com a referência temporária em −1. As três entradas na liga pelo Cruzeiro permaneceram no histórico. O jogo registrou separadamente a passagem pelo América-MG, com zero partidas.
- **Léo Aragão** saiu do elenco do Cruzeiro e assinou com o Águia de Marabá em 26 de fevereiro. A regravação de 2 de março confirmou o novo contrato, uma única vaga de elenco no Águia e uma linha sem clube no histórico depois do vínculo com o Cruzeiro.

Em uma segunda execução, a exportação de 24 de fevereiro foi comparada com uma cópia de controle que diferia em dois bytes da indenização em `transfer.dat`, reduzida de £30.000 para £0. O Restructures abriu as duas cópias e as regravou à tarde em 27 de fevereiro. Léo Aragão constava sem clube nas duas regravações. O saldo do Cruzeiro passou de £15.463.007 no controle a £15.433.007 na cópia com indenização. Os dois acumuladores de despesa passaram de £745.865 para £775.865 e de £1.942.296 para £1.972.296. Essas foram as únicas diferenças no registro financeiro do Cruzeiro. O SHA-256 da exportação original permaneceu igual.

Na regravação de 2 de março, duas exportações independentes editaram o contrato temporário de Japa. A solicitação de retorno para 3 de março alterou dois bytes em `contract.dat`. Em 6 de março, Japa já constava apenas no elenco do Cruzeiro, com o contrato principal de £2.000 por semana até dezembro de 2030. O CM baixou o vínculo temporário e manteve as três partidas de liga pelo Cruzeiro no histórico, com a passagem pelo América-MG arquivada separadamente.

A prorrogação de 18 para 28 de março alterou um byte no mesmo contrato. A regravação de 20 de março confirmou o empréstimo ainda ativo, com o América-MG como clube atual, uma vaga em cada elenco, o novo prazo e a contribuição semanal de £800. Em 1º de abril, Japa já estava apenas no elenco do Cruzeiro, o vínculo temporário era −1 e o contrato principal manteve referência, salário e vencimento. O histórico preservou as três entradas na liga pelo Cruzeiro e arquivou separadamente o empréstimo, com zero partidas pelo América-MG.

## v1.0.0

O pacote v1.0.0 contém a consulta de clubes, elencos e jogadores, a edição de CA e PA, a revisão das mudanças e a exportação para um novo arquivo. Saves compactados são detectados na abertura. O app orienta a desativar a compactação nas opções do CM e salvar outra cópia pelo jogo.

### Testes de formato e exportação

| Amostra | Resultado |
| --- | --- |
| Cruzeiro, CM 26/27 V1.1, executável da linha 3.9.68 | Leitura de 158 blocos e 32 jogadores no clube. O CM carregou a cópia exportada e avançou de 3 a 5 de janeiro de 2027. O save gravado pelo próprio jogo após o avanço manteve Cássio em CA 141 e PA 143. |
| Cópia exportada do Cruzeiro | Uma comparação independente em Node.js verificou todos os 207.912.264 bytes. Somente as posições 28.717.026 e 28.717.028 mudaram. O SHA-256 do original permaneceu igual. |
| Arsenal, CM 3.9.68 oficial | Save novo com 107 blocos e 47 jogadores no Arsenal. A exportação alterou um único byte para subir o PA de Robert Pires de 182 para 190. O jogo carregou a cópia, avançou de 14 a 18 de julho de 2001 e gravou outro save com CA 175 e PA 190. |
| Save compactado local do GS Mod 2020 | A CLI detectou o marcador de compactação e orientou a gerar um save descompactado. |
| Save descompactado local do GS Mod 2020 | A CLI encontrou 22 jogadores no Cruzeiro. Três vínculos duplicados no save são tratados como registros de consulta. |
| Amostras sintéticas | Cobertura de truncamento, marcador incompatível, blocos fora dos limites e sobrepostos, tamanho de registro inválido, referências ausentes, vínculos ambíguos, exportação sem sobrescrita e recuperação após falha. |

O instalador NSIS foi executado em uma pasta isolada neste Windows, com um perfil novo do WebView2. O teste com Playwright usou o app instalado e os comandos reais de leitura, busca, edição e exportação do Tauri. Também cobriu o cancelamento e o descarte na troca de save e a preservação das alterações após uma falha de abertura. Foram fornecidos caminhos de teste no lugar dos seletores do Windows. Em uma execução separada do binário final, o seletor nativo abriu o save oficial do Arsenal e o editor exibiu a lista de clubes.

O teste no CM 26/27 V1.1 usou um diretório temporário curto. Em uma tentativa inicial com caminho mais longo, o jogo retornou o erro `Setup.cpp 9090`. Com o diretório curto, o jogo carregou tanto uma cópia idêntica do original quanto a cópia editada.

Para o cenário oficial, o SHA-256 do executável GDI e dos 106 arquivos de `Data/` conferiu com o manifesto público da instalação limpa de 3.9.68. [Manifesto da instalação oficial](https://github.com/maxevans60/cm0102-bosman-edition/blob/main/tools/clean_files/manifest.tsv)

### Checklist de lançamento

- [x] Compilar o núcleo e o frontend no Windows.
- [x] Gerar pacote NSIS x64.
- [x] Instalar no Windows local e testar o fluxo do editor no WebView2.
- [x] Abrir um save no editor pelo seletor nativo do Windows.
- [x] Carregar a cópia exportada do Cruzeiro no CM e avançar a carreira pelo menos um dia.
- [x] Repetir leitura, edição, carregamento e avanço com um save criado no 3.9.68 sem patch de comunidade.

CA e PA são valores internos do save. Para confirmar a persistência num teste do jogo, salve a carreira carregada com outro nome e compare os valores pela CLI.

### Verificação opcional em um Windows limpo

Use uma VM Windows x64 recém-configurada ou uma sessão nova do Windows Sandbox. No computador que contém o projeto e as amostras de validação, gere o arquivo de sessão e um manifesto com os hashes.

```powershell
$arquivoWsb = .\tools\prepare-clean-windows-test.ps1
```

O script usa a versão configurada no Tauri. Para repetir a prova da v1.0.0, passe `-Version 1.0.0`. Abra o arquivo `.wsb` devolvido pelo script. Em uma VM, transfira os dois arquivos de `entrada/` para o sistema convidado. O Windows Sandbox monta somente as pastas desta execução, com a entrada em modo somente leitura. [Configuração do Windows Sandbox](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-configure-using-wsb-file)

1. Copie `arsenal.sav` para a área de trabalho do convidado. Execute `instalador.exe`, conclua a instalação e abra o editor instalado.
2. Pelo botão **Abrir save**, selecione a cópia de `arsenal.sav`. Procure **Arsenal** e abra **Robert Pires** no elenco. Confira CA **175** e PA **182**.
3. Altere o PA para **190** e prepare a alteração. Na v3.0, prepare também a mudança da reputação do Arsenal de **9.000** para **9.050** em **Identidade e vínculos**. Confira na revisão todas as alterações preparadas e exporte para um novo arquivo `arsenal-editado.sav` na área de trabalho.
4. Reabra a cópia pelo seletor nativo e confira CA **175**, PA **190** e, na v3.0, reputação **9.050**. Reabra o original e confira PA **182** e, na v3.0, reputação **9.000**. Copie o arquivo editado para `C:\CMTestResults` antes de encerrar o Windows Sandbox. Em uma VM, transfira o arquivo para a pasta `resultado/` da execução.
5. No host, execute a verificação informando o arquivo `.wsb` ou a pasta da sessão. Registre a versão do Windows convidado e o resultado da instalação. O comando confere a versão do pacote e os hashes do instalador, da amostra e da exportação devolvida. Arquivos ausentes ou divergentes interrompem a verificação com erro.

```powershell
.\tools\prepare-clean-windows-test.ps1 -VerifySession $arquivoWsb
```

O resultado esperado é `True`. As referências foram comparadas byte a byte com o original. A prova da v3.0 usa a exportação conjunta feita no aplicativo instalado em Windows local. [Validação da prévia v3.0](#v300-beta1)
