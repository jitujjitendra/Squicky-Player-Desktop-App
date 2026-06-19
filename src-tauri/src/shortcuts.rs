use serde::{Deserialize, Serialize};
use tauri::{AppHandle, GlobalShortcutManager, Manager};
use std::sync::Arc;
use crate::state::AppState;

/// A keyboard shortcut definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutDef {
    pub action: String,
    pub key: String,
    pub description: String,
    pub category: String,
}

/// Get the default keyboard shortcuts (VLC-style conventions)
pub fn get_default_shortcuts() -> Vec<ShortcutDef> {
    vec![
        // Playback
        ShortcutDef {
            action: "play_pause".to_string(),
            key: "Space".to_string(),
            description: "Play/Pause".to_string(),
            category: "Playback".to_string(),
        },
        ShortcutDef {
            action: "stop".to_string(),
            key: "S".to_string(),
            description: "Stop".to_string(),
            category: "Playback".to_string(),
        },
        ShortcutDef {
            action: "fullscreen".to_string(),
            key: "F".to_string(),
            description: "Toggle Fullscreen".to_string(),
            category: "Playback".to_string(),
        },
        ShortcutDef {
            action: "exit_fullscreen".to_string(),
            key: "Escape".to_string(),
            description: "Exit Fullscreen".to_string(),
            category: "Playback".to_string(),
        },
        // Volume
        ShortcutDef {
            action: "mute".to_string(),
            key: "M".to_string(),
            description: "Mute/Unmute".to_string(),
            category: "Volume".to_string(),
        },
        ShortcutDef {
            action: "volume_up".to_string(),
            key: "Up".to_string(),
            description: "Volume Up (+5%)".to_string(),
            category: "Volume".to_string(),
        },
        ShortcutDef {
            action: "volume_down".to_string(),
            key: "Down".to_string(),
            description: "Volume Down (-5%)".to_string(),
            category: "Volume".to_string(),
        },
        ShortcutDef {
            action: "volume_up_fine".to_string(),
            key: "CmdOrCtrl+Up".to_string(),
            description: "Volume Up (+1%)".to_string(),
            category: "Volume".to_string(),
        },
        ShortcutDef {
            action: "volume_down_fine".to_string(),
            key: "CmdOrCtrl+Down".to_string(),
            description: "Volume Down (-1%)".to_string(),
            category: "Volume".to_string(),
        },
        // Seeking
        ShortcutDef {
            action: "seek_forward".to_string(),
            key: "Right".to_string(),
            description: "Seek Forward (+5s)".to_string(),
            category: "Seeking".to_string(),
        },
        ShortcutDef {
            action: "seek_backward".to_string(),
            key: "Left".to_string(),
            description: "Seek Backward (-5s)".to_string(),
            category: "Seeking".to_string(),
        },
        ShortcutDef {
            action: "seek_forward_long".to_string(),
            key: "CmdOrCtrl+Right".to_string(),
            description: "Seek Forward (+1min)".to_string(),
            category: "Seeking".to_string(),
        },
        ShortcutDef {
            action: "seek_backward_long".to_string(),
            key: "CmdOrCtrl+Left".to_string(),
            description: "Seek Backward (-1min)".to_string(),
            category: "Seeking".to_string(),
        },
        ShortcutDef {
            action: "seek_forward_short".to_string(),
            key: "Shift+Right".to_string(),
            description: "Seek Forward (+3s)".to_string(),
            category: "Seeking".to_string(),
        },
        ShortcutDef {
            action: "seek_backward_short".to_string(),
            key: "Shift+Left".to_string(),
            description: "Seek Backward (-3s)".to_string(),
            category: "Seeking".to_string(),
        },
        // Speed
        ShortcutDef {
            action: "speed_up".to_string(),
            key: "]".to_string(),
            description: "Speed Up (+0.1x)".to_string(),
            category: "Speed".to_string(),
        },
        ShortcutDef {
            action: "speed_down".to_string(),
            key: "[".to_string(),
            description: "Speed Down (-0.1x)".to_string(),
            category: "Speed".to_string(),
        },
        ShortcutDef {
            action: "speed_reset".to_string(),
            key: "=".to_string(),
            description: "Reset Speed to 1x".to_string(),
            category: "Speed".to_string(),
        },
        // Frame stepping
        ShortcutDef {
            action: "next_frame".to_string(),
            key: ".".to_string(),
            description: "Next Frame".to_string(),
            category: "Frame".to_string(),
        },
        ShortcutDef {
            action: "prev_frame".to_string(),
            key: ",".to_string(),
            description: "Previous Frame".to_string(),
            category: "Frame".to_string(),
        },
        // Playlist
        ShortcutDef {
            action: "next_track".to_string(),
            key: "N".to_string(),
            description: "Next in Playlist".to_string(),
            category: "Playlist".to_string(),
        },
        ShortcutDef {
            action: "prev_track".to_string(),
            key: "P".to_string(),
            description: "Previous in Playlist".to_string(),
            category: "Playlist".to_string(),
        },
        ShortcutDef {
            action: "toggle_loop".to_string(),
            key: "L".to_string(),
            description: "Toggle Loop Mode".to_string(),
            category: "Playlist".to_string(),
        },
        ShortcutDef {
            action: "toggle_shuffle".to_string(),
            key: "S".to_string(),
            description: "Toggle Shuffle".to_string(),
            category: "Playlist".to_string(),
        },
        // Subtitles
        ShortcutDef {
            action: "toggle_subtitles".to_string(),
            key: "T".to_string(),
            description: "Toggle Subtitles".to_string(),
            category: "Subtitles".to_string(),
        },
        ShortcutDef {
            action: "subtitle_delay_increase".to_string(),
            key: "Alt+Right".to_string(),
            description: "Subtitle Delay +100ms".to_string(),
            category: "Subtitles".to_string(),
        },
        ShortcutDef {
            action: "subtitle_delay_decrease".to_string(),
            key: "Alt+Left".to_string(),
            description: "Subtitle Delay -100ms".to_string(),
            category: "Subtitles".to_string(),
        },
        // Actions
        ShortcutDef {
            action: "screenshot".to_string(),
            key: "CmdOrCtrl+S".to_string(),
            description: "Take Screenshot".to_string(),
            category: "Actions".to_string(),
        },
        ShortcutDef {
            action: "open_file".to_string(),
            key: "CmdOrCtrl+O".to_string(),
            description: "Open File".to_string(),
            category: "Actions".to_string(),
        },
        ShortcutDef {
            action: "open_folder".to_string(),
            key: "CmdOrCtrl+D".to_string(),
            description: "Open Folder".to_string(),
            category: "Actions".to_string(),
        },
        ShortcutDef {
            action: "media_info".to_string(),
            key: "I".to_string(),
            description: "Show Media Info".to_string(),
            category: "Actions".to_string(),
        },
        ShortcutDef {
            action: "equalizer".to_string(),
            key: "CmdOrCtrl+E".to_string(),
            description: "Open Equalizer".to_string(),
            category: "Actions".to_string(),
        },
        ShortcutDef {
            action: "filters".to_string(),
            key: "CmdOrCtrl+F".to_string(),
            description: "Open Video Filters".to_string(),
            category: "Actions".to_string(),
        },
        // Window
        ShortcutDef {
            action: "mini_player".to_string(),
            key: "CmdOrCtrl+M".to_string(),
            description: "Mini Player Mode".to_string(),
            category: "Window".to_string(),
        },
        ShortcutDef {
            action: "always_on_top".to_string(),
            key: "CmdOrCtrl+T".to_string(),
            description: "Always on Top".to_string(),
            category: "Window".to_string(),
        },
        // Themes
        ShortcutDef {
            action: "theme_1".to_string(),
            key: "1".to_string(),
            description: "Theme: Original".to_string(),
            category: "Themes".to_string(),
        },
        ShortcutDef {
            action: "theme_2".to_string(),
            key: "2".to_string(),
            description: "Theme: Minimal".to_string(),
            category: "Themes".to_string(),
        },
        ShortcutDef {
            action: "theme_3".to_string(),
            key: "3".to_string(),
            description: "Theme: Modern".to_string(),
            category: "Themes".to_string(),
        },
        ShortcutDef {
            action: "theme_4".to_string(),
            key: "4".to_string(),
            description: "Theme: Professional".to_string(),
            category: "Themes".to_string(),
        },
        ShortcutDef {
            action: "toggle_dark_mode".to_string(),
            key: "CmdOrCtrl+Shift+D".to_string(),
            description: "Toggle Dark/Light Mode".to_string(),
            category: "Themes".to_string(),
        },
        // A-B Loop
        ShortcutDef {
            action: "set_ab_point_a".to_string(),
            key: "A".to_string(),
            description: "Set A-B Loop Point A".to_string(),
            category: "A-B Loop".to_string(),
        },
        ShortcutDef {
            action: "set_ab_point_b".to_string(),
            key: "B".to_string(),
            description: "Set A-B Loop Point B".to_string(),
            category: "A-B Loop".to_string(),
        },
        ShortcutDef {
            action: "clear_ab_loop".to_string(),
            key: "CmdOrCtrl+Shift+L".to_string(),
            description: "Clear A-B Loop".to_string(),
            category: "A-B Loop".to_string(),
        },
        // App
        ShortcutDef {
            action: "quit".to_string(),
            key: "CmdOrCtrl+Q".to_string(),
            description: "Quit Application".to_string(),
            category: "App".to_string(),
        },
    ]
}

