use serde::{Deserialize, Serialize};

/// Hardware acceleration backend
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum HwAccelBackend {
    /// No hardware acceleration (software decoding)
    None,
    /// Windows: DXVA2
    DXVA2,
    /// Windows: D3D11VA (preferred on Windows 10+)
    D3D11VA,
    /// Linux: VAAPI
    VAAPI,
    /// macOS: VideoToolbox
    VideoToolbox,
    /// NVIDIA CUDA/NVDEC (cross-platform)
    CUDA,
    /// Vulkan Video (cross-platform, newer GPUs)
    Vulkan,
}

/// Hardware acceleration configuration for a specific codec
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HwDecoderConfig {
    pub backend: HwAccelBackend,
    pub codec_name: String,
    pub device_name: String,
    pub is_available: bool,
}

/// Manages hardware acceleration detection and selection
pub struct HwAccelManager {
    /// Available hardware backends on this system
    pub available_backends: Vec<HwAccelBackend>,
    /// Preferred backend (user configurable)
    pub preferred_backend: HwAccelBackend,
    /// Whether hardware acceleration is enabled
    pub enabled: bool,
    /// Detected hardware decoders
    pub available_decoders: Vec<HwDecoderConfig>,
}

impl HwAccelManager {
    /// Create a new HwAccelManager and detect available hardware
    pub fn new() -> Self {
        let mut manager = Self {
            available_backends: Vec::new(),
            preferred_backend: HwAccelBackend::None,
            enabled: true,
            available_decoders: Vec::new(),
        };

        manager.detect_hardware();
        manager
    }

    /// Detect available hardware acceleration on the current system
    fn detect_hardware(&mut self) {
        self.available_backends.clear();
        self.available_decoders.clear();

        #[cfg(target_os = "windows")]
        self.detect_windows_hardware();

        #[cfg(target_os = "linux")]
        self.detect_linux_hardware();

        #[cfg(target_os = "macos")]
        self.detect_macos_hardware();

        // Detect CUDA/NVDEC (available on all platforms with NVIDIA GPU)
        self.detect_cuda();

        // Set preferred backend
        self.preferred_backend = self.get_default_backend();

        log::info!(
            "Hardware acceleration detected: {:?} backends available",
            self.available_backends.len()
        );
    }

    /// Detect Windows hardware acceleration (DXVA2, D3D11VA)
    #[cfg(target_os = "windows")]
    fn detect_windows_hardware(&mut self) {
        // Check for D3D11VA (preferred on Windows 10+)
        // D3D11VA is available on Windows 8+ with DirectX 11 capable GPU
        let d3d11_available = self.check_ffmpeg_hwaccel("d3d11va");
        if d3d11_available {
            self.available_backends.push(HwAccelBackend::D3D11VA);
            self.register_hw_decoders(HwAccelBackend::D3D11VA, "d3d11va");
        }

        // Check for DXVA2 (fallback, available on Windows Vista+)
        let dxva2_available = self.check_ffmpeg_hwaccel("dxva2");
        if dxva2_available {
            self.available_backends.push(HwAccelBackend::DXVA2);
            self.register_hw_decoders(HwAccelBackend::DXVA2, "dxva2");
        }
    }

    /// Detect Linux hardware acceleration (VAAPI)
    #[cfg(target_os = "linux")]
    fn detect_linux_hardware(&mut self) {
        // Check for VAAPI (Intel, AMD, some NVIDIA)
        // VAAPI requires /dev/dri/renderD128 or similar
        let vaapi_available = self.check_vaapi_device();
        if vaapi_available {
            self.available_backends.push(HwAccelBackend::VAAPI);
            self.register_hw_decoders(HwAccelBackend::VAAPI, "vaapi");
        }
    }

    /// Detect macOS hardware acceleration (VideoToolbox)
    #[cfg(target_os = "macos")]
    fn detect_macos_hardware(&mut self) {
        // VideoToolbox is always available on macOS 10.8+
        self.available_backends.push(HwAccelBackend::VideoToolbox);
        self.register_hw_decoders(HwAccelBackend::VideoToolbox, "videotoolbox");
    }

    /// Detect NVIDIA CUDA/NVDEC support
    fn detect_cuda(&mut self) {
        let cuda_available = self.check_ffmpeg_hwaccel("cuda");
        if cuda_available {
            self.available_backends.push(HwAccelBackend::CUDA);
            self.register_hw_decoders(HwAccelBackend::CUDA, "cuda");
        }
    }

