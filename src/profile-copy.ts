import { locale } from "./i18n";
import { profileMessages } from "./profile-messages";

type CopyKey = keyof typeof profileMessages;
type CopyArg = string | number;
type ArgumentsFor<S extends string> = S extends `${string}{${infer Index}}${infer Rest}` ? Index | ArgumentsFor<Rest> : never;
type CopyParameters<S extends string, Args extends CopyArg[] = []> =
  `${[...Args, CopyArg]["length"]}` extends ArgumentsFor<S> ? CopyParameters<S, [...Args, CopyArg]> : Args;

// A per-window prefix keeps literal text from a save out of the binding syntax.
const nonce = crypto.getRandomValues(new Uint32Array(2)).join("-");
const start = `\uE000${nonce}:`;
const end = "\uE001";
const pattern = new RegExp(start + "([^\uE000\uE001]+)" + end, "g");

function binding(key: string, args: readonly CopyArg[]): string {
  return start + encodeURIComponent(JSON.stringify([key, ...args])).replace(/'/g, "%27") + end;
}

// Profile text stays bound to its arguments while the same form stays mounted.
export function copy<K extends CopyKey>(key: K, ...args: CopyParameters<typeof profileMessages[K][0]>): string {
  return binding(key, args);
}

export function boundText(portuguese: string, english: string): string {
  return binding("literal", [portuguese, english]);
}

export function pounds(amount: number): string {
  return binding("formatPounds", [amount]);
}

export function displayInteger(value: string): string {
  return binding("formatInteger", [value]);
}

export function displayNumber(value: number, maximumFractionDigits = 0): string {
  return binding("formatNumber", [value, maximumFractionDigits]);
}

export function displayDate(value: string | null): string {
  return value ? binding("formatDate", [value]) : "—";
}

const formatters = {
  formatPounds: (value: CopyArg) => new Intl.NumberFormat(locale, { style: "currency", currency: "GBP", maximumFractionDigits: 0 }).format(Number(value)),
  formatNumber: (value: CopyArg, precision: CopyArg) => Number(value).toLocaleString(locale, { maximumFractionDigits: Number(precision) }),
  formatDate: (value: CopyArg) => new Intl.DateTimeFormat(locale, { timeZone: "UTC", day: "2-digit", month: "2-digit", year: "numeric" })
    .format(new Date(value + "T00:00:00Z")),
};

export function resolveCopy(value: string): string {
  if (!value.includes(start)) return value;
  return value.replace(pattern, (original, payload: string) => {
    let decoded: unknown;
    try {
      decoded = JSON.parse(decodeURIComponent(payload));
    } catch {
      return original;
    }
    if (!Array.isArray(decoded) || typeof decoded[0] !== "string" ||
        decoded.slice(1).some((arg) => typeof arg !== "number" && typeof arg !== "string")) return original;
    const [key, ...args] = decoded as [string, ...CopyArg[]];
    if (key === "literal") return resolveCopy(String(args[locale === "pt-BR" ? 0 : 1]));
    if (key === "formatInteger") return BigInt(args[0]).toLocaleString(locale);
    if (key === "formatPounds") return formatters.formatPounds(args[0]);
    if (key === "formatNumber") return formatters.formatNumber(args[0], args[1]);
    if (key === "formatDate") return formatters.formatDate(args[0]);
    if (!Object.hasOwn(profileMessages, key)) return original;
    return profileMessages[key as CopyKey][locale === "pt-BR" ? 0 : 1]
      .replace(/\{(\d+)\}/g, (placeholder, index: string) => {
        const arg = args[Number(index) - 1];
        return arg === undefined ? placeholder : resolveCopy(String(arg));
      });
  });
}

const textSources = new WeakMap<Text, { source: string; rendered: string }>();
const attributeSources = new WeakMap<Attr, { source: string; rendered: string }>();
const validitySources = new WeakMap<HTMLInputElement, string>();
const inputLabels = new WeakMap<HTMLInputElement, { source: string; rendered: string }>();
const localisedAttributes = ["aria-label", "aria-description", "title", "placeholder"] as const;

export function setCopyValidity(input: HTMLInputElement, message: string): void {
  if (message) validitySources.set(input, message);
  else validitySources.delete(input);
  input.setCustomValidity(resolveCopy(message));
}

export function copyValidity(input: HTMLInputElement): string {
  return validitySources.get(input) ?? input.validationMessage;
}

export function setCopyInputLabel(input: HTMLInputElement, label: string): void {
  const rendered = resolveCopy(label);
  if (label === rendered) inputLabels.delete(input);
  else inputLabels.set(input, { source: label, rendered });
  if (input.value !== rendered) input.value = rendered;
}

function updateText(node: Text): void {
  const previous = textSources.get(node);
  const source = node.data === previous?.rendered ? previous.source : node.data;
  if (!source.includes(start)) {
    textSources.delete(node);
    return;
  }
  const rendered = resolveCopy(source);
  textSources.set(node, { source, rendered });
  if (rendered !== node.data) node.data = rendered;
}

function updateAttributes(element: Element): void {
  for (const name of localisedAttributes) {
    const attribute = element.getAttributeNode(name);
    if (!attribute) continue;
    const previous = attributeSources.get(attribute);
    const source = attribute.value === previous?.rendered ? previous.source : attribute.value;
    if (!source.includes(start)) {
      attributeSources.delete(attribute);
      continue;
    }
    const rendered = resolveCopy(source);
    attributeSources.set(attribute, { source, rendered });
    if (rendered !== attribute.value) attribute.value = rendered;
  }
}

function updateTree(root: Node): void {
  if (root instanceof Text) updateText(root);
  if (root instanceof Element) updateAttributes(root);
  const nodes = document.createTreeWalker(root, NodeFilter.SHOW_TEXT | NodeFilter.SHOW_ELEMENT);
  for (let node = nodes.nextNode(); node; node = nodes.nextNode()) {
    if (node instanceof Text) updateText(node);
    else if (node instanceof Element) updateAttributes(node);
  }
}

export function refreshProfileCopy(): void {
  updateTree(document.body);
  for (const input of document.querySelectorAll<HTMLInputElement>("input")) {
    const validity = validitySources.get(input);
    if (validity) input.setCustomValidity(resolveCopy(validity));
    const label = inputLabels.get(input);
    if (label && input.value === label.rendered) setCopyInputLabel(input, label.source);
  }
}

export function observeProfileCopy(): void {
  for (const element of document.querySelectorAll<HTMLElement>("[data-copy], [data-copy-label]")) {
    const { copy: key, copyLabel } = element.dataset;
    if (key && Object.hasOwn(profileMessages, key)) element.textContent = binding(key, []);
    if (copyLabel && Object.hasOwn(profileMessages, copyLabel)) element.setAttribute("aria-label", binding(copyLabel, []));
  }
  new MutationObserver((changes) => {
    for (const change of changes) {
      if (change.type === "childList") change.addedNodes.forEach(updateTree);
      else if (change.target instanceof Text) updateText(change.target);
      else if (change.target instanceof Element) updateAttributes(change.target);
    }
  }).observe(document.body, {
    subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: [...localisedAttributes],
  });
}
