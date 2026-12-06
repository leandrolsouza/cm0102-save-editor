import { invoke } from "@tauri-apps/api/core";
import { editorError } from "./editor-errors";
import { locale, t } from "./i18n";
import { mountSearchCombo, searchCombo } from "./search-combo";

export type OverviewClub = { id: number; name: string };
export type OverviewSearchResult = OverviewClub & { kind: "club" | "player"; club: string | null };
export type QuickSquadField = "fitness" | "morale";
export type QuickSquadBatch = { id: number; field: QuickSquadField; club: string };

type Preview = {
  id: number;
  rows: { name: string; before: number; after: number }[];
  skipped: number;
  unchanged: number;
  already_staged: number;
};
type Page<T> = { items: T[]; total: number };

export type OverviewState = {
  club: OverviewClub | undefined;
  squad: number | null;
  field: QuickSquadField;
  minimum: string;
  preview?: Preview;
};

export const quickSquadLabel = (field: QuickSquadField) => t(field === "fitness" ? "quickFitness" : "quickMorale");

type OverviewOptions = {
  name: string;
  date: string | null;
  managedClubs: OverviewClub[];
  reviewStatus: string;
  hasChanges: boolean;
  escape: (text: string) => string;
  openResult: (item: OverviewSearchResult) => void;
  openClub: (club: OverviewClub, section: "identity" | "finance") => void;
  openRoster: (club: OverviewClub) => void;
  openReview: () => void;
  run: (action: () => Promise<void>) => void;
  canInteract: () => boolean;
  prepare: (id: number) => Promise<void>;
};

