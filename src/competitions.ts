import { leagueEffects, type LeagueImpact, projectedRank, rankingOrders } from "./league-ranking";
import { invoke } from "@tauri-apps/api/core";
import { mountDateFields } from "./date-fields";
import { formatDate, parseDate } from "./dates";
import { editorError } from "./editor-errors";
import { fieldHelpLabel } from "./field-help";
import { t } from "./i18n";

type Entry = { id: number; label: string };
type Game = {
  key: string; phase: string; date: string; home: Entry; away: Entry;
  score: [number, number] | null; editable: boolean; pending: boolean;
};
type Standing = {
  id: number; name: string; position: number; played: number; won: number; drawn: number; lost: number;
  goals_for: number; goals_against: number; points: number; deduction: number; pending: boolean;
};
type Movement = {
  upper: number; upper_name: string; lower_name: string; upper_size: number;
  direct: number; playoff: number; restore_only: number | null; pending: boolean;
};
type StateChange = { competition: number; registrations: number[][] };
type QuotaChange = { competition: number; donor: number; recipient: number };
type Allocation = { nation: number; original: number | null; country: string; seeded: number | null; direct: number; qualifying: number; unconfirmed: number };
type Calendar = { extra_promotion: (Entry & { detail: string })[] | null; extra_promotion_pending: boolean; standings_conflict: string | null; start: number; uefa_repair: [Entry & { detail: "direct" | "qualifying" }, boolean] | null; qualification_season: number | null; allocations: Allocation[]; state_entries: [Entry[], Entry[], Entry[]] | null; state_pending: boolean; qualification: QualificationPair[]; ranking: number[]; ranking_pending: boolean; final_standings: boolean; entries: CupEntries | null; movement: Movement | null; total: number; clubs: number; phases: string[]; games: Game[]; group_labels: [string, string] | null; groups: [Entry[], Entry[]] | null; standings: Standing[] };
export type CompetitionsView = {
  kind: "competitions"; search: string; start: number; selected?: Entry;
  phase?: string; future: boolean; offset: number; clubQuery?: string; fixtureKey?: string;
};
export type DateChange = { competition: number; key: string; home: number; away: number; target: string };
type Deduction = { competition: number; club: number; deduction: number };

type CupEntries = { selected: [number, number]; options: [Entry[], Entry[]]; pending: boolean };
type CupChange = { competition: number; selected: [number, number] };

type QualificationPair = { country: string; direct: Entry; preliminary: Entry; pending: boolean };
type QualificationSwap = { competition: number; direct: number; preliminary: number };

function stateEntryForm(id: number, initial: [Entry[], Entry[], Entry[]], pending: boolean,
  escape: (text: string) => string, stage: (change: StateChange) => void): HTMLElement {
  const panel = document.createElement("details");
  panel.className = "competition-groups";
  panel.open = true;
  const groups = initial.slice(0, 2).map(group => [...group]);
  const pool = [...initial[2]];
  const names = ["Mineiro", "Paranaense"];
  const draw = () => {
    const changed = groups.some((group, i) => group.some(team => !initial[i].some(original => original.id === team.id)));
    panel.innerHTML = `<summary>${t("compStateTitle")}${pending ? " · " + t("compPending") : ""}</summary>
      <p class="recruitment-note">${t("compStateGuide")}</p>
      ${initial[2].length ? `<p class="recruitment-gap">${t("compStateVacancies", { count: initial[2].length })}</p>` : ""}
      <div class="state-lists">${groups.map((group, side) => `<section>
        <strong>${names[side]} · ${group.length}/12</strong>
        ${group.map(team => `<div data-registration="${team.id}" tabindex="-1"><span class="${initial[side].some(c => c.id === team.id) ? "" : "pending"}">${escape(team.label)}</span>
          ${pending ? "" : `<button type="button" class="row-link" data-remove="${team.id}" aria-label="${t("compStateRemove")} · ${escape(team.label)}">${t("compStateRemove")}</button>`}</div>`).join("")}
      </section>`).join("")}</div>
      ${pool.length ? `<p role="status">${t("compStatePool")} · ${pool.length}</p>
        ${pool.map(team => `<div class="recruitment-market-actions">${escape(team.label)}
          ${groups.map((group, side) => `<button type="button" class="button" data-add="${team.id}" data-side="${side}" ${group.length >= 12 ? "disabled" : ""}>${t("compStateAdd")} · ${names[side]}</button>`).join("")}</div>`).join("")}` : ""}
      ${pending ? "" : `<button type="button" class="button" data-register ${pool.length || !changed ? "disabled" : ""}>${t("compStage")}</button>`}`;
  };
  panel.addEventListener("click", event => {
    if (pending || !(event.target instanceof HTMLButtonElement)) return;
    const data = event.target.dataset;
    if (data.register !== undefined) {
      stage({ competition: id, registrations: groups.map(group => group.map(team => team.id)) });
      return;
    }
    const remove = data.remove !== undefined;
    const team = Number(data.remove ?? data.add);
    const source = remove ? groups.find(group => group.some(c => c.id === team)) : pool;
    const target = remove ? pool : groups[Number(data.side)];
    if (!source || !target || (!remove && target.length >= 12)) return;
    const index = source.findIndex(c => c.id === team);
    if (index < 0) return;
    target.push(...source.splice(index, 1));
    draw();
    panel.querySelector<HTMLButtonElement>(`[data-add="${team}"]:enabled, [data-remove="${team}"]`)?.focus();
  });
  draw();
  return panel;
}

