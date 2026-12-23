import { boundText, copy, displayDate, displayInteger, displayMoney, displayNumber } from "./profile-copy";

// The core uses these labels in its CLI and diagnostics. Translate only editor-owned text
// in the relevant fields. Names of clubs, people, places and competitions are save data.
const english: Readonly<Record<string, string>> = {
  "Cotas por país nesta temporada": "Country quotas this season",
  "Vaga na preliminar": "Qualifying place",
  "Vaga direta": "Direct entry",
  "Critérios de desempate": "Tiebreakers",
  "Saldo de gols": "Goal difference",
  "Gols marcados": "Goals scored",
  "Vitórias": "Wins",
  "Participantes da final": "Final participants",
  "Rebaixamento e acesso": "Relegation and promotion",
  "Desconto de pontos": "Points deduction",
  "Troca de grupo": "Group swap",
  "Data da partida": "Fixture date",
  "Melhor colocação": "Best finish",
  "Pior colocação": "Worst finish",
  "Ano da melhor colocação geral": "Year of best ever finish",
  "Ano da pior colocação geral": "Year of worst ever finish",
  "Competição da melhor colocação geral": "Competition of best ever finish",
  "Competição da pior colocação geral": "Competition of worst ever finish",
  "Maior média de público": "Highest average attendance",
  "Média de público da temporada": "Average attendance this season",
  "Maior público": "Highest attendance",
  "Menor público": "Lowest attendance",
  "Gastos em transferências": "Transfer spending",
  "Receitas em transferências": "Transfer income",
  "Ano da maior média de público": "Year of highest average attendance",
  "Ano do recorde de gastos em transferências": "Year of record transfer spending",
  "Ano do recorde de receitas em transferências": "Year of record transfer income",
  "Maior receita de bilheteria": "Highest gate receipts",
  "Maior vitória": "Biggest win",
  "Maior vitória no campeonato": "Biggest league win",
  "Maior derrota": "Biggest defeat",
  "Jogo com mais gols": "Highest-scoring match",
  "Jogo com mais gols no campeonato": "Highest-scoring league match",
  "Vitórias seguidas": "Consecutive wins",
  "Derrotas seguidas": "Consecutive defeats",
  "Jogos sem perder": "Unbeaten run",
  "Jogos sem ganhar": "Winless run",
  "Artilharia": "Most goals",
  "Artilharia no campeonato": "Most league goals",
  "Mais gols em uma partida": "Most goals in a match",
  "Mais assistências": "Most assists",
  "Mais prêmios de melhor em campo": "Most player-of-the-match awards",
  "Mais jogos no campeonato pelo clube": "Most league appearances for the club",
  "Mais gols no campeonato pelo clube": "Most league goals for the club",
  "Pior disciplina · Amarelos": "Worst discipline · Yellow cards",
  "Pior disciplina · Vermelhos": "Worst discipline · Red cards",
  "Pior disciplina": "Worst discipline",
  "Melhor nota média": "Highest average rating",
  "Maior compra": "Record transfer in",
  "Maior venda": "Record transfer out",
  "Jogador mais jovem": "Youngest player",
  "Jogador mais velho": "Oldest player",
  "Saldo (£)": "Balance (£)",
  "Reputação": "Reputation",
  "Estatuto profissional": "Professional status",
  "Intervenção dos credores": "Administration",
  "Estável": "Stable",
  "Insegura": "Insecure",
  "Endividada": "In debt",
  "Falida": "Insolvent",
  "Ativa": "In administration",
  "Encerrada pelo jogo": "Ended by the game",
  "Sem intervenção": "Not in administration",
  "Indefinido": "Unknown",
  "Objetivo indisponível": "Objective unavailable",
  "0,25% a receber": "0.25% receivable",
  "Sem juros": "No interest",
  "1,20% a pagar": "1.20% payable",
  "1,80% a pagar": "1.80% payable",
  "2,40% a pagar": "2.40% payable",
  "Sucesso continental e ótima colocação": "Continental success and a high league finish",
  "Sucesso em todas as áreas": "Success in all competitions",
  "Conseguir o acesso": "Win promotion",
  "Chegar aos playoffs": "Reach the play-offs",
  "Obter uma boa colocação": "Finish in a strong position",
  "Ficar longe do rebaixamento": "Stay clear of relegation",
  "Evitar o rebaixamento": "Avoid relegation",
  "Colocação esperada pela diretoria": "Board’s target position",
  "Carnês vendidos": "Season tickets sold",
  "Estádio principal": "Main stadium",
  "Estádio principal próprio": "Owns main stadium",
  "Estádio alternativo": "Alternative stadium",
  "Capacidade": "Capacity",
  "Assentos": "Seats",
  "Capacidade de expansão": "Expansion capacity",
  "Cidade do estádio": "Stadium city",
  "Estádio coberto": "Covered stadium",
  "Aquecimento do gramado": "Undersoil heating",
  "Estádio próximo": "Nearby stadium",
  "O CM 3.9.68 usa este nome completo em referências internas.": "CM 3.9.68 uses this full name in internal references.",
  "O Restructures usa este nome completo no catálogo da instalação.": "Restructures uses this full name in its installation catalogue.",
  "Selecione a pasta do jogo para verificar se este nome completo pode ser editado.": "Select the game folder to check whether this full name can be edited.",
  "Nome completo": "Full name",
  "Nome curto": "Short name",
  "Apelido": "Nickname",
  "Ano de fundação": "Year founded",
  "Principal · texto": "Home · text",
  "Principal · fundo": "Home · background",
  "Visitante · texto": "Away · text",
  "Visitante · fundo": "Away · background",
  "Terceiro · texto": "Third kit · text",
  "Terceiro · fundo": "Third kit · background",
  "Favorito": "Favourite",
  "Rejeitado": "Disliked",
  "Dia preferido para jogos em casa": "Preferred home match day",
  "Público médio": "Average attendance",
  "Público mínimo": "Minimum attendance",
  "Público máximo": "Maximum attendance",
  "Instalações de treino e da base": "Training and youth facilities",
  "Proporção de carnês na bilheteria (%)": "Season ticket share of gate receipts (%)",
  "Ajuste da verba de transferências (£)": "Transfer budget adjustment (£)",
  "Horizonte da folha na verba de transferências (semanas)": "Transfer budget payroll horizon (weeks)",
  "Verba de transferências estimada (£)": "Estimated transfer budget (£)",
  "Verba com alterações pendentes (£)": "Transfer budget with pending edits (£)",
  "Ações em bolsa": "Publicly listed",
  "Objetivo da temporada": "Season objective",
  "Meta de melhorar as finanças": "Improve the club’s finances",
  "Maior salário registrado (£/semana)": "Highest recorded wage (£/week)",
  "Limite salarial registrado da comissão (£/semana)": "Recorded staff wage limit (£/week)",
  "Divisão anterior": "Previous division",
  "Colocação anterior": "Previous position",
  "Bilheteria": "Gate receipts",
  "Carnês da temporada": "Season ticket revenue",
  "Direitos de TV": "TV rights",
  "Merchandising": "Merchandising",
  "Venda de jogadores": "Player sales",
  "Premiações": "Prize money",
  "Investimentos": "Investment",
  "Juros recebidos": "Interest received",
  "Outras receitas": "Other income",
  "Salários pagos": "Wages paid",
  "Bônus pagos": "Bonuses paid",
  "Luvas": "Signing-on fees",
  "Dividendos": "Dividends",
  "Compra de jogadores": "Player purchases",
  "Manutenção do estádio": "Stadium maintenance",
  "Multas da liga": "League fines",
  "Juros pagos": "Interest paid",
  "Outras despesas": "Other expenses",
  "Salário": "Wage",
  "Fim do contrato": "Contract end",
  "Treinador": "Manager",
  "Treinador principal": "Manager",
  "Físico": "Fitness-based",
  "Geral": "General",
  "Técnico": "Technique-based",
  "Auxiliar técnico": "Assistant manager",
  "Preparadores físicos": "Coaches",
  "Preparador físico": "Coach",
  "Olheiros": "Scouts",
  "Olheiro": "Scout",
  "Fisioterapeutas": "Physiotherapists",
  "Fisioterapeuta": "Physiotherapist",
  "Os dois clubes registram a rivalidade.": "Both clubs list the rivalry.",
  "Apenas este clube registra a rivalidade.": "Only this club lists the rivalry.",
  "A propriedade corresponde ao vínculo deste clube com o estádio principal.": "Ownership refers to this club’s link to the main stadium.",
  "O jogo aplica a preferência aos jogos em casa da liga ao avaliar o calendário, conforme a disponibilidade da data. Partidas já avaliadas mantêm o agendamento ao exportar.": "The game uses this preference when scheduling home league fixtures, subject to date availability. Export keeps dates the game has already assessed.",
  "O jogo usa esta opção ao calcular dividendos e ao processar eventos financeiros.": "The game uses this option to calculate dividends and process financial events.",
  "De 0 a 87,5%. O jogo desconta essa proporção da receita de bilheteria nos jogos em casa da divisão do clube.": "From 0 to 87.5%. The game deducts this share from gate receipts at home matches in the club’s division.",
  "O jogo pode recalcular esta posição ao definir as metas da temporada.": "The game may recalculate this position when setting season objectives.",
  "O acumulador da temporada não confere com a média gravada.": "The season total does not match the saved average.",
  "O jogo atualiza a marca conforme a classificação.": "The game updates the record as the standings change.",
  "O calendário considera a ligação nos dois sentidos.": "The scheduling system treats the link as reciprocal.",
  "País": "Country",
  "Preço-base do carnê (£/unidade)": "Base season ticket price (£ each)",
  "Preço-base do ingresso": "Base match ticket price",
  "Total a pagar (£)": "Total payable (£)",
  "Total a receber (£)": "Total receivable (£)",
  "A pagar no próximo fechamento (£)": "Payable at next month end (£)",
  "Mês previsto do próximo pagamento de parcelas": "Expected month of next instalment settlement",
  "A receber no próximo fechamento (£)": "Receivable at next month end (£)",
  "Reserva líquida das parcelas (£)": "Net instalment reserve (£)",
  "Valor do crédito (£)": "Credit amount (£)",
  "O crédito é somado ao saldo e a Investimentos no mês e na temporada atuais.": "The credit is added to the balance and to Investment for the current month and season.",
  "Valor da parcela mensal (£)": "Monthly instalment amount (£)",
  "A receber de": "Receivable from",
  "A pagar a": "Payable to",
  "Parcelas mensais restantes": "Monthly instalments remaining",
  "Equipe vinculada": "Linked team",
  "Clube principal": "Parent club",
  "Troca de divisão": "Division swap",
  "Inscrição no estadual da próxima temporada": "State league registration for next season",
  "Troca de estadual para a próxima temporada": "State league swap for next season",
  "Mudança de cargo": "Role change",
  "Vaga livre": "Vacancy",
  "Troca na diretoria": "Board swap",
  "Troca de cargos": "Role swap",
  "Remoção de pódio": "Top-three removal",
  "Pódio": "Top three",
  "Sem registro": "No record",
  "Divisão atual": "Current division",
  "Competição secundária cadastrada": "Registered secondary competition",
  "Temporada da divisão": "Division season",
  "Calendário da fase regular": "Regular season fixtures",
  "Calendário da divisão": "Division fixtures",
  "Grupos de acesso": "Promotion groups",
  "Final da divisão": "Division final",
  "Playoffs de acesso": "Promotion play-offs",
  "Calendário do grupo inicial": "Initial group fixtures",
  "Calendário do grupo": "Group fixtures",
  "Calendário da primeira fase": "First phase fixtures",
  "Calendário da segunda fase": "Second phase fixtures",
  "Calendário do grupo · primeira fase": "Group fixtures · First phase",
  "Calendário do grupo · segunda fase": "Group fixtures · Second phase",
  "Calendário da fase de liga": "League phase fixtures",
  "Nenhum clube da divisão vizinha tem um calendário compatível para a troca.": "No club in the adjacent division has a schedule compatible with the swap.",
  "Campanha acumulada": "Overall record",
  "Campanha na segunda fase": "Second phase record",
  "Campanha na primeira fase": "First phase record",
  "Campanha no grupo · segunda fase": "Group record · Second phase",
  "Campanha no grupo · primeira fase": "Group record · First phase",
  "Campanha no grupo": "Group record",
  "Campanha na fase regular": "Regular season record",
  "Campanha no campeonato": "League record",
  "Campanha em casa": "Home record",
  "Campanha fora de casa": "Away record",
  "Posição na tabela acumulada": "Overall table position",
  "Posição no grupo": "Group position",
  "Posição na fase": "Phase position",
  "Posição na fase regular": "Regular season position",
  "Posição no campeonato": "League position",
  "Situação financeira": "Financial status",
  "Taxa de juros mensal pelo saldo atual": "Monthly interest rate on current balance",
  "Juros mensais estimados pelo saldo atual (£)": "Estimated monthly interest on current balance (£)",
  "Folha salarial gravada (£/semana)": "Recorded wage bill (£/week)",
  "Salários contratuais do elenco (£/semana)": "Contracted squad wages (£/week)",
  "Variação dos salários preparados do elenco (£/semana)": "Staged squad wage change (£/week)",
  "Salários de preparadores, olheiros e fisioterapeutas (£/semana)": "Coach, scout and physiotherapist wages (£/week)",
  "Variação dos salários preparados da comissão (£/semana)": "Staged staff wage change (£/week)",
  "Presidente": "Chairman",
  "Diretores": "Directors",
  "Diretor": "Director",
  "Vice": "Runner-up",
  "Data": "Date",
  "Adversário": "Opponent",
  "Jogador": "Player",
  "Partidas": "Appearances",
  "Outro clube": "Other club",
  "Valor no save": "Value in save",
  "Início": "Start",
  "Fim": "End",
  "Nenhum": "None",
  "Nenhuma": "None",
  "Não": "No",
  "Sim": "Yes",
  "Profissional": "Professional",
  "Semiprofissional": "Semi-professional",
  "Amador": "Amateur",
  "Sem preferência": "No preference",
  "Segunda-feira": "Monday",
  "Terça-feira": "Tuesday",
  "Quarta-feira": "Wednesday",
  "Quinta-feira": "Thursday",
  "Sexta-feira": "Friday",
  "Sábado": "Saturday",
  "Domingo": "Sunday",
  "Este mês (£)": "This month (£)",
  "Mês anterior (£)": "Last month (£)",
  "Esta temporada (£)": "This season (£)",
  "Temporada anterior (£)": "Last season (£)",
  "com academia de base": "with youth academy",
  "sem academia de base": "without youth academy",
  "Rival": "Rival",
  "Rico": "Rich",
  "Inseguro": "Insecure",
  "Falido": "Insolvent",
  "Regular": "Okay",
  "Aporte da diretoria": "Board investment",
  "Troca de diretoria": "Change of board",
  "Pagamento de dívidas pela diretoria": "Board payment of debts",
  "Aporte para despesas do clube": "Board funding for club expenses",
  "Emissão de ações": "Share issue",
  "Patrocínio": "Sponsorship",
  "Abertura de capital": "Stock market flotation",
  "Pagamento de fim de temporada": "End-of-season payment",
  "Dividendos a acionistas": "Shareholder dividends",
};

