import { seasonOptions, retirementText, type Retirement } from "./retirement";
import { formatDate } from "./dates";
import { locale, t } from "./i18n";
import { moneyMarkup } from "./money-display";
import { clauseKeys, copy, displayMoney, resolveCopy } from "./profile-copy";
import type { FormationSlot } from "./recruitment";

type Player = { id: number; name: string; ca: number | null };
type Development = Player & {
  retirement: Retirement;
  age: number | null; pa?: number; position: FormationSlot | null; starter: boolean;
  underused: boolean; prospect: boolean; successor: [number, string] | null;
};
type Contract = Player & {
  wage: number | null; expiry: string | null; expiring: boolean; release_fee: number | null;
  clause_flags: number[]; contract_kind: "fixed" | "trial" | "rolling" | "parent" | "borrowed" | null;
  linked_team: string | null; loan_end: string | null; lent_out: boolean; surplus: boolean;
};
type Advice = Player & {
  position: FormationSlot | null; wage: number | null; expiry: string | null; underused: boolean; surplus: boolean;
};
type Need = {
  internal: (Player & { linked_team: string | null; loan_end: string | null }) | null;
  position: FormationSlot; reason: "starter" | "backup" | "successor";
  minimum_ca: number | null; maximum_age: number | null;
};
export type Plan = { total: number; start: number } & (
  | { section: "development"; ages: number[]; retirements: [number, number]; players: Development[] }
  | { section: "contracts"; payroll: number; top_three: number; missing_wages: number;
      savings: number | null; missing_expiries: number; expiring: number | null; players: Contract[] }
  | { section: "advice"; needs: Need[]; players: Advice[] }
);

export const planSections = {
  depth: "planDepth",
  development: "planDevelopment",
  contracts: "planContracts",
  advice: "planAdvice",
} as const;

