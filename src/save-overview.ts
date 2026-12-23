import { invoke } from "@tauri-apps/api/core";
import { attributeGroupLabel, attributeLabel } from "./attribute-labels";
import { clubTerm } from "./club-translation";
import { formatMoney } from "./currency";
import { formatDate } from "./dates";
import { editorError } from "./editor-errors";
import { mountRivalEditor, rivalInputs, rivalPreview } from "./destroy-rival";
import { icon } from "./icons";
import { locale, t } from "./i18n";
import { playerPositionFitBadge, type PlayerPositionFit } from "./player-position";
import { displayMoney, resolveCopy } from "./profile-copy";
import { moneyMarkup } from "./money-display";
import { staffAttributeLabel } from "./staff";
import { mountSearchCombo, searchCombo, type SearchOption } from "./search-combo";

export type OverviewClub = { id: number; name: string };
const quickActions = {
  fitness: "quickFitness", morale: "quickMorale", recover: "quickRecover", heal: "quickHeal",
  suspensions: "quickSuspensions", cash: "quickCash", abilities: "quickAbilities", attributes: "quickAttributes",
  staff: "quickImproveStaff",
  renew_contracts: "quickRenewContracts",
  renew_staff_contracts: "quickRenewStaffContracts",
  destroy_rival: "quickDestroyRival",
} as const;
type QuickAction = keyof typeof quickActions;
const quickActionGroups = [
  ["quickGroupRecovery", ["fitness", "morale", "recover", "heal", "suspensions"]],
  ["quickGroupPerformance", ["abilities", "attributes", "staff"]],
  ["quickGroupContracts", ["renew_contracts", "renew_staff_contracts"]],
  ["clubFinanceShortcut", ["cash"]],
] as const;
const attributePresets = {
  goalkeeper: "quickGoalkeeper",
  full_back: "quickFullBack",
  wing_back: "quickWingBack",
  centre_back: "quickCentreBack",
  sweeper: "quickSweeper",
  defensive_midfielder: "quickDefensiveMidfielder",
  central_midfielder: "quickCentralMidfielder",
  wide_midfielder: "quickWideMidfielder",
  attacking_midfielder: "quickAttackingMidfielder",
  winger: "quickWinger",
  second_striker: "quickSecondStriker",
  striker: "quickStriker",
} as const;
type AttributePreset = keyof typeof attributePresets;
const widePresets = new Set<AttributePreset>(["full_back", "wing_back", "wide_midfielder", "winger"]);
const suggestionSides = { both: "quickBothSides", right: "quickRightSide", left: "quickLeftSide" } as const;
type SuggestionSide = keyof typeof suggestionSides;
const staffPresets = {
  outfield: "quickStaffOutfield",
  goalkeepers: "quickStaffGoalkeepers",
  scouting: "quickStaffScouting",
  physiotherapy: "quickStaffPhysiotherapy",
} as const;
type StaffPreset = keyof typeof staffPresets;
type QuickStageTarget = "squad" | "staff" | "staff_renewal";
export type QuickSquadBatch = { id: number; action: QuickAction | import("./player-transformation").TransformationPreset; field: string; club: string };

