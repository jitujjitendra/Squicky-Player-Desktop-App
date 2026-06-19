fn main() {
    // Tauri build script
    tauri_build::build();

    // FFmpeg library linking configuration
    configure_ffmpeg_linking();
}

fn configure_ffmpeg_linking() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    match target_os.as_str() {
        "windows" => configure_windows_ffmpeg(),
        "macos" => configure_macos_ffmpeg(),
        "linux" => configure_linux_ffmpeg(),
        _ => {
            println!("cargo:warning=Unsupported target OS for FFmpeg: {}", target_os);
        }
    }
}

fn configure_windows_ffmpeg() {
    // On Windows, FFmpeg is typically installed via vcpkg or manually placed
    // Check for FFMPEG_DIR environment variable first
    if let Ok(ffmpeg_dir) = std::env::var("FFMPEG_DIR") {
        println!("cargo:rustc-link-search=native={}/lib", ffmpeg_dir);
        println!("cargo:rustc-link-search=native={}/bin", ffmpeg_dir);
    } else {
        // Try vcpkg paths
        if let Ok(vcpkg_root) = std::env::var("VCPKG_ROOT") {
            let triplet = if cfg!(target_arch = "x86_64") {
                "x64-windows"
            } else {
                "x86-windows"
            };
            println!(
                "cargo:rustc-link-search=native={}/installed/{}/lib",
                vcpkg_root, triplet
            );
        }
    }

    // Link FFmpeg libraries
    println!("cargo:rustc-link-lib=dylib=avcodec");
    println!("cargo:rustc-link-lib=dylib=avformat");
    println!("cargo:rustc-link-lib=dylib=avutil");
    println!("cargo:rustc-link-lib=dylib=swscale");
    println!("cargo:rustc-link-lib=dylib=swresample");
    println!("cargo:rustc-link-lib=dylib=avfilter");

    // Windows-specific libraries for hardware acceleration (DXVA2/D3D11VA)
    println!("cargo:rustc-link-lib=dylib=d3d11");
    println!("cargo:rustc-link-lib=dylib=dxva2");
}

fn configure_macos_ffmpeg() {
    // On macOS, FFmpeg is typically installed via Homebrew
    if let Ok(ffmpeg_dir) = std::env::var("FFMPEG_DIR") {
        println!("cargo:rustc-link-search=native={}/lib", ffmpeg_dir);
    } else {
        // Check Homebrew paths
        let homebrew_paths = [
            "/opt/homebrew/lib",        // Apple Silicon
            "/usr/local/lib",           // Intel
            "/opt/homebrew/opt/ffmpeg/lib",
            "/usr/local/opt/ffmpeg/lib",
        ];

        for path in &homebrew_paths {
            if std::path::Path::new(path).exists() {
                println!("cargo:rustc-link-search=native={}", path);
            }
        }
    }

    // Link FFmpeg libraries
    println!("cargo:rustc-link-lib=dylib=avcodec");
    println!("cargo:rustc-link-lib=dylib=avformat");
    println!("cargo:rustc-link-lib=dylib=avutil");
    println!("cargo:rustc-link-lib=dylib=swscale");
    println!("cargo:rustc-link-lib=dylib=swresample");
    println!("cargo:rustc-link-lib=dylib=avfilter");

    // macOS frameworks for VideoToolbox hardware acceleration
    println!("cargo:rustc-link-lib=framework=VideoToolbox");
    println!("cargo:rustc-link-lib=framework=CoreMedia");
    println!("cargo:rustc-link-lib=framework=CoreVideo");
    println!("cargo:rustc-link-lib=framework=CoreFoundation");
    println!("cargo:rustc-link-lib=framework=Security");
}

fn configure_linux_ffmpeg() {
    // On Linux, FFmpeg is typically installed via package manager
    if let Ok(ffmpeg_dir) = std::env::var("FFMPEG_DIR") {
        println!("cargo:rustc-link-search=native={}/lib", ffmpeg_dir);
    } else {
        // Standard library paths
        let lib_paths = [
            "/usr/lib",
            "/usr/lib/x86_64-linux-gnu",
            "/usr/lib/aarch64-linux-gnu",
            "/usr/local/lib",
        ];

        for path in &lib_paths {
            if std::path::Path::new(path).exists() {
                println!("cargo:rustc-link-search=native={}", path);
            }
        }
    }

    // Link FFmpeg libraries
    println!("cargo:rustc-link-lib=dylib=avcodec");
    println!("cargo:rustc-link-lib=dylib=avformat");
    println!("cargo:rustc-link-lib=dylib=avutil");
    println!("cargo:rustc-link-lib=dylib=swscale");
    println!("cargo:rustc-link-lib=dylib=swresample");
    println!("cargo:rustc-link-lib=dylib=avfilter");

    // Linux VAAPI libraries for hardware acceleration
    println!("cargo:rustc-link-lib=dylib=va");
    println!("cargo:rustc-link-lib=dylib=va-drm");
    println!("cargo:rustc-link-lib=dylib=va-x11");
}
