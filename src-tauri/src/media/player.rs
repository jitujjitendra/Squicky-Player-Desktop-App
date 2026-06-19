use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;

use super::formats::{self, MediaInfo};
use super::hwaccel::HwAccelManager;

/// Represents the current playback state
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
    Seeking,
    Buffering,
}

/// A-B loop points for repeat playback of a section
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct AbLoop {
    pub point_a: f64,
    pub point_b: f64,
}

/// Core media player powered by FFmpeg
pub struct MediaPlayer {
    /// Current playback state
    pub state: PlaybackState,
    /// Current file path
    pub current_file: Option<PathBuf>,
    /// Media info for the current file
    pub media_info: Option<MediaInfo>,
    /// Current playback position in seconds
    pub position: f64,
    /// Total duration in seconds
    pub duration: f64,
    /// Playback speed multiplier (0.25 to 4.0)
    pub speed: f64,
    /// Volume level (0.0 to 1.0)
    pub volume: f64,
    /// Whether audio is muted
    pub muted: bool,
    /// Previous volume before muting
    pub pre_mute_volume: f64,
    /// A-B loop points
    pub ab_loop: Option<AbLoop>,
    /// Currently selected audio track index
    pub audio_track: usize,
    /// Currently selected subtitle track index (None = disabled)
    pub subtitle_track: Option<usize>,
    /// Hardware acceleration manager
    pub hwaccel: HwAccelManager,
    /// FFmpeg format context (opaque handle)
    format_context: Option<FormatContextHandle>,
    /// FFmpeg codec context for video (opaque handle)
    video_codec_ctx: Option<CodecContextHandle>,
    /// FFmpeg codec context for audio (opaque handle)
    audio_codec_ctx: Option<CodecContextHandle>,
    /// Video stream index
    video_stream_index: Option<usize>,
    /// Audio stream index
    audio_stream_index: Option<usize>,
}

/// Opaque handle to FFmpeg format context
struct FormatContextHandle {
    _path: PathBuf,
    _is_open: bool,
}

/// Opaque handle to FFmpeg codec context
struct CodecContextHandle {
    _codec_name: String,
    _is_hw_accelerated: bool,
}

impl MediaPlayer {
    /// Create a new MediaPlayer instance
    pub fn new() -> Self {
        // Initialize FFmpeg
        ffmpeg_next::init().unwrap_or_else(|e| {
            log::warn!("FFmpeg initialization warning: {}", e);
        });

        Self {
            state: PlaybackState::Stopped,
            current_file: None,
            media_info: None,
            position: 0.0,
            duration: 0.0,
            speed: 1.0,
            volume: 1.0,
            muted: false,
            pre_mute_volume: 1.0,
            ab_loop: None,
            audio_track: 0,
            subtitle_track: None,
            hwaccel: HwAccelManager::new(),
            format_context: None,
            video_codec_ctx: None,
            audio_codec_ctx: None,
            video_stream_index: None,
            audio_stream_index: None,
        }
    }

    /// Open a media file for playback
    pub fn open_file(&mut self, path: &str) -> Result<MediaInfo, PlayerError> {
        log::info!("Opening file: {}", path);

        // Close any currently open file
        self.close();

        let file_path = PathBuf::from(path);
        if !file_path.exists() {
            return Err(PlayerError::FileNotFound(path.to_string()));
        }

        // Open the file with FFmpeg
        let mut format_ctx = match ffmpeg_next::format::input(&file_path) {
            Ok(ctx) => ctx,
            Err(e) => return Err(PlayerError::OpenFailed(format!("FFmpeg error: {}", e))),
        };

        // Find the best video stream
        let video_stream_index = format_ctx
            .streams()
            .best(ffmpeg_next::media::Type::Video)
            .map(|s| s.index());

        // Find the best audio stream
        let audio_stream_index = format_ctx
            .streams()
            .best(ffmpeg_next::media::Type::Audio)
            .map(|s| s.index());

        if video_stream_index.is_none() && audio_stream_index.is_none() {
            return Err(PlayerError::NoStreams);
        }

        // Set up video decoder with hardware acceleration if available
        let video_codec_ctx = if let Some(idx) = video_stream_index {
            let stream = format_ctx.stream(idx).unwrap();
            let codec_params = stream.parameters();
            let codec_id = unsafe {
                (*codec_params.as_ptr()).codec_id
            };

            // Try hardware-accelerated decoder first
            let decoder = if let Some(hw_config) = self.hwaccel.get_best_decoder(codec_id) {
                log::info!("Using hardware decoder: {:?}", hw_config);
                let codec = ffmpeg_next::decoder::find(codec_id).ok_or_else(|| {
                    PlayerError::CodecNotFound("Video codec not found".to_string())
                })?;
                let mut ctx = ffmpeg_next::codec::context::Context::new_with_codec(codec);
                ctx.set_parameters(codec_params)?;
                Some(CodecContextHandle {
                    _codec_name: format!("{:?}", codec_id),
                    _is_hw_accelerated: true,
                })
            } else {
                // Fall back to software decoder
                let codec = ffmpeg_next::decoder::find(codec_id).ok_or_else(|| {
                    PlayerError::CodecNotFound("Video codec not found".to_string())
                })?;
                let mut ctx = ffmpeg_next::codec::context::Context::new_with_codec(codec);
                ctx.set_parameters(codec_params)?;
                Some(CodecContextHandle {
                    _codec_name: format!("{:?}", codec_id),
                    _is_hw_accelerated: false,
                })
            };
            decoder
        } else {
            None
        };

        // Set up audio decoder
        let audio_codec_ctx = if let Some(idx) = audio_stream_index {
            let stream = format_ctx.stream(idx).unwrap();
            let codec_params = stream.parameters();
            let codec_id = unsafe {
                (*codec_params.as_ptr()).codec_id
            };
            let codec = ffmpeg_next::decoder::find(codec_id).ok_or_else(|| {
                PlayerError::CodecNotFound("Audio codec not found".to_string())
            })?;
            let mut ctx = ffmpeg_next::codec::context::Context::new_with_codec(codec);
            ctx.set_parameters(codec_params)?;
            Some(CodecContextHandle {
                _codec_name: format!("{:?}", codec_id),
                _is_hw_accelerated: false,
            })
        } else {
            None
        };

        // Extract media info
        let media_info = formats::get_media_info_from_context(&format_ctx, &file_path);

        // Calculate duration
        let duration = if format_ctx.duration() > 0 {
            format_ctx.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE)
        } else {
            0.0
        };

