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
export type Loan = LoanPermissions & { club: string; starts_on: string; ends_on: string; pending_end: string | null; editable: boolean; early_return_on: string | null; return_scheduled: boolean; pending_return: boolean; wage_share: number | null };
export type NewLoan = LoanPermissions & { club: string; club_id: number; end: string; wage_share: number };
export type Release = { queued: boolean; pending_compensation: number | null };
export type FutureTransfer = { club_id: number; club: string; date: string; fee: number; wage: number | null; contract_end: string | null };

const bonuses = ["Bônus por gol", "Bônus por assistência", "Bônus por jogo sem sofrer gol"];
const clauses = ["Rescisão por não acesso", "Valor mínimo de rescisão", "Rescisão por falta de jogos", "Rescisão por rebaixamento"];
const currency = new Intl.NumberFormat("pt-BR", { style: "currency", currency: "GBP", maximumFractionDigits: 0 });
const money = (value: number, bonus = false) => bonus && value === -1 ? "Sem bônus" : currency.format(value);
const dateLabel = (value: string | null) => value?.split("-").reverse().join("/") ?? "—";
const typeLabel = (partTime: boolean) => partTime ? "Tempo parcial" : "Tempo integral";
const durationLabel = (rolling: boolean) => rolling ? "Sem prazo fixo" : "Prazo fixo";
const pendingLabel = (changed: boolean) => changed ? " · Edição pendente" : "";
const loanPermissionLabel = (allowed: boolean) => allowed ? "Permitido no empréstimo" : "Restrito no empréstimo";

export function showContract(contract: Contract | null, editable: boolean, clubLabel: string): string {
  if (!contract) return "";
  const { original, pending, dates_editable: datesEditable } = contract;
  const terms = pending ?? original;
  if (original.trial) {
    const canEdit = editable && datesEditable;
    return `<details class="attribute-group contract-editor">
      <summary>Período de teste${clubLabel ? ` · ${clubLabel}` : ""}${pending ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
      <div class="squad-grid">
        <div><strong>Início do teste</strong><p>${dateLabel(terms.starts_on)}</p></div>
        <div class="ability-field">
          <label for="trial-end">Término do teste</label>
          <input id="trial-end" type="date" ${canEdit ? 'name="trial-end" required' : "readonly"}
            value="${terms.ends_on ?? ""}" aria-describedby="trial-end-saved">
          <small id="trial-end-saved">No save: ${dateLabel(original.ends_on)}${pendingLabel(terms.ends_on !== original.ends_on)}</small>
        </div>
      </div>
    </details>`;
  }
  const durationEditable = editable && contract.duration_editable;
  const numberField = (key: string, label: string, value: number, previous: number, bonus = false, readOnly = false) => {
    const id = `contract-${key}`;
    return `<div class="ability-field">
      <label for="${id}">${label}</label>
      <input id="${id}" name="${id}" type="number" step="1" value="${bonus && value === -1 ? "" : value}"
        ${editable && !readOnly ? "" : "readonly"} ${bonus ? "" : "required"} aria-describedby="${id}-saved">
      <small id="${id}-saved">No save: ${money(previous, bonus)}${pendingLabel(value !== previous)}</small>
    </div>`;
  };
  return `<details class="attribute-group contract-editor">
    <summary>Contrato${clubLabel ? ` · ${clubLabel}` : ""}${pending ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
    <div class="squad-grid">
      <div class="ability-field">
        <label for="contract-type">Jornada</label>
        <select id="contract-type" name="contract-type" ${editable ? "" : "disabled"} aria-describedby="contract-type-saved">
          <option value="full" ${terms.part_time ? "" : "selected"}>Tempo integral</option>
          <option value="part" ${terms.part_time ? "selected" : ""}>Tempo parcial</option>
        </select>
        <small id="contract-type-saved">No save: ${typeLabel(original.part_time)}${pendingLabel(terms.part_time !== original.part_time)}</small>
      </div>
      <div class="ability-field">
        <label for="contract-duration">Vigência</label>
        <select id="contract-duration" ${durationEditable ? 'name="contract-duration"' : "disabled"} aria-describedby="contract-duration-saved">
          <option value="fixed" ${!terms.rolling ? "selected" : ""}>Prazo fixo</option>
          <option value="rolling" ${terms.rolling ? "selected" : ""}>Sem prazo fixo</option>
        </select>
        ${durationEditable ? "" : `<input type="hidden" name="contract-duration" value="${terms.rolling ? "rolling" : "fixed"}">`}
        <small id="contract-duration-saved">No save: ${durationLabel(original.rolling)}${pendingLabel(terms.rolling !== original.rolling)}</small>
      </div>
      ${numberField("wage", "Salário semanal (£)", terms.wage, original.wage)}
      ${(["starts_on", "ends_on"] as const).map((key) => {
        const id = `contract-${key}`;
        return `<div class="ability-field">
          <label for="${id}">${key === "starts_on" ? "Início do contrato" : "Data final de referência"}</label>
          <input id="${id}" name="${id}" type="date" value="${terms[key] ?? ""}" ${editable && datesEditable ? "required" : "readonly"} aria-describedby="${id}-saved">
          <small id="${id}-saved">No save: ${dateLabel(original[key])}${pendingLabel(terms[key] !== original[key])}</small>
        </div>`;
      }).join("")}
    </div>
    <h3>Bônus</h3>
    <div class="squad-grid">${bonuses.map((label, index) => numberField(`bonus-${index}`, `${label} (£)`, terms.bonuses[index], original.bonuses[index], true)).join("")}</div>
    ${editable ? '<p class="muted">Deixe um bônus em branco para removê-lo.</p>' : ""}
    <fieldset class="contract-clauses">
      <legend>Cláusulas</legend>
      ${clauses.map((label, index) => `<label>
        <input id="contract-clause-${index}" name="contract-clause-${index}" type="checkbox" data-clause ${terms.clauses[index] ? "checked" : ""} ${editable ? "" : "disabled"}>
        ${label}${terms.clauses[index] !== original.clauses[index] ? ' <span class="pending">· Edição pendente</span>' : ""}
      </label>`).join("")}
    </fieldset>
    <div class="squad-grid">${numberField("release_fee", "Valor de rescisão (£)", terms.release_fee, original.release_fee, false, !terms.clauses.some(Boolean))}</div>
    <input type="hidden" name="contract-original-fee" value="${original.release_fee}">
  </details>`;
}

