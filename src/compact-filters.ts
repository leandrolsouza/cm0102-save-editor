import { t } from "./i18n";

export function mountCompactFilters(group: HTMLElement, activeCount: () => number): () => void {
  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "button compact-filters";
  toggle.setAttribute("aria-controls", group.id);
  toggle.setAttribute("aria-expanded", "false");
  function updateLabel() {
    const count = activeCount();
    toggle.textContent = count ? `${t("compactFilters")} (${count})` : t("compactFilters");
  }
  toggle.addEventListener("click", () => {
    const expanded = toggle.getAttribute("aria-expanded") === "true";
    toggle.setAttribute("aria-expanded", String(!expanded));
    updateLabel();
  });
  updateLabel();
  group.before(toggle);
  return updateLabel;
}
