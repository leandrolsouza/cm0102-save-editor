import { invoke } from "@tauri-apps/api/core";
import { clubTerm } from "./club-translation";
import { mountDateFields } from "./date-fields";
import { formatDate, readDate } from "./dates";
import { t } from "./i18n";
import { maxWeeklyWage, moneyFormData, mountMoneyInputs } from "./money-display";
import { copy, dateInputAttributes, moneyInputLabel } from "./profile-copy";
import { showProfileError, validateProfileForm } from "./profile-validation";
import { mountSearchCombo, searchCombo } from "./search-combo";
import type { ClubChange } from "./club-profile";

type Option = { id: number; label: string; detail?: string };
export type StaffActions = {
  hire: boolean;
  move_club: boolean;
  manager_swap: boolean;
  manager_appointment: boolean;
  release: boolean;
  roles: Option[];
  colleagues: Option[];
};

export function staffAppointmentsMarkup(actions: StaffActions): string {
  const hasClubSearch = actions.hire || actions.move_club || actions.manager_swap || actions.manager_appointment;
  if (!hasClubSearch && !actions.roles.length && !actions.colleagues.length && !actions.release) return "";
  const title = actions.manager_appointment ? "staffAppointmentAction"
    : actions.hire ? "staffHireAction" : actions.manager_swap ? "staffSwapAction" : "staffMoveAction";
  return `<div class="staff-appointments">
    ${hasClubSearch ? `<form id="staff-appointment" novalidate autocomplete="off">
      <fieldset class="ground-capacity">
        <legend data-i18n="${title}"></legend>
        <label for="staff-target-club" data-i18n="club"></label>
        ${searchCombo("staff-target-club")}
        ${actions.hire || actions.manager_appointment ? `<div class="staff-contract-fields">
          <div class="club-field"><label for="staff-hire-wage">${moneyInputLabel(copy("weeklyWage2"))}</label>
            <input id="staff-hire-wage" name="wage" data-money-input type="number" min="0" max="${maxWeeklyWage}" step="1" required></div>
          <div class="club-field"><label for="staff-hire-end">${copy("contractEnd")}</label>
            <input id="staff-hire-end" name="end" ${dateInputAttributes()} required></div>
        </div>` : ""}
        <div data-form-error></div>
        <div class="actions"><button type="submit" class="button" data-i18n="stageChanges"></button></div>
      </fieldset>
    </form>` : ""}
    ${actions.release ? `<form id="staff-release">
      <fieldset class="ground-capacity">
        <legend data-i18n="staffReleaseAction"></legend>
        <div data-form-error></div>
        <div class="actions"><button type="submit" class="button" data-i18n="staffStageRelease"></button></div>
      </fieldset>
    </form>` : ""}
    ${actions.roles.length || actions.colleagues.length ? `<form id="staff-role-change" novalidate autocomplete="off">
      <fieldset class="ground-capacity">
        <legend data-i18n="staffRoleAction"></legend>
        <label for="staff-role-target" data-i18n="staffRoleAction"></label>
        <select id="staff-role-target" required><option value=""></option></select>
        <div data-form-error></div>
        <div class="actions"><button type="submit" class="button" data-i18n="stageChanges"></button></div>
      </fieldset>
    </form>` : ""}
  </div>`;
}

