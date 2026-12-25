import { renderCompetitions, showLeagueImpacts, type CompetitionsView } from "./competitions";
import { copy, dateInputAttributes, displayDate, displayMoney, observeProfileCopy, refreshProfileCopy, resolveCopy, setCopyValidity, withoutPoundsUnit } from "./profile-copy";
import { formatDate, parseDate, readDate } from "./dates";
import { mountDateFields } from "./date-fields";
import { editorError, translatedDiagnostic } from "./editor-errors";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { mountAppearance } from "./appearance";
import { rememberWindow } from "./window-state";
import { open, save } from "@tauri-apps/plugin-dialog";
import { setupAbout } from "./about";
import { attributeGroupLabel, attributeLabel } from "./attribute-labels";
import { clubReviewLabel, clubReviewValue } from "./club-translation";
import { futureEditor, concernChanges, type Concern } from "./future";
import { mountPreferences, preferenceChanges, type PreferenceIds, type Preferences } from "./preferences";
import { historyChanges, mountCareerHistory, type CareerRow } from "./history";
import { clearProfileErrors, revealProfileTarget, showProfileError, validateProfileForm } from "./profile-validation";
import { profileActionRow, profileNeighbors, syncProfileEditStatus, type ProfileListPosition } from "./profile-actions";
import { mountSavedReferences, savedReference, setEditState } from "./field-state";
import { mountSearchCombo, searchCombo } from "./search-combo";
import { countrySearchText, directoryCountry } from "./directory-countries";
import type { ClubChange, ClubProfile, ClubSection, FinancePeriod } from "./club-profile";
import { observeFieldHelp } from "./field-help";
import { moneyFormData, moneyMarkup, mountMoneyInputs, refreshMoneyInputs } from "./money-display";
import { configureCurrency, currencyLabel, gameAmountInPounds, gameCurrencies, isCurrencyChoice, type CurrencyChoice, type GameCurrency } from "./currency";
import { readNewSuspension, readSquad, showSquad, squadChanges, suspensionChanges, wireAvailability, type SquadAvailability, type SquadState } from "./squad";
import { quickActions, mountQuickActions } from "./player-quick-actions";
import { contractChanges, loanChanges, newLoanChanges, readContract, readNewLoan, readScheduledTransfer, readTransfer, releaseChanges, scheduledTransferChanges, showContract, showFutureTransfer, showLoan, showNewLoanEditor, showRelease, showTransferEditor, transferChanges, wireContract, wireTransfers, type Contract, type FutureTransfer, type Loan, type NewLoan, type Release, type ScheduledTransfer } from "./contracts";
import { isLocale, locale, setLocale, t, translateMarkup } from "./i18n";
import { icon } from "./icons";
import { quickSquadLabel, renderOverview, type OverviewState, type QuickSquadBatch } from "./save-overview";
import { renderRecruitment, renderSquadDepth, type RecruitmentView, type SquadDepthView } from "./recruitment";
import { rating } from "./ability-rating";
import { PlayerColumns, columnLabel, type ExtraColumn, type PlayerDetails } from "./player-columns";
import { findStaffPage, mountStaffList, mountStaffProfile, readStaffProfile, staffAttributeLabel, staffAttributeReviewValue, staffPageSize, type StaffChange, type StaffList, type StaffSection } from "./staff";
import { directorySortHeading } from "./directory-sort";
import { playerPositionBadge, type PlayerPosition } from "./player-position";
import { retirementEditor, retirementText, wireRetirement, type Retirement } from "./retirement";
import { mountPlayerFilters, playerFiltersMarkup, playerFiltersPayload, type NationalityOption, type PlayerFilters, type SearchField } from "./player-filters";
import { isTransformation, mountPlayerTransformation, transformationDialog, transformationLabel } from "./player-transformation";

type SaveInfo = { name: string; path: string };
type ActiveSave = SaveInfo & { current_date: string | null; managed_clubs: Club[] };
type Club = { id: number; name: string };
type SaveSearchResult = Club & { kind: "club" | "player"; club: string | null };
type ClubDirectoryEntry = Club & { city: string | null; country: string | null; division: string | null; show_id: boolean };
type Abilities = { ca: number; pa: number };
type Player = Abilities & { id: number; name: string; club: string | null; editable: boolean; pending: Abilities | null; roster_destination: number | null; position?: PlayerPosition; age?: number; scout_rating?: number; details?: PlayerDetails };
const playerColumns = new PlayerColumns(false);
const rosterColumns = new PlayerColumns(true);
type Identity = { birth_date: string | null; nationalities: [string, string] };
type InternationalRecord = { caps: number; goals: number; primary_only: boolean | null };
type CallUp = { status: "free" } | { status: "selected"; team: string; squad: "senior" | "b" | "under21" };
const nationalSquads = { senior: "nationalSenior", b: "nationalB", under21: "nationalUnder21" } as const;
type CallUpEditor = { current: number; options: Club[] };
const internationalFields = [["caps", copy("internationalCaps")], ["goals", copy("internationalGoals")]] as const;
const eligibilityLabel = copy("restrictToPrimaryNationality");
type Attribute = { key: string; group: string; original: number; value: number; raw: number | null; original_raw: number | null; minimum: number; maximum: number; edited: boolean };
type PlayerProfile = Player & SquadAvailability & { concerns: Concern[]; teammates: [number, string][]; club_id: number | null; playing_position: PlayerPosition | null; names: [string, string, string]; pending_names: [string, string, string] | null; can_create_names: [boolean, boolean, boolean]; identity: Identity; pending_identity: Identity | null; retirement: Retirement; original_retirement: Retirement; can_edit_retirement: boolean; academy_arrival: string | null; international: InternationalRecord; pending_international: InternationalRecord | null; call_up: CallUp | null; call_up_editor: CallUpEditor | null; pending_call_up: Club | null; current_date: string | null; has_country_catalog: boolean; attributes: Attribute[]; preferences: Preferences | null; squad_state: SquadState | null; pending_squad_state: SquadState | null; quick_squad_batches: QuickSquadBatch[]; contract: Contract | null; contract_club: string | null; loan: Loan | null; release: Release | null; future_transfer: FutureTransfer | null; pending_transfer: FutureTransfer | null; scheduled_transfer: ScheduledTransfer | null; can_schedule_transfer: boolean; free_signing_date: string | null; pre_contract_date: string | null; can_create_loan: boolean; pending_new_loan: NewLoan | null; has_career_history: boolean; career_history_changes: CareerRow[] };
const nationalityLabels = [copy("primaryNationality"), copy("secondaryNationality")];
const nameLabels = [copy("firstName"), copy("surname"), copy("commonName")];
type Page<T> = { items: T[]; total: number };
type ListKind = "clubs" | "players" | "roster";
type PlayerSortField = "name" | "position" | "age" | "scout" | keyof Abilities;
type PlayerOrder = "name_desc" | `${Exclude<PlayerSortField, "name">}_${"asc" | "desc"}`;
type ListView = { kind: ListKind; query: string; start: number; club?: Club; clubProfile?: ClubView; squad?: number; fromOverview?: boolean;
  countryId?: number; clubFilter?: Club; order?: PlayerOrder; filters?: PlayerFilters };
type ReviewOrigin = { id: string; scrollTop: number };
type OverviewView = { kind: "overview" };
type IntegrityView = { kind: "integrity"; search: string; start: number };
type ProfileOrigin = IntegrityView | StaffView | StaffList | ListView | OverviewView | RecruitmentView | SquadDepthView | CompetitionsView | "review";
type ClubView = { kind: "club"; id: number; from: ProfileOrigin; section: ClubSection; name?: string; honour?: number; field?: string; groundId?: number; financePeriod?: FinancePeriod; installmentStart?: number; reviewOrigin?: ReviewOrigin; openGroups?: Set<string> };
type ProfileSection = "identity" | "national" | "attributes" | "squad" | "contract" | "preferences" | "history";
type DetailView = { kind: "detail"; id: number; from: ProfileOrigin; section?: ProfileSection;
  listPosition?: ProfileListPosition; historyStart?: number; attributeGroup?: string; reviewField?: string; reviewOrigin?: ReviewOrigin; fromMovements?: boolean };
type StaffView = { kind: "staff-profile"; id: number; from: StaffList | ClubView | "review"; name?: string; section?: StaffSection; field?: string; reviewOrigin?: ReviewOrigin; listPosition?: ProfileListPosition };
type View = IntegrityView | StaffList | StaffView | ListView | OverviewView | RecruitmentView | SquadDepthView | CompetitionsView | { kind: "welcome" } | DetailView | ClubView | { kind: "review" };

const main = document.querySelector<HTMLElement>("#main")!;
const welcome = main.querySelector<HTMLElement>(".welcome")!;
const welcomeOpen = welcome.querySelector<HTMLButtonElement>('[data-action="open"]')!;
const status = document.querySelector<HTMLElement>("#status")!;
const operationNotice = document.querySelector<HTMLElement>("#operation-notice")!;
const operationMessage = document.querySelector<HTMLElement>("#operation-message")!;
const operationAnnouncement = document.querySelector<HTMLElement>("#operation-announcement")!;
const operationStatusAnnouncement = document.querySelector<HTMLElement>("#operation-status-announcement")!;
const operationActions = document.querySelector<HTMLElement>("#operation-actions")!;
const operationRetry = document.querySelector<HTMLButtonElement>("#operation-retry")!;
const source = document.querySelector<HTMLElement>("#source")!;
const careerDate = document.querySelector<HTMLElement>("#career-date")!;
const topSearch = document.querySelector<HTMLElement>("#top-search")!;
const topSearchToggle = document.querySelector<HTMLButtonElement>("#top-search-toggle")!;
const topSearchField = document.querySelector<HTMLElement>("#top-search-field")!;
topSearchField.innerHTML = `<label class="sr-only" for="save-search" data-i18n="searchSave"></label>
  ${searchCombo("save-search")}`;
topSearchField.querySelector(".search-combo")!.insertAdjacentHTML("afterbegin", icon("search"));
const topSearchInput = topSearchField.querySelector<HTMLInputElement>("#save-search")!;
const reviewCount = document.querySelector<HTMLElement>("#review-count")!;
const reviewStatus = document.querySelector<HTMLElement>("#review-status")!;
const openButton = document.querySelector<HTMLButtonElement>("#open")!;
const sidebar = document.querySelector<HTMLElement>(".sidebar")!;
const navigation = document.querySelectorAll<HTMLButtonElement>("[data-nav]");
const replaceDialog = document.querySelector<HTMLDialogElement>("#replace-dialog")!;
const discardDialog = document.querySelector<HTMLDialogElement>("#discard-dialog")!;
const draftDialog = document.querySelector<HTMLDialogElement>("#draft-dialog")!;
const settingsDialog = document.querySelector<HTMLDialogElement>("#settings-dialog")!;
const settingsStatus = document.querySelector<HTMLElement>("#settings-status")!;
const localeSelect = document.querySelector<HTMLSelectElement>("#locale")!;
const currencySelect = document.querySelector<HTMLSelectElement>("#display-currency")!;
const currencyFolder = document.querySelector<HTMLElement>("#currency-folder")!;
const currencyInstallationButton = document.querySelector<HTMLButtonElement>("#currency-installation")!;
const currencyFromSaveButton = document.querySelector<HTMLButtonElement>("#currency-from-save")!;
const saveFilters = () => [{ name: t("saveFilter"), extensions: ["sav"] }];
const pageSize = 50;
const recentSavesKey = "cm0102.recent-saves";
const recentSavesLimit = 5;

let active: ActiveSave | null = null;
let overview: OverviewState;
let recruitment: RecruitmentView;
let squadDepth: SquadDepthView;
let competitions: CompetitionsView;
let recentSaves = loadRecentSaves();
let failedRecent: SaveInfo | undefined;
let removedRecent: { entry: SaveInfo; index: number } | undefined;
let view: View = { kind: "welcome" };
let changes: PlayerProfile[] = [];
let preferenceBatchCount = 0;
let clubChanges: ClubChange[] = [];
let staffChanges: StaffChange[] = [];
let busy = false;
let ticket = 0;
let timer: number | undefined;
let displayedClubs: Club[] = [];
let directoryCountries: { id: number; label: string }[] = [];
let nationalities: NationalityOption[] = [];
let playerSearchFields: SearchField[] = [];
let displayedPlayers: { total: number; ids: number[] } | undefined;
let exported = "";
let reviewQuery = "";
let reviewField = "";
const collapsedReviewGroups = new Set<string>();
const collapsedSearchGroups = new Set<string>();
let profileEditor: { dirty: () => boolean; prepare: () => Promise<boolean>; syncDraft?: () => void } | undefined;
function readCurrencyPreference(key: string): string | null {
  try { return localStorage.getItem(key); } catch { return null; }
}

function saveCurrencyPreference(key: string, value: string | null): void {
  try {
    if (value === null) localStorage.removeItem(key);
    else localStorage.setItem(key, value);
  } catch { /* Keep the preference for this session. */ }
}

const storedCurrency = readCurrencyPreference("cm0102.display-currency");
let currencyChoice: CurrencyChoice = isCurrencyChoice(storedCurrency) ? storedCurrency : "auto";
let currencyInstallation = readCurrencyPreference("cm0102.currency-installation");
let gameCurrency: GameCurrency | null = null;
let automaticClubCatalog: Promise<boolean> | undefined;

function escape(value: string): string {
  return value.replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[ch]!);
}

function loadRecentSaves(): SaveInfo[] {
  try {
    const stored: unknown = JSON.parse(localStorage.getItem(recentSavesKey) ?? "[]");
    if (!Array.isArray(stored)) return [];
    return stored.filter((entry): entry is SaveInfo =>
      entry && typeof entry.name === "string" && entry.name.length > 0 && typeof entry.path === "string" && entry.path.length > 0)
      .slice(0, recentSavesLimit);
  } catch {
    return [];
  }
}

function rememberSave(saveInfo: SaveInfo): void {
  storeRecentSaves([saveInfo, ...recentSaves.filter((entry) => entry.path !== saveInfo.path)].slice(0, recentSavesLimit));
}

function storeRecentSaves(entries: SaveInfo[]): boolean {
  recentSaves = entries;
  try {
    localStorage.setItem(recentSavesKey, JSON.stringify(recentSaves));
    return true;
  } catch {
    return false;
  }
}

let statusMessage = () => t("ready");
let settingsMessage: (() => string) | undefined;
type NoticeAction = { label: () => string; run: () => void };
type NotificationKind = "error" | "success";
let notification: { kind: NotificationKind; message: () => string; action?: NoticeAction; origin: HTMLElement } | undefined;
let notificationTimer: number | undefined;

function renderNotification(): void {
  if (!notification) return;
  const { kind, message, action } = notification;
  const text = resolveCopy(message());
  operationMessage.textContent = text;
  const alert = kind === "error" ? text : "";
  const status = kind === "success" ? text : "";
  if (operationAnnouncement.textContent !== alert) operationAnnouncement.textContent = alert;
  if (operationStatusAnnouncement.textContent !== status) operationStatusAnnouncement.textContent = status;
  operationNotice.dataset.kind = kind;
  operationNotice.querySelector<HTMLButtonElement>("#success-dismiss")!.hidden = kind !== "success";
  operationActions.hidden = kind === "success";
  operationRetry.textContent = action?.label() ?? "";
  operationRetry.hidden = !action;
  operationNotice.hidden = false;
}

function dismissNotification(restoreFocus = false): void {
  window.clearTimeout(notificationTimer);
  notificationTimer = undefined;
  const origin = notification?.origin;
  const hadFocus = operationNotice.contains(document.activeElement);
  notification = undefined;
  operationNotice.hidden = true;
  operationAnnouncement.textContent = "";
  operationStatusAnnouncement.textContent = "";
  if (restoreFocus && hadFocus) {
    (origin?.isConnected && !origin.matches(":disabled") ? origin : main).focus({ preventScroll: true });
  }
}

function showNotification(kind: NotificationKind, message: () => string, action?: NoticeAction): void {
  dismissNotification(true);
  const origin = document.activeElement;
  notification = { kind, message, action, origin: origin instanceof HTMLElement && origin !== document.body ? origin : main };
  renderNotification();
  if (action) operationRetry.focus({ preventScroll: true });
  if (kind === "success") notificationTimer = window.setTimeout(() => dismissNotification(true), 5000);
}

operationRetry.addEventListener("click", () => {
  if (busy || !notification?.action) return;
  const { run } = notification.action;
  dismissNotification(true);
  run();
});
document.querySelector("#operation-dismiss")!.addEventListener("click", () => dismissNotification(true));
document.querySelector("#success-dismiss")!.addEventListener("click", () => dismissNotification(true));

function notice(message: string | (() => string), error = false, action?: NoticeAction): void {
  const text = typeof message === "string" ? () => message : message;
  statusMessage = error ? () => t(active ? "opened" : "ready") : text;
  status.textContent = statusMessage();
  if (settingsDialog.open) {
    settingsMessage = text;
    settingsStatus.textContent = settingsMessage();
    settingsStatus.classList.toggle("error", error);
  } else if (error) {
    showNotification("error", text, action);
  }
}

function showSuccess(message: string | (() => string)): void {
  notice(() => t("opened"));
  showNotification("success", typeof message === "string" ? () => message : message);
}

function syncLanguage(): void {
  document.documentElement.lang = locale;
  localeSelect.value = locale;
  translateMarkup(document);
  topSearchInput.placeholder = t("searchSave");
  topSearchInput.title = topSearchToggle.title = `${t("searchSave")} (Ctrl+K)`;
  topSearchInput.setAttribute("aria-keyshortcuts", "Control+k");
  if (view.kind === "overview") showOverview();
  if (view.kind === "staff") show(view, false);
  profileEditor?.syncDraft?.();
  status.textContent = statusMessage();
  if (settingsMessage) settingsStatus.textContent = settingsMessage();
  renderNotification();
  syncChrome();
  syncCurrency();
}

function syncCurrency(): void {
  configureCurrency(currencyChoice, gameCurrency);
  refreshMoneyInputs();
  refreshProfileCopy();
  if (settingsDialog.open) renderCurrencySettings();
}

function renderCurrencySettings(): void {
  const detected = gameCurrencies[gameCurrency?.index ?? 0]?.[0] ?? "GBP";
  const names = new Intl.DisplayNames(locale, { type: "currency" });
  currencySelect.replaceChildren(
    new Option(t("automaticCurrency", { code: currencyLabel(detected, locale) }), "auto"),
    ...gameCurrencies.map(([code]) => {
      const name = names.of(code);
      const unit = currencyLabel(code, locale);
      const label = name && name !== code ? `${unit} — ${name}` : unit;
      return new Option(label, code);
    }),
  );
  currencySelect.value = currencyChoice;
  currencyFolder.textContent = currencyInstallation ?? t("currencyFolderFromSave");
  currencyFromSaveButton.hidden = currencyInstallation === null;
}

async function readGameCurrency(): Promise<void> {
  try {
    gameCurrency = await invoke<GameCurrency | null>("read_game_currency", {
      savePath: active?.path ?? null, installation: currencyInstallation,
    });
  } catch (error) {
    gameCurrency = null;
    throw error;
  } finally {
    syncCurrency();
  }
}