function quotaForm(id: number, allocations: Allocation[], escape: (text: string) => string): HTMLElement {
  const form = document.createElement("form");
  form.dataset.quota = String(id);
  const options = (donating: boolean) => allocations
    .filter(row => row.seeded !== null && (donating ? row.seeded > 0 : row.seeded < 4))
    .map(row => `<option value="${row.nation}">${escape(row.country)} · ${row.seeded}</option>`).join("");
  form.innerHTML = `<p class="recruitment-note">${t("compQuotaGuide")}</p>
    <div class="recruitment-market-actions">
      <label>${t("compDonor")} <select name="donor" required><option value="">—</option>${options(true)}</select></label>
      <label>${t("compRecipient")} <select name="recipient" required><option value="">—</option>${options(false)}</select></label>
      <button type="submit" class="button" disabled>${t("compStage")}</button>
    </div>
    <p role="status"></p>`;
  const [donor, recipient] = form.querySelectorAll("select");
  form.addEventListener("change", () => {
    for (const option of recipient.options) option.disabled = !!option.value && option.value === donor.value;
    if (recipient.value === donor.value) recipient.value = "";
    const selected = (control: HTMLSelectElement) => allocations.find(row => String(row.nation) === control.value);
    const from = selected(donor);
    const to = selected(recipient);
    form.querySelector("button")!.disabled = !from || !to;
    const change = (row: Allocation, delta: number) => `${row.country} · ${row.seeded} → ${Number(row.seeded) + delta}`;
    form.querySelector("[role=status]")!.textContent = from && to ? [change(from, -1), change(to, 1)].join("   /   ") : "";
  });
  return form;
}

