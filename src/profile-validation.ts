type Control = HTMLInputElement | HTMLSelectElement | HTMLTextAreaElement;

function isControl(element: unknown): element is Control {
  return element instanceof HTMLInputElement || element instanceof HTMLSelectElement || element instanceof HTMLTextAreaElement;
}

export function revealProfileTarget(target: HTMLElement): void {
  for (let details = target.closest("details"); details; details = details.parentElement?.closest("details") ?? null) {
    details.open = true;
  }
  target.scrollIntoView({ block: "center" });
  target.focus({ preventScroll: true });
}

export function clearProfileErrors(form: HTMLFormElement): void {
  for (const error of form.querySelectorAll<HTMLElement>("[data-profile-error]")) {
    const control = form.querySelector(`[aria-errormessage="${error.id}"]`);
    control?.removeAttribute("aria-errormessage");
    control?.removeAttribute("aria-invalid");
    (error.closest("tr[data-profile-error-row]") ?? error).remove();
  }
}

export function showProfileError(form: HTMLFormElement, error: unknown, fallback?: string): void {
  clearProfileErrors(form);
  const problem = typeof error === "object" && error !== null && "message" in error ? error : null;
  const field = problem && "field" in problem && typeof problem.field === "string" ? problem.field : fallback;
  const target = field ? form.querySelector<HTMLElement>(`#${CSS.escape(field)}`) : null;
  const message = document.createElement("p");
  message.id = `${form.id}-error`;
  message.className = "field-error";
  message.dataset.profileError = "";
  message.setAttribute("role", "alert");
  message.textContent = String(problem?.message ?? error);
  if (isControl(target)) {
    target.setAttribute("aria-invalid", "true");
    target.setAttribute("aria-errormessage", message.id);
    const row = target.closest("tr");
    if (row) {
      const errorRow = document.createElement("tr");
      errorRow.dataset.profileErrorRow = "";
      const cell = errorRow.insertCell();
      cell.colSpan = row.cells.length;
      cell.append(message);
      row.after(errorRow);
    } else {
      (target.closest(".ability-field") ?? target.parentElement)?.append(message);
    }
    revealProfileTarget(target);
  } else {
    const host = target?.querySelector<HTMLElement>("[data-section-error]") ?? target ?? form.querySelector("[data-form-error]") ?? form;
    host.append(message);
    message.tabIndex = -1;
    revealProfileTarget(message);
  }
}

export function validateProfileForm(form: HTMLFormElement): boolean {
  clearProfileErrors(form);
  for (const control of form.elements) {
    if (!isControl(control) || !control.willValidate || control.validity.valid) continue;
    const { validity } = control;
    const message = validity.customError ? control.validationMessage
      : validity.valueMissing ? "Preencha este campo."
      : validity.rangeUnderflow && control instanceof HTMLInputElement ? `Informe um valor a partir de ${control.min}.`
      : validity.rangeOverflow && control instanceof HTMLInputElement ? `Informe um valor até ${control.max}.`
      : validity.stepMismatch ? "Confira a precisão do valor informado."
      : "Confira o valor informado neste campo.";
    showProfileError(form, message, control.id || undefined);
    return false;
  }
  return true;
}
