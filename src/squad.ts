import { copy, displayMoney, displayNumber, moneyInputLabel, resolveCopy, withoutPoundsUnit } from "./profile-copy";
import { injuryName, injuryOptions } from "./injury-types";
import { mountSearchCombo, searchCombo } from "./search-combo";
import { fieldHelp, fieldHelpLabel } from "./field-help";
import { moneyMarkup } from "./money-display";
import { savedReference } from "./field-state";

export type SquadState = {
  club_team: number | null;
  morale: number;
  fitness: number | null;
  match_fitness: number | null;
  shirt_number: number | null;
  squad_status: number | null;
  transfer_status: number | null;
  asking_price: number | null;
  injury: Injury | null;
};

type Injury = { kind: number; full_days: number; light_days: number };
export type Suspension = {
  id: number;
  authorities: number[];
  starts_on: string;
  by_matches: boolean;
  served: number;
  original: number;
  value: number;
  can_remove: boolean;
};
export type NewSuspension = { authority: number; by_matches: boolean; total: number };
export type SquadAvailability = {
  linked_club_team: boolean;
  can_add_injury: boolean;
  suspensions: Suspension[];
  suspension_authorities: number[];
  pending_new_suspension: NewSuspension | null;
};
const recoveryFields = [
  { key: "light_days", label: copy("daysUntilLightTraining"), shortLabel: copy("lightTrainingDays") },
  { key: "full_days", label: copy("daysUntilFullRecovery"), shortLabel: copy("recoveryDays") },
] as const;

export const playerSquadStatuses = {
  1: copy("indispensable"),
  2: copy("importantFirstTeamPlayer"),
  3: copy("rotation"),
  4: copy("backupToTheFirstTeam"),
  5: copy("excellentProspect"),
  6: copy("promisingYoungster"),
  7: copy("notNeeded"),
};
export const playerTransferStatuses = { 0: copy("unavailable"), 1: copy("transferListed"), 2: copy("availableForLoan") };
const fields: { key: keyof Omit<SquadState, "injury">; label: string; scale?: number; options?: Record<number, string>; range?: [number, number] }[] = [
  { key: "club_team", label: copy("clubSquad"), options: { 1: copy("firstTeam"), 2: copy("reserves"), 3: copy("linkedTeam") } },
  { key: "morale", label: copy("morale"), range: [1, 20] },
  { key: "fitness", label: copy("baseCondition"), scale: 100, range: [0, 100] },
  { key: "match_fitness", label: copy("matchFitness"), scale: 100, range: [0, 100] },
  { key: "shirt_number", label: copy("shirtNumber"), range: [0, 50] },
  { key: "squad_status", label: copy("squadStatus"), options: playerSquadStatuses },
  { key: "transfer_status", label: copy("availability"), options: playerTransferStatuses },
  { key: "asking_price", label: copy("clubAskingPrice"), range: [0, 2147483647] },
];
function format(field: (typeof fields)[number], value: number | null): string {
  if (value === null) return copy("unavailableInThisSave");
  if (field.options) return field.options[value] ?? copy("unknownCode", value);
  if (field.scale) return `${displayNumber(value / field.scale, 2)}%`;
  if (field.key === "asking_price") return displayMoney(value);
  if (field.key === "shirt_number" && value === 0) return copy("noNumber");
  return String(value);
}

function suspensionScope(suspension: Suspension): string {
  if (suspension.authorities.length === 1 && suspension.authorities[0] === 0) return copy("international");
  return `${suspension.authorities.length === 1 ? copy("authority") : copy("authorities")} ${suspension.authorities.join(", ")}`;
}

function authorityLabel(id: number): string {
  return id === 0 ? copy("international") : copy("authorityById", id);
}