export function clubTerm(term: string): string {
  return Object.hasOwn(english, term) ? boundText(term, english[term]) : term;
}

const recordSuffixes = [
  [" (recorde geral)", " (all-time record)"],
  [" (temporada atual)", " (current season)"],
  [" (geral)", " (all-time)"],
  [" (temporada)", " (season)"],
  [" geral", " (all-time)"],
  [" da temporada", " (season)"],
] as const;
const fieldPrefixes = ["Data", "Adversário", "Início", "Fim", "Jogador", "Partidas", "Outro clube", "Valor no save"] as const;
const ledgerPeriods = ["Este mês (£)", "Mês anterior (£)", "Esta temporada (£)", "Temporada anterior (£)"];

export function clubFieldLabel(label: string): string {
  if (Object.hasOwn(english, label)) return clubTerm(label);
  const numbered = /^(Rival|Favorito|Rejeitado) (\d+)$/.exec(label);
  if (numbered) return `${clubTerm(numbered[1])} ${numbered[2]}`;
  const prefix = fieldPrefixes.find((term) => label.startsWith(term + " · "));
  if (prefix) return `${clubTerm(prefix)} · ${clubFieldLabel(label.slice(prefix.length + 3))}`;
  const period = ledgerPeriods.find((term) => label.endsWith(" · " + term));
  if (period) return `${clubFieldLabel(label.slice(0, -period.length - 3))} · ${clubTerm(period)}`;
  const suffix = recordSuffixes.find(([original]) => label.endsWith(original));
  if (suffix) {
    const base = label.slice(0, -suffix[0].length);
    if (Object.hasOwn(english, base)) return clubTerm(base) + boundText(suffix[0], suffix[1]);
  }
  return label;
}