function syncChrome(): void {
  status.classList.toggle("working", busy);
  source.textContent = active?.name ?? "";
  source.title = active?.path ?? "";
  const date = formatDate(active?.current_date ?? null);
  careerDate.title = date ? t("careerDate", { date }) : "";
  careerDate.textContent = date ?? "";
  careerDate.hidden = !date;
  source.hidden = topSearch.hidden = openButton.hidden = sidebar.hidden = !active;
  topSearchInput.disabled = topSearchToggle.disabled = busy;
  if (busy || !active) closeTopSearch();
  openButton.disabled = welcomeOpen.disabled = busy;
  localeSelect.disabled = busy;
  currencySelect.disabled = busy;
  currencyInstallationButton.disabled = busy;
  currencyFromSaveButton.disabled = busy;
  const category = view.kind === "detail" || view.kind === "club"
    ? (typeof view.from === "string" ? view.from : view.from.kind)
    : view.kind === "staff-profile" ? (view.from === "review" ? "review" : view.from.kind === "club" ? "clubs" : "staff") : view.kind;
  for (const button of navigation) {
    button.disabled = busy || !active;
    if (button.dataset.nav === (category === "roster" ? "clubs" : category)) {
      button.setAttribute("aria-current", "page");
    } else {
      button.removeAttribute("aria-current");
    }
  }
  const count = reviewChangeCount();
  if (!count && notification?.action) dismissNotification(true);
  reviewCount.hidden = count === 0;
  reviewCount.textContent = count ? formatNumber(count) : "";
  const description = count ? reviewChangesLabel(count) : t("noChanges");
  if (reviewStatus.textContent !== description) reviewStatus.textContent = description;
}

function failure(error: unknown): void {
  notice(editorError(error), true);
}

type SaveErrorCode = "compressed" | "destinationExists" | "incomplete" | "accessError" | "invalid";
type SaveOperationError = { code: SaveErrorCode | "other"; detail: string };

function isSaveOperationError(error: unknown): error is SaveOperationError {
  return typeof error === "object" && error !== null && "code" in error && "detail" in error
    && typeof error.detail === "string"
    && ["compressed", "destinationExists", "incomplete", "accessError", "invalid", "other"].some((code) => error.code === code);
}

function showOperationError(operation: "openError" | "exportError" | "discardError", error: unknown): void {
  const { code } = isSaveOperationError(error) ? error : { code: "other" } as const;
  if (operation === "exportError" && code === "destinationExists") {
    notice(() => t("destinationExists"), true, {
      label: () => t("chooseAnotherCopyName"),
      run: () => void work(async () => { await exportCopy(); }),
    });
    return;
  }
  const diagnostic = translatedDiagnostic(error);
  if (diagnostic) {
    notice(diagnostic, true);
    return;
  }
  const message = code === "other" || (code === "invalid" && operation !== "openError")
    ? operation : code === "invalid" ? "invalidSave" : code;
  notice(() => t(message), true);
}

function setupWindowControls(): void {
  if (!isTauri()) return;

  document.addEventListener("contextmenu", (event) => event.preventDefault(), { capture: true });
  const appWindow = getCurrentWindow();
  void rememberWindow(appWindow).catch(console.warn);
  const controls = document.querySelector<HTMLElement>(".window-controls")!;
  const minimize = document.querySelector<HTMLButtonElement>("#window-minimize")!;
  const maximize = document.querySelector<HTMLButtonElement>("#window-maximize")!;
  const close = document.querySelector<HTMLButtonElement>("#window-close")!;

  async function syncMaximized(): Promise<void> {
    const maximized = await appWindow.isMaximized();
    maximize.toggleAttribute("data-maximized", maximized);
    maximize.dataset.i18nLabel = maximize.dataset.i18nTitle = maximized ? "restore" : "maximise";
    maximize.setAttribute("aria-label", t(maximized ? "restore" : "maximise"));
    maximize.title = t(maximized ? "restore" : "maximise");
  }

  minimize.addEventListener("click", () => void appWindow.minimize().catch(failure));
  maximize.addEventListener("click", () => void appWindow.toggleMaximize().catch(failure));
  close.addEventListener("click", () => void appWindow.close().catch(failure));
  void appWindow.onResized(() => void syncMaximized().catch(failure)).then(syncMaximized).catch(failure);
  controls.hidden = false;
}

async function work(action: () => Promise<void>): Promise<void> {
  if (busy) return;
  busy = true;
  syncChrome();
  try {
    await action();
  } catch (error) {
    failure(error);
  } finally {
    busy = false;
    syncChrome();
  }
}

function renderRecentSaves(): string {
  if (!recentSaves.length && !removedRecent) return "";

  const folders = recentSaves.map(({ path }) => path.slice(0, Math.max(path.lastIndexOf("\\"), path.lastIndexOf("/"))));
  const rows = recentSaves.map(({ name, path }, index) => {
    const folder = folders[index];
    const parts = folder.split(/[\\/]/);
    const separator = folder.includes("\\") ? "\\" : "/";
    const matchingFolders = folders.filter((_, other) =>
      other !== index && name.toLowerCase() === recentSaves[other].name.toLowerCase());
    let count = 2;
    // Keep enough parent folders to distinguish saves with the same name.
    while (count < parts.length && matchingFolders.some((other) =>
      other.split(/[\\/]/).slice(-count).join("/") === parts.slice(-count).join("/"))) {
      count++;
    }
    const shortFolder = parts.length > count
      ? [parts[0], "…", ...parts.slice(-count)].join(separator)
      : folder;
    const removeLabel = t("removeNamed", { name });
    const removeName = matchingFolders.length && shortFolder ? `${removeLabel} · ${shortFolder}` : removeLabel;
    return `<li>
      <button type="button" class="recent-save" data-recent-save="${index}" title="${escape(path)}"
        aria-labelledby="recent-name-${index}" aria-describedby="recent-path-${index}">
        <strong id="recent-name-${index}">${escape(name)}</strong>
        ${folder ? `<small aria-hidden="true" class="recent-folder">${escape(shortFolder)}</small>` : ""}
        <small id="recent-path-${index}" class="recent-path">${escape(path)}</small>
      </button>
      <button type="button" class="recent-remove" data-remove-recent="${index}"
        aria-label="${escape(removeName)}" title="${t("removeRecent")}">${t("remove")}</button>
    </li>`;
  }).join("");

  return `<section class="welcome-recent" aria-labelledby="recent-heading">
    <h2 id="recent-heading">${t("recent")}</h2>
    ${removedRecent ? `<div class="recent-undo">
      <p id="recent-removed">${escape(t("recentRemoved", { name: removedRecent.entry.name }))}</p>
      <button type="button" class="status-button" data-undo-recent aria-describedby="recent-removed">${t("undo")}</button>
    </div>` : ""}
    ${rows ? `<ul>${rows}</ul>` : ""}
    <p class="recent-open-error" role="alert"${failedRecent ? "" : " hidden"}>${failedRecent
      ? escape(t("openRecentError", { name: failedRecent.name })) : ""}</p>
  </section>`;
}

function show(next: View, focus = true, focusListItem?: string): void {
  window.clearTimeout(timer);
  closeTopSearch();
  profileEditor = undefined;
  view = next;
  ++ticket;
  main.scrollTop = 0;
  syncChrome();
  switch (next.kind) {
    case "welcome":
      if (!main.contains(welcome)) main.replaceChildren(welcome);
      welcome.querySelector(".welcome-recent")?.remove();
      welcome.insertAdjacentHTML("beforeend", renderRecentSaves());
      break;
    case "integrity":
      showIntegrity(next, focusListItem);
      break;
    case "review":
      showReview();
      break;
    case "overview":
      showOverview();
      break;
    case "recruitment":
      renderRecruitment(main, next, active?.managed_clubs[0], Boolean(active?.current_date), escape,
        (id) => navigate(() => show({ kind: "detail", id, from: next })), focusListItem);
      break;
    case "competitions":
      renderCompetitions(main, next, escape, change => void work(async () => {
        const command = "entrant" in change ? "stage_uefa_repair" : "promoted" in change ? "stage_extra_promotion" : "donor" in change ? "stage_uefa_quota" : "registrations" in change ? "stage_state_entries" : "preliminary" in change ? "stage_qualification_swap" : "order" in change ? "stage_league_ranking" : "selected" in change ? "stage_cup_entries" : "direct" in change ? "stage_league_movement" : "target" in change ? "stage_fixture_date"
          : "deduction" in change ? "stage_points_deduction" : "stage_club_division_swap";
        clubChanges = await invoke<ClubChange[]>(command, { ...change });
        resetReviewFilters();
        show({ kind: "review" });
      }), focusListItem);
      break;
    case "squad-depth":
      renderSquadDepth(main, next, active?.managed_clubs[0], escape, (filters) => navigate(() => {
        Object.assign(recruitment, filters);
        show(recruitment);
      }), (id) => navigate(() => show({ kind: "detail", id, from: next })), (club, years) => void work(async () => {
        changes = years === undefined
          ? await invoke<PlayerProfile[]>("clear_squad_concerns", { club })
          : await invoke<PlayerProfile[]>("stage_squad_retirement", { club, years });
        resetReviewFilters();
        show({ kind: "review" });
        showSuccess(() => t("quickPrepared"));
      }), focusListItem);
      break;
    case "staff":
      mountStaffList(main, next, escape, async (query, start) => {
        const page = await invoke<Page<ClubDirectoryEntry>>("find_club_directory", { query, start, countryId: null });
        return { total: page.total, items: page.items.map((club) => ({ id: club.id, label: club.name, detail: clubDirectoryDetail(club) })) };
      }, failure, focusListItem);
      break;
    case "staff-profile":
      void showStaffProfile(next, focusListItem);
      break;
    case "detail":
      void showDetail(next, focus && next.fromMovements && next.section === "contract");
      break;
    case "club":
      void showClub(next, focusListItem);
      break;
    default:
      showList(next, focusListItem);
  }
  if (focus) main.focus();
}

function showIntegrity(current: IntegrityView, focus?: string): void {
  const labels = {
    missing: t("integrityMissing"), unknown: t("integrityUnknown"),
    duplicate: t("integrityDuplicate"), shared: t("integrityShared"),
  };
  type Finding = {
    player: number | null; staff: number; name: string; club: string | null;
    reference: number; issue: keyof typeof labels; can_create: boolean; in_batch: boolean;
  };
  main.innerHTML = `<section class="roster-list" aria-labelledby="list-heading">
    <div class="list-title"><h1 id="list-heading">${t("integrity")}</h1></div>
    <p class="muted">${t("integrityIntro")}</p>
    <div class="integrity-batch" hidden></div>
    <div class="toolbar"><label for="audit-search">${t("integritySearch")}</label>
      <input type="search" id="audit-search" value="${escape(current.search)}" autocomplete="off"></div>
    <div id="results" aria-busy="true"><p role="status">${t("loadingList")}</p></div>
  </section>`;
  const results = main.querySelector<HTMLElement>("#results")!;
  const batch = main.querySelector<HTMLElement>(".integrity-batch")!;
  const input = main.querySelector<HTMLInputElement>("#audit-search")!;
  async function load(): Promise<void> {
    const request = ++ticket;
    results.setAttribute("aria-busy", "true");
    try {
      const page = await invoke<(Page<Finding> & { candidates: number }) | null>("preference_integrity", {
        query: current.search, start: current.start,
      });
      if (request !== ticket) return;
      batch.hidden = !page?.candidates && !preferenceBatchCount;
      if (!batch.hidden) {
        batch.innerHTML = preferenceBatchCount
          ? `<strong>${t("integrityBatchCount", { count: formatNumber(preferenceBatchCount) })}</strong>
             <button type="button" class="button" data-preference-batch="undo">${t("quickUndoBatch")}</button>`
          : `<span id="batch-description">${t("integrityBatchDescription")}</span>
             <button type="button" class="button primary" data-preference-batch="stage" aria-describedby="batch-description">${t("integrityBatch")} (${formatNumber(page!.candidates)})</button>`;
      }
      if (!page?.total) {
        results.innerHTML = `<p role="status">${!page ? t("integrityUnavailable")
          : current.search.trim() ? t("integrityNoMatch") : t("integrityClear")}</p>`;
        return;
      }
      const end = current.start + page.items.length;
      const range = t("range", { start: formatNumber(current.start + 1), end: formatNumber(end), total: formatNumber(page.total) });
      results.innerHTML = `<div class="pager"><span role="status">${range}</span>
        <div class="actions" ${page.total <= pageSize ? "hidden" : ""}>
          <button type="button" class="button" data-offset="-1" ${!current.start ? "disabled" : ""}>${t("previous")}</button>
          <button type="button" class="button" data-offset="1" ${end >= page.total ? "disabled" : ""}>${t("next")}</button>
        </div></div>
        <div class="table-frame"><table aria-labelledby="list-heading"><thead><tr>
          <th>${t("player")}</th><th>${t("club")}</th><th>staff.dat</th><th>Preferences.dat</th><th>${t("integrityIssue")}</th>
        </tr></thead><tbody>${page.items.map(row => `<tr><td>${row.player === null
          ? escape(row.name) : `<button type="button" class="row-link" data-player="${row.player}">${escape(row.name)}</button>`}</td>
          <td>${escape(row.club ?? "—")}</td><td>#${row.staff}</td><td>${row.reference}</td>
          <td>${row.in_batch ? t("integrityBatchReady") : labels[row.issue]}${row.can_create && !row.in_batch ? ` · <button type="button" class="row-link" data-player="${row.player}">${t("integrityCreate")}</button>` : ""}${row.player === null ? " · " + t("integrityAmbiguous") : ""}</td></tr>`).join("")}</tbody></table></div>`;
      results.querySelectorAll<HTMLButtonElement>("[data-offset]").forEach(button => {
        button.onclick = () => {
          current.start += Number(button.dataset.offset) * pageSize;
          show(current);
        };
      });
      if (focus) results.querySelector<HTMLElement>(focus)?.focus();
      focus = undefined;
    } catch (error) {
      if (request === ticket) results.textContent = editorError(error);
    } finally {
      if (request === ticket) results.removeAttribute("aria-busy");
    }
  }
  input.oninput = () => {
    current.search = input.value;
    current.start = 0;
    window.clearTimeout(timer);
    ++ticket;
    results.replaceChildren();
    timer = window.setTimeout(load, 150);
  };
  void load();
}

function showOverview(): void {
  if (!active) return;
  const from: OverviewView = { kind: "overview" };
  const managed = new Set(active.managed_clubs.map((club) => club.id));
  const finish = () => {
    resetReviewFilters();
    show({ kind: "review" });
    showSuccess(() => t("quickPrepared"));
  };
  renderOverview(main, overview, {
    managedClubs: active.managed_clubs,
    escape,
    openClub: (club, section) => navigate(() => show({ kind: "club", id: club.id, from, section })),
    openRoster: (club) => navigate(() => show({
      kind: "roster", query: "", start: 0, club, squad: overview.squad ?? undefined, fromOverview: true,
    })),
    run: (action) => void work(action),
    async loadNationalOffers(query, start) {
      const page = await invoke<Page<{ id: number; label: string; detail: string | null }>>("find_national_manager_offers", { query, start });
      return { total: page.total, items: page.items.map(({ id, label, detail }) => ({
        value: id, label, detail: detail && /^\d{4}-\d{2}-\d{2}$/.test(detail) ? formatDate(detail)
          : detail ? t("nationalManagerIncumbent", { name: detail }) : undefined,
      })) };
    },
    async prepareNationalOffer(id) {
      clubChanges = await invoke<ClubChange[]>("stage_national_manager_offer", { id });
      finish();
    },
    rivalBalance: gameAmountInPounds(-100_000_000, gameCurrency),
    async loadRivals(query, start) {
      const page = await invoke<Page<ClubDirectoryEntry>>("find_club_directory", { query, start, countryId: null });
      return { total: page.total, items: page.items.map((club) => ({
        value: { id: club.id, name: club.name }, label: club.name, detail: clubDirectoryDetail(club),
        disabled: managed.has(club.id),
      })) };
    },
    async prepareRival(id, selected, cash, slots) {
      ({ players: changes, clubs: clubChanges } = await invoke<{ players: PlayerProfile[]; clubs: ClubChange[] }>(
        "stage_destroy_rival", { id, selected, cash, slots },
      ));
      finish();
    },
    async prepare(id, players, target) {
      if (target === "staff") {
        staffChanges = await invoke<StaffChange[]>("stage_quick_staff", { id, staff: players });
      } else if (target === "staff_renewal") {
        clubChanges = await invoke<ClubChange[]>("stage_quick_staff_renewal", { id, staff: players });
      } else {
        const prepared = await invoke<{ players: PlayerProfile[]; clubs: ClubChange[] }>("stage_quick_squad", { id, players });
        changes = prepared.players;
        clubChanges = prepared.clubs;
      }
      finish();
    },
  });
}

function returnToReview(profile: ClubView | DetailView | StaffView): void {
  show({ kind: "review" });
  const origin = profile.reviewOrigin;
  const row = origin && main.querySelector<HTMLButtonElement>(`#${CSS.escape(origin.id)}`);
  if (row && !row.closest("[hidden]")) {
    setReviewScrollTop(origin.scrollTop);
    focusReviewItem(row);
  } else {
    const type = profile.kind === "staff-profile" ? "staff" : profile.kind === "club" ? "club" : "player";
    const group = main.querySelector<HTMLButtonElement>(`#review-${type}-${profile.id}`);
    if (group && !group.closest("[hidden]")) focusReviewItem(group);
    else main.querySelector<HTMLInputElement>("#review-search")?.focus();
  }
}

type BreadcrumbStep = { label: string; open: () => void };

function breadcrumbSteps(current: View): BreadcrumbStep[] {
  if (current.kind === "roster") {
    const parent = current.clubProfile;
    if (parent) return [
      ...breadcrumbSteps(parent),
      { label: parent.name ?? t("clubProfile"), open: () => show(parent, true,
        current.club?.id === parent.id ? '[data-action="club-roster"]' : `[data-team-id="${current.club?.id}"]`) },
    ];
    if (current.fromOverview) return [{ label: t("overviewNav"), open: () => show({ kind: "overview" }) }];
    return [{ label: t("clubs"), open: () => show(clubs, true, `[data-roster="${current.club?.id}"]`) }];
  }
  if (current.kind !== "club" && current.kind !== "detail" && current.kind !== "staff-profile") return [];
  const origin = current.from;
  if (origin === "review") return [{ label: t("review"), open: () => returnToReview(current) }];
  const labels = {
    clubs: t("clubs"), players: t("players"), roster: rosterBreadcrumb(origin.kind === "roster" ? origin : undefined),
    integrity: t("integrity"), competitions: t("competitions"), overview: t("overviewNav"), recruitment: t("recruitment"), "squad-depth": t("recruitmentDepth"),
    staff: t("staff"), "staff-profile": origin.kind === "staff-profile" ? origin.name ?? t("staff") : t("staff"),
    club: origin.kind === "club" ? origin.name ?? t("clubProfile") : t("clubProfile"),
  };
  const focus = current.kind === "staff-profile" ? `[data-open-staff="${current.id}"]`
    : current.kind === "club" ? `[${origin.kind === "staff-profile" ? "data-staff-club-profile" : "data-club"}="${current.id}"]`
      : origin.kind === "recruitment" || origin.kind === "squad-depth" ? `[data-recruit-player="${current.id}"]`
        : `[data-player="${current.id}"]${current.fromMovements ? "[data-movements]" : ":not([data-movements])"}`;
  return [...breadcrumbSteps(origin), { label: labels[origin.kind], open: () => show(origin, true, focus) }];
}

