import { copy, setCopyValidity } from "./profile-copy";
import { editorError } from "./editor-errors";
import { invoke } from "@tauri-apps/api/core";
import { clearProfileErrors, validateProfileForm } from "./profile-validation";

const fields = [
  ["starts", copy("starts"), copy("starts2")],
  ["substitute_apps", copy("subApps"), copy("subApps")],
  ["goals", copy("goals"), copy("goals")],
  ["assists", copy("assists"), copy("ast")],
  ["yellow_cards", copy("yellowCards"), copy("yc")],
  ["red_cards", copy("redCards"), copy("rc")],
] as const;
type Stat = typeof fields[number][0];
type Counts = Record<Stat, number>;
export type HistoryEdits = [number, Counts][];
export type CareerRow = {
  id: number; current: boolean; year: number; club: string | null; club_id: number; category: number;
  original: Counts; pending: Counts | null; editable: boolean;
};
const categories = ["", copy("unofficial"), copy("league"), copy("cup"), copy("continental"), copy("international"), copy("competitiveMatches")];
const pageSize = 12;

function club(row: CareerRow): string {
  return row.club ?? (row.club_id === -1 ? "—" : copy("clubById", row.club_id));
}

function category(row: CareerRow): string {
  return categories[row.category] || copy("categoryById", row.category);
}

function season(row: CareerRow): string {
  return row.current ? copy("currentSeason") : String(row.year);
}

export function historyChanges(rows: CareerRow[]) {
  return rows.flatMap((row) => fields.map(([key, label]) => [
    `${season(row)} · ${club(row)} · ${category(row)} · ${label}`,
    row.original[key], row.pending?.[key] ?? row.original[key],
    row.editable ? `history:${row.id}:${key}` : undefined,
  ] as const));
}

export function mountCareerHistory(
  section: HTMLElement,
  player: number,
  escape: (value: string) => string,
  changed: () => void,
  initialStart = 0,
) {
  const form = section.querySelector("form")!;
  const editor = form.querySelector<HTMLElement>(".career-history")!;
  const pager = section.querySelector<HTMLElement>(".career-pages")!;
  const range = pager.querySelector<HTMLElement>("[role=status]")!;
  const previous = pager.querySelector<HTMLButtonElement>('[data-history-step="-1"]')!;
  const following = pager.querySelector<HTMLButtonElement>('[data-history-step="1"]')!;
  const draft = new Map<number, Counts>();
  let start = initialStart;
  let loaded = false;

  async function load(next: number, trigger?: HTMLButtonElement): Promise<void> {
    previous.disabled = following.disabled = true;
    editor.innerHTML = '<p class="muted" role="status">' + copy("loadingHistory") + '</p>';
    try {
      const page = await invoke<{ items: CareerRow[]; total: number }>("player_history", { id: player, start: next });
      start = next;
      pager.hidden = page.total === 0;
      range.textContent = copy("pageRange", start + 1, start + page.items.length, page.total);
      previous.hidden = following.hidden = page.total <= pageSize;
      previous.disabled = start === 0;
      following.disabled = start + pageSize >= page.total;
      if (page.total === 0) {
        editor.innerHTML = '<p class="muted">' + copy("noHistoryRecords") + '</p>';
        return;
      }
      editor.innerHTML = `
        <div class="table-frame"><table aria-label="${copy("careerHistory")}">
          <thead><tr><th scope="col">${copy("season")}</th><th scope="col">${copy("clubAndCategory")}</th>
            ${fields.map(([, label, short]) => `<th scope="col" class="number" aria-label="${label}">${short === label ? label : `<abbr title="${label}">${short}</abbr>`}</th>`).join("")}</tr></thead>
          <tbody>${page.items.map((row) => {
            const current = draft.get(row.id) ?? row.pending ?? row.original;
            return `<tr>
              <td class="career-season">${row.current ? '<abbr title="' + copy("currentSeason") + '">' + copy("current") + '</abbr>' : season(row)}</td>
              <td>${escape(club(row))} <small class="career-category">· ${category(row)}</small></td>
              ${fields.map(([key, label]) => `<td class="number">${row.editable
                ? `<input id="history-${row.id}-${key}" type="number" min="0" max="255" step="1" required data-row="${row.id}" data-stat="${key}"
                    aria-label="${escape(`${label} · ${season(row)} · ${club(row)} · ${category(row)}`)}" value="${current[key]}">`
                : current[key]}</td>`).join("")}</tr>`;
          }).join("")}</tbody>
        </table></div>`;
      if (trigger && (document.activeElement === document.body || document.activeElement === trigger)) {
        (trigger.disabled ? (trigger === previous ? following : previous) : trigger).focus({ preventScroll: true });
      }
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
          setCopyValidity(input, "");
          setCopyValidity(other, "");
          if (input.validity.valid && other.validity.valid && input.valueAsNumber + other.valueAsNumber > 255) {
            setCopyValidity(input, copy("startsAndSubstituteAppearancesMustAddUp"));
          }
        }
        if (controls.every((control) => control.validity.valid)) {
          const current = { ...baseline };
          for (const control of controls) current[control.dataset.stat as Stat] = control.valueAsNumber;
          if (fields.some(([stat]) => current[stat] !== baseline[stat])) draft.set(id, current);
          else draft.delete(id);
        }
        changed();
      };
    } catch (error) {
      pager.hidden = true;
      editor.innerHTML = `<p role="alert">${escape(editorError(error))}</p><button type="button" class="button" data-history-offset="${next}">${copy("tryAgain")}</button>`;
      if (trigger && document.activeElement === document.body) editor.querySelector("button")?.focus();
    }
  }

  pager.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-history-step]");
    if (button && validateProfileForm(form)) void load(start + Number(button.dataset.historyStep) * pageSize, button);
  });
  editor.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-history-offset]");
    if (button && validateProfileForm(form)) void load(Number(button.dataset.historyOffset));
  });
  form.addEventListener("input", () => clearProfileErrors(form));
  return {
    form,
    show() {
      if (loaded) return;
      loaded = true;
      void load(start);
    },
    dirty: () => draft.size > 0 || !form.checkValidity(),
    entries: () => [...draft],
    clear: () => draft.clear(),
    start: () => start,
  };
}
