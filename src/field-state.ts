import { moneyInPounds, moneyMarkup } from "./money-display";
import { copy } from "./profile-copy";

export function savedReference(id: string, original: string | number, staged: boolean, alwaysShow = false): string {
  const message = copy("savedWithStatus", original, staged ? " " + copy("pendingChange") : "");
  return `<small id="${id}-saved" data-reference-for="${id}"${staged ? ' class="pending"' : alwaysShow ? "" : " hidden"}>${moneyMarkup(message)}</small>`;
}

export function setEditState(control: HTMLElement, draft: boolean, staged: boolean): void {
  if (draft || staged) control.dataset.editState = draft ? "draft" : "staged";
  else delete control.dataset.editState;
}

function fieldValue(control: HTMLInputElement | HTMLSelectElement) {
  if (control instanceof HTMLInputElement) {
    if (control.type === "checkbox") return control.checked;
    if (control.hasAttribute("data-money-input")) return moneyInPounds(control);
  }
  return control.value;
}

// Compare against the mounted form, which already includes staged edits.
export function mountSavedReferences(form: HTMLFormElement): () => void {
  const references = Array.from(form.querySelectorAll<HTMLElement>("[data-reference-for]")).map(note => {
    const control = form.querySelector<HTMLInputElement | HTMLSelectElement>(`#${CSS.escape(note.dataset.referenceFor!)}`)!;
    return { control, note, initial: fieldValue(control), staged: note.classList.contains("pending"), hideWhenClean: note.hidden };
  });
  return () => {
    for (const { control, note, initial, staged, hideWhenClean } of references) {
      const draft = control.validity.badInput || fieldValue(control) !== initial;
      setEditState(control, draft, staged);
      note.hidden = !draft && hideWhenClean;
    }
  };
}