export function clubReviewLabel(key: string, label: string): string {
  if (key === "staff_manager_appointment") return `${boundText("Nomeação de treinador", "Manager appointment")} · ${label}`;
  if (key === "national_manager_offer") return `${boundText("Proposta de seleção", "National team offer")} · ${label}`;
  if (key === "national_manager_departure") return `${boundText("Dispensa na seleção", "National team departure")} · ${label}`;
  if (key === "national_manager_replacement") return `${boundText("Substituição na seleção", "National team replacement")} · ${label}`;
  if (key === "staff_release") return `${boundText("Dispensa", "Release")} · ${label}`;
  if (key.startsWith("completed_clause_") && label.startsWith("Cláusula de ")) {
    return copy("clauseForPlayer", label.slice("Cláusula de ".length));
  }
  if (key.startsWith("installment_edit_")) {
    const terms = /^Compromisso (\d+) · A pagar a (.+)$/.exec(label);
    if (terms) return copy("instalmentCommitment", terms[1], `${clubTerm("A pagar a")} ${terms[2]}`);
  }
  if (key === "stadium_ownership" || key.startsWith("staff_wage_") || key.startsWith("staff_end_")) {
    const separator = label.indexOf(" · ");
    if (separator !== -1) return clubFieldLabel(label.slice(0, separator)) + label.slice(separator);
  }
  return clubFieldLabel(label);
}