export function showLoan(loan: Loan | null, editable: boolean, club: string, parent: string): string {
  if (!loan) return "";
  const canEdit = editable && loan.editable;
  return `<details class="attribute-group contract-editor">
    <summary>Empréstimo · ${club}${loan.pending_end ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
    ${parent ? `<p>Clube de origem: ${parent}</p>` : ""}
    <div class="squad-grid">
      <div>Início do empréstimo <div>${dateLabel(loan.starts_on)}</div></div>
      <div class="ability-field">
        <label for="loan-end">Término do empréstimo</label>
        <input id="loan-end" ${canEdit ? 'name="loan-end" required' : "readonly"} ${loan.pending_return ? "disabled" : ""} type="date"
          value="${loan.pending_end ?? loan.ends_on}" data-manual-end="${loan.pending_return ? loan.ends_on : loan.pending_end ?? loan.ends_on}" aria-describedby="loan-end-saved">
        <small id="loan-end-saved">No save: ${dateLabel(loan.ends_on)}${pendingLabel(loan.pending_end !== null)}</small>
      </div>
      ${loan.wage_share === null ? "" : `<div>Contribuição semanal do destino <div>${money(loan.wage_share)}</div></div>`}
      <div>Jogos de copa <div>${loanPermissionLabel(loan.allow_cup_matches)}</div></div>
      <div>Jogos contra o clube de origem <div>${loanPermissionLabel(loan.allow_parent_matches)}</div></div>
    </div>
    ${canEdit && loan.early_return_on ? `<label><input id="loan-recall" name="loan-recall" type="checkbox"
      data-return-on="${loan.early_return_on}" ${loan.pending_return ? "checked" : ""}> Solicitar retorno no próximo dia da carreira</label>` : ""}
    ${loan.return_scheduled ? '<p>O save já tem um retorno antecipado agendado.</p>' :
      canEdit ? '<p class="muted">O CM processa o retorno ao clube de origem na data indicada.</p>' : ""}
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
      end.value = recall.checked ? recall.dataset.returnOn ?? manual : manual;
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
    <summary>Dispensa${release.pending_compensation !== null ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
    ${release.queued ? '<p>O save já tem uma dispensa agendada para este jogador.</p>' : `<div class="squad-grid">
      <div class="ability-field">
        <label for="release-compensation">Indenização paga pelo clube (£)</label>
        <input id="release-compensation" name="release-compensation" type="number" step="1" min="0" max="2147483647"
          value="${release.pending_compensation ?? ""}" aria-describedby="release-instructions">
        <small id="release-instructions">Preencha para agendar a dispensa ou deixe em branco para removê-la da revisão. O CM processa a dispensa ao avançar a carreira e a direção pode vetá-la.</small>
      </div>
    </div>`}
  </details>`;
}

