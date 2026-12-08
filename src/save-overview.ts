import { invoke } from "@tauri-apps/api/core";
import { attributeGroupLabel } from "./attribute-labels";
import { editorError } from "./editor-errors";
import { icon } from "./icons";
import { locale, t } from "./i18n";
import { resolveCopy } from "./profile-copy";

export type OverviewClub = { id: number; name: string };
const quickActions = {
  fitness: "quickFitness", morale: "quickMorale", recover: "quickRecover", heal: "quickHeal",
  suspensions: "quickSuspensions", cash: "quickCash", abilities: "quickAbilities", attributes: "quickAttributes",
} as const;
type QuickAction = keyof typeof quickActions;
export type QuickSquadBatch = { id: number; action: QuickAction; field: string; club: string };

type QuickPlan = {
  id: number;
  has_changes: boolean;
  players: { id: number; name: string }[];
  skipped: number;
  already_staged: number;
};

export type OverviewState = {
  club: OverviewClub | undefined;
  squad: number | null;
  field: QuickAction;
  minimum: string;
  ca?: string;
  pa?: string;
  cash?: string;
  matchFitness?: boolean;
  groups?: Set<string>;
};

export const quickSquadLabel = (action: QuickAction) => t(quickActions[action]);

const attributeGroups = { technical: "Técnicos", mental: "Mentais", physical: "Físicos", goalkeeping: "Goleiro" } as const;
const defaultGroups = new Set(["technical", "mental", "physical"]);

function pounds(value: number, compact = false): string {
  return new Intl.NumberFormat(locale, {
    style: "currency", currency: "GBP", maximumFractionDigits: 0, notation: compact ? "compact" : "standard",
  }).format(value);
}

function quickInputs(state: OverviewState, escape: OverviewOptions["escape"]): string {
  switch (state.field) {
    case "fitness":
    case "morale":
      return `<div><label for="overview-minimum">${t(state.field === "fitness" ? "quickFitnessMinimum" : "quickMoraleMinimum")}</label>
        <input id="overview-minimum" name="minimum" type="number" required value="${escape(state.minimum)}"
          ${state.field === "fitness" ? 'min="0" max="100" step="0.01"' : 'min="1" max="20" step="1"'}></div>`;
    case "recover":
      return `<div><p class="muted overview-quick-hint">${t("quickRecoveryTargets")}</p>
        <label class="quick-check"><input name="match-fitness" type="checkbox"${state.matchFitness ? " checked" : ""}> ${t("quickIncludeMatchFitness")}</label></div>`;
    case "abilities":
      return `<div><label for="quick-ca">${t("quickMinimumCa")}</label>
          <input id="quick-ca" name="ca" type="number" min="1" max="200" value="${escape(state.ca ?? "200")}" aria-describedby="quick-ability-hint"></div>
        <div><label for="quick-pa">${t("quickMinimumPa")}</label>
          <input id="quick-pa" name="pa" type="number" min="1" max="200" value="${escape(state.pa ?? "200")}" aria-describedby="quick-ability-hint"></div>`;
    case "attributes":
      return `<fieldset class="overview-attribute-groups"><legend>${t("quickAttributeGroups")}</legend>
        ${Object.entries(attributeGroups).map(([key, label]) => `<label class="quick-check">
          <input name="attribute-group" type="checkbox" value="${key}"${(state.groups ?? defaultGroups).has(key) ? " checked" : ""}>
          ${escape(resolveCopy(attributeGroupLabel(label)))}</label>`).join("")}
        </fieldset>`;
    case "cash":
      return `<div><label for="quick-cash">${t("quickCashAmount")}</label>
        <input id="quick-cash" name="credit" type="number" required min="1" max="2000000000" step="1" value="${escape(state.cash ?? "10000000")}" aria-describedby="quick-cash-hint"></div>
        <div class="overview-actions">${[10_000_000, 50_000_000].map((amount) => `<button type="button" class="button" data-quick-cash="${amount}">+${escape(pounds(amount, true))}</button>`).join("")}</div>`;
    default: return "";
  }
}