function rosterBreadcrumb(list?: ListView): string {
  if (!list || (list.clubProfile && list.club?.id === list.clubProfile.id)) return t("roster");
  return list.club ? `${t("roster")} · ${list.club.name}` : t("roster");
}

function breadcrumb(current: View, label: string): string {
  const steps = breadcrumbSteps(current);
  const separator = '<span aria-hidden="true">›</span>';
  const button = (step: BreadcrumbStep, index: number) =>
    `<button type="button" data-breadcrumb="${index}">${escape(step.label)}</button>`;
  const prefix = steps.slice(0, -1);
  return `<nav class="breadcrumb" aria-label="${t("breadcrumb")}">
    <ol>
      ${prefix.length ? `<li class="breadcrumb-overflow"><details>
        <summary aria-label="${t("breadcrumbAncestors")}">…</summary>
        <ul>${prefix.map((step, index) => `<li>${button(step, index)}</li>`).join("")}</ul>
      </details>${separator}</li>` : ""}
      ${steps.map((step, index) => `<li${index < prefix.length ? ' class="breadcrumb-prefix"' : ""}>${button(step, index)}${separator}</li>`).join("")}
      <li aria-current="page">${escape(label)}</li>
    </ol>
  </nav>`;
}

function resetReviewFilters(): void {
  reviewQuery = "";
  reviewField = "";
  collapsedReviewGroups.clear();
  collapsedSearchGroups.clear();
}

async function showStaffProfile(next: StaffView, focusItem?: string): Promise<void> {
  const request = ticket;
  main.innerHTML = '<p class="loading-state" role="status" data-i18n="loadingList"></p>';
  translateMarkup(main);
  try {
    const { person, contract, attributes, actions, pending_placement } = await readStaffProfile(next.id);
    if (request !== ticket) return;
    next.name = person.name;
    const termKeys = new Set([`staff_wage_${next.id}`, `staff_end_${next.id}`]);
    profileEditor = mountStaffProfile(main, person, contract, attributes, actions, pending_placement, escape, work, async (fields, attributes) => {
      const prepared = await invoke<{ clubs: ClubChange[]; staff: StaffChange[] }>("stage_staff_profile", { id: next.id, fields, attributes });
      clubChanges = prepared.clubs;
      staffChanges = prepared.staff;
      showSuccess(() => t("staffStaged"));
      if (view === next) show(next, false);
    }, clubChanges.filter(({ field }) => termKeys.has(field)),
    staffChanges.filter(({ id }) => id === next.id).length, (changes) => {
      clubChanges = changes;
      resetReviewFilters();
      show({ kind: "review" });
    }, next.section, (section) => { next.section = section; }, breadcrumb(next, person.name), next.listPosition);
    const field = next.field && main.querySelector<HTMLElement>(`#${CSS.escape(next.field)}`);
    next.field = undefined;
    if (field) revealProfileTarget(field);
    else if (focusItem) main.querySelector<HTMLElement>(focusItem)?.focus();
    else if (next.listPosition) main.querySelector<HTMLElement>("#staff-profile-heading")?.focus();
  } catch (error) {
    if (request !== ticket) return;
    main.innerHTML = `${breadcrumb(next, next.name ?? t("staff"))}<p class="empty" data-i18n="staffLoadError"></p>`;
    translateMarkup(main);
    failure(error);
  }
}

async function showClub(next: ClubView, focusItem?: string): Promise<void> {
  const request = ticket;
  main.innerHTML = '<p class="loading-state" role="status" data-i18n="loadingClub"></p>';
  translateMarkup(main);
  try {
    const installmentKey = next.field?.match(/^installment_edit_(\d+)$/)?.[1];
    const readProfile = () => invoke<ClubProfile>("club_profile", { id: next.id, installmentStart: next.installmentStart ?? null,
      installment: installmentKey ? Number(installmentKey) : null });
    let catalog = automaticClubCatalog;
    let catalogLoaded = await catalog;
    if (request !== ticket) return;
    let [profile, { mountClubProfile }] = await Promise.all([
      readProfile(),
      import("./club-profile"),
    ]);
    if (request !== ticket) return;
    const installation = currencyInstallation;
    if (active && (profile.needs_club_name_catalog || profile.linked_team_unresolved) && !catalog) {
      catalog = automaticClubCatalog ??= (installation
        ? invoke<number>("load_club_links", { installation })
        : invoke<number | null>("detect_club_links", { savePath: active.path })).then(
        (count) => count !== null,
        (error: unknown) => {
          if (automaticClubCatalog === catalog && view.kind === "club") failure(error);
          return false;
        },
      );
      catalogLoaded = await catalog;
      if (request !== ticket) return;
      if (catalogLoaded) profile = await readProfile();
      if (request !== ticket) return;
    }
    next.name = profile.name;
    const financePeriod = next.financePeriod ?? profile.fields.find(({ key }) => key === next.field)?.ledger?.[0] ?? "month";
    profileEditor = mountClubProfile(main, profile, () => clubChanges, next.section, breadcrumb(next, profile.name), escape, work, async (fields, section, financePeriod) => {
      clubChanges = await invoke<ClubChange[]>("stage_club", { id: next.id, fields });
      showSuccess(() => t("stagedClub"));
      if (view === next) show({ ...next, section, honour: undefined, financePeriod }, false);
    }, {
      initial: next.honour,
      async submit(edit) {
        const command = "remove" in edit ? "stage_club_podium_removal"
          : "competition" in edit ? "stage_new_club_podium" : "stage_club_podium";
        const args = "remove" in edit ? { id: edit.remove } : edit;
        clubChanges = await invoke<ClubChange[]>(command, { owner: next.id, ...args });
        profileEditor?.syncDraft?.();
        showSuccess("remove" in edit ? copy("topThreeRemovalStagedForReview") : copy("topThreeFinishStagedForReview"));
      },
    }, financePeriod, async (clause, value, games) => {
      clubChanges = await invoke<ClubChange[]>("stage_club_transfer_clause", { id: next.id, clause, value, games });
      profileEditor?.syncDraft?.();
      showSuccess(copy("clauseStagedForReview"));
    }, {
      async division(other) {
        clubChanges = await invoke<ClubChange[]>("stage_club_division_swap", { id: next.id, other });
        showSuccess(copy("divisionSwapStagedForReview"));
        if (view === next) show({ ...next, section: "history" }, false);
      },
      async state(other) {
        clubChanges = await invoke<ClubChange[]>("stage_club_state_swap", { id: next.id, other });
        showSuccess(copy("stateLeagueSwapStagedForReview"));
        if (view === next) show({ ...next, section: "history" }, false);
      },
      async staff(first, coach) {
        clubChanges = await invoke<ClubChange[]>("stage_club_staff_role_swap", { id: next.id, first, coach });
        showSuccess(copy("roleSwapStagedForReview"));
        if (view === next) show({ ...next, section: "squad" }, false);
      },
      async staffVacancy(staff, job) {
        clubChanges = await invoke<ClubChange[]>("stage_club_staff_role_move", { id: next.id, staff, job });
        showSuccess(copy("roleChangeStagedForReview"));
        if (view === next) show({ ...next, section: "squad" }, false);
      },
      async staffClub(staff, target) {
        clubChanges = await invoke<ClubChange[]>("stage_staff_club_move", { id: next.id, staff, target });
        showSuccess(copy("staffClubMoveStaged"));
        if (view === next) show({ ...next, section: "squad" }, false);
      },
      async hireStaff(staff, wage, end) {
        clubChanges = await invoke<ClubChange[]>("stage_staff_hire", { id: next.id, staff, wage, end });
        showSuccess(copy("staffHireStaged"));
        if (view === next) show({ ...next, section: "squad" }, false);
      },
      async manager(other) {
        clubChanges = await invoke<ClubChange[]>("stage_club_manager_swap", { id: next.id, other });
        showSuccess(copy("managerSwapStagedForReview"));
        if (view === next) show({ ...next, section: "squad" }, false);
      },
      async chairman(director) {
        clubChanges = await invoke<ClubChange[]>("stage_club_chairman_swap", { id: next.id, director });
        showSuccess(copy("boardSwapStagedForReview"));
        if (view === next) show({ ...next, section: "finance" }, false);
      },
    }, async (field, other, reciprocal) => {
      clubChanges = await invoke<ClubChange[]>("stage_club_rival_reciprocal", { id: next.id, field, other, reciprocal });
      showSuccess(copy("reciprocalLinkStagedForReview"));
      if (view === next) show({ ...next, section: "identity", field }, false);
    }, next.openGroups ??= new Set(), !catalogLoaded || catalog !== automaticClubCatalog);
    translateMarkup(main);
    if (focusItem) main.querySelector<HTMLElement>(focusItem)?.focus();
    let field = next.field;
    if (next.groundId !== undefined && field && next.groundId !== profile.ground?.id) {
      field = next.groundId === profile.alternate_ground?.id ? `alternate_${field}` : undefined;
    }
    if (installmentKey) field = `installment_amount_${installmentKey}`;
    if (!field && next.installmentStart !== undefined) field = "club-installments";
    const target = field && main.querySelector<HTMLElement>(
      next.reviewOrigin || !field.startsWith("rival_") ? `#${CSS.escape(field)}` : `[data-rival-reciprocal="${CSS.escape(field)}"] button`,
    );
    if (target && !target.matches(":disabled, [type=hidden]")) {
      revealProfileTarget(target);
    } else if (next.reviewOrigin && field && next.honour === undefined) {
      const section = main.querySelector<HTMLElement>(`[data-club-panel="${next.section}"]`);
      if (section) revealProfileTarget(section);
    } else if (next.reviewOrigin && next.honour === undefined) {
      main.querySelector<HTMLElement>("#club-heading")?.focus({ preventScroll: true });
    }
  } catch (error) {
    if (request !== ticket) return;
    main.innerHTML = `${breadcrumb(next, next.name ?? t("clubProfile"))}<p class="empty" data-i18n="clubError"></p>`;
    translateMarkup(main);
    failure(error);
  }
}

function showList(list: ListView, focusListItem?: string): void {
  displayedPlayers = undefined;
  const title = list.kind === "clubs" ? t("clubs") : (list.club?.name ?? t("players"));
  const label = t(list.kind === "clubs" ? "searchClub" : "searchPlayer");
  const directory = list.kind !== "roster";
  const selectedCountry = list.kind === "clubs" ? directoryCountries.find(({ id }) => id === list.countryId) : undefined;
  const directoryFilter = list.kind === "clubs" ? `
    <div class="directory-filter">
      <label for="directory-country">${t("countryFilter")}</label>
      ${searchCombo("directory-country", {
        value: selectedCountry && directoryCountry(selectedCountry.label, locale).label,
        placeholder: t("allCountries"), disabled: !directoryCountries.length,
      })}
      <button type="button" class="button" id="clear-country-filter" aria-label="${t("clearCountryFilter")}"${selectedCountry ? "" : " hidden"}>×</button>
    </div>` : list.kind === "players" ? `
    <div class="directory-filter">
      <label for="directory-club-filter">${t("club")}</label>
      ${searchCombo("directory-club-filter", { value: list.clubFilter?.name, placeholder: t("allClubs") })}
      <button type="button" class="button" id="clear-club-filter" aria-label="${t("clearClubFilter")}"${list.clubFilter ? "" : " hidden"}>×</button>
    </div>
    <button type="button" class="button" id="open-player-filters" aria-haspopup="dialog" aria-controls="player-filters-dialog">
      <span class="full-filter-label">${t("advancedPlayerFilters")}</span><span class="short-filter-label">${t("compactFilters")}</span> <span id="player-filter-count"></span>
    </button>` : "";
  main.innerHTML = `
    <section aria-labelledby="list-heading" class="${directory ? "directory-list" : "roster-list"}">
      ${list.kind === "roster" ? breadcrumb(list, rosterBreadcrumb(list)) : ""}
      <div>
      <div${directory ? ' class="directory-heading"' : ""}>
        <div class="list-title"><h1 id="list-heading">${escape(title)}</h1></div>
        ${directory ? '<div class="directory-controls">' : ""}
        <div class="${directory ? "directory-search" : "toolbar"}">
          <label for="search">${label}</label>
          <input type="search" id="search" placeholder="${t(directory ? "searchName" : "typeName")}" value="${escape(list.query)}" autocomplete="off">
          ${list.kind === "roster" ? `<label for="roster-squad">${t("team")}</label>
            <select id="roster-squad">
              <option value="">${t("all")}</option>
              <option value="1"${list.squad === 1 ? " selected" : ""}>${t("firstTeam")}</option>
              <option value="2"${list.squad === 2 ? " selected" : ""}>${t("reserves")}</option>
            </select>` : ""}
        </div>
        ${directory ? directoryFilter + "</div>" : ""}
      </div>
      ${list.kind === "players" ? playerFiltersMarkup(list.filters ?? {}, playerSearchFields, escape) : ""}
      </div>
      <div id="results" aria-busy="true"><p class="loading-state" role="status">${t("loadingList")}</p></div>
    </section>`;
  if (list.kind !== "clubs") {
    const columns = list.kind === "roster" ? rosterColumns : playerColumns;
    columns.mount(main.querySelector<HTMLElement>(".list-title")!, () => {
      const sorted = list.order?.split("_")[0] as PlayerSortField | undefined;
      if (sorted && sorted !== "name" && !columns.has(sorted)) {
        list.order = undefined;
        list.start = 0;
      }
      void loadList(list);
    });
  }
  if (list.kind === "clubs") mountCountryFilter(list);
  else if (list.kind === "players") {
    mountClubFilter(list);
    mountPlayerFilters(main, list.filters ?? {}, nationalities, (filters) => {
      list.filters = filters;
      reloadList(list);
    });
  }
  void loadList(list, focusListItem);
}

function mountCountryFilter(list: ListView): void {
  const input = main.querySelector<HTMLInputElement>("#directory-country")!;
  const clear = main.querySelector<HTMLButtonElement>("#clear-country-filter")!;
  const countries = directoryCountries.map(({ id, label }) => ({ value: id, ...directoryCountry(label, locale) }))
    .sort((a, b) => a.label.localeCompare(b.label, locale));
  const apply = (id?: number) => {
    list.countryId = id;
    clear.hidden = id === undefined;
    reloadList(list);
  };
  const combo = mountSearchCombo(input, {
    minLength: 0,
    async load(query) {
      const term = countrySearchText(query);
      const items = countries.filter(({ search }) => search.some((name) => name.includes(term)));
      return { items, total: items.length };
    },
    onSelect: apply,
  });
  input.addEventListener("blur", () => {
    const selected = countries.find(({ value }) => value === list.countryId);
    combo.setSelection(String(selected?.value ?? ""), selected?.label ?? "");
  });
  clear.addEventListener("click", () => {
    combo.reset();
    apply();
    input.focus();
  });
}

function mountClubFilter(list: ListView): void {
  const input = main.querySelector<HTMLInputElement>("#directory-club-filter")!;
  const root = input.closest<HTMLElement>(".search-combo")!;
  const clear = main.querySelector<HTMLButtonElement>("#clear-club-filter")!;
  const apply = (club?: Club) => {
    list.clubFilter = club;
    clear.hidden = !club;
    reloadList(list);
  };
  const combo = mountSearchCombo(input, {
    minLength: 0,
    pageSize,
    async load(query, start) {
      const page = await invoke<Page<ClubDirectoryEntry>>("find_club_directory", { query, start, countryId: null });
      return { total: page.total, items: page.items.map((club) => ({
        value: { id: club.id, name: club.name }, label: club.name, detail: clubDirectoryDetail(club),
      })) };
    },
    onSelect: apply,
  });
  root.addEventListener("focusout", (event) => {
    if (event.relatedTarget instanceof Node && root.contains(event.relatedTarget)) return;
    combo.setSelection(String(list.clubFilter?.id ?? ""), list.clubFilter?.name ?? "");
  });
  clear.addEventListener("click", () => {
    combo.reset();
    apply();
    input.focus();
  });
}

function clubDirectoryDetail(club: ClubDirectoryEntry): string {
  const country = club.country && directoryCountry(club.country, locale).label;
  const location = [club.city, country].filter(Boolean).join(", ") || t("clubLocationUnavailable");
  return [location, club.division, club.show_id ? t("clubSaveId", { id: club.id }) : null].filter(Boolean).join(" · ");
}

function clubDirectoryRow(club: ClubDirectoryEntry): string {
  const detail = clubDirectoryDetail(club);
  const detailId = `club-location-${club.id}`;
  return `<tr><td><button class="row-link" type="button" data-club="${club.id}">${escape(club.name)}
    <small class="club-directory-detail" id="${detailId}">${escape(detail)}</small></button></td>
    <td class="club-list-roster"><button class="row-link" type="button" data-roster="${club.id}"
      aria-label="${escape(t("rosterOf", { name: club.name }))}" aria-describedby="${detailId}">${t("roster")}</button></td></tr>`;
}

function findPlayerPage(list: ListView, start = list.start): Promise<Page<Player>> {
  const columns = list.kind === "roster" ? rosterColumns : playerColumns;
  return invoke("find_players", {
    query: list.query, start, clubId: (list.club ?? list.clubFilter)?.id ?? null,
    squad: list.squad ?? null, order: list.order ?? null, includePosition: columns.has("position"),
    includeDetails: columns.additional.some(key => key !== "gap"),
    filters: list.kind === "players" ? playerFiltersPayload(list.filters ?? {}) : null,
  });
}

function nextPlayerOrder(order: PlayerOrder | undefined, field: PlayerSortField): PlayerOrder | undefined {
  if (field === "name") return order === undefined ? "name_desc" : undefined;
  if (field === "age") return order === "age_asc" ? "age_desc" : "age_asc";
  if (field === "position") return order === "position_asc" ? "position_desc" : "position_asc";
  return order === `${field}_desc` ? `${field}_asc` : `${field}_desc`;
}

function playerSortHeading(list: ListView, field: PlayerSortField): string {
  const ability = field === "ca" || field === "pa";
  const numeric = ability || field === "scout" || field === "age";
  const label = t(field === "name" ? "player" : field === "position" ? "playerPosition"
    : field === "scout" ? "playerScoutRating" : field === "age" ? "playerAge"
    : field === "ca" ? "currentAbility" : "potentialAbility");
  const descending = list.order === `${field}_desc`;
  const ascending = list.order === `${field}_asc` || (field === "name" && list.order === undefined);
  const order = descending ? "descending" : ascending ? "ascending" : undefined;
  const next = nextPlayerOrder(list.order, field);
  const action = ability
    ? t(next?.endsWith("_asc") ? "sortAbilityAscending" : "sortAbilityDescending", { ability: label })
    : t(next?.endsWith("_desc") ? "sortColumnDescending" : "sortColumnAscending", { column: label });
  const heading = ability ? t(field) : label;
  return directorySortHeading(heading, escape(action), `data-player-order="${field}"`, order, numeric);
}

function reloadList(list: ListView, focusSelector?: string): void {
  list.start = 0;
  window.clearTimeout(timer);
  void loadList(list, focusSelector);
}

