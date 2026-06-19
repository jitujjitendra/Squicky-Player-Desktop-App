use crate::media::formats;
use crate::state::{AppState, LibraryItem, LibraryState};
use chrono::Utc;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;
use walkdir::WalkDir;

/// Scan a list of directories for media files and update the library
pub fn scan_directories(state: &Arc<AppState>, folders: &[String]) -> Vec<LibraryItem> {
    let mut library = state.library.lock();
    library.is_scanning = true;
    drop(library);

    let mut new_items = Vec::new();

    for folder in folders {
        let folder_path = Path::new(folder);
        if !folder_path.exists() || !folder_path.is_dir() {
            log::warn!("Library folder does not exist: {}", folder);
            continue;
        }

        log::info!("Scanning folder: {}", folder);

        for entry in WalkDir::new(folder_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            if !path.is_file() {
                continue;
            }

            if !formats::is_supported_media_file(path) {
                continue;
            }

            let path_str = path.to_string_lossy().to_string();

            // Skip if already in library
            {
                let library = state.library.lock();
                if library.items.iter().any(|item| item.path == path_str) {
                    continue;
                }
            }

            // Extract basic metadata
            let title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown")
                .to_string();

            let file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            let is_video = formats::is_video_file(path);

            // Try to get duration and resolution from FFmpeg
            let (duration, width, height) = probe_media_file(&path_str);

            let item = LibraryItem {
                id: Uuid::new_v4().to_string(),
                path: path_str,
                title,
                duration,
                file_size,
                is_video,
                width,
                height,
                added_at: Utc::now(),
                last_played: None,
                play_count: 0,
            };

            new_items.push(item);
        }
    }

    // Update library state
    let mut library = state.library.lock();
    library.items.extend(new_items.clone());
    library.last_scan = Some(Utc::now());
    library.is_scanning = false;

    // Persist to disk
    let _ = library.save();

    log::info!(
        "Library scan complete. Total items: {}",
        library.items.len()
    );

    new_items
}

/// Probe a media file for duration and resolution using FFmpeg
fn probe_media_file(path: &str) -> (Option<f64>, Option<u32>, Option<u32>) {
    match ffmpeg_next::format::input(&path) {
        Ok(ctx) => {
            let duration = if ctx.duration() > 0 {
                Some(ctx.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE))
            } else {
                None
            };

            let mut width = None;
            let mut height = None;

            for stream in ctx.streams() {
                if stream.parameters().medium() == ffmpeg_next::media::Type::Video {
                    let params = stream.parameters();
                    unsafe {
                        width = Some((*params.as_ptr()).width as u32);
                        height = Some((*params.as_ptr()).height as u32);
                    }
                    break;
                }
            }

            (duration, width, height)
        }
        Err(e) => {
            log::debug!("Failed to probe file {}: {}", path, e);
            (None, None, None)
        }
    }
}

/// Search the library for items matching a query
pub fn search_library(library: &LibraryState, query: &str) -> Vec<&LibraryItem> {
    let query_lower = query.to_lowercase();

    library
        .items
        .iter()
        .filter(|item| {
            item.title.to_lowercase().contains(&query_lower)
                || item.path.to_lowercase().contains(&query_lower)
        })
        .collect()
}

/// Add a folder to the library watch list
pub fn add_folder(state: &Arc<AppState>, folder: &str) -> bool {
    let folder_path = Path::new(folder);
    if !folder_path.exists() || !folder_path.is_dir() {
        return false;
    }

    let mut library = state.library.lock();
    let folder_string = folder.to_string();

    if !library.folders.contains(&folder_string) {
        library.folders.push(folder_string);
        let _ = library.save();
        true
    } else {
        false
    }
}

/// Remove a folder from the library watch list and its items
pub fn remove_folder(state: &Arc<AppState>, folder: &str) -> bool {
    let mut library = state.library.lock();

    let initial_len = library.folders.len();
    library.folders.retain(|f| f != folder);

    if library.folders.len() < initial_len {
        // Remove all items from that folder
        library.items.retain(|item| !item.path.starts_with(folder));
        let _ = library.save();
        true
    } else {
        false
    }
}

/// Get all items in the library, optionally filtered
pub fn get_library_items(
    library: &LibraryState,
    filter: Option<LibraryFilter>,
) -> Vec<&LibraryItem> {
    match filter {
        Some(LibraryFilter::VideoOnly) => library.items.iter().filter(|i| i.is_video).collect(),
        Some(LibraryFilter::AudioOnly) => library.items.iter().filter(|i| !i.is_video).collect(),
        Some(LibraryFilter::RecentlyPlayed) => {
            let mut items: Vec<&LibraryItem> = library
                .items
                .iter()
                .filter(|i| i.last_played.is_some())
                .collect();
            items.sort_by(|a, b| b.last_played.cmp(&a.last_played));
            items
        }
        Some(LibraryFilter::RecentlyAdded) => {
            let mut items: Vec<&LibraryItem> = library.items.iter().collect();
            items.sort_by(|a, b| b.added_at.cmp(&a.added_at));
            items
        }
        None => library.items.iter().collect(),
    }
}

/// Library filter options
#[derive(Debug, Clone, Copy)]
pub enum LibraryFilter {
    VideoOnly,
    AudioOnly,
    RecentlyPlayed,
    RecentlyAdded,
}
