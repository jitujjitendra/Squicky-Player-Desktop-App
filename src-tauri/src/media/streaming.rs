use serde::{Deserialize, Serialize};

/// Supported streaming protocols
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum StreamProtocol {
    HTTP,
    HTTPS,
    RTSP,
    HLS,
    DASH,
    Unknown,
}

/// Quality level for adaptive streaming
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamQuality {
    pub index: usize,
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub bitrate: u64,
    pub codec: String,
}

/// Stream buffering status
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BufferStatus {
    pub buffered_seconds: f64,
    pub buffer_target: f64,
    pub is_buffering: bool,
    pub download_speed: f64, // bytes per second
}

/// Information about an opened stream
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamInfo {
    pub url: String,
    pub protocol: StreamProtocol,
    pub title: Option<String>,
    pub duration: Option<f64>,
    pub is_live: bool,
    pub available_qualities: Vec<StreamQuality>,
    pub current_quality: usize,
    pub buffer_status: BufferStatus,
}

/// Manages network streaming (HTTP, RTSP, HLS, DASH)
pub struct StreamManager {
    /// Currently active stream info
    pub current_stream: Option<StreamInfo>,
    /// Buffer configuration
    pub buffer_size_seconds: f64,
    /// Auto quality selection
    pub auto_quality: bool,
    /// Preferred maximum quality (0 = highest available)
    pub max_quality_index: usize,
    /// Network timeout in seconds
    pub timeout: u64,
    /// User-Agent header
    pub user_agent: String,
}

impl StreamManager {
    pub fn new() -> Self {
        Self {
            current_stream: None,
            buffer_size_seconds: 30.0,
            auto_quality: true,
            max_quality_index: 0,
            timeout: 30,
            user_agent: "SquickyPlayer/1.0".to_string(),
        }
    }

    /// Open a URL for streaming playback
    pub fn open_url(&mut self, url: &str) -> Result<StreamInfo, StreamError> {
        log::info!("Opening stream URL: {}", url);

        let protocol = detect_protocol(url);

        match protocol {
            StreamProtocol::HLS => self.open_hls(url),
            StreamProtocol::DASH => self.open_dash(url),
            StreamProtocol::RTSP => self.open_rtsp(url),
            StreamProtocol::HTTP | StreamProtocol::HTTPS => self.open_http(url),
            StreamProtocol::Unknown => Err(StreamError::UnsupportedProtocol(url.to_string())),
        }
    }

    /// Open an HTTP/HTTPS direct media URL
    fn open_http(&mut self, url: &str) -> Result<StreamInfo, StreamError> {
        // Use FFmpeg to open the URL with HTTP protocol options
        let mut options = ffmpeg_next::Dictionary::new();
        options.set("user_agent", &self.user_agent);
        options.set("timeout", &format!("{}", self.timeout * 1000000)); // microseconds
        options.set("reconnect", "1");
        options.set("reconnect_streamed", "1");
        options.set("reconnect_delay_max", "5");

        let format_ctx = ffmpeg_next::format::input_with_dictionary(&url, options)
            .map_err(|e| StreamError::OpenFailed(format!("FFmpeg error: {}", e)))?;

        let duration = if format_ctx.duration() > 0 {
            Some(format_ctx.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE))
        } else {
            None
        };

        let protocol = if url.starts_with("https") {
            StreamProtocol::HTTPS
        } else {
            StreamProtocol::HTTP
        };

        let stream_info = StreamInfo {
            url: url.to_string(),
            protocol,
            title: format_ctx.metadata().get("title").map(|s| s.to_string()),
            duration,
            is_live: duration.is_none(),
            available_qualities: vec![StreamQuality {
                index: 0,
                label: "Default".to_string(),
                width: 0,
                height: 0,
                bitrate: 0,
                codec: String::new(),
            }],
            current_quality: 0,
            buffer_status: BufferStatus {
                buffered_seconds: 0.0,
                buffer_target: self.buffer_size_seconds,
                is_buffering: true,
                download_speed: 0.0,
            },
        };