type QuickPlan = {
  id: number;
  has_changes: boolean;
  players: {
    change_count: number;
    id: number;
    name: string;
    suggestion: PlayerPositionFit | null;
    staff_role?: string;
    staff_suggested?: boolean;
    renewal?: { before: string; after: string; wage: number; suggested: boolean };
    attributes: { key: string; before: number; after: number }[];
  }[];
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
  preset?: AttributePreset;
  suggestionSide?: SuggestionSide;
  staffPreset?: StaffPreset;
  staffMinimum?: string;
  renewalYears?: string;
  staffRenewalYears?: string;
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
      return `<div><label for="quick-attribute-preset">${t("quickAttributePreset")}</label>
        <select id="quick-attribute-preset" name="attribute-preset">
          <option value="">${t("quickAttributeGroups")}</option>
          ${Object.entries(attributePresets).map(([key, label]) =>
            `<option value="${key}"${state.preset === key ? " selected" : ""}>${t(label)}</option>`).join("")}
        </select></div>
        ${state.preset && widePresets.has(state.preset) ? `<div>
          <label for="quick-suggestion-side">${t("quickSuggestionSide")}</label>
          <select id="quick-suggestion-side" name="suggestion-side">
            ${Object.entries(suggestionSides).map(([side, label]) =>
              `<option value="${side}"${(state.suggestionSide ?? "both") === side ? " selected" : ""}>${t(label)}</option>`).join("")}
          </select>
        </div>` : ""}
        ${state.preset ? "" : `<fieldset class="overview-attribute-groups"><legend>${t("quickAttributeGroups")}</legend>
        ${Object.entries(attributeGroups).map(([key, label]) => `<label class="quick-check">
          <input name="attribute-group" type="checkbox" value="${key}"${(state.groups ?? defaultGroups).has(key) ? " checked" : ""}>
          ${escape(resolveCopy(attributeGroupLabel(label)))}</label>`).join("")}
        </fieldset>`}`;
    case "cash":
      return `<div><label for="quick-cash">${t("quickCashAmount")}</label>
        <input id="quick-cash" name="credit" type="number" required min="1" max="2000000000" step="1" value="${escape(state.cash ?? "10000000")}" aria-describedby="quick-cash-hint"></div>
        <div class="overview-actions">${[10_000_000, 50_000_000].map((amount) => `<button type="button" class="button" data-quick-cash="${amount}">+${escape(pounds(amount, true))}</button>`).join("")}</div>`;
    case "staff":
      return `<div><label for="quick-staff-preset">${t("quickStaffFocus")}</label>
          <select id="quick-staff-preset" name="staff-preset">
            ${Object.entries(staffPresets).map(([key, label]) =>
              `<option value="${key}"${(state.staffPreset ?? "outfield") === key ? " selected" : ""}>${t(label)}</option>`).join("")}
          </select></div>
        <div><label for="quick-staff-minimum">${t("quickStaffMinimum")}</label>
          <input id="quick-staff-minimum" name="staff-minimum" type="number" min="1" max="20" required
            value="${escape(state.staffMinimum ?? "20")}"></div>`;
    case "renew_contracts":
    case "renew_staff_contracts":
      return `<div><label for="quick-renewal-years">${t("quickRenewalYears")}</label>
        <input id="quick-renewal-years" name="renewal-years" type="number" min="1" max="89" required
          value="${escape((state.field === "renew_staff_contracts" ? state.staffRenewalYears : state.renewalYears) ?? "3")}"></div>`;
    default: return "";
  }
}

type OverviewOptions = {
  managedClubs: OverviewClub[];
  summary?: Promise<ClubOverview>;
  escape: (text: string) => string;
  openClub: (club: OverviewClub, section: "identity" | "finance") => void;
  openRoster: (club: OverviewClub) => void;
  run: (action: () => Promise<void>) => void;
  loadNationalOffers: (query: string, start: number) => Promise<{ items: SearchOption<number>[]; total: number }>;
  prepareNationalOffer: (id: number) => Promise<void>;
  prepare: (id: number, players: number[] | null, target: QuickStageTarget) => Promise<void>;
  prepareRival: (id: number, selected: number[], cash: boolean, slots: Record<number, number>) => Promise<void>;
  loadRivals: (query: string, start: number) => Promise<{ items: SearchOption<OverviewClub>[]; total: number }>;
  rivalBalance: number;
};

type ClubOverview = {
  players: number;
  average_ca: number | null;
  balance: string | null;
  weekly_wages: number | null;
  estimated_budget: number | null;
};