export function showSquad(original: SquadState, pending: SquadState | null, editable: boolean, availability: SquadAvailability, parentClub: string, escape: (text: string) => string): string {
  const { can_add_injury: canAdd, suspensions, suspension_authorities: authorities, pending_new_suspension: newSuspension } = availability;
  const state = pending ?? original;
  const changed = pending || newSuspension || suspensions.some((item) => item.value !== item.original);
  const recovery = original.injury || canAdd ? showRecovery(state.injury, original.injury, editable) : "";
  const discipline = suspensions.length || authorities.length ? showSuspensions(suspensions, editable, authorities, newSuspension) : "";
  return `<div class="squad-editor">
    <h2 id="profile-squad-heading" tabindex="-1">${copy("squadAndFitness")}${changed ? ' <small class="pending">' + copy("pendingChange") + '</small>' : ""}</h2>
    <div class="field-grid squad-grid">${fields.map((field) => {
      const { key, label, scale, options } = field;
      const id = `squad-${key}`;
      const value = state[key];
      const previous = original[key];
      if ((key === "asking_price" || key === "club_team") && value === null) return "";
      const hint = key === "asking_price" ? copy("cmMayRecalculateThePriceWhenAssessing") : null;
      let control = "";
      if (editable && value !== null) {
        if (options) {
          const choices = key === "club_team"
            ? Object.fromEntries(Object.entries(options).filter(([code]) => Number(code) !== (availability.linked_club_team ? 2 : 3)))
            : previous !== null && !(previous in options)
            ? { ...options, [previous]: format(field, previous) }
            : options;
          control = `<select id="${id}" name="${id}" aria-describedby="${id}-saved">
            ${Object.entries(choices).map(([code, text]) => `<option value="${code}"${Number(code) === value ? " selected" : ""}>${text}</option>`).join("")}
          </select>`;
        } else {
          const [min, max] = field.range!;
          const saved = (previous ?? value) / (scale ?? 1);
          control = `<input id="${id}" name="${id}" type="number" step="${scale ? "0.01" : "1"}"
            min="${Math.min(min, saved)}" max="${Math.max(max, saved)}" ${key === "asking_price" ? "data-money-input" : ""}
            value="${value / (scale ?? 1)}" required aria-describedby="${id}-saved${hint ? ` ${id}-note` : ""}">`;
        }
      }
      const fieldLabel = hint ? control ? moneyInputLabel(label) : withoutPoundsUnit(label) : label;
      const caption = control ? `<label for="${id}">${fieldLabel}</label>` : `<span>${fieldLabel}</span>`;
      const heading = !hint ? caption : control ? fieldHelpLabel(id, fieldLabel, hint, escape)
        : `<div class="field-heading">${caption}${fieldHelp(`${id}-note`, fieldLabel, hint, escape)}</div>`;
      return `<div class="ability-field${options ? " squad-choice" : ""}${hint ? " squad-asking-price" : ""}">
        ${heading}
        <div class="field-body">
          ${control}
          ${control ? savedReference(id, format(field, previous), value !== previous, !!scale || (key === "shirt_number" && previous === 0))
            : `<small>${moneyMarkup(format(field, value))}</small>`}
        </div>
      </div>`;
    }).join("")}</div>
    ${state.club_team !== original.club_team ? '<p class="muted">' + copy("movingThePlayerRemovesThemFromThe") + '</p>' : ""}
    ${parentClub ? `<p class="muted">${availability.linked_club_team
      ? copy("contractClubAfterSquadMove", parentClub)
      : copy("squadStatusAndAvailabilityReferToThe", parentClub)}</p>` : ""}
    ${editable ? '<p class="muted">' + copy("moraleRangesFrom1To20Condition") + '</p>' : ""}
    ${recovery || discipline ? `<div class="squad-availability">
      ${recovery}
      ${discipline}
    </div>` : ""}
  </div>`;
}

function showRecovery(injury: Injury | null, original: Injury | null, editable: boolean): string {
  const draft = injury ?? original ?? { full_days: 7, light_days: 3 };
  const checkbox = original ? "remove-injury" : "create-injury";
  const checked = original ? !injury : !!injury;
  return `<section class="squad-panel" aria-labelledby="squad-injury-heading">
    <h3 id="squad-injury-heading">${copy("injuries")}</h3>
    ${editable ? `<label class="contract-check"><input name="${checkbox}" type="checkbox"${checked ? " checked" : ""}> ${original ? copy("removeActiveInjury") : copy("addInjury")}</label>` : ""}
    <fieldset id="injury-fields" class="field-grid squad-recovery squad-availability-fields"${injury ? "" : " hidden disabled"}>
      <legend>${original ? copy("recoveryDates") : copy("injuryDetails")}</legend>
      ${original ? `<div class="squad-injury-kind"><strong>${injuryName(original.kind)}</strong><input type="hidden" name="injury-kind" value="${original.kind}"></div>`
        : `<div class="ability-field squad-injury-kind">
          <label for="injury-kind">${copy("injuryType")}</label>
          <div class="field-body">
            ${searchCombo("injury-kind", { name: "injury-kind", choice: String(injury?.kind ?? ""), value: injury ? injuryName(injury.kind) : "", placeholder: copy("searchForAnInjuryType") })}
          </div>
        </div>`}
      ${recoveryFields.map(({ key, shortLabel }) => {
      const value = draft[key];
      const previous = original?.[key];
      const id = `injury-${key}`;
      return `<div class="ability-field">
        ${editable ? `<label for="${id}">${shortLabel}</label>` : `<span>${shortLabel}</span>`}
        <div class="field-body">
          ${editable ? `<input id="${id}" name="${id}" type="number" step="1" min="${key === "full_days" ? 1 : Math.min(previous ?? 0, 0)}" max="32767" value="${value}" required${previous === undefined ? "" : ` aria-describedby="${id}-saved"`}>` : ""}
          ${previous === undefined ? "" : editable && previous >= 0 ? savedReference(id, previous, value !== previous)
            : `<small id="${id}-saved">${copy("savedWithStatus", previous < 0 ? copy("recoveryDaysElapsed", -previous) : previous, value !== previous ? " " + copy("pendingChange") : "")}</small>`}
        </div>
      </div>`;
    }).join("")}</fieldset>
  </section>`;
}