        self.current_stream = Some(stream_info.clone());
        Ok(stream_info)
    }

    /// Open an HLS (HTTP Live Streaming) URL
    fn open_hls(&mut self, url: &str) -> Result<StreamInfo, StreamError> {
        log::info!("Opening HLS stream: {}", url);

        // FFmpeg handles HLS natively through its protocol handlers
        let mut options = ffmpeg_next::Dictionary::new();
        options.set("user_agent", &self.user_agent);
        options.set("timeout", &format!("{}", self.timeout * 1000000));
        // HLS-specific options
        options.set("live_start_index", "-3"); // Start 3 segments from end for live
        options.set("allowed_extensions", "ALL");

        let format_ctx = ffmpeg_next::format::input_with_dictionary(&url, options)
            .map_err(|e| StreamError::OpenFailed(format!("HLS error: {}", e)))?;

        let duration = if format_ctx.duration() > 0 {
            Some(format_ctx.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE))
        } else {
            None
        };

        // Parse available qualities from HLS manifest variants
        let qualities = self.parse_hls_qualities(url);

        let stream_info = StreamInfo {
            url: url.to_string(),
            protocol: StreamProtocol::HLS,
            title: format_ctx.metadata().get("title").map(|s| s.to_string()),
            duration,
            is_live: duration.is_none(),
            available_qualities: qualities,
            current_quality: 0,
            buffer_status: BufferStatus {
                buffered_seconds: 0.0,
                buffer_target: self.buffer_size_seconds,
                is_buffering: true,
                download_speed: 0.0,
            },
        };

        self.current_stream = Some(stream_info.clone());
        Ok(stream_info)
    }

    /// Open a DASH (Dynamic Adaptive Streaming over HTTP) URL
    fn open_dash(&mut self, url: &str) -> Result<StreamInfo, StreamError> {
        log::info!("Opening DASH stream: {}", url);

        let mut options = ffmpeg_next::Dictionary::new();
        options.set("user_agent", &self.user_agent);
        options.set("timeout", &format!("{}", self.timeout * 1000000));

        let format_ctx = ffmpeg_next::format::input_with_dictionary(&url, options)
            .map_err(|e| StreamError::OpenFailed(format!("DASH error: {}", e)))?;

        let duration = if format_ctx.duration() > 0 {
            Some(format_ctx.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE))
        } else {
            None
        };

        let qualities = self.parse_dash_qualities(url);

        let stream_info = StreamInfo {
            url: url.to_string(),
            protocol: StreamProtocol::DASH,
            title: format_ctx.metadata().get("title").map(|s| s.to_string()),
            duration,
            is_live: duration.is_none(),
            available_qualities: qualities,
            current_quality: 0,
            buffer_status: BufferStatus {
                buffered_seconds: 0.0,
                buffer_target: self.buffer_size_seconds,
                is_buffering: true,
                download_speed: 0.0,
            },
        };

        self.current_stream = Some(stream_info.clone());
        Ok(stream_info)
    }

    /// Open an RTSP stream
    fn open_rtsp(&mut self, url: &str) -> Result<StreamInfo, StreamError> {
        log::info!("Opening RTSP stream: {}", url);

        let mut options = ffmpeg_next::Dictionary::new();
        options.set("rtsp_transport", "tcp"); // Prefer TCP for reliability
        options.set("stimeout", &format!("{}", self.timeout * 1000000));
        options.set("user_agent", &self.user_agent);

        let format_ctx = ffmpeg_next::format::input_with_dictionary(&url, options)
            .map_err(|e| StreamError::OpenFailed(format!("RTSP error: {}", e)))?;

        let stream_info = StreamInfo {
            url: url.to_string(),
            protocol: StreamProtocol::RTSP,
            title: format_ctx.metadata().get("title").map(|s| s.to_string()),
            duration: None, // RTSP is typically live
            is_live: true,
            available_qualities: vec![StreamQuality {
                index: 0,
                label: "Live".to_string(),
                width: 0,
                height: 0,
                bitrate: 0,
                codec: String::new(),
            }],
            current_quality: 0,
            buffer_status: BufferStatus {
                buffered_seconds: 0.0,
                buffer_target: 5.0, // Lower buffer for live streams
                is_buffering: true,
                download_speed: 0.0,
            },
        };

        self.current_stream = Some(stream_info.clone());
        Ok(stream_info)
    }

    /// Parse HLS manifest for available quality levels
    fn parse_hls_qualities(&self, _url: &str) -> Vec<StreamQuality> {
        // In a full implementation, this would:
        // 1. Download the master playlist
        // 2. Parse #EXT-X-STREAM-INF tags for each variant
        // 3. Extract resolution, bandwidth, and codec info
        vec![
            StreamQuality {
                index: 0,
                label: "Auto".to_string(),
                width: 0,
                height: 0,
                bitrate: 0,
                codec: String::new(),
            },
            StreamQuality {
                index: 1,
                label: "1080p".to_string(),
                width: 1920,
                height: 1080,
                bitrate: 5000000,
                codec: "h264".to_string(),
            },
            StreamQuality {
                index: 2,
                label: "720p".to_string(),
                width: 1280,
                height: 720,
                bitrate: 3000000,
                codec: "h264".to_string(),
            },
            StreamQuality {
                index: 3,
                label: "480p".to_string(),
                width: 854,
                height: 480,
                bitrate: 1500000,
                codec: "h264".to_string(),
            },
            StreamQuality {
                index: 4,
                label: "360p".to_string(),
                width: 640,
                height: 360,
                bitrate: 800000,
                codec: "h264".to_string(),
            },
        ]
    }

    /// Parse DASH MPD manifest for available quality levels
    fn parse_dash_qualities(&self, _url: &str) -> Vec<StreamQuality> {
        // In a full implementation, this would:
        // 1. Download the MPD manifest
        // 2. Parse AdaptationSet and Representation elements
        // 3. Extract resolution, bandwidth, and codec info
        vec![
            StreamQuality {
                index: 0,
                label: "Auto".to_string(),
                width: 0,
                height: 0,
                bitrate: 0,
                codec: String::new(),
            },
            StreamQuality {
                index: 1,
                label: "1080p".to_string(),
                width: 1920,
                height: 1080,
                bitrate: 5000000,
                codec: "h264".to_string(),
            },
            StreamQuality {
                index: 2,
                label: "720p".to_string(),
                width: 1280,
                height: 720,
                bitrate: 3000000,
                codec: "h264".to_string(),
            },
        ]
    }

    /// Set the quality level for adaptive streaming
    pub fn set_quality(&mut self, quality_index: usize) -> Result<(), StreamError> {
        if let Some(ref mut stream) = self.current_stream {
            if quality_index < stream.available_qualities.len() {
                stream.current_quality = quality_index;
                self.auto_quality = quality_index == 0;
                Ok(())
            } else {
                Err(StreamError::InvalidQuality(quality_index))
            }
        } else {
            Err(StreamError::NoActiveStream)
        }
    }

    /// Get current buffer status
    pub fn get_buffer_status(&self) -> Option<BufferStatus> {
        self.current_stream.as_ref().map(|s| s.buffer_status)
    }

    /// Close the current stream
    pub fn close(&mut self) {
        self.current_stream = None;
    }

    /// Get info about the current stream
    pub fn get_stream_info(&self) -> Option<&StreamInfo> {
        self.current_stream.as_ref()
    }
}

