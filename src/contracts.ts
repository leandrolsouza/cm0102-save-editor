import { clauseKeys, copy, dateInputAttributes, displayDate, displayMoney, moneyInputLabel } from "./profile-copy";
import { formatDate, parseDate, readDate } from "./dates";
import { fieldHelp, fieldHelpLabel } from "./field-help";
import { savedReference } from "./field-state";
import { maxWeeklyWage, moneyMarkup, resetMoneyInput, setMoneyInputPounds } from "./money-display";
type Terms = {
  wage: number;
  bonuses: [number, number, number];
  clauses: [boolean, boolean, boolean, boolean];
  release_fee: number;
  starts_on: string | null;
  ends_on: string | null;
  part_time: boolean;
  rolling: boolean;
  trial: boolean;
};

export type Contract = { original: Terms; pending: Terms | null; dates_editable: boolean; duration_editable: boolean };
type LoanPermissions = { allow_cup_matches: boolean; allow_parent_matches: boolean };
export type Loan = LoanPermissions & {
  club: string;
  starts_on: string;
  ends_on: string;
  pending_end: string | null;
  editable: boolean;
  early_return_on: string | null;
  return_scheduled: boolean;
  pending_return: boolean;
  wage_share: number | null;
  wage_share_editable: boolean;
  pending_wage_share: number | null;
  pending_allow_cup_matches: boolean | null;
  pending_allow_parent_matches: boolean | null;
};
export type NewLoan = LoanPermissions & { club: string; club_id: number; end: string; wage_share: number };
export type Release = { queued: boolean; pending_compensation: number | null };
type TransferConditions = { installments: number; sellOnPercent: number; leagueBonus: number; leagueGames: number; internationalBonus: number; internationalGames: number };
type ExchangePlayer = { player_id: number; name: string; wage: number | null; contract_end: string | null };
type TransferKind = "transfer" | "freeAgent" | "preContract";
export type FutureTransfer = { kind: TransferKind; club_id: number; club: string; date: string; fee: number; conditions: TransferConditions; exchanges: ExchangePlayer[]; wage: number | null; contract_end: string | null };
export type ScheduledTransfer = { can_edit: boolean; can_cancel: boolean; cancelled: boolean; pending: FutureTransfer | null };
type TransferReference = { askingPrice: number | null; weeklyWage: number | null };

const bonuses = [copy("goalBonus"), copy("assistBonus"), copy("cleanSheetBonus")];
const clauses = clauseKeys.map(key => copy(key));
const money = (value: number, bonus = false) => bonus && value === -1 ? copy("noBonus") : displayMoney(value);
const transferMoneyFields = new Set(["fee", "wage", "league-bonus", "international-bonus", "exchange-wage"]);
const maxMoneyI32 = 2_147_483_647;
const dateLabel = displayDate;
const agreementLabels = { transfer: copy("agreedTransfer"), freeAgent: copy("agreedSigning"), preContract: copy("agreedPreContract") };
const arrivalLabels = { transfer: copy("transferDate"), freeAgent: copy("freeAgentArrival"), preContract: copy("preContractArrival") };
const typeLabel = (partTime: boolean) => partTime ? copy("partTime") : copy("fullTime");
const durationLabel = (rolling: boolean) => rolling ? copy("rolling") : copy("fixedTerm");
const loanPermissionLabel = (allowed: boolean) => allowed ? copy("allowedOnLoan") : copy("restrictedOnLoan");

