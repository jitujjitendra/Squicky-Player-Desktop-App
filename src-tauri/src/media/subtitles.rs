use serde::{Deserialize, Serialize};
use std::path::Path;

/// Supported subtitle formats
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SubtitleFormat {
    SRT,
    ASS,
    SSA,
    VTT,
    Unknown,
}

/// A single subtitle cue with timing and text
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleCue {
    pub index: usize,
    pub start_time: f64,
    pub end_time: f64,
    pub text: String,
    pub style: Option<SubtitleStyle>,
}

/// Subtitle styling information (primarily for ASS/SSA)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleStyle {
    pub font_name: Option<String>,
    pub font_size: Option<f64>,
    pub color: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub outline_color: Option<String>,
    pub outline_width: Option<f64>,
    pub shadow_color: Option<String>,
    pub alignment: Option<u8>,
    pub margin_left: Option<i32>,
    pub margin_right: Option<i32>,
    pub margin_vertical: Option<i32>,
}

/// A subtitle track (either from file or embedded in container)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrack {
    pub id: usize,
    pub name: String,
    pub language: Option<String>,
    pub format: SubtitleFormat,
    pub is_external: bool,
    pub file_path: Option<String>,
    pub cues: Vec<SubtitleCue>,
}

/// Subtitle manager handles loading, parsing, and retrieving subtitles
pub struct SubtitleManager {
    /// All loaded subtitle tracks
    pub tracks: Vec<SubtitleTrack>,
    /// Currently active track index
    pub active_track: Option<usize>,
    /// Timing offset in seconds (positive = delay, negative = advance)
    pub timing_offset: f64,
    /// User-configured subtitle style override
    pub style_override: Option<SubtitleStyle>,
}

impl SubtitleManager {
    pub fn new() -> Self {
        Self {
            tracks: Vec::new(),
            active_track: None,
            timing_offset: 0.0,
            style_override: None,
        }
    }

    /// Load a subtitle file from disk
    pub fn load_file(&mut self, path: &str) -> Result<usize, SubtitleError> {
        let file_path = Path::new(path);
        if !file_path.exists() {
            return Err(SubtitleError::FileNotFound(path.to_string()));
        }

        let content = std::fs::read_to_string(file_path)
            .map_err(|e| SubtitleError::ReadError(e.to_string()))?;

        let format = detect_subtitle_format(file_path);
        let cues = match format {
            SubtitleFormat::SRT => parse_srt(&content)?,
            SubtitleFormat::ASS | SubtitleFormat::SSA => parse_ass(&content)?,
            SubtitleFormat::VTT => parse_vtt(&content)?,
            SubtitleFormat::Unknown => {
                return Err(SubtitleError::UnsupportedFormat);
            }
        };

        let name = file_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown")
            .to_string();

        let track_id = self.tracks.len();
        self.tracks.push(SubtitleTrack {
            id: track_id,
            name,
            language: None,
            format,
            is_external: true,
            file_path: Some(path.to_string()),
            cues,
        });

        // Auto-activate if it's the first track
        if self.active_track.is_none() {
            self.active_track = Some(track_id);
        }

        Ok(track_id)
    }

    /// Get the subtitle cue at a specific timestamp
    pub fn get_cue_at_time(&self, time: f64) -> Option<&SubtitleCue> {
        let track_idx = self.active_track?;
        let track = self.tracks.get(track_idx)?;

        let adjusted_time = time + self.timing_offset;

        track.cues.iter().find(|cue| {
            adjusted_time >= cue.start_time && adjusted_time <= cue.end_time
        })
    }

    /// Get all cues visible at a specific timestamp (multiple cues can overlap)
    pub fn get_cues_at_time(&self, time: f64) -> Vec<&SubtitleCue> {
        let track_idx = match self.active_track {
            Some(idx) => idx,
            None => return Vec::new(),
        };
        let track = match self.tracks.get(track_idx) {
            Some(t) => t,
            None => return Vec::new(),
        };

        let adjusted_time = time + self.timing_offset;

        track
            .cues
            .iter()
            .filter(|cue| adjusted_time >= cue.start_time && adjusted_time <= cue.end_time)
            .collect()
    }

    /// Set the active subtitle track
    pub fn set_active_track(&mut self, track_id: Option<usize>) {
        if let Some(id) = track_id {
            if id < self.tracks.len() {
                self.active_track = Some(id);
            }
        } else {
            self.active_track = None;
        }
    }

    /// Set timing offset in seconds
    pub fn set_offset(&mut self, offset: f64) {
        self.timing_offset = offset;
    }

    /// Adjust timing offset by a delta
    pub fn adjust_offset(&mut self, delta: f64) {
        self.timing_offset += delta;
    }

    /// Set style override for subtitle display
    pub fn set_style_override(&mut self, style: SubtitleStyle) {
        self.style_override = Some(style);
    }

