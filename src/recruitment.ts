import { invoke } from "@tauri-apps/api/core";
import { rating } from "./ability-rating";
import { mountCompactFilters } from "./compact-filters";
import { editorError } from "./editor-errors";
import { fieldHelp, fieldHelpLabel } from "./field-help";
import { locale, t } from "./i18n";
import { moneyMarkup } from "./money-display";
import { playerPositionBadge, playerRoleLabel, playerRoles, playerSideLabel, playerSides,
  type PlayerPosition, type PlayerRole, type PlayerSide } from "./player-position";
import { displayMoney } from "./profile-copy";
import { planMarkup, planSections, type Plan } from "./squad-planning";

type Club = { id: number; name: string };
const formationSlots = {
  goalkeeper: ["recruitmentGoalkeeper", "goalkeeper"],
  leftBack: ["recruitmentLeftBack", "defender", "left"],
  centreBack: ["recruitmentCentreBack", "defender", "centre"],
  rightBack: ["recruitmentRightBack", "defender", "right"],
  leftMidfield: ["recruitmentLeftMidfield", "midfielder", "left"],
  centralMidfield: ["recruitmentCentralMidfield", "midfielder", "centre"],
  rightMidfield: ["recruitmentRightMidfield", "midfielder", "right"],
  leftAttack: ["recruitmentLeftAttack", "attackingMidfielder", "left"],
  rightAttack: ["recruitmentRightAttack", "attackingMidfielder", "right"],
  striker: ["recruitmentStriker", "striker", "centre"],
} as const;
const categories = {
  bargains: "recruitmentBargains",
  free_agents: "recruitmentFreeAgents",
  prospects: "recruitmentProspects",
} as const;
const categoryOrder = ["bargains", "free_agents", "prospects"] as const;
type Category = keyof typeof categories;
export type FormationSlot = keyof typeof formationSlots;
type DepthPlayer = {
  id: number;
  name: string;
  ca: number | null;
  role_rating: number;
  side_rating: number | null;
  other_positions: FormationSlot[];
};
type Depth = {
  position: FormationSlot;
  slots: number;
  starters: DepthPlayer[];
  backups: DepthPlayer[];
  alternative: DepthPlayer | null;
};
type AvailabilityIssue = { id: number; name: string; injury_days: number | null; suspended: boolean; unknown: boolean };
type SquadReport = { squad_size: number; average_age: number | null; rows: Depth[]; issues: AvailabilityIssue[] };
type Candidate = {
  id: number; name: string; club: string | null; playing_position: PlayerPosition; age: number | null;
  ca: number; pa?: number; asking_price: number; wage: number | null;
};
const marketColumns = {
  name: "player",
  club: "club",
  position: "recruitmentPositions",
  age: "recruitmentAge",
  ca: "currentAbilityField",
  pa: "potentialAbilityField",
  asking_price: "recruitmentAskingPrice",
  wage: "recruitmentWage",
} as const;
type MarketColumn = keyof typeof marketColumns;
type MarketSort = { column: MarketColumn; direction: "ascending" | "descending" };
type Market = Record<Category, Candidate[]> & {
  limits: { maximum_fee: number | null; weekly_wage: number | null; squad_ability: number | null } | null;
  interest_available: boolean;
  interest_incomplete: boolean;
};

export type RecruitmentView = {
  kind: "recruitment";
  tacticalFit?: boolean;
  minimumCA?: number;
  maximumAge?: number;
  role?: PlayerRole;
  side?: PlayerSide;
  category?: Category;
  sort?: MarketSort;
  showPotential: boolean;
  interestedOnly?: boolean;
};

