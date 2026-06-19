use crate::library;
use crate::media::formats::{self, MediaInfo};
use crate::media::audio::{EqPreset, EqualizerBandInfo};
use crate::media::player::PlaybackState;
use crate::media::subtitles::SubtitleTrackSummary;
use crate::media::streaming::StreamInfo;
use crate::shortcuts::{self, ShortcutCategory};
use crate::state::{AppState, PlaylistItem, PlaylistState, RecentFile, RepeatMode};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::State;

/// Response wrapper for Tauri commands
#[derive(Debug, Serialize, Deserialize)]
pub struct CommandResponse<T: Serialize> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T: Serialize> CommandResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn err(message: &str) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.to_string()),
        }
    }
}

// ============================================================================
// File Commands
// ============================================================================

#[tauri::command]
pub async fn open_file(
    path: String,
    state: State<'_, Arc<AppState>>,
) -> Result<MediaInfo, String> {
    let mut player = state.player.lock();
    match player.open_file(&path) {
        Ok(info) => {
            // Add to recent files
            let mut prefs = state.preferences.lock();
            prefs.add_recent_file(&path, &info.file_name, info.duration);
            let _ = prefs.save();
            Ok(info)
        }
        Err(e) => Err(e.to_string()),
    }
}

#[tauri::command]
pub async fn open_files(
    paths: Vec<String>,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    if paths.is_empty() {
        return Err("No files provided".to_string());
    }

    // Open the first file
    {
        let mut player = state.player.lock();
        if let Err(e) = player.open_file(&paths[0]) {
            return Err(e.to_string());
        }
    }

    // Add the rest to the playlist
    if paths.len() > 1 {
        let mut playlist = state.playlist.lock();
        for path in &paths[1..] {
            playlist.add(path.clone());
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn open_folder(
    path: String,
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<String>, String> {
    let folder_path = std::path::Path::new(&path);
    if !folder_path.exists() || !folder_path.is_dir() {
        return Err("Invalid folder path".to_string());
    }

    let mut media_files: Vec<String> = Vec::new();

    if let Ok(entries) = std::fs::read_dir(folder_path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_file() && formats::is_supported_media_file(&entry_path) {
                if let Some(path_str) = entry_path.to_str() {
                    media_files.push(path_str.to_string());
                }
            }
        }
    }

    media_files.sort();

    // Add all files to playlist
    if !media_files.is_empty() {
        let mut playlist = state.playlist.lock();
        for file in &media_files {
            playlist.add(file.clone());
        }

        // Open the first file
        drop(playlist);
        let mut player = state.player.lock();
        let _ = player.open_file(&media_files[0]);
    }

    Ok(media_files)
}

#[tauri::command]
pub async fn get_recent_files(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<RecentFile>, String> {
    let prefs = state.preferences.lock();
    Ok(prefs.recent_files.clone())
}

#[tauri::command]
pub async fn clear_recent(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut prefs = state.preferences.lock();
    prefs.clear_recent_files();
    let _ = prefs.save();
    Ok(())
}

// ============================================================================
// Playback Commands
// ============================================================================

#[tauri::command]
pub async fn play(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.play().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pause(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.pause().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.stop();
    Ok(())
}

#[tauri::command]
pub async fn seek(position: f64, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.seek(position).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_speed(speed: f64, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.set_speed(speed).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn next_frame(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.next_frame().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn prev_frame(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.prev_frame().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_ab_loop(
    point_a: f64,
    point_b: f64,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut player = state.player.lock();
    player.set_ab_loop(point_a, point_b).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn clear_ab_loop(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.clear_ab_loop();
    Ok(())
}

// ============================================================================
// Audio Commands
// ============================================================================

#[tauri::command]
pub async fn set_volume(volume: f64, state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut player = state.player.lock();
    player.set_volume(volume);
    Ok(())
}

#[tauri::command]
pub async fn get_volume(state: State<'_, Arc<AppState>>) -> Result<f64, String> {
    let player = state.player.lock();
    Ok(player.get_volume())
}

#[tauri::command]
pub async fn set_equalizer_band(
    band_index: usize,
    gain: f64,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut audio = state.audio.lock();
    audio.set_band_gain(band_index, gain);
    Ok(())
}

#[tauri::command]
pub async fn set_equalizer_preset(
    preset: String,
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<EqualizerBandInfo>, String> {
    let preset_enum = match preset.to_lowercase().as_str() {
        "flat" => EqPreset::Flat,
        "bass boost" | "bassboost" => EqPreset::BassBoost,
        "treble boost" | "trebleboost" => EqPreset::TrebleBoost,
        "rock" => EqPreset::Rock,
        "pop" => EqPreset::Pop,
        "jazz" => EqPreset::Jazz,
        "classical" => EqPreset::Classical,
        "electronic" => EqPreset::Electronic,
        "vocal" => EqPreset::Vocal,
        "custom" => EqPreset::Custom,
        _ => return Err(format!("Unknown preset: {}", preset)),
    };

    let mut audio = state.audio.lock();
    audio.set_preset(preset_enum);
    Ok(audio.get_bands())
}

#[tauri::command]
pub async fn get_audio_tracks(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<AudioTrackResponse>, String> {
    let player = state.player.lock();
    if let Some(info) = &player.media_info {
        let tracks: Vec<AudioTrackResponse> = info
            .audio_tracks
            .iter()
            .map(|t| AudioTrackResponse {
                index: t.index,
                codec: format!("{:?}", t.codec),
                channels: t.channels,
                sample_rate: t.sample_rate,
                bitrate: t.bitrate,
                language: t.language.clone(),
                title: t.title.clone(),
            })
            .collect();
        Ok(tracks)
    } else {
        Ok(Vec::new())
    }
}

#[tauri::command]
pub async fn set_audio_track(
    track_index: usize,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut player = state.player.lock();
    player.audio_track = track_index;
    let mut audio = state.audio.lock();
    audio.set_audio_track(track_index);
    Ok(())
}

#[tauri::command]
pub async fn get_visualization_data(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<f32>, String> {
    let audio = state.audio.lock();
    Ok(audio.get_visualization_data())
}

// ============================================================================
// Video Commands
// ============================================================================

#[tauri::command]
pub async fn set_video_filter(
    filter_name: String,
    value: f64,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    // Store filter settings in preferences
    log::debug!("Setting video filter: {} = {}", filter_name, value);
    Ok(())
}

#[tauri::command]
pub async fn get_video_filters() -> Result<Vec<VideoFilterInfo>, String> {
    Ok(vec![
        VideoFilterInfo {
            name: "brightness".to_string(),
            label: "Brightness".to_string(),
            min: -1.0,
            max: 1.0,
            default: 0.0,
            step: 0.01,
        },
        VideoFilterInfo {
            name: "contrast".to_string(),
            label: "Contrast".to_string(),
            min: 0.0,
            max: 3.0,
            default: 1.0,
            step: 0.01,
        },
        VideoFilterInfo {
            name: "saturation".to_string(),
            label: "Saturation".to_string(),
            min: 0.0,
            max: 3.0,
            default: 1.0,
            step: 0.01,
        },
        VideoFilterInfo {
            name: "hue".to_string(),
            label: "Hue".to_string(),
            min: -180.0,
            max: 180.0,
            default: 0.0,
            step: 1.0,
        },
        VideoFilterInfo {
            name: "gamma".to_string(),
            label: "Gamma".to_string(),
            min: 0.1,
            max: 10.0,
            default: 1.0,
            step: 0.1,
        },
        VideoFilterInfo {
            name: "sharpness".to_string(),
            label: "Sharpness".to_string(),
            min: -2.0,
            max: 5.0,
            default: 0.0,
            step: 0.1,
        },
    ])
}

#[tauri::command]
pub async fn take_screenshot(
    state: State<'_, Arc<AppState>>,
) -> Result<String, String> {
    let player = state.player.lock();
    let screenshot_data = player.take_screenshot().map_err(|e| e.to_string())?;

    // Save to screenshot directory
    let prefs = state.preferences.lock();
    let screenshot_dir = prefs
        .screenshot_dir
        .clone()
        .unwrap_or_else(|| {
            directories::UserDirs::new()
                .and_then(|dirs| dirs.picture_dir().map(|p| p.to_string_lossy().to_string()))
                .unwrap_or_else(|| "/tmp".to_string())
        });

    let filename = format!(
        "squicky_screenshot_{}.{}",
        chrono::Utc::now().format("%Y%m%d_%H%M%S"),
        prefs.screenshot_format
    );

    let save_path = std::path::Path::new(&screenshot_dir).join(&filename);
    std::fs::create_dir_all(&screenshot_dir).map_err(|e| e.to_string())?;
    std::fs::write(&save_path, &screenshot_data).map_err(|e| e.to_string())?;

    Ok(save_path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn toggle_pip(
    window: tauri::Window,
) -> Result<bool, String> {
    // Toggle picture-in-picture mode (mini window)
    let is_decorated = window.is_decorated().map_err(|e| e.to_string())?;
    if is_decorated {
        let _ = window.set_decorations(false);
        let _ = window.set_always_on_top(true);
        let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
            width: 400,
            height: 225,
        }));
        Ok(true)
    } else {
        let _ = window.set_decorations(true);
        let _ = window.set_always_on_top(false);
        let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
            width: 1280,
            height: 720,
        }));
        Ok(false)
    }
}

#[tauri::command]
pub async fn get_video_info(
    state: State<'_, Arc<AppState>>,
) -> Result<Option<MediaInfo>, String> {
    let player = state.player.lock();
    Ok(player.media_info.clone())
}

// ============================================================================
// Subtitle Commands
// ============================================================================

#[tauri::command]
pub async fn load_subtitle_file(
    path: String,
    state: State<'_, Arc<AppState>>,
) -> Result<usize, String> {
    let mut subtitles = state.subtitles.lock();
    subtitles.load_file(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_subtitle_tracks(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<SubtitleTrackSummary>, String> {
    let subtitles = state.subtitles.lock();
    Ok(subtitles.get_tracks())
}

#[tauri::command]
pub async fn set_subtitle_track(
    track_id: Option<usize>,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut subtitles = state.subtitles.lock();
    subtitles.set_active_track(track_id);
    Ok(())
}

#[tauri::command]
pub async fn set_subtitle_style(
    font_size: Option<f64>,
    color: Option<String>,
    bg_opacity: Option<f64>,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut prefs = state.preferences.lock();
    if let Some(size) = font_size {
        prefs.subtitle_font_size = size;
    }
    if let Some(c) = color {
        prefs.subtitle_color = c;
    }
    if let Some(opacity) = bg_opacity {
        prefs.subtitle_bg_opacity = opacity;
    }
    let _ = prefs.save();
    Ok(())
}

#[tauri::command]
pub async fn set_subtitle_offset(
    offset: f64,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut subtitles = state.subtitles.lock();
    subtitles.set_offset(offset);
    Ok(())
}

// ============================================================================
// Playlist Commands
// ============================================================================

#[tauri::command]
pub async fn get_playlist(
    state: State<'_, Arc<AppState>>,
) -> Result<PlaylistResponse, String> {
    let playlist = state.playlist.lock();
    Ok(PlaylistResponse {
        items: playlist.items.clone(),
        current_index: playlist.current_index,
        repeat_mode: playlist.repeat_mode,
        shuffle: playlist.shuffle,
    })
}

#[tauri::command]
pub async fn add_to_playlist(
    path: String,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut playlist = state.playlist.lock();
    playlist.add(path);
    Ok(())
}

#[tauri::command]
pub async fn remove_from_playlist(
    index: usize,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut playlist = state.playlist.lock();
    playlist.remove(index);
    Ok(())
}

#[tauri::command]
pub async fn reorder_playlist(
    from: usize,
    to: usize,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut playlist = state.playlist.lock();
    playlist.reorder(from, to);
    Ok(())
}

#[tauri::command]
pub async fn save_playlist(
    path: String,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let playlist = state.playlist.lock();

    // Save as M3U8 format
    let mut content = String::from("#EXTM3U\n");
    for item in &playlist.items {
        if let Some(duration) = item.duration {
            content.push_str(&format!("#EXTINF:{:.0},{}\n", duration, item.title));
        } else {
            content.push_str(&format!("#EXTINF:-1,{}\n", item.title));
        }
        content.push_str(&format!("{}\n", item.path));
    }

    std::fs::write(&path, content).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_playlist(
    path: String,
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<PlaylistItem>, String> {
    let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;

    let mut playlist = state.playlist.lock();
    playlist.clear();

    // Parse M3U8 format
    let mut title = String::new();
    let mut duration: Option<f64> = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line == "#EXTM3U" {
            continue;
        }
        if line.starts_with("#EXTINF:") {
            let info = &line["#EXTINF:".len()..];
            if let Some(comma_idx) = info.find(',') {
                let dur_str = &info[..comma_idx];
                duration = dur_str.parse::<f64>().ok().filter(|d| *d >= 0.0);
                title = info[comma_idx + 1..].to_string();
            }
        } else if !line.starts_with('#') {
            // This is a file path
            let item_title = if title.is_empty() {
                std::path::Path::new(line)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown")
                    .to_string()
            } else {
                title.clone()
            };

            playlist.items.push(PlaylistItem {
                path: line.to_string(),
                title: item_title,
                duration,
            });

            title.clear();
            duration = None;
        }
    }

    Ok(playlist.items.clone())
}

#[tauri::command]
pub async fn clear_playlist(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let mut playlist = state.playlist.lock();
    playlist.clear();
    Ok(())
}

#[tauri::command]
pub async fn set_repeat_mode(
    mode: String,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let repeat_mode = match mode.to_lowercase().as_str() {
        "off" | "none" => RepeatMode::Off,
        "one" | "single" => RepeatMode::One,
        "all" | "loop" => RepeatMode::All,
        _ => return Err(format!("Unknown repeat mode: {}", mode)),
    };

    let mut playlist = state.playlist.lock();
    playlist.repeat_mode = repeat_mode;
    Ok(())
}

#[tauri::command]
pub async fn toggle_shuffle(state: State<'_, Arc<AppState>>) -> Result<bool, String> {
    let mut playlist = state.playlist.lock();
    playlist.shuffle = !playlist.shuffle;
    Ok(playlist.shuffle)
}

// ============================================================================
// Library Commands
// ============================================================================

#[tauri::command]
pub async fn scan_folders(
    state: State<'_, Arc<AppState>>,
) -> Result<usize, String> {
    let folders = {
        let lib = state.library.lock();
        lib.folders.clone()
    };

    let items = library::scan_directories(state.inner(), &folders);
    Ok(items.len())
}

#[tauri::command]
pub async fn get_library(
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<crate::state::LibraryItem>, String> {
    let lib = state.library.lock();
    Ok(lib.items.clone())
}

#[tauri::command]
pub async fn search_library(
    query: String,
    state: State<'_, Arc<AppState>>,
) -> Result<Vec<crate::state::LibraryItem>, String> {
    let lib = state.library.lock();
    let results = library::search_library(&lib, &query);
    Ok(results.into_iter().cloned().collect())
}

#[tauri::command]
pub async fn add_library_folder(
    folder: String,
    state: State<'_, Arc<AppState>>,
) -> Result<bool, String> {
    let added = library::add_folder(state.inner(), &folder);
    Ok(added)
}

#[tauri::command]
pub async fn remove_library_folder(
    folder: String,
    state: State<'_, Arc<AppState>>,
) -> Result<bool, String> {
    let removed = library::remove_folder(state.inner(), &folder);
    Ok(removed)
}

// ============================================================================
// Streaming Commands
// ============================================================================

#[tauri::command]
pub async fn open_url(
    url: String,
    state: State<'_, Arc<AppState>>,
) -> Result<StreamInfo, String> {
    let mut streaming = state.streaming.lock();
    streaming.open_url(&url).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_stream_info(
    state: State<'_, Arc<AppState>>,
) -> Result<Option<StreamInfo>, String> {
    let streaming = state.streaming.lock();
    Ok(streaming.get_stream_info().cloned())
}

// ============================================================================
// Window Commands
// ============================================================================

#[tauri::command]
pub async fn toggle_mini_player(
    window: tauri::Window,
    state: State<'_, Arc<AppState>>,
) -> Result<bool, String> {
    let mut prefs = state.preferences.lock();
    prefs.mini_player = !prefs.mini_player;

    if prefs.mini_player {
        let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
            width: 400,
            height: 120,
        }));
        let _ = window.set_always_on_top(true);
        let _ = window.set_decorations(false);
    } else {
        let width = prefs.window_width.unwrap_or(1280);
        let height = prefs.window_height.unwrap_or(720);
        let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
            width,
            height,
        }));
        let _ = window.set_always_on_top(prefs.always_on_top);
        let _ = window.set_decorations(true);
    }

    let is_mini = prefs.mini_player;
    let _ = prefs.save();
    Ok(is_mini)
}

#[tauri::command]
pub async fn set_always_on_top(
    enabled: bool,
    window: tauri::Window,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let _ = window.set_always_on_top(enabled);
    let mut prefs = state.preferences.lock();
    prefs.always_on_top = enabled;
    let _ = prefs.save();
    Ok(())
}

#[tauri::command]
pub async fn set_theme(
    theme: u8,
    dark_mode: bool,
    state: State<'_, Arc<AppState>>,
) -> Result<(), String> {
    let mut prefs = state.preferences.lock();
    prefs.theme = theme;
    prefs.dark_mode = dark_mode;
    let _ = prefs.save();
    Ok(())
}

// ============================================================================
// App Commands
// ============================================================================

#[tauri::command]
pub async fn get_app_state(
    state: State<'_, Arc<AppState>>,
) -> Result<AppStateResponse, String> {
    let player = state.player.lock();
    let prefs = state.preferences.lock();
    let audio = state.audio.lock();

    Ok(AppStateResponse {
        playback_state: player.get_state(),
        current_file: player.current_file.as_ref().map(|p| p.to_string_lossy().to_string()),
        position: player.get_position(),
        duration: player.get_duration(),
        volume: player.get_volume(),
        speed: player.speed,
        muted: player.muted,
        theme: prefs.theme,
        dark_mode: prefs.dark_mode,
        eq_preset: format!("{:?}", audio.preset),
        always_on_top: prefs.always_on_top,
        mini_player: prefs.mini_player,
    })
}

#[tauri::command]
pub async fn save_preferences(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let prefs = state.preferences.lock();
    prefs.save().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_shortcuts() -> Result<Vec<ShortcutCategory>, String> {
    Ok(shortcuts::get_shortcuts_by_category())
}

// ============================================================================
// Response Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrackResponse {
    pub index: usize,
    pub codec: String,
    pub channels: u16,
    pub sample_rate: u32,
    pub bitrate: u64,
    pub language: Option<String>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoFilterInfo {
    pub name: String,
    pub label: String,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub step: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistResponse {
    pub items: Vec<PlaylistItem>,
    pub current_index: Option<usize>,
    pub repeat_mode: RepeatMode,
    pub shuffle: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStateResponse {
    pub playback_state: PlaybackState,
    pub current_file: Option<String>,
    pub position: f64,
    pub duration: f64,
    pub volume: f64,
    pub speed: f64,
    pub muted: bool,
    pub theme: u8,
    pub dark_mode: bool,
    pub eq_preset: String,
    pub always_on_top: bool,
    pub mini_player: bool,
}
