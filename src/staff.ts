import { invoke } from "@tauri-apps/api/core";
import { clubReviewValue, clubTerm } from "./club-translation";
import { mountCompactFilters } from "./compact-filters";
import { mountSavedReferences, savedReference } from "./field-state";
import { mountDateFields } from "./date-fields";
import { directorySortHeading } from "./directory-sort";
import { formatDate, readDate } from "./dates";
import { locale, t, translateMarkup } from "./i18n";
import { moneyFormData, moneyMarkup, mountMoneyInputs } from "./money-display";
import { profileActionRow, profileNeighbors, syncProfileEditStatus, type ProfileListPosition } from "./profile-actions";
import { copy, dateInputAttributes, displayDate, displayMoney, moneyInputLabel } from "./profile-copy";
import { showProfileError, validateProfileForm } from "./profile-validation";
import { mountStaffAppointments, staffAppointmentsMarkup, type StaffActions } from "./staff-appointments";
import type { ClubChange } from "./club-profile";
import { mountSearchCombo, searchCombo } from "./search-combo";

type Club = { id: number; label: string; detail?: string };
type Page<T> = { items: T[]; total: number };
type Staff = { id: number; name: string; role: string; club: Club | null; unattached: boolean };
type StaffAttribute = { key: string; original: number; value: number; minimum: number; maximum: number; editable: boolean; options: Club[] };
export type StaffChange = { id: number; name: string; key: string; before: number; after: number };
const attributeNames: Record<string, [string, string]> = {
  preferred_staff_role: ["Cargo preferido", "Preferred role"],
  home_reputation: ["Reputação nacional", "Home reputation"],
  current_reputation: ["Reputação atual", "Current reputation"],
  world_reputation: ["Reputação mundial", "World reputation"],
  coaching: ["Treino de jogadores", "Coaching outfield players"],
  coaching_goalkeepers: ["Treino de goleiros", "Coaching goalkeepers"],
  coaching_style: ["Estilo de treino", "Coaching style"],
  judging_ability: ["Avaliação de capacidade", "Judging ability"],
  judging_potential: ["Avaliação de potencial", "Judging potential"],
  physiotherapy: ["Fisioterapia", "Physiotherapy"],
};

export function staffAttributeLabel(key: string): string {
  const names = attributeNames[key];
  return names?.[locale === "pt-BR" ? 0 : 1] ?? key;
}

type Contract = { wage: number | null; ends_on: string | null; rolling: boolean; max_wage: number | null; can_edit_end: boolean };
export type StaffSection = "contract" | "attributes" | "movements";
type StaffSortColumn = "name" | "role" | "club";
type StaffSort = { column: StaffSortColumn; descending: boolean };
const defaultSort: StaffSort = { column: "name", descending: false };
export type StaffList = {
  kind: "staff";
  query: string;
  job?: number;
  club?: Club;
  unattached?: boolean;
  order?: StaffSort;
  start: number;
};

const roles = [[5, "Treinador principal"], [6, "Auxiliar técnico"], [8, "Preparador físico"], [9, "Olheiro"], [10, "Fisioterapeuta"]] as const;
export function staffAttributeReviewValue(key: string, value: number): number | string {
  if (key === "coaching_style") return clubTerm(["—", "Físico", "Geral", "Técnico"][value] ?? "—");
  return key === "preferred_staff_role" ? clubTerm(roles.find(([id]) => id === value)?.[1] ?? "—") : value;
}
export const staffPageSize = 50;
const selected = (matches: boolean) => matches ? " selected" : "";

function clubLabel(person: Staff): string {
  return person.club?.label ?? t(person.unattached ? "staffUnattached" : "staffUnknownClub");
}

export function findStaffPage(state: StaffList, start = state.start): Promise<Page<Staff>> {
  return invoke("find_staff", {
    query: state.query, job: state.job ?? null, club: state.club?.id ?? null,
    unattached: state.unattached ?? null, start,
    order: state.order ? { ...state.order, portuguese: locale === "pt-BR" } : null,
  });
}

