import { futureText } from "./future";
import { copy } from "./profile-copy";
import { invoke } from "@tauri-apps/api/core";
import { mountSearchCombo, searchCombo } from "./search-combo";

type Target = { id: number; name: string | null; club: string | null };
type Lists = (Target | null)[][];
type ChoicePage = { items: Target[]; total: number };
export type PreferenceIds = (number | null)[][];
export type Preferences = {
  creating: boolean;
  in_batch: boolean;
  original: Lists;
  pending: Lists | null;
  editable: boolean;
  current_club: Target | null;
  manager: Target | null;
};

const labels = [copy("favouriteClubs"), copy("dislikedClubs"), copy("favouritePeople"), copy("dislikedPeople")];
const pageSize = 15;

function targetName(target: Target | null): string {
  if (!target) return "—";
  return target.name ?? copy("reference") + target.id;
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
      (model.creating ? futureText("Novo registro · ", "New record · ") : "") + labels[list] + " " + copy("slot") + " " + (slot + 1),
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
  changed: () => void,
  teammates: [number, string][] = [],
): () => PreferenceIds | null {
  if (!model) {
    container.textContent = copy("preferencesAreUnavailableForThisPlayer");
    return () => null;
  }
  const profile = model;
  if (profile.creating) {
    const hint = document.createElement("p");
    hint.textContent = profile.in_batch ? futureText(
      "O lote vai criar um registro para este jogador. Se você não escolher preferências, as quatro listas ficarão vazias.",
      "The batch will create a record for this player. All four lists will stay empty unless you add preferences.",
    ) : futureText(
      "Este jogador não tem registro de preferências. Adicione uma preferência e prepare as alterações para criar o registro na cópia. Remover todas as escolhas cancela a criação.",
      "This player has no preference record. Add a preference and stage changes to create a record in the copy. Clearing all selections cancels creation.",
    );
    container.append(hint);
  }
  const draft = (profile.pending ?? profile.original).map((slots) => [...slots]);
  const lists = document.createElement("div");
  const dialog = document.createElement("dialog");
  dialog.className = "preference-dialog";
  dialog.setAttribute("aria-labelledby", "preference-picker-heading");
  dialog.innerHTML = `<h3 id="preference-picker-heading"></h3>
    <label for="preference-query">${copy("linkedName")}</label>
    ${searchCombo("preference-query")}
    <div class="actions preference-dialog-actions"><button type="button" class="button">${copy("cancel")}</button></div>`;
  let refreshOpinion: (() => void) | undefined;
  if (profile.editable && teammates.length) {
    const controls = document.createElement("div");
    controls.className = "retirement-controls";
    controls.innerHTML = `<label>${futureText("Opinião sobre colega", "Teammate opinion")}
      <select id="opinion-person">${teammates.map(([id, name]) => `<option value="${id}">${escape(name)} · #${id}</option>`).join("")}</select></label>
      ${[futureText("Favorito", "Favourite"), futureText("Antipatia", "Dislike"), futureText("Neutro", "Neutral")].map((label, i) =>
        `<button type="button" class="button" data-opinion="${i + 2}">${label}</button>`).join("")}
      <small role="status"></small>`;
    const person = controls.querySelector("select")!;
    const status = controls.querySelector("small")!;
    function updateOpinion() {
      const id = Number(person.value);
      const likes = draft[2].some(t => t?.id === id);
      const dislikes = draft[3].some(t => t?.id === id);
      status.textContent = [
        likes && futureText("Favorito", "Favourite"),
        dislikes && futureText("Antipatia", "Dislike"),
        !likes && !dislikes && futureText("Neutro", "Neutral"),
      ].filter(Boolean).join(" · ");
    }
    person.addEventListener("change", updateOpinion);
    refreshOpinion = updateOpinion;
    container.append(controls);
    controls.addEventListener("click", event => {
      const button = (event.target as Element).closest<HTMLButtonElement>("[data-opinion]");
      if (!button) return;
      const id = Number(person.value);
      const list = Number(button.dataset.opinion);
      const slot = list === 4 ? -1 : draft[list].findIndex(t => t?.id === id);
      const index = list === 4 || slot >= 0 ? slot : draft[list].indexOf(null);
      if (list !== 4 && index < 0) {
        status.textContent = futureText("Lista cheia. Libere uma vaga abaixo.", "List full. Free a slot below.");
        return;
      }
      for (const other of [2, 3]) {
        if (other !== list) draft[other] = draft[other].map(t => t?.id === id ? null : t);
      }
      const name = teammates.find(t => t[0] === id)![1];
      if (index >= 0) draft[list][index] = { id, name, club: null };
      render();
      changed();
    });
  }
  container.append(lists, dialog);
  const query = dialog.querySelector<HTMLInputElement>("input")!;
  let picker: { list: number; slot: number } | undefined;
  const combo = mountSearchCombo(query, {
    minLength: 0,
    pageSize,
    async load(query, start) {
      const { list, slot } = picker!;
      const page = await invoke<ChoicePage>("find_preference_targets", { list, query, start });
      return {
        total: page.total,
        items: page.items.map((item) => ({
          value: item,
          label: targetName(item),
          detail: [item.club, "#" + item.id].filter(Boolean).join(" · "),
          disabled: draft[list].some((existing, index) => index !== slot && existing?.id === item.id),
        })),
      };
    },
    onSelect(item) {
      const { list, slot } = picker!;
      draft[list][slot] = item;
      dialog.close();
      refresh(list, slot);
    },
  });

  function shortcut(list: number): Target | null {
    return list < 2 ? profile.current_club : profile.manager;
  }

  function render(): void {
    refreshOpinion?.();
    lists.innerHTML = `
      <div class="preference-pair">${renderList(0)}${renderList(1)}</div>
      <div class="preference-pair">${renderList(2)}${renderList(3)}</div>
      ${profile.editable ? "" : '<p class="muted">' + copy("thisPreferenceLinkIsAmbiguousItIs") + '</p>'}`;
  }

  function renderList(list: number): string {
    const slots = draft[list];
    const quick = shortcut(list);
    const canAdd = quick && slots.includes(null) && slots.every((target) => target?.id !== quick.id);
    return `<section class="preference-list" aria-labelledby="preference-list-${list}">
      <h3 id="preference-list-${list}">${labels[list]}</h3>
      <ul>${slots.map((target, slot) => {
        const changed = target?.id !== profile.original[list][slot]?.id;
        const indices = `${list}:${slot}`;
        const action = target ? copy("replace") : copy("add");
        const position = copy("preferenceSlot", labels[list], slot + 1);
        return `<li>
          <span class="preference-target${changed ? " pending" : target ? "" : " muted"}">
            ${target ? escape(targetName(target)) : copy("empty")}
            ${target?.club ? `<small>${escape(target.club)}</small>` : ""}
          </span>
          ${profile.editable ? `<div class="actions">
            <button type="button" class="button" data-pref-change="${indices}" aria-label="${action} · ${position}">${action}</button>
            ${target ? `<button type="button" class="button" data-pref-remove="${indices}" aria-label="${copy("removePreference", position)}">${copy("remove")}</button>` : ""}
          </div>` : ""}
        </li>`;
      }).join("")}</ul>
      ${profile.editable ? `<div class="actions preference-list-actions">
        ${quick ? `<button type="button" class="button" data-pref-shortcut="${list}" ${canAdd ? "" : "disabled"}>${list < 2 ? copy("addCurrentClub") : copy("addCurrentManager")}</button>` : ""}
        <button type="button" class="button" data-pref-clear="${list}" ${slots.some(Boolean) ? "" : "disabled"}>${copy("clearList")}</button>
      </div>` : ""}
    </section>`;
  }

  function refresh(list: number, slot: number): void {
    render();
    changed();
    lists.querySelector<HTMLButtonElement>('[data-pref-change="' + list + ':' + slot + '"]')?.focus();
  }

  lists.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
    if (!button || !profile.editable) return;
    const { prefChange, prefRemove, prefShortcut, prefClear } = button.dataset;
    if (prefChange !== undefined) {
      const [list, slot] = prefChange.split(":").map(Number);
      picker = { list, slot };
      query.value = "";
      dialog.querySelector("h3")!.textContent = labels[list];
      dialog.showModal();
      combo.open();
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
  dialog.querySelector<HTMLButtonElement>(".preference-dialog-actions button")!.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => {
    combo.close();
    picker = undefined;
  });
  render();
  return () => profile.editable ? draft.map((slots) => slots.map((target) => target?.id ?? null)) : null;
}