async function loadList(list: ListView, focusSelector?: string): Promise<void> {
  const request = ++ticket;
  const results = main.querySelector<HTMLElement>("#results");
  if (!results) return;
  results.setAttribute("aria-busy", "true");
  try {
    const args = { query: list.query, start: list.start };
    const page = list.kind === "clubs"
      ? await invoke<Page<ClubDirectoryEntry>>("find_club_directory", { ...args, countryId: list.countryId ?? null })
      : await findPlayerPage(list);
    if (request !== ticket) return;
    const lastStart = Math.floor(Math.max(0, page.total - 1) / pageSize) * pageSize;
    if (!page.items.length && list.start > lastStart) {
      list.start = lastStart;
      await loadList(list, focusSelector);
      return;
    }
    const isClubs = list.kind === "clubs";
    const directory = list.kind !== "roster";
    const visible = directory ? playerColumns : rosterColumns;
    const sortHeader = (key: Exclude<PlayerSortField, "name">) => visible.has(key) ? playerSortHeading(list, key) : "";
    displayedClubs = isClubs ? page.items as Club[] : [];
    displayedPlayers = isClubs ? undefined : { total: page.total, ids: page.items.map((item) => item.id) };
    const rows = isClubs
      ? (page.items as ClubDirectoryEntry[]).map(clubDirectoryRow).join("")
      : (page.items as Player[]).map((p) => playerRow(p, list.kind === "roster")).join("");
    const clubColumn = `<th scope="col">${t("club")}</th>`;
    const columns = isClubs ? `${clubColumn}<th scope="col" class="club-list-roster">${t("roster")}</th>` : `
      ${playerSortHeading(list, "name")}${sortHeader("position")}
      ${directory && visible.has("club") ? clubColumn : ""}
      ${sortHeader("age")}${sortHeader("scout")}${sortHeader("ca")}${sortHeader("pa")}
      ${visible.additional.map(key => `<th scope="col" class="extra-column">${columnLabel(key)}</th>`).join("")}
      ${list.kind === "roster" ? `<th scope="col" class="roster-actions">${t("actions")}</th>` : ""}`;
    if (page.total === 0) {
      const filtered = list.countryId !== undefined || list.clubFilter || Object.keys(list.filters ?? {}).length;
      results.innerHTML = `<p class="empty" role="status">${t(filtered ? "noFilteredResults" : "noResults")}</p>`;
    } else {
      const range = t("range", {
        start: formatNumber(list.start + 1), end: formatNumber(list.start + page.items.length), total: formatNumber(page.total),
      });
      const countKey = isClubs ? (page.total === 1 ? "clubCount" : "clubsCount")
        : (page.total === 1 ? "playerCount" : "playersCount");
      const count = t(countKey, { count: page.total === 1 ? formatNumber(1) : range });
      const pager = `<div class="${directory ? "directory-pager" : "pager"}">
        <span role="status">${directory ? count : range}</span>
        <div class="actions"${directory && page.total <= pageSize ? " hidden" : ""}>
          <button class="button" data-action="previous" type="button" ${list.start === 0 ? "disabled" : ""}>${directory ? "‹ " : ""}${t("previous")}</button>
          <button class="button" data-action="next" type="button" ${list.start + pageSize >= page.total ? "disabled" : ""}>${t("next")}${directory ? " ›" : ""}</button>
        </div>
      </div>`;
      results.innerHTML = `
        ${directory ? '<div class="directory-card">' : ""}
        <div class="table-frame${directory ? " directory-table-frame" : ""}">
          <table${directory ? ' class="directory-table"' : ""} aria-labelledby="list-heading"><thead><tr>${columns}</tr></thead><tbody>${rows}</tbody></table>
        </div>
        ${pager}
        ${directory ? '</div>' : ""}`;
    }
    if (focusSelector) {
      const button = results.querySelector<HTMLButtonElement>(focusSelector);
      const fallback = focusSelector.startsWith("[data-action") ? ".directory-pager button:enabled, .pager button:enabled" : "button:enabled";
      (button ?? results.querySelector<HTMLElement>(fallback) ?? main.querySelector<HTMLElement>("#search"))?.focus();
    }
  } catch (error) {
    if (request === ticket) {
      results.textContent = t("listError");
      failure(error);
    }
  } finally {
    if (request === ticket) results.setAttribute("aria-busy", "false");
  }
}

function extraValue(p: Player, key: ExtraColumn): string {
  const details = p.details;
  switch (key) {
    case "gap": {
      const { ca, pa } = p.pending ?? p;
      return ca > 0 && ca <= 200 && pa > 0 && pa <= 200 ? String(pa - ca) : "—";
    }
    case "wage": case "price": {
      const amount = details?.[key];
      return amount == null || amount < 0 ? "—" : displayMoney(amount);
    }
    case "nationality": return escape(details?.nationality || "—");
    case "expires": return details?.expires ? formatDate(details.expires) : "—";
    case "fitness": return details?.fitness == null ? "—" : `${formatNumber(details.fitness / 100)}%`;
    case "morale": return details?.morale == null ? "—" : String(details.morale);
  }
}

function playerRow(p: Player, roster: boolean): string {
  const visible = roster ? rosterColumns : playerColumns;
  const destination = p.roster_destination;
  const label = t(destination === 1 ? "firstTeam" : destination === 2 ? "reserves" : "linkedTeam");
  const cell = (field: keyof Abilities) => {
    const saved = p[field];
    const pending = p.pending?.[field] ?? saved;
    return `<td class="number">${rating(saved)}${pending !== saved
      ? `<span class="pending" title="${t("pendingChange")}"> → </span>${rating(pending)}`
      : ""}</td>`;
  };
  return `<tr>
    <td><button class="row-link" type="button" data-player="${p.id}">${escape(p.name)}</button></td>
    ${visible.has("position") ? `<td class="player-list-position">${p.position ? playerPositionBadge(p.position, escape) : "—"}</td>` : ""}
    ${roster || !visible.has("club") ? "" : `<td class="directory-club">${p.club ? escape(p.club) : `<span class="no-club">${t("noClub")}</span>`}</td>`}
    ${visible.has("age") ? `<td class="number">${p.age === undefined ? "—" : formatNumber(p.age)}</td>` : ""}
    ${visible.has("scout") ? `<td class="number">${p.scout_rating === undefined ? "—" : (p.scout_rating / 100).toLocaleString(locale, {
      style: "percent", minimumFractionDigits: 2, maximumFractionDigits: 2,
    })}</td>` : ""}
    ${visible.has("ca") ? cell("ca") : ""}${visible.has("pa") ? cell("pa") : ""}
    ${visible.additional.map(key => `<td data-column="${key}" class="${key === "nationality" ? "" : "number"}">${extraValue(p, key)}</td>`).join("")}
    ${roster ? `<td class="roster-actions"><button class="row-link" type="button" data-player="${p.id}" data-movements
      aria-label="${escape(t("movementsOf", { name: p.name }))}">${t("movements")}</button>${destination == null ? "" : `
      <button class="row-link" type="button" data-move-player="${p.id}" data-move-team="${destination}"
        aria-label="${escape(t("moveNamed", { name: p.name, team: label }))}">${t("moveTo", { team: label })}</button>`}</td>` : ""}
  </tr>`;
}

const profileSections = [
  ["identity", "identitySection"], ["national", "nationalSection"], ["attributes", "attributesSection"],
  ["squad", "squadSection"], ["contract", "contractSection"], ["preferences", "preferencesSection"], ["history", "historySection"],
] as const satisfies readonly (readonly [ProfileSection, string])[];

function showAttributeGroups(player: PlayerProfile, selected?: string): string {
  const groups = new Map<string, Attribute[]>();
  for (const field of player.attributes) {
    const group = groups.get(field.group);
    if (group) group.push(field);
    else groups.set(field.group, [field]);
  }
  const defaultGroup = groups.has("technical") ? "technical" : groups.keys().next().value;
  const activeGroup = selected && groups.has(selected) ? selected : defaultGroup;
  return `<nav class="attribute-nav actions" aria-label="${copy("attributeGroups")}">
    ${Array.from(groups.keys(), (group, index) => `<button type="button" class="button" data-attribute-group="${escape(group)}"
      aria-current="${group === activeGroup}" aria-controls="attribute-group-${index}">${attributeGroupLabel(group)}</button>`).join("")}
    </nav>
    ${Array.from(groups, ([group, fields], index) => `
    <div id="attribute-group-${index}" data-attribute-panel="${escape(group)}" ${group === activeGroup ? "" : "hidden"}>
      ${player.editable && fields.some((field) => field.key === "left_foot") ? `
        <div class="foot-prefs actions" aria-label="${copy("preferredFoot")}">
          <button type="button" class="button" data-foot="left">${copy("preferLeft")}</button>
          <button type="button" class="button" data-foot="right">${copy("preferRight")}</button>
          <button type="button" class="button" data-foot="both">${copy("useBoth")}</button>
        </div>` : ""}
      <div class="attribute-columns">${attributeTables(group, fields, player.editable)}</div>
    </div>`).join("")}`;
}

function attributeTables(group: string, fields: Attribute[], editable: boolean): string {
  const middle = Math.ceil(fields.length / 2);
  const columns = fields.length > 1 ? [fields.slice(0, middle), fields.slice(middle)] : [fields];
  return columns.map((column, index) => `
    <div class="table-frame"><table class="attribute-table" aria-label="${attributeGroupLabel(group)}${columns.length === 1 ? "" : " " + copy("tablePart", index + 1)}">
      <thead><tr><th scope="col">${copy("attribute")}</th><th scope="col" class="number">${copy("value")}</th>
        <th scope="col">${copy("details")}</th></tr></thead>
      <tbody>${column.map((field) => {
        const key = escape(field.key);
        return `<tr>
          <th scope="row"><label for="attribute-${key}">${attributeLabel(field.key)}</label></th>
          <td class="number"><input id="attribute-${key}" data-attribute="${key}" type="number" step="1" required
            value="${field.value}" min="${Math.min(field.minimum, field.value, field.original)}" max="${Math.max(field.maximum, field.value, field.original)}"
            ${editable ? "" : "readonly"} aria-describedby="attribute-${key}-saved"></td>
          <td><small id="attribute-${key}-saved" data-attribute-note></small>
            ${editable ? `<button class="row-link" type="button" data-reset-attribute="${key}"
              aria-label="${copy("undoField", attributeLabel(field.key))}" hidden>${copy("undo")}</button>` : ""}</td>
        </tr>`;
      }).join("")}</tbody></table></div>`).join("");
}