export function releaseChanges(release: Release | null) {
  const amount = release?.pending_compensation;
  return amount == null ? [] : [["Dispensa ao avançar a carreira", "Com clube", `Se aprovada, sem clube · indenização de ${money(amount)}`, "release"] as const];
}

export function showFutureTransfer(transfer: FutureTransfer | null, club: string): string {
  if (!transfer) return "";
  return `<details class="attribute-group contract-editor">
    <summary>Transferência acertada · ${club}</summary>
    <dl class="squad-grid">
      <div><dt>Data da transferência</dt><dd>${dateLabel(transfer.date)}</dd></div>
      <div><dt>Valor inicial</dt><dd>${transfer.fee < 0 ? "—" : money(transfer.fee)}</dd></div>
      ${transfer.wage == null ? "" : `<div><dt>Novo salário semanal</dt><dd>${money(transfer.wage)}</dd></div>`}
      ${transfer.contract_end == null ? "" : `<div><dt>Término do novo contrato</dt><dd>${dateLabel(transfer.contract_end)}</dd></div>`}
    </dl>
  </details>`;
}

export function showTransferEditor(pending: FutureTransfer | null, name: string): string {
  const number = (key: string, label: string, value: number | null | undefined, max: number) =>
    `<div class="ability-field"><label for="transfer-${key}">${label}</label>
      <input id="transfer-${key}" name="transfer-${key}" type="number" step="1" min="0" max="${max}" value="${value ?? ""}" required></div>`;
  return `<details class="attribute-group contract-editor">
    <summary>Transferência${pending ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
    <label><input name="transfer-enabled" type="checkbox"${pending ? " checked" : ""}> Agendar transferência</label>
    <fieldset id="transfer-fields" class="contract-clauses"${pending ? "" : " disabled"}>
      <legend>Destino e novo contrato</legend>
      <div class="squad-grid">
        <div class="ability-field"><label for="transfer-query">Buscar clube de destino</label>
          <input id="transfer-query" type="search" autocomplete="off" aria-describedby="transfer-search-status">
          <small id="transfer-search-status" role="status">Digite pelo menos dois caracteres.</small></div>
        <div class="ability-field"><label for="transfer-club">Clube de destino</label>
          <select id="transfer-club" name="transfer-club" required><option value="">Selecione um clube</option>
          ${pending ? `<option value="${pending.club_id}" selected>${name}</option>` : ""}</select></div>
        <div class="ability-field"><label for="transfer-date">Data da transferência</label>
          <input id="transfer-date" name="transfer-date" type="date" required value="${pending?.date ?? ""}"></div>
        <div class="ability-field"><label for="transfer-end">Término do novo contrato</label>
          <input id="transfer-end" name="transfer-end" type="date" required value="${pending?.contract_end ?? ""}"></div>
        ${number("fee", "Valor inicial (£)", pending?.fee, 2147483647)}
        ${number("wage", "Novo salário semanal (£)", pending?.wage, 41297762)}
      </div>
      <p class="muted">Na data agendada, o CM avalia o negócio e decide sobre a licença de trabalho, se exigida. O novo contrato é de tempo integral.</p>
    </fieldset>
  </details>`;
}

