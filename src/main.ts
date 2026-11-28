import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { open, save } from "@tauri-apps/plugin-dialog";
import { mountPreferences, preferenceChanges, type PreferenceIds, type Preferences } from "./preferences";
import { historyChanges, mountCareerHistory, type CareerRow } from "./history";
import { clearProfileErrors, revealProfileTarget, showProfileError, validateProfileForm } from "./profile-validation";
import { readSquad, showSquad, squadChanges, suspensionChanges, type SquadState, type Suspension } from "./squad";
import { contractChanges, loanChanges, newLoanChanges, readContract, readNewLoan, readTransfer, releaseChanges, showContract, showFutureTransfer, showLoan, showNewLoanEditor, showRelease, showTransferEditor, transferChanges, wireContract, wireTransfers, type Contract, type FutureTransfer, type Loan, type NewLoan, type Release } from "./contracts";
import "./style.css";

type SaveInfo = { name: string; path: string };
type Club = { id: number; name: string };
type Abilities = { ca: number; pa: number };
type Player = Abilities & { id: number; name: string; club: string | null; editable: boolean; pending: Abilities | null };
type Identity = { birth_date: string | null; nationalities: [string, string] };
type InternationalRecord = { caps: number; goals: number; primary_only: boolean | null };
type CallUp = { status: "free" } | { status: "selected"; team: string; squad: string };
type CallUpEditor = { current: number; options: Club[] };
const internationalFields = [["caps", "Partidas pela seleção"], ["goals", "Gols pela seleção"]] as const;
const eligibilityLabel = "Restringir à nacionalidade primária";
type Attribute = { key: string; label: string; group: string; original: number; value: number; raw: number | null; original_raw: number | null; minimum: number; maximum: number; edited: boolean };
type PlayerProfile = Player & { names: [string, string, string]; pending_names: [string, string, string] | null; can_create_names: [boolean, boolean, boolean]; identity: Identity; pending_identity: Identity | null; international: InternationalRecord; pending_international: InternationalRecord | null; call_up: CallUp | null; call_up_editor: CallUpEditor | null; pending_call_up: Club | null; current_date: string | null; has_country_catalog: boolean; attributes: Attribute[]; preferences: Preferences | null; squad_state: SquadState | null; pending_squad_state: SquadState | null; suspensions: Suspension[]; contract: Contract | null; contract_club: string | null; loan: Loan | null; release: Release | null; future_transfer: FutureTransfer | null; pending_transfer: FutureTransfer | null; can_schedule_transfer: boolean; can_create_loan: boolean; pending_new_loan: NewLoan | null; has_career_history: boolean; career_history_changes: CareerRow[] };
const nationalityLabels = ["Nacionalidade primária", "Nacionalidade secundária"];
const nameLabels = ["Primeiro nome", "Sobrenome", "Nome comum"];
type Page<T> = { items: T[]; total: number };
type ListKind = "clubs" | "players" | "roster";
type ListView = { kind: ListKind; query: string; start: number; club?: Club };
type View = ListView | { kind: "welcome" } | { kind: "detail"; id: number; from: ListView | "review" } | { kind: "review" };

const main = document.querySelector<HTMLElement>("#main")!;
const status = document.querySelector<HTMLElement>("#status")!;
const source = document.querySelector<HTMLElement>("#source")!;
const pending = document.querySelector<HTMLElement>("#pending")!;
const openButton = document.querySelector<HTMLButtonElement>("#open")!;
const navigation = document.querySelectorAll<HTMLButtonElement>("[data-nav]");
const replaceDialog = document.querySelector<HTMLDialogElement>("#replace-dialog")!;
const filters = [{ name: "Save do CM 01/02", extensions: ["sav"] }];
const pageSize = 50;

let active: SaveInfo | null = null;
let view: View = { kind: "welcome" };
let changes: PlayerProfile[] = [];
let busy = false;
let ticket = 0;
let timer: number | undefined;
let displayedClubs: Club[] = [];
let exported = "";
let preferenceDraft: (() => PreferenceIds | null) | undefined;

function escape(value: string): string {
  return value.replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[ch]!);
}

function notice(message: string, error = false): void {
  status.textContent = message;
  status.classList.toggle("error", error);
}

function syncChrome(): void {
  source.textContent = active?.name ?? "Nenhum save aberto";
  source.title = active?.path ?? "";
  openButton.disabled = busy;
  const category = view.kind === "detail"
    ? (typeof view.from === "string" ? view.from : view.from.kind)
    : view.kind;
  for (const button of navigation) {
    button.disabled = busy || !active;
    if (button.dataset.nav === (category === "roster" ? "clubs" : category)) {
      button.setAttribute("aria-current", "page");
    } else {
      button.removeAttribute("aria-current");
    }
  }
  pending.hidden = changes.length === 0;
  pending.textContent = changes.length === 1 ? "1 jogador com alterações" : `${changes.length} jogadores com alterações`;
}