function qualificationForm(id: number, season: number, pairs: QualificationPair[], allocations: Allocation[], escape: (text: string) => string): HTMLElement {
  const panel = document.createElement("details");
  panel.className = "competition-groups";
  const registered = (r: Allocation) => r.direct + r.qualifying + r.unconfirmed;
  const differs = (r: Allocation) => r.seeded !== null && r.seeded !== registered(r);
  const hasSeeds = allocations.some(row => row.seeded !== null);
  const quotaPending = allocations.some(row => row.original !== row.seeded);
  const allocationRow = (row: Allocation) => `<tr>
    <th scope="row">${escape(row.country)}</th>
    ${hasSeeds ? `<td>${row.original !== null && row.original !== row.seeded ? `<span class="pending">${row.original} → ${row.seeded}</span>` : row.seeded ?? "—"}</td>` : ""}
    <td>${registered(row)}</td><td>${row.direct}</td><td>${row.qualifying}</td><td>${row.unconfirmed || "—"}</td>
  </tr>`;
  const totalRow = (rows: Allocation[]) => allocationRow({
    nation: -1, original: null, country: t("compAllocationTotal"),
    seeded: hasSeeds ? rows.reduce((sum, row) => sum + (row.seeded ?? 0), 0) : null,
    direct: rows.reduce((sum, row) => sum + row.direct, 0),
    qualifying: rows.reduce((sum, row) => sum + row.qualifying, 0),
    unconfirmed: rows.reduce((sum, row) => sum + row.unconfirmed, 0),
  });
  const pending = pairs.filter(pair => pair.pending);
  const available = pairs.filter(pair => !pair.pending);
  panel.open = true;
  panel.innerHTML = `<summary>${t("compQualification")}</summary>
    <p class="recruitment-note">${t("compQualificationGuide", { season })}</p>
    ${pending.map(pair => `<p class="pending">${t("compPending")} · ${t("compBye")} · ${escape(pair.preliminary.label)}
      · ${t("compQualifier")} · ${escape(pair.direct.label)}</p>`).join("")}
    ${available.length ? `<form data-qualification="${id}">
      <div class="recruitment-market-actions">
        <label for="comp-pair">${t("compPair")}</label>
        <select id="comp-pair" name="pair" required>
          <option value="">—</option>
          ${available.map(pair => `<option value="${pair.direct.id},${pair.preliminary.id}">${escape(pair.country)} · ${escape(pair.direct.label)} ↔ ${escape(pair.preliminary.label)}</option>`).join("")}
        </select>
        <button class="button" type="submit" disabled>${t("compStage")}</button>
      </div><p role="status"></p>
    </form>` : ""}
    <details class="competition-groups" data-allocations ${quotaPending ? "open" : ""}>
      <summary>${t("compAllocations")} · ${allocations.length}</summary>
      <p class="recruitment-note">${t(season === 2001 ? "compSlotGuide" : "compSlotGuide2002")} ${hasSeeds ? t("compSeedGuide") : ""}</p>
      ${hasSeeds ? `<label><input type="checkbox" data-differences> ${t("compDifferences")} · ${allocations.filter(differs).length}</label>` : ""}
      <div class="table-frame"><table aria-label="${t("compAllocations")}">
        <thead><tr><th scope="col">${t("compCountry")}</th>
        ${hasSeeds ? `<th scope="col">${t("compSeed")}</th>` : ""}
        <th scope="col">${t("compRegistered")}</th><th scope="col">${t("compBye")}</th>
        <th scope="col">${t("compQualifier")}</th><th scope="col">${t("compUnconfirmed")}</th></tr></thead>
        <tbody>${allocations.map(allocationRow).join("")}</tbody>
        <tfoot aria-live="polite">${totalRow(allocations)}</tfoot>
      </table></div>
    </details>`;
  if (hasSeeds) panel.querySelector("[data-allocations] > p")!.after(quotaForm(id, allocations, escape));
  const differences = panel.querySelector<HTMLInputElement>("[data-differences]");
  differences?.addEventListener("change", () => {
    const rows = differences.checked ? allocations.filter(differs) : allocations;
    panel.querySelector("tbody")!.innerHTML = rows.map(allocationRow).join("");
    panel.querySelector("tfoot")!.innerHTML = totalRow(rows);
  });
  const select = panel.querySelector<HTMLSelectElement>("#comp-pair");
  select?.addEventListener("change", () => {
    const pair = available[select.selectedIndex - 1];
    panel.querySelector<HTMLButtonElement>("[data-qualification] button")!.disabled = !pair;
    panel.querySelector("[data-qualification] [role=status]")!.innerHTML = pair ?
      `${t("compBye")} · ${escape(pair.direct.label)} → ${escape(pair.preliminary.label)}<br>
       ${t("compQualifier")} · ${escape(pair.preliminary.label)} → ${escape(pair.direct.label)}` : "";
  });
  return panel;
}

function cupForm(id: number, entries: CupEntries, escape: (text: string) => string): HTMLElement {
  const panel = document.createElement("details");
  panel.className = "competition-groups";
  panel.open = entries.pending;
  panel.innerHTML = `<summary>${t("compFinal")}${entries.pending ? " · " + t("compPending") : ""}</summary>
    <p class="recruitment-note">${t("compFinalGuide")}</p>
    <form class="recruitment-market-actions" data-final="${id}">
      ${entries.options.map((pool, i) => `<label>${t(i ? "compAway" : "compHome")}
        <select name="${i ? "away" : "home"}" required>
          ${pool.map(c => `<option value="${c.id}" ${c.id === entries.selected[i] ? "selected" : ""}>${escape(c.label)}</option>`).join("")}
        </select></label>`).join("")}
      <button class="button" type="submit" disabled>${t("compStage")}</button>
    </form>`;
  const selects = [...panel.querySelectorAll("select")];
  const update = () => {
    selects.forEach((select, i) => {
      for (const option of select.options) option.disabled = option.value === selects[1 - i].value;
    });
    panel.querySelector("button")!.disabled = selects[0].value === selects[1].value ||
      selects.every((select, i) => Number(select.value) === entries.selected[i]);
  };
  panel.addEventListener("change", update);
  update();
  return panel;
}

