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
    ReleaseUnavailable,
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
            Error::EmptyEndpoints
            | Error::Semver(_)
            | Error::Serialization(_)
            | Error::UrlParse(_) => Self::InvalidFeed,
            Error::ReleaseNotFound => Self::ReleaseUnavailable,
            Error::Reqwest(error) if error.is_decode() => Self::InvalidFeed,
            Error::Reqwest(_) | Error::Network(_) => Self::Network,
            Error::UnsupportedArch
            | Error::UnsupportedOs
            | Error::TargetNotFound(_)
            | Error::TargetsNotFound(_) => Self::UnsupportedPlatform,
            Error::InsecureTransportProtocol => Self::InsecureEndpoint,
            Error::Minisign(_) | Error::Base64(_) | Error::SignatureUtf8(_) => {
                Self::InvalidSignature
            }
            Error::MissingSignedVersion => Self::MissingSignedVersion,
            Error::SignedVersionMismatch { signed, announced } => {
                Self::SignedVersionMismatch { signed, announced }
            }
            Error::InvalidUpdaterFormat | Error::BinaryNotFoundInArchive => Self::InvalidInstaller,
            Error::Io(error) => Self::System {
                number: error.raw_os_error(),
            },
            Error::TempDirNotFound | Error::FailedToDetermineExtractPath => {
                Self::System { number: None }
            }
            _ => Self::Other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AppUpdate, Error, UpdateFailure, install_app_update};
    use crate::Editor;
    use cm_save::Session;
    use serde_json::{json, to_value};
    use std::{fs, io::Write};
    use tauri::{
        Manager,
        async_runtime::block_on,
        test::{mock_builder, mock_context, noop_assets},
    };

    #[test]
    fn install_command_rejects_a_name_only_edit() {
        let mut club = [0; 581];
        club[4..8].copy_from_slice(b"Club");
        let mut staff = [0; 110];
        staff[8..16].fill(255);
        let mut original_name = [0; 60];
        original_name[..4].copy_from_slice(b"Alex");
        let mut common_name = [0; 60];
        common_name[..3].copy_from_slice(b"Ace");
        let blocks: &[(&str, &[u8])] = &[
            ("club.dat", &club),
            ("staff.dat", &staff),
            ("player.dat", &[0; 70]),
            ("first_names.dat", &original_name),
            ("second_names.dat", &[]),
            ("common_names.dat", &common_name),
        ];
        let mut save = vec![0; 12 + blocks.len() * 268];
        save[..4].copy_from_slice(&3_u32.to_le_bytes());
        save[8..12].copy_from_slice(&(blocks.len() as u32).to_le_bytes());
        for (index, (name, data)) in blocks.iter().enumerate() {
            let entry = 12 + index * 268;
            let offset = save.len() as u32;
            save[entry..entry + 4].copy_from_slice(&offset.to_le_bytes());
            save[entry + 4..entry + 8].copy_from_slice(&(data.len() as u32).to_le_bytes());
            save[entry + 8..entry + 8 + name.len()].copy_from_slice(name.as_bytes());
            save.extend_from_slice(data);
        }
        let path = std::env::temp_dir().join(format!("cm-save-updater-{}.sav", std::process::id()));
        fs::File::create_new(&path)
            .unwrap()
            .write_all(&save)
            .unwrap();
        let mut session = Session::open(&path).unwrap();
        let app = mock_builder()
            .manage(AppUpdate::default())
            .manage(Editor::default())
            .build(mock_context(noop_assets()))
            .unwrap();
        let editor = app.state::<Editor>();
        let abilities = session.player(0).unwrap().abilities;
        session
            .stage_profile(0, abilities, ["Alex", "", "Ace"])
            .unwrap();
        assert!(session.changes().is_empty());
        *editor.0.lock().unwrap() = Some(session);

        let install = || block_on(install_app_update(app.state(), app.state()));
        assert!(matches!(install(), Err(UpdateFailure::PendingChanges)));
        editor.0.lock().unwrap().as_mut().unwrap().discard();
        assert!(matches!(install(), Err(UpdateFailure::CheckFirst)));
        editor.0.lock().unwrap().take();
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn reports_missing_and_mismatched_signed_versions_to_the_interface() {
        assert_eq!(
            to_value(UpdateFailure::from(Error::MissingSignedVersion)).unwrap(),
            json!({ "code": "missingSignedVersion" })
        );
        assert_eq!(
            to_value(UpdateFailure::from(Error::SignedVersionMismatch {
                signed: "3.0.0-beta.12".into(),
                announced: "3.0.0-beta.13".into(),
            }))
            .unwrap(),
            json!({
                "code": "signedVersionMismatch",
                "signed": "3.0.0-beta.12",
                "announced": "3.0.0-beta.13"
            })
        );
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
    let mut state = state.0.lock().await;
    // A failed download may point at a release that is no longer available.
    let mut pending = state.take().ok_or(UpdateFailure::CheckFirst)?;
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
    *state = Some(pending);
    Ok(())
}

#[tauri::command]
pub(crate) async fn install_app_update(
    state: State<'_, AppUpdate>,
    editor: State<'_, super::Editor>,
) -> Result<(), UpdateFailure> {
    let pending = state.0.lock().await;
    let session = editor.0.lock().map_err(|_| UpdateFailure::Other)?;
    if session
        .as_ref()
        .is_some_and(cm_save::Session::has_pending_changes)
    {
        return Err(UpdateFailure::PendingChanges);
    }
    let pending = pending.as_ref().ok_or(UpdateFailure::CheckFirst)?;
    let installer = pending
        .installer
        .as_ref()
        .ok_or(UpdateFailure::DownloadFirst)?;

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
    Linkedin,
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
            ProjectLink::Linkedin => "https://www.linkedin.com/in/leandrolsouza/",
        };
        let target: Vec<u16> = url.encode_utf16().chain([0]).collect();
        // A chamada recebe apenas URLs fixas e uma cadeia terminada em NUL.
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