function failure(error: unknown): void {
  notice(String(error), true);
}

function setupWindowControls(): void {
  if (!isTauri()) return;

  const appWindow = getCurrentWindow();
  const controls = document.querySelector<HTMLElement>(".window-controls")!;
  const minimize = document.querySelector<HTMLButtonElement>("#window-minimize")!;
  const maximize = document.querySelector<HTMLButtonElement>("#window-maximize")!;
  const close = document.querySelector<HTMLButtonElement>("#window-close")!;

  async function syncMaximized(): Promise<void> {
    const maximized = await appWindow.isMaximized();
    const label = maximized ? "Restaurar tamanho" : "Maximizar";
    maximize.toggleAttribute("data-maximized", maximized);
    maximize.setAttribute("aria-label", label);
    maximize.title = label;
  }

  minimize.addEventListener("click", () => void appWindow.minimize().catch(failure));
  maximize.addEventListener("click", () => void appWindow.toggleMaximize().catch(failure));
  close.addEventListener("click", () => void appWindow.close().catch(failure));
  void appWindow.onResized(() => void syncMaximized().catch(failure)).then(syncMaximized).catch(failure);
  controls.hidden = false;
}

async function work(action: () => Promise<void>): Promise<void> {
  if (busy) return;
  busy = true;
  syncChrome();
  try {
    await action();
  } catch (error) {
    failure(error);
  } finally {
    busy = false;
    syncChrome();
  }
}

function show(next: View, focus = true, focusPlayer?: number): void {
  window.clearTimeout(timer);
  preferenceDraft = undefined;
  view = next;
  ++ticket;
  syncChrome();
  switch (next.kind) {
    case "welcome":
      main.innerHTML = `
        <section class="welcome" aria-labelledby="welcome-heading">
          <div class="welcome-mark brand-mark" aria-hidden="true"></div>
          <h1 id="welcome-heading">Abra uma carreira</h1>
          <p>Selecione um arquivo .sav descompactado do Championship Manager 01/02.</p>
          <button type="button" class="button primary" data-action="open">Abrir save</button>
        </section>`;
      break;
    case "review":
      showReview();
      break;
    case "detail":
      void showDetail(next);
      break;
    default:
      showList(next, focusPlayer);
  }
  if (focus) main.focus();
}

function showList(list: ListView, focusPlayer?: number): void {
  const title = list.kind === "clubs" ? "Clubes" : (list.club?.name ?? "Jogadores");
  const label = list.kind === "clubs" ? "Buscar clube" : "Buscar jogador";
  main.innerHTML = `
    <section aria-labelledby="list-heading">
      ${list.kind === "roster" ? '<button class="back" type="button" data-action="back-clubs">‹ Clubes</button>' : ""}
      <h1 id="list-heading">${escape(title)}</h1>
      <div class="toolbar">
        <label for="search">${label}</label>
        <input type="search" id="search" placeholder="Digite um nome" value="${escape(list.query)}" autocomplete="off">
      </div>
      <div id="results" aria-busy="true">Carregando lista…</div>
    </section>`;
  void loadList(list, focusPlayer === undefined ? undefined : `[data-player="${focusPlayer}"]`);
}

async function loadList(list: ListView, focusSelector?: string): Promise<void> {
  const request = ++ticket;
  const results = main.querySelector<HTMLElement>("#results");
  if (!results) return;
  results.setAttribute("aria-busy", "true");
  try {
    const args = { query: list.query, start: list.start };
    const page = list.kind === "clubs"
      ? await invoke<Page<Club>>("find_clubs", args)
      : await invoke<Page<Player>>("find_players", { ...args, clubId: list.club?.id ?? null });
    if (request !== ticket) return;
    const isClubs = list.kind === "clubs";
    displayedClubs = isClubs ? page.items as Club[] : [];
    const rows = isClubs
      ? (page.items as Club[]).map((c) => `<tr><td><button class="row-link" type="button" data-club="${c.id}">${escape(c.name)}</button></td></tr>`).join("")
      : (page.items as Player[]).map((p) => playerRow(p, list.kind !== "roster")).join("");
    const columns = isClubs ? "<th scope=\"col\">Clube</th>" : `
      <th scope="col">Jogador</th>${list.kind === "roster" ? "" : '<th scope="col">Clube</th>'}
      <th scope="col" class="number"><abbr title="Habilidade atual">CA</abbr></th>
      <th scope="col" class="number"><abbr title="Potencial">PA</abbr></th>`;
    if (page.total === 0) {
      results.innerHTML = '<p class="empty">Nenhum resultado. Experimente outro nome.</p>';
    } else {
      results.innerHTML = `
        <div class="table-frame"><table><thead><tr>${columns}</tr></thead><tbody>${rows}</tbody></table></div>
        <div class="pager">
          <span aria-live="polite">${list.start + 1}–${list.start + page.items.length} de ${page.total.toLocaleString("pt-BR")}</span>
          <div class="actions">
            <button class="button" data-action="previous" type="button" ${list.start === 0 ? "disabled" : ""}>Anterior</button>
            <button class="button" data-action="next" type="button" ${list.start + pageSize >= page.total ? "disabled" : ""}>Próxima</button>
          </div>
        </div>`;
    }
    if (focusSelector) {
      const button = results.querySelector<HTMLButtonElement>(focusSelector);
      (button ?? results.querySelector("button:enabled"))?.focus();
    }
  } catch (error) {
    if (request === ticket) {
      results.textContent = "Falha ao consultar este save.";
      failure(error);
    }
  } finally {
    if (request === ticket) results.setAttribute("aria-busy", "false");
  }
}

