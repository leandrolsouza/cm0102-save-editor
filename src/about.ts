import { copy } from "./profile-copy";
import { getVersion } from "@tauri-apps/api/app";
import { Channel, invoke, isTauri } from "@tauri-apps/api/core";

type Phase = "idle" | "checking" | "available" | "downloading" | "ready" | "installing";
type DownloadProgress = { downloaded: number; total: number | null };

const actionLabels: Record<Phase, string> = {
  idle: copy("checkForUpdates"),
  checking: copy("checking"),
  available: copy("downloadUpdate"),
  downloading: copy("downloading"),
  ready: copy("restartAndInstall"),
  installing: copy("installing"),
};

const updateFailures = {
  unavailable: "updateUnavailable", checkFirst: "updateCheckFirst", downloadFirst: "updateDownloadFirst",
  pendingChanges: "updatePendingChanges", invalidFeed: "updateInvalidFeed", network: "updateNetworkError",
  releaseUnavailable: "updateReleaseUnavailable",
  unsupportedPlatform: "updateUnsupportedPlatform", insecureEndpoint: "updateInsecureEndpoint",
  invalidSignature: "updateInvalidSignature", missingSignedVersion: "updateMissingSignedVersion",
  invalidInstaller: "updateInvalidInstaller",
} as const;

function updateError(error: unknown, fallback: string): string {
  if (typeof error !== "object" || error === null || !("code" in error)) return fallback;
  const { code } = error;
  if (code === "signedVersionMismatch" && "signed" in error && "announced" in error
      && typeof error.signed === "string" && typeof error.announced === "string") {
    return copy("updateSignedVersionMismatch", error.signed, error.announced);
  }
  if (code === "system") return "number" in error && typeof error.number === "number"
    ? copy("updateSystemErrorCode", error.number) : copy("updateSystemError");
  return typeof code === "string" && Object.hasOwn(updateFailures, code)
    ? copy(updateFailures[code as keyof typeof updateFailures]) : fallback;
}

export function setupAbout(installationBlock: () => string | null): void {
  const desktop = isTauri();
  const dialog = document.querySelector<HTMLDialogElement>("#about-dialog")!;
  const aboutButton = document.querySelector<HTMLButtonElement>("#about-open")!;
  const closeButton = document.querySelector<HTMLButtonElement>("#about-close")!;
  const linkStatus = document.querySelector<HTMLElement>("#about-link-status")!;
  const message = document.querySelector<HTMLElement>("#update-message")!;
  const announcement = document.querySelector<HTMLElement>("#update-announcement")!;
  const notice = document.querySelector<HTMLButtonElement>("#update-notice")!;
  const action = document.querySelector<HTMLButtonElement>("#update-action")!;
  const progress = document.querySelector<HTMLProgressElement>("#update-progress")!;
  let phase: Phase = "idle";
  let version = "";

  function render(next: Phase, detail = ""): void {
    phase = next;
    const applying = next === "installing";
    message.textContent = detail;
    message.hidden = !detail;
    action.textContent = actionLabels[next];
    action.disabled = !desktop || next === "checking" || next === "downloading" || applying;
    closeButton.disabled = applying;
    progress.hidden = next !== "downloading";
    notice.hidden = !version;
    notice.textContent = next === "ready" ? copy("updateReadyNotice", version) : copy("updateAvailableNotice", version);
  }

  async function check(manual: boolean): Promise<void> {
    render("checking", manual ? copy("checkingGithub") : "");
    try {
      const result = await invoke<string | null>("check_app_update");
      if (result) {
        version = result;
        const text = copy("updateAvailableMessage", version);
        render("available", text);
        if (!dialog.open) announcement.textContent = text;
      } else {
        render("idle", manual ? copy("youReOnTheLatestVersion") : "");
      }
    } catch (error) {
      render("idle", manual ? updateError(error, copy("couldNotCheckForUpdatesTryAgain")) : "");
    }
  }

  async function download(): Promise<void> {
    progress.removeAttribute("value");
    render("downloading", copy("downloadingVersion", version));
    const channel = new Channel<DownloadProgress>();
    channel.onmessage = ({ downloaded, total }) => {
      if (total && phase === "downloading") {
        progress.max = total;
        progress.value = downloaded;
      }
    };
    try {
      await invoke("download_app_update", { progress: channel });
      const text = copy("updateReadyMessage", version);
      render("ready", text);
      if (!dialog.open) announcement.textContent = text;
    } catch (error) {
      version = "";
      render("idle", updateError(error, copy("theDownloadDidNotFinishTryAgain")));
    }
  }

  async function install(): Promise<void> {
    const blocked = installationBlock();
    if (blocked) {
      render("ready", blocked);
      return;
    }
    render("installing", copy("installingVersion", version));
    try {
      await invoke("install_app_update");
    } catch (error) {
      render("ready", updateError(error, copy("installationDidNotStartReviewTheChanges")));
    }
  }

  function showAbout(): void {
    if (!dialog.open) dialog.showModal();
  }

  aboutButton.addEventListener("click", showAbout);
  notice.addEventListener("click", showAbout);
  action.addEventListener("click", () => {
    switch (phase) {
      case "idle": void check(true); break;
      case "available": void download(); break;
      case "ready": void install(); break;
    }
  });
  dialog.addEventListener("cancel", (event) => {
    if (phase === "installing") event.preventDefault();
  });
  for (const link of dialog.querySelectorAll<HTMLButtonElement>("[data-project-link]")) {
    link.disabled = !desktop;
    link.addEventListener("click", () => {
      linkStatus.hidden = true;
      void invoke("open_project_link", { link: link.dataset.projectLink }).catch(() => {
        linkStatus.hidden = false;
        linkStatus.textContent = copy("couldNotOpenTheLinkInYour");
      });
    });
  }

  if (desktop) {
    void getVersion().then((current) => {
      for (const element of document.querySelectorAll<HTMLElement>("#app-version, #about-version")) {
        element.textContent = `v${current}`;
        element.hidden = false;
      }
    }).catch(() => {});
    void check(false);
  } else {
    render("idle", copy("updateChecksAreAvailableInTheDesktop"));
  }
}
