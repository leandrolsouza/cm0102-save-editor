import { invoke } from "@tauri-apps/api/core";
import { rating } from "./ability-rating";
import { editorError } from "./editor-errors";
import { locale, t } from "./i18n";
import { moneyMarkup } from "./money-display";
import { playerPositionBadge, playerRoleLabel, playerRoles, playerSideLabel, playerSides,
  type PlayerPosition, type PlayerRole, type PlayerSide } from "./player-position";
import { displayMoney } from "./profile-copy";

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
type FormationSlot = keyof typeof formationSlots;
type Depth = { position: FormationSlot; slots: number; starters: string[]; backups: string[] };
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
      <div class="recruitment-controls">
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
        <label class="recruitment-checkbox" hidden><input type="checkbox" id="recruitment-interested"${view.interestedOnly ? " checked" : ""}> ${t("recruitmentInterested")}</label>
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
  const results = section.querySelector<HTMLElement>("#recruitment-results")!;
  const position = section.querySelector<HTMLSelectElement>("#recruitment-position")!;
  const side = section.querySelector<HTMLSelectElement>("#recruitment-side")!;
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
      <dl class="recruitment-limits">
        <div><dt>${t("recruitmentFeeLimit")}</dt><dd>${limits.maximum_fee === null ? "—" : money(limits.maximum_fee)}</dd></div>
        <div><dt>${t("recruitmentWageLimit")}</dt><dd>${limits.weekly_wage === null ? "—" : money(limits.weekly_wage)}</dd></div>
      </dl>`;
    const note = category === "bargains" ? "recruitmentBargainMethod"
      : freeOnly ? "recruitmentFreeMethod" : hasDate ? "recruitmentProspectMethod" : "recruitmentYouthUnavailable";
    const summary = `${freeOnly ? "" : costNote}<p class="recruitment-note">${t(note)}</p>
      ${market.interest_incomplete ? `<p class="recruitment-note" role="status">${t("recruitmentInterestIncomplete")}</p>` : ""}`;
    if (!players.length) {
      const missingCosts = category === "bargains" && (limits.maximum_fee === null || limits.weekly_wage === null);
      const emptyMessage = missingCosts ? "recruitmentCostsUnavailable" : "recruitmentMarketEmpty";
      results.innerHTML = `${summary}<p class="empty" role="status">${t(emptyMessage)}</p>`;
      return;
    }
    results.innerHTML = `${summary}
      <div class="table-frame"><table aria-label="${t(categories[category])}">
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
    const request = ++marketRequest;
    lastMarket = undefined;
    results.setAttribute("aria-busy", "true");
    results.innerHTML = `<p class="empty" role="status">${t("loadingList")}</p>`;
    try {
      const market = await invoke<Market>("recruitment_opportunities", {
        filters: {
          role: view.role ?? null, side: view.side ?? null,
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

  position.addEventListener("change", () => {
    view.role = playerRoles.find((role) => role === position.value);
    void loadOpportunities();
  });
  side.addEventListener("change", () => {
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
};

type OpportunityFilters = Pick<RecruitmentView, "role" | "side">;

export function renderSquadDepth(
  main: HTMLElement,
  view: SquadDepthView,
  club: Club | undefined,
  escape: (value: string) => string,
  openOpportunities: (filters: OpportunityFilters) => void,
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
      </div>
      <div id="recruitment-depth"></div>`
        : `<p class="empty" role="status">${t("recruitmentNoManagedClub")}</p>`}
    </section>`;
  if (!club) return;
  const clubId = club.id;
  const depth = main.querySelector<HTMLElement>("#recruitment-depth")!;
  const shape = main.querySelector<HTMLSelectElement>("#recruitment-formation")!;
  const label = (key: FormationSlot) => t(formationSlots[key][0]);
  let depthRequest = 0;

  function renderDepth(rows: Depth[]): void {
    depth.innerHTML = `
      <p class="recruitment-note">${t("recruitmentMethod")}</p>
      <div class="table-frame"><table aria-labelledby="recruitment-depth-title">
        <thead><tr>
          <th scope="col">${t("recruitmentPosition")}</th>
          <th scope="col">${t("recruitmentStarters")}</th>
          <th scope="col">${t("recruitmentBackups")}</th>
          <th scope="col">${t("recruitmentCoverage")}</th>
          <th scope="col"><span class="sr-only">${t("actions")}</span></th>
        </tr></thead>
        <tbody>${rows.map(({ position, slots, starters, backups }) => {
          const gap = starters.length < slots ? "recruitmentGap" : backups.length < slots ? "recruitmentCoverGap" : "recruitmentCovered";
          const names = (group: string[]) => `<span class="recruitment-count">${group.length}/${slots}</span> ${escape(group.join(", "))}`;
          const [, role, side] = formationSlots[position];
          return `<tr>
            <th scope="row">${playerPositionBadge({ roles: [role], sides: side ? [side] : [] }, escape, label(position))}</th>
            <td>${names(starters)}</td><td>${names(backups)}</td>
            <td class="${gap === "recruitmentCovered" ? "" : "recruitment-gap"}">${t(gap)}</td>
            <td><button class="button" type="button" data-recruit-position="${position}"
              aria-label="${t("recruitmentSeeOpportunities")} · ${label(position)}">${t("recruitmentSeeOpportunities")}</button></td>
          </tr>`;
        }).join("")}</tbody>
      </table></div>`;
  }

  async function loadDepth(): Promise<void> {
    const request = ++depthRequest;
    depth.setAttribute("aria-busy", "true");
    depth.innerHTML = `<p class="empty" role="status">${t("loadingList")}</p>`;
    try {
      const rows = await invoke<Depth[]>("recruitment_depth", { club: clubId, formation: view.formation });
      if (depth.isConnected && request === depthRequest) renderDepth(rows);
    } catch (error) {
      if (depth.isConnected && request === depthRequest) {
        depth.innerHTML = `<p class="empty" role="alert">${escape(editorError(error))}</p>`;
      }
    } finally {
      if (request === depthRequest) depth.removeAttribute("aria-busy");
    }
  }

  shape.addEventListener("change", () => {
    view.formation = shape.value === "433" ? "433" : "442";
    void loadDepth();
  });
  depth.addEventListener("click", (event) => {
    const button = (event.target as Element).closest<HTMLButtonElement>("[data-recruit-position]");
    const slot = button?.dataset.recruitPosition as FormationSlot | undefined;
    if (!slot || depth.getAttribute("aria-busy") === "true") return;
    const [, role, side] = formationSlots[slot];
    openOpportunities({ role, side });
  });
  void loadDepth();
}
