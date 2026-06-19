use crate::media::{AudioProcessor, MediaPlayer, SubtitleManager, StreamManager};
use chrono::{DateTime, Utc};
use directories::ProjectDirs;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main application state, shared across all Tauri commands
pub struct AppState {
    /// Media player instance
    pub player: Mutex<MediaPlayer>,
    /// Audio processor (equalizer, visualization)
    pub audio: Mutex<AudioProcessor>,
    /// Subtitle manager
    pub subtitles: Mutex<SubtitleManager>,
    /// Stream manager
    pub streaming: Mutex<StreamManager>,
    /// User preferences
    pub preferences: Mutex<Preferences>,
    /// Media library
    pub library: Mutex<LibraryState>,
    /// Playlist state
    pub playlist: Mutex<PlaylistState>,
}

impl AppState {
    pub fn new() -> Self {
        let preferences = Preferences::load().unwrap_or_default();

        Self {
            player: Mutex::new(MediaPlayer::new()),
            audio: Mutex::new(AudioProcessor::new()),
            subtitles: Mutex::new(SubtitleManager::new()),
            streaming: Mutex::new(StreamManager::new()),
            preferences: Mutex::new(preferences),
            library: Mutex::new(LibraryState::new()),
            playlist: Mutex::new(PlaylistState::new()),
        }
    }

    /// Get the app data directory
    pub fn get_data_dir() -> Option<PathBuf> {
        ProjectDirs::from("com", "squicky", "player").map(|dirs| dirs.data_dir().to_path_buf())
    }

    /// Get the config directory
    pub fn get_config_dir() -> Option<PathBuf> {
        ProjectDirs::from("com", "squicky", "player").map(|dirs| dirs.config_dir().to_path_buf())
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// User preferences (persisted to disk)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    /// UI theme (1=Original, 2=Minimal, 3=Modern, 4=Professional)
    pub theme: u8,
    /// Dark mode enabled
    pub dark_mode: bool,
    /// Default volume (0.0 to 1.0)
    pub default_volume: f64,
    /// Playback speed
    pub default_speed: f64,
    /// Resume playback from last position
    pub resume_playback: bool,
    /// Hardware acceleration enabled
    pub hw_accel_enabled: bool,
    /// Subtitle font size
    pub subtitle_font_size: f64,
    /// Subtitle color (hex)
    pub subtitle_color: String,
    /// Subtitle background opacity (0.0 to 1.0)
    pub subtitle_bg_opacity: f64,
    /// Recently opened files
    pub recent_files: Vec<RecentFile>,
    /// Maximum number of recent files to keep
    pub max_recent_files: usize,
    /// Library scan folders
    pub library_folders: Vec<String>,
    /// Window position X
    pub window_x: Option<i32>,
    /// Window position Y
    pub window_y: Option<i32>,
    /// Window width
    pub window_width: Option<u32>,
    /// Window height
    pub window_height: Option<u32>,
    /// Always on top
    pub always_on_top: bool,
    /// Mini player mode
    pub mini_player: bool,
    /// Equalizer preset name
    pub eq_preset: String,
    /// Custom equalizer gains
    pub eq_custom_gains: [f64; 10],
    /// Audio gain/boost in dB
    pub audio_gain: f64,
    /// Volume normalization enabled
    pub normalization_enabled: bool,
    /// Keyboard shortcuts (action -> key combination)
    pub shortcuts: std::collections::HashMap<String, String>,
    /// Auto-load subtitles with same name as video
    pub auto_load_subtitles: bool,
    /// Screenshot save directory
    pub screenshot_dir: Option<String>,
    /// Screenshot format (png, jpg)
    pub screenshot_format: String,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: 4, // Professional theme
            dark_mode: true,
            default_volume: 1.0,
            default_speed: 1.0,
            resume_playback: true,
            hw_accel_enabled: true,
            subtitle_font_size: 24.0,
            subtitle_color: "#FFFFFF".to_string(),
            subtitle_bg_opacity: 0.5,
            recent_files: Vec::new(),
            max_recent_files: 50,
            library_folders: Vec::new(),
            window_x: None,
            window_y: None,
            window_width: None,
            window_height: None,
            always_on_top: false,
            mini_player: false,
            eq_preset: "Flat".to_string(),
            eq_custom_gains: [0.0; 10],
            audio_gain: 0.0,
            normalization_enabled: false,
            shortcuts: std::collections::HashMap::new(),
            auto_load_subtitles: true,
            screenshot_dir: None,
            screenshot_format: "png".to_string(),
        }
    }
}