    /// Check if a specific FFmpeg hardware accelerator is available
    fn check_ffmpeg_hwaccel(&self, name: &str) -> bool {
        // Use FFmpeg's hw_device_ctx to check availability
        // This iterates over available HW configs in FFmpeg
        unsafe {
            let mut hw_type = ffmpeg_next::ffi::av_hwdevice_iterate_types(
                ffmpeg_next::ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_NONE,
            );
            while hw_type != ffmpeg_next::ffi::AVHWDeviceType::AV_HWDEVICE_TYPE_NONE {
                let type_name = ffmpeg_next::ffi::av_hwdevice_get_type_name(hw_type);
                if !type_name.is_null() {
                    let type_str = std::ffi::CStr::from_ptr(type_name).to_str().unwrap_or("");
                    if type_str == name {
                        return true;
                    }
                }
                hw_type = ffmpeg_next::ffi::av_hwdevice_iterate_types(hw_type);
            }
        }
        false
    }

    /// Check if VAAPI device is available on Linux
    #[cfg(target_os = "linux")]
    fn check_vaapi_device(&self) -> bool {
        use std::path::Path;
        // Check for DRI render nodes
        let render_nodes = [
            "/dev/dri/renderD128",
            "/dev/dri/renderD129",
            "/dev/dri/card0",
        ];
        render_nodes.iter().any(|node| Path::new(node).exists())
    }

    /// Register available hardware decoders for a backend
    fn register_hw_decoders(&mut self, backend: HwAccelBackend, device_name: &str) {
        // Common codecs that support hardware decoding
        let hw_codecs = ["h264", "hevc", "vp9", "av1", "mpeg2video", "vc1"];

        for codec_name in &hw_codecs {
            self.available_decoders.push(HwDecoderConfig {
                backend,
                codec_name: codec_name.to_string(),
                device_name: device_name.to_string(),
                is_available: true,
            });
        }
    }

    /// Get the best decoder configuration for a given codec
    pub fn get_best_decoder(
        &self,
        codec_id: ffmpeg_next::ffi::AVCodecID,
    ) -> Option<&HwDecoderConfig> {
        if !self.enabled {
            return None;
        }

        let codec_name = unsafe {
            let name_ptr = ffmpeg_next::ffi::avcodec_get_name(codec_id);
            if name_ptr.is_null() {
                return None;
            }
            std::ffi::CStr::from_ptr(name_ptr)
                .to_str()
                .unwrap_or("")
                .to_string()
        };

        // First try the preferred backend
        if let Some(decoder) = self.available_decoders.iter().find(|d| {
            d.backend == self.preferred_backend
                && d.codec_name == codec_name
                && d.is_available
        }) {
            return Some(decoder);
        }

        // Fall back to any available decoder
        self.available_decoders
            .iter()
            .find(|d| d.codec_name == codec_name && d.is_available)
    }

    /// Get the default/best backend for this platform
    fn get_default_backend(&self) -> HwAccelBackend {
        #[cfg(target_os = "windows")]
        {
            if self.available_backends.contains(&HwAccelBackend::D3D11VA) {
                return HwAccelBackend::D3D11VA;
            }
            if self.available_backends.contains(&HwAccelBackend::DXVA2) {
                return HwAccelBackend::DXVA2;
            }
        }

        #[cfg(target_os = "linux")]
        {
            if self.available_backends.contains(&HwAccelBackend::VAAPI) {
                return HwAccelBackend::VAAPI;
            }
        }

        #[cfg(target_os = "macos")]
        {
            if self.available_backends.contains(&HwAccelBackend::VideoToolbox) {
                return HwAccelBackend::VideoToolbox;
            }
        }

        if self.available_backends.contains(&HwAccelBackend::CUDA) {
            return HwAccelBackend::CUDA;
        }

        HwAccelBackend::None
    }

    /// Set the preferred hardware acceleration backend
    pub fn set_preferred_backend(&mut self, backend: HwAccelBackend) {
        if self.available_backends.contains(&backend) || backend == HwAccelBackend::None {
            self.preferred_backend = backend;
        }
    }

    /// Enable or disable hardware acceleration
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Get information about available hardware acceleration
    pub fn get_info(&self) -> HwAccelInfo {
        HwAccelInfo {
            enabled: self.enabled,
            preferred_backend: self.preferred_backend,
            available_backends: self.available_backends.clone(),
            decoder_count: self.available_decoders.len(),
        }
    }
}

impl Default for HwAccelManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary information about hardware acceleration status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HwAccelInfo {
    pub enabled: bool,
    pub preferred_backend: HwAccelBackend,
    pub available_backends: Vec<HwAccelBackend>,
    pub decoder_count: usize,
}
