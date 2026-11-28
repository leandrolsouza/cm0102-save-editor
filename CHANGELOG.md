# Notas de versão

## 2.0.0

- A ficha do jogador reúne edições de identidade, atributos, posições, preferências, condição física, status no elenco, contrato, histórico e seleção.
- A edição de contrato inclui salários, datas, bônus e cláusulas, além de transferência agendada, empréstimo, retorno e dispensa nos cenários compatíveis.
- O histórico permite editar registros de clubes e totais pela seleção. A ficha permite convocar e retirar jogadores nas categorias compatíveis.
- A revisão mostra os valores antigos e novos por jogador, permite desfazer alterações individuais e exporta edições de vários jogadores na mesma cópia.
- O formulário e a revisão da dispensa informam que a direção do clube pode vetar a saída quando o CM processa a fila.
- O pacote local para Windows x64 foi validado com saves do CM 3.9.68 oficial e do Restructures 26/27 V1.1. [Matriz de compatibilidade](docs/release-validation.md#matriz-de-compatibilidade)

## 2.0.0-beta.4

- Edição de convocações da sub-21 quando o save registra a data da partida da própria categoria na ficha da seleção.
- A ficha informa que o CM decide sobre a licença de trabalho ao processar uma transferência agendada.
- A validação de empréstimo para a Inglaterra esclarece quando é necessário ter licença e contrato em outro clube inglês.
- Novos empréstimos permitem indicar se o jogador pode disputar jogos de copa e enfrentar o clube de origem. A ficha mostra as condições gravadas em empréstimos em curso.

## 2.0.0-beta.3

- Convocação e retirada durante janelas reconhecidas de partidas, com atualização das contagens por clube para os jogos pendentes.
- Convocação e retirada na equipe B enquanto a principal está em serviço, respeitando a janela de partidas da própria equipe B.
- Criação de empréstimos para jogadores estrangeiros com destino a clubes da Argentina quando a liga argentina está ativa no save.
- Criação de empréstimos para clubes ingleses quando a nacionalidade do jogador o dispensa de licença de trabalho.
- Criação de empréstimos entre clubes ingleses para jogadores com licença de trabalho já concedida.
- A revisão permite desfazer a data de nascimento e alterações de nacionalidade que preservam a admissão do empréstimo pendente.
- Atualização do contador da temporada ao exportar empréstimos para clubes ingleses, inclusive em edições em lote.
- Validação das cotas inglesas e da restrição entre clubes da primeira divisão conforme a versão indicada no save.
- Validação da janela de início de empréstimos na Inglaterra no CM 3.9.68 oficial e no Restructures 26/27 V1.1.
- Consulta do salário e do vencimento do novo contrato nas transferências acertadas, inclusive em cópias anteriores do editor.
- Correção da posição do identificador que vincula o contrato à transferência em novas exportações.
- Atualização do marcador de inscrição europeia ao criar um empréstimo, seguindo a transição que o jogo usa no retorno.
- Alocação do jogador emprestado no elenco principal do destino, preservando seu vínculo com a seleção.
- Leitura da temporada gravada nas divisões argentinas ao arquivar estatísticas de um jogador emprestado.

## 2.0.0-beta.2

- Convocação e retirada na seleção principal, na equipe B e na sub-21, com limites por categoria e vagas compartilhadas entre principal e B.
- Proteção das convocações enquanto a seleção está em serviço ou dentro da janela de partidas já processadas pelo jogo.
- Validação dos três elencos no CM 3.9.68 e no Restructures 26/27 V1.1, incluindo a limpeza da escalação ao retirar um jogador.

## 2.0.0-beta.1

- Ficha do jogador organizada por seções, com validação junto aos campos.
- Edição de nomes, data de nascimento, nacionalidades, restrição à nacionalidade primária, CA, PA, atributos e preferências. Arremessos laterais usam o valor interno.
- Edição de moral, condição, ritmo de jogo, recuperação de lesão, suspensões ativas e estado no elenco.
- Edição de termos do contrato e do término de períodos de teste. Agendamento de transferências e dispensas e edição de empréstimos para destinos compatíveis.
- Arquivamento das estatísticas pelo clube de origem ao criar um empréstimo durante a temporada.
- Edição do histórico arquivado, dos contadores da temporada atual e dos totais pela seleção. Convocação para o elenco principal em situações reconhecidas.
- Atualização dos acumulados de liga pelo clube atual ao editar participações e gols no histórico.
- Revisão com valores anteriores e novos, opção de desfazer por campo e exportação conjunta de edições de vários jogadores.

Os campos disponíveis e os cenários testados em cada versão do jogo estão na [matriz de compatibilidade](docs/release-validation.md#matriz-de-compatibilidade).

## 1.0.0

- Editor desktop para Windows x64 com instalador NSIS e interface em português.
- Abertura de saves descompactados, busca de clubes e jogadores e consulta de elencos.
- Edição de habilidade atual (CA) e potencial (PA), com revisão dos valores antes e depois.
- Exportação de uma cópia verificada, com proteção contra sobrescrita.
- Detecção de saves compactados com instruções para criar uma cópia descompactada no CM.

Consulte a [validação da versão](docs/release-validation.md) para ver as configurações testadas.