function rankingForm(id: number, calendar: Calendar, escape: (text: string) => string): HTMLElement {
  const panel = document.createElement("form");
  panel.dataset.ranking = String(id);
  const names = ["", t("compGD"), t("compGF"), t("compWins")];
  const orders = rankingOrders(calendar.ranking);
  panel.innerHTML = `<div class="recruitment-market-actions">
    <label for="comp-ranking">${t("compRanking")}${calendar.ranking_pending ? " · " + t("compPending") : ""}</label>
    <select id="comp-ranking" name="order">${orders.map(order =>
      `<option value="${order.join(",")}">${order.map(k => names[k]).join(" → ")}</option>`).join("")}</select>
    <button class="button" type="submit" disabled>${t("compStage")}</button>
  </div>
  <p class="recruitment-note">${t("compRankingGuide")}</p>
  <p role="status"></p>`;
  const select = panel.querySelector("select")!;
  select.addEventListener("change", () => {
    const order = orders[select.selectedIndex];
    panel.querySelector("button")!.disabled = select.selectedIndex === 0;
    const changes = calendar.standings.flatMap(row => {
      const before = projectedRank(calendar.standings, row, calendar.ranking);
      const after = projectedRank(calendar.standings, row, order);
      return before === after ? [] : [`${escape(row.name)} · ${before} → ${after}`];
    });
    panel.querySelector("[role=status]")!.innerHTML = select.selectedIndex === 0 ? "" :
      changes.length ? changes.join("<br>") : t("compSameOrder");
  });
  return panel;
}

function movementForm(rule: Movement, escape: (text: string) => string): HTMLElement {
  const panel = document.createElement("details");
  panel.className = "competition-groups";
  panel.open = rule.pending;
  const fixed = rule.restore_only;
  panel.innerHTML = `<summary>${t("compMovement")}${rule.pending ? " · " + t("compPending") : ""}</summary>
    <p class="recruitment-note">${fixed == null ? t("compRulesGuide") : t("compSimulationGuide", { count: fixed, range: [fixed + 1, fixed + rule.playoff].join("–") })}</p>
    <form data-movement="${rule.upper}">
      <div class="recruitment-market-actions">
        <label for="comp-direct">${escape(rule.lower_name)} · ${t("compDirect")}</label>
        <select name="direct" id="comp-direct">${[1, 2, 3, 4].map(n =>
          `<option ${n === rule.direct ? "selected" : ""}>${n}</option>`).join("")}</select>
        <button type="submit" class="button" disabled>${t("compStage")}</button>
      </div>
      <p aria-live="polite"></p>
    </form>`;
  const direct = panel.querySelector("select")!;
  const range = (first: number, last: number) => first === last ? String(first) : `${first}–${last}`;
  const preview = () => {
    const n = Number(direct.value);
    const change = (format: (value: number) => string) =>
      n === rule.direct ? format(n) : `${format(rule.direct)} → ${format(n)}`;
    const button = panel.querySelector("button")!;
    button.disabled = n === rule.direct;
    button.textContent = t(rule.restore_only != null && n !== rule.restore_only ? "compSimulate" : "compStage");
    panel.querySelector("[aria-live]")!.innerHTML =
      `${escape(rule.upper_name)} · ${t("compRelegated")} · ${change(v => range(rule.upper_size - v, rule.upper_size))}<br>
       ${escape(rule.lower_name)} · ${t("compDirect")} · ${change(v => range(1, v))}<br>
       ${escape(rule.lower_name)} · ${t("compPlayoff")} · ${change(v => range(v + 1, v + rule.playoff))}`;
  };
  direct.addEventListener("change", preview);
  preview();
  return panel;
}

function pager(start: number, total: number): string {
  if (total <= 20) return "";
  return `<div class="recruitment-market-actions">
    <button type="button" class="button" data-page-start="${Math.max(0, start - 20)}" ${start ? "" : "disabled"}>${t("previous")}</button>
    <span>${start + 1}–${Math.min(start + 20, total)} / ${total}</span>
    <button type="button" class="button" data-page-start="${start + 20}" ${start + 20 >= total ? "disabled" : ""}>${t("next")}</button>
  </div>`;
}

