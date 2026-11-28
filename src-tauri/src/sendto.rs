//! "Send to" -- hand a finished track to the mixing or mastering app.
//!
//! The sibling app opens in the browser with the track already loading: this
//! app serves the file once over loopback (`localshare.rs`) and the page fetches
//! it. Until 2026-11-28 this was a link-out that revealed the file for the user
//! to drag in (ARCHITECTURE 8).

use std::path::{Path, PathBuf};

use create_core::project::TrackId;
use serde::Deserialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::localshare::{percent_encode, LocalShare};
use crate::ConfigDir;

/// Which sibling app a track is being sent to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendTarget {
    /// Stem separation and mixing.
    Mixing,
    /// Mastering chains.
    Mastering,
}

/// Shown when the sidecar names an audio file that is not on disk.
const MISSING_FILE: &str = "That track's audio file is not where the app left it. \
Restore or regenerate the track, then try Send to again.";

/// The address of each sibling app.
///
/// The **only** place this app hardcodes the siblings' addresses, and a product
/// decision rather than a constant to bury. Since 2026-11-28 both siblings live
/// on one origin, `app.latentbeats.com`, under `/mixing/` and `/mastering/`
/// (one origin is what lets them hand files to each other); the old
/// `app.latentmixer.com` and `app.latentmastering.com` redirect there.
pub fn target_url(target: SendTarget) -> &'static str {
    match target {
        SendTarget::Mixing => "https://app.latentbeats.com/mixing/",
        SendTarget::Mastering => "https://app.latentbeats.com/mastering/",
    }
}

/// The page to open: the sibling app, told where to fetch the track.
pub fn import_url(target: SendTarget, file_url: &str) -> String {
    format!("{}?import={}", target_url(target), percent_encode(file_url))
}

/// The name the track arrives with in the sibling app: `stem` (the frontend's
/// filename-safe title, the same one Export suggests) plus the file's own
/// extension. Path separators are dropped, so it can only ever be a file name.
fn arrival_name(stem: &str, path: &Path) -> String {
    let clean: String = stem
        .chars()
        .filter(|c| !c.is_control() && *c != '/' && *c != '\\')
        .collect();
    let clean = clean.trim();
    let stem = if clean.is_empty() {
        "latentCreate track"
    } else {
        clean
    };
    match path.extension().and_then(|e| e.to_str()) {
        Some(ext) => format!("{stem}.{ext}"),
        None => stem.to_string(),
    }
}

/// Open the sibling app with this track loading in it.
///
/// Refuses outright when the file is missing: a browser tab waiting for a track
/// that cannot come is a worse outcome than a sentence saying why nothing
/// happened.
#[tauri::command]
pub async fn send_to(
    app: AppHandle,
    config_dir: State<'_, ConfigDir>,
    share: State<'_, LocalShare>,
    id: String,
    target: SendTarget,
    name: String,
) -> Result<(), String> {
    let path = track_path(&config_dir.0, &id)?;
    let arrival = arrival_name(&name, &path);
    let file_url = share
        .share(path, arrival)
        .map_err(|e| format!("Could not get the track ready to send: {e}."))?;
    let url = import_url(target, &file_url);
    app.opener().open_url(&url, None::<&str>).map_err(|e| {
        format!(
            "Could not open your browser: {e}. The site is {}.",
            target_url(target)
        )
    })?;
    Ok(())
}