function referenceLabel(value: string): string {
  const id = /^Referência #(-?\d+)$/.exec(value);
  return id ? copy("referenceById", id[1]) : value;
}

export function clubFieldDetail(key: string, detail: string): string {
  if (Object.hasOwn(english, detail)) return clubTerm(detail);
  if (key.startsWith("installment_amount_")) {
    const direction = /^(A receber de|A pagar a) · (.+)$/.exec(detail);
    if (direction) return `${clubTerm(direction[1])} · ${direction[2]}`;
  }
  if (key.startsWith("installment_months_")) {
    const month = /^Último fechamento previsto: (\d{2}\/\d{4})\.$/.exec(detail);
    if (month) return copy("lastInstalmentMonth", month[1]);
  }
  if (key.includes("_position") || key.includes("_place") || key.includes("_financial_") || key.includes("_attendance")) {
    const season = /^(?:(.+) · )?Temporada de (\d{1,4})$/.exec(detail);
    if (season) return [season[1], copy("seasonOf", season[2])].filter(Boolean).join(" · ");
    const competition = /^(.+) · O jogo atualiza a marca conforme a classificação\.$/.exec(detail);
    if (competition) return `${competition[1]} · ${clubTerm("O jogo atualiza a marca conforme a classificação.")}`;
    const appearances = /^(\d+) partidas contabilizadas\. O jogo atualiza a média após novas partidas\.$/.exec(detail);
    if (appearances) return copy("attendanceMatchesCounted", displayInteger(appearances[1]));
  }
  if (key.includes("_player_")) {
    const age = /^(\d+) anos · (.+)$/.exec(detail);
    if (age) return copy("ageAtAppearance", age[1], age[2]);
  }
  return detail;
}

