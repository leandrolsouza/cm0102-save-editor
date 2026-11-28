# Validação de versões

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
.\tools\prepare-clean-windows-test.ps1
```

O script usa a versão configurada no Tauri. Para repetir a prova da v1.0.0, passe `-Version 1.0.0`. Abra o arquivo `.wsb` devolvido pelo script. Em uma VM, transfira os dois arquivos de `entrada/` para o sistema convidado. O Windows Sandbox monta somente as pastas desta execução, com a entrada em modo somente leitura. [Configuração do Windows Sandbox](https://learn.microsoft.com/en-us/windows/security/application-security/application-isolation/windows-sandbox/windows-sandbox-configure-using-wsb-file)

1. Copie `arsenal.sav` para a área de trabalho do convidado. Execute `instalador.exe`, conclua a instalação e abra o editor instalado.
2. Pelo botão **Abrir save**, selecione a cópia de `arsenal.sav`. Procure **Arsenal** e abra **Robert Pires** no elenco. Confira CA **175** e PA **182**.
3. Altere o PA para **190**, prepare a alteração e confira a revisão. Exporte para um novo arquivo `arsenal-editado.sav` na área de trabalho.
4. Reabra a cópia pelo seletor nativo e confira CA **175** e PA **190**. Reabra o original e confira PA **182**. Copie o arquivo editado para `C:\CMTestResults` antes de encerrar o Windows Sandbox. Em uma VM, transfira o arquivo para a pasta `resultado/` da execução.
5. No host, na pasta que contém o arquivo `.wsb`, confirme a exportação e registre a versão do Windows convidado e o resultado da instalação.

```powershell
$referencia = Get-Content .\referencia.json -Raw | ConvertFrom-Json
(Get-FileHash .\resultado\arsenal-editado.sav).Hash -eq $referencia.exportacaoEsperadaSha256
```

O resultado esperado é `True`. A referência é a cópia do Arsenal que já foi comparada byte a byte com o original e carregada no CM 3.9.68.
