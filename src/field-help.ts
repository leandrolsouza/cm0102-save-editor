import { copy } from "./profile-copy";

export function fieldHelp(id: string, label: string, text: string, escape: (text: string) => string): string {
  return `<span class="field-help" data-field-help>
    <button class="field-help-button" type="button" popovertarget="${id}" popovertargetaction="show"
      aria-expanded="false" aria-label="${escape(copy("helpForField", label))}">?</button>
    <span class="field-help-popover" id="${id}" popover="auto">${escape(text)}</span>
  </span>`;
}

export function fieldHelpLabel(id: string, label: string, text: string, escape: (text: string) => string): string {
  return `<div class="field-heading"><label for="${id}">${escape(label)}</label>
    ${fieldHelp(`${id}-note`, label, text, escape)}</div>`;
}

const mountedHelp = new WeakSet<HTMLElement>();

function mountFieldHelp(root: Element): void {
  if (!("showPopover" in HTMLElement.prototype)) return;

  const items = [...root.querySelectorAll<HTMLElement>("[data-field-help]")];
  if (root instanceof HTMLElement && root.matches("[data-field-help]")) items.unshift(root);
  for (const help of items) {
    if (mountedHelp.has(help)) continue;
    mountedHelp.add(help);
    const button = help.querySelector<HTMLButtonElement>("button")!;
    const popover = help.querySelector<HTMLElement>("[popover]")!;
    const anchor = `--${popover.id}`;
    button.style.setProperty("anchor-name", anchor);
    popover.style.setProperty("position-anchor", anchor);

    let pinned = false;
    let hovered = false;
    function closePreview(): void {
      if (!pinned && !hovered && !button.matches(":focus-visible")) popover.hidePopover();
    }

    help.addEventListener("pointerenter", (event) => {
      if (event.pointerType !== "mouse") return;
      hovered = true;
      popover.showPopover();
    });
    help.addEventListener("pointerleave", () => {
      hovered = false;
      closePreview();
    });
    button.addEventListener("focus", () => {
      if (button.matches(":focus-visible")) popover.showPopover();
    });
    button.addEventListener("blur", closePreview);
    button.addEventListener("click", () => { pinned = true; });
    popover.addEventListener("toggle", () => {
      const open = popover.matches(":popover-open");
      button.setAttribute("aria-expanded", String(open));
      if (!open) pinned = false;
    });
  }
}

export function observeFieldHelp(): void {
  mountFieldHelp(document.body);
  new MutationObserver((records) => {
    for (const { addedNodes } of records) {
      for (const node of addedNodes) if (node instanceof Element && node.isConnected) mountFieldHelp(node);
    }
  }).observe(document.body, { childList: true, subtree: true });
}
