import { invoke } from "@tauri-apps/api/core";
import { formatMoney } from "./currency";
import { locale, t } from "./i18n";
import { mountSearchCombo, searchCombo, type SearchOption } from "./search-combo";

type RivalClub = { id: number; name: string };
const labels = {
  fitness: "quickRivalFitness",
  morale: "quickRivalMorale",
  injury: "quickRivalInjury",
  cash: "quickRivalCash",
} as const;
type Effect = keyof typeof labels;
type RivalRow = {
  player: number;
  name: string;
  field: Exclude<Effect, "cash">;
  before: number;
  after: number;
  suggested: boolean;
  dislikes: ([number, string | null] | null)[] | null;
};
type RivalPlan = {
  id: number;
  effects: RivalRow[];
  balance: [number, number] | null;
  injury_slots: number;
  skipped: number;
  already_staged: number;
};
type Options = {
  load: (query: string, start: number) => Promise<{ items: SearchOption<RivalClub>[]; total: number }>;
  balance: number;
  prepare: (id: number, selected: number[], cash: boolean, slots: Record<number, number>) => Promise<void>;
  escape: (text: string) => string;
  run: (action: () => Promise<void>) => void;
  report: (message: string) => void;
};

export function rivalInputs(): string {
  return `<div class="rival-club-search">
    <label for="quick-rival-club">${t("quickRivalClub")}</label>
    ${searchCombo("quick-rival-club", { name: "rival-club", choice: "" })}
  </div>`;
}

export function rivalPreview(): string {
  return `<dialog id="quick-rival-dialog" class="quick-player-dialog quick-preset-dialog" aria-labelledby="quick-rival-heading">
    <header class="quick-picker-header">
      <h2 id="quick-rival-heading"></h2>
      <p class="muted" id="quick-rival-limits"></p>
    </header>
    <div class="quick-picker-toolbar rival-effect-controls" id="quick-rival-effects"></div>
    <div class="quick-player-list" id="quick-rival-list"></div>
    <footer class="quick-picker-footer">
      <div>
        <p id="quick-rival-count" role="status"></p>
        <p id="quick-rival-injury-count"></p>
      </div>
      <form method="dialog" class="actions">
        <button type="submit" class="button" value="cancel">${t("cancel")}</button>
        <button type="submit" class="button primary" value="apply" id="quick-rival-apply">${t("stageChanges")}</button>
      </form>
    </footer>
  </dialog>`;
}