type OverviewOptions = {
  managedClubs: OverviewClub[];
  escape: (text: string) => string;
  openClub: (club: OverviewClub, section: "identity" | "finance") => void;
  openRoster: (club: OverviewClub) => void;
  run: (action: () => Promise<void>) => void;
  prepare: (id: number, players: number[] | null) => Promise<void>;
};

export function renderOverview(root: HTMLElement, state: OverviewState, options: OverviewOptions): void {
  const { managedClubs, escape } = options;
  const club = state.club;
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 });
  const selectable = state.field === "abilities" || state.field === "attributes";
  root.innerHTML = `
    <section class="save-overview" aria-labelledby="overview-heading">
      <h1 id="overview-heading" class="sr-only">${t("overviewNav")}</h1>
      <section class="panel overview-club" aria-labelledby="overview-club-heading">
        <h2 id="overview-club-heading">${club ? escape(club.name) : t("club")}</h2>
        ${club ? `
          <div class="overview-actions">
            <button id="overview-open-club" class="button" type="button">${icon("club")}${t("myClub")}</button>
            <button id="overview-roster" class="button" type="button">${icon("roster")}${t("roster")}</button>
            <button id="overview-finance" class="button" type="button">${icon("finance")}${t("clubFinanceShortcut")}</button>
          </div>` : managedClubs.length ? `<ul class="overview-managed-clubs">${managedClubs.map(({ name }) => `<li>${escape(name)}</li>`).join("")}</ul>`
            : `<p class="muted">${t("managedClubUnavailable")}</p>`}
      </section>
      <section class="panel overview-quick" aria-labelledby="overview-quick-heading">
        <h2 id="overview-quick-heading">${t("quickSquad")}</h2>
        ${club ? `
          <form id="overview-quick-form" autocomplete="off">
            <fieldset class="overview-quick-fields">
              <legend class="sr-only">${t("quickSquad")}</legend>
              <div class="overview-operations">
                ${(Object.keys(quickActions) as QuickAction[]).map((field) => `<button type="button" class="button" data-quick-field="${field}" aria-pressed="${state.field === field}">${icon(field)}${quickSquadLabel(field)}</button>`).join("")}
              </div>
              <div class="overview-quick-inputs">
                ${state.field !== "cash" ? `<div><label for="overview-squad">${t("team")}</label>
                  <select id="overview-squad">
                    <option value=""${state.squad === null ? " selected" : ""}>${t("all")}</option>
                    <option value="1"${state.squad === 1 ? " selected" : ""}>${t("firstTeam")}</option>
                    <option value="2"${state.squad === 2 ? " selected" : ""}>${t("reserves")}</option>
                  </select>
                </div>` : ""}
                ${quickInputs(state, escape)}
                ${selectable ? `<button class="button" id="quick-choose-players" type="button" aria-haspopup="dialog" aria-describedby="quick-selection-status">${icon("roster")}${t("quickChoosePlayers")}</button>` : ""}
                <button class="button primary" type="submit">${icon("check")}${t("stageChanges")}</button>
              </div>
              ${selectable ? '<p class="muted overview-quick-hint" id="quick-selection-status" role="status" hidden></p>' : ""}
              ${state.field === "abilities" ? `<p class="muted overview-quick-hint" id="quick-ability-hint">${t("quickAbilityHelp")}</p>` : ""}
              ${state.field === "cash" ? `<p class="muted overview-quick-hint" id="quick-cash-hint">${t("quickCashHelp")}</p>` : ""}
            </fieldset>
          </form>
          <p id="overview-quick-error" role="alert" class="overview-quick-error" hidden></p>
          ${selectable ? `<dialog id="quick-player-dialog" class="quick-player-dialog" aria-labelledby="quick-player-heading">
            <h2 id="quick-player-heading">${t("quickChoosePlayers")}</h2>
            <label for="quick-player-search">${t("quickFindPlayer")}</label>
            <input id="quick-player-search" type="search" autocomplete="off" autofocus>
            <div class="overview-actions">
              <button class="button" type="button" id="quick-select-all">${t("quickSelectAll")}</button>
              <button class="button" type="button" id="quick-select-none">${t("quickSelectNone")}</button>
            </div>
            <fieldset class="quick-player-list">
              <legend class="sr-only">${t("players")}</legend>
              <div id="quick-player-options"></div>
              <p id="quick-player-empty" class="muted" hidden>${t("quickNoPlayerMatches")}</p>
            </fieldset>
            <p id="quick-player-count" role="status"></p>
            <form method="dialog" class="actions">
              <button class="button" value="cancel" type="submit">${t("cancel")}</button>
              <button class="button primary" value="apply" type="submit" id="quick-confirm-players">${t("quickConfirmPlayers")}</button>
            </form>
          </dialog>` : ""}
        ` : `<p class="muted">${t("quickRequiresManagedClub")}</p>`}
      </section>
    </section>`;

  if (!club) return;
  root.querySelector("#overview-open-club")!.addEventListener("click", () => options.openClub(club, "identity"));
  root.querySelector("#overview-roster")!.addEventListener("click", () => options.openRoster(club));
  root.querySelector("#overview-finance")!.addEventListener("click", () => options.openClub(club, "finance"));

  const form = root.querySelector<HTMLFormElement>("#overview-quick-form")!;
  const fields = form.querySelector<HTMLFieldSetElement>("fieldset")!;
  const squad = form.querySelector<HTMLSelectElement>("#overview-squad");
  const error = root.querySelector<HTMLElement>("#overview-quick-error")!;
  const choosePlayers = form.querySelector<HTMLButtonElement>("#quick-choose-players");
  const selectionStatus = form.querySelector<HTMLElement>("#quick-selection-status");
  let selected: number[] | null = null;
  let chosenPlan: QuickPlan | undefined;

  function report(message: string, failed = false): void {
    error.textContent = message;
    error.classList.toggle("error", failed);
    error.hidden = false;
  }

  function runQuick(action: () => Promise<void>): void {
    options.run(async () => {
      fields.disabled = true;
      error.hidden = true;
      try {
        await action();
      } catch (reason) {
        chosenPlan = undefined;
        report(editorError(reason), true);
      } finally {
        fields.disabled = false;
      }
    });
  }

  async function planQuick(includePlayers: boolean): Promise<QuickPlan | undefined> {
    const kind = state.field;
    const groups = state.groups ?? defaultGroups;
    const action = {
      kind,
      minimum: Math.round(Number(state.minimum) * (kind === "fitness" ? 100 : 1)),
      match_fitness: state.matchFitness ?? false,
      ca: state.ca === "" ? null : Number(state.ca ?? 200),
      pa: state.pa === "" ? null : Number(state.pa ?? 200),
      credit: Number(state.cash ?? 10_000_000),
      ...Object.fromEntries(Object.keys(attributeGroups).map((group) => [group, groups.has(group)])),
    };
    const plan = await invoke<QuickPlan>("plan_quick_squad", {
      club: club!.id, squad: kind === "cash" ? null : state.squad, action, includePlayers,
    });
    if (plan.has_changes) return plan;
    report([
      t("quickNoChanges"),
      plan.skipped ? t("quickFieldUnavailable", { count: number.format(plan.skipped) }) : "",
      plan.already_staged ? t("quickAlreadyStagedCount", { count: number.format(plan.already_staged) }) : "",
    ].filter(Boolean).join(" "));
  }

  if (choosePlayers && selectionStatus) {
    const dialog = root.querySelector<HTMLDialogElement>("#quick-player-dialog")!;
    const search = dialog.querySelector<HTMLInputElement>("#quick-player-search")!;
    const list = dialog.querySelector<HTMLElement>("#quick-player-options")!;
    const empty = dialog.querySelector<HTMLElement>("#quick-player-empty")!;
    const count = dialog.querySelector<HTMLElement>("#quick-player-count")!;
    const apply = dialog.querySelector<HTMLButtonElement>("#quick-confirm-players")!;
    const selectAll = dialog.querySelector<HTMLButtonElement>("#quick-select-all")!;
    const fold = (value: string) => value.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase(locale);
    let players: { id: number; name: string; label: HTMLLabelElement; input: HTMLInputElement }[] = [];
    let pickerPlan: QuickPlan | undefined;

    function refreshCount(): void {
      const total = players.filter(({ input }) => input.checked).length;
      count.textContent = t("quickSelectedCount", { count: number.format(total), total: number.format(players.length) });
      apply.disabled = total === 0;
    }
    function filterPlayers(): void {
      const query = fold(search.value.trim());
      for (const player of players) player.label.hidden = !player.name.includes(query);
      empty.hidden = players.some(({ label }) => !label.hidden);
      selectAll.disabled = !empty.hidden;
      selectAll.textContent = t(query ? "quickSelectMatches" : "quickSelectAll");
    }
    search.addEventListener("input", filterPlayers);
    list.addEventListener("change", refreshCount);
    selectAll.addEventListener("click", () => {
      for (const { label, input } of players) input.checked = !label.hidden;
      refreshCount();
    });
    dialog.querySelector("#quick-select-none")!.addEventListener("click", () => {
      for (const { input } of players) input.checked = false;
      refreshCount();
    });
    dialog.addEventListener("close", () => {
      if (dialog.returnValue !== "apply") return;
      const ids = players.filter(({ input }) => input.checked).map(({ id }) => id);
      selected = ids.length === players.length ? null : ids;
      chosenPlan = pickerPlan;
      selectionStatus.hidden = selected === null;
      selectionStatus.textContent = count.textContent;
    });
    choosePlayers.addEventListener("click", () => {
      if (!form.reportValidity()) return;
      runQuick(async () => {
        const plan = chosenPlan ?? await planQuick(true);
        if (!plan || !form.isConnected) return;
        pickerPlan = plan;
        list.innerHTML = plan.players.map(({ id, name }) => `<label class="quick-check">
          <input type="checkbox"${selected === null || selected.includes(id) ? " checked" : ""}>
          ${escape(name)}</label>`).join("");
        players = [...list.querySelectorAll<HTMLLabelElement>("label")].map((label, index) => ({
          id: plan.players[index].id,
          name: fold(plan.players[index].name),
          label,
          input: label.querySelector("input")!,
        }));
        search.value = "";
        filterPlayers();
        refreshCount();
        // Enable the opener before showing the dialog so focus can return to it.
        fields.disabled = false;
        choosePlayers.focus();
        dialog.returnValue = "cancel";
        dialog.showModal();
      });
    });
  }

  form.querySelectorAll<HTMLButtonElement>("[data-quick-field]").forEach((button) => {
    button.addEventListener("click", () => {
      const field = button.dataset.quickField as QuickAction;
      if (field === state.field) return;
      state.field = field;
      state.minimum = field === "fitness" ? "95" : "20";
      renderOverview(root, state, options);
      root.querySelector<HTMLButtonElement>(`[data-quick-field="${field}"]`)?.focus();
    });
  });
  function readInputs(): void {
    const data = new FormData(form);
    state.squad = squad ? (squad.value ? Number(squad.value) : null) : state.squad;
    if (data.has("minimum")) state.minimum = String(data.get("minimum"));
    if (data.has("ca")) state.ca = String(data.get("ca"));
    if (data.has("pa")) state.pa = String(data.get("pa"));
    if (data.has("credit")) state.cash = String(data.get("credit"));
    if (state.field === "recover") state.matchFitness = data.has("match-fitness");
    if (state.field === "attributes") state.groups = new Set(data.getAll("attribute-group").map(String));
    selected = null;
    chosenPlan = undefined;
    if (selectionStatus) {
      selectionStatus.hidden = true;
      selectionStatus.textContent = "";
    }
    error.hidden = true;
  }
  form.addEventListener("input", readInputs);
  form.querySelectorAll<HTMLButtonElement>("[data-quick-cash]").forEach((button) => {
    button.addEventListener("click", () => {
      form.querySelector<HTMLInputElement>("#quick-cash")!.value = button.dataset.quickCash!;
      readInputs();
    });
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    runQuick(async () => {
      const plan = chosenPlan ?? await planQuick(false);
      if (plan) await options.prepare(plan.id, selected);
    });
  });
}
