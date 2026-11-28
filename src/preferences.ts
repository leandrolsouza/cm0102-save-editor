import { invoke } from "@tauri-apps/api/core";

type Target = { id: number; name: string | null; club: string | null };
type Lists = (Target | null)[][];
type ChoicePage = { items: Target[]; total: number };
export type PreferenceIds = (number | null)[][];
export type Preferences = {
  original: Lists;
  pending: Lists | null;
  editable: boolean;
  current_club: Target | null;
  manager: Target | null;
};

const labels = ["Clubes favoritos", "Clubes de que não gosta", "Pessoas favoritas", "Pessoas de quem não gosta"];
const pageSize = 15;

function targetName(target: Target | null): string {
  if (!target) return "—";
  return target.name ?? "Referência #" + target.id;
}

function targetDetail(target: Target): string {
  return [targetName(target), target.club, "#" + target.id].filter(Boolean).join(" · ");
}

export function preferenceChanges(model: Preferences | null) {
  if (!model?.pending) return [];
  return model.pending.flatMap((slots, list) => slots.flatMap((target, slot) => {
    const before = model.original[list][slot];
    if (target?.id === before?.id) return [];
    const sameName = target && before && targetName(target) === targetName(before);
    return [[
      labels[list] + " · posição " + (slot + 1),
      sameName ? targetDetail(before) : targetName(before),
      sameName ? targetDetail(target) : targetName(target),
      `preference:${list}:${slot}`,
    ] as const];
  }));
}

