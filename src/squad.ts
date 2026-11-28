export type SquadState = {
  morale: number;
  fitness: number | null;
  match_fitness: number | null;
  shirt_number: number | null;
  squad_status: number | null;
  transfer_status: number | null;
  injury: Injury | null;
};

type Injury = { full_days: number; light_days: number };
export type Suspension = {
  id: number;
  authorities: number[];
  starts_on: string;
  by_matches: boolean;
  served: number;
  original: number;
  value: number;
};
const recoveryFields = [
  { key: "light_days", label: "Dias até treino leve" },
  { key: "full_days", label: "Dias até recuperação completa" },
] as const;

const roles = {
  1: "Indispensável",
  2: "Importante para a equipe principal",
  3: "Rodízio",
  4: "Apoio à equipe principal",
  5: "Excelente perspectiva futura",
  6: "Jovem com valor",
  7: "Dispensável",
};
const transfer = { 0: "Indisponível", 1: "Listado para transferência", 2: "Disponível para empréstimo" };
const fields: { key: keyof Omit<SquadState, "injury">; label: string; scale?: number; options?: Record<number, string> }[] = [
  { key: "morale", label: "Moral" },
  { key: "fitness", label: "Condição física (base)", scale: 100 },
  { key: "match_fitness", label: "Ritmo de jogo", scale: 100 },
  { key: "shirt_number", label: "Número da camisa" },
  { key: "squad_status", label: "Status de elenco", options: roles },
  { key: "transfer_status", label: "Disponibilidade", options: transfer },
];
const percent = new Intl.NumberFormat("pt-BR", { maximumFractionDigits: 2 });

function format(field: (typeof fields)[number], value: number | null): string {
  if (value === null) return "Indisponível neste save";
  if (field.options) return field.options[value] ?? `Código ${value}`;
  if (field.scale) return `${percent.format(value / field.scale)}%`;
  if (field.key === "shirt_number" && value === 0) return "Sem número";
  return String(value);
}

function suspensionScope(suspension: Suspension): string {
  if (suspension.authorities.length === 1 && suspension.authorities[0] === 0) return "Internacional";
  return `${suspension.authorities.length === 1 ? "Órgão" : "Órgãos"} ${suspension.authorities.join(", ")}`;
}

export function showSquad(original: SquadState, pending: SquadState | null, editable: boolean, suspensions: Suspension[], parentClub: string): string {
  const state = pending ?? original;
  const changed = pending || suspensions.some((item) => item.value !== item.original);
  return `<details class="attribute-group">
    <summary>Elenco e condição${changed ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
    <div class="squad-grid">${fields.map((field) => {
      const { key, label, scale, options } = field;
      const id = `squad-${key}`;
      const value = state[key];
      const previous = original[key];
      let control = "";
      if (editable && value !== null) {
        if (options) {
          const choices = previous !== null && !(previous in options)
            ? { ...options, [previous]: format(field, previous) }
            : options;
          control = `<select id="${id}" name="${id}" aria-describedby="${id}-saved">
            ${Object.entries(choices).map(([code, text]) => `<option value="${code}"${Number(code) === value ? " selected" : ""}>${text}</option>`).join("")}
          </select>`;
        } else {
          control = `<input id="${id}" name="${id}" type="number" step="${scale ? "0.01" : "1"}"
            value="${value / (scale ?? 1)}" required aria-describedby="${id}-saved">`;
        }
      }
      return `<div class="ability-field">
        ${control ? `<label for="${id}">${label}</label>${control}` : `<span>${label}</span>`}
        <small id="${id}-saved">${value === null ? format(field, value) : `No save: ${format(field, previous)}${value !== previous ? " · Edição pendente" : ""}`}</small>
      </div>`;
    }).join("")}</div>
    ${parentClub ? `<p class="muted">O status de elenco e a disponibilidade se referem ao contrato com ${parentClub}.</p>` : ""}
    ${editable ? '<p class="muted">Moral de 1 a 20. Condição física e ritmo de jogo de 0% a 100%. Camisa de 1 a 50, ou 0 para liberar o número.</p>' : ""}
    ${state.injury && original.injury ? `<h3>Recuperação da lesão ativa</h3>
      <div class="squad-grid">${recoveryFields.map(({ key, label }) => {
        const value = state.injury![key];
        const previous = original.injury![key];
        const id = `injury-${key}`;
        return `<div class="ability-field">
          ${editable ? `<label for="${id}">${label}</label>
            <input id="${id}" name="${id}" type="number" step="1" value="${value}" required aria-describedby="${id}-saved">` : `<span>${label}</span>`}
          <small id="${id}-saved">No save: ${previous < 0 ? `Prazo atingido há ${-previous} dia(s)` : previous}${value !== previous ? " · Edição pendente" : ""}</small>
        </div>`;
      }).join("")}</div>` : ""}
    ${suspensions.length ? `<h3>Suspensões</h3><div class="squad-grid">${suspensions.map((item) => {
      const id = `suspension-${item.id}`;
      const label = `${item.by_matches ? "Total de jogos" : "Total de dias"} · ${suspensionScope(item)}`;
      const start = item.starts_on.split("-").reverse().join("/");
      return `<div class="ability-field">
        ${editable ? `<label for="${id}">${label}</label>
          <input id="${id}" type="number" data-suspension="${item.id}" value="${item.value}" data-original="${item.original}"
            step="1" min="${item.served + 1}" max="${item.by_matches ? 127 : 32767}" required aria-describedby="${id}-saved">` : `<span>${label}</span>`}
        <small id="${id}-saved">No save: ${item.original} · Início em ${start}${item.by_matches ? ` · Cumpridos: ${item.served}` : ""}${item.value !== item.original ? " · Edição pendente" : ""}</small>
      </div>`;
    }).join("")}</div>` : ""}
  </details>`;
}

export function suspensionChanges(items: Suspension[]) {
  return items.filter((item) => item.original !== item.value).map((item) => {
    const unit = item.by_matches ? "jogo" : "dia";
    const term = (value: number) => `${value} ${unit}${value === 1 ? "" : "s"}`;
    return [`Suspensão · ${suspensionScope(item)}`, term(item.original), term(item.value), `suspension:${item.id}`] as const;
  });
}

export function readSquad(data: FormData): SquadState {
  const state: SquadState = { morale: 0, fitness: null, match_fitness: null, shirt_number: null, squad_status: null, transfer_status: null, injury: null };
  for (const { key, scale } of fields) {
    const text = data.get(`squad-${key}`);
    if (text !== null) state[key] = Math.round(Number(text) * (scale ?? 1));
  }
  if (data.has("injury-full_days")) {
    state.injury = { full_days: Number(data.get("injury-full_days")), light_days: Number(data.get("injury-light_days")) };
  }
  return state;
}

export function squadChanges(original: SquadState | null, pending: SquadState | null) {
  if (!original || !pending) return [];
  const context = fields.filter(({ key }) => original[key] !== pending[key])
    .map((field) => [field.label, format(field, original[field.key]), format(field, pending[field.key]), `squad:${field.key}`] as const);
  const recovery = recoveryFields.flatMap(({ key, label }) => {
    const before = original.injury?.[key];
    const after = pending.injury?.[key];
    return before === undefined || after === undefined || before === after ? [] : [[label, String(before), String(after), `squad:${key}`] as const];
  });
  return [...context, ...recovery];
}
