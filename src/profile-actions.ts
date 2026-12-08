import { locale, t } from "./i18n";

export type ProfileListPosition = { index: number; total: number; ids: number[] };

export function profileNeighbors({ index, total }: ProfileListPosition, kind: "player" | "staff"): string {
  const [navigation, previous, next] = kind === "player"
    ? ["playerNavigation", "previousPlayer", "nextPlayer"]
    : ["staffNavigation", "previousStaff", "nextStaff"];
  return `<div class="actions profile-neighbors" role="group" data-i18n-label="${navigation}">
    <button class="button" type="button" data-${kind}-step="-1" data-i18n-label="${previous}" ${index === 0 ? "disabled" : ""}>‹ <span data-i18n="previous"></span></button>
    <span class="muted">${index + 1} / ${total}</span>
    <button class="button" type="button" data-${kind}-step="1" data-i18n-label="${next}" ${index + 1 >= total ? "disabled" : ""}><span data-i18n="next"></span> ›</button>
  </div>`;
}

export function profileActionRow(form: string): string {
  return `<div class="profile-action-row">
    <span data-draft-status role="status"></span>
    <div class="actions">
      <button type="button" class="button" data-action="review-detail" data-i18n="review"></button>
      <button type="submit" form="${form}" class="button primary" data-prepare data-i18n="stageChanges"></button>
    </div>
  </div>`;
}

export function syncProfileEditStatus(scope: HTMLElement, status: HTMLElement, hasDraft: boolean, counts: ReadonlyMap<string, number>): void {
  const total = [...counts.values()].reduce((sum, count) => sum + count, 0);
  const text = [
    hasDraft ? t("draftStatus") : "",
    total ? t(total === 1 ? "stagedCount" : "stagedCounts", { count: total.toLocaleString(locale) }) : "",
  ].filter(Boolean).join(" · ") || t("profileNoChanges");
  if (status.textContent !== text) status.textContent = text;
  status.classList.toggle("pending", hasDraft || total > 0);
  for (const badge of scope.querySelectorAll<HTMLElement>("[data-section-count]")) {
    const count = counts.get(badge.dataset.sectionCount!) ?? 0;
    badge.hidden = count === 0;
    badge.textContent = count ? ` · ${count.toLocaleString(locale)}` : "";
  }
}
