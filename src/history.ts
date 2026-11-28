import { invoke } from "@tauri-apps/api/core";
import { clearProfileErrors, validateProfileForm } from "./profile-validation";

const fields = [
  ["starts", "Titular"],
  ["substitute_apps", "Entrou"],
  ["goals", "Gols"],
  ["assists", "Assistências"],
  ["yellow_cards", "Amarelos"],
  ["red_cards", "Vermelhos"],
] as const;
type Stat = typeof fields[number][0];
type Counts = Record<Stat, number>;
export type HistoryEdits = [number, Counts][];
export type CareerRow = {
  id: number; current: boolean; year: number; club: string | null; club_id: number; category: number;
  original: Counts; pending: Counts | null; editable: boolean;
};
const categories = ["", "Não oficiais", "Liga", "Taça", "Continental", "Internacional", "Jogos oficiais"];
const pageSize = 12;

function club(row: CareerRow): string {
  return row.club ?? (row.club_id === -1 ? "—" : `Clube #${row.club_id}`);
}

function category(row: CareerRow): string {
  return categories[row.category] || `Categoria ${row.category}`;
}

function season(row: CareerRow): string {
  return row.current ? "Temporada atual" : String(row.year);
}

export function historyChanges(rows: CareerRow[]) {
  return rows.flatMap((row) => fields.map(([key, label]) => [
    `${season(row)} · ${club(row)} · ${category(row)} · ${label}`,
    row.original[key], row.pending?.[key] ?? row.original[key],
    row.editable ? `history:${row.id}:${key}` : undefined,
  ] as const));
}

export function mountCareerHistory(
  details: HTMLDetailsElement,
  player: number,
  escape: (value: string) => string,
  stage: (entries: HistoryEdits) => void,
): void {
  const form = details.querySelector("form")!;
  const editor = form.querySelector<HTMLElement>(".career-history")!;
  const prepare = form.querySelector<HTMLButtonElement>('button[type="submit"]')!;
  const draft = new Map<number, Counts>();
  let start = 0;
  let loaded = false;

  async function load(next: number): Promise<void> {
    prepare.disabled = true;
    editor.innerHTML = '<p class="muted" role="status">Carregando histórico…</p>';
    try {
      const page = await invoke<{ items: CareerRow[]; total: number }>("player_history", { id: player, start: next });
      start = next;
      editor.innerHTML = `
        <div class="table-frame"><table aria-label="Histórico de carreira">
          <thead><tr><th scope="col">Temporada</th><th scope="col">Clube</th><th scope="col">Categoria</th>
            ${fields.map(([, label]) => `<th scope="col" class="number">${label}</th>`).join("")}</tr></thead>
          <tbody>${page.items.map((row) => {
            const current = draft.get(row.id) ?? row.pending ?? row.original;
            return `<tr><td>${season(row)}</td><td>${escape(club(row))}</td><td>${category(row)}</td>
              ${fields.map(([key, label]) => `<td class="number">${row.editable
                ? `<input id="history-${row.id}-${key}" type="number" min="0" max="255" step="1" required data-row="${row.id}" data-stat="${key}"
                    aria-label="${escape(`${label} · ${season(row)} · ${club(row)} · ${category(row)}`)}" value="${current[key]}">`
                : current[key]}</td>`).join("")}</tr>`;
          }).join("")}</tbody>
        </table></div>
        <div class="actions career-pages">
          <button type="button" class="button" data-history-offset="${start - pageSize}" ${start === 0 ? "disabled" : ""}>‹ Anterior</button>
          <span class="muted" role="status">${start + 1}–${start + page.items.length} de ${page.total}</span>
          <button type="button" class="button" data-history-offset="${start + pageSize}" ${start + pageSize >= page.total ? "disabled" : ""}>Próxima ›</button>
        </div>`;
      const shown = new Map(page.items.map((row) => [row.id, row.pending ?? row.original]));
      editor.oninput = (event) => {
        const input = event.target as HTMLInputElement;
        const id = Number(input.dataset.row);
        const key = input.dataset.stat as Stat;
        const baseline = shown.get(id);
        if (!baseline) return;
        const controls = [...input.closest("tr")!.querySelectorAll<HTMLInputElement>("input[data-stat]")];
        if (key === "starts" || key === "substitute_apps") {
          const otherKey = key === "starts" ? "substitute_apps" : "starts";
          const other = controls.find((control) => control.dataset.stat === otherKey)!;
          input.setCustomValidity("");
          other.setCustomValidity("");
          if (input.validity.valid && other.validity.valid && input.valueAsNumber + other.valueAsNumber > 255) {
            input.setCustomValidity("Titularidades e entradas como suplente devem somar no máximo 255.");
          }
        }
        if (controls.every((control) => control.validity.valid)) {
          const current = { ...baseline };
          for (const control of controls) current[control.dataset.stat as Stat] = control.valueAsNumber;
          if (fields.some(([stat]) => current[stat] !== baseline[stat])) draft.set(id, current);
          else draft.delete(id);
        }
        prepare.disabled = draft.size === 0 && form.checkValidity();
      };
      prepare.disabled = draft.size === 0;
    } catch (error) {
      editor.innerHTML = `<p role="alert">${escape(String(error))}</p><button type="button" class="button" data-history-offset="${next}">Tentar novamente</button>`;
    }
  }

  details.addEventListener("toggle", () => {
    if (details.open && !loaded) {
      loaded = true;
      void load(start);
    }
  });
  editor.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-history-offset]");
    if (button && validateProfileForm(form)) void load(Number(button.dataset.historyOffset));
  });
  form.addEventListener("input", () => clearProfileErrors(form));
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (validateProfileForm(form) && draft.size) stage([...draft]);
  });
}
