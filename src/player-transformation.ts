import { invoke } from "@tauri-apps/api/core";
import { attributeGroupLabel, attributeLabel } from "./attribute-labels";
import { editorError } from "./editor-errors";
import { locale, t } from "./i18n";
import { playerRoleLabel, type PlayerRole } from "./player-position";
import { resolveCopy } from "./profile-copy";

const legends = {
  tsigalko: "Maxim Tsigalko",
  madeira: "Tó Madeira",
  samba: "Cherno Samba",
  saviola: "Javier Saviola",
  aimar: "Pablo Aimar",
  kerr: "Mark Kerr",
  bakircioglu: "Kennedy Bakircioglu",
  kallstrom: "Kim Källström",
  west: "Taribo West",
  said: "Ibrahim Said",
  chiotis: "Dionisis Chiotis",
  frey: "Sébastien Frey",
};
export type TransformationPreset = "world_class" | "wonderkid" | `${keyof typeof legends}_${"original" | "peak"}`;
export function isTransformation(action?: string): action is TransformationPreset {
  return action === "world_class" || action === "wonderkid"
    || Object.keys(legends).some(key => action === `${key}_original` || action === `${key}_peak`);
}
type Comparison = [number, number];
type Preview = {
  id: number;
  has_changes: boolean;
  legend_abilities: [number, number] | null;
  role: PlayerRole | "balanced";
  ca: Comparison;
  pa: Comparison;
  scout: Comparison;
  attributes: [string, ...Comparison][];
};

export function transformationLabel(preset: TransformationPreset): string {
  if (preset === "world_class") return t("transformWorldClass");
  if (preset === "wonderkid") return t("transformWonderkid");
  const [key, mode] = preset.split("_");
  return `${legends[key as keyof typeof legends]} · ${t(mode === "original" ? "legendOriginal" : "legendPeak")}`;
}

export const transformationDialog = `
  <dialog class="transformation-dialog" aria-labelledby="transformation-heading">
    <form>
      <header>
        <h2 id="transformation-heading" data-i18n="transformPlayer"></h2>
      </header>
      <div class="transformation-content">
        <label><span data-i18n="transformPreset"></span>
          <select name="preset">
            <option value="world_class" data-i18n="transformWorldClass"></option>
            <option value="wonderkid" data-i18n="transformWonderkid"></option>
            <option value="legend" data-i18n="transformLegend"></option>
          </select>
        </label>
        <small data-age-note></small>
        <fieldset class="legend-options" hidden>
          <legend data-i18n="transformLegend"></legend>
          <label><span data-i18n="legendPlayer"></span>
            <select name="legend-player">
              ${Object.entries(legends).map(([key, name]) => `<option value="${key}">${name}</option>`).join("")}
            </select>
          </label>
          <div class="legend-modes">
            <label><input type="radio" name="mode" value="original" checked> <span data-i18n="legendOriginal"></span></label>
            <label><input type="radio" name="mode" value="peak"> <span data-i18n="legendPeak"></span></label>
          </div>
          <p data-legend-description></p>
          <strong data-i18n="legendFields"></strong>
          <div class="legend-fields">
            ${["technical", "physical", "mental"].map(key => `<label><input type="checkbox" name="${key}" checked> ${attributeGroupLabel(key)}</label>`).join("")}
            <label><input type="checkbox" name="ca" checked> CA</label>
            <label><input type="checkbox" name="pa" checked> PA</label>
            <label><input type="checkbox" name="hidden" checked> <span data-i18n="legendHidden"></span></label>
            <label hidden><input type="checkbox" name="goalkeeping" checked> ${attributeGroupLabel("goalkeeper")}</label>
            <label><input type="checkbox" name="positions"> <span data-i18n="legendPositions"></span></label>
            <label><input type="checkbox" name="legendReputation"> ${attributeGroupLabel("reputation")}</label>
            <label><input type="checkbox" name="feet"> <span data-i18n="legendFeet"></span></label>
          </div>
          <small data-keeper-note data-i18n="legendKeeperNote" hidden></small>
        </fieldset>
        <p data-preset-description></p>
        <label data-reputation><input type="checkbox" name="reputation"> <span data-i18n="transformReputation"></span></label>
        <p role="status" data-transform-status></p>
        <div data-transform-preview></div>
      </div>
      <footer class="actions">
        <button type="button" class="button" data-transform-cancel data-i18n="cancel"></button>
        <button type="submit" class="button primary" data-i18n="transformStage" disabled></button>
      </footer>
    </form>
  </dialog>`;

