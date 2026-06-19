#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod commands;
mod library;
mod media;
mod shortcuts;
mod state;

use state::AppState;
use std::sync::Arc;
use tauri::{
    CustomMenuItem, Manager, SystemTray, SystemTrayEvent, SystemTrayMenu, SystemTrayMenuItem,
    WindowEvent,
};

fn main() {
    env_logger::init();

    let app_state = Arc::new(AppState::new());

    let tray_menu = create_system_tray_menu();
    let system_tray = SystemTray::new().with_menu(tray_menu);

    tauri::Builder::default()
        .manage(app_state.clone())
        .system_tray(system_tray)
        .on_system_tray_event(handle_system_tray_event)
        .on_window_event(handle_window_event)
        .setup(|app| {
            let window = app.get_window("main").expect("Failed to get main window");

            // Restore last window position and size
            let state = app_state.clone();
            let prefs = state.preferences.lock();
            if let (Some(x), Some(y)) = (prefs.window_x, prefs.window_y) {
                let _ = window.set_position(tauri::Position::Physical(
                    tauri::PhysicalPosition { x, y },
                ));
            }
            if let (Some(w), Some(h)) = (prefs.window_width, prefs.window_height) {
                let _ = window.set_size(tauri::Size::Physical(tauri::PhysicalSize {
                    width: w,
                    height: h,
                }));
            }
            drop(prefs);

            // Register global shortcuts
            let app_handle = app.handle();
            shortcuts::register_shortcuts(&app_handle);

            // Handle file drop
            let state_clone = app_state.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::FileDrop(tauri::FileDropEvent::Dropped(paths)) = event {
                    let mut player = state_clone.player.lock();
                    for path in paths {
                        if let Some(path_str) = path.to_str() {
                            let _ = player.open_file(path_str);
                            break; // Open first file, add rest to playlist
                        }
                    }
                    // Add remaining files to playlist
                    if paths.len() > 1 {
                        let mut playlist = state_clone.playlist.lock();
                        for path in &paths[1..] {
                            if let Some(path_str) = path.to_str() {
                                playlist.add(path_str.to_string());
                            }
                        }
                    }
                }
            });

            log::info!("Squicky Player Desktop initialized successfully");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // File commands
            commands::open_file,
            commands::open_files,
            commands::open_folder,
            commands::get_recent_files,
            commands::clear_recent,
            // Playback commands
            commands::play,
            commands::pause,
            commands::stop,
            commands::seek,
            commands::set_speed,
            commands::next_frame,
            commands::prev_frame,
            commands::set_ab_loop,
            commands::clear_ab_loop,
            // Audio commands
            commands::set_volume,
            commands::get_volume,
            commands::set_equalizer_band,
            commands::set_equalizer_preset,
            commands::get_audio_tracks,
            commands::set_audio_track,
            commands::get_visualization_data,
            // Video commands
            commands::set_video_filter,
            commands::get_video_filters,
            commands::take_screenshot,
            commands::toggle_pip,
            commands::get_video_info,
            // Subtitle commands
            commands::load_subtitle_file,
            commands::get_subtitle_tracks,
            commands::set_subtitle_track,
            commands::set_subtitle_style,
            commands::set_subtitle_offset,
            // Playlist commands
            commands::get_playlist,
            commands::add_to_playlist,
            commands::remove_from_playlist,
            commands::reorder_playlist,
            commands::save_playlist,
            commands::load_playlist,
            commands::clear_playlist,
            commands::set_repeat_mode,
            commands::toggle_shuffle,
            // Library commands
            commands::scan_folders,
            commands::get_library,
            commands::search_library,
            commands::add_library_folder,
            commands::remove_library_folder,
            // Streaming commands
            commands::open_url,
            commands::get_stream_info,
            // Window commands
            commands::toggle_mini_player,
            commands::set_always_on_top,
            commands::set_theme,
            // App commands
            commands::get_app_state,
            commands::save_preferences,
            commands::get_shortcuts,
        ])
        .run(tauri::generate_context!())
        .expect("Error while running Squicky Player Desktop");
}

fn create_system_tray_menu() -> SystemTrayMenu {
    let play_pause = CustomMenuItem::new("play_pause".to_string(), "Play/Pause");
    let stop = CustomMenuItem::new("stop".to_string(), "Stop");
    let next = CustomMenuItem::new("next".to_string(), "Next");
    let previous = CustomMenuItem::new("previous".to_string(), "Previous");
    let open_file = CustomMenuItem::new("open_file".to_string(), "Open File...");
    let show_window = CustomMenuItem::new("show_window".to_string(), "Show Window");
    let quit = CustomMenuItem::new("quit".to_string(), "Quit");

    SystemTrayMenu::new()
        .add_item(play_pause)
        .add_item(stop)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(previous)
        .add_item(next)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(open_file)
        .add_item(show_window)
        .add_native_item(SystemTrayMenuItem::Separator)
        .add_item(quit)
}

fn handle_system_tray_event(app: &tauri::AppHandle, event: SystemTrayEvent) {
    match event {
        SystemTrayEvent::DoubleClick { .. } => {
            let window = app.get_window("main").expect("Failed to get main window");
            let _ = window.show();
            let _ = window.set_focus();
        }
        SystemTrayEvent::MenuItemClick { id, .. } => {
            let state = app.state::<Arc<AppState>>();
            match id.as_str() {
                "play_pause" => {
                    let mut player = state.player.lock();
                    player.toggle_play_pause();
                }
                "stop" => {
                    let mut player = state.player.lock();
                    player.stop();
                }
                "next" => {
                    let playlist = state.playlist.lock();
                    if let Some(next_file) = playlist.get_next() {
                        drop(playlist);
                        let mut player = state.player.lock();
                        let _ = player.open_file(&next_file);
                    }
                }
                "previous" => {
                    let playlist = state.playlist.lock();
                    if let Some(prev_file) = playlist.get_previous() {
                        drop(playlist);
                        let mut player = state.player.lock();
                        let _ = player.open_file(&prev_file);
                    }
                }
                "open_file" => {
                    let window = app.get_window("main").expect("Failed to get main window");
                    let _ = window.emit("tray-open-file", ());
                }
                "show_window" => {
                    let window = app.get_window("main").expect("Failed to get main window");
                    let _ = window.show();
                    let _ = window.set_focus();
                }
                "quit" => {
                    // Save state before quitting
                    let prefs = state.preferences.lock();
                    let _ = prefs.save();
                    drop(prefs);
                    std::process::exit(0);
                }
                _ => {}
            }
        }
        _ => {}
    }
}

fn handle_window_event(event: tauri::GlobalWindowEvent) {
    match event.event() {
        WindowEvent::CloseRequested { api, .. } => {
            // Minimize to tray instead of closing
            let window = event.window();
            let _ = window.hide();
            api.prevent_close();
        }
        WindowEvent::Moved(position) => {
            let window = event.window();
            if let Ok(state) = window.try_state::<Arc<AppState>>() {
                let mut prefs = state.preferences.lock();
                prefs.window_x = Some(position.x);
                prefs.window_y = Some(position.y);
            }
        }
        WindowEvent::Resized(size) => {
            let window = event.window();
            if let Ok(state) = window.try_state::<Arc<AppState>>() {
                let mut prefs = state.preferences.lock();
                prefs.window_width = Some(size.width);
                prefs.window_height = Some(size.height);
            }
        }
        _ => {}
    }
}