export function mountStaffList(
  root: HTMLElement,
  state: StaffList,
  escape: (value: string) => string,
  loadClubs: (query: string, start: number) => Promise<Page<Club>>,
  fail: (error: unknown) => void,
  focusItem?: string,
): void {
  root.innerHTML = `
    <section class="directory-list" aria-labelledby="staff-heading">
      <div class="directory-heading staff-directory-heading">
        <h1 id="staff-heading">${t("staff")}</h1>
        <div class="directory-controls staff-filters">
          <div class="directory-search"><label for="staff-search">${t("searchName")}</label>
            <input id="staff-search" type="search" autocomplete="off" placeholder="${t("searchName")}" value="${escape(state.query)}"></div>
          <div id="staff-extra-filters">
            <div class="staff-select"><label for="staff-role">${copy("role")}</label>
              <select id="staff-role"><option value="">${t("all")}</option>
                ${roles.map(([job, role]) => `<option value="${job}"${selected(state.job === job)}>${clubTerm(role)}</option>`).join("")}
              </select></div>
            <div class="staff-select"><label for="staff-employment">${t("staffEmployment")}</label>
              <select id="staff-employment">
                <option value="">${t("all")}</option>
                <option value="employed"${selected(state.unattached === false)}>${t("staffEmployed")}</option>
                <option value="unattached"${selected(state.unattached === true)}>${t("staffUnattached")}</option>
              </select></div>
            <div class="directory-filter"><label for="staff-club">${t("club")}</label>
              ${searchCombo("staff-club", { value: state.club?.label, placeholder: t("allClubs") })}
              <button type="button" class="button" id="clear-staff-club" aria-label="${t("clearClubFilter")}" ${state.club ? "" : "hidden"}>×</button>
            </div>
          </div>
        </div>
      </div>
      <div id="staff-results"></div>
    </section>`;
  const results = root.querySelector<HTMLElement>("#staff-results")!;
  const search = root.querySelector<HTMLInputElement>("#staff-search")!;
  const role = root.querySelector<HTMLSelectElement>("#staff-role")!;
  const employment = root.querySelector<HTMLSelectElement>("#staff-employment")!;
  const club = root.querySelector<HTMLInputElement>("#staff-club")!;
  const clear = root.querySelector<HTMLButtonElement>("#clear-staff-club")!;
  const refreshFilterCount = mountCompactFilters(root.querySelector<HTMLElement>("#staff-extra-filters")!,
    () => [role.value, employment.value, !clear.hidden].filter(Boolean).length);
  let revision = 0;
  let debounce: number | undefined;

  function heading(column: StaffSortColumn, label: string): string {
    const order = state.order ?? defaultSort;
    const current = order.column === column;
    const direction = current ? (order.descending ? "descending" : "ascending") : undefined;
    const action = t(direction === "ascending" ? "sortColumnDescending" : "sortColumnAscending", { column: label });
    return directorySortHeading(label, escape(action), `data-staff-sort="${column}"`, direction);
  }

  async function load(focus?: string): Promise<void> {
    refreshFilterCount();
    const request = ++revision;
    results.setAttribute("aria-busy", "true");
    try {
      const { total, items } = await findStaffPage(state);
      if (!results.isConnected || request !== revision) return;
      results.innerHTML = items.length ? `
        <div class="directory-card"><div class="table-frame directory-table-frame"><table class="directory-table staff-directory-table" aria-labelledby="staff-heading" data-staff-total="${total}">
          <thead><tr>${heading("name", copy("name"))}${heading("role", copy("role"))}${heading("club", t("club"))}</tr></thead>
          <tbody>${items.map((person) => `<tr>
            <td><button type="button" class="row-link" data-open-staff="${person.id}">${escape(person.name)}</button></td>
            <td>${clubTerm(person.role)}</td><td>${escape(clubLabel(person))}</td>
          </tr>`).join("")}</tbody></table></div>
        <div class="pager"><span role="status">${items.length === 1 ? state.start + 1 : `${state.start + 1}–${state.start + items.length}`} / ${total.toLocaleString(locale)}</span>
          <div class="actions">
            <button type="button" class="button" data-staff-page="previous" ${!state.start ? "disabled" : ""}>${t("previous")}</button>
            <button type="button" class="button" data-staff-page="next" ${state.start + items.length >= total ? "disabled" : ""}>${t("next")}</button>
          </div>
        </div></div>` : `<p class="empty" role="status">${t("noResults")}</p>`;
      if (focus) (results.querySelector<HTMLElement>(focus) ?? search).focus();
    } catch (error) {
      if (!results.isConnected || request !== revision) return;
      results.innerHTML = `<p class="empty">${t("staffLoadError")}</p>`;
      fail(error);
    } finally {
      if (request === revision) results.removeAttribute("aria-busy");
    }
  }

  function reload(focus?: string): void {
    window.clearTimeout(debounce);
    state.start = 0;
    void load(focus);
  }

  const combo = mountSearchCombo(club, {
    minLength: 0,
    pageSize: staffPageSize,
    async load(query, start) {
      const page = await loadClubs(query, start);
      return { total: page.total, items: page.items.map((value) => ({ value, label: value.label, detail: value.detail })) };
    },
    onSelect(value) {
      state.club = value;
      clear.hidden = false;
      reload();
    },
  });
  const clubCombo = club.closest<HTMLElement>(".search-combo")!;
  clubCombo.addEventListener("focusout", (event) => {
    if (event.relatedTarget instanceof Node && clubCombo.contains(event.relatedTarget)) return;
    combo.setSelection(String(state.club?.id ?? ""), state.club?.label ?? "");
  });
  clear.addEventListener("click", () => {
    state.club = undefined;
    clear.hidden = true;
    combo.reset();
    reload();
    club.focus();
  });
  search.addEventListener("input", () => {
    state.query = search.value;
    ++revision;
    results.setAttribute("aria-busy", "true");
    window.clearTimeout(debounce);
    debounce = window.setTimeout(() => { if (results.isConnected) reload(); }, 150);
  });
  role.addEventListener("change", () => {
    state.job = role.value ? Number(role.value) : undefined;
    reload();
  });
  employment.addEventListener("change", () => {
    state.unattached = employment.value ? employment.value === "unattached" : undefined;
    reload();
  });
  results.addEventListener("click", (event) => {
    if (results.getAttribute("aria-busy") === "true") return;
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-staff-page], [data-staff-sort]");
    if (!button) return;
    const column = button.dataset.staffSort;
    if (column === "name" || column === "role" || column === "club") {
      const order = state.order ?? defaultSort;
      state.order = { column, descending: order.column === column && !order.descending };
      reload(`[data-staff-sort="${column}"]`);
      return;
    }
    state.start += button.dataset.staffPage === "next" ? staffPageSize : -staffPageSize;
    void load(`[data-staff-page="${button.dataset.staffPage}"]:enabled`);
  });
  results.innerHTML = `<p class="loading-state" role="status">${t("loadingList")}</p>`;
  void load(focusItem);
}