function playerRow(p: Player, includeClub: boolean): string {
  const cell = (field: keyof Abilities) => {
    const changed = p.pending && p.pending[field] !== p[field];
    const value = changed ? `${p[field]} → ${p.pending![field]}` : p[field];
    return `<td class="number ${changed ? "pending" : ""}">${value}</td>`;
  };
  return `<tr>
    <td><button class="row-link" type="button" data-player="${p.id}">${escape(p.name)}</button></td>
    ${includeClub ? `<td>${escape(p.club ?? "—")}</td>` : ""}
    ${cell("ca")}${cell("pa")}
  </tr>`;
}

function showAttributeGroups(player: PlayerProfile): string {
  const groups = new Map<string, Attribute[]>();
  for (const field of player.attributes) {
    const group = groups.get(field.group);
    if (group) group.push(field);
    else groups.set(field.group, [field]);
  }
  return Array.from(groups, ([group, fields]) => `
    <details class="attribute-group">
      <summary>${escape(group)}${fields.some((field) => field.edited) ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
      ${player.editable && fields.some((field) => field.key === "left_foot") ? `
        <div class="foot-prefs actions" aria-label="Preferência de pé">
          <button type="button" class="button" data-foot="left">Preferir esquerdo</button>
          <button type="button" class="button" data-foot="right">Preferir direito</button>
          <button type="button" class="button" data-foot="both">Usar ambos</button>
        </div>` : ""}
      <div class="attribute-grid">${fields.map((field) => {
        const key = escape(field.key);
        return `<div class="ability-field attribute-field">
          <label for="attribute-${key}">${escape(field.label)}</label>
          <input id="attribute-${key}" data-attribute="${key}" type="number" step="1" required
            value="${field.value}" min="${Math.min(field.minimum, field.value)}" max="${Math.max(field.maximum, field.value)}"
            ${player.editable ? "" : "readonly"} aria-describedby="attribute-${key}-saved">
          <small id="attribute-${key}-saved">No save: ${field.original}${field.raw === null ? "" : ` · Interno: ${field.raw}`}${field.value !== field.original && !field.edited ? " · Pela CA ou posição" : ""}</small>
        </div>`;
      }).join("")}</div>
    </details>`).join("");
}

