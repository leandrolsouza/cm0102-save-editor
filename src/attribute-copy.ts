import { copy } from "./profile-copy";
import { editorError } from "./editor-errors";
import { attributeGroupLabel, attributeLabel } from "./attribute-labels";
import { invoke } from "@tauri-apps/api/core";
import { mountSearchCombo, searchCombo } from "./search-combo";

type Source = { id: number; name: string; club: string | null };
type CopyRow = { key: string; group: string; before: number | null; source: number; after: number | null };

export function mountAttributeCopy(
  sheet: HTMLElement,
  destination: number,
  groups: string[],
  escape: (value: string) => string,
  fields: () => Record<string, number | null>,
  apply: (values: [string, number][]) => void,
): void {
  const trigger = sheet.querySelector<HTMLButtonElement>("[data-copy-attributes]");
  if (!trigger) return;
  const defaults = ["technical", "mental", "physical"];
  const dialog = document.createElement("dialog");
  dialog.className = "attribute-copy-dialog";
  dialog.setAttribute("aria-labelledby", "attribute-copy-heading");
  dialog.innerHTML = `
    <h2 id="attribute-copy-heading">${copy("copyAttributesFromAnotherPlayer")}</h2>
    <label for="attribute-copy-source">${copy("sourcePlayer")}</label>
    ${searchCombo("attribute-copy-source", { placeholder: copy("searchByPlayerName") })}
    <fieldset class="copy-groups" hidden>
      <legend>${copy("whatToCopy")}</legend>
      ${groups.map((group) => `<label><input type="checkbox" data-copy-group value="${escape(group)}" ${defaults.includes(group) ? "checked" : ""}> ${attributeGroupLabel(group)}</label>`).join("")}
      <label><input type="checkbox" data-copy-ca> CA</label>
      <label><input type="checkbox" data-copy-pa> PA</label>
      <button type="button" class="button copy-mark-all" data-copy-all>${copy("selectAll")}</button>
    </fieldset>
    <p class="copy-feedback muted" role="status"></p>
    <div class="copy-preview"></div>
    <div class="actions"><button type="button" class="button" data-copy-cancel>${copy("cancel")}</button>
      <button type="button" class="button primary" data-copy-apply disabled>${copy("applyToProfile")}</button></div>`;
  sheet.append(dialog);
  const input = dialog.querySelector<HTMLInputElement>("#attribute-copy-source")!;
  const choices = dialog.querySelector<HTMLFieldSetElement>(".copy-groups")!;
  const message = dialog.querySelector<HTMLElement>(".copy-feedback")!;
  const preview = dialog.querySelector<HTMLElement>(".copy-preview")!;
  const confirm = dialog.querySelector<HTMLButtonElement>("[data-copy-apply]")!;
  const excluded = new Set<string>();
  let source: Source | undefined;
  let rows: CopyRow[] = [];
  let request = 0;
  mountSearchCombo(input, {
    pageSize: 50,
    async load(query, start) {
      const page = await invoke<{ items: Source[]; total: number }>("find_players", { query, start, clubId: null });
      return { total: page.total, items: page.items.map((item) => ({
        value: item, label: item.name, detail: `${item.club ?? copy("unattached")} · #${item.id}`,
        disabled: item.id === destination,
      })) };
    },
    onSelect(item) {
      source = item;
      excluded.clear();
      void refresh();
    },
  });

  async function refresh(): Promise<void> {
    const latest = ++request;
    confirm.disabled = true;
    choices.hidden = !source;
    if (!source) {
      preview.replaceChildren();
      preview.removeAttribute("aria-busy");
      message.textContent = "";
      return;
    }
    message.textContent = copy("calculatingPreview");
    preview.setAttribute("aria-busy", "true");
    try {
      const groups = [...choices.querySelectorAll<HTMLInputElement>("[data-copy-group]:checked")].map((item) => item.value);
      const result = await invoke<CopyRow[]>("preview_attribute_copy", {
        destination, source: source.id, draft: {
          fields: fields(), groups, excluded: [...excluded],
          copyCa: choices.querySelector<HTMLInputElement>("[data-copy-ca]")!.checked,
          copyPa: choices.querySelector<HTMLInputElement>("[data-copy-pa]")!.checked,
        },
      });
      if (latest !== request || !dialog.open) return;
      rows = result;
      const focused = (document.activeElement as HTMLElement | null)?.dataset.copyField;
      preview.innerHTML = rows.length ? `
        <div class="table-frame"><table aria-label="${copy("copyPreview")}">
          <thead><tr><th scope="col">${copy("copy")}</th><th scope="col">${copy("attribute")}</th><th scope="col" class="number">${copy("current")}</th>
            <th scope="col" class="number">${copy("source")}</th><th scope="col" class="number">${copy("result")}</th></tr></thead>
          <tbody>${rows.map((row) => `<tr>
            <td><input type="checkbox" data-copy-field="${row.key}" aria-label="${copy("copyField", attributeLabel(row.key))}"
              ${row.after === null ? "disabled" : excluded.has(row.key) ? "" : "checked"}></td>
            <th scope="row">${attributeLabel(row.key)} <small>${attributeGroupLabel(row.group)}</small></th>
            <td class="number">${row.before ?? "—"}</td><td class="number">${row.source}</td>
            <td class="number ${row.after !== null && row.after !== row.source ? "pending" : ""}">${row.after ?? copy("unavailable")}</td>
          </tr>`).join("")}</tbody>
        </table></div>` : "";
      if (focused) preview.querySelector<HTMLInputElement>(`[data-copy-field="${CSS.escape(focused)}"]`)?.focus({ preventScroll: true });
      confirm.disabled = !rows.some((row) => row.after !== null && !excluded.has(row.key));
      message.textContent = !rows.length ? copy("theSelectedFieldsHaveNoDifferences")
        : rows.some((row) => row.after !== null && row.after !== row.source)
          ? copy("amberIndicatesTheClosestValueTheTarget")
          : copy("checkTheValuesBeforeApplyingThemTo");
    } catch (error) {
      if (latest !== request || !dialog.open) return;
      rows = [];
      preview.replaceChildren();
      message.textContent = editorError(error);
    } finally {
      if (latest === request) preview.removeAttribute("aria-busy");
    }
  }

  trigger.addEventListener("click", () => {
    source = undefined;
    excluded.clear();
    input.value = "";
    for (const option of choices.querySelectorAll<HTMLInputElement>("input")) option.checked = option.defaultChecked;
    void refresh();
    dialog.showModal();
    input.focus();
  });
  input.addEventListener("input", () => {
    if (!source || input.value === source.name) return;
    source = undefined;
    void refresh();
  });
  choices.addEventListener("change", () => void refresh());
  choices.querySelector("[data-copy-all]")!.addEventListener("click", () => {
    for (const option of choices.querySelectorAll<HTMLInputElement>('input[type="checkbox"]')) option.checked = true;
    excluded.clear();
    void refresh();
  });
  preview.addEventListener("change", (event) => {
    const item = event.target as HTMLInputElement;
    const key = item.dataset.copyField;
    if (!key) return;
    if (item.checked) excluded.delete(key);
    else excluded.add(key);
    if (key === "ca" || key === "goalkeeper") void refresh();
    else confirm.disabled = !rows.some((row) => row.after !== null && !excluded.has(row.key));
  });
  confirm.addEventListener("click", () => {
    const values = rows.flatMap(({ key, after }) =>
      after !== null && !excluded.has(key) ? [[key, after] as [string, number]] : []);
    if (!values.length) return;
    dialog.close();
    apply(values);
  });
  dialog.querySelector("[data-copy-cancel]")!.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => {
    ++request;
    trigger.focus({ preventScroll: true });
  });
}
