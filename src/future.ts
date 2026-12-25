import { locale } from "./i18n";

export type Concern = [number, string | null, boolean];
export const futureText = (pt: string, en: string) => locale === "pt-BR" ? pt : en;
const reasons: Record<number, [string, string]> = {
  0: ["Irritação com um colega","Irritated by a teammate"],
  1: ["Falta de disciplina","Lack of discipline"],
  2: ["Mau ambiente no elenco","Poor squad harmony"],
  3: ["Preço pedido muito alto","Asking price too high"],
  4: ["Desempenho na liga","League form"],
  5: ["Arbitragem","Refereeing"],
  6: ["Posição preferida","Preferred position"],
  7: ["Técnico não escuta o elenco","Manager ignores players"],
  8: ["Escalação fora de posição","Players out of position"],
  9: ["Concorrência pela titularidade","Competition for places"],
  10: ["Elenco reduzido","Squad depth"],
  11: ["Rumores de substituição","Replacement rumours"],
  12: ["Estilo de jogo","Playing style"],
  31: ["Contratação de rival","Rival signed"],
  32: ["Quer jogar em clube maior","Wants a bigger club"],
  33: ["Quer novo contrato","Wants a new contract"],
  34: ["Quer ser titular","Wants a regular starting place"],
  35: ["Insatisfação com o técnico","Unhappy with the manager"],
  36: ["Oportunidades na equipe principal","First-team opportunities"],
  37: ["Adaptação ao clube","Settling in"],
  38: ["Problemas pessoais","Personal problems"],
  39: ["Saída bloqueada","Move blocked"],
  40: ["Quer novo desafio","Wants a new challenge"],
  41: ["Tratamento recebido","Unfair treatment"],
  42: ["Tratamento de um colega","Treatment of a teammate"],
  43: ["Desentendimento com colega","Dislikes a teammate"],
  44: ["Desentendimento com auxiliar","Dislikes the assistant"],
  45: ["Desentendimento com técnico","Dislikes the manager"],
  46: ["Quer mais importância no elenco","Wants a bigger squad role"],
  47: ["Treinamento","Training"],
  48: ["Quer ser colocado à venda","Wants to be transfer listed"],
  49: ["Saudade de casa","Homesickness"],
  50: ["Críticas da imprensa ou torcida","Press or fan criticism"],
  51: ["Falta de apoio do técnico","Lack of managerial support"],
  52: ["Pressão ou desgaste","Pressure or fatigue"],
  53: ["Comentários de um colega","Teammate’s comments"],
  54: ["Finanças do clube","Club finances"],
  55: ["Técnico dificulta saída","Manager obstructing move"],
  56: ["Equiparação salarial","Pay parity"],
  57: ["Posição em que joga","Playing position"],
  58: ["Substituições ou pouco espaço","Substitutions or limited playing time"],
  59: ["Perdeu confiança no técnico","Lost trust in manager"],
  60: ["Desconfiança do novo técnico","Distrust of new manager"],
  61: ["Venda de jogador importante","Sale of a key player"],
  62: ["Venda de jovem promessa","Sale of a promising youngster"],
};

function reason([bit, name]: Concern) {
  return [futureText(...reasons[bit]), name].filter(Boolean).join(" · ");
}

export function concernChanges(rows: Concern[]) {
  return rows.filter(row => row[2]).map(row => [
    futureText("Futuro", "Future"), reason(row), futureText("Removido", "Removed"), "concern:" + row[0],
  ] as const);
}

export function futureEditor(rows: Concern[], escape: (s: string) => string) {
  return `<h3>${futureText("Futuro e satisfação", "Future and satisfaction")}</h3>
    ${rows.length ? `<div class="concern-controls">
      ${rows.map(row => `<label><input id="concern-${row[0]}" type="checkbox" name="concern" value="${row[0]}" ${row[2] ? "checked" : ""}>
        ${futureText("Remover", "Remove")} · ${escape(reason(row))}</label>`).join("")}
      <button class="button" type="button" id="all-concerns">${futureText("Marcar todos para remoção", "Select all for removal")}</button>
    </div>` : `<p class="muted">${futureText("Nenhum motivo editável identificado.", "No editable concerns identified.")}</p>`}
    <p class="muted">${futureText("O CM pode recalcular as insatisfações. As preferências influenciam a opinião sobre colegas, mas o jogo escolhe o nome e a frase.", "CM may recalculate concerns. Preferences influence opinions, but the game chooses the teammate and wording.")}</p>`;
}