    /// Clear all loaded tracks
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.active_track = None;
    }

    /// Get list of available tracks
    pub fn get_tracks(&self) -> Vec<SubtitleTrackSummary> {
        self.tracks
            .iter()
            .map(|t| SubtitleTrackSummary {
                id: t.id,
                name: t.name.clone(),
                language: t.language.clone(),
                format: t.format,
                is_external: t.is_external,
                cue_count: t.cues.len(),
            })
            .collect()
    }
}

impl Default for SubtitleManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary info for a subtitle track (without full cue data)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleTrackSummary {
    pub id: usize,
    pub name: String,
    pub language: Option<String>,
    pub format: SubtitleFormat,
    pub is_external: bool,
    pub cue_count: usize,
}

/// Detect subtitle format from file extension
pub fn detect_subtitle_format(path: &Path) -> SubtitleFormat {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match extension.as_str() {
        "srt" => SubtitleFormat::SRT,
        "ass" => SubtitleFormat::ASS,
        "ssa" => SubtitleFormat::SSA,
        "vtt" => SubtitleFormat::VTT,
        _ => SubtitleFormat::Unknown,
    }
}

/// Parse SRT subtitle file
fn parse_srt(content: &str) -> Result<Vec<SubtitleCue>, SubtitleError> {
    let mut cues = Vec::new();
    let mut lines = content.lines().peekable();
    let mut index = 0;

    while lines.peek().is_some() {
        // Skip empty lines
        while let Some(line) = lines.peek() {
            if line.trim().is_empty() {
                lines.next();
            } else {
                break;
            }
        }

        // Read index number
        if let Some(line) = lines.next() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            // Try parsing as index, skip if not a number
            if line.parse::<usize>().is_err() {
                continue;
            }
        } else {
            break;
        }

        // Read timestamp line
        let (start_time, end_time) = if let Some(time_line) = lines.next() {
            parse_srt_timestamp_line(time_line)?
        } else {
            break;
        };

        // Read text lines until empty line
        let mut text_lines = Vec::new();
        while let Some(line) = lines.peek() {
            if line.trim().is_empty() {
                lines.next();
                break;
            }
            text_lines.push(lines.next().unwrap().to_string());
        }

        let text = text_lines.join("\n");
        // Strip HTML tags from SRT
        let text = strip_html_tags(&text);

        index += 1;
        cues.push(SubtitleCue {
            index,
            start_time,
            end_time,
            text,
            style: None,
        });
    }

    Ok(cues)
}

/// Parse ASS/SSA subtitle file
fn parse_ass(content: &str) -> Result<Vec<SubtitleCue>, SubtitleError> {
    let mut cues = Vec::new();
    let mut in_events = false;
    let mut format_fields: Vec<String> = Vec::new();
    let mut index = 0;

    for line in content.lines() {
        let line = line.trim();

        if line == "[Events]" {
            in_events = true;
            continue;
        }

        if line.starts_with('[') && line.ends_with(']') && in_events {
            break; // New section, done with events
        }

        if !in_events {
            continue;
        }

        if line.starts_with("Format:") {
            let fields_str = &line["Format:".len()..];
            format_fields = fields_str.split(',').map(|s| s.trim().to_string()).collect();
            continue;
        }

        if line.starts_with("Dialogue:") {
            let data_str = &line["Dialogue:".len()..];
            let parts: Vec<&str> = data_str.splitn(format_fields.len().max(1), ',').collect();

            let start_idx = format_fields.iter().position(|f| f == "Start").unwrap_or(1);
            let end_idx = format_fields.iter().position(|f| f == "End").unwrap_or(2);
            let text_idx = format_fields.iter().position(|f| f == "Text").unwrap_or(9);

            if parts.len() > text_idx.max(end_idx) {
                let start_time = parse_ass_timestamp(parts.get(start_idx).unwrap_or(&"0:00:00.00"));
                let end_time = parse_ass_timestamp(parts.get(end_idx).unwrap_or(&"0:00:00.00"));
                let text = parts[text_idx..].join(",");
                // Strip ASS formatting tags
                let text = strip_ass_tags(&text);

                index += 1;
                cues.push(SubtitleCue {
                    index,
                    start_time,
                    end_time,
                    text,
                    style: None,
                });
            }
        }
    }

    Ok(cues)
}

/// Parse VTT (WebVTT) subtitle file
fn parse_vtt(content: &str) -> Result<Vec<SubtitleCue>, SubtitleError> {
    let mut cues = Vec::new();
    let mut lines = content.lines().peekable();
    let mut index = 0;

    // Skip WEBVTT header
    while let Some(line) = lines.peek() {
        if line.trim().is_empty() {
            lines.next();
            break;
        }
        lines.next();
    }

    while lines.peek().is_some() {
        // Skip empty lines
        while let Some(line) = lines.peek() {
            if line.trim().is_empty() {
                lines.next();
            } else {
                break;
            }
        }

        // Check if next line is a cue identifier or timestamp
        let mut timestamp_line = None;
        if let Some(line) = lines.peek() {
            if line.contains("-->") {
                timestamp_line = Some(lines.next().unwrap().to_string());
            } else {
                // It's a cue identifier, skip it
                lines.next();
                if let Some(line) = lines.next() {
                    if line.contains("-->") {
                        timestamp_line = Some(line.to_string());
                    }
                }
            }
        }

        let (start_time, end_time) = if let Some(ref ts_line) = timestamp_line {
            parse_vtt_timestamp_line(ts_line)?
        } else {
            break;
        };

        // Read text lines until empty line
        let mut text_lines = Vec::new();
        while let Some(line) = lines.peek() {
            if line.trim().is_empty() {
                lines.next();
                break;
            }
            text_lines.push(lines.next().unwrap().to_string());
        }

        let text = text_lines.join("\n");
        let text = strip_html_tags(&text);

        index += 1;
        cues.push(SubtitleCue {
            index,
            start_time,
            end_time,
            text,
            style: None,
        });
    }

    Ok(cues)
}

