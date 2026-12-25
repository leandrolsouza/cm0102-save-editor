import { copy, displayMoney, moneyInputLabel } from "./profile-copy";
import { moneyInPounds, moneyMarkup, mountMoneyInputs } from "./money-display";
import { invoke } from "@tauri-apps/api/core";
import { showProfileError } from "./profile-validation";

type Terms =
  | { kind: "resale_percent"; value: number }
  | { kind: "league_appearances" | "international_appearances"; value: { amount: number; games: number } };
type Clause = {
  id: number; player: string; counterpart: string | null; receivable: boolean;
  terms: Terms; editable: boolean; pending: boolean;
  appearances: number | null; games_options: number[];
};
type Page = { total: number; items: Clause[] };

const pageSize = 20;

function describe(terms: Terms): string {
  if (terms.kind === "resale_percent") return copy("resaleClauseSummary", terms.value);
  const { amount, games } = terms.value;
  const matches = terms.kind === "league_appearances"
    ? games === 1 ? copy("leagueAppearance") : copy("leagueAppearances")
    : games === 1 ? copy("internationalAppearance") : copy("internationalAppearances");
  return copy("clausePaymentAfterAppearances", displayMoney(amount), games, matches);
}

export function mountClubClauses(
  host: HTMLElement, id: number, escape: (text: string) => string,
  work: (action: () => Promise<void>) => Promise<void>,
  submit: (clause: number, value: number, games?: number) => Promise<void>,
) {
  let loaded = false;
  let loading = false;
  let page: Page | null = null;
  let pageStart = 0;

  async function load(start: number, moveFocus = false): Promise<void> {
    if (loading) return;
    loading = true;
    host.setAttribute("aria-busy", "true");
    try {
      const result = await invoke<Page | null>("club_transfer_clauses", { id, start });
      if (!host.isConnected) return;
      page = result;
      pageStart = start;
      loaded = true;
      host.hidden = !page?.items.length;
      if (!page?.items.length) return;
      const canEdit = page.items.some(({ editable }) => editable);
      host.innerHTML = `<legend>${copy("clausesFromCompletedTransfers")}</legend>
        <div class="table-frame"><table aria-label="${copy("clausesFromCompletedTransfers")}">
          <thead><tr><th scope="col">${copy("player")}</th><th scope="col">${copy("direction")}</th>
            <th scope="col">${copy("otherClub")}</th><th scope="col">${copy("condition")}</th>${canEdit ? '<th scope="col">' + copy("action") + '</th>' : ""}</tr></thead>
          <tbody>${page.items.map(({ id, player, counterpart, receivable, terms, editable, pending }) => `<tr>
            <th scope="row">${escape(player)}</th><td>${receivable ? copy("receivable") : copy("payable")}</td>
            <td>${counterpart === null ? copy("unavailable") : escape(counterpart)}</td>
            <td>${moneyMarkup(describe(terms))}${pending ? '<small class="pending"> ' + copy("pending") + '</small>' : ""}</td>
            ${canEdit ? `<td>${editable ? `<button type="button" class="row-link" data-edit-clause="${id}"
              aria-label="${escape(copy("editPlayerClause", player, describe(terms)))}">${copy("edit")}</button>` : ""}</td>` : ""}
          </tr>`).join("")}</tbody></table></div>
        ${page.total > pageSize ? `<div class="pager">
          <span role="status">${copy("clausePageRange", start + 1, start + page.items.length, page.total)}</span>
          <div class="actions">
            <button class="button" type="button" data-clause-start="${start - pageSize}" ${start ? "" : "disabled"}>${copy("previous")}</button>
            <button class="button" type="button" data-clause-start="${start + pageSize}" ${start + pageSize >= page.total ? "disabled" : ""}>${copy("next")}</button>
          </div></div>` : ""}`;
      if (moveFocus) host.focus();
    } catch {
      if (!host.isConnected) return;
      host.hidden = false;
      host.innerHTML = '<legend>' + copy("clausesFromCompletedTransfers") + '</legend><p class="field-error" role="alert">' + copy("couldNotLoadTheClauses") + '</p><button class="button" type="button" data-clause-start="0">' + copy("tryAgain") + '</button>';
    } finally {
      loading = false;
      host.removeAttribute("aria-busy");
    }
  }

  function edit(clause: Clause): void {
    const { terms } = clause;
    const resale = terms.kind === "resale_percent";
    const value = resale ? terms.value : terms.value.amount;
    const games = resale ? null : terms.value.games;
    const gamesField = games !== null && clause.games_options.some((option) => option !== games)
      ? `<div class="club-field"><label for="clause-games">${terms.kind === "league_appearances"
        ? copy("leagueAppearancesRequired") : copy("internationalAppearancesRequired")}</label>
        <select id="clause-games" required${clause.appearances === null ? "" : ' aria-describedby="clause-progress"'}>
          ${clause.games_options.includes(games) ? "" : `<option value="" selected disabled>${games}</option>`}
          ${clause.games_options.map((option) => `<option value="${option}"${option === games ? " selected" : ""}>${option}</option>`).join("")}
        </select>
        ${clause.games_options.includes(games) ? "" : `<small class="muted">${copy("chooseFuturePayment")}</small>`}
      </div>`
      : "";
    const dialog = document.createElement("dialog");
    dialog.className = "club-podium-dialog";
    dialog.setAttribute("aria-labelledby", "clause-heading");
    dialog.innerHTML = `<h2 id="clause-heading">${copy("clauseForPlayer", clause.player)}</h2>
      <p class="muted">${escape(clause.counterpart ?? copy("clubUnavailable"))} · ${moneyMarkup(describe(terms))}</p>
      <form autocomplete="off">
        <div class="club-field"><label for="clause-value">${resale ? copy("shareOfNextSale") : moneyInputLabel(copy("amountPayable"))}</label>
          <input id="clause-value" type="number" min="1" max="${resale ? 100 : 2147483647}" step="1" required value="${value}" ${resale ? "" : "data-money-input"} autofocus>
        </div>
        ${gamesField}
        ${clause.appearances === null ? "" : `<p id="clause-progress" class="muted">${copy("appearancesAlreadyCounted", clause.appearances)}</p>`}
        <div data-form-error></div>
        <div class="actions"><button type="button" class="button" data-cancel-clause>${copy("cancel")}</button>
          <button type="submit" class="button primary">${copy("stageClause")}</button></div>
      </form>`;
    host.closest(".profile-sheet")!.append(dialog);
    const form = dialog.querySelector("form")!;
    mountMoneyInputs(form);
    const input = dialog.querySelector<HTMLInputElement>("#clause-value")!;
    const gamesInput = dialog.querySelector<HTMLSelectElement>("#clause-games");
    const cancel = dialog.querySelector<HTMLButtonElement>("[data-cancel-clause]")!;
    const prepare = dialog.querySelector<HTMLButtonElement>("[type=submit]")!;
    const focusRow = () => host.querySelector<HTMLButtonElement>(`[data-edit-clause="${clause.id}"]`)?.focus();
    cancel.addEventListener("click", () => dialog.close());
    dialog.addEventListener("cancel", (event) => { if (prepare.disabled) event.preventDefault(); });
    dialog.addEventListener("close", () => { dialog.remove(); focusRow(); }, { once: true });
    form.addEventListener("submit", (event) => {
      event.preventDefault();
      if (prepare.disabled) return;
      void work(async () => {
        cancel.disabled = prepare.disabled = true;
        try {
          const amount = moneyInPounds(input);
          if (amount === null) return;
          await submit(clause.id, Number(amount), gamesInput ? Number(gamesInput.value) : undefined);
          dialog.close();
          await load(pageStart);
          focusRow();
        } catch (error) {
          showProfileError(form, error);
        } finally {
          cancel.disabled = prepare.disabled = false;
        }
      });
    });
    dialog.showModal();
  }

  host.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-clause-start]");
    if (button && !button.disabled) void load(Number(button.dataset.clauseStart), true);
    const editButton = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-edit-clause]");
    if (editButton && !loading) {
      const clause = page?.items.find(({ id }) => id === Number(editButton.dataset.editClause));
      if (clause?.editable) edit(clause);
    }
  });
  return { show: () => { if (!loaded) void load(0); } };
}