async function showDetail(detail: DetailView, focusMovements?: boolean): Promise<void> {
  const request = ticket;
  main.innerHTML = '<p class="loading-state" role="status" data-i18n="loadingPlayer"></p>';
  translateMarkup(main);
  try {
    const [player, { mountAttributeCopy }] = await Promise.all([
      invoke<PlayerProfile>("player", { id: detail.id }),
      import("./attribute-copy"),
    ]);
    if (request !== ticket) return;
    const hasMovements = Boolean(player.loan || player.future_transfer || player.can_schedule_transfer ||
      player.free_signing_date || player.can_create_loan || player.release);
    const hasContractSection = Boolean(player.contract || hasMovements || detail.fromMovements);
    const sections = profileSections.filter(([section]) => {
      if (section === "squad") return player.squad_state;
      if (section === "contract") return hasContractSection;
      if (section === "history") return player.has_career_history;
      return true;
    });
    if (!sections.some(([section]) => section === detail.section)) detail.section = "identity";
    const reviewField = detail.reviewField;
    detail.reviewField = undefined;
    const position = player.playing_position ? playerPositionBadge(player.playing_position, escape) : "";
    const listPosition = detail.listPosition;
    const callUpEditor = player.call_up_editor;
    const callUpChoices: Club[] = [{ id: -1, name: copy("noCallUp") }, ...(callUpEditor?.options ?? [])];
    const currentCallUp = callUpEditor?.current;
    if (currentCallUp != null && player.call_up?.status === "selected" && !callUpChoices.some(({ id }) => id === currentCallUp)) {
      callUpChoices.push({ id: currentCallUp, name: player.call_up.team });
    }
    if (player.pending_call_up && !callUpChoices.some(({ id }) => id === player.pending_call_up?.id)) {
      callUpChoices.push(player.pending_call_up);
    }
    const callUpStatus = player.call_up?.status === "selected"
      ? `${escape(player.call_up.team)} · ${copy(nationalSquads[player.call_up.squad])}`
      : copy("noCurrentCallUp");
    const identity = player.pending_identity ?? player.identity;
    const date = identity.birth_date ?? "";
    const field = (key: keyof Abilities, label: string) => `
      <div class="ability-field attribute-ability">
        <label for="${key}">${label}</label>
        <input id="${key}" name="${key}" type="number" step="1" min="${Math.min(1, player[key])}" max="${Math.max(200, player[key])}" required value="${player.pending?.[key] ?? player[key]}" aria-describedby="${key}-saved" ${player.editable ? "" : "readonly"}>
        ${savedReference(key, player[key], player.pending != null && player.pending[key] !== player[key])}
      </div>`;
    const primaryOnly = player.pending_international?.primary_only ?? player.international.primary_only;
    const transferReference = {
      askingPrice: player.squad_state?.asking_price ?? null,
      weeklyWage: player.contract?.original.wage ?? null,
    };
    main.innerHTML = `
      <section class="profile-sheet" aria-labelledby="player-heading">
        <header class="profile-header">
          ${breadcrumb(detail, player.name)}
          <div class="profile-heading">
            <div>
              <div class="player-title">
                <h1 id="player-heading" tabindex="-1">${escape(player.name)}</h1>
                <div class="player-abilities" aria-label="${copy("attributes")}"></div>
              </div>
              <p class="subtitle">${escape(player.club ?? copy("unattached"))}${position ? ` · ${position}` : ""}
                ${identity.nationalities[0] ? ` · ${escape(identity.nationalities[0])}` : ""}
                ${player.age == null ? "" : ` · ${copy("ageYears", player.age)}`}</p>
            </div>
            <div class="actions">
              ${player.editable ? quickActions : ""}
              ${listPosition ? profileNeighbors(listPosition, "player") : ""}
            </div>
          </div>
          <nav class="profile-nav actions" data-i18n-label="profileNavigation">
            ${sections.map(([id, label]) => `<button type="button" class="button" aria-controls="profile-${id}"
              data-profile-section="${id}"><span data-i18n="${label}"></span><small data-section-count="${id}" hidden></small></button>`).join("")}
          </nav>
        </header>
        <div class="profile-fields" role="region" aria-labelledby="player-heading" tabindex="0">
        <form id="player-profile" aria-labelledby="player-heading" autocomplete="off" novalidate>
          <section id="profile-identity" class="panel profile-section" aria-labelledby="profile-identity-heading">
          <div class="identity-heading">
            <h2 id="profile-identity-heading" tabindex="-1">${copy("identity")}</h2>
            ${player.editable ? `<p class="muted">${player.can_create_names.every(Boolean) ? copy("enterANameOrChooseASuggestion") : copy("typeToSearchNamesInThisSave")}</p>` : ""}
          </div>
          ${retirementEditor(player.retirement, player.original_retirement, player.can_edit_retirement)}
          ${player.academy_arrival ? `<p class="muted">${copy("academyArrivalDate", displayDate(player.academy_arrival))}</p>` : ""}
          <div class="field-grid identity-grid identity-names">${nameLabels.map((label, index) => {
            const id = `name-${index}`;
            const original = player.names[index];
            const value = player.pending_names?.[index] ?? original;
            return `<div class="ability-field">
              <label for="${id}">${label}</label>
              <div class="field-body">
                ${player.editable ? searchCombo(id, { name: id, value, describedBy: `${id}-saved` })
                  : `<input id="${id}" name="${id}" value="${escape(value)}" aria-describedby="${id}-saved" readonly>`}
                ${savedReference(id, original || "—", value !== original)}
                ${player.editable && !player.can_create_names[index] ? `<small>${copy("useTheSuggestions")}</small>` : ""}
              </div>
            </div>`;
          }).join("")}</div>
          <div class="field-grid identity-grid identity-demographics">
            <div class="ability-field identity-birth">
              <label for="birth-date">${copy("dateOfBirth")}</label>
              <div class="field-body">
                <input id="birth-date" name="birth-date" ${dateInputAttributes(date)}
                  ${player.editable && player.current_date ? "" : "readonly"} aria-describedby="birth-date-format birth-date-saved">
                <small id="birth-date-format" class="muted" data-i18n="birthDateFormat"></small>
                ${savedReference("birth-date", displayDate(player.identity.birth_date), identity.birth_date !== player.identity.birth_date)}
              </div>
            </div>
            ${nationalityLabels.map((label, index) => {
              const id = `nation-${index}`;
              const original = player.identity.nationalities[index];
              const value = identity.nationalities[index];
              const editable = player.editable && player.has_country_catalog;
              return `<div class="ability-field">
                <label for="${id}">${label}</label>
                <div class="field-body">
                  ${editable ? searchCombo(id, { name: id, value, describedBy: `${id}-saved` })
                    : `<input id="${id}" name="${id}" value="${escape(value)}" aria-describedby="${id}-saved" readonly>`}
                  ${savedReference(id, original || "—", value !== original)}
                </div>
              </div>`;
            }).join("")}
          </div>
          </section>
          <section id="profile-national" class="panel profile-section" aria-labelledby="profile-national-heading">
            <h2 id="profile-national-heading" tabindex="-1">${copy("international2")}</h2>
            <div class="field-grid national-row">
              ${player.call_up_editor || player.call_up ? `<div class="ability-field national-call-up">
                ${player.call_up_editor ? `<label for="call-up-team">${copy("internationalCallUp")}</label>
                <div class="field-body">
                  <select id="call-up-team" ${player.call_up ? 'aria-describedby="call-up-saved"' : ""}>
                    ${callUpChoices.map(({ id, name }) =>
                      `<option value="${id}" ${id === (player.pending_call_up?.id ?? currentCallUp) ? "selected" : ""}>${escape(name)}</option>`
                    ).join("")}
                  </select>
                  ${player.call_up ? `<small id="call-up-saved">${copy("savedFieldValue", callUpStatus)}</small>` : ""}
                </div>`
                  : `<strong>${copy("internationalCallUp")}</strong><div class="field-body">${callUpStatus}</div>`}
              </div>` : ""}
              ${internationalFields.map(([key, label]) => {
                const original = player.international[key];
                const value = player.pending_international?.[key] ?? original;
                return `<div class="ability-field">
                  <label for="international-${key}">${label}</label>
                  <div class="field-body">
                    <input id="international-${key}" name="international-${key}" type="number" min="0" max="255" step="1"
                      required value="${value}" aria-describedby="international-${key}-saved" ${player.editable ? "" : "readonly"}>
                    ${savedReference(`international-${key}`, original, value !== original)}
                  </div>
                </div>`;
              }).join("")}
            </div>
            <p class="muted" id="international-limit" role="status" hidden>${copy("internationalCounterLimit")}</p>
            ${primaryOnly === null ? "" : `<div class="ability-field national-eligibility">
              <label><input id="international-primary-only" name="international-primary-only" type="checkbox"
                ${primaryOnly ? "checked" : ""} ${player.editable ? "" : "disabled"} aria-describedby="international-primary-only-saved">
                ${eligibilityLabel}</label>
              ${savedReference("international-primary-only", player.international.primary_only ? copy("yes") : copy("no"), primaryOnly !== player.international.primary_only)}
            </div>`}
          </section>
          <section id="profile-attributes" class="panel profile-section" aria-labelledby="profile-attributes-heading">
          <div class="attribute-overview">
            <h2 id="profile-attributes-heading" tabindex="-1">${copy("attributes")}</h2>
            ${field("ca", copy("currentAbilityCa"))}${field("pa", copy("potentialAbilityPa"))}
            ${player.editable ? `<p class="muted">${copy("caAndPaRangeFrom1To")}</p>` : ""}
          ${player.attributes.some(field => field.raw !== null) ? '<label class="internal-toggle"><input type="checkbox" id="internal-values"> <span data-i18n="internalValues"></span></label>' : ""}
          </div>
          ${showAttributeGroups(player, detail.attributeGroup)}
          </section>
          ${player.squad_state ? `<section id="profile-squad" class="panel profile-section" aria-labelledby="profile-squad-heading">
            <div data-section-error></div>
            ${showSquad(player.squad_state, player.pending_squad_state, player.editable, player, player.loan || player.linked_club_team ? escape(player.contract_club ?? "") : "", escape)}
          </section>` : ""}
          ${hasContractSection ? `
          <section id="profile-contract" class="panel profile-section" aria-labelledby="profile-contract-heading">
          <h2 id="profile-contract-heading" tabindex="-1">${copy("contractAndTransfers")}</h2>
          <div data-section-error></div>
          ${showContract(player.contract, player.editable, escape(player.contract_club ?? ""))}
          ${hasMovements || detail.fromMovements ? '<h3 id="player-movements" tabindex="-1">' + copy("transfers") + '</h3>' : ""}
          ${detail.fromMovements && !hasMovements ? '<p class="muted">' + copy("transferOptionsAreUnavailableForThisPlayer") + '</p>' : ""}
          ${showLoan(player.loan, player.editable, escape(player.loan?.club ?? ""), escape(player.contract_club ?? ""), escape)}
          ${showFutureTransfer(player.future_transfer, player.scheduled_transfer, transferReference, escape)}
          ${player.can_schedule_transfer || player.free_signing_date || player.can_create_loan ? `<div class="contract-movements">
            ${(player.can_schedule_transfer || player.free_signing_date) ? showTransferEditor(player.pending_transfer, player.free_signing_date, player.pre_contract_date, transferReference, escape) : ""}
            ${player.can_create_loan ? showNewLoanEditor(player.pending_new_loan, player.pending_new_loan?.club ?? "") : ""}
          </div>` : ""}
          ${showRelease(player.release)}
          </section>` : ""}
          <section id="profile-preferences" class="panel profile-section" aria-labelledby="profile-preferences-heading">
            <h2 id="profile-preferences-heading" tabindex="-1">${copy("preferences")}</h2>
            <div data-section-error></div>
            ${futureEditor(player.concerns, escape)}
            <div class="preference-editor"></div>
          </section>
          <div data-form-error></div>
        </form>
        ${player.has_career_history ? `
        <section id="profile-history" class="panel profile-section" aria-labelledby="profile-history-heading">
          <div class="career-heading">
            <h2 id="profile-history-heading" tabindex="-1">${copy("careerHistory")}</h2>
            <nav class="career-pages" aria-label="${copy("historyPages")}" hidden>
              <span class="muted" role="status"></span>
              <button type="button" class="button" data-history-step="-1" aria-controls="career-history-data">‹ <span data-i18n="previous"></span></button>
              <button type="button" class="button" data-history-step="1" aria-controls="career-history-data">${copy("next2")}</button>
            </nav>
          </div>
          <form id="history-profile" autocomplete="off" novalidate>
            <div id="career-history-data" class="career-history"></div>
            <div data-form-error></div>
          </form>
        </section>` : ""}
        ${player.editable ? "" : '<p class="muted">' + copy("ambiguousPlayerRecord") + '</p>'}
        </div>
        <footer class="profile-actions">${profileActionRow("player-profile")}</footer>
      </section>`;
    translateMarkup(main);
    const form = main.querySelector<HTMLFormElement>("#player-profile")!;
    mountMoneyInputs(form);
    mountDateFields(form);
    const sheet = form.closest<HTMLElement>(".profile-sheet")!;
    const fields = form.closest<HTMLElement>(".profile-fields")!;
    const prepareButton = sheet.querySelector<HTMLButtonElement>("[data-prepare]")!;
    const draftStatus = sheet.querySelector<HTMLElement>("[data-draft-status]")!;
    const callUp = form.querySelector<HTMLSelectElement>("#call-up-team");
    let preparedCallUp = callUp?.value;
    const historySection = sheet.querySelector<HTMLElement>("#profile-history");
    const history = historySection && mountCareerHistory(historySection, player.id, escape, syncDraft, detail.historyStart);
    const preferences = mountPreferences(form.querySelector(".preference-editor")!, player.preferences, escape, syncDraft, player.teammates);
    form.querySelector("#all-concerns")?.addEventListener("click", () => {
      for (const input of form.querySelectorAll<HTMLInputElement>('input[name="concern"]')) input.checked = true;
      syncDraft();
    });
    const attributeUndos = new Set<string>();
    const attributeCopies = new Set<string>();
    const attributeControls = [...form.querySelectorAll<HTMLInputElement>("[data-attribute]")];
    const suspensionControls = [...form.querySelectorAll<HTMLInputElement>("[data-suspension]")];
    const attributeFields = new Map(player.attributes.map((field) => [field.key, field]));

    wireRetirement(form);
    wireContract(form);
    const buyer = wireTransfers(form, player.id);
    wireAvailability(form);
    wireIdentitySearch(form);
    const syncReferences = mountSavedReferences(form);
    const internal = form.querySelector<HTMLInputElement>("#internal-values");
    if (internal) {
      try { internal.checked = localStorage.getItem("cm0102.internal-values") === "true"; } catch { /* Optional preference. */ }
      internal.addEventListener("change", () => {
        try { localStorage.setItem("cm0102.internal-values", String(internal.checked)); } catch { /* Session only. */ }
        attributeControls.forEach(syncAttribute);
      });
    }
    const abilitySummary = sheet.querySelector<HTMLElement>(".player-abilities")!;
    function updateHeading() {
      const ca = form.querySelector<HTMLInputElement>("#ca")!.valueAsNumber;
      const pa = form.querySelector<HTMLInputElement>("#pa")!.valueAsNumber;
      const valid = (n: number) => Number.isInteger(n) && n >= 1 && n <= 200;
      const badge = (n: number) => valid(n) ? rating(n) : "—";
      abilitySummary.innerHTML = `<span>CA ${badge(ca)}</span><span>PA ${badge(pa)}</span>
        ${valid(ca) && valid(pa) ? `<span class="ability-gap">${t("abilityGap")} <strong>${pa - ca}</strong></span>` : ""}`;
    }
    const caps = main.querySelector<HTMLInputElement>("#international-caps")!;
    const goals = main.querySelector<HTMLInputElement>("#international-goals")!;
    const limit = main.querySelector<HTMLElement>("#international-limit")!;
    const capTarget = form.querySelector<HTMLSelectElement>("#transfer-international-games");
    const syncCapTargets = () => {
      if (!capTarget) return;
      for (const option of capTarget.options) {
        option.disabled = !option.selected && caps.valueAsNumber + Number(option.value) > 255;
      }
      const hint = form.querySelector<HTMLElement>("#transfer-caps-limit")!;
      hint.hidden = !(caps.valueAsNumber + Number(capTarget.value) > 255);
    };
    capTarget?.addEventListener("change", syncCapTargets);
    const validateInternational = () => {
      syncCapTargets();
      limit.hidden = caps.valueAsNumber !== 255 && goals.valueAsNumber !== 255;
      const changed = caps.valueAsNumber !== player.international.caps || goals.valueAsNumber !== player.international.goals;
      setCopyValidity(goals, changed && caps.valueAsNumber === 0 && goals.valueAsNumber > 0
        ? copy("enterAtLeastOneInternationalAppearanceTo") : "");
    };
    caps.addEventListener("input", validateInternational);
    goals.addEventListener("input", validateInternational);
    validateInternational();

    function snapshot(): string {
      return JSON.stringify([
        [...moneyFormData(form)], [...attributeControls, ...suspensionControls].map((input) => [input.value, input.validity.badInput]),
        [...form.querySelectorAll<HTMLInputElement>("input[name]")].filter((input) => input.validity.badInput).map((input) => input.id),
        preferences(), [...attributeCopies],
      ]);
    }

    let baseline = snapshot();
    const profileDirty = () => snapshot() !== baseline;
    const dirty = () => profileDirty() || attributeUndos.size > 0 || callUp?.value !== preparedCallUp || !!history?.dirty();

    function syncDraft(): void {
      syncReferences();
      updateHeading();
      const hasDraft = dirty();
      prepareButton.disabled = !hasDraft;
      const prepared = changes.find((entry) => entry.id === player.id);
      const counts = new Map<string, number>();
      for (const [, , , key, section = reviewSection(key)] of prepared ? reviewEntries(prepared) : []) {
        counts.set(section, (counts.get(section) ?? 0) + 1);
      }
      syncProfileEditStatus(sheet, draftStatus, hasDraft, counts);
    }

    function syncAttribute(input: HTMLInputElement): void {
      const key = input.dataset.attribute!;
      const field = attributeFields.get(key)!;
      const row = input.closest("tr")!;
      const note = row.querySelector<HTMLElement>("[data-attribute-note]")!;
      const reset = row.querySelector<HTMLButtonElement>("[data-reset-attribute]");
      const undo = attributeUndos.has(key);
      const edited = input.value !== input.defaultValue || input.validity.badInput || attributeCopies.has(key);
      const scaled = !field.edited && field.value !== field.original;
      note.textContent = undo ? copy("restoreValueWhenStaging", field.original) : [
        edited || field.edited || scaled ? copy("savedFieldValue", field.original) : "",
        scaled && !edited ? copy("basedOnCaOrGoalkeepingAbility") : "",
        field.raw === null || !internal?.checked ? "" : copy("internalAttributeValue", field.raw),
      ].filter(Boolean).join(" · ");
      note.classList.toggle("pending", edited || field.edited || undo);
      setEditState(input, edited || undo, field.edited);
      if (reset) {
        reset.hidden = !(edited || field.edited);
        reset.textContent = undo ? copy("keepChange") : copy("undo");
        reset.setAttribute("aria-label", `${undo ? copy("keepChange") : copy("undo")} · ${attributeLabel(field.key)}`);
      }
    }

    function selectSection(section: ProfileSection): void {
      detail.section = section;
      for (const [id] of sections) {
        const selected = id === section;
        sheet.querySelector<HTMLElement>(`#profile-${id}`)!.hidden = !selected;
        sheet.querySelector(`[data-profile-section="${id}"]`)!.setAttribute("aria-current", String(selected));
      }
      if (section === "history") history?.show();
    }

    function selectAttributeGroup(group: string): void {
      detail.attributeGroup = group;
      for (const panel of sheet.querySelectorAll<HTMLElement>("[data-attribute-panel]")) {
        panel.hidden = panel.dataset.attributePanel !== group;
      }
      for (const button of sheet.querySelectorAll<HTMLElement>("[data-attribute-group]")) {
        button.setAttribute("aria-current", String(button.dataset.attributeGroup === group));
      }
    }

    sheet.addEventListener("profile-reveal", (event) => {
      const target = event.target as HTMLElement;
      const section = target.closest<HTMLElement>(".profile-section");
      if (section) selectSection(section.id.slice("profile-".length) as ProfileSection);
      const group = target.closest<HTMLElement>("[data-attribute-panel]")?.dataset.attributePanel;
      if (group) selectAttributeGroup(group);
    });
    sheet.addEventListener("click", (event) => {
      const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
      if (!button || busy) return;
      const { profileSection, attributeGroup, resetAttribute } = button.dataset;
      if (profileSection) {
        selectSection(profileSection as ProfileSection);
        fields.scrollTop = 0;
      }
      if (attributeGroup) selectAttributeGroup(attributeGroup);
      if (resetAttribute) {
        const input = attributeControls.find((control) => control.dataset.attribute === resetAttribute)!;
        if (attributeCopies.delete(resetAttribute)) {
          input.value = input.defaultValue;
        } else if (!attributeUndos.delete(resetAttribute)) {
          if (input.value === input.defaultValue && !input.validity.badInput) attributeUndos.add(resetAttribute);
          else input.value = input.defaultValue;
        }
        syncAttribute(input);
        syncDraft();
        input.focus();
      }
    });
    form.addEventListener("input", (event) => {
      clearProfileErrors(form);
      if (event.target instanceof HTMLInputElement && event.target.dataset.attribute) {
        attributeUndos.delete(event.target.dataset.attribute);
        attributeCopies.delete(event.target.dataset.attribute);
        syncAttribute(event.target);
      }
      syncDraft();
    });
    form.addEventListener("change", syncDraft);
    const abilityControls = [form.querySelector<HTMLInputElement>("#ca")!, form.querySelector<HTMLInputElement>("#pa")!];
    const copyControls = new Map([...abilityControls, ...attributeControls].map((input) => [input.dataset.attribute ?? input.id, input]));
    mountAttributeCopy(sheet, player.id, [...new Set(player.attributes.map((field) => field.group))], escape,
      () => Object.fromEntries([...copyControls].map(([key, input]) => [
        key, attributeUndos.has(key) ? attributeFields.get(key)!.original
          : Number.isInteger(input.valueAsNumber) ? input.valueAsNumber : null,
      ])),
      (values) => {
        if (attributeUndos.has("goalkeeper") && !values.some(([key]) => key === "goalkeeper")) {
          values.unshift(["goalkeeper", attributeFields.get("goalkeeper")!.original]);
        }
        clearProfileErrors(form);
        for (const [key, value] of values) {
          const input = copyControls.get(key);
          if (!input) continue;
          input.value = String(value);
          if (input.dataset.attribute) {
            attributeUndos.delete(key);
            attributeCopies.add(key);
            syncAttribute(input);
          }
        }
        syncDraft();
        notice(copy("attributesAppliedToTheProfileStageThe"));
      });
    form.addEventListener("submit", submitProfile);
    history?.form.addEventListener("submit", submitProfile);

    function submitProfile(event: SubmitEvent): void {
      event.preventDefault();
      if (!dirty()) return;
      void work(async () => {
        if (await prepare()) {
          detail.historyStart = history?.start();
          await showDetail(detail);
        }
      });
    }

    async function prepare(): Promise<boolean> {
      const birthInput = form.querySelector<HTMLInputElement>("#birth-date")!;
      let birthDate = date;
      if (birthInput.value !== birthInput.defaultValue) {
        const parsed = parseDate(birthInput.value);
        if (!parsed && (date || birthInput.value.trim())) {
          showProfileError(form, copy("invalidDate"), birthInput.id);
          return false;
        }
        if (parsed && player.current_date && parsed > player.current_date) {
          showProfileError(form, copy("birthDateAfterCareer", formatDate(player.current_date)), birthInput.id);
          return false;
        }
        birthDate = parsed ?? "";
      }
      const retirementDate = form.querySelector<HTMLInputElement>("#retirement-date");
      if (retirementDate && !retirementDate.disabled && !parseDate(retirementDate.value)) {
        showProfileError(form, copy("invalidDate"), retirementDate.id);
        return false;
      }
      if (profileDirty() && !validateProfileForm(form)) return false;
      if (history?.dirty() && !validateProfileForm(history.form)) return false;
      clearProfileErrors(form);
      if (history) clearProfileErrors(history.form);
      const profile = profileDirty() ? readProfile(form, birthDate, preferences(), attributeUndos, attributeCopies) : null;
      if (profile && ![profile.ca, profile.pa].every((value) => Number.isInteger(value) && value >= -32768 && value <= 32767)) {
        showProfileError(form, copy("enterAValidWholeNumber"), profile.ca < -32768 || profile.ca > 32767 ? "ca" : "pa");
        return false;
      }
      let errorForm = form;
      let errorField: string | undefined;
      sheet.inert = true;
      try {
        if (profile) {
          changes = await invoke<PlayerProfile[]>("stage_player", { id: player.id, profile });
          for (const input of attributeControls) input.defaultValue = input.value;
          attributeCopies.clear();
          baseline = snapshot();
        }
        for (const key of attributeUndos) {
          errorField = `attribute-${key}`;
          changes = await invoke<PlayerProfile[]>("undo_field", { id: player.id, field: `attribute:${key}` });
          attributeUndos.delete(key);
        }
        if (callUp && callUp.value !== preparedCallUp) {
          errorField = "call-up-team";
          changes = await invoke<PlayerProfile[]>("stage_call_up", { id: player.id, team: Number(callUp.value) });
          preparedCallUp = callUp.value;
        }
        const historyEdits = history?.entries();
        if (history && historyEdits?.length) {
          errorForm = history.form;
          errorField = undefined;
          changes = await invoke<PlayerProfile[]>("stage_career_history", { id: player.id, changes: historyEdits });
          history.clear();
        }
      } catch (error) {
        sheet.inert = false;
        syncDraft();
        showProfileError(errorForm, error, errorField);
        return false;
      } finally {
        sheet.inert = false;
      }
      showSuccess(() => t("stagedChanges"));
      syncDraft();
      return true;
    }

    profileEditor = { dirty, prepare, syncDraft };
    if (player.editable) mountQuickActions(sheet, form, player, active?.managed_clubs ?? [], buyer, dirty, escape);
    const transform = sheet.querySelector<HTMLButtonElement>("[data-transform-player]");
    if (transform) {
      sheet.insertAdjacentHTML("beforeend", transformationDialog);
      const dialog = sheet.querySelector<HTMLDialogElement>(".transformation-dialog")!;
      translateMarkup(dialog);
      const openTransformation = mountPlayerTransformation(dialog, player.id, escape, async (id) => {
        ({ players: changes, clubs: clubChanges } = await invoke<{ players: PlayerProfile[]; clubs: ClubChange[] }>(
          "stage_quick_squad", { id, players: null },
        ));
        dialog.close();
        showSuccess(() => t("transformStaged"));
        show({ kind: "review" });
      });
      transform.addEventListener("click", () => navigate(async () => {
        const latest = await invoke<PlayerProfile>("player", { id: player.id });
        openTransformation(latest.age);
      }));
    }
    selectSection(detail.section!);
    attributeControls.forEach(syncAttribute);
    syncDraft();
    if (reviewField !== undefined) {
      const field = playerReviewControl(reviewField, player);
      const target = field && sheet.querySelector<HTMLElement>(`#${CSS.escape(field)}`);
      if (target && !target.matches(":disabled, [type=hidden]")) {
        revealProfileTarget(target);
        return;
      }
      const heading = sheet.querySelector<HTMLElement>(`#profile-${detail.section}-heading`);
      if (heading) {
        revealProfileTarget(heading);
        return;
      }
    }
    const heading = sheet.querySelector<HTMLElement>(focusMovements ? "#player-movements" : "#player-heading");
    heading?.focus({ preventScroll: true });
    if (focusMovements) heading?.scrollIntoView({ block: "start" });
  } catch (error) {
    if (request !== ticket) return;
    main.innerHTML = `${breadcrumb(detail, t("player"))}<p class="empty" data-i18n="profileError"></p>`;
    translateMarkup(main);
    failure(error);
  }
}

function formatNumber(value: number): string {
  return value.toLocaleString(locale);
}

type ReviewValue = string | number | null;
type ReviewEntry = readonly [string, ReviewValue, ReviewValue, string?, ProfileSection?];