export function renderCompetitions(main: HTMLElement, view: CompetitionsView,
  escape: (text: string) => string, stage: (change: { promoted: number; relegated: number } | QuotaChange | StateChange | DateChange | Deduction | CupChange | QualificationSwap | { competition: number; entrant: number } | { competition: number; order: number[] } | { upper: number; direct: number } | { id: number; other: number }) => void, focus?: string): void {
  main.innerHTML = `<section class="competitions">
    <h1>${t("competitions")}</h1>
    <div id="competition-controls"></div>
    <div id="competition-list"></div>
  </section>`;
  const controls = main.querySelector<HTMLElement>("#competition-controls")!;
  const list = main.querySelector<HTMLElement>("#competition-list")!;
  let request = 0;
  let entries: Entry[] = [];
  let games: Game[] = [];
  let standings: Standing[] = [];
  let ranking: number[] = [];
  const club = (item: Entry) => `<button class="row-link" type="button" data-club="${item.id}">${escape(item.label)}</button>`;
  function header(): void {
    controls.innerHTML = view.selected
      ? `<div class="competition-title">
           <button type="button" class="button" data-catalog>${t("back")}</button><h2>${escape(view.selected.label)}</h2>
         </div>
         <div class="competition-filters">
           <div>${fieldHelpLabel("comp-phase", t("compPhase"), t("compGuide"), escape)}<select id="comp-phase"></select></div>
           <div><label for="comp-club">${t("compClubSearch")}</label>
           <input type="search" id="comp-club" value="${escape(view.clubQuery ?? "")}" autocomplete="off"></div>
           <label class="recruitment-checkbox"><input type="checkbox" id="comp-future" ${view.future ? "checked" : ""}>${t("compFuture")}</label>
         </div>`
      : `<div class="recruitment-market-actions"><label for="comp-search">${t("compSearch")}</label>
           <input id="comp-search" type="search" value="${escape(view.search)}" autocomplete="off"></div>`;
  }

  async function load(target?: string): Promise<void> {
    const current = ++request;
    const selected = view.selected;
    list.innerHTML = `<p class="loading-state" role="status">${t("loadingList")}</p>`;
    try {
      if (!selected) {
        const page = await invoke<{ total: number; items: Entry[] }>("find_competitions", { query: view.search, start: view.start });
        if (!list.isConnected || current !== request) return;
        entries = page.items;
        list.innerHTML = pager(view.start, page.total) + (entries.length
          ? `<div class="table-frame"><table class="competition-catalog"><thead><tr><th>${t("competitions")}</th><th>ID</th></tr></thead>
            <tbody>${entries.map(item => `<tr><td><button class="row-link" type="button" data-competition="${item.id}">${escape(item.label)}</button></td><td>${item.id}</td></tr>`).join("")}</tbody></table></div>`
          : `<p class="empty">${t("noResults")}</p>`);
      } else {
        const calendar = await invoke<Calendar>("competition_calendar", {
          id: selected.id, phase: view.phase ?? null, future: view.future, start: view.offset,
          clubQuery: view.clubQuery ?? "", fixtureKey: view.fixtureKey ?? null,
        });
        if (!list.isConnected || current !== request) return;
        view.fixtureKey = undefined;
        view.offset = calendar.start;
        if (view.offset && view.offset >= calendar.total) {
          view.offset = 0;
          return load(target);
        }
        games = calendar.games;
        standings = calendar.standings;
        ranking = calendar.ranking;
        const select = controls.querySelector<HTMLSelectElement>("#comp-phase")!;
        select.replaceChildren(new Option(t("compAll"), ""), ...calendar.phases.map(phase => new Option(phase, phase)));
        select.value = view.phase ?? "";
        const warning = calendar.standings_conflict ? `<p class="recruitment-gap" role="status">${escape(t("compStandingsConflict", { club: calendar.standings_conflict }))}</p>` : "";
        const title = t(calendar.final_standings ? "compFinalTable" : "compStandings");
        list.innerHTML = `${warning}${standings.length ? `<details class="competition-groups" ${calendar.ranking_pending || standings.some(row => row.pending) || focus && standings.some(row => focus === `[data-club="${row.id}"]`) ? "open" : ""}>
          <summary>${title}</summary>
          <p class="recruitment-note">${t(calendar.final_standings ? "compFinalTableGuide" : "compStandingsGuide")}</p>
          <div class="table-frame"><table aria-label="${title}">
            <thead><tr>${["#", t("compProjection"), t("club"), ...t("compColumns").split("|"), t("compPoints"), t("compDeduction")].map(title => `<th scope="col">${title}</th>`).join("")}</tr></thead>
            <tbody>${standings.map(row => `<tr>
              <td>${row.position}</td><td>${projectedRank(standings, row, ranking)}</td><td>${club({ id: row.id, label: row.name })}</td>
              ${[row.played, row.won, row.drawn, row.lost, row.goals_for, row.goals_against].map(value => `<td>${value}</td>`).join("")}
              <td class="${row.pending ? "pending" : ""}">${row.points}</td>
              <td>${calendar.final_standings ? row.deduction : `<button class="row-link" type="button" data-deduct="${row.id}">${row.deduction} · ${t("compEdit")}</button>`}</td>
            </tr>`).join("")}</tbody></table></div>
        </details>` : ""}${calendar.groups ? `<details class="competition-groups">
          <summary>${t("compSwap")}</summary>
          <p class="recruitment-note">${t(selected.id === 63 ? "compTwoPhaseSwap" : "compSwapGuide")}</p>
          <form class="recruitment-market-actions">
            ${calendar.groups.map((group, index) => `<label>${escape(calendar.group_labels?.[index] ?? String(index + 1))}
              <select name="${index ? "other" : "id"}" required>
                <option value="">—</option>
                ${group.map(club => `<option value="${club.id}">${escape(club.label)}</option>`).join("")}
              </select></label>`).join("")}
            <button class="button" type="submit">${t("compStage")}</button>
          </form>
        </details>` : ""}
          <p class="calendar-count" role="status">${t(calendar.total === 1 ? "compSingle" : "compSummary", { clubs: calendar.clubs, games: calendar.total })}</p>
          ${pager(view.offset, calendar.total)}
          ${games.length ? `<div class="table-frame"><table class="fixture-table" aria-label="${escape(selected.label)}">
            <thead><tr>${[t("compDate"), t("compPhase"), t("compHome"), t("compScore"), t("compAway"), t("actions")].map(text => `<th scope="col">${text}</th>`).join("")}</tr></thead>
            <tbody>${games.map(game => `<tr>
              <td class="${game.pending ? "pending" : ""}">${formatDate(game.date)}${game.pending ? " · " + t("compPending") : ""}</td>
              <td>${escape(game.phase)}</td><td>${club(game.home)}</td><td>${game.score ? `<strong class="fixture-score">${game.score.join("–")}</strong>` : "—"}</td><td>${club(game.away)}</td>
              <td>${game.editable ? `<button class="button" type="button" data-reschedule="${game.key}">${t("compMove")}</button>` : "—"}</td>
            </tr>`).join("")}</tbody></table></div>` : `<p class="empty">${t("compEmpty")}</p>`}`;
        if (ranking.length && !calendar.final_standings) list.querySelector("summary")!.after(rankingForm(selected.id, calendar, escape));
        if (calendar.uefa_repair) {
          const [entrant, pending] = calendar.uefa_repair;
          const panel = document.createElement("details");
          panel.className = "competition-groups";
          panel.open = true;
          panel.innerHTML = `<summary>${t(entrant.detail === "qualifying" ? "compQualifier" : "compBye")} · ${calendar.qualification_season} · ${escape(entrant.label)}</summary>
            <p class="recruitment-note">${t("compMissingBye")}</p>
            ${pending ? `<p class="pending">${t("compPending")}</p>` :
              `<button class="button" type="button">${t("compRestoreBye")}</button>`}`;
          panel.querySelector("button")?.addEventListener("click", () => {
            stage({ competition: selected.id, entrant: entrant.id });
          });
          if (calendar.phases.length) list.prepend(panel);
          else list.replaceChildren(panel);
        }
        if (calendar.allocations.length && calendar.qualification_season) {
          const form = qualificationForm(selected.id, calendar.qualification_season, calendar.qualification, calendar.allocations, escape);
          if (calendar.phases.length) list.prepend(form);
          else list.replaceChildren(form);
        }
        if (calendar.state_entries) list.prepend(stateEntryForm(selected.id, calendar.state_entries, calendar.state_pending, escape, stage));
        if (calendar.entries) list.prepend(cupForm(selected.id, calendar.entries, escape));
        if (calendar.extra_promotion) {
          const [up, down, winner] = calendar.extra_promotion;
          const panel = document.createElement("details");
          panel.className = "competition-groups";
          panel.open = true;
          panel.innerHTML = `<summary>${t("compExtraPlace")}${calendar.extra_promotion_pending ? " · " + t("compPending") : ""}</summary>
            <p class="recruitment-note">${escape(t(selected.id === 7 && down.detail === "20" ? "compExtraRepair" : "compExtraGuide", { club: up.label, winner: winner.label }))}</p>
            <form data-extra-promotion="${up.id}" data-relegated="${down.id}">
              <p>${t("compUp")} · ${escape(up.label)} (${escape(up.detail)}) ↑<br>${t("compRelegated")} · ${escape(down.label)} (${escape(down.detail)}) ↓</p>
              <button type="submit" class="button" ${calendar.extra_promotion_pending ? "disabled" : ""}>${t("compStage")}</button>
            </form>`;
          list.prepend(panel);
        }
        if (calendar.movement) list.prepend(movementForm(calendar.movement, escape));
      }
      if (target) list.querySelector<HTMLElement>(target)?.focus();
    } catch (error) {
      if (current === request && list.isConnected) list.innerHTML = `<p role="alert">${escape(editorError(error))}</p>`;
    }
  }

  controls.addEventListener("input", event => {
    const input = event.target as HTMLInputElement;
    if (input.id === "comp-club") {
      view.clubQuery = input.value;
      view.offset = 0;
      view.fixtureKey = undefined;
      void load();
      return;
    }
    if (input.id !== "comp-search") return;
    view.search = input.value;
    view.start = 0;
    void load();
  });
  list.addEventListener("submit", event => {
    event.preventDefault();
    if (!(event.target instanceof HTMLFormElement)) return;
    const form = new FormData(event.target);
    if (event.target.dataset.quota) {
      stage({ competition: Number(event.target.dataset.quota), donor: Number(form.get("donor")), recipient: Number(form.get("recipient")) });
      return;
    }
    if (event.target.dataset.qualification) {
      const [direct, preliminary] = String(form.get("pair")).split(",").map(Number);
      stage({ competition: Number(event.target.dataset.qualification), direct, preliminary });
      return;
    }
    if (event.target.dataset.ranking) {
      stage({ competition: Number(event.target.dataset.ranking), order: String(form.get("order")).split(",").map(Number) });
      return;
    }
    if (event.target.dataset.final) {
      stage({ competition: Number(event.target.dataset.final), selected: [Number(form.get("home")), Number(form.get("away"))] });
      return;
    }
    if (event.target.dataset.extraPromotion) {
      stage({ promoted: Number(event.target.dataset.extraPromotion), relegated: Number(event.target.dataset.relegated) });
      return;
    }
    if (event.target.dataset.movement) {
      stage({ upper: Number(event.target.dataset.movement), direct: Number(form.get("direct")) });
      return;
    }
    stage({ id: Number(form.get("id")), other: Number(form.get("other")) });
  });
  controls.addEventListener("change", event => {
    const input = event.target as HTMLInputElement;
    if (input.id === "comp-phase") view.phase = input.value || undefined;
    else if (input.id === "comp-future") view.future = input.checked;
    else return;
    view.offset = 0;
    void load();
  });
  controls.addEventListener("click", event => {
    if (!(event.target as Element).closest("[data-catalog]")) return;
    const id = view.selected?.id;
    view.selected = undefined;
    header();
    void load(`[data-competition="${id}"]`);
  });
  list.addEventListener("click", event => {
    const button = (event.target as Element).closest<HTMLButtonElement>("button");
    if (!button) return;
    if (button.dataset.pageStart !== undefined) {
      if (view.selected) view.offset = Number(button.dataset.pageStart);
      else view.start = Number(button.dataset.pageStart);
      void load(view.selected ? "[data-club]" : "[data-competition]");
    } else if (button.dataset.competition !== undefined) {
      view.selected = entries.find(item => item.id === Number(button.dataset.competition));
      view.phase = undefined;
      view.clubQuery = undefined;
      view.fixtureKey = undefined;
      view.future = false;
      view.offset = 0;
      header();
      controls.querySelector<HTMLSelectElement>("select")?.focus();
      void load();
    } else if (button.dataset.deduct !== undefined && view.selected) {
      const row = standings.find(item => item.id === Number(button.dataset.deduct));
      if (row) deductionDialog(view.selected.id, standings, row, ranking, escape, stage);
    } else if (button.dataset.reschedule && view.selected) {
      const game = games.find(item => item.key === button.dataset.reschedule);
      if (game?.editable) dateDialog(view.selected.id, game, escape, stage);
    }
  });
  header();
  void load(focus);
}