const editorialValues = new Set([
  "financial_status", "monthly_interest_rate", "receivership", "professional_status", "preferred_match_day", "match_day",
  "board_goal", "board_finance_goal", "public_listing", "stadium_ownership", "ground_covered", "ground_heating",
  "alternate_ground_covered", "alternate_ground_heating", "division_swap_calendar",
]);
const referenceControls = new Set(["clubs", "people", "record_players", "divisions", "stadiums", "cities", "colours"]);
const referenceFields = /^(?:rival_|(?:favourite|disliked)_staff_|(?:alternate_)?ground_(?:city|nearby)$|(?:reserve_)?stadium$|(?:record|season)_(?:player_holder_|score_\w+_opponent$|transfer_club_)|kit_)/;
const rawTextFields = new Set([
  "name", "short_name", "nickname", "division", "secondary_competition", "country", "city", "directors", "chairman",
  "manager", "assistant", "coaches", "scouts", "physios", "manager_swap", "state_swap",
]);

export function isClubMoney(key: string, label: string): boolean {
  return label.includes("(£") || /^(?:record|season)_transfer_fee_/.test(key);
}

export function clubFieldValue(key: string, value: string, control?: string, raw?: string, label = ""): string {
  if (isClubMoney(key, label) && /^[+-]?\d+$/.test(value)) return displayMoney(value);
  if (!value || rawTextFields.has(key) || (control === "text" && key.endsWith("_name"))) return value;
  if (editorialValues.has(key) || control === "yes_no" || control === "board_goal") return clubTerm(value);
  if (control === "date" || key.endsWith("_date") || key.startsWith("staff_end_") ||
      /_(?:sequence_\w+|fixture)_(?:start|end)$/.test(key)) {
    if (/^\d{4}-\d{2}-\d{2}$/.test(value)) return displayDate(value);
  }
  if (key.startsWith("league_")) {
    const schedule = /^(\d+) de (\d+) partidas disputadas$/.exec(value);
    if (schedule) return copy("matchesPlayedOutOf", displayInteger(schedule[1]), displayInteger(schedule[2]));
    const clubs = /^(\d+) · (\d+) clubes inscritos$/.exec(value);
    if (clubs) return copy("seasonRegisteredClubs", clubs[1], displayInteger(clubs[2]));
    const groups = /^(\d+) · (\d+) grupos de (\d+) clubes$/.exec(value);
    if (groups) return copy("seasonGroups", groups[1], displayInteger(groups[2]), displayInteger(groups[3]));
    const campaign = /^(?:(\d+) pts · )?(\d+) jogos · (\d+) V · (\d+) E · (\d+) D · (\d+) GP · (\d+) GC$/.exec(value);
    if (campaign) {
      const [, points, played, won, drawn, lost, scored, conceded] = campaign;
      const record = copy("leagueRecordLine", played, won, drawn, lost, scored, conceded);
      return points === undefined ? record : `${points} pts · ${record}`;
    }
    const position = /^(\d+)º$/.exec(value);
    if (position) {
      const rank = Number(position[1]);
      const suffix = rank % 100 >= 11 && rank % 100 <= 13 ? "th" : ["th", "st", "nd", "rd"][rank % 10] ?? "th";
      return boundText(value, position[1] + suffix);
    }
  }
  if (key === "match_ticket_base_price") {
    const prices = /^£(\d+) contra profissional · £(\d+) contra semiprofissional ou amador$/.exec(value);
    if (prices) return copy("matchTicketPriceByOpponent", displayMoney(prices[1]), displayMoney(prices[2]));
    if (/^£\d+$/.test(value)) return displayMoney(value.slice(1));
  }
  if (key === "training") {
    const level = /^(\d+) · ((?:com|sem) academia de base)$/.exec(value);
    if (level) return `${level[1]} · ${clubTerm(level[2])}`;
  }
  if (referenceControls.has(control ?? "") || referenceFields.test(key)) {
    if (raw === "-1" || (!raw && ["Nenhum", "Nenhuma"].includes(value))) return clubTerm(value);
    return referenceLabel(value);
  }
  if (control === "decimal" || key.includes("average_rating") || key === "season_ticket_gate_share") {
    const decimal = /^(-?\d+(?:,\d+)?)(%)?$/.exec(value);
    if (decimal) return displayNumber(Number(decimal[1].replace(",", ".")), 4) + (decimal[2] ?? "");
  }
  if ((control === "number" || !control || /^(?:payroll_|wages$|monthly_interest_estimate$|(?:saved|prepared)_transfer_budget_estimate$|season_ticket_base_price$|installments_)/.test(key)) &&
      /^[-+]?\d+$/.test(value) && !key.includes("year")) {
    return (value.startsWith("+") ? "+" : "") + displayInteger(value);
  }
  return value;
}