impl Default for StreamManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Detect the streaming protocol from a URL
pub fn detect_protocol(url: &str) -> StreamProtocol {
    let url_lower = url.to_lowercase();

    if url_lower.starts_with("rtsp://") {
        StreamProtocol::RTSP
    } else if url_lower.ends_with(".m3u8")
        || url_lower.contains(".m3u8?")
        || url_lower.contains("/hls/")
    {
        StreamProtocol::HLS
    } else if url_lower.ends_with(".mpd")
        || url_lower.contains(".mpd?")
        || url_lower.contains("/dash/")
    {
        StreamProtocol::DASH
    } else if url_lower.starts_with("https://") {
        StreamProtocol::HTTPS
    } else if url_lower.starts_with("http://") {
        StreamProtocol::HTTP
    } else {
        StreamProtocol::Unknown
    }
}

/// Streaming-related errors
#[derive(Debug, thiserror::Error)]
pub enum StreamError {
    #[error("Unsupported protocol: {0}")]
    UnsupportedProtocol(String),

    #[error("Failed to open stream: {0}")]
    OpenFailed(String),

    #[error("No active stream")]
    NoActiveStream,

    #[error("Invalid quality index: {0}")]
    InvalidQuality(usize),

    #[error("Buffer underrun")]
    BufferUnderrun,

    #[error("Network error: {0}")]
    NetworkError(String),

    #[error("FFmpeg error: {0}")]
    FfmpegError(#[from] ffmpeg_next::Error),
}

impl Serialize for StreamError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
