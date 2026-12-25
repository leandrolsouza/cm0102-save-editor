import { retirementLabel, retirementStates, type Retirement } from "./retirement";
import { countrySearchText, directoryCountry } from "./directory-countries";
import { mountSearchCombo, searchCombo } from "./search-combo";
import { locale, t } from "./i18n";
import { attributeGroupLabel, attributeLabel } from "./attribute-labels";
import { clauseKeys, copy, resolveCopy } from "./profile-copy";
import { playerSquadStatuses, playerTransferStatuses } from "./squad";
import { playerRoleLabel, playerRoles, playerSideLabel, playerSides, type PlayerRole, type PlayerSide } from "./player-position";

const affiliations = ["at_club", "without_club", "on_loan"] as const;
const affiliationLabels = { at_club: "playersAtClub", without_club: "playersWithoutClub", on_loan: "playersOnLoan" } as const;
const ranges = [
  { key: "age", label: "playerAge", min: 0, max: 99 },
  { key: "ca", label: "ca", min: 1, max: 200 },
  { key: "pa", label: "pa", min: 1, max: 200 },
] as const;

export type PlayerFilters = {
  roles?: PlayerRole[];
  sides?: PlayerSide[];
  nationality?: number;
  retirement?: Retirement[0];
  affiliation?: typeof affiliations[number];
} & Partial<Record<`${typeof ranges[number]["key"]}${"Min" | "Max"}`, number>> & Partial<FilterValues>;
export type SearchField = [key: string, group: string, min: number, max: number];
type FilterValues = Record<string, string | number | string[]>;
type SearchRange = [number | null, number | null];

const tabs = ["general", "contract", "reputation", "attributes"] as const;
const contractRanges = [
  { key: "wage", label: "weeklyWage", max: 41_297_762 },
  { key: "releaseFee", label: "releaseFee", max: 2_147_483_647 },
  { key: "askingPrice", label: "clubAskingPrice", max: 2_147_483_647 },
] as const;

export function playerFiltersPayload(filters: PlayerFilters) {
  const statRanges: Record<string, SearchRange> = {};
  for (const key of Object.keys(filters)) {
    const match = /^stat:([a-z_]+)(Min|Max)$/.exec(key);
    if (match) {
      const bounds = statRanges[match[1]] ??= [null, null];
      bounds[match[2] === "Min" ? 0 : 1] = Number(filters[key]);
    }
  }
  return { ...filters, statRanges, clauses: clauseKeys.map((key) => Number(filters[key] ?? 0)) };
}

export type NationalityOption = { id: number; label: string };

function filterSelect<T extends string | number>(
  name: string, label: string, value: T | undefined, options: T[],
  optionLabel: (option: T) => string, escape: (value: string) => string,
): string {
  return `<label>${label}
    <select name="${name}" ${options.length ? "" : "disabled"}>
      <option value="">${t("all")}</option>
      ${options.map((option) => `<option value="${option}"${value === option ? " selected" : ""}>${escape(optionLabel(option))}</option>`).join("")}
    </select></label>`;
}

function multiChoice<T extends string>(name: string, title: string, values: T[], label: (value: T) => string, escape: (text: string) => string): string {
  return `<fieldset class="player-filter-choices">
    <legend>${title}</legend>
    <div>${values.map(value => `<label><input type="checkbox" name="${name}" value="${value}">${escape(label(value))}</label>`).join("")}</div>
  </fieldset>`;
}

function rangeMarkup(key: string, label: string, min: number, max: number): string {
  return `<fieldset class="player-filter-bounds" data-min="${min}" data-max="${max}">
    <legend>${label}</legend>
    <div class="player-filter-range">
      <label>${t("filterMinimum")}<input type="text" inputmode="numeric" name="${key}Min" placeholder="${min}–${max}"></label>
      <label>${t("filterMaximum")}<input type="text" inputmode="numeric" name="${key}Max" placeholder="${min}–${max}"></label>
    </div>
  </fieldset>`;
}