export function clubReviewValue(key: string, value: string, label: string): string {
  if (key === "league_ranking") return value.split(" → ").map(clubTerm).join(" → ");
  if (key.startsWith("fixture_date_")) return displayDate(value);
  if (key === "national_manager_offer" && value !== "—") return displayDate(value);
  if (key === "national_manager_departure" && value === "Dispensa programada") return boundText(value, "Departure scheduled");
  if (key === "national_manager_replacement" && value === "Proposta preparada") return boundText(value, "Offer staged");
  if (key === "staff_release" && value === "Sem clube") return boundText(value, "Unattached");
  if (key === "staff_manager_appointment" && value !== "—") {
    const [scheduled, wage, end] = value.split(" · ");
    return [displayDate(scheduled), clubReviewValue("staff_wage_", wage, ""), displayDate(end)].join(" · ");
  }
  if (key === "podium" || key === "podium_removal") {
    if (value === "Sem registro") return clubTerm(value);
    return value.split("\n").map((line) => {
      const year = /^Ano (\d+)$/.exec(line);
      if (year) return `${copy("year")} ${year[1]}`;
      const role = /^(Campeão|Vice|3º lugar) · (.*)$/.exec(line);
      if (role) return `${copy(role[1] === "Campeão" ? "winner" : role[1] === "Vice" ? "runnerUp" : "thirdPlace")} · ${role[2]}`;
      return line;
    }).join("\n");
  }
  if (key.endsWith("_swap") && key !== "manager_swap" && key !== "state_swap" && key !== "division_swap") {
    return value.split("\n").map((line) => {
      const separator = line.indexOf(" · ");
      if (separator === -1) return line;
      const person = line.slice(separator + 3);
      return clubTerm(line.slice(0, separator)) + " · " + (person === "Vaga livre" ? clubTerm(person) : person);
    }).join("\n");
  }
  if (key === "division_swap") {
    const fixture = /^(.+) · (Data original do jogo herdado contra|Jogo contra) (.+) em (\d{4}-\d{2}-\d{2})$/.exec(value);
    if (fixture) return `${fixture[1]} · ${copy(fixture[2].startsWith("Data") ? "originalInheritedFixtureDate" : "fixtureDate", fixture[3], displayDate(fixture[4]))}`;
  }
  if (key.startsWith("completed_clause_")) {
    const resale = /^(\d+)% da próxima venda$/.exec(value);
    if (resale) return copy("resaleClauseSummary", resale[1]);
    const payment = /^£(\d+) após (\d+) (jogo na liga|jogos na liga|internacionalização|internacionalizações)$/.exec(value);
    if (payment) {
      const term = payment[3].startsWith("jogo")
        ? payment[2] === "1" ? "leagueAppearance" : "leagueAppearances"
        : payment[2] === "1" ? "internationalAppearance" : "internationalAppearances";
      return copy("clausePaymentAfterAppearances", displayMoney(payment[1]), payment[2], copy(term));
    }
  }
  if (key.startsWith("staff_wage_")) {
    const wage = /^£(-?\d+)\/semana$/.exec(value);
    if (wage) return copy("wagePerWeek", displayMoney(wage[1]));
  }
  if (key.startsWith("installment_edit_")) {
    const terms = /^(\d+) × £(\d+)$/.exec(value);
    if (terms) return `${terms[1]} × ${displayMoney(terms[2])}`;
  }
  return clubFieldValue(key, value, undefined, undefined, label);
}
