import { t } from "./i18n";

export function rating(value: number): string {
  const [band, label] = value < 1 || value > 200 ? ["unrated", t("outOfRange")]
    : value < 60 ? ["low", t("low")]
    : value < 100 ? ["moderate", t("moderate")]
    : value < 140 ? ["good", t("good")]
    : value < 170 ? ["high", t("high")]
    : ["elite", t("elite")];
  return `<span class="ability-rating rating-${band}" title="${label}">${value}</span>`;
}