function sortCandidates(players: Candidate[], { column, direction }: MarketSort): Candidate[] {
  const collator = new Intl.Collator(locale, { sensitivity: "base" });
  const value = (player: Candidate) => {
    if (column !== "position") return player[column];
    const { roles, sides } = player.playing_position;
    return [
      roles.map((role) => playerRoles.indexOf(role)).join(""),
      sides.map((side) => playerSides.indexOf(side)).join(""),
    ].join("/");
  };
  return [...players].sort((a, b) => {
    const left = value(a);
    const right = value(b);
    if (left == null) return right == null ? 0 : 1;
    if (right == null) return -1;
    const comparison = typeof left === "number" && typeof right === "number"
      ? left - right : collator.compare(String(left), String(right));
    return direction === "ascending" ? comparison : -comparison;
  });
}

export function renderRecruitment(
  main: HTMLElement,
  view: RecruitmentView,
  club: Club | undefined,
  hasDate: boolean,
  escape: (value: string) => string,
  openPlayer: (id: number) => void,
  focusPlayer?: string,
): void {
  main.innerHTML = `
    <section class="recruitment" aria-labelledby="recruitment-title">
      <header class="recruitment-heading">
        <h1 id="recruitment-title" tabindex="-1">${t("recruitment")}</h1>
        ${club ? `<p class="muted">${escape(club.name)}</p>` : ""}
      </header>
      ${club ? `
      <div class="recruitment-controls" id="market-filters">
        <div>
          <label for="recruitment-position">${t("recruitmentPositions")}</label>
          <select id="recruitment-position">
            <option value="">${t("recruitmentAllPositions")}</option>
            ${playerRoles.map((role) => `<option value="${role}"${view.role === role ? " selected" : ""}>${playerRoleLabel(role)}</option>`).join("")}
          </select>
        </div>
        <div>
          <label for="recruitment-side">${t("recruitmentSide")}</label>
          <select id="recruitment-side">
            <option value="">${t("recruitmentAnySide")}</option>
            ${playerSides.map((side) => `<option value="${side}"${view.side === side ? " selected" : ""}>${playerSideLabel(side)}</option>`).join("")}
          </select>
        </div>
        <div>
          ${fieldHelpLabel("market-min-ca", t("planMinCA"), t("marketAbilityHint"), escape)}
          <input type="number" id="market-min-ca" min="1" max="200" value="${view.minimumCA ?? ""}">
        </div>
        <div>
          <label for="market-max-age">${t("planMaxAge")}</label>
          <input type="number" id="market-max-age" min="1" max="120" value="${view.maximumAge ?? ""}">
        </div>
        <label class="recruitment-checkbox" hidden><input type="checkbox" id="recruitment-fit"><span></span></label>
        <label class="recruitment-checkbox" hidden><input type="checkbox" id="recruitment-interested"${view.interestedOnly ? " checked" : ""}> ${t("recruitmentInterested")}</label>
        <button class="row-link" type="button" id="market-clear" hidden>${t("marketClear")}</button>
      </div>
      <div class="recruitment-market-actions">
        <div class="recruitment-categories" role="group" aria-label="${t("recruitmentOpportunities")}">
          ${categoryOrder.map((category) => `<button type="button" class="button" data-recruit-category="${category}"
            aria-controls="recruitment-results" aria-pressed="false">${t(categories[category])}</button>`).join("")}
        </div>
        <label class="recruitment-checkbox" hidden><input type="checkbox" id="recruitment-potential"${view.showPotential ? " checked" : ""}> ${t("recruitmentPotential")}</label>
      </div>
      <div id="recruitment-results"></div>`
        : `<p class="empty" role="status">${t("recruitmentNoManagedClub")}</p>`}
    </section>`;
  if (!club) return;
  const section = main.querySelector<HTMLElement>(".recruitment")!;
  const filters = section.querySelector<HTMLElement>("#market-filters")!;
  const clear = filters.querySelector<HTMLButtonElement>("#market-clear")!;
  const activeFilters = () => Array.from(filters.querySelectorAll<HTMLInputElement | HTMLSelectElement>("input, select"))
    .filter(field => field instanceof HTMLInputElement && field.type === "checkbox"
      ? field.checked && !field.closest("[hidden]") : field.value).length;
  const refreshFilterCount = mountCompactFilters(filters, () => {
    const count = activeFilters();
    clear.hidden = !count;
    return count;
  });
  filters.addEventListener("input", refreshFilterCount);
  const results = section.querySelector<HTMLElement>("#recruitment-results")!;
  const position = section.querySelector<HTMLSelectElement>("#recruitment-position")!;
  const side = section.querySelector<HTMLSelectElement>("#recruitment-side")!;
  const fit = section.querySelector<HTMLInputElement>("#recruitment-fit")!;
  const fitLabel = fit.closest("label")!;
  function selectedSlot() {
    return (Object.keys(formationSlots) as FormationSlot[]).find(key => {
      const [, role, side] = formationSlots[key];
      return role === view.role && side === view.side;
    });
  }
  const interested = section.querySelector<HTMLInputElement>("#recruitment-interested")!;
  const interestedLabel = interested.closest("label")!;
  const potential = section.querySelector<HTMLInputElement>("#recruitment-potential")!;
  const potentialLabel = potential.closest("label")!;
  const categoryButtons = section.querySelectorAll<HTMLButtonElement>("[data-recruit-category]");
  const heading = section.querySelector<HTMLElement>("#recruitment-title")!;
  const money = (amount: number) => moneyMarkup(displayMoney(amount));
  let marketRequest = 0;
  let lastMarket: Market | undefined;
  let displayedCategory: Category | undefined;

  function nextDirection(column: MarketColumn): MarketSort["direction"] {
    if (view.sort?.column === column) return view.sort.direction === "ascending" ? "descending" : "ascending";
    return column === "ca" || column === "pa" ? "descending" : "ascending";
  }

  function sortHeader(column: MarketColumn): string {
    const label = t(marketColumns[column]);
    const direction = view.sort?.column === column ? view.sort.direction : undefined;
    const action = t(nextDirection(column) === "ascending" ? "sortColumnAscending" : "sortColumnDescending", { column: label });
    const title = escape(action);
    const arrow = direction === "ascending" ? "↑" : direction === "descending" ? "↓" : "↕";
    return `<th scope="col"${direction ? ` aria-sort="${direction}"` : ""}>
      <button type="button" class="directory-sort" data-recruit-sort="${column}" aria-label="${title}" title="${title}">
        ${column === "ca" || column === "pa" ? t(column) : label} <span aria-hidden="true">${arrow}</span>
      </button>
    </th>`;
  }

  function renderOpportunities(market: Market): void {
    interestedLabel.hidden = !market.interest_available;
    if (!market.interest_available) {
      view.interestedOnly = false;
      interested.checked = false;
    }
    refreshFilterCount();
    const category = view.category ?? categoryOrder.find((key) => market[key].length) ?? "bargains";
    displayedCategory = category;
    for (const button of categoryButtons) button.setAttribute("aria-pressed", String(button.dataset.recruitCategory === category));
    const { limits } = market;
    potentialLabel.hidden = category !== "prospects" || !limits || !hasDate;
    if (!limits || limits.squad_ability === null) {
      results.innerHTML = `<p class="empty" role="status">${t("recruitmentMarketUnavailable")}</p>`;
      return;
    }
    const freeOnly = category === "free_agents";
    const showPotential = category === "prospects" && view.showPotential;
    const columns: MarketColumn[] = ["name", ...(freeOnly ? [] : ["club"] as const), "position", "age", "ca",
      ...(showPotential ? ["pa"] as const : []), ...(freeOnly ? [] : ["asking_price", "wage"] as const)];
    const players = view.sort && columns.includes(view.sort.column)
      ? sortCandidates(market[category], view.sort) : market[category];
    const costNote = `
        <div><dt>${t("recruitmentFeeLimit")}</dt><dd>${limits.maximum_fee === null ? "—" : money(limits.maximum_fee)}</dd></div>
        <div><dt>${t("recruitmentWageLimit")}</dt><dd>${limits.weekly_wage === null ? "—" : money(limits.weekly_wage)}</dd></div>
      `;
    const note = category === "bargains" ? "recruitmentBargainMethod"
      : freeOnly ? "recruitmentFreeMethod" : hasDate ? "recruitmentProspectMethod" : "recruitmentYouthUnavailable";
    const summary = `<dl class="recruitment-limits">
        <div><dt>${t("players")}</dt><dd>${players.length}</dd></div>
        ${freeOnly ? "" : costNote}
      </dl><p class="recruitment-note">${t(note)}</p>
      ${market.interest_incomplete ? `<p class="recruitment-note" role="status">${t("recruitmentInterestIncomplete")}</p>` : ""}`;
    if (!players.length) {
      const missingCosts = category === "bargains" && (limits.maximum_fee === null || limits.weekly_wage === null);
      const emptyMessage = missingCosts ? "recruitmentCostsUnavailable" : "recruitmentMarketEmpty";
      results.innerHTML = `${summary}<p class="empty" role="status">${t(emptyMessage)}</p>`;
      return;
    }
    results.innerHTML = `${summary}
      <div class="table-frame"><table class="market-table" aria-label="${t(categories[category])}">
        <thead><tr>${columns.map(sortHeader).join("")}</tr></thead>
        <tbody>${players.map((player) => `<tr>
          <th scope="row"><button class="row-link" type="button" data-recruit-player="${player.id}">${escape(player.name)}</button></th>
          ${freeOnly ? "" : `<td>${player.club ? escape(player.club) : t("noClub")}</td>`}
          <td>${playerPositionBadge(player.playing_position, escape)}</td>
          <td>${player.age ?? "—"}</td><td>${rating(player.ca)}</td>
          ${showPotential ? `<td>${player.pa === undefined ? "—" : rating(player.pa)}</td>` : ""}
          ${freeOnly ? "" : `<td>${player.asking_price === 0 ? t("recruitmentNoFee") : money(player.asking_price)}</td>
          <td>${player.wage === null ? t("recruitmentWageNegotiable") : money(player.wage)}</td>`}
        </tr>`).join("")}</tbody>
      </table></div>`;
  }

  async function loadOpportunities(focus?: string): Promise<void> {
    const slot = selectedSlot();
    fitLabel.hidden = !slot;
    fit.checked = Boolean(slot && view.tacticalFit);
    fitLabel.querySelector("span")!.textContent = slot
      ? t("recruitmentTacticalFit", { position: t(formationSlots[slot][0]) }) : "";
    refreshFilterCount();
    const request = ++marketRequest;
    lastMarket = undefined;
    results.setAttribute("aria-busy", "true");
    results.innerHTML = `<p class="loading-state" role="status">${t("loadingList")}</p>`;
    try {
      const market = await invoke<Market>("recruitment_opportunities", {
        filters: {
          tactical_slot: fit.checked ? slot : null,
          role: view.role ?? null, side: view.side ?? null,
          minimum_ca: view.minimumCA ?? null, maximum_age: view.maximumAge ?? null,
          show_potential: view.showPotential,
          interested_only: view.interestedOnly ?? false,
        },
      });
      if (!section.isConnected || request !== marketRequest) return;
      lastMarket = market;
      renderOpportunities(market);
      if (focus) (section.querySelector<HTMLElement>(focus) ?? heading).focus();
    } catch (error) {
      if (section.isConnected && request === marketRequest) {
        results.innerHTML = `<p class="empty" role="alert">${escape(editorError(error))}</p>`;
      }
    } finally {
      if (request === marketRequest) results.removeAttribute("aria-busy");
    }
  }

  for (const [id, key] of [["market-min-ca", "minimumCA"], ["market-max-age", "maximumAge"]] as const) {
    const input = section.querySelector<HTMLInputElement>(`#${id}`)!;
    input.addEventListener("change", () => {
      if (!input.reportValidity()) {
        input.value = String(view[key] ?? "");
        refreshFilterCount();
        return;
      }
      view[key] = input.value === "" ? undefined : input.valueAsNumber;
      void loadOpportunities();
    });
  }
  clear.addEventListener("click", () => {
    view.category ??= displayedCategory;
    view.role = view.side = view.minimumCA = view.maximumAge = undefined;
    view.tacticalFit = view.interestedOnly = false;
    position.value = side.value = "";
    for (const input of filters.querySelectorAll<HTMLInputElement>("input[type=number]")) input.value = "";
    interested.checked = false;
    position.focus();
    void loadOpportunities();
  });
  fit.addEventListener("change", () => {
    view.tacticalFit = fit.checked;
    void loadOpportunities();
  });
  position.addEventListener("change", () => {
    view.tacticalFit = false;
    view.role = playerRoles.find((role) => role === position.value);
    void loadOpportunities();
  });
  side.addEventListener("change", () => {
    view.tacticalFit = false;
    view.side = playerSides.find((value) => value === side.value);
    void loadOpportunities();
  });
  interested.addEventListener("change", () => {
    view.category ??= displayedCategory;
    view.interestedOnly = interested.checked;
    void loadOpportunities();
  });
  potential.addEventListener("change", () => {
    view.showPotential = potential.checked;
    void loadOpportunities();
  });
  section.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("button");
    const column = button?.dataset.recruitSort as MarketColumn | undefined;
    if (column && lastMarket) {
      view.sort = { column, direction: nextDirection(column) };
      renderOpportunities(lastMarket);
      results.querySelector<HTMLElement>(`[data-recruit-sort="${column}"]`)?.focus();
    } else if (button?.dataset.recruitCategory) {
      view.category = button.dataset.recruitCategory as Category;
      if (lastMarket) renderOpportunities(lastMarket);
    } else if (button?.dataset.recruitPlayer) {
      openPlayer(Number(button.dataset.recruitPlayer));
    }
  });

  void loadOpportunities(focusPlayer);
}