function deductionDialog(competition: number, standings: Standing[], row: Standing, ranking: number[],
  escape: (text: string) => string, stage: (change: Deduction) => void): void {
  const dialog = document.createElement("dialog");
  dialog.setAttribute("aria-labelledby", "deduction-title");
  dialog.innerHTML = `<form method="dialog">
    <h2 id="deduction-title">${escape(row.name)}</h2>
    <label for="points-deducted">${t("compDeduction")}</label>
    <input id="points-deducted" type="number" min="0" max="32767" required value="${row.deduction}">
    <p role="status"></p><p class="recruitment-note">${t("compEstimate")}</p>
    <div class="actions">
      <button type="button" class="button" data-dismiss>${t("cancel")}</button>
      <button type="submit" class="button primary" disabled>${t("compStage")}</button>
    </div></form>`;
  document.body.append(dialog);
  const input = dialog.querySelector<HTMLInputElement>("input")!;
  const submit = dialog.querySelector<HTMLButtonElement>('[type="submit"]')!;
  const preview = () => {
    const points = row.points + row.deduction - input.valueAsNumber;
    const rank = projectedRank(standings, { ...row, points }, ranking);
    submit.disabled = !input.validity.valid || input.valueAsNumber === row.deduction;
    dialog.querySelector('[role="status"]')!.textContent = input.validity.valid
      ? t("compPreview", { before: row.points, after: points, rank }) : "";
  };
  input.addEventListener("input", preview);
  preview();
  dialog.querySelector("[data-dismiss]")!.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => dialog.remove(), { once: true });
  dialog.querySelector("form")!.addEventListener("submit", event => {
    event.preventDefault();
    if (submit.disabled) return;
    dialog.close();
    stage({ competition, club: row.id, deduction: input.valueAsNumber });
  });
  dialog.showModal();
  input.select();
}

