import { t } from "./i18n";
import { copy, resolveCopy, withoutPoundsUnit } from "./profile-copy";

const defaults = ["position", "club", "age", "scout", "ca", "pa"] as const;
export const extras = ["gap", "nationality", "price", "wage", "expires", "fitness", "morale"] as const;
export type ExtraColumn = typeof extras[number];
type Column = typeof defaults[number] | ExtraColumn;

export type PlayerDetails = {
  nationality: string;
  price: number | null;
  wage: number | null;
  expires: string | null;
  fitness: number | null;
  morale: number;
};

export function columnLabel(column: Column): string {
  const labels = {
    position: t("playerPosition"), club: t("club"), age: t("playerAge"),
    scout: t("playerScoutRating"), ca: t("ca"), pa: t("pa"), gap: t("abilityGap"),
    nationality: t("playerNationality"), price: withoutPoundsUnit(copy("clubAskingPrice")),
    wage: withoutPoundsUnit(copy("weeklyWage")), expires: copy("contractEnd"),
    fitness: copy("baseCondition"), morale: copy("morale"),
  };
  return resolveCopy(labels[column]);
}

export class PlayerColumns {
  private readonly key: string;
  private readonly available: Column[];
  private visible: Set<Column>;

  constructor(roster: boolean) {
    this.key = roster ? "cm0102.roster-columns" : "cm0102.player-columns";
    this.available = [...defaults.filter(key => !roster || key !== "club"), ...extras];
    this.visible = new Set(defaults);
    try {
      const saved: unknown = JSON.parse(localStorage.getItem(this.key) ?? "null");
      if (Array.isArray(saved)) this.visible = new Set(this.available.filter(key => saved.includes(key)));
    } catch { /* Defaults also work without local storage. */ }
  }

  has(key: Column) { return this.visible.has(key); }
  get additional() { return extras.filter(key => this.has(key)); }

  mount(container: HTMLElement, changed: () => void) {
    const opener = document.createElement("button");
    opener.type = "button";
    opener.className = "button column-picker";
    opener.textContent = t("tableColumns");
    opener.setAttribute("aria-haspopup", "dialog");
    const dialog = document.createElement("dialog");
    dialog.className = "column-dialog";
    dialog.setAttribute("aria-labelledby", "column-heading");
    dialog.innerHTML = `<form method="dialog">
      <h2 id="column-heading">${t("tableColumns")}</h2>
      <div class="column-options">${this.available.map(key =>
        `<label><input type="checkbox" name="${key}"> ${columnLabel(key)}</label>`).join("")}</div>
      <div class="actions"><button type="button" class="button" data-defaults>${t("restoreColumns")}</button>
        <button class="button" value="cancel">${t("cancel")}</button>
        <button class="button primary" value="apply">${t("applyColumns")}</button>
      </div></form>`;
    const boxes = [...dialog.querySelectorAll("input")];
    const populate = (values: Set<Column>) => boxes.forEach(box => box.checked = values.has(box.name as Column));
    opener.onclick = () => {
      populate(this.visible);
      dialog.returnValue = "cancel";
      dialog.showModal();
    };
    dialog.querySelector("button[data-defaults]")!.addEventListener("click", () => populate(new Set(defaults)));
    dialog.onclose = () => {
      if (dialog.returnValue !== "apply") return;
      this.visible = new Set(boxes.filter(box => box.checked).map(box => box.name as Column));
      try { localStorage.setItem(this.key, JSON.stringify([...this.visible])); } catch { /* Session only. */ }
      changed();
    };
    container.append(opener, dialog);
  }
}
