import { formatDate, parseDate } from "./dates";
import { icon } from "./icons";
import { copy } from "./profile-copy";

function dateDigits(value: string): string {
  return value.replace(/\D/g, "");
}

export function mountDateFields(root: ParentNode): void {
  for (const input of root.querySelectorAll<HTMLInputElement>("input[data-date-input]")) {
    let separatorDeletion: "backward" | "forward" | undefined;
    input.addEventListener("beforeinput", (event) => {
      const start = input.selectionStart ?? 0;
      const end = input.selectionEnd ?? start;
      separatorDeletion = undefined;
      if (start === end) {
        if (event.inputType === "deleteContentBackward" && input.value[start - 1] === "/") separatorDeletion = "backward";
        if (event.inputType === "deleteContentForward" && input.value[start] === "/") separatorDeletion = "forward";
      }
      if (event.inputType === "insertText" && event.data?.length === 1
        && (!/^\d$/.test(event.data) || dateDigits(input.value.slice(0, start) + input.value.slice(end)).length >= 8)) {
        event.preventDefault();
      }
    });
    input.addEventListener("input", (event) => {
      let digits = dateDigits(input.value).slice(0, 8);
      let cursor = Math.min(digits.length, dateDigits(input.value.slice(0, input.selectionStart ?? input.value.length)).length);
      if (separatorDeletion && event instanceof InputEvent) {
        // Delete the adjacent digit so the regenerated slash does not trap the caret.
        if (separatorDeletion === "backward") cursor--;
        digits = digits.slice(0, cursor) + digits.slice(cursor + 1);
      }
      separatorDeletion = undefined;
      const formatted = digits.replace(/^(\d{2})(\d{2})?/, (_, day: string, month?: string) => month ? `${day}/${month}/` : `${day}/`);
      if (formatted === input.value) return;
      input.value = formatted;
      const position = cursor + Number(cursor >= 2) + Number(cursor >= 4);
      input.setSelectionRange(position, position);
    });

    const picker = document.createElement("input");
    picker.type = "date";
    if (typeof picker.showPicker !== "function") continue;
    picker.className = "date-picker-anchor";
    picker.tabIndex = -1;
    picker.setAttribute("aria-hidden", "true");

    const button = document.createElement("button");
    button.type = "button";
    button.className = "button date-picker-button";
    button.setAttribute("aria-label", copy("openCalendar"));
    button.title = copy("openCalendar");
    button.innerHTML = icon("calendar");
    button.addEventListener("click", () => {
      if (input.readOnly || input.matches(":disabled")) return;
      picker.value = parseDate(input.value) ?? "";
      picker.showPicker();
    });
    picker.addEventListener("change", () => {
      input.value = formatDate(picker.value);
      input.dispatchEvent(new Event("input", { bubbles: true }));
      input.dispatchEvent(new Event("change", { bubbles: true }));
    });

    const field = document.createElement("div");
    field.className = "date-field";
    input.before(field);
    field.append(input, picker, button);
  }
}