async function showDetail(detail: Extract<View, { kind: "detail" }>): Promise<void> {
  const request = ticket;
  main.innerHTML = '<p class="empty" role="status">Carregando ficha…</p>';
  try {
    const player = await invoke<PlayerProfile>("player", { id: detail.id });
    if (request !== ticket) return;
    const identity = player.pending_identity ?? player.identity;
    const date = identity.birth_date ?? "";
    const field = (key: keyof Abilities, label: string) => `
      <div class="ability-field">
        <label for="${key}">${label}</label>
        <input id="${key}" name="${key}" type="number" step="1" required value="${player.pending?.[key] ?? player[key]}" aria-describedby="${key}-saved" ${player.editable ? "" : "readonly"}>
        <small id="${key}-saved">Valor no save: ${player[key]}${player.pending && player.pending[key] !== player[key] ? " · Edição pendente" : ""}</small>
      </div>`;
    const primaryOnly = player.pending_international?.primary_only ?? player.international.primary_only;
    main.innerHTML = `
      <section class="profile-sheet" aria-labelledby="player-heading">
        <button type="button" class="back" data-action="back-detail">‹ Voltar</button>
        <h1 id="player-heading">${escape(player.name)}</h1>
        <p class="subtitle">${escape(player.club ?? "Sem clube")}</p>
        <nav class="profile-nav" aria-label="Seções da ficha">
          ${[
            ["profile-identity", "Identidade"], ["profile-national", "Seleção"], ["profile-attributes", "Atributos"],
            ...(player.squad_state ? [["profile-squad", "Elenco e condição"]] : []),
            ...(player.contract || player.loan || player.future_transfer || player.can_schedule_transfer || player.can_create_loan || player.release
              ? [["profile-contract", "Contrato"]] : []),
            ["profile-preferences", "Preferências"],
            ...(player.has_career_history ? [["player-history", "Histórico"]] : []),
          ].map(([id, label]) => `<button type="button" class="button" data-profile-section="${id}">${label}</button>`).join("")}
        </nav>
        <form id="player-profile" aria-labelledby="player-heading" novalidate>
          <section id="profile-identity" class="panel profile-section" aria-labelledby="profile-identity-heading">
          <h2 id="profile-identity-heading" tabindex="-1">Identidade</h2>
          ${player.editable ? `<p class="muted">${player.can_create_names.every(Boolean) ? "Digite um nome ou escolha uma sugestão do save." : "Digite para buscar nomes disponíveis neste save."}</p>` : ""}
          <div class="name-grid">${nameLabels.map((label, index) => {
            const original = player.names[index];
            const value = player.pending_names?.[index] ?? original;
            return `<div class="ability-field name-field">
              <label for="name-${index}">${label}</label>
              <input id="name-${index}" name="name-${index}" type="text" data-name-field="${index}"
                ${player.editable ? `list="names-${index}"` : "readonly"} value="${escape(value)}" aria-describedby="name-${index}-saved">
              <datalist id="names-${index}"></datalist>
              <small id="name-${index}-saved">No save: ${escape(original || "—")}${value !== original ? " · Edição pendente" : ""}${player.editable && !player.can_create_names[index] ? " · Use as sugestões" : ""}</small>
            </div>`;
          }).join("")}</div>
          <div class="name-grid">
            <div class="ability-field name-field">
              <label for="birth-date">Data de nascimento</label>
              <input id="birth-date" name="birth-date" type="date" value="${escape(date)}"
                ${player.editable && player.current_date ? `max="${escape(player.current_date)}"` : "readonly"} aria-describedby="birth-date-saved">
              <small id="birth-date-saved">No save: ${formatDate(player.identity.birth_date)}${identity.birth_date !== player.identity.birth_date ? " · Edição pendente" : ""}</small>
            </div>
            ${nationalityLabels.map((label, index) => {
              const original = player.identity.nationalities[index];
              const value = identity.nationalities[index];
              const editable = player.editable && player.has_country_catalog;
              return `<div class="ability-field name-field">
                <label for="nation-${index}">${label}</label>
                <input id="nation-${index}" name="nation-${index}" type="text" data-country-field="${index}"
                  ${editable ? `list="countries-${index}"` : "readonly"} value="${escape(value)}" aria-describedby="nation-${index}-saved">
                <datalist id="countries-${index}"></datalist>
                <small id="nation-${index}-saved">No save: ${escape(original || "—")}${value !== original ? " · Edição pendente" : ""}</small>
              </div>`;
            }).join("")}
          </div>
          </section>
          <section id="profile-national" class="panel profile-section" aria-labelledby="profile-national-heading">
          <h2 id="profile-national-heading" tabindex="-1">Seleção</h2>
          ${player.call_up ? `<p class="muted">${player.call_up.status === "selected"
            ? `Convocação atual · ${escape(player.call_up.team)} · ${escape(player.call_up.squad)}`
            : "Sem convocação atual"}</p>` : ""}
          ${player.call_up_editor ? `
            <div class="ability-field">
              <label for="call-up-team">Elenco da seleção</label>
              <div class="actions">
                <select id="call-up-team">
                  ${[{ id: -1, name: "Sem convocação" }, ...player.call_up_editor.options].map(({ id, name }) =>
                    `<option value="${id}" ${id === (player.pending_call_up?.id ?? player.call_up_editor?.current) ? "selected" : ""}>${escape(name)}</option>`
                  ).join("")}
                </select>
                <button type="button" class="button" data-action="stage-call-up">Preparar convocação</button>
              </div>
            </div>` : ""}
          <div class="ability-grid">${internationalFields.map(([key, label]) => {
            const original = player.international[key];
            const value = player.pending_international?.[key] ?? original;
            return `<div class="ability-field">
              <label for="international-${key}">${label}</label>
              <input id="international-${key}" name="international-${key}" type="number" min="0" max="255" step="1"
                required value="${value}" aria-describedby="international-${key}-saved" ${player.editable ? "" : "readonly"}>
              <small id="international-${key}-saved">No save: ${original}${value !== original ? " · Edição pendente" : ""}</small>
            </div>`;
          }).join("")}</div>
          ${primaryOnly === null ? "" : `<div class="ability-field">
            <label><input id="international-primary-only" name="international-primary-only" type="checkbox"
              ${primaryOnly ? "checked" : ""} ${player.editable ? "" : "disabled"} aria-describedby="international-primary-only-saved">
              ${eligibilityLabel}</label>
            <small id="international-primary-only-saved">No save: ${player.international.primary_only ? "Sim" : "Não"}${primaryOnly !== player.international.primary_only ? " · Edição pendente" : ""}</small>
          </div>`}
          </section>
          <section id="profile-attributes" class="panel profile-section" aria-labelledby="profile-attributes-heading">
          <h2 id="profile-attributes-heading" tabindex="-1">Atributos</h2>
          <div class="ability-grid">${field("ca", "Habilidade atual (CA)")}${field("pa", "Potencial (PA)")}</div>
          ${player.editable ? `<p class="muted">CA e PA editáveis de 1 a 200. A CA e a aptidão como goleiro influenciam a escala exibida de alguns atributos.</p>` : ""}
          ${showAttributeGroups(player)}
          </section>
          ${player.squad_state ? `<section id="profile-squad" class="panel profile-section" aria-label="Elenco e condição">
            <div data-section-error></div>
            ${showSquad(player.squad_state, player.pending_squad_state, player.editable, player.suspensions, player.loan ? escape(player.contract_club ?? "") : "")}
          </section>` : ""}
          ${player.contract || player.loan || player.future_transfer || player.can_schedule_transfer || player.can_create_loan || player.release ? `
          <section id="profile-contract" class="panel profile-section" aria-labelledby="profile-contract-heading">
          <h2 id="profile-contract-heading" tabindex="-1">Contrato e movimentações</h2>
          <div data-section-error></div>
          ${showContract(player.contract, player.editable, escape(player.contract_club ?? ""))}
          ${showLoan(player.loan, player.editable, escape(player.loan?.club ?? ""), escape(player.contract_club ?? ""))}
          ${showFutureTransfer(player.future_transfer, escape(player.future_transfer?.club ?? ""))}
          ${player.can_schedule_transfer ? showTransferEditor(player.pending_transfer, escape(player.pending_transfer?.club ?? "")) : ""}
          ${player.can_create_loan ? showNewLoanEditor(player.pending_new_loan, escape(player.pending_new_loan?.club ?? "")) : ""}
          ${showRelease(player.release)}
          </section>` : ""}
          <details id="profile-preferences" class="panel profile-section attribute-group">
            <summary>Preferências${player.preferences?.pending ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
            <div data-section-error></div>
            <div class="preference-editor"></div>
          </details>
          <div data-form-error></div>
          ${player.editable ? `
          <div class="actions"><button type="submit" class="button primary">Preparar alteração</button></div>`
          : '<p class="muted">Este registro tem mais de um vínculo de jogador no save. A edição está indisponível.</p>'}
        </form>
        ${player.has_career_history ? `
        <details id="player-history" class="panel attribute-group">
          <summary>Histórico de carreira${player.career_history_changes.length ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
          <form id="history-profile" novalidate>
            <div class="career-history"></div>
            <div data-form-error></div>
            <div class="actions"><button type="submit" class="button primary" disabled>Preparar alterações do histórico</button></div>
          </form>
        </details>` : ""}
      </section>`;
    preferenceDraft = mountPreferences(main.querySelector(".preference-editor")!, player.preferences, escape);
    const form = main.querySelector<HTMLFormElement>("#player-profile")!;
    wireContract(form);
    wireTransfers(form);
    form.addEventListener("input", () => clearProfileErrors(form));
    const callUpSelect = main.querySelector<HTMLSelectElement>("#call-up-team");
    main.querySelector('[data-action="stage-call-up"]')?.addEventListener("click", () => void work(async () => {
      try {
        changes = await invoke<PlayerProfile[]>("stage_call_up", { id: player.id, team: Number(callUpSelect?.value) });
      } catch (error) {
        showProfileError(form, error, "call-up-team");
        return;
      }
      notice("Convocação atualizada para revisão");
      show({ kind: "review" });
    }));
    const caps = main.querySelector<HTMLInputElement>("#international-caps")!;
    const goals = main.querySelector<HTMLInputElement>("#international-goals")!;
    const validateInternational = () => {
      const changed = caps.valueAsNumber !== player.international.caps || goals.valueAsNumber !== player.international.goals;
      goals.setCustomValidity(changed && caps.valueAsNumber === 0 && goals.valueAsNumber > 0
        ? "Informe pelo menos uma partida pela seleção para registrar gols." : "");
    };
    caps.addEventListener("input", validateInternational);
    goals.addEventListener("input", validateInternational);
    const history = main.querySelector<HTMLDetailsElement>("#player-history");
    if (history) mountCareerHistory(history, player.id, escape, (entries) => void work(async () => {
      try {
        changes = await invoke<PlayerProfile[]>("stage_career_history", { id: player.id, changes: entries });
      } catch (error) {
        showProfileError(history.querySelector("form")!, error);
        return;
      }
      notice("Histórico atualizado para revisão");
      show({ kind: "review" });
    }));
  } catch (error) {
    if (request !== ticket) return;
    main.innerHTML = '<button type="button" class="back" data-action="back-detail">‹ Voltar</button><p class="empty">Ficha indisponível.</p>';
    failure(error);
  }
}

function formatDate(date: string | null): string {
  return date ? date.split("-").reverse().join("/") : "—";
}

type ReviewValue = string | number | null;
type ReviewEntry = readonly [string, ReviewValue, ReviewValue, string?];

function reviewEntries(p: PlayerProfile): ReviewEntry[] {
  const originalEligibility = p.international.primary_only;
  const pendingEligibility = p.pending_international?.primary_only;
  return [
    ...nameLabels.map((label, index) => [label, p.names[index], p.pending_names?.[index] ?? p.names[index], `name:${index}`] as const),
    ["Data de nascimento", formatDate(p.identity.birth_date), formatDate((p.pending_identity ?? p.identity).birth_date), "birth"],
    ...nationalityLabels.map((label, index) => [label, p.identity.nationalities[index], (p.pending_identity ?? p.identity).nationalities[index], `nation:${index}`] as const),
    ...internationalFields.map(([key, label]) => [label, p.international[key], p.pending_international?.[key] ?? p.international[key], `international:${key}`] as const),
    ...(originalEligibility !== null && pendingEligibility != null
      ? [[eligibilityLabel, originalEligibility ? "Sim" : "Não", pendingEligibility ? "Sim" : "Não", "international:primary_only"] as const] : []),
    ...(p.pending_call_up ? [["Convocação", p.call_up?.status === "selected" ? `${p.call_up.team} — ${p.call_up.squad}` : "Sem convocação", p.pending_call_up.name, "call_up"] as const] : []),
    ["Habilidade atual (CA)", p.ca, p.pending?.ca ?? p.ca, "ability:ca"],
    ["Potencial (PA)", p.pa, p.pending?.pa ?? p.pa, "ability:pa"],
    ...p.attributes.filter((field) => field.edited).map((field) => field.original === field.value
      ? [`${field.label} (interno)`, field.original_raw, field.raw, `attribute:${field.key}`] as const
      : [field.label, field.original, field.value, `attribute:${field.key}`] as const),
    ...preferenceChanges(p.preferences),
    ...squadChanges(p.squad_state, p.pending_squad_state),
    ...suspensionChanges(p.suspensions),
    ...contractChanges(p.contract),
    ...loanChanges(p.loan),
    ...releaseChanges(p.release),
    ...transferChanges(p.pending_transfer, p.club),
    ...newLoanChanges(p.pending_new_loan, p.club),
    ...historyChanges(p.career_history_changes),
  ] satisfies ReviewEntry[];
}

function reviewGroup(key: string | undefined): string | undefined {
  if (key?.startsWith("nation:")) return "nations";
  if (key?.startsWith("contract:clause") || key === "contract:fee") return "contract:clauses";
  if (key?.startsWith("preference:")) return `preferences:${key.split(":")[1]}`;
}

function showReview(): void {
  const rows = changes.flatMap((p) => {
    const entries = reviewEntries(p).filter(([, before, after]) => before !== after);
    const groups = new Map<string, number>();
    for (const [, , , key] of entries) {
      const group = reviewGroup(key);
      if (group) groups.set(group, (groups.get(group) ?? 0) + 1);
    }
    const undo = (key: string, label: string, title: string) => `<button class="row-link" type="button" data-undo="${escape(key)}"
      data-owner="${p.id}" aria-label="${escape(`${title} · ${p.name}`)}">${label}</button>`;
    return entries.map(([label, before, after, key]) => {
      const group = reviewGroup(key);
      let groupButton = "";
      if (group && (groups.get(group) ?? 0) > 1) {
        groups.delete(group);
        const groupLabel = group === "nations" ? "Desfazer nacionalidades"
          : group === "contract:clauses" ? "Desfazer cláusulas e valor" : "Desfazer lista";
        groupButton = undo(group, groupLabel, groupLabel);
      }
      const action = key === "transfer" ? "Desfazer transferência" : key === "new_loan" ? "Desfazer empréstimo" : "Desfazer";
      return `<tr><td><button class="row-link" type="button" data-player="${p.id}">${escape(p.name)}</button></td>
        <td>${escape(label)}</td><td class="number">${escape(String(before ?? "") || "—")}</td><td class="number pending">${escape(String(after ?? "") || "—")}</td>
        <td class="review-undo"><div class="undo-actions">${key ? undo(key, action, `${action} · ${label}`) : ""}${groupButton}</div></td></tr>`;
    });
  }).join("");
  main.innerHTML = `
    <section aria-labelledby="review-heading">
      <h1 id="review-heading">Revisar alterações</h1>
      ${exported ? `<p class="exported">Cópia exportada <strong>${escape(exported)}</strong></p>` : ""}
      ${rows ? `
        <div class="table-frame"><table><thead><tr><th scope="col">Jogador</th><th scope="col">Campo</th>
          <th scope="col" class="number">No save</th><th scope="col" class="number">Novo</th><th scope="col">Ações</th></tr></thead><tbody>${rows}</tbody></table></div>
        <div class="actions review-actions">
          <button class="button" type="button" data-action="discard">Descartar alterações</button>
          <button class="button primary" type="button" data-action="export">Exportar cópia</button>
        </div>` : '<p class="empty">Nenhuma alteração pendente.</p>'}
    </section>`;
}

function replaceChoice(): Promise<string> {
  return new Promise((resolve) => {
    replaceDialog.returnValue = "cancel";
    replaceDialog.addEventListener("close", () => resolve(replaceDialog.returnValue), { once: true });
    replaceDialog.showModal();
  });
}

async function exportCopy(): Promise<boolean> {
  const defaultPath = active!.path.replace(/(?:\.sav)?$/i, "-editado.sav");
  const path = await save({ title: "Exportar cópia do save", defaultPath, filters });
  if (!path) return false;
  notice("Exportando e verificando a cópia…");
  await invoke("export_save", { path });
  changes = [];
  exported = path;
  notice("Cópia exportada");
  show({ kind: "review" });
  return true;
}

async function openSave(): Promise<void> {
  await work(async () => {
    const path = await open({ title: "Abrir save do CM 01/02", multiple: false, directory: false, filters });
    if (typeof path !== "string") return;
    if (changes.length) {
      const choice = await replaceChoice();
      if (choice === "cancel" || (choice === "export" && !(await exportCopy()))) return;
    }
    notice("Lendo save…");
    active = await invoke<SaveInfo>("open_save", { path });
    changes = [];
    exported = "";
    clubs = { kind: "clubs", query: "", start: 0 };
    players = { kind: "players", query: "", start: 0 };
    notice("Save aberto");
    show(clubs);
  });
}

let clubs: ListView = { kind: "clubs", query: "", start: 0 };
let players: ListView = { kind: "players", query: "", start: 0 };

openButton.addEventListener("click", () => void openSave());
for (const button of navigation) {
  button.addEventListener("click", () => {
    if (button.dataset.nav === "clubs") show(clubs);
    if (button.dataset.nav === "players") show(players);
    if (button.dataset.nav === "review") show({ kind: "review" });
  });
}

main.addEventListener("input", (event) => {
  if (!(event.target instanceof HTMLInputElement) || event.target.id !== "search" || !("query" in view)) return;
  view.query = event.target.value;
  view.start = 0;
  const list = view;
  ++ticket;
  main.querySelector("#results")?.setAttribute("aria-busy", "true");
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void loadList(list), 140);
});