function dateDialog(competition: number, game: Game, escape: (text: string) => string, stage: (change: DateChange) => void): void {
  const dialog = document.createElement("dialog");
  dialog.setAttribute("aria-labelledby", "fixture-title");
  dialog.innerHTML = `<form method="dialog"><h2 id="fixture-title">${t("compMove")}</h2>
    <p>${escape(game.home.label)} × ${escape(game.away.label)} · ${formatDate(game.date)}</p>
    <label for="fixture-target">${t("compNewDate")}</label>
    <input data-date-input id="fixture-target" type="text" required inputmode="numeric" maxlength="10" value="${formatDate(game.date)}">
    <p class="recruitment-note">${t("compMoveGuide")}</p>
    <div class="actions"><button type="button" class="button" data-dismiss>${t("cancel")}</button>
    <button type="submit" class="button primary">${t("compStage")}</button></div></form>`;
  document.body.append(dialog);
  mountDateFields(dialog);
  const input = dialog.querySelector<HTMLInputElement>("#fixture-target")!;
  dialog.querySelector("[data-dismiss]")!.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => dialog.remove(), { once: true });
  input.addEventListener("input", () => input.setCustomValidity(""));
  dialog.querySelector("form")!.addEventListener("submit", event => {
    event.preventDefault();
    const target = parseDate(input.value);
    if (!target || target === game.date) {
      input.setCustomValidity(t("compNewDate"));
      input.reportValidity();
      return;
    }
    dialog.close();
    stage({ competition, key: game.key, home: game.home.id, away: game.away.id, target });
  });
  dialog.showModal();
  input.select();
}

