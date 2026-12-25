import { dateInputAttributes } from "./profile-copy";
import { formatDate } from "./dates";
import { t } from "./i18n";

export const retirementStates = ["forecast", "announced", "retired", "none", "unknown"] as const;
export type Retirement = [typeof retirementStates[number], string | null];

export function retirementLabel(state: Retirement[0]): string {
  return t(({
    forecast: "retirementExpected", announced: "retirementPublic", retired: "retirementRetired",
    none: "retirementNone", unknown: "retirementUnknown",
  } as const)[state]);
}

export function retirementText([state, date]: Retirement): string {
  if (state === "none" || state === "unknown") return `${t("retirement")} · ${retirementLabel(state)}`;
  const label = state === "forecast" ? t("retirementForecast")
    : state === "announced" ? t("retirementAnnounced") : retirementLabel(state);
  return date ? `${label} · ${formatDate(date)}` : label;
}

export function seasonOptions(): string {
  return [1, 2, 3].map(years =>
    `<option value="${years}">${years === 1 ? t("retirementYear") : t("retirementYears", { years })}</option>`).join("");
}

export function retirementEditor(current: Retirement, original: Retirement, editable: boolean): string {
  const changed = current[0] !== original[0] || current[1] !== original[1];
  const summary = `<p><strong>${retirementText(current)}</strong>
    ${current[1] ? `<span class="muted">${t("retirementGuide")}</span>` : ""}</p>`;
  if (!editable) return summary;
  return `${summary}<div class="retirement-controls">
    <label>${t("retirement")}
      <select name="retirement-action" id="retirement-action">
        <option value="">${t("retirementKeep")}</option>
        <option value="date">${t("retirementDate")}</option>
        ${seasonOptions()}
        ${current[0] !== "none" ? `<option value="cancel">${t("retirementCancel")}</option>` : ""}
        ${changed ? `<option value="restore">${t("retirementRestore")}</option>` : ""}
      </select>
    </label>
    <div id="retirement-date-field" hidden>
      <label for="retirement-date">${t("retirementDate")}</label>
      <input id="retirement-date" name="retirement-date" ${dateInputAttributes(current[1] ?? original[1])} disabled>
    </div>
    <small class="muted">${t("retirementSaved")} · ${formatDate(original[1])}</small>
  </div><small class="muted">${t("retirementWarning")}</small>`;
}

export function wireRetirement(form: HTMLFormElement): void {
  const select = form.querySelector<HTMLSelectElement>("#retirement-action");
  select?.addEventListener("change", () => {
    const custom = select.value === "date";
    form.querySelector<HTMLElement>("#retirement-date-field")!.hidden = !custom;
    form.querySelector<HTMLInputElement>("#retirement-date")!.disabled = !custom;
  });
}