async function showMetrics(container: HTMLElement, summary: Promise<ClubOverview>) {
  try {
    const data = await summary;
    if (!container.isConnected) return;
    const money = (amount: string | number | null) => amount === null ? "—" : moneyMarkup(displayMoney(amount));
    container.innerHTML = [
      [t("overviewBalance"), money(data.balance)],
      [t("overviewBudget"), money(data.estimated_budget)],
      [t("overviewWages"), money(data.weekly_wages)],
      [t("players"), data.players.toLocaleString(locale)],
      [t("overviewAverage"), data.average_ca?.toLocaleString(locale, { maximumFractionDigits: 1 }) ?? "—"],
    ].map(([label, value], index) => `<div><dt>${label}</dt><dd${index === 0 && Number(data.balance) < 0 ? ' class="error"' : ""}>${value}</dd></div>`).join("");
  } catch {
    container.outerHTML = `<p class="muted">${t("overviewUnavailable")}</p>`;
  }
}

export function renderOverview(root: HTMLElement, state: OverviewState, options: OverviewOptions): void {
  const { managedClubs, escape } = options;
  const club = state.club;
  const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 2 });
  const staff = state.field === "staff";
  const rival = state.field === "destroy_rival";
  const staffRenewal = state.field === "renew_staff_contracts";
  const staffPicker = staff || staffRenewal;
  const renewal = state.field === "renew_contracts" || staffRenewal;
  const selectable = state.field === "abilities" || state.field === "attributes" || staffPicker || renewal;
  const preset = state.field === "attributes" ? state.preset : undefined;
  const previewRequired = Boolean(preset) || staff || renewal || rival;
  const actionButton = (field: QuickAction) => {
    const actionIcon = field === "destroy_rival" ? "club" : field === "staff" ? "roster"
      : field === "renew_contracts" || field === "renew_staff_contracts" ? "calendar" : field;
    return `<button type="button" class="button" data-quick-field="${field}"
      aria-pressed="${state.field === field}">${icon(actionIcon)}<span>${quickSquadLabel(field)}</span></button>`;
  };
  root.innerHTML = `
    <section class="save-overview" aria-labelledby="overview-heading">
      <h1 id="overview-heading" class="sr-only">${t("overviewNav")}</h1>
      <section class="panel overview-club" aria-labelledby="overview-club-heading">
        <div class="overview-club-identity">
          <h2 id="overview-club-heading">${club ? escape(club.name) : t("club")}</h2>
        </div>
        ${club ? `
          <div class="overview-actions">
            <button id="overview-open-club" class="button" type="button">${icon("club")}${t("overviewClub")}</button>
            <button id="overview-national-offer" class="button" type="button">${icon("club")}${t("nationalManagerOffer")}</button>
            <button id="overview-roster" class="button" type="button">${icon("roster")}${t("roster")}</button>
            <button id="overview-finance" class="button" type="button">${icon("finance")}${t("clubFinanceShortcut")}</button>
          </div>` : managedClubs.length ? `<ul class="overview-managed-clubs">${managedClubs.map(({ name }) => `<li>${escape(name)}</li>`).join("")}</ul>`
            : `<p class="muted">${t("managedClubUnavailable")}</p>`}
        ${club ? '<dl class="overview-metrics"></dl>' : ""}
      </section>
      <section class="panel overview-quick" aria-labelledby="overview-quick-heading">
        <h2 id="overview-quick-heading">${t("quickSquad")}</h2>
        ${club ? `
          <form id="overview-quick-form" autocomplete="off">
            <fieldset class="overview-quick-fields">
              <legend class="sr-only">${t("quickSquad")}</legend>
              <div class="overview-quick-layout">
                <div class="overview-operations">
                  ${quickActionGroups.map(([label, actions]) => `<section class="overview-operation-group" aria-labelledby="${label}">
                    <h3 id="${label}">${t(label)}</h3>
                    ${actions.map(actionButton).join("")}
                  </section>`).join("")}
                  <div class="overview-rival-action">${actionButton("destroy_rival")}</div>
                </div>
                <section class="overview-quick-settings" aria-labelledby="overview-action-heading">
                  <h3 id="overview-action-heading">${quickSquadLabel(state.field)}</h3>
                  <div class="overview-quick-inputs">
                    ${state.field !== "cash" && !staffPicker && !rival ? `<div><label for="overview-squad">${t("team")}</label>
                      <select id="overview-squad">
                        <option value=""${state.squad === null ? " selected" : ""}>${t("all")}</option>
                        <option value="1"${state.squad === 1 ? " selected" : ""}>${t("firstTeam")}</option>
                        <option value="2"${state.squad === 2 ? " selected" : ""}>${t("reserves")}</option>
                      </select>
                    </div>` : ""}
                    ${rival ? rivalInputs() : quickInputs(state, escape)}
                    ${selectable && !previewRequired ? `<button class="button" id="quick-choose-players" type="button" aria-haspopup="dialog" aria-describedby="quick-selection-status">${icon("roster")}${t("quickChoosePlayers")}</button>` : ""}
                  </div>
                  ${selectable ? '<p class="muted overview-quick-hint" id="quick-selection-status" role="status" hidden></p>' : ""}
                  ${state.field === "abilities" ? `<p class="muted overview-quick-hint" id="quick-ability-hint">${t("quickAbilityHelp")}</p>` : ""}
                  ${state.field === "cash" ? `<p class="muted overview-quick-hint" id="quick-cash-hint">${t("quickCashHelp")}</p>` : ""}
                  <p id="quick-impact" role="status" hidden></p>
                  <p id="overview-quick-error" role="alert" class="overview-quick-error" hidden></p>
                  <button class="button primary overview-quick-submit" type="submit"${previewRequired ? ' aria-haspopup="dialog"' : ""}>${icon("check")}${t(previewRequired ? "quickPreviewAttributes" : "stageChanges")}</button>
                </section>
              </div>
            </fieldset>
          </form>
          ${rival ? rivalPreview() : ""}
          ${selectable ? `<dialog id="quick-player-dialog" class="quick-player-dialog${previewRequired ? " quick-preset-dialog" : ""}" aria-labelledby="quick-player-heading">
            <header class="quick-picker-header">
              <h2 id="quick-player-heading">${t(staffPicker || renewal ? quickActions[state.field] : preset ? attributePresets[preset] : "quickChoosePlayers")}</h2>
              ${previewRequired ? `<p class="muted">${t(staffRenewal ? "quickStaffRenewalHelp" : renewal ? "quickRenewalHelp" : "quickPresetPreviewHelp")}</p>` : ""}
            </header>
            <div class="quick-picker-toolbar">
              <div class="quick-picker-search">
                <label for="quick-player-search">${t(staffPicker ? "quickFindStaff" : "quickFindPlayer")}</label>
                <input id="quick-player-search" type="search" autocomplete="off" autofocus>
              </div>
              <div class="overview-actions">
                <button class="button" type="button" id="quick-select-all">${t("quickSelectAll")}</button>
                <button class="button" type="button" id="quick-select-none">${t("quickSelectNone")}</button>
              </div>
            </div>
            <fieldset class="quick-player-list">
              <legend class="sr-only">${t(staffPicker ? "staff" : "players")}</legend>
              <div id="quick-player-options"></div>
              <p id="quick-player-empty" class="muted" hidden>${t(staffPicker ? "quickNoStaffMatches" : "quickNoPlayerMatches")}</p>
            </fieldset>
            <footer class="quick-picker-footer">
              <p id="quick-player-count" role="status"></p>
              <form method="dialog" class="actions">
                <button class="button" value="cancel" type="submit">${t("cancel")}</button>
                <button class="button primary" value="apply" type="submit" id="quick-confirm-players">${t(previewRequired ? "stageChanges" : "quickConfirmPlayers")}</button>
              </form>
            </footer>
          </dialog>` : ""}
        ` : `<p class="muted">${t("quickRequiresManagedClub")}</p>`}
      </section>
    </section>`;

  if (!club) return;
  options.summary ??= invoke<ClubOverview>("club_overview", { id: club.id });
  void showMetrics(root.querySelector<HTMLElement>(".overview-metrics")!, options.summary);
  root.querySelector("#overview-open-club")!.addEventListener("click", () => options.openClub(club, "identity"));
  const nationalDialog = document.createElement("dialog");
  nationalDialog.className = "national-offer-dialog";
  nationalDialog.setAttribute("aria-labelledby", "national-offer-heading");
  nationalDialog.innerHTML = `<form autocomplete="off">
    <h2 id="national-offer-heading">${t("nationalManagerOffer")}</h2>
    <p id="national-offer-hint" class="muted">${t("nationalManagerOfferHint")}</p>
    <label for="national-offer-team">${t("nationalManagerOfferTeam")}</label>
    ${searchCombo("national-offer-team", { name: "team", choice: "", describedBy: "national-offer-hint" })}
    <p class="error" role="alert" data-national-error hidden></p>
    <div class="overview-actions">
      <button class="button" type="button" data-national-cancel>${t("cancel")}</button>
      <button class="button primary" type="submit">${t("nationalManagerOfferPrepare")}</button>
    </div>
  </form>`;
  root.append(nationalDialog);
  const nationalInput = nationalDialog.querySelector<HTMLInputElement>("#national-offer-team")!;
  const nationalForm = nationalDialog.querySelector<HTMLFormElement>("form")!;
  const nationalSubmit = nationalDialog.querySelector<HTMLButtonElement>('[type="submit"]')!;
  const nationalError = nationalDialog.querySelector<HTMLElement>("[data-national-error]")!;
  mountSearchCombo(nationalInput, { load: options.loadNationalOffers, minLength: 0, pageSize: 15 });
  root.querySelector("#overview-national-offer")!.addEventListener("click", () => nationalDialog.showModal());
  nationalDialog.querySelector("[data-national-cancel]")!.addEventListener("click", () => nationalDialog.close());
  nationalForm.addEventListener("submit", (event) => {
    event.preventDefault();
    const team = new FormData(nationalForm).get("team");
    if (typeof team !== "string" || !team || nationalSubmit.disabled) return;
    nationalError.hidden = true;
    nationalSubmit.disabled = true;
    options.run(async () => {
      try {
        await options.prepareNationalOffer(Number(team));
      } catch (reason) {
        nationalError.textContent = editorError(reason);
        nationalError.hidden = false;
      } finally {
        nationalSubmit.disabled = false;
      }
    });
  });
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

  const openRival = rival ? mountRivalEditor(root, form, {
    load: options.loadRivals, balance: options.rivalBalance, prepare: options.prepareRival,
    escape, run: runQuick, report,
  }) : undefined;

  async function planQuick(includePlayers: boolean, quiet = false): Promise<QuickPlan | undefined> {
    if (staffRenewal) {
      const plan = await invoke<QuickPlan>("plan_quick_staff_renewal", {
        club: club!.id, years: Number(state.staffRenewalYears ?? 3),
      });
      if (plan.has_changes) return plan;
      report(t("quickNoChanges"));
      return;
    }
    if (staff) {
      const plan = await invoke<QuickPlan>("plan_quick_staff", {
        club: club!.id, preset: state.staffPreset ?? "outfield", minimum: Number(state.staffMinimum ?? 20),
      });
      if (plan.has_changes) return plan;
      report(t("quickNoChanges"));
      return;
    }
    const kind = state.field;
    const groups = state.groups ?? defaultGroups;
    const action = {
      kind: preset ?? kind,
      minimum: Math.round(Number(state.minimum) * (kind === "fitness" ? 100 : 1)),
      match_fitness: state.matchFitness ?? false,
      ca: state.ca === "" ? null : Number(state.ca ?? 200),
      pa: state.pa === "" ? null : Number(state.pa ?? 200),
      credit: Number(state.cash ?? 10_000_000),
      years: Number(state.renewalYears ?? 3),
      ...Object.fromEntries(Object.keys(attributeGroups).map((group) => [group, groups.has(group)])),
    };
    const plan = await invoke<QuickPlan>("plan_quick_squad", {
      club: club!.id, squad: kind === "cash" ? null : state.squad, action, includePlayers,
      suggestionSide: preset && widePresets.has(preset) ? state.suggestionSide ?? "both" : null,
    });
    if (plan.has_changes || quiet) return plan;
    report([
      t("quickNoChanges"),
      plan.skipped ? t("quickFieldUnavailable", { count: number.format(plan.skipped) }) : "",
      plan.already_staged ? t("quickAlreadyStagedCount", { count: number.format(plan.already_staged) }) : "",
    ].filter(Boolean).join(" "));
  }

  const impact = form.querySelector<HTMLElement>("#quick-impact")!;
  const submit = form.querySelector<HTMLButtonElement>(".overview-quick-submit")!;
  function showImpact(plan: QuickPlan) {
    const group = plan.players.filter(player => !selected || selected.includes(player.id));
    const changes = group.reduce((total, player) => total + player.change_count, 0);
    impact.textContent = [
      changes ? `${t("batchPlayers")} · ${number.format(group.length)}` : t("quickNoChanges"),
      changes ? `${t("batchFields")} · ${number.format(changes)}` : "",
      plan.skipped ? t("quickFieldUnavailable", { count: number.format(plan.skipped) }) : "",
      plan.already_staged ? t("quickAlreadyStagedCount", { count: number.format(plan.already_staged) }) : "",
    ].filter(Boolean).join("\n");
    impact.hidden = false;
  }
  let revision = 0;
  let timer: number | undefined;
  function updateImpact() {
    if (previewRequired || state.field === "cash") return;
    const request = ++revision;
    window.clearTimeout(timer);
    const valid = form.checkValidity();
    impact.hidden = !valid;
    impact.textContent = t("calculatingImpact");
    submit.disabled = valid;
    if (choosePlayers) choosePlayers.disabled = true;
    if (!valid) return;
    timer = window.setTimeout(async () => {
      if (!form.isConnected) return;
      try {
        const plan = await planQuick(true, true);
        if (!form.isConnected || request !== revision || !plan) return;
        chosenPlan = plan;
        showImpact(plan);
        submit.disabled = !plan.has_changes;
        if (choosePlayers) choosePlayers.disabled = !plan.has_changes;
      } catch (reason) {
        if (request === revision && form.isConnected) {
          impact.hidden = true;
          report(editorError(reason), true);
          submit.disabled = false;
        }
      }
    }, 180);
  }
  updateImpact();

  let openPicker: (() => void) | undefined;
  if (selectionStatus) {
    const dialog = root.querySelector<HTMLDialogElement>("#quick-player-dialog")!;
    const search = dialog.querySelector<HTMLInputElement>("#quick-player-search")!;
    const list = dialog.querySelector<HTMLElement>("#quick-player-options")!;
    const empty = dialog.querySelector<HTMLElement>("#quick-player-empty")!;
    const count = dialog.querySelector<HTMLElement>("#quick-player-count")!;
    const apply = dialog.querySelector<HTMLButtonElement>("#quick-confirm-players")!;
    const selectAll = dialog.querySelector<HTMLButtonElement>("#quick-select-all")!;
    const fold = (value: string) => value.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase(locale);
    let players: { id: number; name: string; option: HTMLDivElement; input: HTMLInputElement }[] = [];
    let pickerPlan: QuickPlan | undefined;

    function refreshCount(): void {
      const total = players.filter(({ input }) => input.checked).length;
      count.textContent = t(staffPicker ? "quickSelectedStaffCount" : "quickSelectedCount", { count: number.format(total), total: number.format(players.length) });
      if (previewRequired && pickerPlan) {
        const ids = new Set(players.filter(({ input }) => input.checked).map(({ id }) => id));
        const changes = pickerPlan.players.reduce((sum, row) => sum + (ids.has(row.id) ? row.change_count : 0), 0);
        count.textContent += ` · ${t("batchFields")} ${number.format(changes)}`;
      }
      apply.disabled = total === 0;
    }
    function filterPlayers(): void {
      const query = fold(search.value.trim());
      for (const player of players) player.option.hidden = !player.name.includes(query);
      empty.hidden = players.some(({ option }) => !option.hidden);
      selectAll.disabled = !empty.hidden;
      const selectMatches = previewRequired ? "quickAddMatches" : "quickSelectMatches";
      selectAll.textContent = t(query ? selectMatches : "quickSelectAll");
    }
    search.addEventListener("input", filterPlayers);
    list.addEventListener("change", refreshCount);
    selectAll.addEventListener("click", () => {
      for (const { option, input } of players) {
        if (!option.hidden || !previewRequired) input.checked = !option.hidden;
      }
      refreshCount();
    });
    dialog.querySelector("#quick-select-none")!.addEventListener("click", () => {
      for (const { input } of players) input.checked = false;
      refreshCount();
    });
    dialog.addEventListener("close", () => {
      if (dialog.returnValue !== "apply") return;
      const ids = players.filter(({ input }) => input.checked).map(({ id }) => id);
      if (previewRequired && pickerPlan) {
        const planId = pickerPlan.id;
        runQuick(() => options.prepare(planId, ids, staffRenewal ? "staff_renewal" : staff ? "staff" : "squad"));
        return;
      }
      selected = ids.length === players.length ? null : ids;
      chosenPlan = pickerPlan;
      if (chosenPlan) showImpact(chosenPlan);
      selectionStatus.hidden = selected === null;
      selectionStatus.textContent = count.textContent;
    });
    openPicker = () => {
      if (!form.reportValidity()) return;
      runQuick(async () => {
        const plan = chosenPlan ?? await planQuick(true);
        if (!plan || !form.isConnected) return;
        pickerPlan = plan;
        const suggested = (person: QuickPlan["players"][number]) => Boolean(person.suggestion || person.staff_suggested || person.renewal?.suggested);
        const ordered = previewRequired
          ? [...plan.players].sort((a, b) => Number(suggested(b)) - Number(suggested(a)))
          : plan.players;
        const ratingLabel = staff ? staffAttributeLabel : attributeLabel;
        list.innerHTML = ordered.map((person) => {
          const { id, name, suggestion, staff_role, attributes, renewal } = person;
          const recommended = suggested(person);
          return `<div class="quick-player-option">
          <label class="quick-check"><input type="checkbox"${(previewRequired ? recommended : selected === null || selected.includes(id)) ? " checked" : ""}>
          <span class="quick-player-identity">
            <span class="quick-player-name">${escape(name)}${recommended ? `<small class="quick-player-suggestion">${t("quickSuggestedPlayer")}</small>` : ""}</span>
            ${suggestion ? `<span class="quick-player-fit">${playerPositionFitBadge(suggestion, escape, number.format)}</span>` : ""}
            ${staff_role ? `<small class="muted">${escape(clubTerm(staff_role))}</small>` : ""}
          </span></label>
          ${renewal ? `<ul class="quick-preset-ratings quick-renewal-terms">
            <li><span>${t("quickRenewalExpiry")}</span>
              <span class="quick-preset-score">${formatDate(renewal.before)} → <strong class="pending">${formatDate(renewal.after)}</strong></span></li>
            <li><span>${t("quickRenewalWage")}</span><span class="quick-preset-score">${escape(formatMoney(renewal.wage, locale))}</span></li>
          </ul>` : previewRequired ? `<ul class="quick-preset-ratings">${attributes.map(({ key, before, after }) =>
            `<li><span>${escape(ratingLabel(key))}</span><span class="quick-preset-score">${number.format(before)} → <strong class="pending">${number.format(after)}</strong></span></li>`
          ).join("")}</ul>` : ""}
        </div>`;
        }).join("");
        players = [...list.querySelectorAll<HTMLDivElement>(".quick-player-option")].map((option, index) => ({
          id: ordered[index].id,
          name: fold(ordered[index].name),
          option,
          input: option.querySelector("input")!,
        }));
        search.value = "";
        filterPlayers();
        refreshCount();
        // Enable the opener before showing the dialog so focus can return to it.
        fields.disabled = false;
        (choosePlayers ?? form.querySelector<HTMLButtonElement>('button[type="submit"]'))?.focus();
        dialog.returnValue = "cancel";
        dialog.showModal();
      });
    };
    choosePlayers?.addEventListener("click", openPicker);
  }

  form.querySelectorAll<HTMLButtonElement>("[data-quick-field]").forEach((button) => {
    button.addEventListener("click", () => {
      const field = button.dataset.quickField as QuickAction;
      if (field !== state.field) {
        state.field = field;
        state.minimum = field === "fitness" ? "95" : "20";
        renderOverview(root, state, options);
      }
      const selected = root.querySelector<HTMLButtonElement>(`[data-quick-field="${field}"]`)!;
      const settings = root.querySelector<HTMLElement>(".overview-quick-settings")!;
      const panel = settings.getBoundingClientRect();
      if (panel.top >= selected.getBoundingClientRect().bottom && panel.bottom > root.getBoundingClientRect().bottom) {
        settings.querySelector<HTMLElement>("select, input:not([type=hidden]), button")?.focus({ preventScroll: true });
        settings.scrollIntoView({ block: "start" });
      } else {
        selected.focus();
      }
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
    if (state.field === "attributes" && !preset) state.groups = new Set(data.getAll("attribute-group").map(String));
    if (data.has("suggestion-side")) state.suggestionSide = data.get("suggestion-side") as SuggestionSide;
    if (data.has("staff-preset")) state.staffPreset = data.get("staff-preset") as StaffPreset;
    if (data.has("staff-minimum")) state.staffMinimum = String(data.get("staff-minimum"));
    if (data.has("renewal-years")) {
      const years = String(data.get("renewal-years"));
      if (staffRenewal) state.staffRenewalYears = years;
      else state.renewalYears = years;
    }
    selected = null;
    chosenPlan = undefined;
    updateImpact();
    if (selectionStatus) {
      selectionStatus.hidden = true;
      selectionStatus.textContent = "";
    }
    error.hidden = true;
  }
  form.addEventListener("input", readInputs);
  form.querySelector<HTMLSelectElement>("#quick-attribute-preset")?.addEventListener("change", (event) => {
    state.preset = (event.currentTarget as HTMLSelectElement).value as AttributePreset || undefined;
    renderOverview(root, state, options);
    root.querySelector<HTMLSelectElement>("#quick-attribute-preset")?.focus();
  });
  form.querySelectorAll<HTMLButtonElement>("[data-quick-cash]").forEach((button) => {
    button.addEventListener("click", () => {
      form.querySelector<HTMLInputElement>("#quick-cash")!.value = button.dataset.quickCash!;
      readInputs();
    });
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (submit.disabled) return;
    if (openRival) {
      openRival();
      return;
    }
    if (previewRequired) {
      openPicker?.();
      return;
    }
    runQuick(async () => {
      const plan = chosenPlan ?? await planQuick(false);
      if (plan) await options.prepare(plan.id, selected, "squad");
    });
  });
}
