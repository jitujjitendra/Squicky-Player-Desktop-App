use serde::{Deserialize, Serialize};
use std::path::Path;

/// Supported video codecs
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum VideoCodec {
    H264,
    H265,
    VP8,
    VP9,
    AV1,
    MPEG2,
    MPEG4,
    Theora,
    WMV,
    Unknown,
}

/// Supported audio codecs
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum AudioCodec {
    AAC,
    MP3,
    FLAC,
    Opus,
    Vorbis,
    AC3,
    EAC3,
    DTS,
    DTSHD,
    TrueHD,
    WMA,
    ALAC,
    PCM,
    Unknown,
}

/// Container format types
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ContainerFormat {
    MP4,
    MKV,
    AVI,
    MOV,
    FLV,
    WebM,
    WMV,
    OGG,
    WAV,
    M4A,
    ThreeGP,
    FLAC,
    MP3,
    Unknown,
}

/// Audio track information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTrackInfo {
    pub index: usize,
    pub codec: AudioCodec,
    pub channels: u16,
    pub sample_rate: u32,
    pub bitrate: u64,
    pub language: Option<String>,
    pub title: Option<String>,
}

/// Video track information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoTrackInfo {
    pub index: usize,
    pub codec: VideoCodec,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub bitrate: u64,
    pub pixel_format: String,
}

/// Subtitle track information from container
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrackInfo {
    pub index: usize,
    pub codec: String,
    pub language: Option<String>,
    pub title: Option<String>,
    pub is_forced: bool,
}

/// Complete media information for a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaInfo {
    pub file_path: String,
    pub file_name: String,
    pub file_size: u64,
    pub container: ContainerFormat,
    pub duration: f64,
    pub bitrate: u64,
    pub video_tracks: Vec<VideoTrackInfo>,
    pub audio_tracks: Vec<AudioTrackInfo>,
    pub subtitle_tracks: Vec<SubtitleTrackInfo>,
    pub has_video: bool,
    pub has_audio: bool,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub video_codec: VideoCodec,
    pub audio_codec: AudioCodec,
}

impl MediaInfo {
    pub fn resolution_string(&self) -> String {
        if self.has_video {
            format!("{}x{}", self.width, self.height)
        } else {
            "Audio only".to_string()
        }
    }

    pub fn duration_string(&self) -> String {
        let total_seconds = self.duration as u64;
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;
        if hours > 0 {
            format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
        } else {
            format!("{:02}:{:02}", minutes, seconds)
        }
    }
}

/// Detect container format from file extension
pub fn detect_container_format(path: &Path) -> ContainerFormat {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "mp4" | "m4v" => ContainerFormat::MP4,
        "mkv" => ContainerFormat::MKV,
        "avi" => ContainerFormat::AVI,
        "mov" => ContainerFormat::MOV,
        "flv" => ContainerFormat::FLV,
        "webm" => ContainerFormat::WebM,
        "wmv" => ContainerFormat::WMV,
        "ogg" | "ogv" => ContainerFormat::OGG,
        "wav" => ContainerFormat::WAV,
        "m4a" => ContainerFormat::M4A,
        "3gp" | "3g2" => ContainerFormat::ThreeGP,
        "flac" => ContainerFormat::FLAC,
        "mp3" => ContainerFormat::MP3,
        _ => ContainerFormat::Unknown,
    }
}

/// Map FFmpeg codec ID to our VideoCodec enum
pub fn map_video_codec(codec_name: &str) -> VideoCodec {
    match codec_name.to_lowercase().as_str() {
        "h264" | "libx264" | "avc" => VideoCodec::H264,
        "hevc" | "h265" | "libx265" => VideoCodec::H265,
        "vp8" | "libvpx" => VideoCodec::VP8,
        "vp9" | "libvpx-vp9" => VideoCodec::VP9,
        "av1" | "libaom-av1" | "libsvtav1" => VideoCodec::AV1,
        "mpeg2video" | "mpeg2" => VideoCodec::MPEG2,
        "mpeg4" | "msmpeg4" | "msmpeg4v2" | "msmpeg4v3" => VideoCodec::MPEG4,
        "theora" => VideoCodec::Theora,
        "wmv1" | "wmv2" | "wmv3" | "vc1" => VideoCodec::WMV,
        _ => VideoCodec::Unknown,
    }
}

/// Map FFmpeg codec ID to our AudioCodec enum
pub fn map_audio_codec(codec_name: &str) -> AudioCodec {
    match codec_name.to_lowercase().as_str() {
        "aac" | "libfdk_aac" => AudioCodec::AAC,
        "mp3" | "libmp3lame" | "mp3float" => AudioCodec::MP3,
        "flac" => AudioCodec::FLAC,
        "opus" | "libopus" => AudioCodec::Opus,
        "vorbis" | "libvorbis" => AudioCodec::Vorbis,
        "ac3" | "ac-3" => AudioCodec::AC3,
        "eac3" | "e-ac-3" => AudioCodec::EAC3,
        "dts" | "dca" => AudioCodec::DTS,
        "dts-hd" | "dtshd" => AudioCodec::DTSHD,
        "truehd" | "mlp" => AudioCodec::TrueHD,
        "wmav1" | "wmav2" | "wma" => AudioCodec::WMA,
        "alac" => AudioCodec::ALAC,
        "pcm_s16le" | "pcm_s24le" | "pcm_s32le" | "pcm_f32le" | "pcm_f64le"
        | "pcm_s16be" | "pcm_s24be" | "pcm_s32be" => AudioCodec::PCM,
        _ => AudioCodec::Unknown,
    }
}

