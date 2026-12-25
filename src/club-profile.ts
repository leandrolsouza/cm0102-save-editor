import { copy, copyValidity, dateInputAttributes, displayDate, displayMoney, moneyInputLabel, withoutPoundsUnit } from "./profile-copy";
import { parseDate } from "./dates";
import { mountDateFields } from "./date-fields";
import { clubFieldDetail, clubFieldLabel, clubFieldValue, clubReviewValue, clubTerm, isClubMoney } from "./club-translation";
import { invoke } from "@tauri-apps/api/core";
import { clearProfileErrors, showProfileError } from "./profile-validation";
import { mountSearchCombo, searchCombo } from "./search-combo";
import { mountClubHonours, type PodiumEdit } from "./club-honours";
import { mountClubClauses } from "./club-clauses";
import { fieldHelp, fieldHelpLabel } from "./field-help";
import { maxWeeklyWage, moneyFormData, moneyInPounds, moneyMarkup, mountMoneyInputs, setMoneyInputPounds } from "./money-display";
import { profileActionRow, syncProfileEditStatus } from "./profile-actions";
import { setEditState } from "./field-state";

export const clubSections = {
  identity: "clubIdentitySection",
  stadium: "clubStadiumSection",
  finance: "clubFinanceSection",
  squad: "clubSquadSection",
  history: "clubHistorySection",
} as const;

export type ClubSection = keyof typeof clubSections;
const financePeriods = {
  month: copy("thisMonth"),
  last_month: copy("lastMonth"),
  season: copy("thisSeason"),
  last_season: copy("lastSeason"),
};
export type FinancePeriod = keyof typeof financePeriods;
type Fields = Record<string, string>;
type Option = { id: number; label: string; detail: string | null };
type Field = {
  key: string; label: string; section: ClubSection; value: string; display: string;
  editable: boolean; control: "text" | "number" | "decimal" | "date" | "clubs" | "stadiums" | "cities" | "divisions" | "colours" | "people" | "score" | "record_players" | "board_goal" | "yes_no" | "receivership" | "professional_status" | "match_day";
  min: number | null; max: number | null; max_length: number | null; optional: boolean;
  ledger: [FinancePeriod, "income" | "expenses", string] | null;
  detail: string | null;
  rival_reciprocal: boolean | null;
};
export type ClubProfile = {
  id: number; name: string; fields: Field[]; colours: Option[]; ground: Option | null; ground_clubs: string[];
  financial_news: { label: string; date: string; amount: number; transfer_budget: number | null }[];
  alternate_ground: Option | null; alternate_ground_clubs: string[];
  installment_start: number; installment_total: number; installment_page_size: number;
  division_swap_options: Option[];
  state_swap_options: Option[];
  last_division_options: Option[];
  honour_add_year_max: number | null;
  staff: { id: number; name: string; role: string; wage: number | null; ends_on: string | null; rolling: boolean; max_wage: number | null; can_edit_end: boolean }[];
  staff_role_members: Option[];
  can_hire_staff: boolean;
  staff_role_vacancies: Option[];
  chairman_swap_options: Option[];
  can_swap_manager: boolean;
  board_goal_options: Option[];
  linked_team: Option | null;
  linked_team_unresolved: boolean;
  needs_club_name_catalog: boolean;
};
export type ClubChange = {
  id: number; name: string; field: string; label: string; section: ClubSection; before: string; after: string;
  ground_id: number | null; ground_name: string | null; ground_clubs: string[];
  honour_id: number | null; honour_competition: string | null; honour_clubs: string[];
  staff_renewal_batch?: number;
  rival_batch?: number;
};
type Page<T> = { total: number; items: T[] };
const referenceControls = new Set(["clubs", "stadiums", "cities", "people", "record_players"]);
const referenceOptions: Partial<Record<Field["control"], string>> = {
  stadiums: "find_club_stadiums",
  cities: "find_club_cities",
  record_players: "find_club_record_players",
};
const contextualClubFields = new Set(["stadium_ownership", "match_day", "capacity", "alternate_capacity", "training", "last_position", "last_division"]);
const financeSummaryFields = new Set(["financial_status", "wages", "saved_transfer_budget_estimate", "prepared_transfer_budget_estimate", "chairman"]);
const financeOverviewFields = new Set(["balance", "transfer_budget_adjustment"]);
const budgetProjectionFields = new Set([
  "investment_credit", "transfer_income", "transfer_expenses", "stadium", "capacity",
  "stadium_ownership", "professional_status", "reputation", "attendance", "training", "public_listing",
]);

function affectsBudgetProjection(key: string): boolean {
  return budgetProjectionFields.has(key) || key.startsWith("installment_");
}