impl Preferences {
    /// Load preferences from disk
    pub fn load() -> Option<Self> {
        let config_dir = AppState::get_config_dir()?;
        let prefs_path = config_dir.join("preferences.json");

        if prefs_path.exists() {
            let content = std::fs::read_to_string(&prefs_path).ok()?;
            serde_json::from_str(&content).ok()
        } else {
            None
        }
    }

    /// Save preferences to disk
    pub fn save(&self) -> Result<(), std::io::Error> {
        if let Some(config_dir) = AppState::get_config_dir() {
            std::fs::create_dir_all(&config_dir)?;
            let prefs_path = config_dir.join("preferences.json");
            let content = serde_json::to_string_pretty(self)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            std::fs::write(&prefs_path, content)?;
        }
        Ok(())
    }

    /// Add a file to the recent files list
    pub fn add_recent_file(&mut self, path: &str, title: &str, duration: f64) {
        // Remove if already exists
        self.recent_files.retain(|f| f.path != path);

        // Add to front
        self.recent_files.insert(
            0,
            RecentFile {
                path: path.to_string(),
                title: title.to_string(),
                duration,
                last_position: 0.0,
                last_played: Utc::now(),
            },
        );

        // Trim to max size
        if self.recent_files.len() > self.max_recent_files {
            self.recent_files.truncate(self.max_recent_files);
        }
    }

    /// Update the last position for a recent file
    pub fn update_recent_position(&mut self, path: &str, position: f64) {
        if let Some(file) = self.recent_files.iter_mut().find(|f| f.path == path) {
            file.last_position = position;
            file.last_played = Utc::now();
        }
    }

    /// Clear all recent files
    pub fn clear_recent_files(&mut self) {
        self.recent_files.clear();
    }
}

/// A recently opened file entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentFile {
    pub path: String,
    pub title: String,
    pub duration: f64,
    pub last_position: f64,
    pub last_played: DateTime<Utc>,
}

/// Playlist state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistState {
    /// List of file paths in the playlist
    pub items: Vec<PlaylistItem>,
    /// Current playing index
    pub current_index: Option<usize>,
    /// Repeat mode
    pub repeat_mode: RepeatMode,
    /// Shuffle enabled
    pub shuffle: bool,
    /// Shuffle order (indices into items)
    pub shuffle_order: Vec<usize>,
    /// Current position in shuffle order
    pub shuffle_position: usize,
}

/// A single playlist item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaylistItem {
    pub path: String,
    pub title: String,
    pub duration: Option<f64>,
}

/// Repeat mode for playlist
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum RepeatMode {
    Off,
    One,
    All,
}

