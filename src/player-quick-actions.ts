import { copy, displayDate, displayMoney } from "./profile-copy";
import { formatDate } from "./dates";
import { moneyMarkup, resetMoneyInput, setMoneyInputPounds } from "./money-display";
import { revealProfileTarget } from "./profile-validation";
import type { Contract, FutureTransfer, wireTransfers } from "./contracts";
import type { SquadState } from "./squad";

type Player = {
  name: string; club: string | null; club_id: number | null; current_date: string | null;
  contract: Contract | null; squad_state: SquadState | null; free_signing_date: string | null;
  pending_transfer: FutureTransfer | null; future_transfer: FutureTransfer | null;
};
type Club = { id: number; name: string };

export const quickActions = `
  <button type="button" class="button quick-trigger" popovertarget="player-actions">
    <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M14 2 4 14h7l-1 8 10-12h-7z"/></svg>
    ${copy("quickActions")} ▾
  </button>
  <div id="player-actions" popover>
    <button type="button" class="button" data-transform-player data-i18n="transformPlayer"></button>
    <button type="button" class="button" data-copy-attributes>${copy("copyAttributes")}</button>
    <button type="button" class="button" data-sign></button>
    <small class="muted" id="sign-reason" hidden></small>
  </div>`;

function signingDates(today: string, freeDate: string | null) {
  const date = new Date(`${freeDate ?? today}T00:00:00Z`);
  if (!freeDate) date.setUTCDate(date.getUTCDate() + 1);
  const arrival = date.toISOString().slice(0, 10);
  const month = date.getUTCMonth();
  date.setUTCFullYear(date.getUTCFullYear() + 5);
  if (month !== date.getUTCMonth()) date.setUTCDate(0); // 29 February → 28 February.
  return { arrival, end: date.toISOString().slice(0, 10) };
}

export function mountQuickActions(sheet: HTMLElement, form: HTMLFormElement, player: Player,
  managed: Club[], buyer: ReturnType<typeof wireTransfers>, dirty: () => boolean, escape: (text: string) => string) {
  const menu = sheet.querySelector<HTMLElement>("#player-actions")!;
  const trigger = sheet.querySelector<HTMLButtonElement>(".quick-trigger")!;
  const sign = menu.querySelector<HTMLButtonElement>("[data-sign]")!;
  const clubs = managed.filter(club => club.id !== player.club_id);
  const fields = form.querySelector<HTMLFieldSetElement>("#transfer-fields");
  const input = (key: string) => form.querySelector<HTMLInputElement>(`#transfer-${key}`)!;
  const existing = () => player.pending_transfer || (fields && !fields.disabled);
  const reason = !managed.length ? copy("noManager") : !clubs.length ? copy("alreadyHere")
    : !buyer || !player.current_date ? copy("transferOptionsAreUnavailableForThisPlayer") : "";
  if (!player.future_transfer && !player.pending_transfer && reason) {
    sign.disabled = true;
    sign.setAttribute("aria-describedby", "sign-reason");
    const note = menu.querySelector<HTMLElement>("small")!;
    note.hidden = false;
    note.textContent = reason;
  }
  menu.addEventListener("beforetoggle", () => {
    sign.textContent = player.future_transfer ? copy("viewDeal") : existing() ? copy("viewDraft") : copy("quickSign");
  });
  menu.addEventListener("click", event => {
    if ((event.target as Element).closest("button")) {
      menu.hidePopover();
      trigger.focus();
    }
  }, true);
  sign.addEventListener("click", () => {
    if (player.future_transfer) return revealProfileTarget(form.querySelector("[data-agreement] summary")!);
    const enable = form.querySelector<HTMLInputElement>('[name="transfer-enabled"], [name="transfer-kind"][value="transfer"]');
    if (!buyer || !player.current_date || !enable) return;
    if (existing()) return revealProfileTarget(fields!.disabled ? enable : input("club"));

    const { arrival, end } = signingDates(player.current_date, player.free_signing_date);
    const fee = player.free_signing_date ? 0 : player.squad_state?.asking_price ?? -1;
    const wage = player.contract?.original.wage ?? -1;
    const incomplete = fee < 0 || wage < 0;
    const hint = incomplete ? copy("finishTerms") : dirty() ? copy("draftTerms") : "";
    const amount = (value: number) => value < 0 ? "—" : moneyMarkup(displayMoney(value));
    const dialog = document.createElement("dialog");
    dialog.className = "quick-sign";
    dialog.setAttribute("aria-labelledby", "sign-title");
    dialog.innerHTML = `
      <h2 id="sign-title">${copy("quickSign")}</h2>
      <p><strong>${escape(player.name)}</strong> · ${escape(player.club ?? "") || copy("unattached")}</p>
      <dl>
        <dt>${copy("destinationClub")}</dt><dd>${clubs.length === 1 ? escape(clubs[0].name)
          : `<select aria-label="${copy("destinationClub")}">${clubs.map(club => `<option value="${club.id}">${escape(club.name)} (#${club.id})</option>`).join("")}</select>`}</dd>
        <dt>${copy(player.free_signing_date ? "freeAgentArrival" : "transferDate")}</dt><dd>${displayDate(arrival)}</dd>
        <dt>${copy("fiveYearEnd")}</dt><dd>${displayDate(end)}</dd>
        <dt>${copy("transferFee")}</dt><dd>${amount(fee)}</dd>
        <dt>${copy("weeklyWage2")}</dt><dd>${amount(wage)}</dd>
      </dl>
      ${hint ? `<p class="muted">${hint}</p>` : ""}
      <div class="actions">
        <button type="button" class="button" data-edit>${copy("editQuickTerms")}</button>
        <button type="button" class="button" data-cancel>${copy("cancel")}</button>
        ${hint ? "" : `<button type="button" class="button primary" data-schedule>${copy("scheduleDeal")}</button>`}
      </div>`;
    sheet.append(dialog);
    dialog.addEventListener("close", () => dialog.remove());
    dialog.querySelector("[data-cancel]")!.addEventListener("click", () => dialog.close());
    const fill = (schedule: boolean) => {
      const club = clubs[dialog.querySelector("select")?.selectedIndex ?? 0];
      dialog.close();
      enable.click();
      // A previously unchecked transfer can still have values in disabled controls.
      for (const field of form.querySelectorAll<HTMLInputElement>(".transfer-conditions input")) {
        if (field.hasAttribute("data-money-input")) resetMoneyInput(field);
        else field.value = field.defaultValue;
      }
      const exchange = form.querySelector<HTMLInputElement>('[name="transfer-exchange-enabled"]');
      if (exchange?.checked) exchange.click();
      buyer.setSelection(String(club.id), club.name);
      input("date").value = formatDate(arrival);
      input("end").value = formatDate(end);
      if (!player.free_signing_date) setMoneyInputPounds(input("fee"), fee < 0 ? "" : String(fee));
      setMoneyInputPounds(input("wage"), wage < 0 ? "" : String(wage));
      form.dispatchEvent(new Event("change", { bubbles: true }));
      if (schedule) form.requestSubmit();
      else revealProfileTarget(input(fee < 0 ? "fee" : wage < 0 ? "wage" : "end"));
    };
    dialog.querySelector("[data-edit]")!.addEventListener("click", () => fill(false));
    dialog.querySelector("[data-schedule]")?.addEventListener("click", () => fill(true));
    dialog.showModal();
  });
}