function reviewEntries(p: PlayerProfile): ReviewEntry[] {
  const originalEligibility = p.international.primary_only;
  const pendingEligibility = p.pending_international?.primary_only;
  return ([
    ...(["firstName", "lastName", "commonName"] as const).map((label, index) => [t(label), p.names[index], p.pending_names?.[index] ?? p.names[index], `name:${index}`] as const),
    ...concernChanges(p.concerns),
    [t("retirement"), retirementText(p.original_retirement), retirementText(p.retirement), "retirement"],
    [t("birthDate"), formatDate(p.identity.birth_date), formatDate((p.pending_identity ?? p.identity).birth_date), "birth"],
    ...(["primaryNationality", "secondaryNationality"] as const).map((label, index) => [t(label), p.identity.nationalities[index], (p.pending_identity ?? p.identity).nationalities[index], `nation:${index}`] as const),
    ...internationalFields.map(([key]) => [t(key === "caps" ? "caps" : "internationalGoals"), p.international[key], p.pending_international?.[key] ?? p.international[key], `international:${key}`] as const),
    ...(originalEligibility !== null && pendingEligibility != null
      ? [[t("restrictNationality"), t(originalEligibility ? "yes" : "no"), t(pendingEligibility ? "yes" : "no"), "international:primary_only"] as const] : []),
    ...(p.pending_call_up ? [[t("callUp"), p.call_up?.status === "selected" ? `${p.call_up.team} — ${copy(nationalSquads[p.call_up.squad])}` : t("noCallUp"), p.pending_call_up.id === -1 ? copy("noCallUp") : p.pending_call_up.name, "call_up"] as const] : []),
    [t("currentAbilityField"), p.ca, p.pending?.ca ?? p.ca, "ability:ca"],
    [t("potentialAbilityField"), p.pa, p.pending?.pa ?? p.pa, "ability:pa"],
    ...p.attributes.filter((field) => field.edited).map((field) => field.original === field.value
      ? [t("internalValue", { field: attributeLabel(field.key) }), field.original_raw, field.raw, `attribute:${field.key}`] as const
      : [attributeLabel(field.key), field.original, field.value, `attribute:${field.key}`] as const),
    ...preferenceChanges(p.preferences),
    ...squadChanges(p.squad_state, p.pending_squad_state),
    ...suspensionChanges(p.suspensions, p.pending_new_suspension),
    ...contractChanges(p.contract),
    ...loanChanges(p.loan),
    ...releaseChanges(p.release),
    ...transferChanges(p.pending_transfer, p.club).map(([label, before, after, key]) => [label, before, after, key, "contract"] as const),
    ...scheduledTransferChanges(p.future_transfer, p.scheduled_transfer).map(([label, before, after, key]) =>
      [label, before, after, key, "contract"] as const),
    ...newLoanChanges(p.pending_new_loan, p.club).map(([label, before, after, key]) => [label, before, after, key, "contract"] as const),
    ...historyChanges(p.career_history_changes),
  ] satisfies ReviewEntry[]).filter(([, before, after]) => before !== after);
}

function reviewGroup(key: string | undefined): string | undefined {
  if (key?.startsWith("nation:")) return "nations";
  if (key?.startsWith("contract:clause") || key === "contract:fee") return "contract:clauses";
  if (key?.startsWith("preference:")) return `preferences:${key.split(":")[1]}`;
}

function reviewSection(key: string | undefined): ProfileSection {
  switch (key?.split(":")[0]) {
    case "international": case "call_up": return "national";
    case "ability": case "attribute": return "attributes";
    case "squad": case "suspension": case "new_suspension": return "squad";
    case "contract": case "loan": case "release": case "transfer": case "new_loan": return "contract";
    case "concern": case "preference": return "preferences";
    case "history": return "history";
    default: return "identity";
  }
}

function playerReviewControl(key: string, player: PlayerProfile): string | undefined {
  const [kind, field, part] = key.split(":");
  switch (kind) {
    case "concern": return `concern-${field}`;
    case "retirement": return "retirement-action";
    case "birth": return "birth-date";
    case "name": case "nation": case "attribute": case "suspension": return `${kind}-${field}`;
    case "ability": return field;
    case "call_up": return "call-up-team";
    case "international": return field === "primary_only" ? "international-primary-only" : `international-${field}`;
    case "squad":
      if (field === "injury") return "injury-kind";
      return field === "full_days" || field === "light_days" ? `injury-${field}` : `squad-${field}`;
    case "new_suspension": return "new-suspension-total";
    case "contract":
      if (field === "start") return "contract-starts_on";
      if (field === "end") return player.contract?.original.trial ? "trial-end" : "contract-ends_on";
      if (field === "fee") return "contract-release_fee";
      return `contract-${field.replace(/^(bonus|clause)(\d+)$/, "$1-$2")}`;
    case "loan": return field ? `loan-${field}` : player.loan?.pending_return ? "loan-recall" : "loan-end";
    case "release": return "release-compensation";
    case "transfer": return "transfer-mode";
    case "new_loan": return "new-loan-end";
    case "history": return `history-${field}-${part}`;
  }
}

function reviewValue(value: ReviewValue): string {
  return moneyMarkup(typeof value === "number" ? formatNumber(value) : value || "—");
}

function reviewChangeCount(): number {
  return changes.reduce((total, player) => total + reviewEntries(player).length, clubChanges.length + staffChanges.length + Number(preferenceBatchCount > 0));
}

function reviewChangesLabel(count: number): string {
  return t(count === 1 ? "stagedCount" : "stagedCounts", { count: formatNumber(count) });
}

function reviewSearchText(value: string): string {
  return value.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase(locale).trim();
}

function reviewGroupMarkup(kind: "club" | "player" | "staff" | "integrity", id: number, name: string, context: string, rows: string): string {
  const key = `${kind}-${id}`;
  return `<tbody data-review-group="${key}" data-review-name="${escape(name)}"
    data-review-text="${escape(reviewSearchText(`${name} ${context}`))}">
    <tr class="review-player"><th scope="rowgroup" colspan="4">
      <div class="review-group-heading">
        <button class="review-toggle" type="button" data-review-toggle="${key}" aria-expanded="true">
          <span aria-hidden="true"></span>
        </button>
        <button id="review-${key}" class="row-link" type="button" data-${kind}="${id}">${escape(name)}</button>
        ${context ? `<small>${escape(context)}</small>` : ""}
        <small class="review-group-count" data-review-group-count></small>
      </div>
    </th></tr>${rows}</tbody>`;
}

function activeReviewCollapses(): Set<string> {
  return reviewQuery.trim() || reviewField ? collapsedSearchGroups : collapsedReviewGroups;
}

function reviewScrollTop(): number {
  return main.querySelector<HTMLElement>(".review-scroll")?.scrollTop ?? 0;
}

function setReviewScrollTop(top: number): void {
  const viewport = main.querySelector<HTMLElement>(".review-scroll");
  if (viewport) viewport.scrollTop = top;
}

function focusReviewItem(item: HTMLElement): void {
  item.focus({ preventScroll: true });
  item.scrollIntoView({ block: "nearest" });
}

function reviewUndoButtons(): HTMLButtonElement[] {
  return [...main.querySelectorAll<HTMLButtonElement>("[data-undo-club], [data-undo], [data-undo-batch], [data-undo-staff], [data-preference-batch]")]
    .filter((button) => !button.closest("[hidden], .review-totals"));
}

function refreshReviewAfterUndo(index: number, scrollTop: number): void {
  if (reviewChangeCount() === 0) resetReviewFilters();
  show({ kind: "review" }, false);
  setReviewScrollTop(scrollTop);
  const actions = reviewUndoButtons();
  const next = actions[Math.min(index, actions.length - 1)];
  if (next) focusReviewItem(next);
  else (main.querySelector<HTMLInputElement>("#review-search") ?? main).focus();
}

function hasMovementSimulation(): boolean {
  return clubChanges.some(change => change.field === "league_movement_preview");
}

function updateReviewResults(): void {
  const query = reviewSearchText(reviewQuery);
  const filtered = Boolean(query || reviewField);
  const words = query ? query.split(/\s+/) : [];
  const collapsed = activeReviewCollapses();
  let total = 0;
  let matched = 0;
  let hasExpandedGroup = false;
  for (const group of main.querySelectorAll<HTMLElement>("[data-review-group]")) {
    const key = group.dataset.reviewGroup!;
    const expanded = !collapsed.has(key);
    const groupText = group.dataset.reviewText!;
    let count = 0;
    for (const row of group.querySelectorAll<HTMLTableRowElement>("[data-review-field-text]")) {
      const text = `${groupText} ${row.dataset.reviewFieldText}`;
      const matches = (!reviewField || row.dataset.reviewCriterion === reviewField) && words.every((word) => text.includes(word));
      row.hidden = !matches || !expanded;
      total++;
      if (matches) count++;
    }
    matched += count;
    group.hidden = count === 0;
    if (count && expanded) hasExpandedGroup = true;
    const toggle = group.querySelector<HTMLButtonElement>("[data-review-toggle]")!;
    toggle.setAttribute("aria-expanded", String(expanded));
    toggle.setAttribute("aria-label", t(expanded ? "collapseReviewGroup" : "expandReviewGroup", { name: group.dataset.reviewName! }));
    const groupCount = group.querySelector<HTMLElement>("[data-review-group-count]")!;
    groupCount.textContent = reviewChangesLabel(count);
  }
  const all = main.querySelector<HTMLButtonElement>("[data-review-toggle-all]")!;
  all.disabled = matched === 0;
  all.textContent = t(hasExpandedGroup ? "collapseReviewGroups" : "expandReviewGroups");
  main.querySelector<HTMLTableElement>(".review-table")!.hidden = matched === 0;
  main.querySelector<HTMLElement>("#review-no-matches")!.hidden = matched !== 0;
  main.querySelector<HTMLElement>("#review-matches")!.textContent =
    filtered ? t("reviewMatches", { visible: formatNumber(matched), total: formatNumber(total) }) : "";
  main.querySelector<HTMLButtonElement>("#review-clear")!.hidden = !filtered;
  const hint = main.querySelector<HTMLElement>("#export-copy-hint")!;
  hint.classList.toggle("filtered", filtered && !hasMovementSimulation());
  hint.textContent = t(hasMovementSimulation() ? "compSimulationBlocked" : filtered ? "exportFilteredHint" : "exportCopyHint");
}

function showReview(): void {
  const fields = new Map<string, { label: string; count: number }>();
  function criterion(kind: string, label: string, key?: string) {
    const name = resolveCopy(label);
    const id = `${kind}:${key ?? name}`;
    const field = fields.get(id) ?? { label: name, count: 0 };
    field.count++;
    fields.set(id, field);
    return escape(id);
  }
  const players = changes.map(p => ({ p, entries: reviewEntries(p) })).filter(item => item.entries.length);
  const firstBatch = players[0]?.p.quick_squad_batches[0];
  const singleBatch = firstBatch && !isTransformation(firstBatch.action)
    && !clubChanges.length && !staffChanges.length
    && players.every(({ p, entries }) => entries.every(([, , , key]) =>
      p.quick_squad_batches.some(batch => batch.field === key && batch.id === firstBatch.id)))
    ? `<button type="button" class="row-link" data-undo-batch="${firstBatch.id}"
        title="${escape(quickSquadLabel(firstBatch.action))}">${t("quickUndoBatch")}</button>` : "";
  const groupsByPlayer = players.map(({ p, entries }) => {
    const caEffects = p.pending && p.pending.ca !== p.ca
      ? p.attributes.filter(({ edited, original, value }) => !edited && original !== value)
      : [];
    const groups = new Map<string, number>();
    for (const [, , , key] of entries) {
      const group = reviewGroup(key);
      if (group) groups.set(group, (groups.get(group) ?? 0) + 1);
    }
    const undo = (key: string, label: string, title: string) => `<button class="button review-undo-button" type="button" data-undo="${escape(key)}"
      data-owner="${p.id}" title="${escape(title)}" aria-label="${escape(`${title} · ${p.name}`)}">${label}</button>`;
    const occurrences = new Map<string, number>();
    const rows = entries.map(([label, before, after, key, section = reviewSection(key)]) => {
      const group = reviewGroup(key);
      let groupButton = "";
      if (group && (groups.get(group) ?? 0) > 1) {
        groups.delete(group);
        const groupLabel = t(group === "nations" ? "undoNations"
          : group === "contract:clauses" ? "undoClauses" : "undoList");
        groupButton = undo(group, t("undoGroup"), groupLabel);
      }
      const action = t(key === "transfer" ? "undoTransfer" : key === "new_loan" ? "undoLoan" : "undo");
      const rowKey = key ?? section;
      const occurrence = occurrences.get(rowKey) ?? 0;
      occurrences.set(rowKey, occurrence + 1);
      const batch = p.quick_squad_batches.find(({ field }) => key === field);
      const batchAction = batch?.action;
      const transformation = isTransformation(batchAction);
      const undoLabel = t(transformation ? "transformUndo" : "quickUndoBatch");
      const batchUndo = !singleBatch && batch && batchAction ? `<button type="button" class="button review-undo-button" data-undo-batch="${batch.id}"
        aria-label="${escape([undoLabel, transformation ? transformationLabel(batchAction) : quickSquadLabel(batchAction), batch.club].filter(Boolean).join(" · "))}">${undoLabel}</button>` : "";
      const effects = key === "ability:ca" ? caEffects : [];
      const preview = effects.length ? `<details class="review-ca-effects">
        <summary>${escape(t("caVisibleEffects", { count: formatNumber(effects.length) }))}</summary>
        <ul>${effects.map(({ key, original, value }) =>
          `<li>${escape(attributeLabel(key))} <span>${formatNumber(original)} → <strong class="pending">${formatNumber(value)}</strong></span></li>`
        ).join("")}</ul>
      </details>` : "";
      const search = [resolveCopy(label), ...effects.map(({ key }) => attributeLabel(key))].join(" ");
      const ability = key === "ability:ca" || key === "ability:pa";
      const delta = ability && typeof before === "number" && typeof after === "number"
        && before > 0 && before <= 200 && after > 0 && after <= 200 ? after - before : 0;
      return `<tr data-review-criterion="${criterion("player", label, ability ? key : undefined)}" data-review-field-text="${escape(reviewSearchText(search))}">
        <th class="review-field" scope="row"><button id="review-player-${p.id}-${escape(rowKey)}-${occurrence}"
        class="row-link" type="button" data-player="${p.id}" data-review-section="${section}" data-review-field="${escape(key ?? "")}"
        aria-label="${escape(t("openPlayerField", { name: p.name, field: label }))}">${escape(label)}</button>${preview}</th>
        <td class="review-value">${reviewValue(before)}</td>
        <td class="review-value pending"${delta ? ` data-delta="${delta > 0 ? "+" : ""}${delta}"` : ""}>${reviewValue(after)}</td>
        <td class="review-undo"><div class="undo-actions">${key && !transformation ? undo(key, t("undo"), `${action} · ${label}`) : ""}${groupButton}${batchUndo}</div></td></tr>`;
    }).join("");
    return reviewGroupMarkup("player", p.id, p.name, p.club ?? "", rows);
  }).filter(Boolean);
  const clubsById = new Map<number, ClubChange[]>();
  for (const change of clubChanges) {
    const group = clubsById.get(change.id) ?? [];
    group.push(change);
    clubsById.set(change.id, group);
  }
  const qualificationCount = clubChanges.filter(change => change.field.startsWith("qualification_")).length;
  const finalCount = clubChanges.filter(change => change.field === "cup_entries").length;
  const ruleDivisions = new Set(clubChanges.filter(change => change.field === "league_movement" || change.field === "league_movement_preview")
    .flatMap(change => [-change.id, 1 - change.id]));
  for (const change of clubChanges) if (change.field === "league_ranking") ruleDivisions.add(-change.id);
  const clubCount = [...clubsById.keys()].filter(id => id >= 0).length;
  const groupsByClub = [...clubsById.entries()].map(([id, fields]) => {
    const rows = fields.map(({ field, section, label, before, after, ground_id, ground_name, ground_clubs, honour_id, honour_competition, honour_clubs, staff_renewal_batch, rival_batch }) => {
      const fieldLabel = withoutPoundsUnit(clubReviewLabel(field, label));
      const staffId = /^staff_(?:wage|end)_(\d+)$/.exec(field)?.[1];
      const search = [resolveCopy(fieldLabel), ground_name, honour_competition].filter(Boolean).join(" ");
      return `<tr data-review-criterion="${criterion("club", fieldLabel)}" data-review-field-text="${escape(reviewSearchText(search))}">
      <th class="review-field" scope="row"><button id="review-club-${id}-${escape(field)}-${ground_id ?? ""}-${honour_id ?? ""}"
        class="row-link" type="button" ${staffId === undefined
          ? `data-club="${id}" data-review-club-section="${section}" data-review-club-field="${escape(field)}"`
          : `data-staff="${staffId}" data-staff-field="${escape(field)}"`}
        ${ground_id === null ? "" : `data-review-ground="${ground_id}"`}
        ${honour_id === null || field === "podium_removal" ? "" : `data-honour="${honour_id}"`}>${escape(fieldLabel)}</button>
        ${ground_name ? `<small>${escape(ground_name)}</small>` : ""}
        ${ground_clubs.length > 1 ? `<details><summary>${t("links", { count: formatNumber(ground_clubs.length) })}</summary><small>${escape(ground_clubs.join(" · "))}</small></details>` : ""}
        ${honour_competition ? `<small>${escape(field === "cup_entries" ? formatDate(honour_competition) : honour_competition)}</small>` : ""}
        ${honour_clubs.length ? `<details><summary>${t("affectedClubs", { count: formatNumber(honour_clubs.length) })}</summary><small>${escape(honour_clubs.join(" · "))}</small></details>` : ""}
      </th>
      <td class="review-value">${reviewValue(clubReviewValue(field, before, label))}</td><td class="review-value pending">${reviewValue(clubReviewValue(field, after, label))}</td>
      <td class="review-undo"><div class="undo-actions"><button class="button" type="button" data-undo-club="${escape(field)}" data-owner="${id}"
        ${ground_id === null ? "" : `data-ground="${ground_id}"`} ${honour_id === null ? "" : `data-honour="${honour_id}"`}
        aria-label="${escape(`${t("undo")} · ${clubReviewLabel(field, label)}`)}">${t("undo")}</button>
      ${staff_renewal_batch === undefined ? "" : `<button class="button review-undo-button" type="button"
        data-undo-club="staff_renewal_batch_${staff_renewal_batch}" data-owner="${id}"
        aria-label="${escape(`${t("quickUndoBatch")} · ${t("quickRenewStaffContracts")}`)}">${t("quickUndoBatch")}</button>`}
      ${rival_batch === undefined ? "" : `<button class="button review-undo-button" type="button" data-undo-batch="${rival_batch}"
        aria-label="${escape(`${t("quickUndoBatch")} · ${t("quickDestroyRival")}`)}">${t("quickUndoBatch")}</button>`}</div></td>
    </tr>`;
    }).join("");
    return reviewGroupMarkup("club", id, fields[0].name, id < 0 ? t("competitions") : t("club"), rows);
  });
  const staffById = new Map<number, StaffChange[]>();
  for (const change of staffChanges) {
    const group = staffById.get(change.id) ?? [];
    group.push(change);
    staffById.set(change.id, group);
  }
  const groupsByStaff = [...staffById].map(([id, changes]) => {
    const name = changes[0].name;
    const rows = changes.map(({ key, before, after }) => {
      const label = staffAttributeLabel(key);
      return `<tr data-review-criterion="${criterion("staff", label)}" data-review-field-text="${escape(reviewSearchText(label))}">
        <th class="review-field" scope="row"><button class="row-link" type="button" id="review-staff-${id}-${key}"
          data-staff="${id}" data-staff-field="${key}">${escape(label)}</button></th>
        <td class="review-value">${reviewValue(staffAttributeReviewValue(key, before))}</td>
        <td class="review-value pending">${reviewValue(staffAttributeReviewValue(key, after))}</td>
        <td class="review-undo"><button class="button" type="button" data-undo-staff="${key}" data-owner="${id}"
          aria-label="${escape(`${t("undo")} · ${name} · ${label}`)}">${t("undo")}</button></td></tr>`;
    }).join("");
    return reviewGroupMarkup("staff", id, name, t("staff"), rows);
  });
  const batchLabel = t("integrityBatchField");
  const preferenceGroup = preferenceBatchCount ? reviewGroupMarkup("integrity", 0, t("integrity"),
    t("integrityBatchCount", { count: formatNumber(preferenceBatchCount) }),
    `<tr data-review-criterion="${criterion("player", batchLabel)}" data-review-field-text="${escape(reviewSearchText(batchLabel))}">
      <th class="review-field" scope="row">${batchLabel}</th>
      <td class="review-value">${t("integrityMissing")}</td>
      <td class="review-value pending">${t("integrityBatchResult")}</td>
      <td class="review-undo"><button type="button" class="button review-undo-button" data-preference-batch="undo">${t("quickUndoBatch")}</button></td></tr>`) : "";
  const hasChanges = preferenceBatchCount > 0 || groupsByPlayer.length > 0 || groupsByClub.length > 0 || groupsByStaff.length > 0;
  if (!hasChanges) resetReviewFilters();
  if (reviewField && !fields.has(reviewField)) {
    reviewField = "";
    collapsedSearchGroups.clear();
  }
  const options = [...fields].sort(([, a], [, b]) => b.count - a.count || a.label.localeCompare(b.label, locale));
  main.innerHTML = `
    <section aria-labelledby="review-heading"${hasChanges ? ' class="review-layout"' : ""}>
      <header class="review-header">
        <div class="review-title">
          <h1 id="review-heading">${t("review")}</h1>
          ${hasChanges ? `<button class="status-button review-discard" type="button" data-action="discard">${t("discardAllChanges")}</button>` : ""}
        </div>
        ${exported ? `<section class="exported" aria-labelledby="exported-heading">
          <h2 id="exported-heading">${t("exported")}</h2>
          <p>${escape(exported)}</p>
          <div class="exported-actions">
            <button type="button" class="button primary" data-action="open-exported">${t("openExportedCopy")}</button>
            <button type="button" class="button" data-action="show-exported">${t("showExportedInFolder")}</button>
          </div>
          <p class="exported-error" role="alert" id="exported-action-status"></p>
        </section>` : ""}
        ${hasChanges ? `<p class="review-totals">
          <strong>${reviewChangesLabel(reviewChangeCount())}</strong>
          ${clubCount ? `<span>${t(clubCount === 1 ? "clubCount" : "clubsCount", { count: formatNumber(clubCount) })}</span>` : ""}
          ${qualificationCount ? `<span>${t("compQualification")} · ${qualificationCount}</span>` : ""}
          ${finalCount ? `<span>${t(finalCount === 1 ? "reviewFinal" : "reviewFinals", { count: formatNumber(finalCount) })}</span>` : ""}
          ${clubChanges.some(change => change.field === "extra_promotion") ? `<span>${t("compExtraPlace")}</span>` : ""}
          ${ruleDivisions.size ? `<span>${t(ruleDivisions.size === 1 ? "reviewDivision" : "reviewDivisions", { count: formatNumber(ruleDivisions.size) })}</span>` : ""}
          ${ruleDivisions.size || clubChanges.some(change => change.field === "points_deduction") ? `<button type="button" class="row-link" data-league-impacts>${t("compImpacts")}</button>` : ""}
          ${groupsByStaff.length ? `<span>${t(groupsByStaff.length === 1 ? "staffCount" : "staffCounts", { count: formatNumber(groupsByStaff.length) })}</span>` : ""}
          ${groupsByPlayer.length ? `<span>${t(groupsByPlayer.length === 1 ? "playerCount" : "playersCount", { count: formatNumber(groupsByPlayer.length) })}</span>` : ""}
          ${singleBatch}
        </p>
        <div class="review-controls">
          <input id="review-search" type="search" aria-label="${t("searchReview")}" aria-keyshortcuts="Control+f" title="${t("searchReview")} (Ctrl+F)"
            placeholder="${t("searchReview")}" value="${escape(reviewQuery)}" autocomplete="off">
          <select id="review-filter" aria-label="${t("field")}" ${fields.size < 2 && !reviewField ? "hidden" : ""}>
            <option value="">${t("allReviewFields")}</option>
            ${(["player", "club", "staff"] as const).map(kind => {
              const group = options.filter(([key]) => key.startsWith(kind + ":"));
              return group.length ? `<optgroup label="${t(kind)}">${group.map(([key, field]) =>
                `<option value="${escape(key)}"${reviewField === key ? " selected" : ""}>${escape(field.label)} (${formatNumber(field.count)})</option>`).join("")}</optgroup>` : "";
            }).join("")}
          </select>
          <button type="button" id="review-clear" class="row-link" hidden>${t("clearReviewFilters")}</button>
          <button type="button" class="button" data-review-toggle-all></button>
          <span id="review-matches" role="status"></span>
        </div>` : ""}
      </header>
      ${hasChanges ? `
        <div class="table-frame review-scroll" tabindex="0" role="region" aria-label="${t("pendingChanges")}">
          <p class="empty" id="review-no-matches" role="status" hidden>${t("noReviewMatches")}</p>
          <table class="review-table" aria-label="${t("pendingChanges")}">
          <colgroup><col class="review-field-column"><col span="2"><col class="review-undo-column"></colgroup>
          <thead><tr><th scope="col">${t("field")}</th><th scope="col">${t("savedValue")}</th><th scope="col">${t("newValue")}</th><th scope="col">${t("actions")}</th></tr></thead>
          ${preferenceGroup}${groupsByClub.join("")}${groupsByPlayer.join("")}${groupsByStaff.join("")}</table></div>
        <footer class="review-actions">
          <p id="export-copy-hint" class="muted review-export-note">${t("exportCopyHint")}</p>
          <button class="button primary" type="button" data-action="export" ${hasMovementSimulation() ? "disabled" : ""} aria-describedby="export-copy-hint">${t("exportCopy")}</button>
        </footer>` : `<div class="empty review-empty">
          ${icon("review")}
          <div><h2>${t("noChanges")}</h2>
            ${exported ? "" : `<p>${t("reviewEmptyHint")}</p>
              <button type="button" class="button" data-action="back-to-overview">${icon("home")}${t("backToOverview")}</button>`}
          </div>
        </div>`}
    </section>`;
  if (!hasChanges) return;
  const select = main.querySelector<HTMLSelectElement>("#review-filter")!;
  const search = main.querySelector<HTMLInputElement>("#review-search")!;
  function applyFilters() {
    reviewField = select.value;
    reviewQuery = search.value;
    collapsedSearchGroups.clear();
    updateReviewResults();
    setReviewScrollTop(0);
  }
  select.onchange = search.oninput = applyFilters;
  main.querySelector<HTMLButtonElement>("#review-clear")!.onclick = () => {
    select.value = search.value = "";
    applyFilters();
    search.focus();
  };
  updateReviewResults();
}