export function mountPreferences(
  container: HTMLElement,
  model: Preferences | null,
  escape: (text: string) => string,
): () => PreferenceIds | null {
  if (!model) {
    container.textContent = "Preferências indisponíveis para este jogador.";
    return () => null;
  }
  const profile = model;
  const draft = (profile.pending ?? profile.original).map((slots) => [...slots]);
  const lists = document.createElement("div");
  const dialog = document.createElement("dialog");
  dialog.className = "preference-dialog";
  dialog.setAttribute("aria-labelledby", "preference-picker-heading");
  dialog.innerHTML = '<h3 id="preference-picker-heading"></h3>' +
    '<label for="preference-query">Buscar por nome</label>' +
    '<input id="preference-query" type="search" autocomplete="off" autofocus>' +
    '<div class="preference-results"></div>' +
    '<div class="actions preference-pagination">' +
    '<button type="button" class="button" data-picker="previous">Anterior</button>' +
    '<button type="button" class="button" data-picker="next">Próxima</button>' +
    '<button type="button" class="button" data-picker="cancel">Cancelar</button></div>';
  container.append(lists, dialog);
  const query = dialog.querySelector<HTMLInputElement>("input")!;
  const results = dialog.querySelector<HTMLElement>(".preference-results")!;
  const previous = dialog.querySelector<HTMLButtonElement>('[data-picker="previous"]')!;
  const next = dialog.querySelector<HTMLButtonElement>('[data-picker="next"]')!;
  let picker: { list: number; slot: number; start: number } | undefined;
  let choices: Target[] = [];
  let request = 0;
  let timer: number | undefined;

  function shortcut(list: number): Target | null {
    return list < 2 ? profile.current_club : profile.manager;
  }

  function render(): void {
    lists.innerHTML = draft.map((slots, list) => {
      const quick = shortcut(list);
      const canAdd = quick && slots.includes(null) && slots.every((target) => target?.id !== quick.id);
      return '<section class="preference-list"><h3>' + labels[list] + '</h3><ul>' +
        slots.map((target, slot) => {
          const changed = target?.id !== profile.original[list][slot]?.id;
          const indices = list + ":" + slot;
          return '<li><span' + (changed ? ' class="pending"' : '') + '>' +
            (target ? escape(targetName(target)) : 'Vazio') +
            (target?.club ? '<small>' + escape(target.club) + '</small>' : '') +
            '</span>' + (profile.editable ?
              '<div class="actions"><button type="button" class="button" data-pref-change="' + indices + '">' +
              (target ? 'Substituir' : 'Adicionar') + '</button>' +
              (target ? '<button type="button" class="button" data-pref-remove="' + indices + '">Remover</button>' : '') +
              '</div>' : '') + '</li>';
        }).join("") + '</ul>' + (profile.editable ?
          '<div class="actions">' +
          (quick ? '<button type="button" class="button" data-pref-shortcut="' + list + '"' +
            (canAdd ? '' : ' disabled') + '>' + (list < 2 ? 'Adicionar clube atual' : 'Adicionar treinador atual') + '</button>' : '') +
          '<button type="button" class="button" data-pref-clear="' + list + '"' +
          (slots.some(Boolean) ? '' : ' disabled') + '>Limpar lista</button></div>' :
          '') + '</section>';
    }).join("") + (profile.editable ? "" : '<p class="muted">Vínculo de preferências ambíguo. Consulta disponível.</p>');
  }

  function refresh(list: number, slot: number): void {
    render();
    lists.querySelector<HTMLButtonElement>('[data-pref-change="' + list + ':' + slot + '"]')?.focus();
  }

  async function load(): Promise<void> {
    const active = picker;
    if (!active || !dialog.open) return;
    const id = ++request;
    choices = [];
    previous.disabled = next.disabled = true;
    results.textContent = "Buscando…";
    try {
      const page = await invoke<ChoicePage>("find_preference_targets", {
        list: active.list, query: query.value, start: active.start,
      });
      if (request !== id || !dialog.open) return;
      choices = page.items;
      previous.disabled = active.start === 0;
      next.disabled = active.start + choices.length >= page.total;
      if (!choices.length) {
        results.textContent = "Nenhum vínculo encontrado.";
        return;
      }
      results.innerHTML = '<p role="status">' + (active.start + 1) + '–' +
        (active.start + choices.length) + ' de ' + page.total + '</p><ul>' +
        choices.map((item, index) => {
          const inList = draft[active.list].some((existing, slot) => slot !== active.slot && existing?.id === item.id);
          return '<li><button type="button" class="button" data-pick="' + index + '"' +
            (inList ? ' disabled' : '') + '>' + escape(targetDetail(item)) + '</button></li>';
        }).join("") + '</ul>';
    } catch (error) {
      if (request === id && dialog.open) results.textContent = String(error);
    }
  }

  lists.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
    if (!button || !profile.editable) return;
    const { prefChange, prefRemove, prefShortcut, prefClear } = button.dataset;
    if (prefChange !== undefined) {
      const [list, slot] = prefChange.split(":").map(Number);
      picker = { list, slot, start: 0 };
      query.value = "";
      dialog.querySelector("h3")!.textContent = labels[list];
      dialog.showModal();
      void load();
    } else if (prefRemove !== undefined) {
      const [list, slot] = prefRemove.split(":").map(Number);
      draft[list][slot] = null;
      refresh(list, slot);
    } else if (prefShortcut !== undefined) {
      const list = Number(prefShortcut);
      const target = shortcut(list);
      const slot = draft[list].indexOf(null);
      if (target && slot >= 0 && !draft[list].some((existing) => existing?.id === target.id)) {
        draft[list][slot] = target;
        refresh(list, slot);
      }
    } else if (prefClear !== undefined) {
      const list = Number(prefClear);
      draft[list].fill(null);
      refresh(list, 0);
    }
  });
  query.addEventListener("input", () => {
    if (!picker) return;
    ++request;
    picker.start = 0;
    window.clearTimeout(timer);
    previous.disabled = next.disabled = true;
    results.textContent = "Buscando…";
    timer = window.setTimeout(() => void load(), 140);
  });
  query.addEventListener("keydown", (event) => {
    if (event.key === "Enter") {
      event.preventDefault();
      window.clearTimeout(timer);
      void load();
    }
  });
  dialog.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
    if (!button || !picker) return;
    if (button.dataset.pick !== undefined) {
      const choice = choices[Number(button.dataset.pick)];
      if (!choice) return;
      const { list, slot } = picker;
      draft[list][slot] = choice;
      dialog.close();
      refresh(list, slot);
    } else if (button.dataset.picker === "cancel") {
      dialog.close();
    } else {
      picker.start = Math.max(0, picker.start + (button === previous ? -pageSize : pageSize));
      void load();
    }
  });
  dialog.addEventListener("close", () => {
    ++request;
    window.clearTimeout(timer);
    picker = undefined;
  });
  render();
  return () => profile.editable ? draft.map((slots) => slots.map((target) => target?.id ?? null)) : null;
}