export function mountStaffAppointments(
  root: HTMLElement,
  actions: StaffActions,
  staff: number,
  id: number | undefined,
  run: (action: () => Promise<void>) => Promise<void>,
  done: (changes: ClubChange[]) => void,
  hasProfileDraft: () => boolean,
) {
  const clubForm = root.querySelector<HTMLFormElement>("#staff-appointment");
  const roleForm = root.querySelector<HTMLFormElement>("#staff-role-change");
  const releaseForm = root.querySelector<HTMLFormElement>("#staff-release");
  const input = clubForm?.querySelector<HTMLInputElement>("#staff-target-club");
  const role = roleForm?.querySelector<HTMLSelectElement>("#staff-role-target");
  let selected: Option | undefined;
  if (input) {
    const combo = mountSearchCombo(input, {
      minLength: 2,
      pageSize: 15,
      async load(query, start) {
        const command = actions.manager_appointment ? "find_manager_appointment_clubs"
          : actions.hire ? "find_staff_hiring_clubs"
          : actions.manager_swap ? "find_club_manager_swaps"
          : "find_staff_club_destinations";
        const args = actions.hire || actions.manager_appointment ? { id: staff } : { id, staff };
        const page = await invoke<{ total: number; items: Option[] }>(command, { ...args, query, start });
        return { total: page.total, items: page.items.map((value) => ({ value, label: value.label, detail: actions.manager_appointment && value.detail ? formatDate(value.detail) : value.detail })) };
      },
      onSelect(value) { selected = value; },
    });
    combo.setSelection("", "");
    input.addEventListener("input", () => { selected = undefined; });
  }

  function refresh(): void {
    if (!role) return;
    const value = role.value;
    role.replaceChildren(new Option(t("staffChooseRole"), ""),
      ...actions.roles.map(({ id, label }) => new Option(clubTerm(label), `role:${id}`)),
      ...actions.colleagues.map(({ id, label, detail }) => new Option(`${label} · ${clubTerm(detail ?? "")}`, `staff:${id}`)),
    );
    role.value = value;
  }
  refresh();

  if (clubForm) {
    mountDateFields(clubForm);
    mountMoneyInputs(clubForm);
    clubForm.addEventListener("submit", (event) => {
      event.preventDefault();
      void run(async () => {
        if (hasProfileDraft()) {
          showProfileError(clubForm, copy("staffPrepareDraft"));
          return;
        }
        if (!validateProfileForm(clubForm)) return;
        if (!selected) {
          showProfileError(clubForm, copy("staffChooseClub"), "staff-target-club");
          return;
        }
        try {
          if (actions.hire || actions.manager_appointment) {
            const data = moneyFormData(clubForm);
            const wage = data.get("wage");
            const end = readDate(data, "end");
            if (wage === null || !/^\d+$/.test(String(wage)) || !end) {
              showProfileError(clubForm, copy("fillInThisField"), end ? "staff-hire-wage" : "staff-hire-end");
              return;
            }
            const command = actions.manager_appointment ? "stage_manager_appointment" : "stage_staff_hire";
            done(await invoke(command, { id: selected.id, staff, wage: Number(wage), end }));
          } else if (actions.manager_swap) {
            done(await invoke("stage_club_manager_swap", { id, other: selected.id }));
          } else {
            done(await invoke("stage_staff_club_move", { id, staff, target: selected.id }));
          }
        } catch (error) {
          showProfileError(clubForm, error);
        }
      });
    });
  }

  if (roleForm && role) {
    roleForm.addEventListener("submit", (event) => {
      event.preventDefault();
      void run(async () => {
        if (hasProfileDraft()) {
          showProfileError(roleForm, copy("staffPrepareDraft"));
          return;
        }
        if (!validateProfileForm(roleForm)) return;
        const [operation, target] = role.value.split(":");
        try {
          done(operation === "role"
            ? await invoke("stage_club_staff_role_move", { id, staff, job: Number(target) })
            : await invoke("stage_club_staff_role_swap", { id, first: staff, coach: Number(target) }));
        } catch (error) {
          showProfileError(roleForm, error);
        }
      });
    });
  }
  releaseForm?.addEventListener("submit", (event) => {
    event.preventDefault();
    void run(async () => {
      if (hasProfileDraft()) {
        showProfileError(releaseForm, copy("staffPrepareDraft"));
        return;
      }
      try {
        done(await invoke("stage_staff_release", { staff }));
      } catch (error) {
        showProfileError(releaseForm, error);
      }
    });
  });
  return refresh;
}