/// Parse SRT timestamp line "HH:MM:SS,mmm --> HH:MM:SS,mmm"
fn parse_srt_timestamp_line(line: &str) -> Result<(f64, f64), SubtitleError> {
    let parts: Vec<&str> = line.split("-->").collect();
    if parts.len() != 2 {
        return Err(SubtitleError::ParseError(format!(
            "Invalid timestamp line: {}",
            line
        )));
    }

    let start = parse_srt_timestamp(parts[0].trim());
    let end = parse_srt_timestamp(parts[1].trim());

    Ok((start, end))
}

/// Parse SRT timestamp "HH:MM:SS,mmm" to seconds
fn parse_srt_timestamp(ts: &str) -> f64 {
    let ts = ts.replace(',', ".");
    parse_timestamp_common(&ts)
}

/// Parse ASS timestamp "H:MM:SS.cc" to seconds
fn parse_ass_timestamp(ts: &str) -> f64 {
    let ts = ts.trim();
    let parts: Vec<&str> = ts.split(':').collect();
    if parts.len() == 3 {
        let hours: f64 = parts[0].parse().unwrap_or(0.0);
        let minutes: f64 = parts[1].parse().unwrap_or(0.0);
        let seconds: f64 = parts[2].parse().unwrap_or(0.0);
        hours * 3600.0 + minutes * 60.0 + seconds
    } else {
        0.0
    }
}

/// Parse VTT timestamp line "HH:MM:SS.mmm --> HH:MM:SS.mmm"
fn parse_vtt_timestamp_line(line: &str) -> Result<(f64, f64), SubtitleError> {
    let parts: Vec<&str> = line.split("-->").collect();
    if parts.len() != 2 {
        return Err(SubtitleError::ParseError(format!(
            "Invalid VTT timestamp line: {}",
            line
        )));
    }

    // Remove any position/alignment settings after the end timestamp
    let end_part = parts[1].trim().split_whitespace().next().unwrap_or("");

    let start = parse_timestamp_common(parts[0].trim());
    let end = parse_timestamp_common(end_part);

    Ok((start, end))
}

/// Common timestamp parser for "HH:MM:SS.mmm" or "MM:SS.mmm" format
fn parse_timestamp_common(ts: &str) -> f64 {
    let parts: Vec<&str> = ts.split(':').collect();
    match parts.len() {
        3 => {
            let hours: f64 = parts[0].parse().unwrap_or(0.0);
            let minutes: f64 = parts[1].parse().unwrap_or(0.0);
            let seconds: f64 = parts[2].parse().unwrap_or(0.0);
            hours * 3600.0 + minutes * 60.0 + seconds
        }
        2 => {
            let minutes: f64 = parts[0].parse().unwrap_or(0.0);
            let seconds: f64 = parts[1].parse().unwrap_or(0.0);
            minutes * 60.0 + seconds
        }
        _ => 0.0,
    }
}

/// Strip HTML tags from text (for SRT/VTT)
fn strip_html_tags(text: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;

    for ch in text.chars() {
        if ch == '<' {
            in_tag = true;
        } else if ch == '>' {
            in_tag = false;
        } else if !in_tag {
            result.push(ch);
        }
    }

    result
}

/// Strip ASS/SSA formatting tags like {\b1}, {\i1}, {\an8}, etc.
fn strip_ass_tags(text: &str) -> String {
    let mut result = String::new();
    let mut chars = text.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '{' && chars.peek() == Some(&'\\') {
            // Skip until closing brace
            while let Some(c) = chars.next() {
                if c == '}' {
                    break;
                }
            }
        } else if ch == '\\' {
            // Handle \N (newline) and \n (soft newline)
            if let Some(&next) = chars.peek() {
                if next == 'N' || next == 'n' {
                    result.push('\n');
                    chars.next();
                } else {
                    result.push(ch);
                }
            }
        } else {
            result.push(ch);
        }
    }

    result
}

/// Subtitle-related errors
#[derive(Debug, thiserror::Error)]
pub enum SubtitleError {
    #[error("Subtitle file not found: {0}")]
    FileNotFound(String),

    #[error("Failed to read subtitle file: {0}")]
    ReadError(String),

    #[error("Unsupported subtitle format")]
    UnsupportedFormat,

    #[error("Parse error: {0}")]
    ParseError(String),
}

impl Serialize for SubtitleError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