function dialogChoice(dialog: HTMLDialogElement): Promise<string> {
  return new Promise((resolve) => {
    dialog.returnValue = "cancel";
    dialog.addEventListener("close", () => resolve(dialog.returnValue), { once: true });
    dialog.showModal();
  });
}

async function mayLeaveProfile(): Promise<boolean> {
  const editor = profileEditor;
  if (!editor?.dirty()) return true;
  const choice = await dialogChoice(draftDialog);
  return choice === "discard" || (choice === "prepare" && await editor.prepare());
}

function navigate(action: () => void | Promise<void>): void {
  void work(async () => {
    if (await mayLeaveProfile()) await action();
  });
}

function closeTopSearch(): void {
  topSearchToggle.setAttribute("aria-expanded", "false");
  topSearchCombo.close();
}

function stepPlayer(detail: DetailView, step: number): void {
  const position = detail.listPosition;
  const list = detail.from;
  if (!position || list === "review" || list.kind === "staff" || !("query" in list)) return;
  const index = position.index + step;
  if (index < 0 || index >= position.total) return;
  void work(async () => {
    const start = Math.floor(index / pageSize) * pageSize;
    let { ids, total } = position;
    if (start !== list.start) {
      const page = await findPlayerPage(list, start);
      ids = page.items.map((player) => player.id);
      total = page.total;
    }
    const id = ids[index - start];
    if (id === undefined || !(await mayLeaveProfile())) return;
    const from = { ...list, start };
    if (from.kind === "players") players = from;
    show({ kind: "detail", id, from, section: detail.section, attributeGroup: detail.attributeGroup, fromMovements: detail.fromMovements,
      listPosition: { index, total, ids } });
  });
}

function stepStaff(profile: StaffView, step: number): void {
  const position = profile.listPosition;
  const origin = profile.from;
  if (!position || origin === "review") return;
  const index = position.index + step;
  if (index < 0 || index >= position.total) return;
  void work(async () => {
    let { ids, total } = position;
    let from = origin;
    let start = 0;
    if (origin.kind === "staff") {
      start = Math.floor(index / staffPageSize) * staffPageSize;
      if (start !== origin.start) {
        const page = await findStaffPage(origin, start);
        ids = page.items.map((person) => person.id);
        total = page.total;
      }
      from = { ...origin, start };
    }
    const id = ids[index - start];
    if (id === undefined || !(await mayLeaveProfile())) return;
    if (from.kind === "staff") staff = from;
    show({ kind: "staff-profile", id, from, section: profile.section, listPosition: { index, total, ids } });
  });
}

async function exportCopy(): Promise<boolean> {
  if (hasMovementSimulation()) {
    notice(() => t("compSimulationBlocked"), true);
    return false;
  }
  dismissNotification(true);
  try {
    const defaultPath = `${active!.path.replace(/\.sav$/i, "")}-${t("copySuffix")}.sav`;
    const path = await save({ title: t("exportDialog"), defaultPath, filters: saveFilters() });
    if (!path) return false;
    notice(() => t("exporting"));
    await invoke("export_save", { path });
    exported = path;
  } catch (error) {
    showOperationError("exportError", error);
    return false;
  }
  changes = [];
  preferenceBatchCount = 0;
  clubChanges = [];
  staffChanges = [];
  resetReviewFilters();
  show({ kind: "review" });
  showSuccess(() => t("exported"));
  return true;
}

async function openSave(selection?: { path: string; recent?: SaveInfo }): Promise<void> {
  await work(async () => {
    const recent = selection?.recent;
    let path: string | null;
    try {
      path = selection?.path ?? await open({ title: t("openDialog"), multiple: false, directory: false, filters: saveFilters() });
    } catch (error) {
      showOperationError("openError", error);
      return;
    }
    if (typeof path !== "string") return;
    if (!(await mayLeaveProfile())) return;
    if (changes.length || clubChanges.length || staffChanges.length || preferenceBatchCount) {
      const choice = await dialogChoice(replaceDialog);
      if (choice === "cancel" || (choice === "export" && !(await exportCopy()))) return;
    }
    dismissNotification(true);
    notice(() => t("reading"));
    failedRecent = undefined;
    const recentError = main.querySelector<HTMLElement>(".recent-open-error");
    if (recentError) recentError.hidden = true;
    try {
      await automaticClubCatalog;
      active = await invoke<ActiveSave>("open_save", { path, installation: currencyInstallation });
      automaticClubCatalog = undefined;
    } catch (error) {
      if (recent && recentError) {
        failedRecent = recent;
        recentError.textContent = t("openRecentError", { name: recent.name });
        recentError.hidden = false;
      }
      showOperationError("openError", error);
      return;
    }
    topSearchCombo.reset();
    rememberSave({ name: active.name, path: active.path });
    removedRecent = undefined;
    const [, countries, playerCountries, fields] = await Promise.allSettled([
      readGameCurrency(),
      invoke<typeof directoryCountries>("club_directory_countries"),
      invoke<NationalityOption[]>("player_nationalities"),
      invoke<SearchField[]>("player_filter_fields"),
    ]);
    directoryCountries = countries.status === "fulfilled" ? countries.value : [];
    nationalities = playerCountries.status === "fulfilled" ? playerCountries.value : [];
    playerSearchFields = fields.status === "fulfilled" ? fields.value : [];
    changes = [];
    preferenceBatchCount = 0;
    clubChanges = [];
    staffChanges = [];
    resetReviewFilters();
    exported = "";
    clubs = { kind: "clubs", query: "", start: 0 };
    players = { kind: "players", query: "", start: 0 };
    staff = { kind: "staff", query: "", start: 0 };
    notice(() => t("opened"));
    overview = { club: active.managed_clubs.length === 1 ? active.managed_clubs[0] : undefined, squad: null, field: "fitness", minimum: "95" };
    recruitment = { kind: "recruitment", showPotential: false };
    competitions = { kind: "competitions", search: "", start: 0, future: false, offset: 0 };
    squadDepth = { kind: "squad-depth", formation: "442" };
    show({ kind: "overview" });
  });
}

let clubs: ListView = { kind: "clubs", query: "", start: 0 };
let staff: StaffList = { kind: "staff", query: "", start: 0 };
let players: ListView = { kind: "players", query: "", start: 0 };

openButton.addEventListener("click", () => void openSave());
for (const button of navigation) {
  button.addEventListener("click", () => navigate(() => {
    if (button.dataset.nav === "overview") show({ kind: "overview" });
    if (button.dataset.nav === "clubs") show(clubs);
    if (button.dataset.nav === "players") show(players);
    if (button.dataset.nav === "staff") show(staff);
    if (button.dataset.nav === "recruitment" && active && view.kind !== "recruitment") show(recruitment);
    if (button.dataset.nav === "integrity" && active) show({ kind: "integrity", search: "", start: 0 });
    if (button.dataset.nav === "competitions" && active) show(competitions);
    if (button.dataset.nav === "squad-depth" && active && view.kind !== "squad-depth") show(squadDepth);
    if (button.dataset.nav === "review") {
      if ((view.kind === "club" || view.kind === "detail") && view.from === "review") returnToReview(view);
      else show({ kind: "review" });
    }
  }));
}

main.addEventListener("input", (event) => {
  if (!(event.target instanceof HTMLInputElement)) return;
  if (event.target.id !== "search" || view.kind === "staff" || !("query" in view)) return;
  view.query = event.target.value;
  view.start = 0;
  const list = view;
  ++ticket;
  main.querySelector("#results")?.setAttribute("aria-busy", "true");
  window.clearTimeout(timer);
  timer = window.setTimeout(() => void loadList(list), 140);
});

main.addEventListener("change", (event) => {
  if (!(event.target instanceof HTMLSelectElement)) return;
  const value = event.target.value ? Number(event.target.value) : undefined;
  if (event.target.id === "roster-squad" && view.kind === "roster") {
    view.squad = value;
    reloadList(view);
  }
});

function wireIdentitySearch(form: HTMLFormElement): void {
  for (const input of form.querySelectorAll<HTMLInputElement>('#profile-identity [role="combobox"]')) {
    const isName = input.id.startsWith("name-");
    mountSearchCombo(input, {
      pageSize: isName ? 15 : 30,
      async load(query, start) {
        const page = isName
          ? await invoke<Page<string>>("find_names", { field: Number(input.id.slice("name-".length)), query, start })
          : await invoke<Page<string>>("find_countries", { query, start });
        return { total: page.total, items: page.items.map((label) => ({ label, value: label })) };
      },
    });
  }
}

function readProfile(form: HTMLFormElement, birthDate: string, preferences: PreferenceIds | null, attributeUndos: ReadonlySet<string>, attributeCopies: ReadonlySet<string>) {
  const data = moneyFormData(form);
  const contract = readContract(data);
  const trialEnd = readDate(data, "trial-end");
  const transfer = readTransfer(data);
  const scheduledTransfer = readScheduledTransfer(data);
  const loanEnd = readDate(data, "loan-end");
  const loanRecall = data.has("loan-recall");
  const loanWageShare = data.has("loan-wage") ? Number(data.get("loan-wage")) : null;
  const loanAllowCupMatches = data.has("loan-cup") ? data.get("loan-cup") === "true" : null;
  const loanAllowParentMatches = data.has("loan-parent") ? data.get("loan-parent") === "true" : null;
  const newLoan = readNewLoan(data);
  const compensation = data.get("release-compensation");
  const releaseCompensation = compensation ? Number(compensation) : null;
  const squadState = data.has("squad-morale") ? readSquad(data) : null;
  const suspensions = [...form.querySelectorAll<HTMLInputElement>("[data-suspension]")]
    .flatMap((input) => {
      const value = data.has(`remove-${input.id}`) ? 0 : input.valueAsNumber;
      return value === Number(input.dataset.original) ? [] : [[Number(input.dataset.suspension), value]];
    });
  const newSuspension = readNewSuspension(data);
  const attributes = [...form.querySelectorAll<HTMLInputElement>("[data-attribute]")]
    .filter((input) => (input.value !== input.defaultValue || attributeCopies.has(input.dataset.attribute!))
      && !attributeUndos.has(input.dataset.attribute!))
    .map((input) => ({ key: input.dataset.attribute, value: input.valueAsNumber }));
  const ca = Number(data.get("ca"));
  const pa = Number(data.get("pa"));
  const names = nameLabels.map((_, index) => String(data.get(`name-${index}`) ?? ""));
  const nationalities = nationalityLabels.map((_, index) => String(data.get(`nation-${index}`) ?? ""));
  const restriction = form.querySelector<HTMLInputElement>("#international-primary-only");
  const international = { caps: Number(data.get("international-caps")), goals: Number(data.get("international-goals")), primary_only: restriction?.checked ?? null };
  const action = data.get("retirement-action");
  const retirement = action === "date" ? readDate(data, "retirement-date") : action || null;
  return { ca, pa, names, birthDate, retirement, concerns: data.getAll("concern").map(Number), nationalities, international, attributes, preferences, squadState, suspensions, newSuspension,
    contract, trialEnd, loanEnd, loanRecall, loanWageShare, loanAllowCupMatches, loanAllowParentMatches,
    releaseCompensation, transfer, scheduledTransfer, newLoan };
}