function showSuspensions(items: Suspension[], editable: boolean, authorities: number[], pending: NewSuspension | null): string {
  const removable = editable && items.some((item) => item.can_remove);
  return `<section class="squad-panel" aria-labelledby="squad-suspensions-heading">
    <h3 id="squad-suspensions-heading">${copy("suspensions")}</h3>
    ${items.length ? `<div class="table-frame"><table class="squad-suspensions" aria-labelledby="squad-suspensions-heading">
      <thead><tr><th scope="col">${copy("scope")}</th><th scope="col">${copy("start")}</th><th scope="col">${copy("totalBan")}</th>${removable ? '<th scope="col">' + copy("remove") + '</th>' : ""}</tr></thead>
      <tbody>${items.map((item) => {
      const id = `suspension-${item.id}`;
      const scope = suspensionScope(item);
      const unit = item.by_matches ? copy("matchesLowercase") : copy("daysLowercase");
      const start = item.starts_on.split("-").reverse().join("/");
      return `<tr>
        <th scope="row">${scope}${item.by_matches ? `<small id="${id}-served">${copy("banAlreadyServed", item.served)}</small>` : ""}</th>
        <td class="squad-suspension-date">${start}</td>
        <td>
          <div class="squad-suspension-value">
            ${editable ? `<input id="${id}" type="number" data-suspension="${item.id}" value="${item.value || item.original}" data-original="${item.original}"${item.value === 0 ? " disabled" : ""}
              step="1" min="${item.served + 1}" max="${item.by_matches ? 127 : 32767}" required
              aria-label="${copy("totalBanByScope", unit, scope)}" aria-describedby="${id}-saved${item.by_matches ? ` ${id}-served` : ""}">` : item.value}
            <span>${unit}</span>
          </div>
          ${editable || item.value !== item.original ? `<small id="${id}-saved"${item.value !== item.original ? ' class="pending"' : ""}>${copy("savedWithStatus", item.original, item.value === 0 ? " " + copy("pendingRemoval2") : item.value !== item.original ? " " + copy("pendingChange") : "")}</small>` : ""}
        </td>
        ${removable ? `<td>${item.can_remove ? `<input name="remove-${id}" type="checkbox" data-remove-suspension="${id}" aria-label="${copy("removeSuspensionForScope", scope)}"${item.value === 0 ? " checked" : ""}>` : ""}</td>` : ""}
      </tr>`;
    }).join("")}</tbody></table></div>` : ""}
    ${authorities.length ? `<label class="contract-check"><input name="create-suspension" type="checkbox"${pending ? " checked" : ""}> ${copy("addSuspension")}</label>
      <fieldset id="new-suspension-fields" class="field-grid squad-recovery squad-availability-fields"${pending ? "" : " hidden disabled"}>
        <legend>${copy("suspensionDetails")}</legend>
        <div class="ability-field"><label for="new-suspension-authority">${copy("scope")}</label>
          <div class="field-body">
            <select id="new-suspension-authority" name="new-suspension-authority">${authorities.map((id) => `<option value="${id}"${id === pending?.authority ? " selected" : ""}>${authorityLabel(id)}</option>`).join("")}</select>
          </div>
        </div>
        <div class="ability-field"><label for="new-suspension-unit">${copy("measuredIn")}</label>
          <div class="field-body">
            <select id="new-suspension-unit" name="new-suspension-unit"><option value="matches">${copy("matches")}</option><option value="days"${pending?.by_matches === false ? " selected" : ""}>${copy("days")}</option></select>
          </div>
        </div>
        <div class="ability-field"><label for="new-suspension-total">${copy("totalBan")}</label>
          <div class="field-body">
            <input id="new-suspension-total" name="new-suspension-total" type="number" step="1" min="1" max="${pending?.by_matches === false ? 32767 : 127}" value="${pending?.total ?? 1}" required>
          </div>
        </div>
      </fieldset>` : ""}
  </section>`;
}

