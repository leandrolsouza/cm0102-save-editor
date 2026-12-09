import { invoke } from "@tauri-apps/api/core";
import { attributeLabel } from "./attribute-labels";
import { editorError } from "./editor-errors";
import { locale, t } from "./i18n";
import { playerRoleLabel, type PlayerRole } from "./player-position";
import { resolveCopy } from "./profile-copy";

export type TransformationPreset = "world_class" | "wonderkid";
type Comparison = [number, number];
type Preview = {
  id: number;
  has_changes: boolean;
  role: PlayerRole | "balanced";
  ca: Comparison;
  pa: Comparison;
  scout: Comparison;
  attributes: [string, ...Comparison][];
};

export function transformationLabel(preset: TransformationPreset): string {
  return t(preset === "world_class" ? "transformWorldClass" : "transformWonderkid");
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
          </select>
        </label>
        <small data-age-note></small>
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
    reputation.closest("label")!.hidden = !worldClass;
    description.textContent = t(worldClass ? "transformWorldDescription" : "transformWonderkidDescription");
    submit.disabled = true;
    preview = undefined;
    content.replaceChildren();
    status.textContent = t("transformLoading");
    try {
      const next = await invoke<Preview>("preview_player_transformation", {
        playerId, preset: preset.value, reputation: worldClass && reputation.checked,
      });
      if (sequence !== request || !dialog.open) return;
      preview = next;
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

  preset.addEventListener("change", () => void refresh());
  reputation.addEventListener("change", () => void refresh());
  cancel.addEventListener("click", () => dialog.close());
  dialog.addEventListener("cancel", (event) => {
    if (staging) event.preventDefault();
  });
  form.addEventListener("submit", async (event) => {
    event.preventDefault();
    if (staging || !preview?.has_changes) return;
    const id = preview.id;
    staging = true;
    preset.disabled = reputation.disabled = cancel.disabled = submit.disabled = true;
    try {
      await stage(id);
    } catch (error) {
      preview = undefined;
      status.textContent = editorError(error);
    } finally {
      staging = false;
      preset.disabled = reputation.disabled = cancel.disabled = false;
    }
  });
  return (age) => {
    const note = form.querySelector<HTMLElement>("[data-age-note]")!;
    wonderkid.disabled = age == null || age > 21;
    note.textContent = age == null ? t("transformAgeUnknown") : age > 21 ? t("transformAgeLimit", { age }) : "";
    preset.value = "world_class";
    reputation.checked = false;
    dialog.showModal();
    void refresh();
  };
}