/// Register global keyboard shortcuts with the Tauri app
pub fn register_shortcuts(app: &AppHandle) {
    let shortcuts = get_default_shortcuts();
    let state = app.state::<Arc<AppState>>();

    // Only register global shortcuts that should work even when app is not focused
    // Most shortcuts are handled by the frontend via key events
    let global_shortcuts = [
        ("media_play_pause", "MediaPlayPause"),
        ("media_stop", "MediaStop"),
        ("media_next", "MediaTrackNext"),
        ("media_prev", "MediaTrackPrevious"),
    ];

    let mut shortcut_manager = app.global_shortcut_manager();

    for (action, accelerator) in &global_shortcuts {
        let state_clone = state.inner().clone();
        let action_name = action.to_string();

        match shortcut_manager.register(accelerator, move || {
            handle_shortcut_action(&action_name, &state_clone);
        }) {
            Ok(_) => {
                log::debug!("Registered global shortcut: {} -> {}", action, accelerator);
            }
            Err(e) => {
                log::warn!(
                    "Failed to register global shortcut {} ({}): {}",
                    action,
                    accelerator,
                    e
                );
            }
        }
    }

    log::info!(
        "Registered {} keyboard shortcuts ({} global)",
        shortcuts.len(),
        global_shortcuts.len()
    );
}