export function playerFiltersMarkup(
  filters: PlayerFilters, fields: SearchField[], escape: (value: string) => string,
): string {
  const tabLabels = { general: t("playerFiltersGeneral"), contract: copy("contract"), reputation: copy("attributeGroup_reputation"), attributes: copy("attributes") };
  const select = (name: string, label: string, choices: Record<string, string>) =>
    filterSelect(name, label, undefined, Object.keys(choices), (id) => resolveCopy(choices[id]), escape);
  const groups = new Map<string, SearchField[]>();
  for (const field of fields) {
    const group = field[1];
    if (!groups.has(group)) groups.set(group, []);
    groups.get(group)!.push(field);
  }
  const statLabels: Record<string, string> = {
    club_reputation: t("playerClubReputation"), scout_throw_ins: t("playerThrowInsScout"),
    scout_rating: t("playerScoutRating"),
  };
  const statRanges = (entries: SearchField[]) => entries.map(([key, , min, max]) =>
    rangeMarkup(`stat:${key}`, statLabels[key] ?? attributeLabel(key), min, max)).join("");
  return `
    <div class="applied-filters" hidden></div>
    <dialog class="player-filters-dialog" id="player-filters-dialog" aria-labelledby="player-filters-heading">
      <form id="player-filters-form" autocomplete="off" novalidate>
        <header class="player-filters-header">
          <h2 id="player-filters-heading">${t("advancedPlayerFilters")}</h2>
          <div class="player-filter-tabs" role="tablist" aria-labelledby="player-filters-heading">
            ${tabs.map((tab, index) => `<button class="button" type="button" role="tab" id="player-filter-tab-${tab}"
              aria-controls="player-filter-panel-${tab}" aria-selected="${index === 0}" tabindex="${index === 0 ? 0 : -1}">${tabLabels[tab]}</button>`).join("")}
          </div>
        </header>
        <div class="player-filters-content">
          <section class="player-filter-panel" role="tabpanel" id="player-filter-panel-general" aria-labelledby="player-filter-tab-general">
          <div class="player-filter-grid">
            <div class="player-filter-country">
              <label for="filter-nationality">${t("playerNationality")}</label>
              ${searchCombo("filter-nationality", { placeholder: t("allCountries") })}
            </div>
            ${filterSelect("affiliation", t("playerAffiliation"), filters.affiliation, [...affiliations], (value) => t(affiliationLabels[value]), escape)}
            ${filterSelect("retirement", t("retirement"), filters.retirement, [...retirementStates], retirementLabel, escape)}
          </div>
          <div class="player-filter-position">
            ${multiChoice("roles", t("playerFilterPosition"), playerRoles, playerRoleLabel, escape)}
            ${multiChoice("sides", t("playerSide"), playerSides, playerSideLabel, escape)}
          </div>
          <div class="player-filter-grid">
            ${ranges.map(({ key, label, min, max }) => rangeMarkup(key, t(label), min, max)).join("")}
            ${statRanges(groups.get("Geral") ?? [])}
          </div>
          </section>
          <section class="player-filter-panel" role="tabpanel" id="player-filter-panel-contract" aria-labelledby="player-filter-tab-contract" hidden>
            <div class="player-filter-grid">
              ${select("contractKind", t("playerContractDuration"), { none: t("playerNoContract"), fixed: copy("fixedTerm"), rolling: copy("rolling"), trial: copy("trial") })}
              ${select("contractHours", copy("workingHours"), { full: copy("fullTime"), part: copy("partTime") })}
              ${select("agreement", t("playerTransferAgreement"), { arranged: copy("agreedTransfer"), pre_contract: copy("agreedPreContract"), unarranged: t("playerNoTransferAgreement") })}
              ${select("transferStatus", t("playerTransferStatus"), playerTransferStatuses)}
              ${select("squadStatus", copy("squadStatus"), playerSquadStatuses)}
            </div>
            <fieldset class="player-filter-clauses">
              <legend>${t("playerReleaseClauses")}</legend>
              <div class="player-filter-grid">${clauseKeys.map((key) => select(key, copy(key), {
                1: t("playerClausePresent"), 2: t("playerClauseNotTriggered"), 3: t("playerClauseTriggered"),
              })).join("")}</div>
            </fieldset>
            <div class="player-filter-grid">
              ${contractRanges.map(({ key, label, max }) => rangeMarkup(key, copy(label), 0, max)).join("")}
            </div>
          </section>
          <section class="player-filter-panel" role="tabpanel" id="player-filter-panel-reputation" aria-labelledby="player-filter-tab-reputation" hidden>
            <div class="player-filter-grid">${statRanges(groups.get("Reputação") ?? [])}</div>
          </section>
          <section class="player-filter-panel" role="tabpanel" id="player-filter-panel-attributes" aria-labelledby="player-filter-tab-attributes" hidden>
            ${[...groups].filter(([group]) => group !== "Reputação" && group !== "Geral").map(([group, entries]) => `
              <section class="player-filter-attribute-group">
                <h3>${attributeGroupLabel(group)}</h3>
                <div class="player-filter-grid">${statRanges(entries)}</div>
              </section>`).join("")}
          </section>
        </div>
        <div class="actions player-filters-actions">
          <button class="button" type="button" id="clear-player-filters">${t("clearPlayerFilters")}</button>
          <button class="button" type="button" id="cancel-player-filters">${t("cancel")}</button>
          <button class="button primary" type="submit">${t("applyPlayerFilters")}</button>
        </div>
      </form>
    </dialog>`;
}