export function renderOverview(root: HTMLElement, state: OverviewState, options: OverviewOptions): void {
  const { name, date, managedClubs, escape } = options;
  const club = state.club;
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 });
  const formatValue = (value: number) => state.field === "fitness"
    ? new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 2 }).format(value / 10000)
    : number.format(value);
  root.innerHTML = `
    <section class="save-overview" aria-labelledby="overview-heading">
      <header>
        <h1 id="overview-heading">${t("saveOverview")}</h1>
        <div class="overview-save"><strong>${escape(name)}</strong>
          ${date ? `<span class="muted">${escape(t("overviewDate", { date }))}</span>` : ""}</div>
      </header>
      <div class="overview-search">
        <label for="overview-search">${t("searchSave")}</label>
        ${searchCombo("overview-search", { placeholder: t("searchName") })}
      </div>
      <div class="overview-shortcuts">
        <section class="panel overview-club" aria-labelledby="overview-club-heading">
          <h2 id="overview-club-heading">${t("club")}</h2>
          ${managedClubs.length > 1 ? `<label for="overview-managed">${t("managedClubs")}</label>
            <select id="overview-managed">
              <option value="">${t("quickClubSearch")}</option>
              ${managedClubs.map(({ id, name }) => `<option value="${id}"${club?.id === id ? " selected" : ""}>${escape(name)}</option>`).join("")}
            </select>` : ""}
          <label for="overview-club-search">${t("quickClubSearch")}</label>
          ${searchCombo("overview-club-search", { value: club?.name, placeholder: t("searchName") })}
          ${club ? `<div class="overview-actions">
            <button id="overview-open-club" class="button" type="button">${t(managedClubs.some(({ id }) => id === club.id) ? "myClub" : "clubProfile")}</button>
            <button id="overview-roster" class="button" type="button">${t("roster")}</button>
            <button id="overview-finance" class="button" type="button">${t("clubFinanceShortcut")}</button>
          </div>` : ""}
        </section>
        <section class="panel overview-review" aria-labelledby="overview-review-heading">
          <h2 id="overview-review-heading">${t("pendingChanges")}</h2>
          <p class="${options.hasChanges ? "pending" : "muted"}">${escape(options.reviewStatus)}</p>
          <button id="overview-review" class="button" type="button">${t("review")}</button>
        </section>
      </div>
      <section class="panel overview-quick" aria-labelledby="overview-quick-heading">
        <h2 id="overview-quick-heading">${t("quickSquad")}</h2>
        ${club ? `<p class="muted overview-quick-club">${escape(club.name)}</p>` : ""}
        ${club ? `
          <form id="overview-quick-form">
            <fieldset class="overview-quick-fields">
              <legend class="sr-only">${t("quickSquad")}</legend>
              <div class="overview-operations">
                ${(["fitness", "morale"] as const).map((field) => `<button type="button" class="button" data-quick-field="${field}" aria-pressed="${state.field === field}">${quickSquadLabel(field)}</button>`).join("")}
              </div>
              <div class="overview-quick-inputs">
                <div><label for="overview-squad">${t("team")}</label>
                  <select id="overview-squad">
                    <option value=""${state.squad === null ? " selected" : ""}>${t("all")}</option>
                    <option value="1"${state.squad === 1 ? " selected" : ""}>${t("firstTeam")}</option>
                    <option value="2"${state.squad === 2 ? " selected" : ""}>${t("reserves")}</option>
                  </select>
                </div>
                <div><label for="overview-minimum">${t(state.field === "fitness" ? "quickFitnessMinimum" : "quickMoraleMinimum")}</label>
                  <input id="overview-minimum" type="number" required value="${escape(state.minimum)}"
                    ${state.field === "fitness" ? 'min="0" max="100" step="0.01"' : 'min="1" max="20" step="1"'}>
                </div>
                <button class="button primary" type="submit">${t("quickPreview")}</button>
              </div>
            </fieldset>
          </form>
          <p id="overview-quick-error" role="alert" class="overview-quick-error" hidden></p>
          <div id="overview-preview"></div>
        ` : `<p class="muted">${t("quickChooseClub")}</p>`}
      </section>
    </section>`;

  const globalSearch = root.querySelector<HTMLInputElement>("#overview-search")!;
  mountSearchCombo(globalSearch, {
    pageSize: 16,
    selectFirstOnEnter: true,
    async load(query, start) {
      const page = await invoke<Page<OverviewSearchResult>>("search_save", { query, start });
      return { total: page.total, items: page.items.map((item) => ({
        value: item,
        label: item.name,
        detail: item.kind === "club" ? t("club") : item.club ?? t("players"),
      })) };
    },
    onSelect: options.openResult,
  });

  function changeClub(club: OverviewClub | undefined, focus: string): void {
    if (!options.canInteract()) return;
    state.club = club;
    state.preview = undefined;
    renderOverview(root, state, options);
    root.querySelector<HTMLElement>(focus)?.focus();
  }

  mountSearchCombo(root.querySelector<HTMLInputElement>("#overview-club-search")!, {
    pageSize: 50,
    async load(query, start) {
      const page = await invoke<Page<OverviewClub>>("find_clubs", { query, start });
      return { total: page.total, items: page.items.map((item) => ({ value: item, label: item.name })) };
    },
    onSelect: (item) => changeClub(item, "#overview-club-search"),
  });
  const managed = root.querySelector<HTMLSelectElement>("#overview-managed");
  managed?.addEventListener("change", () => changeClub(managedClubs.find(({ id }) => String(id) === managed.value),
    managed.value ? "#overview-managed" : "#overview-club-search"));
  root.querySelector("#overview-review")!.addEventListener("click", options.openReview);
  if (!club) return;
  root.querySelector("#overview-open-club")!.addEventListener("click", () => options.openClub(club, "identity"));
  root.querySelector("#overview-roster")!.addEventListener("click", () => options.openRoster(club));
  root.querySelector("#overview-finance")!.addEventListener("click", () => options.openClub(club, "finance"));

  const form = root.querySelector<HTMLFormElement>("#overview-quick-form")!;
  const fields = form.querySelector<HTMLFieldSetElement>("fieldset")!;
  const squad = form.querySelector<HTMLSelectElement>("#overview-squad")!;
  const minimum = form.querySelector<HTMLInputElement>("#overview-minimum")!;
  const error = root.querySelector<HTMLElement>("#overview-quick-error")!;
  const previewRoot = root.querySelector<HTMLElement>("#overview-preview")!;
  const showError = (reason: unknown) => {
    error.textContent = editorError(reason);
    error.hidden = false;
  };

  function renderPreview(focus = false): void {
    const preview = state.preview;
    if (!preview) {
      previewRoot.replaceChildren();
      return;
    }
    previewRoot.innerHTML = `
      <h3 id="overview-preview-heading" tabindex="-1">${t("quickPreviewHeading")}</h3>
      <p><strong>${escape(club!.name)}</strong> · ${squad.selectedOptions[0].text} · ${t("quickChangedCount", { count: number.format(preview.rows.length) })}</p>
      <p class="muted overview-preview-status">
        ${preview.unchanged ? `<span>${t("quickUnchangedCount", { count: number.format(preview.unchanged) })}</span>` : ""}
        ${preview.skipped ? `<span>${t("quickSkippedCount", { count: number.format(preview.skipped) })}</span>` : ""}
        ${preview.already_staged ? `<span>${t("quickAlreadyStagedCount", { count: number.format(preview.already_staged) })}</span>` : ""}
      </p>
      ${preview.rows.length ? `
        <div class="table-frame overview-preview-table" role="region" aria-labelledby="overview-preview-heading" tabindex="0">
          <table>
            <thead><tr><th scope="col">${t("players")}</th><th scope="col">${t("quickCurrentValue")}</th><th scope="col">${t("newValue")}</th></tr></thead>
            <tbody>${preview.rows.map(({ name, before, after }) => `<tr>
              <th scope="row">${escape(name)}</th>
              <td>${formatValue(before)}</td>
              <td class="pending">${formatValue(after)}</td>
            </tr>`).join("")}</tbody>
          </table>
        </div>
        <button id="overview-prepare" class="button primary" type="button">${t("stageChanges")}</button>` : ""}
    `;
    const prepare = previewRoot.querySelector<HTMLButtonElement>("#overview-prepare");
    prepare?.addEventListener("click", () => options.run(async () => {
      fields.disabled = true;
      prepare.disabled = true;
      error.hidden = true;
      try {
        await options.prepare(preview.id);
      } catch (reason) {
        state.preview = undefined;
        renderPreview();
        showError(reason);
      } finally {
        fields.disabled = false;
        prepare.disabled = false;
      }
    }));
    if (focus) {
      previewRoot.querySelector<HTMLElement>("#overview-preview-heading")?.focus({ preventScroll: true });
      previewRoot.scrollIntoView({ block: "end" });
    }
  }

  function invalidatePreview(): void {
    state.preview = undefined;
    error.hidden = true;
    renderPreview();
  }

  form.querySelectorAll<HTMLButtonElement>("[data-quick-field]").forEach((button) => {
    button.addEventListener("click", () => {
      const field = button.dataset.quickField as QuickSquadField;
      if (field === state.field) return;
      state.field = field;
      state.minimum = field === "fitness" ? "95" : "20";
      state.preview = undefined;
      renderOverview(root, state, options);
      root.querySelector<HTMLButtonElement>(`[data-quick-field="${field}"]`)?.focus();
    });
  });
  minimum.addEventListener("input", () => {
    state.minimum = minimum.value;
    invalidatePreview();
  });
  squad.addEventListener("change", () => {
    state.squad = squad.value ? Number(squad.value) : null;
    invalidatePreview();
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    options.run(async () => {
      invalidatePreview();
      fields.disabled = true;
      try {
        const target = minimum.valueAsNumber;
        const preview = await invoke<Preview>("preview_quick_squad", {
          club: club.id, squad: state.squad, field: state.field,
          minimum: state.field === "fitness" ? Math.round(target * 100) : target,
        });
        if (form.isConnected) {
          state.preview = preview;
          renderPreview(true);
        }
      } catch (reason) {
        showError(reason);
      } finally {
        fields.disabled = false;
      }
    });
  });
  renderPreview();
}