export function planMarkup(plan: Plan, reveal: boolean, label: (key: FormationSlot) => string,
  escape: (value: string) => string): string {
  const money = (amount: number | null) => amount === null ? "—" : moneyMarkup(displayMoney(amount));
  const link = (id: number, name: string) =>
    `<button class="row-link" type="button" data-recruit-player="${id}">${escape(name)}</button>`;
  const metrics = (pairs: [string, string | number][]) => `<dl class="depth-metrics">
    ${pairs.map(([key, value]) => `<div><dt>${key}</dt><dd>${value}</dd></div>`).join("")}</dl>`;
  const end = plan.start + plan.players.length;
  const pager = plan.total === plan.players.length ? "" : `<div class="recruitment-market-actions">
    <button class="button" type="button" data-plan-page="${Math.max(0, plan.start - 15)}" ${plan.start ? "" : "disabled"}>${t("previous")}</button>
    <span aria-live="polite">${plan.start + 1}–${end} / ${plan.total}</span>
    <button class="button" type="button" data-plan-page="${end}" ${end < plan.total ? "" : "disabled"}>${t("next")}</button>
  </div>`;
  const table = (headers: string[], rows: string[][]) => rows.length ? `${pager}
    <div class="table-frame"><table aria-label="${t(planSections[plan.section])}">
      <thead><tr>${headers.map(title => `<th scope="col">${title}</th>`).join("")}</tr></thead>
      <tbody>${rows.map(([name, ...cells]) => `<tr><th scope="row">${name}</th>${cells.map(value => `<td>${value}</td>`).join("")}</tr>`).join("")}</tbody>
    </table></div>` : `<p class="empty">${t("planEmpty")}</p>`;

  if (plan.section === "development") {
    const bands = ["≤ 21", "22–26", "27–31", "32+", t("planUnknownAge")];
    const totals: [string, number][] = bands.map((band, index) => [band, plan.ages[index]]);
    totals.push([t("retirementAnnounced"), plan.retirements[0]], [t("retirementForecast"), plan.retirements[1]]);
    const action = plan.retirements.some(Boolean) ? `<div class="retirement-controls">
      <select id="retirement-years" aria-label="${t("retirementBatch")}">${seasonOptions()}</select>
      <button class="button" id="postpone-retirements" type="button">${t("retirementBatch")}</button>
      <small class="muted">${t("retirementScope")} ${t("retirementWarning")}</small>
    </div>` : "";
    return metrics(totals) + `<button class="button" type="button" id="clear-concerns">${t("clearConcerns")}</button>` + action +
      `<p class="recruitment-note">${t("planDevelopmentGuide")} ${t("retirementGuide")}</p>` +
      table([t("player"), t("recruitmentAge"), "CA", ...(reveal ? ["PA", "PA − CA"] : []),
        t("recruitmentPosition"), t("planAssessment"), t("planSuccessor")], plan.players.map(p => {
        const tags = [p.retirement[0] !== "none" && retirementText(p.retirement),
          p.underused && t("planUnderused"), p.prospect && t("planProspect"),
          p.age !== null && p.age >= 32 && t("planVeteran")].filter(Boolean);
        return [link(p.id, p.name), String(p.age ?? "—"), String(p.ca ?? "—"),
          ...(reveal ? [String(p.pa ?? "—"), p.pa !== undefined && p.ca !== null ? String(p.pa - p.ca) : "—"] : []),
          p.position ? `${label(p.position)} · ${t(p.starter ? "planStarter" : "planBackup")}` : "—",
          tags.join(" · ") || "—", p.successor ? link(...p.successor) :
            p.starter && p.position && p.age !== null && p.age >= 32
              ? `<button type="button" class="row-link" data-recruit-position="${p.position}" data-need="successor" data-max-age="21">${t("recruitmentSeeOpportunities")}</button>` : "—"];
      }));
  }

  if (plan.section === "contracts") {
    const clauses = (player: Contract) => {
      const labels = clauseKeys.flatMap((key, index) => {
        const flag = player.clause_flags[index];
        if (!flag) return [];
        const triggered = flag > 1 ? ` · <strong class="recruitment-gap">${t("playerClauseTriggered")}</strong>` : "";
        return [escape(resolveCopy(copy(key))) + triggered];
      });
      return labels.length ? [money(player.release_fee), ...labels].join("<br>") : "—";
    };
    const expiry = (player: Contract) => {
      const date = formatDate(player.expiry) || "—";
      if (player.contract_kind === "trial") return resolveCopy(copy("trial")) + " · " + date;
      if (player.contract_kind === "rolling") return resolveCopy(copy("rolling"));
      if (player.contract_kind === "parent") return t("planParent");
      if (player.contract_kind === "borrowed") return t("planBorrowed");
      return player.expiring ? `<strong class="recruitment-gap">${date}</strong>` : date;
    };
    const share = plan.payroll > 0
      ? new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 1 }).format(plan.top_three / plan.payroll) : "—";
    const unknown = plan.missing_wages === plan.total;
    return metrics([[t("planWeekly"), unknown ? "—" : money(plan.payroll)], [t("planTopThree"), share],
      [t("planExpiring"), plan.expiring ?? "—"], [t("planSavings"), unknown ? "—" : money(plan.savings)]]) +
      `${plan.missing_wages ? `<p class="recruitment-gap">${t("planMissing", { count: plan.missing_wages })}</p>` : ""}
      ${plan.missing_expiries ? `<p class="recruitment-gap">${t("planMissingDates", { count: plan.missing_expiries })}</p>` : ""}
      <p class="recruitment-note">${t("planContractGuide")} ${t("planSurplusGuide")}</p>` +
      table([t("player"), "CA", t("planCost"), t("planCostCA"), t("planExpiry"), t("planFee"), t("planLoan")],
        plan.players.map(p => [link(p.id, p.name) + (p.linked_team ? `<small>${t(p.contract_kind === "parent" ? "planPaidBy" : "planPlaysFor")} · ${escape(p.linked_team)}</small>` : "") + (p.surplus ? `<small class="recruitment-gap">${t("planSurplus")}</small>` : ""),
          String(p.ca ?? "—"), money(p.wage), p.ca && p.wage !== null ? money(Math.round(p.wage / p.ca)) : "—",
          expiry(p), clauses(p), p.loan_end ? `${t(p.lent_out ? "planReturns" : "planLeaves")} · ${formatDate(p.loan_end)}` : "—"]));
  }

  const searches = plan.needs.map(need => {
    const player = need.internal;
    const internal = player ? `<small>${t("planInternal")} · ${link(player.id, player.name)} · CA ${player.ca} ·
      ${player.loan_end ? t("planReturns") + " " + formatDate(player.loan_end) : escape(player.linked_team ?? "")}</small>` : "";
    const reason = need.reason === "starter" ? "recruitmentGap" : need.reason === "backup" ? "recruitmentCoverGap" : "planNoSuccessor";
    return `<p class="depth-alert ${need.reason === "starter" ? "starters" : ""}"><strong>${t(reason)}</strong>
      <button type="button" class="row-link" data-recruit-position="${need.position}" data-need="${need.reason}"
        data-min-ca="${need.minimum_ca ?? ""}" data-max-age="${need.maximum_age ?? ""}">${label(need.position)} · ${t("recruitmentSeeOpportunities")}</button>
      ${need.minimum_ca ? ` · ${t("planMinCA")} ${need.minimum_ca}` : ""}
      ${need.maximum_age ? ` · ${t("planMaxAge")} ${need.maximum_age}` : ""}${internal}</p>`;
  }).join("");
  return searches + `<p class="recruitment-note">${searches ? t("planNeedsGuide") : ""} ${plan.needs.some(need => need.internal) ? t("planInternalGuide") : ""} ${t("planAdviceGuide")} ${t("planSurplusGuide")}</p>` +
    table([t("player"), t("planAdvice"), t("planReason")], plan.players.map(p => {
      const renewal = p.expiry && !p.surplus;
      return [link(p.id, p.name), t(renewal ? "planRenew" : p.underused ? "planPromote" : "planSell"),
        [p.expiry && `${t("planExpiry")} · ${formatDate(p.expiry)}`,
          p.underused && p.position && `${t("planUnderused")} · ${label(p.position)} · CA ${p.ca ?? "—"}`,
          p.surplus && `${t("planSurplus")} · CA ${p.ca ?? "—"} · ${t("planCost")} ${money(p.wage)}`].filter(Boolean).join("<br>")];
    }));
}