export function showContract(contract: Contract | null, editable: boolean, clubLabel: string): string {
  if (!contract) return "";
  const { original, pending, dates_editable: datesEditable } = contract;
  const terms = pending ?? original;
  if (original.trial) {
    const canEdit = editable && datesEditable;
    return `<details class="attribute-group contract-editor" open>
      <summary>${copy("trial")}${clubLabel ? ` · ${clubLabel}` : ""}${pending ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
      <div class="field-grid contract-grid">
        <div><strong>${copy("trialStart")}</strong><div>${dateLabel(terms.starts_on)}</div></div>
        <div class="ability-field">
          <label for="trial-end">${copy("trialEnd")}</label>
          <div class="field-body">
            <input id="trial-end" ${dateInputAttributes(terms.ends_on)} ${canEdit ? 'name="trial-end" required' : "readonly"}
              aria-describedby="trial-end-saved">
            ${savedReference("trial-end", dateLabel(original.ends_on), terms.ends_on !== original.ends_on)}
          </div>
        </div>
      </div>
    </details>`;
  }
  const durationEditable = editable && contract.duration_editable;
  const numberField = (key: string, label: string, value: number, previous: number, bonus = false, readOnly = false) => {
    const id = `contract-${key}`;
    return `<div class="ability-field">
      <label for="${id}">${moneyInputLabel(label)}</label>
      <div class="field-body">
        <input id="${id}" name="${id}" type="number" step="1" value="${bonus && value === -1 ? "" : value}" data-money-input
          min="${bonus ? -1 : 0}" max="${key === "wage" ? maxWeeklyWage : maxMoneyI32}"
          ${editable && !readOnly ? "" : "readonly"} ${bonus ? "" : "required"} aria-describedby="${id}-saved">
        ${savedReference(id, money(previous, bonus), value !== previous, bonus && previous === -1)}
      </div>
    </div>`;
  };
  return `<details class="attribute-group contract-editor" open>
    <summary>${copy("contract")}${clubLabel ? ` · ${clubLabel}` : ""}${pending ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
    <div class="field-grid contract-grid">
      <div class="ability-field">
        <label for="contract-type">${copy("workingHours")}</label>
        <div class="field-body">
          <select id="contract-type" name="contract-type" ${editable ? "" : "disabled"} aria-describedby="contract-type-saved">
            <option value="full" ${terms.part_time ? "" : "selected"}>${copy("fullTime")}</option>
            <option value="part" ${terms.part_time ? "selected" : ""}>${copy("partTime")}</option>
          </select>
          ${savedReference("contract-type", typeLabel(original.part_time), terms.part_time !== original.part_time)}
        </div>
      </div>
      <div class="ability-field">
        <label for="contract-duration">${copy("term")}</label>
        <div class="field-body">
          <select id="contract-duration" ${durationEditable ? 'name="contract-duration"' : "disabled"} aria-describedby="contract-duration-saved">
            <option value="fixed" ${!terms.rolling ? "selected" : ""}>${copy("fixedTerm")}</option>
            <option value="rolling" ${terms.rolling ? "selected" : ""}>${copy("rolling")}</option>
          </select>
          ${durationEditable ? "" : `<input type="hidden" name="contract-duration" value="${terms.rolling ? "rolling" : "fixed"}">`}
          ${savedReference("contract-duration", durationLabel(original.rolling), terms.rolling !== original.rolling)}
        </div>
      </div>
      ${numberField("wage", copy("weeklyWage"), terms.wage, original.wage)}
      ${(["starts_on", "ends_on"] as const).map((key) => {
        const id = `contract-${key}`;
        return `<div class="ability-field">
          <label for="${id}">${key === "starts_on" ? copy("contractStart") : copy("referenceEndDate")}</label>
          <div class="field-body">
            <input id="${id}" name="${id}" ${dateInputAttributes(terms[key])} ${editable && datesEditable ? "required" : "readonly"} aria-describedby="${id}-saved">
            ${savedReference(id, dateLabel(original[key]), terms[key] !== original[key])}
          </div>
        </div>`;
      }).join("")}
    </div>
    <div class="contract-extras">
      <fieldset class="contract-fieldset">
        <legend>${copy("bonuses")}</legend>
        <div class="field-grid contract-grid contract-bonuses">${bonuses.map((label, index) => numberField(`bonus-${index}`, `${label} (£)`, terms.bonuses[index], original.bonuses[index], true)).join("")}</div>
        ${editable ? '<p class="muted">' + copy("leaveABonusBlankToRemoveIt") + '</p>' : ""}
      </fieldset>
      <fieldset class="contract-fieldset">
        <legend>${copy("clauses")}</legend>
        <div class="field-grid contract-grid contract-clauses">
          ${clauses.map((label, index) => `<label class="contract-check">
            <input id="contract-clause-${index}" name="contract-clause-${index}" type="checkbox" data-clause ${terms.clauses[index] ? "checked" : ""} ${editable ? "" : "disabled"}>
            <span>${label}${terms.clauses[index] !== original.clauses[index] ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</span>
          </label>`).join("")}
        </div>
        ${numberField("release_fee", copy("releaseFee"), terms.release_fee, original.release_fee, false, !terms.clauses.some(Boolean))}
      </fieldset>
    </div>
    <input type="hidden" name="contract-original-fee" value="${original.release_fee}">
  </details>`;
}

export function showLoan(loan: Loan | null, editable: boolean, club: string, parent: string, escape: (text: string) => string): string {
  if (!loan) return "";
  const canEdit = editable && loan.editable;
  const showEndHelp = canEdit && !loan.return_scheduled;
  const pending = [loan.pending_end, loan.pending_wage_share, loan.pending_allow_cup_matches, loan.pending_allow_parent_matches]
    .some((value) => value !== null);
  const permission = (id: string, label: string, original: boolean, draft: boolean | null) => {
    if (!canEdit) return `<div>${label}<div>${loanPermissionLabel(original)}</div></div>`;
    const allowed = draft ?? original;
    return `<div class="ability-field">
      <label for="${id}">${label}</label>
      <div class="field-body">
        <select id="${id}" name="${id}" aria-describedby="${id}-saved">
          <option value="true"${allowed ? " selected" : ""}>${loanPermissionLabel(true)}</option>
          <option value="false"${allowed ? "" : " selected"}>${loanPermissionLabel(false)}</option>
        </select>
        ${savedReference(id, loanPermissionLabel(original), draft !== null)}
      </div>
    </div>`;
  };
  return `<details class="attribute-group contract-editor">
    <summary>${copy("loan")} · ${club}${pending ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
    ${parent ? `<p>${copy("loanParentClub", parent)}</p>` : ""}
    <div class="field-grid contract-grid">
      <div>${copy("loanStart")} <div>${dateLabel(loan.starts_on)}</div></div>
      <div class="ability-field">
        ${showEndHelp ? fieldHelpLabel("loan-end", copy("loanEnd"), copy("cmProcessesTheReturnToTheParent"), escape)
          : `<label for="loan-end">${copy("loanEnd")}</label>`}
        <div class="field-body">
          <input id="loan-end" ${canEdit ? 'name="loan-end" required' : "readonly"} ${loan.pending_return ? "disabled" : ""} ${dateInputAttributes(loan.pending_end ?? loan.ends_on)}
            data-manual-end="${formatDate(loan.pending_return ? loan.ends_on : loan.pending_end ?? loan.ends_on)}" aria-describedby="loan-end-saved${showEndHelp ? ' loan-end-note' : ''}">
          ${savedReference("loan-end", dateLabel(loan.ends_on), loan.pending_end !== null)}
        </div>
      </div>
      ${loan.wage_share === null ? "" : canEdit && loan.wage_share_editable ? `<div class="ability-field">
        <label for="loan-wage">${moneyInputLabel(copy("receivingClubSWeeklyContribution2"))}</label>
        <div class="field-body">
          <input id="loan-wage" name="loan-wage" type="number" step="1" min="0" max="${maxMoneyI32}"
            data-money-input required
            value="${loan.pending_wage_share ?? loan.wage_share}" aria-describedby="loan-wage-saved">
          ${savedReference("loan-wage", money(loan.wage_share), loan.pending_wage_share !== null)}
        </div>
      </div>` : `<div>${copy("receivingClubSWeeklyContribution")} <div>${moneyMarkup(money(loan.wage_share))}</div></div>`}
      ${permission("loan-cup", copy("cupMatches"), loan.allow_cup_matches, loan.pending_allow_cup_matches)}
      ${permission("loan-parent", copy("matchesAgainstTheParentClub"), loan.allow_parent_matches, loan.pending_allow_parent_matches)}
    </div>
    ${canEdit && loan.early_return_on ? `<label><input id="loan-recall" name="loan-recall" type="checkbox"
      data-return-on="${loan.early_return_on}" ${loan.pending_return ? "checked" : ""}> ${copy("requestReturnOnTheNextCareerDay")}</label>` : ""}
    ${loan.return_scheduled ? '<p>' + copy("anEarlyRecallIsAlreadyScheduledIn") + '</p>' : ""}
  </details>`;
}

export function wireContract(form: HTMLFormElement): void {
  const recall = form.querySelector<HTMLInputElement>("#loan-recall");
  const end = form.querySelector<HTMLInputElement>("#loan-end");
  if (recall && end) {
    let manual = end.dataset.manualEnd ?? end.value;
    recall.addEventListener("change", () => {
      if (recall.checked) manual = end.value;
      end.disabled = recall.checked;
      end.value = recall.checked && recall.dataset.returnOn ? formatDate(recall.dataset.returnOn) : manual;
    });
  }
  const flags = [...form.querySelectorAll<HTMLInputElement>("[data-clause]")];
  const minimum = flags[1];
  const fee = form.querySelector<HTMLInputElement>("#contract-release_fee");
  if (!minimum || !fee || minimum.disabled) return;
  for (const flag of flags) {
    flag.addEventListener("change", () => {
      if (flag.checked && flag === minimum) {
        for (const other of flags) {
          if (other !== minimum) other.checked = false;
        }
      } else if (flag.checked) {
        minimum.checked = false;
      }
      fee.readOnly = !flags.some((flag) => flag.checked);
    });
  }
}

export function showRelease(release: Release | null): string {
  if (!release) return "";
  return `<details class="attribute-group contract-editor">
    <summary>${copy("release")}${release.pending_compensation !== null ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
    ${release.queued ? '<p>' + copy("aReleaseIsAlreadyScheduledForThis") + '</p>' : `
      <div class="ability-field">
        <label for="release-compensation">${moneyInputLabel(copy("compensationPaidByTheClub"))}</label>
        <input id="release-compensation" name="release-compensation" type="number" step="1" min="0" max="${maxMoneyI32}" data-money-input
          value="${release.pending_compensation ?? ""}" aria-describedby="release-instructions">
        <small id="release-instructions">${copy("enterAnAmountToScheduleReleaseOr")}</small>
      </div>`}
  </details>`;
}

export function releaseChanges(release: Release | null) {
  const amount = release?.pending_compensation;
  return amount == null ? [] : [[copy("releaseWhenTheCareerAdvances"), copy("atAClub"), copy("releaseWithCompensation", money(amount)), "release"] as const];
}

export function showFutureTransfer(transfer: FutureTransfer | null, scheduled: ScheduledTransfer | null, reference: TransferReference, escape: (value: string) => string): string {
  if (!transfer) return "";
  const mode = scheduled?.cancelled ? "cancel" : scheduled?.pending ? "update" : "keep";
  const isExchange = transfer.exchanges.length > 0;
  const current = scheduled?.pending ?? transfer;
  return `<details data-agreement class="attribute-group contract-editor"${mode !== "keep" ? " open" : ""}>
    <summary>${agreementLabels[transfer.kind]} · ${escape(transfer.club)}${mode !== "keep" ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
    <dl class="field-grid contract-grid">
      <div><dt>${arrivalLabels[transfer.kind]}</dt><dd>${dateLabel(transfer.date)}</dd></div>
      <div><dt>${copy("transferFee")}</dt><dd>${transfer.fee < 0 ? "—" : moneyMarkup(money(transfer.fee))}</dd></div>
      ${transfer.wage == null ? "" : `<div><dt>${copy("newWeeklyWage")}</dt><dd>${moneyMarkup(money(transfer.wage))}</dd></div>`}
      ${transfer.contract_end == null ? "" : `<div><dt>${copy("newContractEndDate")}</dt><dd>${dateLabel(transfer.contract_end)}</dd></div>`}
      ${transferConditionLabels(transfer.conditions).filter(([, value]) => value !== "—")
        .map(([label, value]) => `<div><dt>${label}</dt><dd>${moneyMarkup(value)}</dd></div>`).join("")}
    </dl>
    ${transfer.exchanges.map((player) => `<dl class="field-grid contract-grid">
      <div><dt>${copy("playerInExchange")}</dt><dd>${escape(player.name)}</dd></div>
      ${player.wage == null ? "" : `<div><dt>${copy("exchangePlayerSWeeklyWage")}</dt><dd>${moneyMarkup(money(player.wage))}</dd></div>`}
      ${player.contract_end == null ? "" : `<div><dt>${copy("exchangePlayerSContractEnd")}</dt><dd>${dateLabel(player.contract_end)}</dd></div>`}
    </dl>`).join("")}
    ${scheduled ? `<div class="ability-field scheduled-transfer-mode">
      <label for="transfer-mode">${copy("dealAction")}</label>
      <select id="transfer-mode" name="transfer-mode">
        <option value="keep">${copy("keepDeal")}</option>
        ${scheduled.can_edit ? `<option value="update"${mode === "update" ? " selected" : ""}>${isExchange ? copy("editExchange") : copy("editDeal")}</option>` : ""}
        ${scheduled.can_cancel ? `<option value="cancel"${mode === "cancel" ? " selected" : ""}>${isExchange ? copy("cancelExchange") : transfer.kind === "transfer" ? copy("cancelTransfer") : copy("cancelDeal")}</option>` : ""}
      </select>
    </div>
    ${scheduled.can_edit ? transferFields(current, current.club, {
      disabled: mode !== "update",
      hideDisabled: true,
      reference,
      termsHelpId: "scheduled-transfer-terms-note",
      fixedArrival: current.kind !== "transfer" ? current.date : undefined,
      lockedExchange: isExchange ? { club: escape(current.club), player: escape(current.exchanges[0].name) } : undefined,
    }, escape) : ""}`
      : '<p class="muted">' + copy("thisDealIsReadOnly") + '</p>'}
  </details>`;
}

export function showTransferEditor(pending: FutureTransfer | null, freeDate: string | null, preContractDate: string | null, reference: TransferReference, escape: (text: string) => string): string {
  const title = freeDate ? copy("freeAgentSigning") : preContractDate ? copy("newDeal") : copy("transfer");
  return `<details class="contract-editor contract-movement"${pending || freeDate || preContractDate ? " open" : ""}>
    <summary>${title}${pending ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
    ${preContractDate ? `<fieldset id="transfer-kind" class="contract-fieldset" data-pre-contract-date="${preContractDate}">
      <legend>${copy("dealType")}</legend>
      <div class="contract-permissions">
        <label class="contract-check"><input name="transfer-kind" type="radio" value=""${pending ? "" : " checked"}> ${copy("none2")}</label>
        <label class="contract-check"><input name="transfer-kind" type="radio" value="transfer"${pending?.kind === "transfer" ? " checked" : ""}> ${copy("scheduleTransfer")}</label>
        <label class="contract-check"><input name="transfer-kind" type="radio" value="preContract"${pending?.kind === "preContract" ? " checked" : ""}> ${copy("agreePreContract")}</label>
      </div>
    </fieldset>` : `<label class="contract-check"><input name="transfer-enabled" type="checkbox"${pending ? " checked" : ""}> ${freeDate ? copy("signFreeAgent") : copy("scheduleTransfer")}</label>`}
    ${transferFields(pending, pending?.club ?? "", { disabled: !pending, hideDisabled: true, allowExchange: !freeDate, fixedArrival: freeDate ?? undefined, chooseKind: !!preContractDate, reference }, escape)}
    <p class="muted">${copy("onTheScheduledDateCmEvaluatesThe")}</p>
  </details>`;
}

function transferFields(transfer: FutureTransfer | null, name: string, { disabled, hideDisabled, allowExchange, fixedArrival, chooseKind, lockedExchange, reference, termsHelpId = "new-transfer-terms-note" }: {
  disabled: boolean; hideDisabled?: boolean; allowExchange?: boolean; fixedArrival?: string; chooseKind?: boolean; lockedExchange?: { club: string; player: string };
  reference: TransferReference; termsHelpId?: string;
}, escape: (text: string) => string): string {
  const { askingPrice, weeklyWage } = reference;
  const hasAskingPrice = askingPrice !== null && askingPrice >= 0;
  const references = new Map([
    ["fee", hasAskingPrice ? copy("askingPriceReference", money(askingPrice)) : ""],
    ["wage", weeklyWage === null ? "" : copy("weeklyWageReference", money(weeklyWage))],
  ]);
  const number = (key: string, label: string, value: number | null | undefined, max: number, min = 0, required = true) => {
    const note = references.get(key);
    return `<div class="ability-field"><label for="transfer-${key}">${transferMoneyFields.has(key) ? moneyInputLabel(label) : label}</label>
      <div class="field-body">
        <input id="transfer-${key}" name="transfer-${key}" type="number" step="1" min="${Math.min(min, value ?? min)}" max="${Math.max(max, value ?? max)}" value="${value ?? ""}"${required ? " required" : ""}${transferMoneyFields.has(key) ? " data-money-input" : ""}${note ? ` aria-describedby="transfer-${key}-reference"` : ""}>
        ${note ? `<small id="transfer-${key}-reference" class="muted">${moneyMarkup(note)}</small>` : ""}
        ${key === "fee" && hasAskingPrice ? `<button type="button" class="button transfer-reference-action" data-use-asking-price="${askingPrice}">${copy("useAskingPrice")}</button>` : ""}
      </div></div>`;
  };
  const gamesField = (key: string, label: string, value = 10) => {
    const milestones = [1, 10, 20, 30, 40, 50];
    return `<div class="ability-field"><label for="transfer-${key}">${label}</label>
      <div class="field-body"><select id="transfer-${key}" name="transfer-${key}">
        ${milestones.includes(value) ? "" : `<option value="${value}" selected>${value} (${copy("unsupportedPaymentMilestone")})</option>`}
        ${milestones.map(games => `<option value="${games}"${games === value ? " selected" : ""}>${games}</option>`).join("")}
      </select>${key === "international-games" ? `<small class="muted" id="transfer-caps-limit" hidden>${copy("internationalTargetLimit")}</small>` : ""}</div></div>`;
  };
  const conditions = transfer?.conditions;
  const exchange = transfer?.exchanges[0];
  const kind = transfer?.kind ?? (fixedArrival ? "freeAgent" : "transfer");
  const fixed = kind !== "transfer";
  return `<fieldset id="transfer-fields" class="contract-fieldset"${disabled ? " disabled" : ""}${disabled && hideDisabled ? " hidden" : ""}>
      <legend>${copy("destinationAndNewContract")}</legend>
      <div class="field-grid contract-grid transfer-draft-grid">
        ${chooseKind ? "" : `<input type="hidden" name="transfer-kind" value="${kind}">`}
        <div class="ability-field contract-destination">${lockedExchange
          ? `<span>${copy("buyingClub")}</span><strong>${lockedExchange.club}</strong><input type="hidden" name="transfer-club" value="${transfer?.club_id}">`
          : `<label for="transfer-club">${copy("destinationClub")}</label>${searchCombo("transfer-club", { name: "transfer-club", value: name, choice: transfer ? String(transfer.club_id) : "", placeholder: copy("searchForAClub") })}`}</div>
        <div class="ability-field"><label for="transfer-date">${arrivalLabels[kind]}</label>
          <div class="field-body"><input id="transfer-date" name="transfer-date" ${dateInputAttributes(transfer?.date ?? fixedArrival)} ${fixed ? "readonly" : "required"}></div></div>
        <div class="ability-field"><label for="transfer-end">${copy("newContractEndDate")}</label>
          <div class="field-body"><input id="transfer-end" name="transfer-end" ${dateInputAttributes(transfer?.contract_end)} required></div></div>
        ${fixedArrival ? "" : number("fee", copy("transferFee2"), transfer?.fee, maxMoneyI32)}
        ${number("wage", copy("newWeeklyWage2"), transfer?.wage, maxWeeklyWage)}
      </div>
      ${fixedArrival ? "" : `<fieldset class="contract-fieldset transfer-conditions" aria-describedby="${termsHelpId}">
        <legend>${copy("transferTerms")}
          ${fieldHelp(termsHelpId, copy("transferTerms"), copy("instalmentPaymentTiming"), escape)}
        </legend>
        <div class="field-grid contract-grid transfer-draft-grid">
          ${number("installments", copy("monthlyInstalments"), conditions?.installments || null, 127, 2, false)}
          ${number("sell-on", copy("shareOfNextSale"), conditions?.sellOnPercent || null, 100, 0, false)}
        </div>
        <div class="field-grid contract-grid transfer-draft-grid">
          ${number("league-bonus", copy("paymentForLeagueAppearances"), conditions?.leagueBonus || null, maxMoneyI32, 0, false)}
          ${gamesField("league-games", copy("leagueAppearances2"), conditions?.leagueGames)}
          ${number("international-bonus", copy("paymentForInternationalAppearances"), conditions?.internationalBonus || null, maxMoneyI32, 0, false)}
          ${gamesField("international-games", copy("internationalAppearances2"), conditions?.internationalGames)}
        </div>
        <p class="muted">${copy("leaveTransferTermsBlankToRemove")}</p>
      </fieldset>`}
      ${allowExchange || lockedExchange ? `<fieldset class="contract-fieldset transfer-exchange">
        <legend>${copy("playerExchange")}</legend>
        ${lockedExchange ? "" : `<label class="contract-check"><input name="transfer-exchange-enabled" type="checkbox"${exchange ? " checked" : ""}${transfer ? "" : " disabled"}> ${copy("includeAPlayerFromTheBuyingClub")}</label>`}
        <fieldset id="transfer-exchange-fields" class="field-grid contract-grid"${exchange ? "" : " hidden disabled"}>
          <div class="ability-field contract-destination">${lockedExchange
            ? `<span>${copy("playerInExchange")}</span><strong>${lockedExchange.player}</strong><input type="hidden" name="transfer-exchange-player" value="${exchange?.player_id}">`
            : `<label for="transfer-exchange-player">${copy("playerInExchange")}</label>${searchCombo("transfer-exchange-player", { name: "transfer-exchange-player", choice: exchange ? String(exchange.player_id) : "", value: exchange?.name, placeholder: copy("searchTheBuyingClubSSquad") })}`}
          </div>
          ${number("exchange-wage", copy("exchangePlayerSWeeklyWage2"), exchange?.wage, maxWeeklyWage)}
          <div class="ability-field"><label for="transfer-exchange-end">${copy("exchangePlayerSContractEnd")}</label>
            <div class="field-body"><input id="transfer-exchange-end" name="transfer-exchange-end" ${dateInputAttributes(exchange?.contract_end)} required></div>
          </div>
        </fieldset>
      </fieldset>` : ""}
    </fieldset>`;
}

function wireMovement(form: HTMLFormElement, prefix: string) {
  const fields = form.querySelector<HTMLFieldSetElement>(`#${prefix}-fields`);
  if (!fields) return;
  const enabled = form.querySelector<HTMLInputElement>(`[name="${prefix}-enabled"]`);
  const mode = prefix === "transfer" ? form.querySelector<HTMLSelectElement>("#transfer-mode") : null;
  const choice = prefix === "transfer" ? form.querySelector<HTMLFieldSetElement>("#transfer-kind") : null;
  const input = fields.querySelector<HTMLInputElement>(`#${prefix}-club`);
  const combo = input && mountSearchCombo(input, {
    pageSize: 50,
    async load(query, start) {
      const page = await invoke<{ items: { id: number; name: string }[]; total: number }>("find_clubs", { query, start });
      return { total: page.total, items: page.items.map(({ id, name }) => ({ label: name, value: id, detail: `#${id}` })) };
    },
  });
  (enabled ?? mode ?? choice)?.addEventListener("change", () => {
    fields.disabled = enabled ? !enabled.checked : mode ? mode.value !== "update" : !choice?.querySelector<HTMLInputElement>("input:checked")?.value;
    if (prefix === "transfer") fields.hidden = fields.disabled;
    if (fields.disabled) combo?.close();
  });
  return combo || undefined;
}

export function wireTransfers(form: HTMLFormElement, targetId: number) {
  const buyerCombo = wireMovement(form, "transfer");
  wireMovement(form, "new-loan");
  const useAskingPrice = form.querySelector<HTMLButtonElement>("[data-use-asking-price]");
  const transferFee = form.querySelector<HTMLInputElement>("#transfer-fee");
  if (useAskingPrice && transferFee) {
    useAskingPrice.addEventListener("click", () => {
      setMoneyInputPounds(transferFee, useAskingPrice.dataset.useAskingPrice!);
      transferFee.dispatchEvent(new Event("change", { bubbles: true }));
      transferFee.focus();
    });
  }
  const kind = form.querySelector<HTMLFieldSetElement>("#transfer-kind");
  if (kind) {
    const date = form.querySelector<HTMLInputElement>("#transfer-date")!;
    const expiry = form.querySelector<HTMLInputElement>("#contract-ends_on");
    const fee = form.querySelector<HTMLInputElement>("#transfer-fee")!;
    const groups = form.querySelectorAll<HTMLFieldSetElement>(".transfer-conditions, .transfer-exchange");
    let manualDate = date.readOnly ? "" : date.value;
    function syncKind() {
      const preContract = kind!.querySelector<HTMLInputElement>("input:checked")?.value === "preContract";
      if (!date.readOnly) manualDate = date.value;
      date.readOnly = preContract;
      date.required = !preContract;
      const expiryDate = preContract && expiry && parseDate(expiry.value);
      if (expiryDate) {
        const arrival = new Date(`${expiryDate}T00:00:00Z`);
        arrival.setUTCDate(arrival.getUTCDate() + 1);
        date.value = formatDate(arrival.toISOString().slice(0, 10));
      } else {
        date.value = preContract ? formatDate(kind!.dataset.preContractDate!) : manualDate;
      }
      date.labels?.item(0)?.replaceChildren(arrivalLabels[preContract ? "preContract" : "transfer"]);
      fee.disabled = fee.closest<HTMLElement>(".ability-field")!.hidden = preContract;
      for (const group of groups) group.disabled = group.hidden = preContract;
    }
    kind.addEventListener("change", syncKind);
    expiry?.addEventListener("input", syncKind);
    syncKind();
  }
  const checkbox = form.querySelector<HTMLInputElement>('[name="transfer-exchange-enabled"]');
  if (!checkbox) return buyerCombo;
  const buyer = form.querySelector<HTMLInputElement>('input[name="transfer-club"]')!;
  const buyerSearch = form.querySelector<HTMLInputElement>("#transfer-club")!;
  const exchange = form.querySelector<HTMLInputElement>("#transfer-exchange-player")!;
  const fields = form.querySelector<HTMLFieldSetElement>("#transfer-exchange-fields")!;
  let selectedBuyer = buyer.value;
  const combo = mountSearchCombo(exchange, {
    pageSize: 50,
    minLength: 0,
    async load(query, start) {
      const page = await invoke<{ items: { id: number; name: string; ca: number; pa: number }[]; total: number }>(
        "find_transfer_exchange_players", { targetId, buyerId: Number(buyer.value), query, start },
      );
      return { total: page.total, items: page.items.map(({ id, name, ca, pa }) => ({ label: name, value: id, detail: `CA ${ca} · PA ${pa}` })) };
    },
  });
  function syncExchange(): void {
    checkbox!.disabled = buyer.value === "";
    fields.disabled = fields.hidden = checkbox!.disabled || !checkbox!.checked;
    if (fields.disabled) combo.close();
  }
  checkbox.addEventListener("change", syncExchange);
  buyerSearch.addEventListener("input", () => {
    if (buyer.value && buyer.value !== selectedBuyer) {
      selectedBuyer = buyer.value;
      checkbox.checked = false;
      combo.reset();
      for (const input of fields.querySelectorAll<HTMLInputElement>('input[type="number"], input[data-date-input], input[data-money-input]')) {
        if (input.hasAttribute("data-money-input")) resetMoneyInput(input);
        else input.value = "";
      }
    }
    syncExchange();
  });
  return buyerCombo;
}

export function showNewLoanEditor(pending: NewLoan | null, name: string): string {
  return `<details class="contract-editor contract-movement"${pending ? " open" : ""}>
    <summary>${copy("newLoan")}${pending ? ' <span class="pending">' + copy("pendingChange") + '</span>' : ""}</summary>
    <label class="contract-check"><input name="new-loan-enabled" type="checkbox"${pending ? " checked" : ""}> ${copy("loanOutPlayer")}</label>
    <fieldset id="new-loan-fields" class="contract-fieldset"${pending ? "" : " disabled"}>
      <legend>${copy("destinationAndTerms")}</legend>
      <div class="field-grid contract-grid">
        <div class="ability-field contract-destination"><label for="new-loan-club">${copy("destinationClub")}</label>
          ${searchCombo("new-loan-club", { name: "new-loan-club", value: name, choice: pending ? String(pending.club_id) : "", placeholder: copy("searchForAClub") })}</div>
        <div class="ability-field"><label for="new-loan-end">${copy("loanEnd")}</label>
          <div class="field-body"><input id="new-loan-end" name="new-loan-end" ${dateInputAttributes(pending?.end)} required></div></div>
        <div class="ability-field"><label for="new-loan-wage">${moneyInputLabel(copy("receivingClubSWeeklyContribution2"))}</label>
          <div class="field-body"><input id="new-loan-wage" name="new-loan-wage" type="number" step="1" min="0" max="${maxWeeklyWage}" required data-money-input value="${pending?.wage_share ?? 0}"></div></div>
      </div>
      <div class="contract-permissions">
        <label class="contract-check"><input name="new-loan-cup" type="checkbox"${pending?.allow_cup_matches ? " checked" : ""}> ${copy("allowCupMatches")}</label>
        <label class="contract-check"><input name="new-loan-parent" type="checkbox"${pending?.allow_parent_matches ? " checked" : ""}> ${copy("allowMatchesAgainstTheParentClub")}</label>
      </div>
      <p class="muted">${copy("cmAlsoAppliesTheCompetitionRules")}</p>
      <p class="muted">${copy("theLoanStartsOnTheCareerDate")}</p>
    </fieldset>
  </details>`;
}

export function readTransfer(data: FormData) {
  if (!data.has("transfer-enabled") && !data.get("transfer-kind")) return null;
  if (data.has("transfer-mode")) return null;
  return transferInput(data);
}

export function readScheduledTransfer(data: FormData) {
  const action = data.get("transfer-mode");
  if (action === "update") return { action, transfer: transferInput(data) };
  return action ? { action } : null;
}

function transferInput(data: FormData) {
  const kind = String(data.get("transfer-kind") ?? "transfer") as TransferKind;
  return {
    kind,
    clubId: Number(data.get("transfer-club")),
    date: readDate(data, "transfer-date") ?? "",
    contractEnd: readDate(data, "transfer-end") ?? "",
    fee: Number(data.get("transfer-fee")),
    conditions: kind === "transfer" ? {
      installments: Number(data.get("transfer-installments")),
      sellOnPercent: Number(data.get("transfer-sell-on")),
      leagueBonus: Number(data.get("transfer-league-bonus")),
      leagueGames: Number(data.get("transfer-league-games") || 10),
      internationalBonus: Number(data.get("transfer-international-bonus")),
      internationalGames: Number(data.get("transfer-international-games") || 10),
    } : null,
    wage: Number(data.get("transfer-wage")),
    exchange: data.has("transfer-exchange-wage") ? {
      playerId: Number(data.get("transfer-exchange-player")),
      wage: Number(data.get("transfer-exchange-wage")),
      contractEnd: readDate(data, "transfer-exchange-end") ?? "",
    } : null,
  };
}

export function readNewLoan(data: FormData) {
  if (!data.has("new-loan-enabled")) return null;
  return {
    clubId: Number(data.get("new-loan-club")),
    end: readDate(data, "new-loan-end") ?? "",
    wageShare: Number(data.get("new-loan-wage")),
    allowCupMatches: data.has("new-loan-cup"),
    allowParentMatches: data.has("new-loan-parent"),
  };
}

export function newLoanChanges(pending: NewLoan | null, club: string | null) {
  if (!pending) return [];
  return [
    [copy("loanClub"), club ?? "—", pending.club],
    [copy("newLoanEndDate"), "—", dateLabel(pending.end), "new_loan"],
    [copy("receivingClubSWeeklyContribution"), "—", money(pending.wage_share)],
    [copy("cupMatches"), "—", loanPermissionLabel(pending.allow_cup_matches)],
    [copy("matchesAgainstTheParentClub"), "—", loanPermissionLabel(pending.allow_parent_matches)],
  ] as const;
}

function transferConditionLabels(terms: TransferConditions) {
  const payment = (bonus: number, games: number) => bonus > 0 ? copy("paymentAfterAppearances", money(bonus), games) : "—";
  return [
    [copy("monthlyInstalments"), terms.installments > 1 ? String(terms.installments) : "—"],
    [copy("shareOfNextSale2"), terms.sellOnPercent > 0 ? `${terms.sellOnPercent}%` : "—"],
    [copy("paymentForLeagueAppearances2"), payment(terms.leagueBonus, terms.leagueGames)],
    [copy("paymentForInternationalAppearances2"), payment(terms.internationalBonus, terms.internationalGames)],
  ] as const;
}

export function transferChanges(pending: FutureTransfer | null, club: string | null) {
  if (!pending || pending.wage === null) return [];
  return [
    [copy("destinationClub"), club ?? "—", pending.club],
    [arrivalLabels[pending.kind], "—", dateLabel(pending.date), "transfer"],
    [copy("transferFee"), "—", money(pending.fee)],
    [copy("weeklyWageAtDestinationClub"), "—", money(pending.wage)],
    [copy("newContractEndDate"), "—", dateLabel(pending.contract_end)],
    ...transferConditionLabels(pending.conditions).map(([label, value]) => [label, "—", value] as const),
    ...pending.exchanges.flatMap((player) => [
      [copy("playerInExchange"), "—", player.name],
      [copy("exchangePlayerSNewWage"), "—", money(player.wage ?? 0)],
      [copy("exchangePlayerSContractEndDate"), "—", dateLabel(player.contract_end)],
    ] as const),
  ] as const;
}

export function scheduledTransferChanges(original: FutureTransfer | null, scheduled: ScheduledTransfer | null) {
  if (!original || !scheduled) return [];
  if (scheduled.cancelled) {
    const before = [original.club, dateLabel(original.date), ...original.exchanges.map((player) => player.name)].join(" · ");
    return [[original.exchanges.length ? copy("agreedExchange") : agreementLabels[original.kind], before, copy("cancelled"), "scheduled_transfer"] as const];
  }
  const pending = scheduled.pending;
  if (!pending) return [];
  const nextConditions = transferConditionLabels(pending.conditions);
  const beforeExchange = original.exchanges[0];
  const afterExchange = pending.exchanges[0];
  return [
    [copy("destinationClub"), original.club, pending.club],
    [copy("transferDate"), dateLabel(original.date), dateLabel(pending.date)],
    [copy("transferFee"), original.fee < 0 ? "—" : money(original.fee), pending.fee < 0 ? "—" : money(pending.fee)],
    [copy("weeklyWageAtDestinationClub"), money(original.wage ?? 0), money(pending.wage ?? 0)],
    [copy("newContractEndDate"), dateLabel(original.contract_end), dateLabel(pending.contract_end)],
    ...transferConditionLabels(original.conditions).map(([label, value], index) => [label, value, nextConditions[index][1]]),
    ...(beforeExchange && afterExchange ? [
      [copy("exchangeWageForPlayer", beforeExchange.name), money(beforeExchange.wage ?? 0), money(afterExchange.wage ?? 0)],
      [copy("exchangeEndDateForPlayer", beforeExchange.name), dateLabel(beforeExchange.contract_end), dateLabel(afterExchange.contract_end)],
    ] : []),
  ].filter(([, before, after]) => before !== after)
    .map(([label, before, after], index) => [label, before, after, index === 0 ? "scheduled_transfer" : undefined] as const);
}

export function readContract(data: FormData): Terms | null {
  if (!data.has("contract-type")) return null;
  const bonus = (index: number) => {
    const value = data.get(`contract-bonus-${index}`);
    return value === "" ? -1 : Number(value);
  };
  const clause = (index: number) => data.has(`contract-clause-${index}`);
  return {
    wage: Number(data.get("contract-wage")),
    bonuses: [bonus(0), bonus(1), bonus(2)],
    clauses: [clause(0), clause(1), clause(2), clause(3)],
    release_fee: Number(data.get([0, 1, 2, 3].some(clause) ? "contract-release_fee" : "contract-original-fee")),
    starts_on: readDate(data, "contract-starts_on"),
    ends_on: readDate(data, "contract-ends_on"),
    part_time: data.get("contract-type") === "part",
    rolling: data.get("contract-duration") === "rolling",
    trial: false,
  };
}

export function contractChanges(contract: Contract | null) {
  if (!contract?.pending) return [];
  const { original, pending } = contract;
  if (original.trial) return [[copy("trialEnd"), dateLabel(original.ends_on), dateLabel(pending.ends_on), "contract:end"] as const];
  const yesNo = (value: boolean) => value ? copy("yes") : copy("no");
  return [
    [copy("contractWorkingHours"), typeLabel(original.part_time), typeLabel(pending.part_time), "contract:type"] as const,
    [copy("contractTerm"), durationLabel(original.rolling), durationLabel(pending.rolling), "contract:duration"] as const,
    [copy("weeklyWage2"), money(original.wage), money(pending.wage), "contract:wage"] as const,
    [copy("contractStart"), dateLabel(original.starts_on), dateLabel(pending.starts_on), "contract:start"] as const,
    [original.rolling || pending.rolling ? copy("referenceEndDate") : copy("contractEndDate"), dateLabel(original.ends_on), dateLabel(pending.ends_on), "contract:end"] as const,
    ...bonuses.map((label, index) => [label, money(original.bonuses[index], true), money(pending.bonuses[index], true), `contract:bonus${index}`] as const),
    ...clauses.map((label, index) => [label, yesNo(original.clauses[index]), yesNo(pending.clauses[index]), `contract:clause${index}`] as const),
    [copy("releaseFee2"), money(original.release_fee), money(pending.release_fee), "contract:fee"] as const,
  ];
}

export function loanChanges(loan: Loan | null) {
  if (!loan) return [];
  const changes: (readonly [string, string, string, string])[] = [];
  if (loan.pending_end) {
    changes.push([copy(loan.pending_return ? "earlyLoanRecall" : "loanEnd"), dateLabel(loan.ends_on), dateLabel(loan.pending_end), "loan"]);
  }
  if (loan.wage_share !== null && loan.pending_wage_share !== null) {
    changes.push([copy("receivingClubSWeeklyContribution"), money(loan.wage_share), money(loan.pending_wage_share), "loan:wage"]);
  }
  if (loan.pending_allow_cup_matches !== null) {
    changes.push([copy("cupMatches"), loanPermissionLabel(loan.allow_cup_matches), loanPermissionLabel(loan.pending_allow_cup_matches), "loan:cup"]);
  }
  if (loan.pending_allow_parent_matches !== null) {
    changes.push([copy("matchesAgainstTheParentClub"), loanPermissionLabel(loan.allow_parent_matches), loanPermissionLabel(loan.pending_allow_parent_matches), "loan:parent"]);
  }
  return changes;
}
import { invoke } from "@tauri-apps/api/core";
import { mountSearchCombo, searchCombo } from "./search-combo";