export function mountRivalEditor(root: HTMLElement, form: HTMLFormElement, options: Options): () => void {
  const club = form.querySelector<HTMLInputElement>("#quick-rival-club")!;
  mountSearchCombo(club, {
    async load(query, start) {
      const page = await options.load(query, start);
      return { ...page, items: page.items.map((item) => ({ ...item, value: item.value.id })) };
    },
    minLength: 0,
    pageSize: 50,
    selectFirstOnEnter: true,
  });

  const dialog = root.querySelector<HTMLDialogElement>("#quick-rival-dialog")!;
  const heading = dialog.querySelector<HTMLElement>("#quick-rival-heading")!;
  const limits = dialog.querySelector<HTMLElement>("#quick-rival-limits")!;
  const controls = dialog.querySelector<HTMLElement>("#quick-rival-effects")!;
  const list = dialog.querySelector<HTMLElement>("#quick-rival-list")!;
  const count = dialog.querySelector<HTMLElement>("#quick-rival-count")!;
  const injuryCount = dialog.querySelector<HTMLElement>("#quick-rival-injury-count")!;
  const apply = dialog.querySelector<HTMLButtonElement>("#quick-rival-apply")!;
  const number = new Intl.NumberFormat(locale);
  const percent = new Intl.NumberFormat(locale, { style: "percent", maximumFractionDigits: 2 });
  const { escape } = options;
  let current: RivalPlan | undefined;

  const enabled = (field: Effect) => controls.querySelector<HTMLInputElement>(`[data-rival-effect="${field}"]`)!.checked;
  const choices = () => Array.from(list.querySelectorAll<HTMLInputElement>("input[data-rival-row]"));
  const selected = () => choices().filter((input) => input.checked && !input.disabled);
  const inputField = (input: HTMLInputElement) => current!.effects[Number(input.dataset.rivalRow)].field;

  function refresh(): void {
    if (!current) return;
    for (const input of choices()) input.disabled = !enabled(inputField(input));
    const active = selected();
    const injuries = active.filter((input) => inputField(input) === "injury").length;
    const activeRows = new Set(active.map((input) => input.dataset.rivalRow));
    let missingSlot = false;
    for (const select of list.querySelectorAll<HTMLSelectElement>("[data-rival-slot]")) {
      select.disabled = !activeRows.has(select.dataset.rivalSlot);
      missingSlot ||= !select.disabled && !select.value;
    }
    const preferences = list.querySelectorAll<HTMLElement>("[data-rival-preference]");
    const preferenceCount = Array.from(preferences).filter((element) => activeRows.has(element.dataset.rivalPreference)).length;
    const total = active.length + Number(enabled("cash")) + preferenceCount;
    count.textContent = t("quickRivalChanges", { count: number.format(total) });
    injuryCount.textContent = t("quickRivalInjuryLimit", {
      count: number.format(injuries), total: number.format(current.injury_slots),
    });
    injuryCount.hidden = !current.effects.some((row) => row.field === "injury");
    injuryCount.classList.toggle("error", injuries > current.injury_slots);
    apply.disabled = total === 0 || injuries > current.injury_slots || missingSlot;
  }

  dialog.addEventListener("change", refresh);
  dialog.addEventListener("close", () => {
    const plan = current;
    const rows = selected().map((input) => Number(input.dataset.rivalRow));
    const slots = Object.fromEntries(Array.from(list.querySelectorAll<HTMLSelectElement>("[data-rival-slot]"))
      .filter((select) => !select.disabled && select.value !== "")
      .map((select) => [Number(select.dataset.rivalSlot), Number(select.value)]));
    const cash = enabled("cash");
    current = undefined;
    if (plan && dialog.returnValue === "apply") {
      options.run(() => options.prepare(plan.id, rows, cash, slots));
    }
  });

  function values(row: RivalRow): [string, string] {
    switch (row.field) {
      case "fitness": return [percent.format(row.before / 10_000), percent.format(row.after / 10_000)];
      case "morale": return [`${row.before}/20`, `${row.after}/20`];
      case "injury": return [t("quickRivalUninjured"), t("quickRivalInjuryDays", { days: number.format(row.after) })];
    }
  }

  return () => {
    const value = new FormData(form).get("rival-club");
    if (!value) return;
    const target = { id: Number(value), name: club.value };
    options.run(async () => {
      const plan = await invoke<RivalPlan>("plan_destroy_rival", { club: target.id, balance: options.balance });
      const warnings = [
        plan.skipped ? t("quickFieldUnavailable", { count: number.format(plan.skipped) }) : "",
        plan.already_staged ? t("quickAlreadyStagedCount", { count: number.format(plan.already_staged) }) : "",
      ].filter(Boolean);
      if (!plan.effects.length && !plan.balance) {
        options.report([t("quickNoChanges"), ...warnings].join(" "));
        return;
      }
      current = plan;
      heading.textContent = `${t("quickDestroyRival")} · ${target.name}`;
      limits.textContent = warnings.join(" ");
      limits.hidden = !warnings.length;
      controls.innerHTML = (Object.keys(labels) as Effect[]).map((field) => {
        const available = field === "cash" ? !!plan.balance : plan.effects.some((row) => row.field === field);
        return `<label class="quick-check">
          <input type="checkbox" data-rival-effect="${field}" ${available ? "checked" : "disabled"}>
          ${t(labels[field])}${available ? "" : ` · ${t("quickRivalUnavailable")}`}
        </label>`;
      }).join("");
      const players = new Map<number, { name: string; rows: string[] }>();
      plan.effects.forEach((row, index) => {
        const player = players.get(row.player) ?? { name: row.name, rows: [] };
        players.set(row.player, player);
        const [before, after] = values(row);
        const dislikes = row.dislikes;
        let preference = "";
        if (dislikes) {
          const already = dislikes.some((item) => item?.[0] === target.id);
          const vacant = dislikes.indexOf(null);
          const after = `<strong class="pending">${escape(target.name)}</strong>`;
          preference = already ? `<p class="rival-preference muted">${t("quickRivalAlreadyDislikes")}</p>`
            : `<div class="rival-preference" data-rival-preference="${index}">
              ${vacant >= 0
                ? `<span>${t("quickRivalDislikeSlot", { slot: number.format(vacant + 1) })} · — → ${after}</span>`
                : `<label>${t("quickRivalReplaceDislike")} <select data-rival-slot="${index}">
                  <option value="">${t("quickRivalChooseSlot")}</option>
                  ${dislikes.map((item, slot) => `<option value="${slot}">${escape(t("quickRivalDislikeSlot", { slot: number.format(slot + 1) }))} · ${escape(item?.[1] ?? `#${item?.[0]}`)}</option>`).join("")}
                </select></label><span> → ${after}</span>`}
            </div>`;
        }
        player.rows.push(`<label class="rival-effect-row">
          <input type="checkbox" data-rival-row="${index}" ${row.suggested ? "checked" : ""}>
          <span>${t(labels[row.field])}</span>
          <span>${escape(before)} → <strong class="pending">${escape(after)}</strong></span>
          ${row.field === "injury" && row.suggested ? `<small class="quick-player-suggestion">${t("quickRivalSuggested")}</small>` : ""}
        </label>${preference}`);
      });
      list.innerHTML = `${plan.balance ? `<div class="quick-player-option rival-card" id="quick-rival-cash-preview">
        <strong>${t("quickRivalCash")}</strong>
        <span>${escape(formatMoney(plan.balance[0], locale))} → <strong class="pending">${escape(formatMoney(plan.balance[1], locale))}</strong></span>
      </div>` : ""}${[...players.values()].map(({ name, rows }, index) =>
        `<div class="quick-player-option rival-card" role="group" aria-labelledby="quick-rival-player-${index}">
          <strong id="quick-rival-player-${index}">${escape(name)}</strong>${rows.join("")}
        </div>`).join("")}`;
      list.scrollTop = 0;
      refresh();
      dialog.returnValue = "cancel";
      dialog.showModal();
    });
  };
}
