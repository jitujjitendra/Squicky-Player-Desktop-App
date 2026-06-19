use serde::{Deserialize, Serialize};

/// 10-band equalizer frequency bands (Hz)
pub const EQ_FREQUENCIES: [f64; 10] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

/// Equalizer band labels
pub const EQ_BAND_LABELS: [&str; 10] = [
    "31 Hz", "62 Hz", "125 Hz", "250 Hz", "500 Hz",
    "1 kHz", "2 kHz", "4 kHz", "8 kHz", "16 kHz",
];

/// A single equalizer band with frequency and gain
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct EqualizerBand {
    pub frequency: f64,
    pub gain: f64,       // dB, typically -12 to +12
    pub bandwidth: f64,  // Q factor
}

/// Equalizer presets
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum EqPreset {
    Flat,
    BassBoost,
    TrebleBoost,
    Rock,
    Pop,
    Jazz,
    Classical,
    Electronic,
    Vocal,
    Custom,
}

impl EqPreset {
    /// Get the gain values for each preset (10 bands)
    pub fn get_gains(&self) -> [f64; 10] {
        match self {
            EqPreset::Flat => [0.0; 10],
            EqPreset::BassBoost => [8.0, 6.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            EqPreset::TrebleBoost => [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 6.0, 8.0],
            EqPreset::Rock => [5.0, 4.0, 3.0, 1.0, -1.0, -1.0, 2.0, 3.0, 4.0, 5.0],
            EqPreset::Pop => [1.0, 2.0, 3.0, 4.0, 3.0, 0.0, -1.0, -1.0, 2.0, 3.0],
            EqPreset::Jazz => [3.0, 2.0, 1.0, 2.0, -2.0, -2.0, 0.0, 2.0, 3.0, 4.0],
            EqPreset::Classical => [4.0, 3.0, 2.0, 1.0, -1.0, -1.0, 0.0, 2.0, 3.0, 4.0],
            EqPreset::Electronic => [6.0, 5.0, 2.0, 0.0, -2.0, 2.0, 1.0, 3.0, 5.0, 6.0],
            EqPreset::Vocal => [-2.0, -1.0, 0.0, 3.0, 5.0, 5.0, 4.0, 2.0, 0.0, -1.0],
            EqPreset::Custom => [0.0; 10],
        }
    }

    /// Get all available presets
    pub fn all_presets() -> Vec<EqPreset> {
        vec![
            EqPreset::Flat,
            EqPreset::BassBoost,
            EqPreset::TrebleBoost,
            EqPreset::Rock,
            EqPreset::Pop,
            EqPreset::Jazz,
            EqPreset::Classical,
            EqPreset::Electronic,
            EqPreset::Vocal,
            EqPreset::Custom,
        ]
    }

    /// Get the display name for a preset
    pub fn display_name(&self) -> &'static str {
        match self {
            EqPreset::Flat => "Flat",
            EqPreset::BassBoost => "Bass Boost",
            EqPreset::TrebleBoost => "Treble Boost",
            EqPreset::Rock => "Rock",
            EqPreset::Pop => "Pop",
            EqPreset::Jazz => "Jazz",
            EqPreset::Classical => "Classical",
            EqPreset::Electronic => "Electronic",
            EqPreset::Vocal => "Vocal",
            EqPreset::Custom => "Custom",
        }
    }
}

/// Audio processor handles equalization, gain, and visualization
pub struct AudioProcessor {
    /// Current equalizer bands
    pub bands: [EqualizerBand; 10],
    /// Current preset
    pub preset: EqPreset,
    /// Audio boost/gain in dB
    pub gain: f64,
    /// Whether volume normalization is enabled
    pub normalization_enabled: bool,
    /// Target normalization level in dB
    pub normalization_target: f64,
    /// Currently selected audio track index
    pub selected_track: usize,
    /// FFT buffer for visualization (frequency domain data)
    fft_buffer: Vec<f32>,
    /// FFT size (number of samples per analysis window)
    fft_size: usize,
}

impl AudioProcessor {
    pub fn new() -> Self {
        let bands = Self::create_default_bands();

        Self {
            bands,
            preset: EqPreset::Flat,
            gain: 0.0,
            normalization_enabled: false,
            normalization_target: -14.0, // LUFS target
            selected_track: 0,
            fft_buffer: vec![0.0; 512],
            fft_size: 1024,
        }
    }

    /// Create default equalizer bands (all flat)
    fn create_default_bands() -> [EqualizerBand; 10] {
        let mut bands = [EqualizerBand {
            frequency: 0.0,
            gain: 0.0,
            bandwidth: 1.0,
        }; 10];

        for (i, band) in bands.iter_mut().enumerate() {
            band.frequency = EQ_FREQUENCIES[i];
            band.gain = 0.0;
            band.bandwidth = 1.0;
        }

        bands
    }

    /// Set a specific equalizer band gain
    pub fn set_band_gain(&mut self, band_index: usize, gain: f64) {
        if band_index < 10 {
            self.bands[band_index].gain = gain.clamp(-12.0, 12.0);
            self.preset = EqPreset::Custom;
            self.apply_equalizer();
        }
    }

    /// Apply an equalizer preset
    pub fn set_preset(&mut self, preset: EqPreset) {
        self.preset = preset;
        let gains = preset.get_gains();
        for (i, band) in self.bands.iter_mut().enumerate() {
            band.gain = gains[i];
        }
        self.apply_equalizer();
    }