main.addEventListener("click", (event) => {
  const button = (event.target as HTMLElement).closest<HTMLButtonElement>("button");
  if (!button || busy || button.closest('[aria-busy="true"]')) return;
  if (button.hasAttribute("data-integrity")) {
    show({ kind: "integrity", search: "", start: 0 });
    return;
  }
  if (button.dataset.preferenceBatch) {
    const enabled = button.dataset.preferenceBatch === "stage";
    void work(async () => {
      preferenceBatchCount = await invoke<number>("set_preference_batch", { enabled });
      resetReviewFilters();
      if (enabled) exported = "";
      show(enabled ? { kind: "review" } : view);
    });
    return;
  }
  if (view.kind === "review" && button.hasAttribute("data-league-impacts")) {
    void showLeagueImpacts(escape);
    return;
  }
  if (button.dataset.breadcrumb !== undefined) {
    const step = breadcrumbSteps(view)[Number(button.dataset.breadcrumb)];
    if (step) navigate(step.open);
    return;
  }
  if (button.dataset.openStaff !== undefined && (view.kind === "staff" || view.kind === "club")) {
    const from = view.kind === "staff" ? { ...view } : { ...view, section: "squad" as const, field: undefined };
    const id = Number(button.dataset.openStaff);
    const table = button.closest("table");
    const ids = Array.from(table?.querySelectorAll<HTMLButtonElement>("[data-open-staff]") ?? [],
      (row) => Number(row.dataset.openStaff));
    const offset = ids.indexOf(id);
    const listPosition = offset < 0 ? undefined : {
      index: (from.kind === "staff" ? from.start : 0) + offset,
      total: Number(table?.dataset.staffTotal ?? ids.length),
      ids,
    };
    navigate(() => {
      if (from.kind === "staff") staff = from;
      show({ kind: "staff-profile", id, from, listPosition });
    });
    return;
  }
  if (button.dataset.staffStep && view.kind === "staff-profile") {
    stepStaff(view, Number(button.dataset.staffStep));
    return;
  }
  if (button.dataset.staffClubProfile !== undefined && view.kind === "staff-profile") {
    const profile = view;
    const id = Number(button.dataset.staffClubProfile);
    navigate(() => show(profile.from !== "review" && profile.from.kind === "club" && profile.from.id === id
      ? profile.from : { kind: "club", id, from: profile, section: "squad" }));
    return;
  }
  const sortField = button.dataset.playerOrder;
  if ((view.kind === "players" || view.kind === "roster") &&
      (sortField === "name" || sortField === "position" || sortField === "ca" || sortField === "pa" ||
        sortField === "scout" || sortField === "age")) {
    view.order = nextPlayerOrder(view.order, sortField);
    reloadList(view, `[data-player-order="${sortField}"]`);
    return;
  }
  if (view.kind === "welcome" && button.hasAttribute("data-undo-recent") && removedRecent) {
    const { entry, index } = removedRecent;
    const entries = recentSaves.slice();
    entries.splice(index, 0, entry);
    removedRecent = undefined;
    const saved = storeRecentSaves(entries);
    show(view, false);
    main.querySelector<HTMLButtonElement>(`[data-recent-save="${index}"]`)?.focus();
    notice(() => t(saved ? "recentRestored" : "recentNotStored"), !saved);
    return;
  }
  if (view.kind === "welcome" && button.dataset.removeRecent !== undefined) {
    const index = Number(button.dataset.removeRecent);
    const recent = recentSaves[index];
    if (!recent) return;
    removedRecent = { entry: recent, index };
    const saved = storeRecentSaves(recentSaves.filter((entry) => entry.path !== recent.path));
    if (failedRecent?.path === recent.path) failedRecent = undefined;
    show(view, false);
    main.querySelector<HTMLButtonElement>("[data-undo-recent]")?.focus();
    notice(() => t(saved ? "ready" : "recentNotStored"), !saved);
    return;
  }
  if (view.kind === "welcome" && button.dataset.recentSave !== undefined) {
    const recent = recentSaves[Number(button.dataset.recentSave)];
    if (recent) void openSave({ path: recent.path, recent });
    return;
  }
  if (button.dataset.playerStep && view.kind === "detail") {
    stepPlayer(view, Number(button.dataset.playerStep));
    return;
  }
  if (view.kind === "review" && button.dataset.reviewToggle) {
    const key = button.dataset.reviewToggle;
    const collapsed = activeReviewCollapses();
    if (!collapsed.delete(key)) collapsed.add(key);
    updateReviewResults();
    return;
  }
  if (view.kind === "review" && button.hasAttribute("data-review-toggle-all")) {
    const collapsed = activeReviewCollapses();
    const visible = [...main.querySelectorAll<HTMLElement>("[data-review-group]:not([hidden])")];
    const keys = visible.map((group) => group.dataset.reviewGroup!);
    const shouldCollapse = keys.some((key) => !collapsed.has(key));
    for (const key of keys) {
      if (shouldCollapse) collapsed.add(key);
      else collapsed.delete(key);
    }
    updateReviewResults();
    setReviewScrollTop(0);
    return;
  }
  if (button.dataset.staff !== undefined && view.kind === "review") {
    show({ kind: "staff-profile", id: Number(button.dataset.staff), from: "review", field: button.dataset.staffField,
      reviewOrigin: { id: button.id, scrollTop: reviewScrollTop() } });
    return;
  }
  if (button.dataset.undoStaff && view.kind === "review") {
    void work(async () => {
      const scrollTop = reviewScrollTop();
      staffChanges = await invoke<StaffChange[]>("undo_staff_attribute", { id: Number(button.dataset.owner), key: button.dataset.undoStaff });
      show({ kind: "review" }, false);
      setReviewScrollTop(scrollTop);
      main.querySelector<HTMLInputElement>("#review-search")?.focus({ preventScroll: true });
    });
    return;
  }
  if (button.dataset.undoClub && view.kind === "review") {
    const previous = reviewUndoButtons().indexOf(button);
    const scrollTop = reviewScrollTop();
    void work(async () => {
      try {
        clubChanges = await invoke<ClubChange[]>("undo_club_field", { id: Number(button.dataset.owner), field: button.dataset.undoClub,
          ground: button.dataset.ground === undefined ? null : Number(button.dataset.ground),
          honour: button.dataset.honour === undefined ? null : Number(button.dataset.honour) });
      } catch (error) {
        const cell = button.closest("tr")?.querySelector(".review-field");
        cell?.querySelector(".undo-error")?.remove();
        const message = document.createElement("p");
        message.className = "undo-error";
        message.setAttribute("role", "alert");
        message.textContent = translatedDiagnostic(error) ?? t("undoError");
        cell?.append(message);
        return;
      }
      notice(() => t("undone"));
      refreshReviewAfterUndo(previous, scrollTop);
    });
    return;
  }
  if ((button.dataset.undo || button.dataset.undoBatch) && view.kind === "review") {
    const previous = reviewUndoButtons().indexOf(button);
    const scrollTop = reviewScrollTop();
    void work(async () => {
      main.querySelector(".undo-error")?.remove();
      try {
        if (button.dataset.undoBatch) {
          ({ players: changes, clubs: clubChanges } = await invoke<{ players: PlayerProfile[]; clubs: ClubChange[] }>(
            "undo_quick_squad", { id: Number(button.dataset.undoBatch) },
          ));
        } else {
          changes = await invoke<PlayerProfile[]>("undo_field", { id: Number(button.dataset.owner), field: button.dataset.undo });
        }
      } catch (error) {
        const message = document.createElement("p");
        message.className = "undo-error";
        message.setAttribute("role", "alert");
        message.textContent = t("undoError");
        message.title = editorError(error);
        button.closest("td, .review-totals")?.append(message);
        return;
      }
      notice(() => t("undone"));
      refreshReviewAfterUndo(previous, scrollTop);
    });
    return;
  }
  if (button.dataset.foot && view.kind === "detail") {
    const left = main.querySelector<HTMLInputElement>("#attribute-left_foot");
    const right = main.querySelector<HTMLInputElement>("#attribute-right_foot");
    if (left && right) {
      left.value = button.dataset.foot === "right" ? "1" : "20";
      right.value = button.dataset.foot === "left" ? "1" : "20";
      left.dispatchEvent(new Event("input", { bubbles: true }));
      right.dispatchEvent(new Event("input", { bubbles: true }));
    }
    return;
  }
  const reviewField = button.dataset.reviewClubField;
  if (view.kind === "review" && reviewField && (reviewField.startsWith("fixture_date_") ||
    reviewField === "points_deduction" || reviewField === "state_swap")) {
    const club = Number(button.dataset.club);
    void work(async () => {
      const selected = await invoke<{ id: number; label: string }>("competition_edit_target", { club, field: reviewField });
      const fixtureKey = reviewField.startsWith("fixture_date_") ? reviewField.slice("fixture_date_".length) : undefined;
      competitions = { kind: "competitions", search: "", start: 0, selected, future: false, offset: 0, fixtureKey };
      const target = fixtureKey ? `[data-reschedule="${fixtureKey}"]` :
        reviewField === "points_deduction" ? `[data-deduct="${club}"]` : `[data-registration="${club}"]`;
      show(competitions, true, target);
    });
    return;
  }
  if (view.kind === "review" && Number(button.dataset.club) < 0) {
    const pair = clubChanges.find(change => change.id === Number(button.dataset.club) && (change.field.startsWith("qualification_") || ["extra_promotion", "league_movement", "league_movement_preview", "cup_entries", "league_ranking"].includes(change.field)));
    if (pair) {
      competitions = { kind: "competitions", search: "", start: 0, future: false, offset: 0,
        selected: { id: -pair.id, label: pair.name } };
      show(competitions);
    }
    return;
  }
  if (button.dataset.club !== undefined && (view.kind === "clubs" || view.kind === "competitions" || view.kind === "review")) {
    show({ kind: "club", id: Number(button.dataset.club), from: view.kind === "review" ? "review" : { ...view },
      reviewOrigin: view.kind === "review" ? { id: button.id, scrollTop: reviewScrollTop() } : undefined,
      section: (button.dataset.reviewClubSection as ClubSection | undefined) ?? (view.kind === "competitions" ? "history" : "identity"),
      field: button.dataset.reviewClubField,
      groundId: button.dataset.reviewGround === undefined ? undefined : Number(button.dataset.reviewGround),
      honour: button.dataset.honour === undefined ? undefined : Number(button.dataset.honour) });
    return;
  }
  if (button.dataset.roster !== undefined && view.kind === "clubs") {
    const club = displayedClubs.find((item) => item.id === Number(button.dataset.roster));
    if (club) show({ kind: "roster", query: "", start: 0, club });
    return;
  }
  if (button.dataset.movePlayer !== undefined && view.kind === "roster" && view.club) {
    const list = view;
    const id = Number(button.dataset.movePlayer);
    const club = view.club.id;
    const destination = Number(button.dataset.moveTeam);
    void work(async () => {
      changes = await invoke<PlayerProfile[]>("stage_roster_team_move", { id, club, destination });
      notice(() => t("teamUpdated"));
      if (view === list) await loadList(list, `[data-move-player="${id}"]`);
    });
    return;
  }
  if (button.dataset.installmentStart !== undefined && view.kind === "club") {
    const current = view;
    navigate(() => show({ ...current, installmentStart: Number(button.dataset.installmentStart), field: undefined }));
    return;
  }
  if (button.dataset.player !== undefined && view.kind !== "welcome" && view.kind !== "detail") {
    const id = Number(button.dataset.player);
    if (view.kind === "integrity") {
      show({ kind: "detail", id, from: view, section: "preferences" });
    } else if (view.kind === "review") {
      show({ kind: "detail", id, from: "review", section: button.dataset.reviewSection as ProfileSection | undefined,
        reviewField: button.dataset.reviewField,
        reviewOrigin: { id: button.id, scrollTop: reviewScrollTop() } });
    } else if (view.kind !== "staff" && "query" in view && displayedPlayers) {
      const offset = displayedPlayers.ids.indexOf(id);
      if (offset < 0) return;
      const fromMovements = view.kind === "roster" && button.hasAttribute("data-movements");
      show({ kind: "detail", id, from: { ...view }, fromMovements, section: fromMovements ? "contract" : undefined,
        listPosition: { ...displayedPlayers, index: view.start + offset } });
    }
    return;
  }
  switch (button.dataset.action) {
    case "back-to-overview":
      if (view.kind === "review") show({ kind: "overview" });
      break;
    case "open": void openSave(); break;
    case "open-exported":
      if (exported) void openSave({ path: exported });
      break;
    case "show-exported":
      if (exported) void work(async () => {
        const status = main.querySelector("#exported-action-status");
        if (status) status.textContent = "";
        try {
          await invoke("show_exported_copy_in_folder");
        } catch {
          if (status) status.textContent = t("showExportedError");
        }
      });
      break;
    case "club-roster":
      if (view.kind === "club") {
        const current = view;
        navigate(() => show({ kind: "roster", query: "", start: 0,
          club: { id: current.id, name: current.name ?? t("roster") }, clubProfile: { ...current, section: "squad" } }));
      }
      break;
    case "linked-team-roster":
      if (view.kind === "club") {
        const current = view;
        navigate(() => show({ kind: "roster", query: "", start: 0, clubProfile: current,
          club: { id: Number(button.dataset.teamId), name: button.dataset.teamName ?? t("linkedRoster") } }));
      }
      break;
    case "load-club-links":
      if (view.kind === "club") {
        const current = view;
        navigate(async () => {
          const installation = await open({ title: resolveCopy(copy("selectTheChampionshipManager0102Folder")), directory: true, multiple: false });
          if (!installation) return;
          const count = await invoke<number>("load_club_links", { installation });
          rememberGameInstallation(installation);
          automaticClubCatalog = Promise.resolve(true);
          notice(count === 0 ? copy("clubCatalogueLoaded") : count === 1 ? copy("oneClubLinkIdentified") : copy("clubLinksIdentified", count));
          try {
            await readGameCurrency();
          } finally {
            show({ ...current }, false);
          }
        });
      }
      break;
    case "review-detail": {
      const profile = view;
      navigate(() => {
        if ((profile.kind === "club" || profile.kind === "detail" || profile.kind === "staff-profile") && profile.from === "review") returnToReview(profile);
        else show({ kind: "review" });
      });
      break;
    }
    case "next":
    case "previous":
      if (view.kind !== "staff" && "query" in view) {
        window.clearTimeout(timer);
        view.start = Math.max(0, view.start + (button.dataset.action === "next" ? pageSize : -pageSize));
        void loadList(view, `[data-action="${button.dataset.action}"]:enabled`);
      }
      break;
    case "discard":
      void work(async () => {
        const count = reviewChangeCount();
        discardDialog.querySelector<HTMLElement>("#discard-description")!.textContent =
          t("confirmDiscardChanges", { changes: reviewChangesLabel(count) });
        if (await dialogChoice(discardDialog) !== "discard") return;
        try {
          await invoke("discard_changes");
        } catch (error) {
          showOperationError("discardError", error);
          return;
        }
        changes = [];
        preferenceBatchCount = 0;
        clubChanges = [];
        staffChanges = [];
        resetReviewFilters();
        notice(() => t("discarded"));
        show({ kind: "review" });
      });
      break;
    case "export": void work(async () => { await exportCopy(); }); break;
  }
});

document.querySelector<HTMLButtonElement>("#settings-open")!.addEventListener("click", () => {
  settingsMessage = undefined;
  settingsStatus.textContent = "";
  renderCurrencySettings();
  settingsDialog.showModal();
  if (!active && currencyInstallation && !gameCurrency) void work(readGameCurrency);
});

localeSelect.addEventListener("change", () => {
  const selected = localeSelect.value;
  if (!isLocale(selected) || busy) return;
  setLocale(selected);
  syncLanguage();
  // Keep the mounted profile and its unsubmitted form values.
  if (view.kind === "club" || view.kind === "detail") {
    const label = main.querySelector("h1")?.textContent ?? t(view.kind === "club" ? "clubProfile" : "player");
    const trail = main.querySelector(".breadcrumb");
    if (trail) trail.outerHTML = breadcrumb(view, label);
  } else {
    const scrollTop = reviewScrollTop();
    show(view, false);
    if (view.kind === "review") setReviewScrollTop(scrollTop);
  }
});

currencySelect.addEventListener("change", () => {
  if (!isCurrencyChoice(currencySelect.value) || busy) return;
  currencyChoice = currencySelect.value;
  saveCurrencyPreference("cm0102.display-currency", currencyChoice);
  syncCurrency();
  if (currencyChoice === "auto" && (active || currencyInstallation)) void work(readGameCurrency);
});

function rememberGameInstallation(installation: string | null): void {
  currencyInstallation = installation;
  saveCurrencyPreference("cm0102.currency-installation", installation);
}

async function setCurrencyInstallation(installation: string | null): Promise<void> {
  rememberGameInstallation(installation);
  automaticClubCatalog = undefined;
  currencyChoice = "auto";
  saveCurrencyPreference("cm0102.display-currency", currencyChoice);
  await readGameCurrency();
  const detected = gameCurrency && gameCurrencies[gameCurrency.index]?.[0];
  if (detected) notice(() => t("gameCurrencyFound", { code: detected }));
  else notice(() => t("gameCurrencyUnavailable"));
}

currencyInstallationButton.addEventListener("click", () => void work(async () => {
  const installation = await open({ title: resolveCopy(copy("selectTheChampionshipManager0102Folder")), directory: true, multiple: false });
  if (installation) await setCurrencyInstallation(installation);
}));
currencyFromSaveButton.addEventListener("click", () => void work(() => setCurrencyInstallation(null)));

const topSearchCombo = mountSearchCombo(topSearchInput, {
  pageSize: 16,
  selectFirstOnEnter: true,
  async load(query, start) {
    const page = await invoke<Page<SaveSearchResult>>("search_save", { query, start });
    return { total: page.total, items: page.items.map((item) => ({
      value: item,
      label: item.name,
      detail: item.kind === "club" ? t("club") : item.club ?? t("players"),
    })) };
  },
  onSelect: (item) => navigate(() => {
    const from = view.kind === "detail" || view.kind === "club" ? view.from
      : view.kind === "review" ? "review"
      : view.kind === "welcome" ? { kind: "overview" } as const
      : view;
    topSearchCombo.reset();
    if (item.kind === "club") show({ kind: "club", id: item.id, from, section: "identity" });
    else show({ kind: "detail", id: item.id, from });
  }),
});
topSearchToggle.addEventListener("click", () => {
  if (topSearchToggle.getAttribute("aria-expanded") === "true") {
    closeTopSearch();
  } else {
    topSearchToggle.setAttribute("aria-expanded", "true");
    topSearchInput.focus();
  }
});
topSearch.addEventListener("focusout", (event) => {
  if (!(event.relatedTarget instanceof Node) || !topSearch.contains(event.relatedTarget)) closeTopSearch();
});
topSearch.addEventListener("keydown", (event) => {
  if (event.key !== "Escape" || event.defaultPrevented || topSearchToggle.getAttribute("aria-expanded") !== "true") return;
  event.preventDefault();
  closeTopSearch();
  topSearchToggle.focus();
});

document.addEventListener("keydown", event => {
  if (event.defaultPrevented || event.isComposing || !event.ctrlKey || event.altKey || event.shiftKey || event.metaKey
    || !active || busy || document.querySelector("dialog[open]")) return;
  const key = event.key.toLowerCase();
  const input = key === "k" ? topSearchInput : key === "f" && view.kind === "review"
    ? main.querySelector<HTMLInputElement>("#review-search") : null;
  if (!input) return;
  event.preventDefault();
  if (input === topSearchInput && topSearchToggle.offsetWidth) topSearchToggle.setAttribute("aria-expanded", "true");
  input.focus();
  input.select();
});

mountAppearance();
observeProfileCopy();
observeFieldHelp();
syncLanguage();
setupWindowControls();
show(view);
setupAbout(() => {
  if (busy) return copy("waitForEditorBeforeUpdate");
  if (profileEditor?.dirty() || changes.length || clubChanges.length || staffChanges.length || preferenceBatchCount) {
    return copy("finishEditsBeforeUpdate");
  }
  return null;
});
document.querySelector("#startup-progress")?.remove();