export async function showLeagueImpacts(escape: (value: string) => string): Promise<void> {
  const dialog = document.createElement("dialog");
  dialog.className = "league-impacts";
  dialog.setAttribute("aria-labelledby", "impact-title");
  dialog.innerHTML = `<form method="dialog">
    <div class="review-title"><h2 id="impact-title">${t("compImpacts")}</h2>
      <button class="button" type="submit">${t("close")}</button></div>
    <div class="impact-body" tabindex="0">
      <p class="recruitment-note">${t("compImpactGuide")}</p>
      <label><input type="checkbox" data-impact-changes checked> ${t("compChangedClubs")}</label>
      <div data-effects><p class="loading-state" role="status">${t("loadingList")}</p></div>
    </div></form>`;
  dialog.addEventListener("close", () => dialog.remove(), { once: true });
  document.body.append(dialog);
  dialog.showModal();
  const content = dialog.querySelector<HTMLElement>("[data-effects]")!;
  const changedOnly = dialog.querySelector<HTMLInputElement>("[data-impact-changes]")!;
  try {
    const data = await invoke<LeagueImpact[]>("league_impacts");
    if (!dialog.open) return;
    const tables = data.map(league => ({ name: league.name, rows: leagueEffects(league) }));
    const zones = { promotion: t("compUp"), playoff: t("compPlayoff"), relegation: t("compRelegated"), other: "—" };
    const render = () => {
      content.innerHTML = tables.map(({ name, rows }) => {
        const visible = changedOnly.checked ? rows.filter(row => row.changed) : rows;
        const title = `<h3>${escape(name)} · ${visible.length}/${rows.length}</h3>`;
        const cells = (value: typeof rows[number]["before"]) =>
          `<td>${value.points}</td><td>${value.rank}</td><td>${value.zones.map(key =>
            key === "other" && value.zones.length > 1 ? t("compOutside") : zones[key]).join(" / ")}</td>`;
        if (!visible.length) return title + `<p class="muted">${t("compNoEffects")}</p>`;
        const headings = [t("compPoints"), t("compRank"), t("compZone")].map(text => `<th scope="col">${text}</th>`).join("");
        return title + `<div class="table-frame"><table aria-label="${escape(name)}">
          <thead><tr><th rowspan="2" scope="col">${t("club")}</th>
            <th colspan="3" scope="colgroup">${t("savedValue")}</th>
            <th colspan="3" scope="colgroup">${t("compProjection")}</th></tr>
            <tr>${headings}${headings}</tr></thead>
          <tbody>${visible.map(row => `<tr><th scope="row">${escape(row.name)}</th>
            ${cells(row.before)}${cells(row.after)}</tr>`).join("")}</tbody>
        </table></div>`;
      }).join("");
    };
    changedOnly.addEventListener("change", render);
    render();
  } catch (error) {
    content.innerHTML = `<p role="alert">${escape(editorError(error))}</p>`;
  }
}
