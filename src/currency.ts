// The order is the currency index in CM 01/02's game.cfg.
export const gameCurrencies = [
  ["GBP", 1], ["ARS", 1.49], ["AUD", 2.49], ["BEF", 64.26], ["BRL", 2.73],
  ["HRK", 12.11], ["DKK", 11.88], ["EUR", 1.55], ["FIM", 9.47], ["FRF", 10.45],
  ["DEM", 3.11], ["NLG", 3.51], ["GRD", 534.88], ["IEP", 1.25], ["ITL", 3083.93],
  ["JPY", 157.94], ["NOK", 13.08], ["PLN", 6.59], ["PTE", 0.31839], ["RUB", 41.71],
  ["ESP", 264.53], ["SEK", 16], ["CHF", 2.46], ["TRL", 932755.62], ["USD", 1.62], ["KRW", 1904],
] as const;

export type CurrencyCode = (typeof gameCurrencies)[number][0];
export type GameCurrency = { index: number; multiplier: number; euro_rate: number | null };
export type CurrencyChoice = CurrencyCode | "auto";

export function isCurrencyChoice(value: string | null): value is CurrencyChoice {
  return value === "auto" || gameCurrencies.some(([code]) => code === value);
}

const rates = new Map<string, number>(gameCurrencies);
const scale = 100_000;
const denominator = BigInt(scale) ** 2n;
export type CurrencyUnit = { code: CurrencyCode; rate: bigint; multiplier: number };
export type MoneyAmount = { numerator: bigint; denominator: bigint };
const poundsUnit: CurrencyUnit = { code: "GBP", rate: denominator, multiplier: 1 };
export let displayCurrency = poundsUnit;

function baseRate(code: CurrencyCode, settings: GameCurrency | null): number {
  return (code === "EUR" ? settings?.euro_rate : null) ?? rates.get(code) ?? 1;
}

export function gameAmountInPounds(amount: number, settings: GameCurrency | null): number {
  const code = gameCurrencies[settings?.index ?? 0]?.[0] ?? "GBP";
  const rate = baseRate(code, settings) * (settings?.multiplier ?? 1);
  return rate > 0 && Number.isFinite(rate) ? Math.floor(amount / rate) : amount;
}

export function configureCurrency(choice: CurrencyChoice, settings: GameCurrency | null): CurrencyCode {
  const code = choice === "auto" ? gameCurrencies[settings?.index ?? 0]?.[0] ?? "GBP" : choice;
  const multiplier = settings?.multiplier ?? 1;
  const rate = BigInt(Math.round(baseRate(code, settings) * scale)) * BigInt(Math.round(multiplier * scale));
  displayCurrency = { code, rate, multiplier };
  return code;
}

export function currencyLabel(code: CurrencyCode, locale: string): string {
  const { multiplier } = displayCurrency;
  return multiplier === 1 ? code : `${code} ×${multiplier.toLocaleString(locale, { maximumFractionDigits: 5 })}`;
}

export function hasCurrencyConversion(): boolean {
  return displayCurrency.code !== "GBP" || displayCurrency.rate !== denominator;
}

export function formatMoney(value: string | number, locale: string, exactPounds = false): string {
  const pounds = BigInt(value);
  const unit = exactPounds ? poundsUnit : displayCurrency;
  const amount = rounded(pounds * unit.rate, denominator);
  return new Intl.NumberFormat(locale, {
    style: "currency",
    currency: unit.code,
    minimumFractionDigits: 0,
    maximumFractionDigits: 0,
  }).format(amount);
}

function rounded(numerator: bigint, divisor: bigint): bigint {
  const absolute = numerator < 0n ? -numerator : numerator;
  const result = (absolute + divisor / 2n) / divisor;
  return numerator < 0n ? -result : result;
}

export function roundToPounds(amount: MoneyAmount): bigint {
  return rounded(amount.numerator, amount.denominator);
}

export function poundsAmount(value: string): MoneyAmount {
  return { numerator: BigInt(value), denominator: 1n };
}

function inputPrecision(unit: CurrencyUnit): number {
  // Preserve individual pounds even when one converted pound is below one cent.
  return unit.rate * 100n < denominator ? 3 : 2;
}

function separators(locale: string): { decimal: string; group: string } {
  const parts = new Intl.NumberFormat(locale).formatToParts(1000.1);
  return {
    decimal: parts.find(({ type }) => type === "decimal")?.value ?? ".",
    group: parts.find(({ type }) => type === "group")?.value ?? ",",
  };
}

export function isMoneyInputText(text: string, locale: string, allowNegative: boolean): boolean {
  if (text.length > 64) return false;
  const { decimal, group } = separators(locale);
  let value = text.trim();
  if (value.startsWith("+") || (allowNegative && /^[-−]/.test(value))) value = value.slice(1);
  return [...value].every((character) => /^\d$/.test(character) || character === decimal || character === group);
}

export function parseMoneyInput(text: string, locale: string, unit: CurrencyUnit): MoneyAmount | null {
  if (text.length > 64) return null;
  const value = text.trim();
  const precision = inputPrecision(unit);
  const { decimal, group } = separators(locale);
  const sign = value.startsWith("-") || value.startsWith("−") ? -1n : 1n;
  const [whole, fraction = "", ...extra] = value.replace(/^[+\-−]/, "").split(decimal);
  if (extra.length || fraction.length > precision || !/^\d*$/.test(fraction)) return null;
  const groups = whole.split(group);
  const digits = groups.join("");
  if (groups.length > 1 && (!/^\d{1,3}$/.test(groups[0]) || groups.slice(1).some((part) => !/^\d{3}$/.test(part)))) return null;
  if (!/^\d*$/.test(digits) || !(digits || fraction)) return null;
  const minor = BigInt(digits + fraction.padEnd(precision, "0"));
  const minorScale = 10n ** BigInt(precision);
  return { numerator: sign * minor * denominator, denominator: minorScale * unit.rate };
}

export function formatMoneyInput(amount: MoneyAmount, locale: string, unit: CurrencyUnit): string {
  const precision = inputPrecision(unit);
  const minorScale = 10n ** BigInt(precision);
  const minor = rounded(amount.numerator * unit.rate * minorScale, amount.denominator * denominator);
  const absolute = minor < 0n ? -minor : minor;
  const major = absolute / minorScale;
  const fraction = absolute % minorScale;
  return `${minor < 0n ? "-" : ""}${major.toLocaleString(locale)}${fraction ? separators(locale).decimal + fraction.toString().padStart(precision, "0") : ""}`;
}