export function suspensionChanges(items: Suspension[], pending: NewSuspension | null) {
  const formatTerm = (value: number, byMatches: boolean) => value === 0 ? copy("noSuspension") : `${value} ${byMatches ? "jogo" : "dia"}${value === 1 ? "" : "s"}`;
  const changes = items.filter((item) => item.original !== item.value).map((item) =>
    [copy("suspensionForScope", suspensionScope(item)), formatTerm(item.original, item.by_matches), formatTerm(item.value, item.by_matches), `suspension:${item.id}`] as const);
  return pending ? [...changes, [copy("suspensionForScope", authorityLabel(pending.authority)), copy("noSuspension"), formatTerm(pending.total, pending.by_matches), "new_suspension"] as const] : changes;
}

export function readNewSuspension(data: FormData): NewSuspension | null {
  if (!data.has("create-suspension")) return null;
  return {
    authority: Number(data.get("new-suspension-authority")),
    by_matches: data.get("new-suspension-unit") === "matches",
    total: Number(data.get("new-suspension-total")),
  };
}

export function wireAvailability(form: HTMLFormElement): void {
  const full = form.querySelector<HTMLInputElement>("#injury-full_days");
  const light = form.querySelector<HTMLInputElement>("#injury-light_days");
  if (full && light) {
    const syncRecovery = () => {
      light.max = full.validity.valid ? full.value : "32767";
    };
    full.addEventListener("input", syncRecovery);
    syncRecovery();
  }
  const injuryKind = form.querySelector<HTMLInputElement>("#injury-kind");
  const fold = (text: string) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  const injuryCombo = injuryKind && mountSearchCombo(injuryKind, {
    minLength: 0,
    load: async (query) => {
      const terms = fold(query).split(/\s+/);
      const items = injuryOptions().filter(({ label }) => {
        const name = fold(resolveCopy(label));
        return terms.every((term) => name.includes(term));
      });
      return { items, total: items.length };
    },
  });
  for (const [name, fieldId, invert] of [
    ["create-injury", "injury-fields", false],
    ["remove-injury", "injury-fields", true],
    ["create-suspension", "new-suspension-fields", false],
  ] as const) {
    const toggle = form.querySelector<HTMLInputElement>(`[name="${name}"]`);
    const fields = form.querySelector<HTMLFieldSetElement>(`#${fieldId}`);
    if (!toggle || !fields) continue;
    toggle.addEventListener("change", () => {
      fields.hidden = fields.disabled = toggle.checked === invert;
      if (name === "create-injury" && fields.disabled) injuryCombo?.close();
    });
  }
  for (const toggle of form.querySelectorAll<HTMLInputElement>("[data-remove-suspension]")) {
    const input = form.querySelector<HTMLInputElement>(`#${toggle.dataset.removeSuspension}`)!;
    toggle.addEventListener("change", () => { input.disabled = toggle.checked; });
  }
  const unit = form.querySelector<HTMLSelectElement>("#new-suspension-unit");
  const total = form.querySelector<HTMLInputElement>("#new-suspension-total");
  unit?.addEventListener("change", () => { total!.max = unit.value === "matches" ? "127" : "32767"; });
}

export function readSquad(data: FormData): SquadState {
  const state: SquadState = { club_team: null, morale: 0, fitness: null, match_fitness: null, shirt_number: null, squad_status: null, transfer_status: null, asking_price: null, injury: null };
  for (const { key, scale } of fields) {
    const text = data.get(`squad-${key}`);
    if (text !== null) state[key] = scale ? Math.round(Number(text) * scale) : Number(text);
  }
  if (data.has("injury-full_days")) {
    state.injury = {
      kind: Number(data.get("injury-kind")),
      full_days: Number(data.get("injury-full_days")),
      light_days: Number(data.get("injury-light_days")),
    };
  }
  return state;
}

export function squadChanges(original: SquadState | null, pending: SquadState | null) {
  if (!original || !pending) return [];
  const context = fields.filter(({ key }) => original[key] !== pending[key])
    .map((field) => [field.label, format(field, original[field.key]), format(field, pending[field.key]), `squad:${field.key}`] as const);
  if (!!original.injury !== !!pending.injury) {
    const label = (injury: Injury | null) => injury
      ? copy("injuryRecoverySummary", injuryName(injury.kind), injury.full_days, injury.light_days >= 0 ? " " + copy("lightTrainingSummary", injury.light_days) : "")
      : copy("noInjury");
    return [...context, [copy("injury"), label(original.injury), label(pending.injury), "squad:injury"] as const];
  }
  const recovery = recoveryFields.flatMap(({ key, label }) => {
    const before = original.injury?.[key];
    const after = pending.injury?.[key];
    return before === undefined || after === undefined || before === after ? [] : [[label, String(before), String(after), `squad:${key}`] as const];
  });
  return [...context, ...recovery];
}