function wireMovement(form: HTMLFormElement, prefix: string): void {
  const fields = form.querySelector<HTMLFieldSetElement>(`#${prefix}-fields`);
  if (!fields) return;
  const enabled = form.querySelector<HTMLInputElement>(`[name="${prefix}-enabled"]`)!;
  const input = fields.querySelector<HTMLInputElement>(`#${prefix}-query`)!;
  const clubs = fields.querySelector<HTMLSelectElement>(`#${prefix}-club`)!;
  const status = fields.querySelector<HTMLElement>(`#${prefix}-search-status`)!;
  enabled.addEventListener("change", () => { fields.disabled = !enabled.checked; });
  fields.addEventListener("invalid", () => { fields.closest("details")!.open = true; }, true);
  let request = 0;
  let timer: number | undefined;
  input.addEventListener("input", () => {
    const query = input.value.trim();
    const latest = ++request;
    window.clearTimeout(timer);
    if (query.length < 2) {
      status.textContent = "Digite pelo menos dois caracteres.";
      return;
    }
    status.textContent = "Buscando clubes…";
    timer = window.setTimeout(async () => {
      try {
        const page = await invoke<{ items: { id: number; name: string }[]; total: number }>("find_clubs", { query, start: 0 });
        if (latest !== request || !input.isConnected) return;
        const selected = clubs.selectedOptions[0];
        const id = selected?.value;
        clubs.replaceChildren(new Option("Selecione um clube", ""));
        if (id && !page.items.some((club) => String(club.id) === id)) clubs.add(selected);
        for (const club of page.items) clubs.add(new Option(`${club.name} · #${club.id}`, String(club.id)));
        clubs.value = id ?? "";
        status.textContent = page.total === 0 ? "Nenhum clube encontrado." :
          page.total > page.items.length ? "Refine a busca para ver outros clubes." : "Selecione o clube de destino.";
      } catch (error) {
        if (latest === request && input.isConnected) status.textContent = String(error);
      }
    }, 160);
  });
}

export function wireTransfers(form: HTMLFormElement): void {
  wireMovement(form, "transfer");
  wireMovement(form, "new-loan");
}

export function showNewLoanEditor(pending: NewLoan | null, name: string): string {
  return `<details class="attribute-group contract-editor">
    <summary>Novo empréstimo${pending ? ' <span class="pending">· Edição pendente</span>' : ""}</summary>
    <label><input name="new-loan-enabled" type="checkbox"${pending ? " checked" : ""}> Emprestar jogador</label>
    <fieldset id="new-loan-fields" class="contract-clauses"${pending ? "" : " disabled"}>
      <legend>Destino e condições</legend>
      <div class="squad-grid">
        <div class="ability-field"><label for="new-loan-query">Buscar clube de destino</label>
          <input id="new-loan-query" type="search" autocomplete="off" aria-describedby="new-loan-search-status">
          <small id="new-loan-search-status" role="status">Digite pelo menos dois caracteres.</small></div>
        <div class="ability-field"><label for="new-loan-club">Clube de destino</label>
          <select id="new-loan-club" name="new-loan-club" required><option value="">Selecione um clube</option>
          ${pending ? `<option value="${pending.club_id}" selected>${name}</option>` : ""}</select></div>
        <div class="ability-field"><label for="new-loan-end">Término do empréstimo</label>
          <input id="new-loan-end" name="new-loan-end" type="date" required value="${pending?.end ?? ""}"></div>
        <div class="ability-field"><label for="new-loan-wage">Contribuição semanal do destino (£)</label>
          <input id="new-loan-wage" name="new-loan-wage" type="number" step="1" min="0" max="41297762" required value="${pending?.wage_share ?? 0}"></div>
      </div>
      <label><input name="new-loan-cup" type="checkbox"${pending?.allow_cup_matches ? " checked" : ""}> Permitir jogos de copa</label>
      <label><input name="new-loan-parent" type="checkbox"${pending?.allow_parent_matches ? " checked" : ""}> Permitir jogos contra o clube de origem</label>
      <p class="muted">O CM também aplica as regras da competição.</p>
      <p class="muted">O empréstimo começa na data da carreira e mantém o contrato de origem. A nacionalidade do jogador e as regras da liga determinam os destinos disponíveis.</p>
    </fieldset>
  </details>`;
}

export function readTransfer(data: FormData) {
  if (!data.has("transfer-enabled")) return null;
  return {
    clubId: Number(data.get("transfer-club")),
    date: String(data.get("transfer-date") ?? ""),
    contractEnd: String(data.get("transfer-end") ?? ""),
    fee: Number(data.get("transfer-fee")),
    wage: Number(data.get("transfer-wage")),
  };
}

