import { copy } from "./profile-copy";
import { editorError } from "./editor-errors";
import { invoke } from "@tauri-apps/api/core";
import { showProfileError, validateProfileForm } from "./profile-validation";
import { mountSearchCombo, searchCombo } from "./search-combo";

type Club = { id: number; name: string };
type Honour = { id: number; year: number; competition: string; place: number | null; pending: boolean; editable: boolean; removal_pending: boolean };
type Podium = { year: number; year_max: number; competition: string; clubs: { id: number; label: string }[]; year_editable: boolean; can_remove: boolean };
type Page<T> = { total: number; items: T[] };
export type PodiumEdit = (({ id: number } | { competition: number }) & { year: number; clubs: number[] }) | { remove: number };
const places = [copy("winner"), copy("runnerUp"), copy("thirdPlace")];
const pageSize = 20;

export function mountClubHonours(
  host: HTMLElement, owner: number, ownerName: string, latestYear: number | null, escape: (text: string) => string,
  work: (action: () => Promise<void>) => Promise<void>, submit: (edit: PodiumEdit) => Promise<void>,
) {
  let loaded = false;
  let start = 0;

  async function load(offset: number): Promise<void> {
    host.setAttribute("aria-busy", "true");
    try {
      let page = await invoke<Page<Honour>>("club_honours", { id: owner, start: offset });
      if (!host.isConnected) return;
      if (offset && !page.items.length) {
        offset = Math.floor(Math.max(0, page.total - 1) / pageSize) * pageSize;
        page = await invoke<Page<Honour>>("club_honours", { id: owner, start: offset });
      }
      start = offset;
      loaded = true;
      const create = latestYear === null ? "" : '<button type="button" class="button" data-add-honour>' + copy("addTopThreeFinish") + '</button>';
      host.innerHTML = create + (page.total ? `<div class="table-frame"><table aria-label="${copy("competitionHistory")}">
        <thead><tr><th scope="col">${copy("year")}</th><th scope="col">${copy("competition")}</th><th scope="col">${copy("finish")}</th><th scope="col">${copy("action")}</th></tr></thead>
        <tbody>${page.items.map(({ id, year, competition, place, pending, editable, removal_pending }) => `<tr data-honour-row="${id}" tabindex="-1">
          <td>${year}</td><td>${escape(competition)}</td><td>${place === null ? copy("noFinishRecorded") : places[place - 1]}
          ${pending ? `<small class="pending"> · ${removal_pending ? copy("pendingRemoval") : copy("pending2")}</small>` : ""}</td>
          <td>${editable ? `<button type="button" class="row-link" data-edit-honour="${id}"
            aria-label="${escape(copy("editCompetitionPodium", competition, year))}">${copy("editTopThree")}</button>` : ""}</td></tr>`).join("")}</tbody>
        </table></div>
        ${page.total > pageSize ? `<div class="pager"><span role="status">${copy("pageRange", offset + 1, offset + page.items.length, page.total)}</span>
          <div class="actions">
            <button class="button" type="button" data-honour-step="-1" ${offset ? "" : "disabled"}>${copy("previous")}</button>
            <button class="button" type="button" data-honour-step="1" ${offset + pageSize >= page.total ? "disabled" : ""}>${copy("next")}</button>
          </div></div>` : ""}`
        : '<p class="empty">' + copy("thereAreNoFinishesInTheCompetition") + '</p>');
    } catch (error) {
      host.innerHTML = '<p class="field-error" role="alert"></p>';
      const message = host.querySelector("p")!;
      message.textContent = editorError(error);
    } finally {
      host.removeAttribute("aria-busy");
    }
  }

  async function open(id?: number): Promise<void> {
    const podium = id === undefined ? latestYear === null ? null : {
      year: null, year_max: latestYear, competition: copy("addTopThreeFinish"), year_editable: true, can_remove: false,
      clubs: [{ id: owner, label: ownerName }, { id: -1, label: "" }, { id: -1, label: "" }],
    } : await invoke<Podium>("club_podium", { owner, id });
    if (!podium || !host.isConnected) return;
    const dialog = document.createElement("dialog");
    dialog.className = "club-podium-dialog";
    dialog.setAttribute("aria-labelledby", "honour-heading");
    dialog.innerHTML = `<h2 id="honour-heading">${escape(podium.competition)}</h2>
      <form id="honour-form" autocomplete="off" novalidate>
        ${id === undefined ? `<div class="club-field"><label for="honour-competition">${copy("competition")}</label>
          ${searchCombo("honour-competition", { name: "competition", placeholder: copy("searchForACompetition") })}
        </div>` : ""}
        <div class="club-field"><label for="honour-year">${copy("year")}</label>
          <input id="honour-year" name="year" type="number" min="1" max="${Math.max(podium.year ?? 0, podium.year_max)}" step="1" required
            value="${podium.year ?? ""}" ${podium.year_editable ? "" : "readonly"}>
        </div>
        ${podium.clubs.map(({ id, label }, index) => {
          const key = `honour-place-${index}`;
          return `<div class="club-field"><label for="${key}">${places[index]}</label>
            <div class="club-reference">${searchCombo(key, { name: key, choice: String(id), value: id === -1 ? "" : label })}
              <button class="button" type="button" data-clear-place="${index}"
                aria-label="${copy("removePodiumClub", index + 1)}">${copy("remove")}</button>
            </div></div>`;
        }).join("")}
        <div data-form-error></div>
        <div class="actions"><button type="button" class="button" data-cancel-honour>${copy("cancel")}</button>
          ${podium.can_remove ? '<button type="button" class="button" data-remove-honour>' + copy("stageRemoval") + '</button>' : ""}
          <button type="submit" class="button primary">${copy("stageTopThree")}</button>
        </div>
      </form>`;
    host.closest(".profile-sheet")!.append(dialog);
    const form = dialog.querySelector("form")!;
    const yearInput = form.querySelector<HTMLInputElement>("#honour-year")!;
    if (podium.year !== null && podium.year > podium.year_max) {
      yearInput.addEventListener("input", () => {
        yearInput.max = String(yearInput.valueAsNumber === podium.year ? podium.year : podium.year_max);
      });
    }
    const cancel = form.querySelector<HTMLButtonElement>("[data-cancel-honour]")!;
    const prepare = form.querySelector<HTMLButtonElement>('[type="submit"]')!;
    const remove = form.querySelector<HTMLButtonElement>("[data-remove-honour]");
    let saving = false;
    const focusAction = () => (host.querySelector<HTMLElement>(id === undefined ? "[data-add-honour]" : `[data-edit-honour="${id}"]`)
      ?? host.querySelector<HTMLElement>(`[data-honour-row="${id}"]`))?.focus();
    cancel.addEventListener("click", () => dialog.close());
    dialog.addEventListener("cancel", (event) => { if (saving) event.preventDefault(); });
    dialog.addEventListener("close", () => {
      dialog.remove();
      focusAction();
    }, { once: true });
    const competitionInput = form.querySelector<HTMLInputElement>("#honour-competition");
    if (competitionInput) mountSearchCombo(competitionInput, {
      pageSize: 50,
      async load(query, start) {
        const page = await invoke<Page<{ id: number; label: string }>>("find_club_honour_competitions", { owner, query, start });
        return { total: page.total, items: page.items.map(({ id, label }) => ({ value: id, label })) };
      },
    });
    podium.clubs.forEach((_, index) => {
      const input = form.querySelector<HTMLInputElement>(`#honour-place-${index}`)!;
      const combo = mountSearchCombo(input, {
        pageSize: 50,
        async load(query, start) {
          const page = await invoke<Page<Club>>("find_clubs", { query, start });
          return { total: page.total, items: page.items.map(({ id, name }) => ({ value: id, label: name })) };
        },
      });
      form.querySelector<HTMLButtonElement>(`[data-clear-place="${index}"]`)!
        .addEventListener("click", () => combo.setSelection("-1", ""));
    });
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      if (saving || !validateProfileForm(form)) return;
      const data = new FormData(form);
      const competition = data.get("competition");
      if (id === undefined && !competition) {
        showProfileError(form, copy("chooseACompetitionFromTheSuggestions"), "honour-competition");
        return;
      }
      const edit = { ...(id === undefined ? { competition: Number(competition) } : { id }),
        year: Number(data.get("year")), clubs: places.map((_, index) => Number(data.get(`honour-place-${index}`) || -1)) };
      prepareChange(edit);
    });
    if (id !== undefined) remove?.addEventListener("click", () => prepareChange({ remove: id }));
    function prepareChange(edit: PodiumEdit): void {
      if (saving) return;
      void work(async () => {
        saving = cancel.disabled = prepare.disabled = true;
        if (remove) remove.disabled = true;
        try {
          await submit(edit);
          dialog.close();
          await load(id === undefined ? 0 : start);
          focusAction();
        } catch (error) {
          showProfileError(form, error);
        } finally {
          saving = cancel.disabled = prepare.disabled = false;
          if (remove) remove.disabled = false;
        }
      });
    }
    dialog.showModal();
  }
  host.addEventListener("click", (event) => {
    if (host.hasAttribute("aria-busy")) return;
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
    if (button?.dataset.editHonour !== undefined) {
      void work(() => open(Number(button.dataset.editHonour)));
    } else if (button?.hasAttribute("data-add-honour")) {
      void work(() => open());
    } else if (button?.dataset.honourStep) {
      const step = Number(button.dataset.honourStep);
      void load(start + step * pageSize).then(() => {
        (host.querySelector<HTMLButtonElement>(`[data-honour-step="${step}"]:enabled`)
          ?? host.querySelector<HTMLButtonElement>("[data-honour-step]:enabled"))?.focus();
      });
    }
  });
  return {
    show() {
      if (!loaded && !host.hasAttribute("aria-busy")) void load(0);
    },
    open,
  };
}