export async function readStaffProfile(id: number): Promise<{ person: Staff; contract: Contract; attributes: StaffAttribute[]; actions: StaffActions; pending_placement: Staff | null }> {
  return invoke("staff_profile", { id });
}

export function mountStaffProfile(
  root: HTMLElement,
  person: Staff,
  contract: Contract,
  attributes: StaffAttribute[],
  actions: StaffActions,
  pending: Staff | null,
  escape: (value: string) => string,
  run: (action: () => Promise<void>) => Promise<void>,
  submit: (changes: Record<string, string>, attributes: Record<string, number>) => Promise<void>,
  contractChanges: ClubChange[],
  stagedAttributes: number,
  place: (changes: ClubChange[]) => void,
  section: StaffSection | undefined,
  onSectionChange: (section: StaffSection) => void,
  breadcrumb: string,
  listPosition?: ProfileListPosition,
) {
  const wage = `staff_wage_${person.id}`;
  const end = `staff_end_${person.id}`;
  const counts = new Map([["contract", contractChanges.length], ["attributes", stagedAttributes]]);
  function contractReference(key: string, value: string) {
    const change = contractChanges.find(item => item.field === key);
    return savedReference(key, change ? clubReviewValue(key, change.before, change.label) : value, !!change);
  }
  const editable = contract.max_wage !== null || contract.can_edit_end || attributes.some((attribute) => attribute.editable);
  const sections = [
    ["contract", copy("contract")],
    ["attributes", copy("attributes")],
    ["movements", t("movements")],
  ] as const;
  const initialSection = section ?? (attributes.length ? "attributes" : "contract");
  root.innerHTML = `<section class="profile-sheet" aria-labelledby="staff-profile-heading">
    <header class="profile-header">
      ${breadcrumb}
      <div class="profile-heading">
        <div>
          <h1 id="staff-profile-heading" tabindex="-1">${escape(person.name)}</h1>
          <p id="staff-overview" class="subtitle"></p>
          ${pending ? '<p id="staff-pending-placement" class="pending"></p>' : ""}
        </div>
        <div class="actions">
          ${person.club ? `<button type="button" class="button" data-staff-club-profile="${person.club.id}" data-i18n="clubProfile"></button>` : ""}
          ${listPosition ? profileNeighbors(listPosition, "staff") : ""}
        </div>
      </div>
      <nav class="profile-nav actions" data-i18n-label="profileNavigation">
        ${sections.map(([id, label]) => `<button id="staff-tab-${id}" type="button" class="button" aria-controls="staff-panel-${id}"
          aria-current="${id === initialSection}">${escape(label)}<small data-section-count="${id}" hidden></small></button>`).join("")}
      </nav>
    </header>
    <div class="profile-fields" id="staff-profile-fields" role="region" aria-labelledby="staff-profile-heading" tabindex="0">
    <form id="staff-form" aria-labelledby="staff-profile-heading" autocomplete="off" novalidate>
      <section id="staff-panel-contract" class="profile-section" aria-labelledby="staff-tab-contract"${initialSection === "contract" ? "" : " hidden"}>
      <fieldset class="ground-capacity">
        <legend id="staff-contract-label"></legend>
        <div class="staff-contract-fields">
          <div class="club-field"><label for="${wage}" id="staff-wage-label"></label>
            ${contract.max_wage === null ? `<output id="${wage}"></output>` : `<input type="number" data-money-input id="${wage}" name="${wage}"
              required min="0" max="${contract.max_wage}" value="${contract.wage ?? ""}" aria-describedby="${wage}-saved">
              ${contractReference(wage, contract.wage === null ? "—" : displayMoney(contract.wage))}`}
          </div>
          <div class="club-field"><label for="${end}" id="staff-end-label"></label>
            ${contract.can_edit_end ? `<input id="${end}" name="${end}" ${dateInputAttributes(contract.ends_on)} required aria-describedby="${end}-saved">
              ${contractReference(end, displayDate(contract.ends_on))}` : `<output id="${end}"></output>`}
          </div>
        </div>
      </fieldset>
      </section>
      <section id="staff-panel-attributes" class="profile-section" aria-labelledby="staff-tab-attributes"${initialSection === "attributes" ? "" : " hidden"}>
      ${attributes.length ? `<fieldset class="ground-capacity">
        <legend id="staff-attributes-label"></legend>
        <div class="staff-contract-fields">
          ${attributes.map(({ key, original, value, minimum, maximum, editable, options }) => `<div class="club-field">
            <label for="${key}" data-staff-attribute-label="${key}"></label>
            ${options.length && editable ? `<select id="${key}" name="${key}" aria-describedby="${key}-saved">
              ${options.map(({ id, label }) => `<option value="${id}"${selected(value === id)}>${escape(clubTerm(label))}</option>`).join("")}
            </select>` : editable ? `<input type="number" required id="${key}" name="${key}" value="${value}" min="${minimum}" max="${maximum}" step="1"
              aria-describedby="${key}-saved">` : `<output id="${key}">${value >= minimum && value <= maximum ? escape(String(staffAttributeReviewValue(key, value))) : "—"}</output>`}
            ${editable ? savedReference(key, staffAttributeReviewValue(key, original), value !== original)
              : ""}
          </div>`).join("")}
        </div>
      </fieldset>` : `<p class="empty">${t("staffNoAttributes")}</p>`}
      </section>
      <div data-form-error></div>
    </form>
    <section id="staff-panel-movements" class="profile-section" aria-labelledby="staff-tab-movements"${initialSection === "movements" ? "" : " hidden"}>
      ${staffAppointmentsMarkup(actions) || `<p class="empty">${t("staffNoMovements")}</p>`}
    </section>
    </div>
    ${editable ? `<footer class="profile-actions">${profileActionRow("staff-form")}</footer>` : ""}
  </section>`;
  translateMarkup(root);
  const form = root.querySelector<HTMLFormElement>("#staff-form")!;
  const scroll = root.querySelector<HTMLElement>("#staff-profile-fields")!;
  const panels = sections.map(([id]) => ({
    id,
    button: root.querySelector<HTMLButtonElement>(`#staff-tab-${id}`)!,
    panel: root.querySelector<HTMLElement>(`#staff-panel-${id}`)!,
  }));
  let activeSection = initialSection;
  function showSection(section: StaffSection): void {
    if (section === activeSection) return;
    activeSection = section;
    for (const { id, button, panel } of panels) {
      button.setAttribute("aria-current", String(id === section));
      panel.hidden = id !== section;
    }
    scroll.scrollTop = 0;
    onSectionChange(section);
  }
  for (const { id, button } of panels) button.addEventListener("click", () => showSection(id));
  scroll.addEventListener("profile-reveal", (event) => {
    const target = event.target;
    if (!(target instanceof HTMLElement)) return;
    const section = panels.find(({ panel }) => panel.contains(target));
    if (section) showSection(section.id);
  });
  mountDateFields(form);
  mountMoneyInputs(form);
  const syncReferences = mountSavedReferences(form);
  const originalWage = contract.wage?.toString() ?? "";
  const originalEnd = formatDate(contract.ends_on);
  const dirty = () => {
    const data = moneyFormData(form);
    return data.has(wage) && data.get(wage) !== originalWage
      || data.has(end) && data.get(end) !== originalEnd
      || attributes.some(({ key, value, editable }) => editable && data.get(key) !== String(value));
  };
  const refreshAppointments = mountStaffAppointments(root, actions, person.id, person.club?.id, run, place, dirty);
  const syncDraft = () => {
    syncReferences();
    refreshAppointments();
    root.querySelector("#staff-overview")!.textContent = `${clubTerm(person.role)} · ${clubLabel(person)}`;
    if (pending) root.querySelector("#staff-pending-placement")!.textContent =
      t("staffPendingPlacement", { role: clubTerm(pending.role), club: clubLabel(pending) });
    form.querySelector("#staff-contract-label")!.textContent = copy("staffContracts");
    form.querySelector("#staff-wage-label")!.textContent = moneyInputLabel(copy("weeklyWage2"));
    form.querySelector("#staff-end-label")!.textContent = copy("contractEnd");
    if (contract.max_wage === null) form.querySelector(`#${wage}`)!.innerHTML = contract.wage === null ? "—" : moneyMarkup(displayMoney(contract.wage));
    if (!contract.can_edit_end) form.querySelector(`#${end}`)!.textContent = contract.rolling ? copy("rolling") : displayDate(contract.ends_on);
    const attributeLegend = form.querySelector("#staff-attributes-label");
    if (attributeLegend) attributeLegend.textContent = copy("attributes");
    for (const label of form.querySelectorAll<HTMLElement>("[data-staff-attribute-label]")) {
      label.textContent = staffAttributeLabel(label.dataset.staffAttributeLabel!);
    }
    const status = root.querySelector<HTMLElement>("[data-draft-status]");
    const hasDraft = dirty();
    if (status) syncProfileEditStatus(root, status, hasDraft, counts);
    const prepareButton = root.querySelector<HTMLButtonElement>("[data-prepare]");
    if (prepareButton) prepareButton.disabled = !hasDraft;
  };
  const prepare = async () => {
    if (!editable || !dirty()) return true;
    if (!validateProfileForm(form)) return false;
    const data = moneyFormData(form);
    const changes: Record<string, string> = {};
    if (data.has(wage) && data.get(wage) !== originalWage) {
      const value = String(data.get(wage) ?? "");
      if (!value) {
        showProfileError(form, copy("fillInThisField"), wage);
        return false;
      }
      changes[wage] = value;
    }
    if (data.has(end) && data.get(end) !== originalEnd) {
      const value = readDate(data, end);
      if (!value) {
        showProfileError(form, copy("invalidDate"), end);
        return false;
      }
      changes[end] = value;
    }
    const ratings: Record<string, number> = {};
    for (const { key, value, editable } of attributes) {
      if (!editable) continue;
      const current = Number(data.get(key));
      if (current !== value) ratings[key] = current;
    }
    try {
      await submit(changes, ratings);
      return true;
    } catch (error) {
      showProfileError(form, error);
      return false;
    }
  };
  form.addEventListener("input", syncDraft);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    void run(async () => { await prepare(); });
  });
  syncDraft();
  return { dirty, prepare, syncDraft };
}