export function mountPlayerTransformation(
  dialog: HTMLDialogElement,
  playerId: number,
  escape: (value: string) => string,
  stage: (id: number) => Promise<void>,
): (age: number | null | undefined) => void {
  const form = dialog.querySelector("form")!;
  const preset = form.querySelector("select")!;
  const wonderkid = preset.options[1];
  const reputation = form.querySelector<HTMLInputElement>("[name=reputation]")!;
  const legend = form.querySelector<HTMLFieldSetElement>(".legend-options")!;
  const legendPlayer = legend.querySelector("select")!;
  const legendInfo = legend.querySelector<HTMLElement>("[data-legend-description]")!;
  const goalkeeping = legend.querySelector<HTMLInputElement>('[name="goalkeeping"]')!;
  const positions = legend.querySelector<HTMLInputElement>('[name="positions"]')!;
  const keeperNote = legend.querySelector<HTMLElement>("[data-keeper-note]")!;
  const options = [...legend.querySelectorAll<HTMLInputElement>('[type="checkbox"]')];
  const cancel = form.querySelector<HTMLButtonElement>("[data-transform-cancel]")!;
  const submit = form.querySelector<HTMLButtonElement>("[type=submit]")!;
  const description = form.querySelector<HTMLElement>("[data-preset-description]")!;
  const content = form.querySelector<HTMLElement>("[data-transform-preview]")!;
  const status = form.querySelector<HTMLElement>("[data-transform-status]")!;
  let preview: Preview | undefined;
  let request = 0;
  let staging = false;

  async function refresh(): Promise<void> {
    const sequence = ++request;
    const worldClass = preset.value === "world_class";
    const isLegend = preset.value === "legend";
    const mode = legend.querySelector<HTMLInputElement>("input:checked[type=radio]")!.value;
    legend.hidden = !isLegend;
    const keeperProfile = legendPlayer.value === "chiotis" || legendPlayer.value === "frey";
    goalkeeping.closest("label")!.hidden = !keeperProfile;
    keeperNote.hidden = !keeperProfile || positions.checked;
    form.querySelector<HTMLElement>("[data-age-note]")!.hidden = isLegend;
    legendInfo.textContent = "";
    reputation.closest("label")!.hidden = !worldClass;
    description.textContent = t(isLegend ? "legendWarning" : worldClass ? "transformWorldDescription" : "transformWonderkidDescription");
    submit.disabled = true;
    preview = undefined;
    content.replaceChildren();
    const selected = options.map(input => [input.name, input.checked && (input !== goalkeeping || keeperProfile)] as const);
    const { legendReputation, ...groups } = Object.fromEntries(selected);
    if (isLegend && !selected.some(([, checked]) => checked)) {
      status.textContent = t("legendEmpty");
      return;
    }
    status.textContent = t("transformLoading");
    try {
      const next = await invoke<Preview>("preview_player_transformation", {
        playerId, preset: isLegend ? { [`${legendPlayer.value}_${mode}`]: groups } : preset.value,
        reputation: isLegend ? legendReputation : worldClass && reputation.checked,
      });
      if (sequence !== request || !dialog.open) return;
      preview = next;
      if (next.legend_abilities) {
        const [ca, pa] = next.legend_abilities;
        const date = legendPlayer.value === "bakircioglu" ? "10/01/2002" : "07/07/2001";
        legendInfo.textContent = mode === "original" ? t("legendOriginalInfo", { date, ca, pa }) : t("legendPeakInfo", { date, pa });
      }
      const number = new Intl.NumberFormat(locale);
      const percent = new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 2 });
      const row = (label: string, [before, after]: Comparison, format: (value: number) => string = number.format) =>
        `<tr><th scope="row">${escape(label)}</th><td>${format(before)}</td><td class="${before !== after ? "pending" : ""}">${format(after)}</td></tr>`;
      const role = next.role === "balanced" ? t("transformBalanced") : resolveCopy(playerRoleLabel(next.role));
      content.innerHTML = `
        <p>${escape(t("transformRole", { role }))}</p>
        <table class="transformation-preview">
          <thead><tr><th scope="col">${escape(t("transformField"))}</th><th scope="col">${escape(t("transformCurrent"))}</th><th scope="col">${escape(t("transformProposed"))}</th></tr></thead>
          <tbody>
            ${row(t("ca"), next.ca)}
            ${row(t("pa"), next.pa)}
            ${row(t("playerScoutRating"), next.scout, (value) => percent.format(value / 10000))}
            ${next.attributes.map(([key, before, after]) => row(resolveCopy(attributeLabel(key)), [before, after])).join("")}
          </tbody>
        </table>`;
      status.textContent = next.has_changes ? "" : t("transformNoChanges");
      submit.disabled = !next.has_changes;
    } catch (error) {
      if (sequence === request && dialog.open) status.textContent = editorError(error);
    }
  }

  form.addEventListener("change", () => void refresh());
  cancel.addEventListener("click", () => dialog.close());
  dialog.addEventListener("cancel", (event) => {
    if (staging) event.preventDefault();
  });
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (staging || !preview?.has_changes) return;
    const id = preview.id;
    staging = true;
    legend.disabled = preset.disabled = reputation.disabled = cancel.disabled = submit.disabled = true;
    try {
      await stage(id);
    } catch (error) {
      preview = undefined;
      status.textContent = editorError(error);
    } finally {
      staging = false;
      legend.disabled = preset.disabled = reputation.disabled = cancel.disabled = false;
    }
  });
  return (age) => {
    const note = form.querySelector<HTMLElement>("[data-age-note]")!;
    wonderkid.disabled = age == null || age > 21;
    note.textContent = age == null ? t("transformAgeUnknown") : age > 21 ? t("transformAgeLimit", { age }) : "";
    form.reset();
    form.querySelector(".transformation-content")!.scrollTop = 0;
    dialog.showModal();
    void refresh();
  };
}