/// Resolve a track id to its audio file, refusing one that is not on disk.
///
/// Separated from the command so the refusal can be tested without a Tauri
/// app handle: everything above the two `opener` calls is ordinary disk work.
fn track_path(root: &Path, id: &str) -> Result<PathBuf, String> {
    let project = crate::projectctx::selected_project(root).map_err(|e| e.to_string())?;
    let track = library::tracks::load_track(root, &project.slug, &TrackId(id.to_string()))
        .map_err(|e| e.to_string())?;
    let path = library::tracks::resolve_track_file(root, &project.slug, &track.file)
        .map_err(|e| e.to_string())?;
    if !path.is_file() {
        return Err(MISSING_FILE.to_string());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: the two addresses are the ones the siblings are actually
    /// deployed at. A typo here is a dead page, and nothing else in the app
    /// mentions these hosts, so no other test can catch it.
    #[test]
    fn test_target_url_names_the_deployed_sibling_apps() {
        assert_eq!(
            target_url(SendTarget::Mixing),
            "https://app.latentbeats.com/mixing/"
        );
        assert_eq!(
            target_url(SendTarget::Mastering),
            "https://app.latentbeats.com/mastering/"
        );
    }

    /// Protects: the page is told where to fetch the track in the one parameter
    /// the sibling apps read, encoded so the address survives as one value.
    #[test]
    fn test_import_url_carries_the_file_address() {
        assert_eq!(
            import_url(
                SendTarget::Mastering,
                "http://127.0.0.1:5000/0123456789abcdef0123456789abcdef"
            ),
            "https://app.latentbeats.com/mastering/?import=http%3A%2F%2F127.0.0.1%3A5000%2F0123456789abcdef0123456789abcdef"
        );
    }

    /// Protects: the arrival name is the title plus the real extension, and can
    /// never carry a path.
    #[test]
    fn test_arrival_name() {
        let p = Path::new("tracks/tr-0001.flac");
        assert_eq!(arrival_name("Night Drive", p), "Night Drive.flac");
        assert_eq!(arrival_name("../a/b", p), "..ab.flac");
        assert_eq!(arrival_name("  ", p), "latentCreate track.flac");
    }

    /// Protects: the wire word the frontend sends is the word this enum
    /// accepts. The frontend hand-mirrors this type (CONVENTIONS), so a
    /// rename on either side has to fail here rather than at a click.
    #[test]
    fn test_send_target_deserializes_from_snake_case() {
        let mixing: SendTarget = serde_json::from_str("\"mixing\"").unwrap();
        let mastering: SendTarget = serde_json::from_str("\"mastering\"").unwrap();
        assert_eq!(mixing, SendTarget::Mixing);
        assert_eq!(mastering, SendTarget::Mastering);
    }

    /// Protects: a sidecar whose audio file has been deleted outside the app
    /// stops the send instead of revealing a path that is not there. The
    /// producer has already hit this on the player (T-402 click-through).
    #[test]
    fn test_track_path_refuses_a_sidecar_whose_audio_is_gone() {
        let root = tempfile::tempdir().unwrap();
        let mut project =
            library::projects::create_project(root.path(), "Night Drive", "2026-09-01T10:00:00Z")
                .unwrap();
        let id = library::tracks::mint_track_id(&mut project);
        let track = create_core::provenance::Track {
            id: id.clone(),
            title: None,
            cover: None,
            file: format!("tracks/{}.flac", id.0),
            duration_s: None,
            provenance: provenance_stub(),
        };
        library::tracks::save_track(root.path(), &project.slug, &track).unwrap();
        library::projects::save_project(root.path(), &project).unwrap();

        let err = track_path(root.path(), &id.0).unwrap_err();
        assert_eq!(err, MISSING_FILE);
    }

    /// Protects: an id no project owns is refused before any path is joined.
    #[test]
    fn test_track_path_refuses_an_unknown_id() {
        let root = tempfile::tempdir().unwrap();
        library::projects::create_project(root.path(), "Night Drive", "2026-09-01T10:00:00Z")
            .unwrap();
        assert!(track_path(root.path(), "tr-9999").is_err());
    }

    fn provenance_stub() -> create_core::provenance::Provenance {
        create_core::provenance::Provenance {
            profile_id: "ace-step-1.5-turbo".to_string(),
            profile_display_name: "ACE-Step 1.5 XL Turbo".to_string(),
            model_license: "Apache-2.0".to_string(),
            template: None,
            spec: create_core::generation::GenerationSpec {
                title: None,
                profile_id: "ace-step-1.5-turbo".to_string(),
                inputs: std::collections::BTreeMap::new(),
                loras: Vec::new(),
                lyrics: None,
            },
            resolved_slots: std::collections::BTreeMap::new(),
            comfy: None,
            created_at: "2026-09-01T10:00:00Z".to_string(),
            prompt_id: None,
        }
    }
}