export function mountClubProfile(
  root: HTMLElement,
  profile: ClubProfile,
  changes: () => readonly ClubChange[],
  section: ClubSection,
  breadcrumb: string,
  escape: (text: string) => string,
  work: (action: () => Promise<void>) => Promise<void>,
  submit: (fields: Fields, section: ClubSection, period: FinancePeriod) => Promise<void>,
  podium: { initial?: number; submit: (edit: PodiumEdit) => Promise<void> },
  financePeriod: FinancePeriod,
  stageClause: (clause: number, value: number, games?: number) => Promise<void>,
  stageSwap: { division: (other: number) => Promise<void>; state: (other: number) => Promise<void>; staff: (first: number, second: number) => Promise<void>; staffVacancy: (staff: number, job: number) => Promise<void>; staffClub: (staff: number, target: number) => Promise<void>; hireStaff: (staff: number, wage: number, end: string) => Promise<void>; manager: (other: number) => Promise<void>; chairman: (director: number) => Promise<void> },
  stageRivalReciprocal: (field: string, other: number, reciprocal: boolean) => Promise<void>,
  openGroups: Set<string>,
  offerInstallationPicker: boolean,
) {
  const preparedChanges = () => changes().filter(({ id, ground_id }) =>
    ground_id === null ? id === profile.id : ground_id === profile.ground?.id || ground_id === profile.alternate_ground?.id);
  const staffMembers = profile.staff_role_members;
  const movableStaff = staffMembers.filter(({ id }) => profile.staff.some((member) => member.id === id && member.can_edit_end));
  function vacanciesFor(member: Option): Option[] {
    return profile.staff.some(({ id, max_wage }) => id === member.id && max_wage !== null)
      ? profile.staff_role_vacancies.filter(({ label }) => label !== member.detail)
      : [];
  }
  const differentRoles = new Set(staffMembers.map(({ detail }) => detail)).size > 1;
  const eligibleStaff = staffMembers.filter((member) => differentRoles || vacanciesFor(member).length);
  function staffOptions(members: Option[]): string {
    return members.map(({ id, label, detail }) =>
      `<option value="${id}">${escape(detail ? `${label} · ${clubTerm(detail)}` : label)}</option>`).join("");
  }

  function fieldMarkup(field: Field): string {
    const numericMoney = isClubMoney(field.key, field.label);
    const translatedLabel = clubFieldLabel(field.ledger?.[2] ?? field.label);
    const fieldLabel = field.editable ? (numericMoney ? moneyInputLabel(translatedLabel) : translatedLabel)
      : withoutPoundsUnit(translatedLabel);
    const label = escape(fieldLabel);
    const display = clubFieldValue(field.key, field.display, field.control, field.value, field.label);
    const fieldDetail = field.detail ? clubFieldDetail(field.key, field.detail) : "";
    if (!field.editable) {
      const showDetail = field.key === "name" || field.key.startsWith("rival_")
        || field.key.startsWith("installment_months_");
      const explanation = field.key === "season_ticket_base_price"
        ? copy("calculatedFromReputationTheLeagueCountryAnd")
        : field.key === "match_ticket_base_price"
          ? copy("baseAmountPerSpectatorTheCompetitionCountry")
        : field.key === "installments_reserve"
          ? copy("thisIsPartOfTheTransferBudget")
          : field.key === "financial_status"
            ? copy("financialStatusIncludesPendingEdits") : null;
      const note = showDetail && fieldDetail ? `<small class="club-readonly-note muted">${escape(fieldDetail)}</small>` : "";
      const title = explanation
        ? `<dt class="field-heading">${label}${fieldHelp(`${field.key}-note`, fieldLabel, explanation, escape)}</dt>`
        : `<dt>${label}</dt>`;
      const metric = financeSummaryFields.has(field.key) && numericMoney;
      return `<div class="club-readonly${metric ? " finance-metric" : ""}">${title}<dd class="${field.key === "prepared_transfer_budget_estimate" ? "pending" : metric && Number(field.value) < 0 ? "error" : ""}">${moneyMarkup(display || "—")}${note}</dd></div>`;
    }
    const { key, value } = field;
    const hint = key === "receivership"
      ? copy("activeAdministrationIndicatesInsolvencyWhenTheClub")
      : key === "wage_ceiling"
      ? copy("usedWhenMakingOffersToStaffThe")
      : key === "top_wage"
      ? copy("affectsTheLimitOnOffersToPlayers")
      : key === "transfer_budget_adjustment"
      ? copy("useAPositiveValueToIncreaseThe")
      : key.startsWith("investment_income")
      ? copy("includesSponsorshipAndBoardInvestmentThisChanges")
      : key.startsWith("interest_income") || key.startsWith("interest_expenses")
      ? copy("thisChangesTheEntryForThisPeriod")
      : key === "training"
      ? copy("theGameShowsAYouthAcademyFrom")
      : key === "capacity" || key === "alternate_capacity"
      ? fieldDetail || copy("stadiumCapacityAffectsNeutralVenues")
      : key === "last_position" || key === "last_division"
      ? copy("theGameUpdatesThisRecordAtThe")
      : key === "season_ticket_holders"
        ? copy("restructures2627V11MayReset")
        : fieldDetail;
    let control: string;
    if (referenceControls.has(field.control)) {
      control = `<div class="club-reference">
        ${searchCombo(key, { name: key, choice: value, value: value === "-1" ? "" : display, describedBy: hint ? `${key}-note` : undefined })}
        ${field.optional ? `<button class="button" type="button" data-clear-club-field="${key}">${copy("remove")}</button>` : ""}
      </div>`;
    } else if (field.control === "colours") {
      const options = [{ id: -1, label: copy("none"), detail: null }, ...profile.colours];
      if (!options.some(({ id }) => String(id) === value)) {
        options.unshift({ id: Number(value), label: display, detail: null });
      }
      control = `<select class="kit-colour" id="${key}" name="${key}" ${hint ? `aria-describedby="${key}-note"` : ""}>
        <button type="button"><selectedcontent></selectedcontent></button>
        ${options.map(({ id, label, detail }) => `<option value="${id}"${String(id) === value ? " selected" : ""}>
          <span class="kit-colour-swatch" aria-hidden="true"${id === -1 ? ' data-no-colour' : ""}${detail ? ` data-colour="${escape(detail)}"` : ""}></span><span>${escape(label)}</span>
        </option>`).join("")}
      </select>`;
    } else if (field.control === "divisions" || field.control === "board_goal" || field.control === "yes_no" || field.control === "receivership" || field.control === "professional_status" || field.control === "match_day") {
      const options = field.control === "divisions" ? [...profile.last_division_options]
        : field.control === "board_goal" ? [...profile.board_goal_options.map(({ id, label }) => ({ id, label: clubTerm(label) }))]
          : field.control === "receivership" ? [{ id: 0, label: copy("notInAdministration") }, { id: 1, label: copy("inAdministration") }]
          : field.control === "professional_status" ? [{ id: 1, label: copy("professional") }, { id: 2, label: copy("semiProfessional") }, { id: 3, label: copy("amateur") }]
          : field.control === "match_day" ? [{ id: 255, label: copy("noPreference") }, { id: 4, label: copy("friday") }, { id: 5, label: copy("saturday") }, { id: 6, label: copy("sunday") }]
            : [{ id: 0, label: copy("no") }, { id: 1, label: copy("yes") }];
      if (!options.some(({ id }) => String(id) === value)) options.unshift({ id: Number(value), label: display });
      control = `<select id="${key}" name="${key}" ${hint ? `aria-describedby="${key}-note"` : ""}>${options.map(({ id, label }) =>
        `<option value="${id}"${String(id) === value ? " selected" : ""}>${escape(label)}</option>`).join("")}</select>`;
    } else {
      const type = field.control === "score" ? "text" : field.control === "decimal" ? "number" : field.control;
      const step = field.control === "decimal" ? "any" : "1";
      control = `<input id="${key}" name="${key}" type="${type}" value="${escape(value)}"
        ${numericMoney ? "data-money-input" : ""}
        ${hint ? `aria-describedby="${key}-note"` : ""}
        ${field.min === null ? "" : `min="${field.min}" step="${step}"`}
        ${field.max === null ? "" : `max="${field.max}"`}
        ${field.max_length === null ? "" : `maxlength="${field.max_length}"`}>`;
    }
    const contextual = hint && (contextualClubFields.has(key) || field.section === "finance");
    const heading = contextual
      ? fieldHelpLabel(key, fieldLabel, hint, escape)
      : `<label for="${key}">${label}</label>`;
    const note = hint && !contextual ? `<small id="${key}-note" class="muted">${escape(hint)}</small>` : "";
    const reciprocal = field.rival_reciprocal == null ? "" : `<div data-rival-reciprocal="${key}">
      <button type="button" class="button">${field.rival_reciprocal ? copy("removeReciprocalLink") : copy("addLinkAtTheOtherClub")}</button>
    </div>`;
    const budgetGoal = key === "transfer_budget_adjustment" && profile.fields.some(({ key }) => key === "balance")
      ? `<button class="button" type="button" data-budget-goal>${copy("useBalanceAsBudgetGoal")}</button>
        <div class="club-budget-goal" data-budget-goal-preview role="status"></div>` : "";
    return `<div class="club-field">${heading}<div class="field-body">${control}${note}${reciprocal}${budgetGoal}</div></div>`;
  }

  function recordFields(title: string, fields: Field[], instructions = ""): string {
    if (!fields.length) return "";
    return `<fieldset class="ground-capacity">
      <legend>${title}</legend>
      ${instructions ? `<p class="muted">${instructions}</p>` : ""}
      <div class="field-grid club-grid">${fields.map(fieldMarkup).join("")}</div>
    </fieldset>`;
  }

  function group(id: string, title: string, content: string): string {
    if (!content.trim()) return "";
    return `<details class="club-group" data-club-group="${id}"${openGroups.has(id) ? " open" : ""}>
      <summary>${title}</summary>
      <div class="club-group-content">${content}</div>
    </details>`;
  }

  function historyRecords(fields: Field[], season: boolean): string {
    const prefix = season ? "season_" : "record_";
    const records = (kind: string) => fields.filter(({ key }) => key.startsWith(prefix + kind));
    return [
      recordFields(copy(season ? "seasonFinishRecords" : "allTimeFinishRecords"), records("league_place_")),
      recordFields(copy(season ? "seasonAttendanceRecords" : "allTimeAttendanceRecords"), records("attendance_")),
      recordFields(copy(season ? "seasonResultRecords" : "allTimeResultRecords"), records("score_"), copy("enterTheClubSGoalsFirstUsing")),
      recordFields(copy(season ? "seasonStreaks" : "allTimeStreaks"), records("sequence_")),
      recordFields(copy(season ? "seasonIndividualRecords" : "allTimeIndividualRecords"),
        fields.filter(({ key }) => key.startsWith(prefix + "player_") && (season || !key.includes("_career_")))),
      recordFields(copy(season ? "seasonTransferRecords" : "allTimeTransferRecords"), records("transfer_"), copy("theGameConvertsAndRoundsTheDisplayed")),
      season ? "" : recordFields(copy("individualClubCareerRecords"), fields.filter(({ key }) => key.includes("_career_"))),
    ].join("");
  }

  function stadiumMarkup(role: string, ground: Option | null, clubs: string[], fields: Field[]): string {
    if (!ground || !fields.length) return "";
    return `<fieldset class="ground-capacity">
      <legend>${role} · ${escape(ground.label)}</legend>
      ${clubs.length > 1 ? `<details><summary>${copy("linkedStadiumUsers", clubs.length)}</summary>
        <p>${escape(clubs.join(" · "))}</p></details>` : ""}
      <div class="field-grid club-grid">${fields.filter(({ editable }) => editable).map(fieldMarkup).join("")}</div>
      <dl class="field-grid club-grid">${fields.filter(({ editable }) => !editable).map(fieldMarkup).join("")}</dl>
    </fieldset>`;
  }

  function financeMarkup(fields: Field[]): string {
    if (!fields.length) return "";
    return `<div class="club-finance">
      <div class="club-field club-finance-period">
        <label for="club-finance-period">${copy("statementPeriod")}</label>
        <select id="club-finance-period">${Object.entries(financePeriods).map(([value, label]) =>
          `<option value="${value}"${value === financePeriod ? " selected" : ""}>${label}</option>`).join("")}</select>
      </div>
      ${Object.keys(financePeriods).map((period) => `<div class="club-finance-columns" data-finance-period="${period}"${period === financePeriod ? "" : " hidden"}>
        ${[["income", copy("income")], ["expenses", copy("expenditure")]].map(([group, label]) => `<fieldset>
          <legend>${label}</legend>
          <div class="field-grid club-grid">${fields.filter(({ ledger }) => ledger?.[0] === period && ledger[1] === group).map(fieldMarkup).join("")}</div>
        </fieldset>`).join("")}
      </div>`).join("")}
    </div>`;
  }

  root.innerHTML = `<section class="profile-sheet" aria-labelledby="club-heading">
    <header class="profile-header">
      ${breadcrumb}
      <div class="profile-heading"><h1 id="club-heading" tabindex="-1">${escape(profile.name)}</h1></div>
      <nav class="actions profile-nav" data-i18n-label="clubNavigation">
        ${Object.entries(clubSections).map(([key, label]) =>
          `<button id="club-tab-${key}" class="button" type="button" data-club-section="${key}" aria-controls="club-panel-${key}">
            <span data-i18n="${label}"></span><small data-section-count="${key}" hidden></small>
          </button>`).join("")}
      </nav>
    </header>
    <form id="club-form" class="profile-fields" aria-labelledby="club-heading" tabindex="0" autocomplete="off" novalidate>
      ${(Object.keys(clubSections) as ClubSection[]).map((key) => {
        const fields = profile.fields.filter((field) => field.section === key && !field.ledger);
        const ground = fields.filter(({ key }) => key.startsWith("ground_") || ["capacity", "seats", "expansion"].includes(key));
        const alternateGround = fields.filter(({ key }) => key.startsWith("alternate_"));
        const installments = fields.filter(({ key }) => key.startsWith("installments_") || key.startsWith("installment_"));
        const commits = installments.filter(({ key }) => key.startsWith("installment_amount_"));
        const rivals = fields.filter(({ key }) => key.startsWith("rival_"));
        const investmentCredit = fields.find(({ key }) => key === "investment_credit");
        const ordinary = fields.filter((field) => !ground.includes(field) && !alternateGround.includes(field) && !installments.includes(field) && !rivals.includes(field) && field !== investmentCredit);
        const board = key === "finance" ? ordinary.filter(({ key }) => key.startsWith("board_") || key === "public_listing" || key === "directors") : [];
        const readOnly = ordinary.filter((field) => !field.editable && !board.includes(field));
        const editable = ordinary.filter((field) => field.editable && !board.includes(field));
        const summary = key === "finance" ? readOnly.filter(({ key }) => financeSummaryFields.has(key)) : readOnly;
        const overview = editable.filter(({ key: fieldKey, control }) => key === "finance"
          ? financeOverviewFields.has(fieldKey) : control !== "people" && control !== "colours");
        const financeDetails = key === "finance" ? readOnly.filter(({ key }) => !financeSummaryFields.has(key)) : [];
        const financeControls = key === "finance" ? editable.filter(({ key }) => !financeOverviewFields.has(key)) : [];
        const preferences = editable.filter(({ control }) => control === "people");
        const kits = editable.filter(({ control }) => control === "colours");
        const lastSeason = editable.filter(({ key }) => key === "last_division" || key === "last_position");
        const linked = profile.linked_team;
        return `<section id="club-panel-${key}" class="profile-section" data-club-panel="${key}" tabindex="-1" aria-labelledby="club-tab-${key}">
          ${summary.length && (key !== "squad" || !profile.staff.length) ? `<dl class="field-grid club-grid club-profile-summary">${summary.map(fieldMarkup).join("")}</dl>` : ""}
          ${key === "identity" && offerInstallationPicker && profile.needs_club_name_catalog && !profile.linked_team_unresolved ? '<button class="button" type="button" data-action="load-club-links">' + copy("selectGameFolder") + '</button>' : ""}
          ${lastSeason.length ? `<div class="field-grid club-grid">${lastSeason.map(fieldMarkup).join("")}</div>` : ""}
          ${(key === "identity" || key === "squad") && (linked || profile.linked_team_unresolved) ? `<fieldset class="ground-capacity">
            <legend>${linked?.detail ? clubTerm(linked.detail) : copy("linkedTeam")}</legend>
            ${linked ? `<button class="button" type="button" data-action="linked-team-roster"
              data-team-id="${linked.id}" data-team-name="${escape(linked.label)}"><span data-i18n="openLinkedRoster"></span> ${escape(linked.label)}</button>`
              : `<p class="muted">${copy(offerInstallationPicker ? "theSaveIndicatesALinkSelectThe" : "linkedTeamMissingFromInstallation")}</p>
                ${offerInstallationPicker ? `<button class="button" type="button" data-action="load-club-links">${copy("selectGameFolder")}</button>` : ""}`}
          </fieldset>` : ""}
          ${key === "history" ? '<div id="club-honours"></div>' : ""}
          ${key === "history" && (profile.division_swap_options.length || profile.state_swap_options.length)
            ? group("league-changes", copy("clubLeagueChanges"), `
          ${profile.division_swap_options.length ? `<fieldset class="ground-capacity">
            <legend>${copy("divisionSwap")}</legend>
            <div class="club-field">
              <label for="division_swap">${copy("clubInTheOtherDivision")}</label>
              <select id="division_swap" aria-describedby="division-swap-note">
                <option value="">${copy("selectAClub")}</option>
                ${profile.division_swap_options.map(({ id, label, detail }) => `<option value="${id}">${escape(detail ? `${label} · ${detail}` : label)}</option>`).join("")}
              </select>
              <small class="muted" id="division-swap-note">${copy("theSwapRequiresAdjacentDivisionsWithTheir")}</small>
            </div>
            <button class="button" type="button" id="prepare-division-swap" disabled>${copy("stageSwap")}</button>
          </fieldset>` : ""}
          ${profile.state_swap_options.length ? `<fieldset class="ground-capacity">
            <legend>${copy("stateLeagueSwapForNextSeason")}</legend>
            <div class="club-field">
              <label for="state_swap">${copy("clubInTheOtherStateLeague")}</label>
              <select id="state_swap" aria-describedby="state-swap-note">
                <option value="">${copy("selectAClub")}</option>
                ${profile.state_swap_options.map(({ id, label, detail }) => `<option value="${id}">${escape(detail ? `${label} · ${detail}` : label)}</option>`).join("")}
              </select>
              <small class="muted" id="state-swap-note">${copy("swapsTwoClubsEntriesAfterTheMineiro")}</small>
            </div>
            <button class="button" type="button" id="prepare-state-swap" disabled>${copy("stageStateLeagueSwap")}</button>
          </fieldset>` : ""}
          `) : ""}
          ${key === "history" ? `
            ${group("season-records", copy("clubSeasonRecords"), historyRecords(editable, true))}
            ${group("all-time-records", copy("clubAllTimeRecords"), historyRecords(editable, false))}
            ${group("financial-records", copy("historicalFinancialFigures"), recordFields(
              copy("historicalFinancialFigures"), editable.filter(({ key }) => key.includes("_financial_")), copy("theseAreTheAmountsStoredInThe")))}`
            : `<div class="field-grid club-grid club-core-fields">${overview.map(fieldMarkup).join("")}</div>`}
          ${group("kit", copy("kitColours"), kits.length ? `<div class="field-grid club-grid">${kits.map(fieldMarkup).join("")}</div>` : "")}
          ${stadiumMarkup(clubFieldLabel("Estádio principal"), profile.ground, profile.ground_clubs, ground)}
          ${group("alternate-stadium", clubFieldLabel("Estádio alternativo"),
            stadiumMarkup(clubFieldLabel("Estádio alternativo"), profile.alternate_ground, profile.alternate_ground_clubs, alternateGround))}
          ${rivals.length ? group("rivalries", copy("rivalries"), `
            <p class="muted">${copy("eachSlotBelongsToThisClubThe")}</p>
            <div class="field-grid club-grid">${rivals.filter(({ editable }) => editable).map(fieldMarkup).join("")}</div>
            <dl class="field-grid club-grid">${rivals.filter(({ editable }) => !editable).map(fieldMarkup).join("")}</dl>
          `) : ""}
          ${preferences.length ? group("people", copy("peopleLikedAndDislikedByTheClub"), `
            <div class="field-grid club-grid">${preferences.map(fieldMarkup).join("")}</div>
          `) : ""}
          ${key === "finance" && !fields.length ? '<p class="empty">' + copy("financialDataIsUnavailableForThisProfile") + '</p>' : ""}
          ${financeDetails.length || financeControls.length ? group("financial-details", copy("clubFinancialDetails"), `
            <dl class="field-grid club-grid">${financeDetails.map(fieldMarkup).join("")}</dl>
            <div class="field-grid club-grid">${financeControls.map(fieldMarkup).join("")}</div>
          `) : ""}
          ${investmentCredit ? group("investment", copy("recordASponsorshipOrInvestmentPayment"), `
            <div class="field-grid club-grid">${fieldMarkup(investmentCredit)}</div>
          `) : ""}
          ${key === "finance" && profile.financial_news.length ? group("notices", copy("financialNotices"), `
            <p class="muted">${copy("mostRecentNoticeOfEachTypeIn")}</p>
            <dl class="field-grid club-grid">${profile.financial_news.map(({ label, date, amount, transfer_budget }) => `
              <div class="club-readonly"><dt>${clubTerm(label)}</dt><dd>${moneyMarkup(`${displayDate(date)} · ${displayMoney(amount)}`)}
                ${transfer_budget !== null ? `<div>${moneyMarkup(`${copy("transferBudgetAtTimeOfNotice")} · ${displayMoney(transfer_budget)}`)}</div>` : ""}</dd>
              </div>`).join("")}</dl>
          `) : ""}
          ${key === "finance" && (board.length || profile.chairman_swap_options.length) ? group("board", copy("clubBoard"), `
            <dl class="field-grid club-grid">${board.filter(({ editable }) => !editable).map(fieldMarkup).join("")}</dl>
            <div class="field-grid club-grid">${board.filter(({ editable }) => editable).map(fieldMarkup).join("")}</div>
            ${profile.chairman_swap_options.length ? `<fieldset class="ground-capacity">
            <legend>${copy("boardSwap")}</legend>
            <div class="club-field">
              <label for="chairman_swap">${copy("directorTakingOverAsChairman")}</label>
              <select id="chairman_swap" aria-describedby="chairman-swap-note">
                <option value="">${copy("selectADirector")}</option>${staffOptions(profile.chairman_swap_options)}
              </select>
              <small class="muted" id="chairman-swap-note">${copy("theCurrentChairmanTakesTheSelectedDirector")}</small>
            </div>
            <button class="button" type="button" id="prepare-chairman-swap" disabled>${copy("stageSwap")}</button>
            </fieldset>` : ""}
          `) : ""}
          ${key === "finance" && !editable.some(({ key }) => key === "transfer_budget_adjustment") && editable.some(({ key }) => key === "balance")
            ? '<p class="muted">' + copy("theGameCalculatesTheTransferBudgetFrom") + '</p>' : ""}
          ${installments.length ? group("instalments", copy("instalmentsFromCompletedTransfers"), `<fieldset class="ground-capacity" id="club-installments" tabindex="-1" aria-describedby="club-installments-note">
            <legend>${copy("instalmentsFromCompletedTransfers")}
              ${fieldHelp("club-installments-note", copy("instalmentsFromCompletedTransfers"), copy("theGamePaysAndReceivesInstalmentsAt"), escape)}
            </legend>
            <dl class="field-grid club-grid">${installments.filter(({ key }) => key.startsWith("installments_")).map(fieldMarkup).join("")}</dl>
            ${commits.map((amount, index) => {
              const months = installments.find(({ key }) => key === amount.key.replace("_amount_", "_months_"))!;
              const terms = [{ ...amount, detail: null }, months].map(fieldMarkup).join("");
              return `<fieldset class="ground-capacity">
                <legend>${copy("instalmentCommitment", profile.installment_start + index + 1, amount.detail ? clubFieldDetail(amount.key, amount.detail) : "")}</legend>
                ${amount.editable ? `<div class="field-grid club-grid">${terms}</div>` : `<dl class="field-grid club-grid">${terms}</dl>`}
              </fieldset>`;
            }).join("")}
            ${commits.some(({ editable }) => !editable) ? '<p class="muted">' + copy("editingRequiresReservesConsistentWithTheOutstanding") + '</p>' : ""}
            ${profile.installment_total > profile.installment_page_size ? `<div class="pager">
              <span role="status">${copy("commitmentPageRange", profile.installment_start + 1, profile.installment_start + commits.length, profile.installment_total)}</span>
              <div class="actions">
                <button type="button" class="button" data-installment-start="${profile.installment_start - profile.installment_page_size}" ${profile.installment_start === 0 ? "disabled" : ""}>${copy("previous")}</button>
                <button type="button" class="button" data-installment-start="${profile.installment_start + profile.installment_page_size}" ${profile.installment_start + profile.installment_page_size >= profile.installment_total ? "disabled" : ""}>${copy("next")}</button>
              </div>
            </div>` : ""}
          </fieldset>`) : ""}
          ${key === "finance" ? `<fieldset class="ground-capacity" id="club-clauses" tabindex="-1" hidden></fieldset>
            ${group("statement", copy("clubFinancialStatement"), financeMarkup(profile.fields.filter(({ ledger }) => ledger)))}` : ""}
          ${key === "squad" ? '<button type="button" class="button" data-action="club-roster" data-i18n="openRoster"></button>' : ""}
          ${key === "squad" && profile.staff.length ? `<div class="table-frame">
            <table class="club-staff-contracts" aria-label="${copy("staffContracts")}">
              <thead><tr><th scope="col">${copy("name")}</th><th scope="col">${copy("role")}</th>
                <th scope="col">${moneyInputLabel(copy("weeklyWage2"))}</th><th scope="col">${copy("contractEnd")}</th></tr></thead>
              <tbody>${profile.staff.map(({ id, name, role, wage, ends_on, rolling, max_wage, can_edit_end }) => `<tr>
                <th scope="row"><button type="button" class="row-link" data-open-staff="${id}">${escape(name)}</button></th><td>${clubTerm(role)}</td>
                <td>${max_wage === null ? wage === null ? "—" : moneyMarkup(displayMoney(wage)) : `<input class="club-staff-wage" type="number" data-money-input
                  min="0" max="${max_wage}" step="1" id="staff_wage_${id}" name="staff_wage_${id}" value="${wage ?? ""}"
                  aria-label="${escape(moneyInputLabel(copy("staffWageLabel", name)))}">`}</td>
                <td>${can_edit_end ? `<input id="staff_end_${id}" name="staff_end_${id}" ${dateInputAttributes(ends_on)}
                  aria-label="${escape(copy("staffEndDateLabel", name))}">`
                : rolling ? copy("rolling") : displayDate(ends_on)}</td>
              </tr>`).join("")}</tbody>
            </table>
          </div>` : ""}
          ${key === "squad" && (eligibleStaff.length || movableStaff.length || profile.can_hire_staff || profile.can_swap_manager)
            ? group("staff", copy("clubStaffManagement"), `
          ${eligibleStaff.length ? `<fieldset class="ground-capacity">
            <legend>${copy("staffRoles")}</legend>
            <div class="field-grid club-grid">
              <div class="club-field">
                <label for="staff_role_first">${copy("staffMember")}</label>
                <div class="field-body">
                  <select id="staff_role_first"><option value="">${copy("selectAStaffMember")}</option>${staffOptions(eligibleStaff)}</select>
                </div>
              </div>
              <div class="club-field">
                <label for="staff_role_swap">${copy("vacancyOrStaffMemberToSwap")}</label>
                <div class="field-body">
                  <select id="staff_role_swap" disabled><option value="">${copy("selectTheDestination")}</option></select>
                </div>
              </div>
            </div>
            <button class="button" type="button" id="prepare-staff-role-swap" disabled>${copy("stageChange")}</button>
          </fieldset>` : ""}
          ${movableStaff.length ? `<fieldset class="ground-capacity">
            <legend>${copy("staffClubMove")}</legend>
            <div class="field-grid club-grid">
              <div class="club-field">
                <label for="staff_club_member">${copy("staffMember")}</label>
                <div class="field-body">
                  <select id="staff_club_member"><option value="">${copy("selectAStaffMember")}</option>${staffOptions(movableStaff)}</select>
                </div>
              </div>
              <div class="club-field">
                <label for="staff_club_move">${copy("staffClubDestination")}</label>
                <div class="field-body">
                  ${searchCombo("staff_club_move")}
                </div>
              </div>
            </div>
            <button class="button" type="button" id="prepare-staff-club-move" disabled>${copy("stageChange")}</button>
          </fieldset>` : ""}
          ${profile.can_hire_staff ? `<fieldset class="ground-capacity">
            <legend>${copy("hireUnattachedStaff")}</legend>
            <div class="field-grid club-grid">
              <div class="club-field">
                <label for="staff_hire">${copy("staffMember")}</label>
                <div class="field-body">
                  ${searchCombo("staff_hire")}
                </div>
              </div>
              <div class="club-field">
                <label for="staff_hire_wage">${copy("staffHireSavedWage")}</label>
                <div class="field-body">
                  <input id="staff_hire_wage" type="number" min="0" max="${maxWeeklyWage}" step="1">
                </div>
              </div>
              <div class="club-field">
                <label for="staff_hire_end">${copy("contractEnd")}</label>
                <div class="field-body">
                  <input id="staff_hire_end" ${dateInputAttributes()}>
                </div>
              </div>
            </div>
            <button class="button" type="button" id="prepare-staff-hire" disabled>${copy("stageChange")}</button>
          </fieldset>` : ""}
          ${profile.can_swap_manager ? `<fieldset class="ground-capacity">
            <legend>${copy("managerSwap")}</legend>
            <div class="club-field">
              <label for="manager_swap">${copy("clubToSwapManagersWith")}</label>
              ${searchCombo("manager_swap", { placeholder: copy("searchByClubOrManager"), describedBy: "manager-swap-note" })}
              <small class="muted" id="manager-swap-note">${copy("bothManagersTakeOverTheirNewClubs")}</small>
            </div>
            <button class="button" type="button" id="prepare-manager-swap" disabled>${copy("stageManagerSwap")}</button>
          </fieldset>` : ""}
          `) : ""}
        </section>`;
      }).join("")}
      <div data-form-error></div>
    </form>
    <footer class="profile-actions">${profileActionRow("club-form")}</footer>
  </section>`;
  const form = root.querySelector<HTMLFormElement>("#club-form")!;
  for (const group of form.querySelectorAll<HTMLDetailsElement>("[data-club-group]")) {
    const id = group.dataset.clubGroup!;
    group.addEventListener("toggle", () => {
      if (group.open) openGroups.add(id);
      else openGroups.delete(id);
    });
  }
  mountMoneyInputs(form);
  mountDateFields(form);
  const prepareButton = root.querySelector<HTMLButtonElement>("[data-prepare]")!;
  const draftStatus = root.querySelector<HTMLElement>("[data-draft-status]")!;
  const stagedControls = new Set<HTMLElement>();
  for (const change of preparedChanges()) {
    const key = change.ground_id != null && change.ground_id !== profile.ground?.id
      ? `alternate_${change.field}` : change.field.replace(/^installment_edit_/, "installment_amount_");
    const control = form.querySelector<HTMLElement>(`#${CSS.escape(key)}`);
    const field = control?.closest<HTMLElement>(".field-body, .club-field, td");
    if (!control || !field) continue;
    stagedControls.add(control);
    setEditState(control, false, true);
    const note = document.createElement("small");
    note.id = `${key}-saved`;
    note.className = "pending prepared-field-note";
    note.innerHTML = moneyMarkup(copy("savedWithStatus", clubReviewValue(change.field, change.before, change.label) || "—",
      " " + copy("pendingChange")));
    field.append(note);
    control.setAttribute("aria-describedby", [control.getAttribute("aria-describedby"), note.id].filter(Boolean).join(" "));
  }
  const honours = mountClubHonours(form.querySelector<HTMLElement>("#club-honours")!, profile.id, profile.name, profile.honour_add_year_max, escape, work, podium.submit);
  const clauses = mountClubClauses(form.querySelector<HTMLElement>("#club-clauses")!, profile.id, escape, work, stageClause);
  const periodSelect = form.querySelector<HTMLSelectElement>("#club-finance-period");
  function showFinancePeriod(period: FinancePeriod): void {
    if (!periodSelect) return;
    periodSelect.value = period;
    financePeriod = period;
    for (const panel of form.querySelectorAll<HTMLElement>("[data-finance-period]")) {
      panel.hidden = panel.dataset.financePeriod !== period;
    }
  }
  periodSelect?.addEventListener("change", () => showFinancePeriod(periodSelect.value as FinancePeriod));
  let preparing = false;
  function showSection(next: ClubSection): void {
    section = next;
    for (const button of root.querySelectorAll<HTMLButtonElement>("[data-club-section]")) {
      button.setAttribute("aria-current", String(button.dataset.clubSection === section));
    }
    for (const panel of form.querySelectorAll<HTMLElement>("[data-club-panel]")) {
      panel.hidden = panel.dataset.clubPanel !== section;
    }
    if (section === "history") honours.show();
    if (section === "finance") clauses.show();
  }
  for (const button of root.querySelectorAll<HTMLButtonElement>("[data-club-section]")) {
    button.addEventListener("click", () => {
      const next = button.dataset.clubSection as ClubSection;
      if (section === next) return;
      showSection(next);
      form.scrollTop = 0;
    });
  }
  form.addEventListener("profile-reveal", (event) => {
    const target = event.target as HTMLElement;
    const panel = target.closest<HTMLElement>("[data-club-panel]");
    if (panel) showSection(panel.dataset.clubPanel as ClubSection);
    const period = target.closest<HTMLElement>("[data-finance-period]")?.dataset.financePeriod;
    if (period) showFinancePeriod(period as FinancePeriod);
  });
  for (const field of profile.fields) {
    if (!field.editable || !referenceControls.has(field.control)) continue;
    const input = form.querySelector<HTMLInputElement>(`#${field.key}`)!;
    const combo = mountSearchCombo(input, {
      pageSize: field.control === "people" ? 15 : 50,
      async load(query, start) {
        if (field.control === "people") {
          const page = await invoke<Page<{ id: number; name: string | null; club: string | null }>>(
            "find_preference_targets", { list: 2, query, start },
          );
          return { total: page.total, items: page.items.map(({ id, name, club }) =>
            ({ value: id, label: name ?? copy("referenceById", id), detail: club ?? undefined })) };
        }
        const command = referenceOptions[field.control];
        if (command) {
          const page = await invoke<Page<Option>>(command, { query, start });
          return { total: page.total, items: page.items.map(({ id, label, detail }) =>
            ({ value: id, label, detail: detail ?? undefined })) };
        }
        const page = await invoke<Page<{ id: number; name: string }>>("find_clubs", { query, start });
        return { total: page.total, items: page.items.map(({ id, name }) =>
          ({ value: id, label: name, disabled: id === profile.id })) };
      },
    });
    const clear = form.querySelector<HTMLButtonElement>(`[data-clear-club-field="${field.key}"]`);
    clear?.addEventListener("click", () => combo.setSelection("-1", ""));
    const note = field.key.startsWith("rival_") ? form.querySelector<HTMLElement>(`#${field.key}-note`) : null;
    if (note) {
      const choice = input.closest(".search-combo")?.querySelector<HTMLInputElement>("[data-search-choice]");
      const reciprocal = form.querySelector<HTMLElement>(`[data-rival-reciprocal="${field.key}"]`);
      input.addEventListener("input", () => {
        note.hidden = choice?.value !== field.value;
        if (reciprocal) reciprocal.hidden = note.hidden;
      });
      reciprocal?.querySelector("button")?.addEventListener("click", () => {
        if (dirty()) {
          showProfileError(form, copy("stageTheProfileChangesBeforeEditingThe"), field.key);
          return;
        }
        void work(async () => {
          try {
            await stageRivalReciprocal(field.key, Number(field.value), !field.rival_reciprocal);
          } catch (error) {
            showProfileError(form, error, field.key);
          }
        });
      });
    }
  }
  function readChanges(): Fields {
    const data = moneyFormData(form);
    const changes = Object.fromEntries(profile.fields.flatMap(({ key, value, editable }) => {
      const current = data.get(key);
      return editable && current !== null && current !== value ? [[key, String(current)]] : [];
    }));
    for (const { id, wage, ends_on } of profile.staff) {
      const wageKey = `staff_wage_${id}`;
      const currentWage = data.get(wageKey);
      if (currentWage !== null && currentWage !== (wage?.toString() ?? "")) changes[wageKey] = String(currentWage);
      const endKey = `staff_end_${id}`;
      const currentEnd = data.get(endKey);
      if (typeof currentEnd === "string") {
        const end = parseDate(currentEnd) ?? currentEnd;
        if (end !== (ends_on ?? "")) changes[endKey] = end;
      }
    }
    return changes;
  }
  function dirty(): boolean {
    return Object.keys(readChanges()).length > 0;
  }
  const goalButton = form.querySelector<HTMLButtonElement>("[data-budget-goal]");
  const goalPreview = form.querySelector<HTMLElement>("[data-budget-goal-preview]");
  const budgetAdjustment = form.querySelector<HTMLInputElement>("#transfer_budget_adjustment");
  const balanceInput = form.querySelector<HTMLInputElement>("#balance");
  const savedBalance = profile.fields.find(({ key }) => key === "balance")?.value;
  if (goalButton && goalPreview && budgetAdjustment) {
    function currentBalance(): string | null {
      return balanceInput ? moneyInPounds(balanceInput) : savedBalance ?? null;
    }
    function hasOtherBudgetDrafts(): boolean {
      return Object.keys(readChanges()).some(affectsBudgetProjection);
    }
    const showGoalPreview = (message: string, warning = false) => {
      goalPreview.textContent = message;
      goalPreview.classList.toggle("club-budget-goal-warning", warning);
    };
    const clearGoalOnEdit = (event: Event) => {
      const field = event.target;
      if (field instanceof Element && (field === balanceInput || field === budgetAdjustment || affectsBudgetProjection(field.id))) {
        showGoalPreview("");
      }
    };
    form.addEventListener("input", clearGoalOnEdit);
    form.addEventListener("change", clearGoalOnEdit);
    goalButton.addEventListener("click", () => {
      const balance = currentBalance();
      if (!balance || (balanceInput && !balanceInput.validity.valid)) {
        showGoalPreview(copy("budgetGoalNeedsValidBalance"), true);
        return;
      }
      if (BigInt(balance) <= 0n) {
        showGoalPreview(copy("budgetGoalNeedsPositiveBalance"), true);
        return;
      }
      if (hasOtherBudgetDrafts()) {
        showGoalPreview(copy("budgetGoalStageOtherInputs"), true);
        return;
      }
      void work(async () => {
        const originalAdjustment = moneyInPounds(budgetAdjustment);
        const goal = await invoke<[number, string] | null>("preview_club_transfer_budget_goal", { id: profile.id, balance });
        if (!form.isConnected || currentBalance() !== balance || hasOtherBudgetDrafts() ||
            moneyInPounds(budgetAdjustment) !== originalAdjustment) return;
        if (!goal) {
          showGoalPreview(copy("budgetGoalUnavailable"), true);
          return;
        }
        const [adjustment, estimate] = goal;
        setMoneyInputPounds(budgetAdjustment, String(adjustment));
        const summary = copy("budgetGoalPreview", displayMoney(balance), displayMoney(adjustment), displayMoney(estimate));
        const difference = BigInt(estimate) - BigInt(balance);
        const warning = difference < 0n ? copy("budgetGoalBelowTarget")
          : difference > 0n ? copy("budgetGoalAboveTarget") : "";
        showGoalPreview(warning ? `${summary} ${warning}` : summary, !!warning);
        syncButton();
      });
    });
  }
  function prepareSwap(field: string, selection: number, submit: (id: number) => Promise<void>): void {
    if (dirty()) {
      showProfileError(form, copy("stageTheProfileChangesBeforeStagingThe"), field);
      return;
    }
    void work(async () => {
      try {
        await submit(selection);
      } catch (error) {
        showProfileError(form, error, field);
      }
    });
  }
  function bindSwap(field: string, button: string, submit: (id: number) => Promise<void>): void {
    const choice = form.querySelector<HTMLSelectElement>(`#${field}`);
    const prepare = form.querySelector<HTMLButtonElement>(`#${button}`);
    if (!choice || !prepare) return;
    choice.addEventListener("change", () => {
      clearProfileErrors(form);
      prepare.disabled = !choice.value;
    });
    prepare.addEventListener("click", () => {
      if (choice.value) prepareSwap(field, Number(choice.value), submit);
    });
  }
  bindSwap("division_swap", "prepare-division-swap", stageSwap.division);
  bindSwap("state_swap", "prepare-state-swap", stageSwap.state);
  bindSwap("chairman_swap", "prepare-chairman-swap", stageSwap.chairman);
  const staffFirst = form.querySelector<HTMLSelectElement>("#staff_role_first");
  const staffSecond = form.querySelector<HTMLSelectElement>("#staff_role_swap");
  const prepareStaff = form.querySelector<HTMLButtonElement>("#prepare-staff-role-swap");
  if (staffFirst && staffSecond && prepareStaff) {
    staffFirst.addEventListener("change", () => {
      const first = eligibleStaff.find(({ id }) => String(id) === staffFirst.value);
      const vacancies = first ? vacanciesFor(first).map(({ id, label }) =>
        `<option value="vacancy-${id}" data-job="${id}">${escape(copy("roleVacancy", clubTerm(label)))}</option>`).join("") : "";
      const members = first ? staffOptions(staffMembers.filter(({ detail }) => detail !== first.detail)) : "";
      staffSecond.innerHTML = `<option value="">${copy("selectTheDestination")}</option>${vacancies}${members}`;
      staffSecond.disabled = !first;
      prepareStaff.disabled = true;
      clearProfileErrors(form);
    });
    staffSecond.addEventListener("change", () => {
      clearProfileErrors(form);
      prepareStaff.disabled = !staffSecond.value;
    });
    prepareStaff.addEventListener("click", () => {
      if (staffFirst.value && staffSecond.value) {
        const first = Number(staffFirst.value);
        const job = staffSecond.selectedOptions[0]?.dataset.job;
        if (job !== undefined) {
          prepareSwap("staff_role_swap", Number(job), (destination) => stageSwap.staffVacancy(first, destination));
        } else {
          prepareSwap("staff_role_swap", Number(staffSecond.value), (second) => stageSwap.staff(first, second));
        }
      }
    });
  }
  const staffClubMember = form.querySelector<HTMLSelectElement>("#staff_club_member");
  const staffClub = form.querySelector<HTMLInputElement>("#staff_club_move");
  const prepareStaffClub = form.querySelector<HTMLButtonElement>("#prepare-staff-club-move");
  if (staffClubMember && staffClub && prepareStaffClub) {
    let target: number | undefined;
    staffClub.disabled = true;
    const sync = () => { prepareStaffClub.disabled = !staffClubMember.value || target === undefined || target === profile.id; };
    mountSearchCombo(staffClub, {
      pageSize: 15,
      async load(query, start) {
        const page = await invoke<Page<Option>>("find_staff_club_destinations", { id: profile.id, staff: Number(staffClubMember.value), query, start });
        return {
          total: page.total,
          items: page.items.map(({ id, label }) => ({ value: id, label })),
        };
      },
      onSelect(id) {
        target = id;
        sync();
      },
    });
    staffClubMember.addEventListener("change", () => {
      staffClub.value = "";
      staffClub.dispatchEvent(new Event("input"));
      staffClub.disabled = !staffClubMember.value;
    });
    staffClub.addEventListener("input", () => {
      target = undefined;
      sync();
    });
    prepareStaffClub.addEventListener("click", () => {
      if (staffClubMember.value && target !== undefined) {
        const staff = Number(staffClubMember.value);
        prepareSwap("staff_club_move", target, (destination) => stageSwap.staffClub(staff, destination));
      }
    });
  }
  const hireStaff = form.querySelector<HTMLInputElement>("#staff_hire");
  const hireWage = form.querySelector<HTMLInputElement>("#staff_hire_wage");
  const hireEnd = form.querySelector<HTMLInputElement>("#staff_hire_end");
  const prepareHire = form.querySelector<HTMLButtonElement>("#prepare-staff-hire");
  if (hireStaff && hireWage && hireEnd && prepareHire) {
    let staff: number | undefined;
    const sync = () => {
      prepareHire.disabled = staff === undefined || !hireWage.value || !hireWage.validity.valid || !hireEnd.value;
    };
    mountSearchCombo(hireStaff, {
      pageSize: 15,
      async load(query, start) {
        const page = await invoke<Page<Option>>("find_staff_hires", { id: profile.id, query, start });
        return { total: page.total, items: page.items.map(({ id, label, detail }) =>
          ({ value: id, label, detail: detail ? clubTerm(detail) : undefined })) };
      },
      onSelect(id) {
        staff = id;
        sync();
      },
    });
    hireStaff.addEventListener("input", () => {
      staff = undefined;
      sync();
    });
    hireWage.addEventListener("input", sync);
    hireEnd.addEventListener("input", sync);
    prepareHire.addEventListener("click", () => {
      if (staff !== undefined && !prepareHire.disabled) {
        const wage = hireWage.valueAsNumber;
        const end = parseDate(hireEnd.value);
        if (!end) {
          showProfileError(form, copy("invalidDate"), hireEnd.id);
          return;
        }
        prepareSwap("staff_hire", staff, (id) => stageSwap.hireStaff(id, wage, end));
      }
    });
  }
  const manager = form.querySelector<HTMLInputElement>("#manager_swap");
  const prepareManager = form.querySelector<HTMLButtonElement>("#prepare-manager-swap");
  if (manager && prepareManager) {
    let other: number | undefined;
    mountSearchCombo(manager, {
      pageSize: 15,
      async load(query, start) {
        const page = await invoke<Page<Option>>("find_club_manager_swaps", { id: profile.id, query, start });
        return { total: page.total, items: page.items.map(({ id, label, detail }) =>
          ({ value: id, label, detail: detail ?? undefined })) };
      },
      onSelect(id) {
        other = id;
        prepareManager.disabled = false;
      },
    });
    manager.addEventListener("input", () => {
      other = undefined;
      prepareManager.disabled = true;
    });
    prepareManager.addEventListener("click", () => {
      if (other !== undefined) prepareSwap("manager_swap", other, stageSwap.manager);
    });
  }
  const draftControls = new Set<HTMLElement>();
  function syncButton(): void {
    if (balanceInput) balanceInput.classList.toggle("negative-balance", Number(moneyInPounds(balanceInput)) < 0);
    const keys = Object.keys(readChanges());
    const hasDraft = keys.length > 0;
    for (const control of draftControls) setEditState(control, false, stagedControls.has(control));
    draftControls.clear();
    for (const key of keys) {
      const control = form.querySelector<HTMLElement>(`#${CSS.escape(key)}`);
      if (!control) continue;
      draftControls.add(control);
      setEditState(control, true, stagedControls.has(control));
    }
    prepareButton.disabled = preparing || !hasDraft;
    const counts = new Map<string, number>();
    for (const { section } of preparedChanges()) counts.set(section, (counts.get(section) ?? 0) + 1);
    syncProfileEditStatus(root, draftStatus, hasDraft, counts);
  }
  async function prepare(): Promise<boolean> {
    clearProfileErrors(form);
    for (const input of form.querySelectorAll<HTMLInputElement>("input[data-date-input][name]:not(:disabled)")) {
      if (input.value && !parseDate(input.value)) {
        showProfileError(form, copy("invalidDate"), input.id);
        return false;
      }
    }
    const invalidAmount = form.querySelector<HTMLInputElement>("input[data-money-input]:invalid");
    if (invalidAmount) {
      showProfileError(form, invalidAmount.validity.valueMissing ? copy("fillInThisField") : copyValidity(invalidAmount), invalidAmount.id);
      return false;
    }
    preparing = true;
    syncButton();
    try {
      await submit(readChanges(), section, financePeriod);
      return true;
    } catch (error) {
      showProfileError(form, error);
      return false;
    } finally {
      preparing = false;
      syncButton();
    }
  }
  form.addEventListener("input", syncButton);
  form.addEventListener("change", syncButton);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (dirty()) void work(async () => { await prepare(); });
  });
  showSection(section);
  if (podium.initial !== undefined) {
    const record = podium.initial;
    void work(() => honours.open(record));
  }
  syncButton();
  return { dirty, prepare, syncDraft: syncButton };
}
