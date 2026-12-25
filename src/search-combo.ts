import { copy, resolveCopy, setCopyInputLabel, setCopyValidity } from "./profile-copy";
import { editorError } from "./editor-errors";
export type SearchOption<T> = { value: T; label: string; detail?: string; disabled?: boolean };

type ComboMarkup = {
  name?: string;
  value?: string;
  choice?: string;
  describedBy?: string;
  placeholder?: string;
  disabled?: boolean;
};

function escapeAttribute(text: string): string {
  return text.replace(/[&<>"']/g, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[char]!);
}

export function searchCombo(id: string, { name, value = "", choice, describedBy, placeholder = copy("typeToSearch"), disabled }: ComboMarkup = {}): string {
  const inputLabel = resolveCopy(value);
  return `<div class="search-combo">
    <input id="${id}" type="search" role="combobox" aria-autocomplete="list" aria-expanded="false"
      aria-controls="${id}-options" ${choice === undefined ? "" : 'aria-required="true"'} ${describedBy ? `aria-describedby="${describedBy}"` : ""}
      ${name && choice === undefined ? `name="${name}"` : ""} value="${escapeAttribute(inputLabel)}"${inputLabel !== value ? ` data-copy-value="${escapeAttribute(value)}"` : ""}
      placeholder="${escapeAttribute(placeholder)}" autocomplete="off" spellcheck="false"${disabled ? " disabled" : ""}>
    ${choice === undefined ? "" : `<input type="hidden" name="${name}" value="${escapeAttribute(choice)}" data-search-choice>`}
    <div class="search-combo-popup" hidden>
      <div id="${id}-options" class="search-combo-options" role="listbox"></div>
      <small class="search-combo-status" role="status"></small>
      <div class="search-combo-pages" hidden>
        <button type="button" class="button" data-search-page="-1">${copy("previous")}</button>
        <button type="button" class="button" data-search-page="1">${copy("next")}</button>
      </div>
    </div>
  </div>`;
}

type ComboConfig<T> = {
  load: (query: string, start: number) => Promise<{ items: SearchOption<T>[]; total: number }>;
  onSelect?: (item: T) => void;
  minLength?: number;
  pageSize?: number;
  selectFirstOnEnter?: boolean;
};

export function mountSearchCombo<T>(input: HTMLInputElement, {
  load, onSelect, minLength = 2, pageSize, selectFirstOnEnter = false,
}: ComboConfig<T>) {
  const root = input.closest<HTMLElement>(".search-combo")!;
  const choice = root.querySelector<HTMLInputElement>("[data-search-choice]");
  const popup = root.querySelector<HTMLElement>(".search-combo-popup")!;
  const options = root.querySelector<HTMLElement>(".search-combo-options")!;
  const status = root.querySelector<HTMLElement>(".search-combo-status")!;
  const pages = root.querySelector<HTMLElement>(".search-combo-pages")!;
  const previous = pages.querySelector<HTMLButtonElement>('[data-search-page="-1"]')!;
  const next = pages.querySelector<HTMLButtonElement>('[data-search-page="1"]')!;
  options.setAttribute("aria-labelledby", input.labels![0].id ||= `${input.id}-label`);
  const initialLabel = input.dataset.copyValue ?? input.value;
  delete input.dataset.copyValue;
  setCopyInputLabel(input, initialLabel);
  let committed = { value: choice?.value ?? "", label: initialLabel };
  let items: SearchOption<T>[] = [];
  let start = 0;
  let active = -1;
  let request = 0;
  let timer: number | undefined;
  let selecting = false;

  function validate(): void {
    if (choice) {
      setCopyValidity(input, choice.value ? "" : copy("chooseAnOptionFromTheSearchResults"));
    }
  }

  function highlight(index: number): void {
    const row = options.children[index];
    options.children[active]?.setAttribute("aria-selected", "false");
    active = index;
    input.removeAttribute("aria-activedescendant");
    if (row) {
      row.setAttribute("aria-selected", "true");
      input.setAttribute("aria-activedescendant", row.id);
      row.scrollIntoView({ block: "nearest" });
    }
  }

  function close(): void {
    ++request;
    window.clearTimeout(timer);
    highlight(-1);
    popup.hidden = true;
    input.setAttribute("aria-expanded", "false");
    clearResults();
  }

  function clearResults(): void {
    items = [];
    options.replaceChildren();
    options.removeAttribute("aria-busy");
    pages.hidden = true;
  }

  function search(offset = 0, delay = 0): void {
    const latest = ++request;
    window.clearTimeout(timer);
    start = offset;
    const query = input.value.trim();
    popup.hidden = false;
    input.setAttribute("aria-expanded", "true");
    const box = input.getBoundingClientRect();
    const fields = input.closest(".profile-fields, .player-filters-content")?.getBoundingClientRect();
    const bottom = fields?.bottom ?? input.closest("main")?.getBoundingClientRect().bottom ?? window.innerHeight;
    const below = bottom - box.bottom;
    const above = box.top - (fields?.top ?? 0);
    const opensAbove = below < 240 && (fields ? above > below : above > 240);
    root.classList.toggle("search-combo-above", opensAbove);
    if (fields) root.style.setProperty("--search-combo-space", `${Math.max(0, (opensAbove ? above : below) - 6)}px`);
    highlight(-1);
    if (query.length < minLength) {
      clearResults();
      status.textContent = copy("minimumSearchLength", minLength);
      return;
    }
    options.setAttribute("aria-busy", "true");
    previous.disabled = next.disabled = true;
    status.textContent = copy("searching");
    timer = window.setTimeout(async () => {
      try {
        const page = await load(query, offset);
        if (request !== latest || !input.isConnected || input.matches(":disabled")) return;
        items = page.items;
        options.replaceChildren(...items.map(({ label, detail, disabled }, index) => {
          const option = document.createElement("div");
          option.id = `${options.id}-${index}`;
          option.dataset.searchOption = String(index);
          option.setAttribute("role", "option");
          option.setAttribute("aria-selected", "false");
          if (disabled) option.setAttribute("aria-disabled", "true");
          option.textContent = label;
          if (detail) {
            const description = document.createElement("small");
            description.textContent = detail;
            option.append(description);
          }
          return option;
        }));
        options.scrollTop = 0;
        const hasMore = offset + items.length < page.total;
        previous.disabled = offset === 0;
        next.disabled = !hasMore;
        pages.hidden = !pageSize || (!offset && !hasMore);
        status.textContent = items.length === 0 ? copy("noResults")
          : pageSize ? copy("pageRange", offset + 1, offset + items.length, page.total)
          : hasMore ? copy("enterMoreCharactersToNarrowTheSearch") : "";
        options.removeAttribute("aria-busy");
      } catch (error) {
        if (request === latest && input.isConnected) {
          clearResults();
          status.textContent = editorError(error);
        }
      }
    }, delay);
  }

  function update(): void {
    validate();
    selecting = true;
    input.dispatchEvent(new Event("input", { bubbles: true }));
    selecting = false;
  }

  function select(index: number): void {
    const item = items[index];
    if (options.hasAttribute("aria-busy") || !item || item.disabled) return;
    setCopyInputLabel(input, item.label);
    if (choice) choice.value = String(item.value);
    committed = { value: choice?.value ?? "", label: item.label };
    close();
    if (onSelect) onSelect(item.value);
    else update();
  }

  function movePage(step: number): void {
    if (!pageSize || (step < 0 ? previous.disabled : next.disabled)) return;
    input.focus();
    search(start + step * pageSize);
  }

  input.addEventListener("input", () => {
    if (selecting) return;
    setCopyInputLabel(input, input.value);
    if (choice) choice.value = "";
    validate();
    search(0, 140);
  });
  input.addEventListener("click", () => {
    if (popup.hidden) search();
  });
  input.addEventListener("keydown", (event) => {
    if (event.isComposing) return;
    const key = event.key;
    if (key === "ArrowDown" || key === "ArrowUp") {
      event.preventDefault();
      if (popup.hidden) {
        search();
        return;
      }
      if (options.hasAttribute("aria-busy")) return;
      const step = key === "ArrowDown" ? 1 : -1;
      let index = active < 0 && step < 0 ? items.length - 1 : active + step;
      while (items[index]?.disabled) index += step;
      if (items[index]) highlight(index);
    } else if (key === "Enter" && (!popup.hidden || onSelect)) {
      event.preventDefault();
      if (active >= 0) select(active);
      else if (selectFirstOnEnter && !popup.hidden && !options.hasAttribute("aria-busy")) {
        const first = items.findIndex((option) => !option.disabled);
        if (first >= 0) select(first);
      } else if (!choice && !onSelect) close();
    } else if (key === "Escape" && !popup.hidden) {
      event.preventDefault();
      if (choice) {
        choice.value = committed.value;
        setCopyInputLabel(input, committed.label);
        update();
      }
      close();
    } else if (pageSize && !pages.hidden && (key === "PageUp" || key === "PageDown")) {
      event.preventDefault();
      movePage(key === "PageUp" ? -1 : 1);
    }
  });
  options.addEventListener("mousedown", (event) => event.preventDefault());
  options.addEventListener("click", (event) => {
    const option = (event.target as HTMLElement).closest<HTMLElement>("[data-search-option]");
    if (option) select(Number(option.dataset.searchOption));
  });
  pages.addEventListener("click", (event) => {
    const button = (event.target as HTMLElement).closest<HTMLButtonElement>("[data-search-page]");
    if (button) movePage(Number(button.dataset.searchPage));
  });
  root.addEventListener("focusout", (event) => {
    if (!(event.relatedTarget instanceof Node) || !root.contains(event.relatedTarget)) close();
  });

  validate();
  return {
    setSelection(value: string, label: string) {
      if (choice) choice.value = value;
      setCopyInputLabel(input, label);
      committed = { value, label };
      close();
      update();
    },
    open() {
      input.focus();
      search();
    },
    reset() {
      if (choice) choice.value = "";
      input.value = "";
      committed = { value: "", label: "" };
      validate();
      close();
    },
    close,
  };
}