export function mountPlayerFilters(
  section: HTMLElement, initialFilters: PlayerFilters, nationalities: NationalityOption[], apply: (filters: PlayerFilters) => void,
): void {
  const dialog = section.querySelector<HTMLDialogElement>("#player-filters-dialog")!;
  const openButton = section.querySelector<HTMLButtonElement>("#open-player-filters")!;
  const form = section.querySelector<HTMLFormElement>("#player-filters-form")!;
  const count = section.querySelector<HTMLElement>("#player-filter-count")!;
  const controls = form.querySelectorAll<HTMLInputElement | HTMLSelectElement>('input[name]:not([type="checkbox"]), select');
  const choices = form.querySelectorAll<HTMLInputElement>(".player-filter-choices input");
  const country = form.querySelector<HTMLInputElement>("#filter-nationality")!;
  const countries = nationalities.map(({ id, label }) => ({ value: id, ...directoryCountry(label, locale) }))
    .sort((a, b) => a.label.localeCompare(b.label, locale));
  const countryLabels = new Map(countries.map(({ value, label }) => [value, label]));
  let selectedCountry: number | undefined;
  country.disabled = !countries.length;
  const combo = mountSearchCombo<number>(country, {
    minLength: 0,
    selectFirstOnEnter: true,
    onSelect(id) {
      selectedCountry = id;
      country.setCustomValidity("");
    },
    async load(query) {
      const term = countrySearchText(query);
      const items = countries.filter(({ search }) => search.some(name => name.includes(term)));
      return { items, total: items.length };
    },
  });
  country.addEventListener("input", () => {
    selectedCountry = undefined;
    country.setCustomValidity("");
  });
  const content = form.querySelector<HTMLElement>(".player-filters-content")!;
  const buttons = [...form.querySelectorAll<HTMLButtonElement>('[role="tab"]')];
  const panels = [...form.querySelectorAll<HTMLElement>('[role="tabpanel"]')];
  const activate = (index: number) => {
    buttons.forEach((button, i) => {
      button.setAttribute("aria-selected", String(i === index));
      button.tabIndex = i === index ? 0 : -1;
      panels[i].hidden = i !== index;
    });
    content.scrollTop = 0;
  };
  buttons.forEach((button, index) => {
    button.addEventListener("click", () => activate(index));
    button.addEventListener("keydown", (event) => {
      const destinations: Record<string, number> = { ArrowLeft: (index + buttons.length - 1) % buttons.length,
        ArrowRight: (index + 1) % buttons.length, Home: 0, End: buttons.length - 1 };
      const next = destinations[event.key];
      if (next === undefined) return;
      event.preventDefault();
      activate(next);
      buttons[next].focus();
    });
  });
  let applied = initialFilters;
  const chips = section.querySelector<HTMLElement>(".applied-filters")!;
  const populate = (filters: PlayerFilters) => {
    const id = filters.nationality;
    combo.setSelection(String(id ?? ""), id === undefined ? "" : countryLabels.get(id) ?? "");
    selectedCountry = id;
    for (const choice of choices) {
      const selected = filters[choice.name];
      choice.checked = Array.isArray(selected) && selected.includes(choice.value);
    }
    for (const control of controls) {
      control.value = String(filters[control.name] ?? "");
      control.setCustomValidity("");
    }
  };
  const update = (filters: PlayerFilters) => {
    const active = new Set(Object.keys(filters).map(key => key.replace(/(?:Min|Max)$/, "")));
    count.textContent = active.size ? `(${active.size})` : "";
    chips.hidden = !active.size;
    chips.replaceChildren();
    for (const key of active) {
      const field = form.elements.namedItem(key);
      let label: string;
      if (key === "roles") {
        label = `${t("playerFilterPosition")} · ${filters.roles!.map(role => resolveCopy(playerRoleLabel(role))).join(", ")}`;
      } else if (key === "sides") {
        label = `${t("playerSide")} · ${filters.sides!.map(side => resolveCopy(playerSideLabel(side))).join(", ")}`;
      } else if (key === "nationality") {
        label = `${t("playerNationality")} · ${countryLabels.get(filters.nationality!)}`;
      } else if (field instanceof HTMLSelectElement) {
        const title = field.closest("label")!.firstChild!.textContent!.trim();
        const option = [...field.options].find(option => option.value === String(filters[key]));
        label = `${resolveCopy(title)} · ${option?.textContent ?? filters[key]}`;
      } else {
        const input = form.elements.namedItem(key + "Min") as HTMLInputElement;
        const title = resolveCopy(input.closest("fieldset")!.querySelector("legend")!.textContent!);
        const low = filters[key + "Min"]?.toLocaleString(locale);
        const high = filters[key + "Max"]?.toLocaleString(locale);
        label = `${title} ${low && high ? `${low}–${high}` : low ? `≥ ${low}` : `≤ ${high}`}`;
      }
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = `${label} ×`;
      button.setAttribute("aria-label", t("removeCriterion", { label }));
      button.onclick = () => {
        const next = { ...applied };
        delete next[key];
        delete next[key + "Min"];
        delete next[key + "Max"];
        applied = next;
        update(next);
        apply(next);
        (chips.querySelector("button") ?? openButton).focus();
      };
      chips.append(button);
    }
    if (active.size > 1) {
      const clear = document.createElement("button");
      clear.type = "button";
      clear.textContent = t("clearPlayerFilters");
      clear.onclick = () => {
        applied = {};
        update(applied);
        apply(applied);
        openButton.focus();
      };
      chips.append(clear);
    }
  };
  const rangeInputs = [...form.querySelectorAll<HTMLElement>(".player-filter-bounds")].map((group) => {
    const inputs = [...group.querySelectorAll<HTMLInputElement>("input")];
    const min = Number(group.dataset.min);
    const max = Number(group.dataset.max);
    for (const input of inputs) {
      const valid = (value: string) => value === "" || (
        /^\d+$/.test(value) && value.length <= String(max).length && Number(value) >= min && Number(value) <= max
      );
      input.addEventListener("beforeinput", (event) => {
        const inserted = event.data ?? event.dataTransfer?.getData("text/plain");
        if (!inserted || !event.inputType.startsWith("insert")) return;
        const start = input.selectionStart ?? 0;
        const end = input.selectionEnd ?? start;
        const next = input.value.slice(0, start) + inserted + input.value.slice(end);
        if (!valid(next)) event.preventDefault();
      });
      input.addEventListener("input", () => {
        if (!valid(input.value)) input.value = "";
        inputs[1].setCustomValidity("");
      });
    }
    return inputs;
  });
  openButton.addEventListener("click", () => {
    populate(applied);
    dialog.showModal();
  });
  section.querySelector("#cancel-player-filters")!.addEventListener("click", () => dialog.close());
  update(initialFilters);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const filters: PlayerFilters = {};
    const selected = new FormData(form);
    const selectedRoles = selected.getAll("roles");
    const selectedSides = selected.getAll("sides");
    const roles = playerRoles.filter(role => selectedRoles.includes(role));
    const sides = playerSides.filter(side => selectedSides.includes(side));
    if (roles.length) filters.roles = roles;
    if (sides.length) filters.sides = sides;
    if (selectedCountry !== undefined) {
      filters.nationality = selectedCountry;
    } else if (country.value.trim()) {
      const term = countrySearchText(country.value);
      const matches = countries.filter(({ label, search }) => countrySearchText(label) === term || search.includes(term));
      if (matches.length !== 1) {
        activate(0);
        country.setCustomValidity(resolveCopy(copy("chooseAnOptionFromTheSearchResults")));
        country.reportValidity();
        return;
      }
      filters.nationality = matches[0].value;
    }
    for (const control of controls) {
      if (control.value) {
        const numeric = control instanceof HTMLInputElement || ["squadStatus", "transferStatus"].includes(control.name);
        filters[control.name] = numeric ? Number(control.value) : control.value;
      }
    }
    for (const [min, max] of rangeInputs) {
      if (min.value && max.value && Number(min.value) > Number(max.value)) {
        activate(panels.findIndex((panel) => panel.contains(max)));
        max.setCustomValidity(t("playerFilterInvalidRange"));
        max.reportValidity();
        return;
      }
    }
    applied = filters;
    update(filters);
    dialog.close();
    apply(filters);
  });
  section.querySelector("#clear-player-filters")!.addEventListener("click", () => populate({}));
}