/// Check if a file extension is a supported media format
pub fn is_supported_media_file(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    matches!(
        extension.as_str(),
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "3gp" | "3g2"
            | "ogv" | "mp3" | "flac" | "wav" | "aac" | "ogg" | "opus" | "m4a" | "wma"
            | "alac" | "dts" | "ac3" | "mka" | "ape" | "aiff"
    )
}

/// Check if a file is a video file
pub fn is_video_file(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    matches!(
        extension.as_str(),
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "3gp" | "3g2" | "ogv"
    )
}

/// Check if a file is an audio file
pub fn is_audio_file(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    matches!(
        extension.as_str(),
        "mp3" | "flac" | "wav" | "aac" | "ogg" | "opus" | "m4a" | "wma"
            | "alac" | "dts" | "ac3" | "mka" | "ape" | "aiff"
    )
}

/// Extract media info from an FFmpeg format context
pub fn get_media_info_from_context(
    ctx: &ffmpeg_next::format::context::Input,
    path: &Path,
) -> MediaInfo {
    let file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Unknown")
        .to_string();
    let container = detect_container_format(path);

    let duration = if ctx.duration() > 0 {
        ctx.duration() as f64 / f64::from(ffmpeg_next::ffi::AV_TIME_BASE)
    } else {
        0.0
    };

    let mut video_tracks = Vec::new();
    let mut audio_tracks = Vec::new();
    let mut subtitle_tracks = Vec::new();
    let mut primary_width = 0u32;
    let mut primary_height = 0u32;
    let mut primary_fps = 0.0f64;
    let mut primary_video_codec = VideoCodec::Unknown;
    let mut primary_audio_codec = AudioCodec::Unknown;

    for stream in ctx.streams() {
        let params = stream.parameters();
        let codec_id = unsafe { (*params.as_ptr()).codec_id };
        let codec_name = ffmpeg_next::codec::Id::from(codec_id);

        match stream.parameters().medium() {
            ffmpeg_next::media::Type::Video => {
                let width = unsafe { (*params.as_ptr()).width as u32 };
                let height = unsafe { (*params.as_ptr()).height as u32 };
                let bitrate = unsafe { (*params.as_ptr()).bit_rate as u64 };
                let fps = stream.avg_frame_rate();
                let fps_val = if fps.1 > 0 {
                    fps.0 as f64 / fps.1 as f64
                } else {
                    0.0
                };

                let video_codec = map_video_codec(&format!("{:?}", codec_name));

                if video_tracks.is_empty() {
                    primary_width = width;
                    primary_height = height;
                    primary_fps = fps_val;
                    primary_video_codec = video_codec;
                }

                video_tracks.push(VideoTrackInfo {
                    index: stream.index(),
                    codec: video_codec,
                    width,
                    height,
                    fps: fps_val,
                    bitrate,
                    pixel_format: "yuv420p".to_string(),
                });
            }
            ffmpeg_next::media::Type::Audio => {
                let channels = unsafe { (*params.as_ptr()).channels as u16 };
                let sample_rate = unsafe { (*params.as_ptr()).sample_rate as u32 };
                let bitrate = unsafe { (*params.as_ptr()).bit_rate as u64 };

                let audio_codec = map_audio_codec(&format!("{:?}", codec_name));

                if audio_tracks.is_empty() {
                    primary_audio_codec = audio_codec;
                }

                let metadata = stream.metadata();
                let language = metadata.get("language").map(|s| s.to_string());
                let title = metadata.get("title").map(|s| s.to_string());

                audio_tracks.push(AudioTrackInfo {
                    index: stream.index(),
                    codec: audio_codec,
                    channels,
                    sample_rate,
                    bitrate,
                    language,
                    title,
                });
            }
            ffmpeg_next::media::Type::Subtitle => {
                let metadata = stream.metadata();
                let language = metadata.get("language").map(|s| s.to_string());
                let title = metadata.get("title").map(|s| s.to_string());

                subtitle_tracks.push(SubtitleTrackInfo {
                    index: stream.index(),
                    codec: format!("{:?}", codec_name),
                    language,
                    title,
                    is_forced: false,
                });
            }
            _ => {}
        }
    }

    let total_bitrate = if ctx.bit_rate() > 0 {
        ctx.bit_rate() as u64
    } else {
        (file_size * 8) / (duration.max(1.0) as u64)
    };

    MediaInfo {
        file_path: path.to_string_lossy().to_string(),
        file_name,
        file_size,
        container,
        duration,
        bitrate: total_bitrate,
        has_video: !video_tracks.is_empty(),
        has_audio: !audio_tracks.is_empty(),
        width: primary_width,
        height: primary_height,
        fps: primary_fps,
        video_codec: primary_video_codec,
        audio_codec: primary_audio_codec,
        video_tracks,
        audio_tracks,
        subtitle_tracks,
    }
}

/// Get a list of all supported file extensions
pub fn get_supported_extensions() -> Vec<&'static str> {
    vec![
        // Video
        "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "3gp", "3g2", "ogv",
        // Audio
        "mp3", "flac", "wav", "aac", "ogg", "opus", "m4a", "wma", "alac", "dts", "ac3",
        "mka", "ape", "aiff",
        // Subtitles
        "srt", "ass", "ssa", "vtt",
    ]
}