export function readNewLoan(data: FormData) {
  if (!data.has("new-loan-enabled")) return null;
  return {
    clubId: Number(data.get("new-loan-club")),
    end: String(data.get("new-loan-end") ?? ""),
    wageShare: Number(data.get("new-loan-wage")),
    allowCupMatches: data.has("new-loan-cup"),
    allowParentMatches: data.has("new-loan-parent"),
  };
}

export function newLoanChanges(pending: NewLoan | null, club: string | null) {
  if (!pending) return [];
  return [
    ["Clube durante o empréstimo", club ?? "—", pending.club],
    ["Término do novo empréstimo", "—", dateLabel(pending.end), "new_loan"],
    ["Contribuição semanal do destino", "—", money(pending.wage_share)],
    ["Jogos de copa", "—", loanPermissionLabel(pending.allow_cup_matches)],
    ["Jogos contra o clube de origem", "—", loanPermissionLabel(pending.allow_parent_matches)],
  ] as const;
}

export function transferChanges(pending: FutureTransfer | null, club: string | null) {
  if (!pending || pending.wage === null) return [];
  return [
    ["Clube de destino", club ?? "—", pending.club],
    ["Data da transferência", "—", dateLabel(pending.date), "transfer"],
    ["Valor inicial da transferência", "—", money(pending.fee)],
    ["Salário semanal no destino", "—", money(pending.wage)],
    ["Término do novo contrato", "—", dateLabel(pending.contract_end)],
  ] as const;
}

export function readContract(data: FormData): Terms | null {
  if (!data.has("contract-type")) return null;
  const bonus = (index: number) => {
    const value = data.get(`contract-bonus-${index}`);
    return value === "" ? -1 : Number(value);
  };
  const clause = (index: number) => data.has(`contract-clause-${index}`);
  const date = (key: string) => String(data.get(`contract-${key}`) ?? "") || null;
  return {
    wage: Number(data.get("contract-wage")),
    bonuses: [bonus(0), bonus(1), bonus(2)],
    clauses: [clause(0), clause(1), clause(2), clause(3)],
    release_fee: Number(data.get([0, 1, 2, 3].some(clause) ? "contract-release_fee" : "contract-original-fee")),
    starts_on: date("starts_on"),
    ends_on: date("ends_on"),
    part_time: data.get("contract-type") === "part",
    rolling: data.get("contract-duration") === "rolling",
    trial: false,
  };
}

export function contractChanges(contract: Contract | null) {
  if (!contract?.pending) return [];
  const { original, pending } = contract;
  if (original.trial) return [["Término do teste", dateLabel(original.ends_on), dateLabel(pending.ends_on), "contract:end"] as const];
  const yesNo = (value: boolean) => value ? "Sim" : "Não";
  return [
    ["Jornada do contrato", typeLabel(original.part_time), typeLabel(pending.part_time), "contract:type"] as const,
    ["Vigência do contrato", durationLabel(original.rolling), durationLabel(pending.rolling), "contract:duration"] as const,
    ["Salário semanal", money(original.wage), money(pending.wage), "contract:wage"] as const,
    ["Início do contrato", dateLabel(original.starts_on), dateLabel(pending.starts_on), "contract:start"] as const,
    [original.rolling || pending.rolling ? "Data final de referência" : "Término do contrato", dateLabel(original.ends_on), dateLabel(pending.ends_on), "contract:end"] as const,
    ...bonuses.map((label, index) => [label, money(original.bonuses[index], true), money(pending.bonuses[index], true), `contract:bonus${index}`] as const),
    ...clauses.map((label, index) => [label, yesNo(original.clauses[index]), yesNo(pending.clauses[index]), `contract:clause${index}`] as const),
    ["Valor de rescisão", money(original.release_fee), money(pending.release_fee), "contract:fee"] as const,
  ];
}

export function loanChanges(loan: Loan | null) {
  if (!loan?.pending_end) return [];
  if (loan.pending_return) return [["Retorno antecipado do empréstimo", dateLabel(loan.ends_on), dateLabel(loan.pending_end), "loan"] as const];
  return [["Término do empréstimo", dateLabel(loan.ends_on), dateLabel(loan.pending_end), "loan"] as const];
}
import { invoke } from "@tauri-apps/api/core";

