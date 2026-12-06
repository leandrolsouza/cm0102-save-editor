import { locale, t } from "./i18n";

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