let nameTimer = 0;
main.addEventListener("input", (event) => {
  const input = event.target;
  if (!(input instanceof HTMLInputElement)) return;
  const nameField = input.dataset.nameField;
  const countryField = input.dataset.countryField;
  if (nameField === undefined && countryField === undefined) return;
  const list = main.querySelector(countryField === undefined ? `#names-${nameField}` : `#countries-${countryField}`);
  const query = input.value.trim();
  window.clearTimeout(nameTimer);
  list?.replaceChildren();
  if (!list || query.length < 2) return;
  nameTimer = window.setTimeout(async () => {
    try {
      const page = countryField === undefined
        ? await invoke<Page<string>>("find_names", { field: Number(nameField), query, start: 0 })
        : await invoke<Page<string>>("find_countries", { query, start: 0 });
      if (!input.isConnected || input.value.trim() !== query) return;
      list.replaceChildren(...page.items.map((name) => new Option(name, name)));
    } catch (error) {
      if (input.isConnected && input.value.trim() === query) failure(error);
    }
  }, 140);
});

main.addEventListener("submit", (event) => {
  if (!(event.target instanceof HTMLFormElement) || event.target.id !== "player-profile" || view.kind !== "detail") return;
  event.preventDefault();
  const form = event.target;
  if (!validateProfileForm(form)) return;
  const detail = view;
  const preferences = preferenceDraft?.() ?? null;
  const data = new FormData(event.target);
  const contract = readContract(data);
  const trialEnd = data.get("trial-end");
  const transfer = readTransfer(data);
  const loanEnd = data.get("loan-end");
  const loanRecall = data.has("loan-recall");
  const newLoan = readNewLoan(data);
  const compensation = data.get("release-compensation");
  const releaseCompensation = compensation ? Number(compensation) : null;
  const squadState = data.has("squad-morale") ? readSquad(data) : null;
  const suspensions = [...event.target.querySelectorAll<HTMLInputElement>("[data-suspension]")]
    .filter((input) => input.valueAsNumber !== Number(input.dataset.original))
    .map((input) => [Number(input.dataset.suspension), input.valueAsNumber]);
  const attributes = [...event.target.querySelectorAll<HTMLInputElement>("[data-attribute]")]
    .filter((input) => input.value !== input.defaultValue)
    .map((input) => ({ key: input.dataset.attribute, value: input.valueAsNumber }));
  const ca = Number(data.get("ca"));
  const pa = Number(data.get("pa"));
  const invalidAbility = ([["ca", ca], ["pa", pa]] as const).find(([, value]) => !Number.isInteger(value) || value < -32768 || value > 32767);
  if (invalidAbility) {
    showProfileError(form, "Informe um número inteiro válido.", invalidAbility[0]);
    return;
  }
  void work(async () => {
    const names = nameLabels.map((_, index) => String(data.get(`name-${index}`) ?? ""));
    const birthDate = String(data.get("birth-date") ?? "");
    const nationalities = nationalityLabels.map((_, index) => String(data.get(`nation-${index}`) ?? ""));
    const restriction = form.querySelector<HTMLInputElement>("#international-primary-only");
    const international = { caps: Number(data.get("international-caps")), goals: Number(data.get("international-goals")), primary_only: restriction?.checked ?? null };
    try {
      changes = await invoke<PlayerProfile[]>("stage_player", {
        id: detail.id, profile: { ca, pa, names, birthDate, nationalities, international, attributes, preferences, squadState, suspensions, contract, trialEnd, loanEnd, loanRecall, releaseCompensation, transfer, newLoan },
      });
    } catch (error) {
      showProfileError(form, error);
      return;
    }
    notice("Alterações atualizadas");
    show({ kind: "review" });
  });
});