    /// Get current equalizer band values
    pub fn get_bands(&self) -> Vec<EqualizerBandInfo> {
        self.bands
            .iter()
            .enumerate()
            .map(|(i, band)| EqualizerBandInfo {
                index: i,
                frequency: band.frequency,
                label: EQ_BAND_LABELS[i].to_string(),
                gain: band.gain,
            })
            .collect()
    }

    /// Set audio gain/boost in dB
    pub fn set_gain(&mut self, gain_db: f64) {
        self.gain = gain_db.clamp(-20.0, 20.0);
    }

    /// Enable or disable volume normalization
    pub fn set_normalization(&mut self, enabled: bool) {
        self.normalization_enabled = enabled;
    }

    /// Set the selected audio track
    pub fn set_audio_track(&mut self, track_index: usize) {
        self.selected_track = track_index;
    }

    /// Get FFT visualization data (frequency magnitudes)
    /// Returns normalized frequency data for UI visualization
    pub fn get_visualization_data(&self) -> Vec<f32> {
        // In a real implementation, this would return the latest FFT analysis
        // of the audio being played. For now, return the stored buffer.
        self.fft_buffer.clone()
    }

    /// Process audio samples through the equalizer
    /// In a real implementation, this uses biquad filters for each band
    pub fn process_audio_frame(&mut self, samples: &mut [f32]) {
        // Apply gain
        if self.gain != 0.0 {
            let gain_linear = 10.0_f64.powf(self.gain / 20.0) as f32;
            for sample in samples.iter_mut() {
                *sample *= gain_linear;
            }
        }

        // Apply equalization using cascaded biquad filters
        // Each band is a peaking EQ filter
        for band in &self.bands {
            if band.gain.abs() > 0.01 {
                apply_peaking_eq(samples, band.frequency, band.gain, band.bandwidth);
            }
        }

        // Apply normalization if enabled
        if self.normalization_enabled {
            self.apply_normalization(samples);
        }

        // Update FFT buffer for visualization
        self.update_fft(samples);
    }

    /// Apply the equalizer settings to FFmpeg's audio filter graph
    fn apply_equalizer(&self) {
        // In a real implementation, this would rebuild the FFmpeg audio filter graph
        // with the current equalizer settings using the "equalizer" filter
        log::debug!("Equalizer updated: preset={:?}", self.preset);
    }

    /// Apply volume normalization
    fn apply_normalization(&self, samples: &mut [f32]) {
        // Simple peak normalization
        let peak = samples.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
        if peak > 0.0 {
            let target_peak = 10.0_f32.powf(self.normalization_target as f32 / 20.0);
            let ratio = target_peak / peak;
            if ratio < 1.0 {
                // Only reduce, never amplify for safety
                for sample in samples.iter_mut() {
                    *sample *= ratio;
                }
            }
        }
    }

    /// Update FFT buffer with latest audio data
    fn update_fft(&mut self, samples: &[f32]) {
        // Simplified FFT approximation for visualization
        // In a real implementation, this would use a proper FFT library
        let chunk_size = samples.len().min(self.fft_size);
        let num_bins = self.fft_buffer.len();

        if chunk_size == 0 {
            return;
        }

        // Simple spectral estimation by averaging samples in frequency-proportional bands
        for (i, bin) in self.fft_buffer.iter_mut().enumerate() {
            let start = (i * chunk_size) / num_bins;
            let end = ((i + 1) * chunk_size) / num_bins;
            if start < end && end <= samples.len() {
                let sum: f32 = samples[start..end].iter().map(|s| s.abs()).sum();
                let avg = sum / (end - start) as f32;
                // Smooth transition
                *bin = *bin * 0.7 + avg * 0.3;
            }
        }
    }

    /// Reset equalizer to flat
    pub fn reset(&mut self) {
        self.set_preset(EqPreset::Flat);
        self.gain = 0.0;
    }
}

impl Default for AudioProcessor {
    fn default() -> Self {
        Self::new()
    }
}

/// Band info for serialization to frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EqualizerBandInfo {
    pub index: usize,
    pub frequency: f64,
    pub label: String,
    pub gain: f64,
}

/// Apply a peaking EQ filter to audio samples
/// This is a simplified implementation; real version uses proper biquad coefficients
fn apply_peaking_eq(samples: &mut [f32], frequency: f64, gain_db: f64, _bandwidth: f64) {
    if samples.is_empty() || gain_db.abs() < 0.01 {
        return;
    }

    let gain_linear = 10.0_f64.powf(gain_db / 20.0) as f32;

    // Simplified: apply gain weighted by frequency proximity
    // In production, this would be a proper biquad filter
    let sample_rate = 44100.0_f64;
    let normalized_freq = frequency / sample_rate;

    // Simple single-pole filter approximation
    let alpha = (2.0 * std::f64::consts::PI * normalized_freq) as f32;
    let alpha = alpha.min(0.99);

    let mut prev = 0.0f32;
    for sample in samples.iter_mut() {
        let filtered = prev + alpha * (*sample - prev);
        prev = filtered;
        // Mix filtered signal with gain
        *sample += filtered * (gain_linear - 1.0) * 0.1;
    }
}
