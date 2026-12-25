import { fieldHelp } from "./field-help";
import { copy, exactPounds, moneyAmounts, setCopyValidity } from "./profile-copy";
import { locale } from "./i18n";
import { displayCurrency, formatMoneyInput, hasCurrencyConversion, isMoneyInputText, parseMoneyInput, poundsAmount, roundToPounds, type CurrencyUnit, type MoneyAmount } from "./currency";

export const maxWeeklyWage = Math.floor(2_147_483_647 / 52);
let nextNote = 0;
type Draft = { amount: MoneyAmount | null; entered?: { text: string; unit: CurrencyUnit; locale: string } };
type MoneyInput = { draft: Draft; preview: HTMLElement };
const editors = new WeakMap<HTMLInputElement, MoneyInput>();
const minimumPounds = -(2n ** 63n);
const maximumPounds = 2n ** 63n - 1n;

function escape(value: string): string {
  return value.replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[ch]!);
}

export function moneyMarkup(text: string): string {
  const amounts = moneyAmounts(text);
  if (amounts.length === 0) return escape(text);
  const detail = amounts.map(exactPounds).join(" · ");
  return `${escape(text)} <span class="money-help">${fieldHelp(`money-note-${++nextNote}`, copy("exactAmountInPounds"), detail, escape)}</span>`;
}

function savedDraft(value: string): Draft {
  return { amount: /^[+-]?\d+$/.test(value) ? poundsAmount(value) : null };
}

export function moneyInPounds(input: HTMLInputElement): string | null {
  const editor = editors.get(input);
  if (!editor) return input.value;
  const { amount, entered } = editor.draft;
  if (amount) return roundToPounds(amount).toString();
  return entered?.text ? null : "";
}

function updatePreview(input: HTMLInputElement, { draft, preview }: MoneyInput): void {
  const { amount, entered } = draft;
  if (!amount) {
    preview.hidden = true;
    setCopyValidity(input, entered?.text ? copy("enterAnAmountInTheSelectedCurrency") : "");
    return;
  }
  const pounds = roundToPounds(amount);
  const lower = input.min ? BigInt(input.min) : minimumPounds;
  const upper = input.max ? BigInt(input.max) : maximumPounds;
  const poundText = exactPounds(pounds.toString());
  const exact = amount.numerator === pounds * amount.denominator;
  preview.hidden = exact && !hasCurrencyConversion();
  preview.textContent = preview.hidden ? "" : copy("amountToSaveInPounds", poundText);
  setCopyValidity(input, entered && pounds < lower ? copy("moneyBelowMinimum", exactPounds(lower.toString()))
    : entered && pounds > upper ? copy("moneyAboveMaximum", exactPounds(upper.toString())) : "");
}

function renderInput(input: HTMLInputElement, editor: MoneyInput): void {
  const { amount, entered } = editor.draft;
  const sameUnit = entered && entered.unit.code === displayCurrency.code && entered.unit.rate === displayCurrency.rate;
  const display = amount && !(sameUnit && entered.locale === locale)
    ? formatMoneyInput(amount, locale, displayCurrency) : entered?.text ?? "";
  if (input.value !== display) input.value = display;
  updatePreview(input, editor);
}

export function mountMoneyInputs(root: ParentNode): void {
  for (const input of root.querySelectorAll<HTMLInputElement>("input[data-money-input]")) {
    if (editors.has(input)) continue;
    const draft = savedDraft(input.value);
    const preview = document.createElement("small");
    preview.className = "money-preview";
    preview.id = `money-save-${++nextNote}`;
    input.setAttribute("aria-describedby", [input.getAttribute("aria-describedby"), preview.id].filter(Boolean).join(" "));
    const editor = { draft, preview };
    editors.set(input, editor);
    input.type = "text";
    input.inputMode = "decimal";
    input.spellcheck = false;
    input.after(preview);
    const canEnter = (text: string) => isMoneyInputText(text, locale, !input.min || Number(input.min) < 0);
    input.addEventListener("beforeinput", (event) => {
      if (!event.data || !event.inputType.startsWith("insert")) return;
      const next = input.value.slice(0, input.selectionStart ?? 0) + event.data + input.value.slice(input.selectionEnd ?? input.value.length);
      if (!canEnter(next)) event.preventDefault();
    });
    input.addEventListener("input", () => {
      const text = input.value;
      if (!canEnter(text)) {
        renderInput(input, editor);
        return;
      }
      editor.draft = {
        amount: parseMoneyInput(text, locale, displayCurrency),
        entered: { text, unit: displayCurrency, locale },
      };
      updatePreview(input, editor);
    });
    input.addEventListener("blur", () => {
      const { amount, entered } = editor.draft;
      if (!entered || !amount || !input.validity.valid) return;
      const text = formatMoneyInput(amount, locale, displayCurrency);
      editor.draft.entered = { text, unit: displayCurrency, locale };
      input.value = text;
    });
    renderInput(input, editor);
  }
}

export function refreshMoneyInputs(): void {
  for (const input of document.querySelectorAll<HTMLInputElement>("input[data-money-input]")) {
    const editor = editors.get(input);
    if (editor) renderInput(input, editor);
  }
}

export function resetMoneyInput(input: HTMLInputElement): void {
  setMoneyInputPounds(input, "");
}

export function setMoneyInputPounds(input: HTMLInputElement, value: string): void {
  const editor = editors.get(input);
  if (!editor) {
    input.value = value;
    return;
  }
  editor.draft = savedDraft(value);
  renderInput(input, editor);
}

export function moneyFormData(form: HTMLFormElement): FormData {
  const data = new FormData(form);
  const amounts = new Map<string, string[]>();
  for (const input of form.querySelectorAll<HTMLInputElement>("input[data-money-input][name]:not(:disabled)")) {
    if (!input.name) continue;
    const values = amounts.get(input.name) ?? [];
    values.push(moneyInPounds(input) ?? input.value);
    amounts.set(input.name, values);
  }
  if (amounts.size === 0) return data;
  const converted = new FormData();
  for (const [key, value] of data) converted.append(key, amounts.get(key)?.shift() ?? value);
  return converted;
}