main.addEventListener("click", (event) => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
  if (!button || busy || button.closest('[aria-busy="true"]')) return;
  if (button.dataset.profileSection && view.kind === "detail") {
    const section = document.getElementById(button.dataset.profileSection);
    const target = section?.querySelector<HTMLElement>("h2, summary");
    if (section && target) {
      revealProfileTarget(target);
      section.scrollIntoView({ block: "start" });
    }
    return;
  }
  if (button.dataset.undo && view.kind === "review") {
    const previous = [...main.querySelectorAll<HTMLButtonElement>("[data-undo]")].indexOf(button);
    void work(async () => {
      main.querySelector(".undo-error")?.remove();
      try {
        changes = await invoke<PlayerProfile[]>("undo_field", { id: Number(button.dataset.owner), field: button.dataset.undo });
      } catch (error) {
        const message = document.createElement("p");
        message.className = "undo-error";
        message.setAttribute("role", "alert");
        message.textContent = String(error);
        button.closest("td")?.append(message);
        return;
      }
      notice("Alteração desfeita");
      show({ kind: "review" });
      const actions = main.querySelectorAll<HTMLButtonElement>("[data-undo]");
      actions[Math.min(previous, actions.length - 1)]?.focus();
    });
    return;
  }
  if (button.dataset.foot && view.kind === "detail") {
    const left = main.querySelector<HTMLInputElement>("#attribute-left_foot");
    const right = main.querySelector<HTMLInputElement>("#attribute-right_foot");
    if (left && right) {
      left.value = button.dataset.foot === "right" ? "1" : "20";
      right.value = button.dataset.foot === "left" ? "1" : "20";
    }
    return;
  }
  if (button.dataset.club !== undefined && view.kind === "clubs") {
    const club = displayedClubs.find((item) => item.id === Number(button.dataset.club));
    if (club) show({ kind: "roster", query: "", start: 0, club });
    return;
  }
  if (button.dataset.player !== undefined && view.kind !== "welcome" && view.kind !== "detail") {
    show({ kind: "detail", id: Number(button.dataset.player), from: view.kind === "review" ? "review" : view });
    return;
  }
  switch (button.dataset.action) {
    case "open": void openSave(); break;
    case "back-clubs": show(clubs); break;
    case "back-detail":
      if (view.kind === "detail") {
        const { id, from } = view;
        show(from === "review" ? { kind: "review" } : from, true, id);
        if (from === "review") main.querySelector<HTMLButtonElement>(`[data-player="${id}"]`)?.focus();
      }
      break;
    case "next":
    case "previous":
      if ("query" in view) {
        window.clearTimeout(timer);
        view.start = Math.max(0, view.start + (button.dataset.action === "next" ? pageSize : -pageSize));
        void loadList(view, `[data-action="${button.dataset.action}"]:enabled`);
      }
      break;
    case "discard":
      void work(async () => {
        await invoke("discard_changes");
        changes = [];
        notice("Alterações descartadas");
        show({ kind: "review" });
      });
      break;
    case "export": void work(async () => { await exportCopy(); }); break;
  }
});

setupWindowControls();
show(view, false);