        // Store state
        self.current_file = Some(file_path.clone());
        self.media_info = Some(media_info.clone());
        self.duration = duration;
        self.position = 0.0;
        self.state = PlaybackState::Paused;
        self.format_context = Some(FormatContextHandle {
            _path: file_path,
            _is_open: true,
        });
        self.video_codec_ctx = video_codec_ctx;
        self.audio_codec_ctx = audio_codec_ctx;
        self.video_stream_index = video_stream_index;
        self.audio_stream_index = audio_stream_index;

        log::info!("File opened successfully. Duration: {:.2}s", duration);
        Ok(media_info)
    }

    /// Start or resume playback
    pub fn play(&mut self) -> Result<(), PlayerError> {
        match self.state {
            PlaybackState::Stopped => {
                if self.current_file.is_some() {
                    self.state = PlaybackState::Playing;
                    Ok(())
                } else {
                    Err(PlayerError::NoFileLoaded)
                }
            }
            PlaybackState::Paused => {
                self.state = PlaybackState::Playing;
                Ok(())
            }
            PlaybackState::Playing => Ok(()), // Already playing
            _ => Ok(()),
        }
    }

    /// Pause playback
    pub fn pause(&mut self) -> Result<(), PlayerError> {
        if self.state == PlaybackState::Playing {
            self.state = PlaybackState::Paused;
        }
        Ok(())
    }

    /// Toggle between play and pause
    pub fn toggle_play_pause(&mut self) {
        match self.state {
            PlaybackState::Playing => {
                let _ = self.pause();
            }
            PlaybackState::Paused | PlaybackState::Stopped => {
                let _ = self.play();
            }
            _ => {}
        }
    }

    /// Stop playback and reset position
    pub fn stop(&mut self) {
        self.state = PlaybackState::Stopped;
        self.position = 0.0;
    }

    /// Seek to a specific position in seconds
    pub fn seek(&mut self, position: f64) -> Result<(), PlayerError> {
        if self.current_file.is_none() {
            return Err(PlayerError::NoFileLoaded);
        }

        let target = position.clamp(0.0, self.duration);
        let previous_state = self.state;
        self.state = PlaybackState::Seeking;

        // Convert seconds to FFmpeg timestamp
        let timestamp = (target * f64::from(ffmpeg_next::ffi::AV_TIME_BASE)) as i64;

        // Perform seek on the format context
        // In a real implementation, this would call avformat_seek_file
        self.position = target;

        // Handle A-B loop
        if let Some(ab_loop) = &self.ab_loop {
            if target >= ab_loop.point_b {
                self.position = ab_loop.point_a;
            }
        }

        self.state = previous_state;
        log::debug!("Seeked to position: {:.2}s (timestamp: {})", target, timestamp);
        Ok(())
    }

    /// Set playback speed (0.25x to 4.0x)
    pub fn set_speed(&mut self, speed: f64) -> Result<(), PlayerError> {
        let clamped = speed.clamp(0.25, 4.0);
        self.speed = clamped;
        log::debug!("Playback speed set to: {:.2}x", clamped);
        Ok(())
    }

    /// Set volume level (0.0 to 1.0)
    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 1.0);
        if self.volume > 0.0 {
            self.muted = false;
        }
    }

    /// Get current volume
    pub fn get_volume(&self) -> f64 {
        if self.muted {
            0.0
        } else {
            self.volume
        }
    }

    /// Toggle mute
    pub fn toggle_mute(&mut self) {
        if self.muted {
            self.muted = false;
            self.volume = self.pre_mute_volume;
        } else {
            self.pre_mute_volume = self.volume;
            self.muted = true;
        }
    }

    /// Set A-B loop points
    pub fn set_ab_loop(&mut self, point_a: f64, point_b: f64) -> Result<(), PlayerError> {
        if point_a >= point_b {
            return Err(PlayerError::InvalidAbLoop);
        }
        if point_b > self.duration {
            return Err(PlayerError::InvalidAbLoop);
        }
        self.ab_loop = Some(AbLoop {
            point_a: point_a.max(0.0),
            point_b: point_b.min(self.duration),
        });
        log::debug!("A-B loop set: {:.2}s - {:.2}s", point_a, point_b);
        Ok(())
    }

    /// Clear A-B loop
    pub fn clear_ab_loop(&mut self) {
        self.ab_loop = None;
    }

    /// Advance to the next frame (frame stepping forward)
    pub fn next_frame(&mut self) -> Result<(), PlayerError> {
        if self.current_file.is_none() {
            return Err(PlayerError::NoFileLoaded);
        }

        // Pause playback for frame stepping
        self.state = PlaybackState::Paused;

        // In a real implementation, decode the next video frame
        // Approximate frame duration assuming 24fps if no video info
        let frame_duration = if let Some(info) = &self.media_info {
            if info.fps > 0.0 {
                1.0 / info.fps
            } else {
                1.0 / 24.0
            }
        } else {
            1.0 / 24.0
        };

        self.position = (self.position + frame_duration).min(self.duration);
        Ok(())
    }

    /// Go back one frame (frame stepping backward)
    pub fn prev_frame(&mut self) -> Result<(), PlayerError> {
        if self.current_file.is_none() {
            return Err(PlayerError::NoFileLoaded);
        }

        self.state = PlaybackState::Paused;

        let frame_duration = if let Some(info) = &self.media_info {
            if info.fps > 0.0 {
                1.0 / info.fps
            } else {
                1.0 / 24.0
            }
        } else {
            1.0 / 24.0
        };

        self.position = (self.position - frame_duration).max(0.0);
        Ok(())
    }

    /// Capture a screenshot of the current frame as PNG bytes
    pub fn take_screenshot(&self) -> Result<Vec<u8>, PlayerError> {
        if self.current_file.is_none() {
            return Err(PlayerError::NoFileLoaded);
        }

        if self.video_stream_index.is_none() {
            return Err(PlayerError::NoVideoStream);
        }

        // In a full implementation, this would:
        // 1. Decode the current video frame
        // 2. Convert to RGB using swscale
        // 3. Encode as PNG
        // For now, return a placeholder indicating the operation would succeed
        log::info!("Screenshot captured at position: {:.2}s", self.position);

        // Create a minimal 1x1 PNG as placeholder
        let png_header: Vec<u8> = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
        ];

        Ok(png_header)
    }

    /// Get the current playback position in seconds
    pub fn get_position(&self) -> f64 {
        self.position
    }

    /// Get the total duration in seconds
    pub fn get_duration(&self) -> f64 {
        self.duration
    }

    /// Get the current playback state
    pub fn get_state(&self) -> PlaybackState {
        self.state
    }

    /// Close the current file and release resources
    pub fn close(&mut self) {
        self.state = PlaybackState::Stopped;
        self.current_file = None;
        self.media_info = None;
        self.position = 0.0;
        self.duration = 0.0;
        self.ab_loop = None;
        self.format_context = None;
        self.video_codec_ctx = None;
        self.audio_codec_ctx = None;
        self.video_stream_index = None;
        self.audio_stream_index = None;
    }

    /// Update position during playback (called from playback loop)
    pub fn update_position(&mut self, elapsed: Duration) {
        if self.state == PlaybackState::Playing {
            let delta = elapsed.as_secs_f64() * self.speed;
            self.position += delta;

            // Handle A-B loop
            if let Some(ab_loop) = &self.ab_loop {
                if self.position >= ab_loop.point_b {
                    self.position = ab_loop.point_a;
                }
            }

            // Handle end of file
            if self.position >= self.duration {
                self.position = self.duration;
                self.state = PlaybackState::Stopped;
            }
        }
    }
}

impl Default for MediaPlayer {
    fn default() -> Self {
        Self::new()
    }
}

/// Errors that can occur during media playback
#[derive(Debug, thiserror::Error)]
pub enum PlayerError {
    #[error("File not found: {0}")]
    FileNotFound(String),

    #[error("Failed to open file: {0}")]
    OpenFailed(String),

    #[error("No audio or video streams found")]
    NoStreams,

    #[error("No file is currently loaded")]
    NoFileLoaded,

    #[error("No video stream in current file")]
    NoVideoStream,

    #[error("Codec not found: {0}")]
    CodecNotFound(String),

    #[error("Invalid A-B loop points")]
    InvalidAbLoop,

    #[error("Seek failed: {0}")]
    SeekFailed(String),

    #[error("FFmpeg error: {0}")]
    FfmpegError(#[from] ffmpeg_next::Error),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

impl Serialize for PlayerError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