export type SquadDepthView = {
  kind: "squad-depth";
  formation: "442" | "433";
  availableOnly?: boolean;
  section?: keyof typeof planSections;
  reveal?: boolean;
  start?: number;
};

type OpportunityFilters = Pick<RecruitmentView, "tacticalFit" | "role" | "side" | "minimumCA" | "maximumAge" | "category">;

export function renderSquadDepth(
  main: HTMLElement,
  view: SquadDepthView,
  club: Club | undefined,
  escape: (value: string) => string,
  openOpportunities: (filters: OpportunityFilters) => void,
  openPlayer: (id: number) => void,
  stageSquadAction: (club: number, years?: number) => void,
  focusPlayer?: string,
): void {
  main.innerHTML = `
    <section class="recruitment" aria-labelledby="recruitment-depth-title">
      <header class="recruitment-heading">
        <h1 id="recruitment-depth-title">${t("recruitmentDepth")}</h1>
        ${club ? `<p class="muted">${escape(club.name)}</p>` : ""}
      </header>
      ${club ? `
      <div class="recruitment-controls">
        <div>
          <label for="recruitment-formation">${t("recruitmentShape")}</label>
          <select id="recruitment-formation">
            <option value="442">4-4-2</option>
            <option value="433"${view.formation === "433" ? " selected" : ""}>4-3-3</option>
          </select>
        </div>
        <div id="depth-scope-field">
          ${fieldHelpLabel("depth-scope", t("depthScope"), t("depthRules"), escape)}
          <select id="depth-scope">
            <option value="full">${t("depthFull")}</option>
            <option value="available"${view.availableOnly ? " selected" : ""}>${t("depthAvailable")}</option>
          </select>
        </div>
        <label id="plan-reveal-field" class="recruitment-checkbox" hidden>
          <input type="checkbox" id="plan-reveal"${view.reveal ? " checked" : ""}> ${t("recruitmentPotential")}
        </label>
      </div>
      <div class="recruitment-market-actions"><div class="recruitment-categories" role="group" aria-label="${t("recruitmentDepth")}">
        ${Object.entries(planSections).map(([key, title]) => `<button class="button" type="button" data-plan-section="${key}"
          aria-controls="recruitment-depth">${t(title)}</button>`).join("")}
      </div></div>
      <div id="recruitment-depth"></div>`
        : `<p class="empty" role="status">${t("recruitmentNoManagedClub")}</p>`}
    </section>`;
  if (!club) return;
  const clubId = club.id;
  const depth = main.querySelector<HTMLElement>("#recruitment-depth")!;
  const shape = main.querySelector<HTMLSelectElement>("#recruitment-formation")!;
  const label = (key: FormationSlot) => t(formationSlots[key][0]);
  let depthRequest = 0;

  function renderDepth({ rows, squad_size, average_age, issues }: SquadReport): void {
    const number = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 });
    const mean = (group: DepthPlayer[]) => {
      const values = group.flatMap(player => player.ca ?? []);
      return values.length ? values.reduce((sum, ca) => sum + ca, 0) / values.length : null;
    };
    const average = (group: DepthPlayer[]) => {
      const value = mean(group);
      return value === null ? "—" : number.format(value);
    };
    const signed = new Intl.NumberFormat(locale, { maximumFractionDigits: 1, signDisplay: "exceptZero" });
    const difference = (row: Depth) => {
      const first = mean(row.starters);
      const second = mean(row.backups);
      return first === null || second === null ? "—" : signed.format(second - first);
    };
    const starters = rows.flatMap(row => row.starters);
    const backups = rows.flatMap(row => row.backups);
    const slots = rows.reduce((sum, row) => sum + row.slots, 0);
    const gaps = rows.filter(row => row.backups.length < row.slots || row.starters.length < row.slots);
    const metrics = [
      [t("depthSize"), squad_size],
      [t("depthAge"), average_age === null ? "—" : number.format(average_age)],
      [t("depthStarterCA"), average(starters)],
      [t("depthBackupCA"), average(backups)],
      [t("recruitmentCoverage"), `${starters.length + backups.length}/${2 * slots}`],
      [t("depthGaps"), gaps.length],
    ];
    const link = (player: Pick<DepthPlayer, "id" | "name">) =>
      `<button class="row-link" type="button" data-recruit-player="${player.id}">${escape(player.name)}</button>`;
    const issueText = (issue: AvailabilityIssue) => [
      issue.injury_days !== null && t("depthInjury", { days: issue.injury_days }),
      issue.suspended && t("depthSuspended"),
      issue.unknown && t("depthUnknown"),
    ].filter(Boolean).join(" · ");
    const issuesById = new Map(issues.map(issue => [issue.id, issueText(issue)]));
    const backupRoles = new Map(rows.flatMap(row => row.backups.map(player => [player.id, row.position] as const)));
    const playerEntry = (player: DepthPlayer) => `
      <div>${link(player)} <span class="depth-ca">CA ${player.ca ?? "—"}</span>
      ${issuesById.has(player.id) ? `<small class="recruitment-gap">${issuesById.get(player.id)}</small>` : ""}</div>`;
    const fit = (player: DepthPlayer) => `
      <div>${escape(player.name)} · ${player.role_rating}/20${player.side_rating === null ? "" : ` · ${player.side_rating}/20`}
      ${player.other_positions.length ? `<span class="muted"> · ${t("depthAlso")} ${player.other_positions.map(label).join(", ")}</span>` : ""}</div>`;
    const names = (group: DepthPlayer[], count: number) => `
      <span class="recruitment-count">${group.length}/${count}</span>
      ${group.map(playerEntry).join("")}`;
    depth.innerHTML = `
      <dl class="depth-metrics">${metrics.map(([title, value]) =>
        `<div><dt>${title}</dt><dd>${value}</dd></div>`).join("")}</dl>
      ${(["starters", "backups"] as const).map(group => {
        const missing = gaps.filter(row => row[group].length < row.slots);
        if (!missing.length) return "";
        return `<p class="depth-alert ${group}"><strong>${t(group === "starters" ? "recruitmentGap" : "recruitmentCoverGap")}</strong>
          ${missing.map(row => `<button type="button" class="row-link" data-recruit-position="${row.position}"
            aria-label="${t("recruitmentSeeOpportunities")} · ${label(row.position)}">${label(row.position)} (−${row.slots - row[group].length})</button>`).join(" · ")}</p>`;
      }).join("")}
      ${issues.length ? `<details class="depth-issues"><summary>${t("depthAbsences")} (${issues.length})</summary>
        ${issues.map(issue => `<div>${link(issue)} · ${issueText(issue)}</div>`).join("")}</details>` : ""}
      ${view.availableOnly ? `<p class="recruitment-note">${t("depthRules")}</p>` : ""}
      <div class="table-frame"><table aria-labelledby="recruitment-depth-title">
        <thead><tr>
          <th scope="col">${t("recruitmentPosition")}</th>
          <th scope="col">${t("recruitmentStarters")}</th>
          <th scope="col">${t("recruitmentBackups")}</th>
          <th scope="col"><div class="field-heading">${t("depthDifference")} ${fieldHelp("depth-method", t("depthDifference"), t("recruitmentMethod"), escape)}</div></th>
          <th scope="col">${t("recruitmentCoverage")}</th>
          <th scope="col"><span class="sr-only">${t("actions")}</span></th>
        </tr></thead>
        <tbody>${rows.map(row => {
          const { position, slots, starters, backups, alternative } = row;
          const shared = alternative && backupRoles.get(alternative.id);
          const qualified = [...starters, ...backups, ...(alternative ? [alternative] : [])];
          const gap = starters.length < slots ? "recruitmentGap" : backups.length < slots ? "recruitmentCoverGap" : "recruitmentCovered";
          const [, role, side] = formationSlots[position];
          return `<tr class="depth-position" data-coverage="${gap}">
            <th scope="row">${playerPositionBadge({ roles: [role], sides: side ? [side] : [] }, escape, label(position))}</th>
            <td>${names(starters, slots)}</td><td>${names(backups, slots)}</td>
            <td class="depth-delta">${difference(row)}</td>
            <td><span class="depth-status">${t(gap)}</span></td>
            <td><button class="button" type="button" data-recruit-position="${position}"
              aria-label="${t("recruitmentSeeOpportunities")} · ${label(position)}">${t("recruitmentSeeOpportunities")}</button></td>
          </tr>
          ${qualified.length ? `<tr><td class="depth-options" colspan="6">
            <details><summary>${t("depthFit")} · ${label(position)}</summary>${qualified.map(fit).join("")}</details>
            ${alternative ? `<div>${t("depthAlternative")} · ${link(alternative)} · CA ${alternative.ca ?? "—"}
              ${shared ? `<span class="recruitment-gap"> · ${t("depthShared", { position: label(shared) })}</span>` : ""}
              ${issuesById.has(alternative.id) ? `<span class="recruitment-gap"> · ${issuesById.get(alternative.id)}</span>` : ""}</div>` : ""}
          </td></tr>` : ""}`;
        }).join("")}</tbody>
      </table></div>`;
  }

  const sections = main.querySelectorAll<HTMLButtonElement>("[data-plan-section]");
  const scopeField = main.querySelector<HTMLElement>("#depth-scope-field")!;
  const revealField = main.querySelector<HTMLElement>("#plan-reveal-field")!;

  async function loadDepth(pageChange = false): Promise<void> {
    const request = ++depthRequest;
    const section = view.section ?? "depth";
    sections.forEach(button => button.setAttribute("aria-pressed", String(button.dataset.planSection === section)));
    scopeField.hidden = section !== "depth";
    revealField.hidden = section !== "development";
    depth.setAttribute("aria-busy", "true");
    depth.innerHTML = `<p class="loading-state" role="status">${t("loadingList")}</p>`;
    try {
      const report = section === "depth"
        ? await invoke<SquadReport>("recruitment_depth", { club: clubId, formation: view.formation, availableOnly: Boolean(view.availableOnly) })
        : await invoke<Plan>("squad_plan", { club: clubId, formation: view.formation, section, reveal: Boolean(view.reveal), start: view.start ?? 0 });
      if (depth.isConnected && request === depthRequest) {
        if ("section" in report) {
          view.start = report.start;
          depth.innerHTML = planMarkup(report, Boolean(view.reveal), label, escape);
          if (pageChange) depth.querySelector<HTMLButtonElement>("table [data-recruit-player]")?.focus();
        } else renderDepth(report);
        if (focusPlayer && request === 1) {
          const target = depth.querySelector<HTMLElement>(`table ${focusPlayer}`) ?? depth.querySelector<HTMLElement>(focusPlayer);
          target?.closest("details")?.setAttribute("open", "");
          target?.focus();
        }
      }
    } catch (error) {
      if (depth.isConnected && request === depthRequest) {
        depth.innerHTML = `<p class="empty" role="alert">${escape(editorError(error))}</p>`;
      }
    } finally {
      if (request === depthRequest) depth.removeAttribute("aria-busy");
    }
  }

  const scope = main.querySelector<HTMLSelectElement>("#depth-scope")!;
  sections.forEach(button => button.addEventListener("click", () => {
    view.section = button.dataset.planSection as keyof typeof planSections;
    view.start = 0;
    void loadDepth();
  }));
  const reveal = main.querySelector<HTMLInputElement>("#plan-reveal")!;
  reveal.addEventListener("change", () => {
    view.reveal = reveal.checked;
    view.start = 0;
    void loadDepth();
  });
  scope.addEventListener("change", () => {
    view.availableOnly = scope.value === "available";
    void loadDepth();
  });
  shape.addEventListener("change", () => {
    view.formation = shape.value === "433" ? "433" : "442";
    view.start = 0;
    void loadDepth();
  });
  depth.addEventListener("click", (event) => {
    if ((event.target as Element).closest("#clear-concerns")) return stageSquadAction(clubId);
    if ((event.target as Element).closest("#postpone-retirements")) {
      const years = depth.querySelector<HTMLSelectElement>("#retirement-years")!;
      return stageSquadAction(clubId, Number(years.value));
    }
    const page = (event.target as Element).closest<HTMLButtonElement>("[data-plan-page]");
    if (page) {
      view.start = Number(page.dataset.planPage);
      void loadDepth(true);
      return;
    }
    const player = (event.target as Element).closest<HTMLButtonElement>("[data-recruit-player]");
    if (player) return openPlayer(Number(player.dataset.recruitPlayer));
    const button = (event.target as Element).closest<HTMLButtonElement>("[data-recruit-position]");
    const slot = button?.dataset.recruitPosition as FormationSlot | undefined;
    if (!slot || depth.getAttribute("aria-busy") === "true") return;
    const [, role, side] = formationSlots[slot];
    openOpportunities({
      role, side, tacticalFit: true,
      category: button?.dataset.need === "successor" ? "prospects" : undefined,
      minimumCA: Number(button?.dataset.minCa) || undefined,
      maximumAge: Number(button?.dataset.maxAge) || undefined,
    });
  });
  void loadDepth();
}
