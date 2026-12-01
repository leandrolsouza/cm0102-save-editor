use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State, async_runtime::Mutex, ipc::Channel};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

#[derive(Default)]
pub(crate) struct AppUpdate(Mutex<Option<PendingUpdate>>);

struct PendingUpdate {
    update: Update,
    installer: Option<Vec<u8>>,
}

#[derive(Serialize)]
pub(crate) struct UpdateProgress {
    downloaded: u64,
    total: Option<u64>,
}

#[derive(Serialize)]
#[serde(tag = "code", rename_all = "camelCase")]
pub(crate) enum UpdateFailure {
    Unavailable,
    CheckFirst,
    DownloadFirst,
    PendingChanges,
    InvalidFeed,
    Network,
    UnsupportedPlatform,
    InsecureEndpoint,
    InvalidSignature,
    MissingSignedVersion,
    SignedVersionMismatch { signed: String, announced: String },
    InvalidInstaller,
    System { number: Option<i32> },
    Other,
}

impl From<Error> for UpdateFailure {
    fn from(error: Error) -> Self {
        match error {
            Error::EmptyEndpoints | Error::Semver(_) | Error::Serialization(_)
            | Error::ReleaseNotFound | Error::UrlParse(_) => Self::InvalidFeed,
            Error::Reqwest(_) | Error::Network(_) => Self::Network,
            Error::UnsupportedArch | Error::UnsupportedOs | Error::TargetNotFound(_)
            | Error::TargetsNotFound(_) => Self::UnsupportedPlatform,
            Error::InsecureTransportProtocol => Self::InsecureEndpoint,
            Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_) => Self::InvalidSignature,
            Error::MissingSignedVersion => Self::MissingSignedVersion,
            Error::SignedVersionMismatch { signed, announced } => {
                Self::SignedVersionMismatch { signed, announced }
            }
            Error::InvalidUpdaterFormat | Error::BinaryNotFoundInArchive => Self::InvalidInstaller,
            Error::Io(error) => Self::System { number: error.raw_os_error() },
            Error::TempDirNotFound | Error::FailedToDetermineExtractPath => {
                Self::System { number: None }
            }
            _ => Self::Other,
        }
    }
}

#[tauri::command]
pub(crate) async fn check_app_update(
    app: AppHandle,
    state: State<'_, AppUpdate>,
) -> Result<Option<String>, UpdateFailure> {
    if !app.config().plugins.0.contains_key("updater") {
        return Err(UpdateFailure::Unavailable);
    }

    let mut pending = state.0.lock().await;
    if let Some(pending) = pending.as_ref() {
        return Ok(Some(pending.update.version.clone()));
    }

    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(10))
        .build()?;
    let Some(mut update) = updater.check().await? else {
        return Ok(None);
    };

    update.timeout = Some(Duration::from_secs(300));
    let version = update.version.clone();
    *pending = Some(PendingUpdate {
        update,
        installer: None,
    });
    Ok(Some(version))
}

#[tauri::command]
pub(crate) async fn download_app_update(
    state: State<'_, AppUpdate>,
    progress: Channel<UpdateProgress>,
) -> Result<(), UpdateFailure> {
    let mut pending = state.0.lock().await;
    let pending = pending.as_mut().ok_or(UpdateFailure::CheckFirst)?;
    if pending.installer.is_none() {
        let mut downloaded = 0;
        let mut last_progress: Option<Instant> = None;
        let installer = pending
            .update
            .download(
                |chunk, total| {
                    downloaded += chunk as u64;
                    if last_progress.is_none_or(|last| last.elapsed() >= Duration::from_millis(125))
                    {
                        let _ = progress.send(UpdateProgress { downloaded, total });
                        last_progress = Some(Instant::now());
                    }
                },
                || {},
            )
            .await?;
        pending.installer = Some(installer);
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn install_app_update(
    state: State<'_, AppUpdate>,
    editor: State<'_, super::Editor>,
) -> Result<(), UpdateFailure> {
    let pending = state.0.lock().await;
    let pending = pending.as_ref().ok_or(UpdateFailure::CheckFirst)?;
    let installer = pending
        .installer
        .as_ref()
        .ok_or(UpdateFailure::DownloadFirst)?;
    let session = editor.0.lock().map_err(|_| UpdateFailure::Other)?;
    if session
        .as_ref()
        .is_some_and(|session| !session.changes().is_empty() || !session.club_changes().is_empty())
    {
        return Err(UpdateFailure::PendingChanges);
    }

    // No Windows, o instalador fecha o processo e reabre o editor após a instalação.
    pending
        .update
        .install(installer)
        .map_err(UpdateFailure::from)
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ProjectLink {
    Repository,
    Support,
}

#[tauri::command]
pub(crate) fn open_project_link(link: ProjectLink) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::ptr::null;
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

        let url = match link {
            ProjectLink::Repository => "https://github.com/leandrolsouza/cm0102-save-editor",
            ProjectLink::Support => "https://github.com/leandrolsouza/cm0102-save-editor/issues",
        };
        let target: Vec<u16> = url.encode_utf16().chain([0]).collect();
        // A chamada recebe apenas URLs fixas do projeto e uma cadeia terminada em NUL.
        let result = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                null(),
                target.as_ptr(),
                null(),
                null(),
                SW_SHOWNORMAL,
            )
        };
        if result as isize > 32 {
            return Ok(());
        }
    }
    #[cfg(not(windows))]
    let _ = link;

    Err("Não foi possível abrir o link no navegador.".into())
}