/// Handle a shortcut action
fn handle_shortcut_action(action: &str, state: &Arc<AppState>) {
    match action {
        "media_play_pause" | "play_pause" => {
            let mut player = state.player.lock();
            player.toggle_play_pause();
        }
        "media_stop" | "stop" => {
            let mut player = state.player.lock();
            player.stop();
        }
        "media_next" | "next_track" => {
            let playlist = state.playlist.lock();
            if let Some(next_file) = playlist.get_next() {
                drop(playlist);
                let mut player = state.player.lock();
                let _ = player.open_file(&next_file);
            }
        }
        "media_prev" | "prev_track" => {
            let playlist = state.playlist.lock();
            if let Some(prev_file) = playlist.get_previous() {
                drop(playlist);
                let mut player = state.player.lock();
                let _ = player.open_file(&prev_file);
            }
        }
        "mute" => {
            let mut player = state.player.lock();
            player.toggle_mute();
        }
        "volume_up" => {
            let mut player = state.player.lock();
            let vol = player.volume + 0.05;
            player.set_volume(vol);
        }
        "volume_down" => {
            let mut player = state.player.lock();
            let vol = player.volume - 0.05;
            player.set_volume(vol);
        }
        "volume_up_fine" => {
            let mut player = state.player.lock();
            let vol = player.volume + 0.01;
            player.set_volume(vol);
        }
        "volume_down_fine" => {
            let mut player = state.player.lock();
            let vol = player.volume - 0.01;
            player.set_volume(vol);
        }
        "seek_forward" => {
            let mut player = state.player.lock();
            let pos = player.position + 5.0;
            let _ = player.seek(pos);
        }
        "seek_backward" => {
            let mut player = state.player.lock();
            let pos = player.position - 5.0;
            let _ = player.seek(pos);
        }
        "seek_forward_long" => {
            let mut player = state.player.lock();
            let pos = player.position + 60.0;
            let _ = player.seek(pos);
        }
        "seek_backward_long" => {
            let mut player = state.player.lock();
            let pos = player.position - 60.0;
            let _ = player.seek(pos);
        }
        "seek_forward_short" => {
            let mut player = state.player.lock();
            let pos = player.position + 3.0;
            let _ = player.seek(pos);
        }
        "seek_backward_short" => {
            let mut player = state.player.lock();
            let pos = player.position - 3.0;
            let _ = player.seek(pos);
        }
        "speed_up" => {
            let mut player = state.player.lock();
            let speed = player.speed + 0.1;
            let _ = player.set_speed(speed);
        }
        "speed_down" => {
            let mut player = state.player.lock();
            let speed = player.speed - 0.1;
            let _ = player.set_speed(speed);
        }
        "speed_reset" => {
            let mut player = state.player.lock();
            let _ = player.set_speed(1.0);
        }
        "next_frame" => {
            let mut player = state.player.lock();
            let _ = player.next_frame();
        }
        "prev_frame" => {
            let mut player = state.player.lock();
            let _ = player.prev_frame();
        }
        _ => {
            log::debug!("Unhandled shortcut action: {}", action);
        }
    }
}

/// Get all shortcuts grouped by category
pub fn get_shortcuts_by_category() -> Vec<ShortcutCategory> {
    let shortcuts = get_default_shortcuts();
    let mut categories: Vec<ShortcutCategory> = Vec::new();

    for shortcut in shortcuts {
        if let Some(cat) = categories.iter_mut().find(|c| c.name == shortcut.category) {
            cat.shortcuts.push(shortcut);
        } else {
            categories.push(ShortcutCategory {
                name: shortcut.category.clone(),
                shortcuts: vec![shortcut],
            });
        }
    }

    categories
}

/// A category of shortcuts for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutCategory {
    pub name: String,
    pub shortcuts: Vec<ShortcutDef>,
}