impl PlaylistState {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            current_index: None,
            repeat_mode: RepeatMode::Off,
            shuffle: false,
            shuffle_order: Vec::new(),
            shuffle_position: 0,
        }
    }

    /// Add a file to the playlist
    pub fn add(&mut self, path: String) {
        let title = PathBuf::from(&path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string();

        self.items.push(PlaylistItem {
            path,
            title,
            duration: None,
        });

        self.regenerate_shuffle_order();
    }

    /// Remove an item from the playlist by index
    pub fn remove(&mut self, index: usize) {
        if index < self.items.len() {
            self.items.remove(index);

            // Adjust current index
            if let Some(ref mut current) = self.current_index {
                if index < *current {
                    *current -= 1;
                } else if index == *current {
                    if *current >= self.items.len() && !self.items.is_empty() {
                        *current = self.items.len() - 1;
                    } else if self.items.is_empty() {
                        self.current_index = None;
                    }
                }
            }

            self.regenerate_shuffle_order();
        }
    }

    /// Reorder an item from one position to another
    pub fn reorder(&mut self, from: usize, to: usize) {
        if from < self.items.len() && to < self.items.len() {
            let item = self.items.remove(from);
            self.items.insert(to, item);

            // Adjust current index
            if let Some(ref mut current) = self.current_index {
                if from == *current {
                    *current = to;
                } else if from < *current && to >= *current {
                    *current -= 1;
                } else if from > *current && to <= *current {
                    *current += 1;
                }
            }
        }
    }

    /// Get the next track in the playlist
    pub fn get_next(&self) -> Option<String> {
        if self.items.is_empty() {
            return None;
        }

        let current = self.current_index.unwrap_or(0);

        if self.shuffle {
            let next_pos = (self.shuffle_position + 1) % self.shuffle_order.len();
            let next_idx = self.shuffle_order.get(next_pos)?;
            self.items.get(*next_idx).map(|item| item.path.clone())
        } else {
            match self.repeat_mode {
                RepeatMode::One => self.items.get(current).map(|item| item.path.clone()),
                RepeatMode::All => {
                    let next = (current + 1) % self.items.len();
                    self.items.get(next).map(|item| item.path.clone())
                }
                RepeatMode::Off => {
                    let next = current + 1;
                    if next < self.items.len() {
                        self.items.get(next).map(|item| item.path.clone())
                    } else {
                        None
                    }
                }
            }
        }
    }

    /// Get the previous track in the playlist
    pub fn get_previous(&self) -> Option<String> {
        if self.items.is_empty() {
            return None;
        }

        let current = self.current_index.unwrap_or(0);

        if self.shuffle {
            let prev_pos = if self.shuffle_position > 0 {
                self.shuffle_position - 1
            } else {
                self.shuffle_order.len() - 1
            };
            let prev_idx = self.shuffle_order.get(prev_pos)?;
            self.items.get(*prev_idx).map(|item| item.path.clone())
        } else {
            match self.repeat_mode {
                RepeatMode::One => self.items.get(current).map(|item| item.path.clone()),
                RepeatMode::All => {
                    let prev = if current > 0 {
                        current - 1
                    } else {
                        self.items.len() - 1
                    };
                    self.items.get(prev).map(|item| item.path.clone())
                }
                RepeatMode::Off => {
                    if current > 0 {
                        self.items.get(current - 1).map(|item| item.path.clone())
                    } else {
                        None
                    }
                }
            }
        }
    }

    /// Clear the entire playlist
    pub fn clear(&mut self) {
        self.items.clear();
        self.current_index = None;
        self.shuffle_order.clear();
        self.shuffle_position = 0;
    }

    /// Regenerate shuffle order
    fn regenerate_shuffle_order(&mut self) {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};

        self.shuffle_order = (0..self.items.len()).collect();

        // Simple Fisher-Yates shuffle using a basic hash-based pseudo-random
        let mut hasher = DefaultHasher::new();
        self.items.len().hash(&mut hasher);
        let mut seed = hasher.finish();

        for i in (1..self.shuffle_order.len()).rev() {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let j = (seed as usize) % (i + 1);
            self.shuffle_order.swap(i, j);
        }
    }
}

impl Default for PlaylistState {
    fn default() -> Self {
        Self::new()
    }
}

/// Library state (in-memory representation of scanned media)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryState {
    /// All scanned media items
    pub items: Vec<LibraryItem>,
    /// Folders being watched
    pub folders: Vec<String>,
    /// Last scan timestamp
    pub last_scan: Option<DateTime<Utc>>,
    /// Whether a scan is currently in progress
    pub is_scanning: bool,
}

impl LibraryState {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            folders: Vec::new(),
            last_scan: None,
            is_scanning: false,
        }
    }

    /// Load library from disk
    pub fn load() -> Option<Self> {
        let data_dir = AppState::get_data_dir()?;
        let lib_path = data_dir.join("library.json");

        if lib_path.exists() {
            let content = std::fs::read_to_string(&lib_path).ok()?;
            serde_json::from_str(&content).ok()
        } else {
            None
        }
    }

    /// Save library to disk
    pub fn save(&self) -> Result<(), std::io::Error> {
        if let Some(data_dir) = AppState::get_data_dir() {
            std::fs::create_dir_all(&data_dir)?;
            let lib_path = data_dir.join("library.json");
            let content = serde_json::to_string_pretty(self)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            std::fs::write(&lib_path, content)?;
        }
        Ok(())
    }
}

/// A media item in the library
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryItem {
    pub id: String,
    pub path: String,
    pub title: String,
    pub duration: Option<f64>,
    pub file_size: u64,
    pub is_video: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub added_at: DateTime<Utc>,
    pub last_played: Option<DateTime<Utc>>,
    pub play_count: u32,
}
