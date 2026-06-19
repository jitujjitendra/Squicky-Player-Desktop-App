# Squicky Player Desktop

> A modern, high-performance desktop media player built to compete with VLC, PotPlayer, and MPC-HC. Powered by FFmpeg and Tauri for native performance with a beautiful, customizable interface.

<!-- Badges placeholder -->
<!-- ![Build Status](https://img.shields.io/github/actions/workflow/status/user/squicky-player-desktop/build.yml) -->
<!-- ![License](https://img.shields.io/github/license/user/squicky-player-desktop) -->
<!-- ![Release](https://img.shields.io/github/v/release/user/squicky-player-desktop) -->
<!-- ![Downloads](https://img.shields.io/github/downloads/user/squicky-player-desktop/total) -->

---

## Feature Highlights

### Media Playback
- Hardware-accelerated video decoding (VAAPI, NVDEC, DXVA2, VideoToolbox)
- Gapless audio playback with crossfade support
- Frame-by-frame navigation and precise seeking
- Playback speed control (0.25x to 4.0x)
- A-B loop for repeating segments
- Resume playback from last position

### Format Support
- 50+ video/audio/subtitle formats supported via FFmpeg
- Adaptive streaming (HLS, DASH) with quality selection
- Network stream playback (HTTP, HTTPS, RTSP, RTMP)
- DVD/Blu-ray ISO playback support

### Subtitles
- SRT, ASS/SSA, VTT, SUB/IDX support
- Real-time subtitle styling (font, size, color, outline, shadow)
- Subtitle delay adjustment with millisecond precision
- Multiple subtitle track selection
- Auto-detection of subtitle files in media directory

### Audio
- Multi-track audio selection
- 10-band equalizer with presets (Rock, Pop, Jazz, Classical, Bass Boost, etc.)
- Audio normalization
- Audio delay synchronization
- External audio track loading

### Playlist Management
- Drag-and-drop playlist reordering
- Smart shuffle and repeat modes (none, one, all)
- Playlist import/export (M3U, PLS)
- Directory scanning for media files
- Playlist search and filtering

### Video Filters & Effects
- Brightness, contrast, saturation, hue adjustment
- Sharpening and blur filters
- Deinterlacing modes
- Color temperature control
- Custom filter chain

### Themes & Customization
- 4 built-in themes: Original, Minimal, Modern, Professional
- Dark and Light mode for each theme (8 total appearances)
- Customizable accent colors
- Adjustable UI opacity and scaling

### Library Management
- Media library with automatic scanning
- Metadata extraction (title, artist, album, duration, resolution)
- Watch history and "Continue Watching" feature
- Favorites and custom collections
- Sort and filter by any metadata field

### Chapter Support
- Chapter navigation for supported formats
- Visual chapter markers on seek bar
- Chapter list panel with thumbnails
- Auto-chapter detection for long videos

### Screenshot & Recording
- Video screenshot capture (PNG/JPG)
- Screenshot with subtitles overlay option
- Configurable screenshot save directory

### Keyboard Shortcuts
- 40+ customizable keyboard shortcuts
- Global hotkeys for background control
- Shortcut profiles

### Mini Player
- Compact always-on-top mode
- Picture-in-Picture style floating window
- Essential controls in minimal footprint

### Audio Visualizer
- Waveform and spectrum visualizations
- Customizable colors and styles
- Visualizer mode for audio-only playback

### Streaming & Network
- HLS/DASH adaptive streaming
- Stream quality selection (Auto, 1080p, 720p, etc.)
- Network buffering configuration
- Stream URL history

---

## Supported Formats

### Video Codecs

| Codec | Description | HW Accel |
|-------|-------------|----------|
| H.264/AVC | Most common video codec | Yes |
| H.265/HEVC | High efficiency, 4K/8K | Yes |
| VP8 | WebM video codec | Yes |
| VP9 | YouTube default codec | Yes |
| AV1 | Next-gen open codec | Partial |
| MPEG-4 | Legacy standard | Yes |
| MPEG-2 | DVD video | Yes |
| WMV | Windows Media Video | No |
| Theora | Open source codec | No |
| MJPEG | Motion JPEG | No |
| ProRes | Apple professional | No |
| DNxHD | Avid professional | No |

### Audio Codecs

| Codec | Description |
|-------|-------------|
| AAC | Advanced Audio Coding |
| MP3 | MPEG Layer 3 |
| FLAC | Free Lossless Audio |
| Opus | Modern lossy codec |
| Vorbis | Open lossy codec |
| AC3/E-AC3 | Dolby Digital |
| DTS | DTS surround |
| PCM/WAV | Uncompressed audio |
| WMA | Windows Media Audio |
| ALAC | Apple Lossless |
| TrueHD | Dolby TrueHD |
| AIFF | Apple uncompressed |

### Container Formats

| Format | Extensions |
|--------|------------|
| Matroska | .mkv, .mka, .mks |
| MPEG-4 | .mp4, .m4v, .m4a |
| WebM | .webm |
| AVI | .avi |
| QuickTime | .mov |
| Flash Video | .flv |
| MPEG | .mpg, .mpeg, .ts |
| Windows Media | .wmv, .wma, .asf |
| Ogg | .ogg, .ogv, .oga |
| 3GPP | .3gp, .3g2 |
| WAV | .wav |
| FLAC | .flac |
| Real Media | .rm, .rmvb |

### Subtitle Formats

| Format | Extensions | Features |
|--------|------------|----------|
| SubRip | .srt | Timing, basic styling |
| Advanced SSA | .ass | Full styling, positioning, effects |
| SubStation Alpha | .ssa | Styling, positioning |
| WebVTT | .vtt | Web standard, styling |
| MicroDVD | .sub | Frame-based timing |
| VobSub | .sub/.idx | Bitmap (DVD) subtitles |

---

## Screenshots

> Screenshots will be added after the first stable release.

| View | Description |
|------|-------------|
| Main Player | Full player interface with video playing, controls visible |
| Library View | Media library with grid/list view, metadata panels |
| Mini Player | Compact floating player mode |
| Equalizer | 10-band equalizer with visualization |
| Theme Gallery | All 4 themes in dark and light modes |
| Playlist Panel | Playlist sidebar with drag-and-drop |
| Subtitle Styling | Custom subtitle appearance settings |
| Keyboard Map | Visual keyboard shortcut reference |

---

## Keyboard Shortcuts

### Playback

| Shortcut | Action |
|----------|--------|
| `Space` | Play / Pause |
| `Enter` | Play / Pause (alternate) |
| `S` | Stop |
| `N` | Next in playlist |
| `P` | Previous in playlist |
| `.` | Frame step forward |
| `,` | Frame step backward |
| `L` | Toggle A-B loop |
| `R` | Toggle repeat mode |
| `Z` | Toggle shuffle |

### Navigation

| Shortcut | Action |
|----------|--------|
| `Right Arrow` | Seek forward 5 seconds |
| `Left Arrow` | Seek backward 5 seconds |
| `Shift + Right` | Seek forward 30 seconds |
| `Shift + Left` | Seek backward 30 seconds |
| `Ctrl + Right` | Seek forward 1 minute |
| `Ctrl + Left` | Seek backward 1 minute |
| `Home` | Go to beginning |
| `End` | Go to end |
| `Page Up` | Previous chapter |
| `Page Down` | Next chapter |

### Volume & Audio

| Shortcut | Action |
|----------|--------|
| `Up Arrow` | Volume up 5% |
| `Down Arrow` | Volume down 5% |
| `M` | Toggle mute |
| `A` | Cycle audio tracks |
| `E` | Open equalizer |
| `Shift + A` | Audio delay +100ms |
| `Ctrl + A` | Audio delay -100ms |

### Speed Control

| Shortcut | Action |
|----------|--------|
| `]` | Increase speed 0.25x |
| `[` | Decrease speed 0.25x |
| `Backspace` | Reset speed to 1.0x |
| `Shift + ]` | Increase speed 0.1x |
| `Shift + [` | Decrease speed 0.1x |

### Playlist

| Shortcut | Action |
|----------|--------|
| `Ctrl + O` | Open file |
| `Ctrl + L` | Open URL/Stream |
| `Ctrl + D` | Open directory |
| `Ctrl + Shift + S` | Save playlist |
| `Delete` | Remove from playlist |

### Subtitles

| Shortcut | Action |
|----------|--------|
| `V` | Cycle subtitle tracks |
| `Shift + V` | Toggle subtitles on/off |
| `Ctrl + V` | Load external subtitles |
| `G` | Subtitle delay +100ms |
| `H` | Subtitle delay -100ms |

### Window & Display

| Shortcut | Action |
|----------|--------|
| `F` | Toggle fullscreen |
| `Escape` | Exit fullscreen |
| `T` | Toggle always-on-top |
| `Ctrl + M` | Toggle mini player |
| `Ctrl + H` | Toggle controls visibility |
| `1` | 50% window size |
| `2` | 100% window size |
| `3` | 150% window size |
| `4` | 200% window size |

### Application

| Shortcut | Action |
|----------|--------|
| `Ctrl + ,` | Open settings |
| `Ctrl + T` | Cycle themes |
| `Ctrl + Shift + T` | Toggle dark/light mode |
| `Ctrl + I` | Show media info |
| `Ctrl + S` | Take screenshot |
| `Ctrl + Q` | Quit application |
| `F1` | Show shortcuts help |
| `Ctrl + F` | Search in playlist |

---

## Installation

### Pre-built Binaries

> Pre-built installers will be available after the first stable release.

| Platform | Download | Format |
|----------|----------|--------|
| Windows 10/11 | Coming Soon | .msi installer |
| macOS 12+ (Intel) | Coming Soon | .dmg |
| macOS 12+ (Apple Silicon) | Coming Soon | .dmg |
| Linux (Debian/Ubuntu) | Coming Soon | .deb |
| Linux (Fedora/RHEL) | Coming Soon | .rpm |
| Linux (Universal) | Coming Soon | .AppImage |

---

## Build from Source

### Prerequisites

| Requirement | Minimum Version | Purpose |
|-------------|----------------|---------|
| Node.js | 18.0+ | Frontend build tooling |
| Rust | 1.70+ | Backend compilation |
| FFmpeg | 6.0+ (dev libs) | Media decoding/encoding |

### Windows

1. **Install Rust:**
   ```powershell
   winget install Rustlang.Rustup
   # Or download from https://rustup.rs
   ```

2. **Install Node.js:**
   ```powershell
   winget install OpenJS.NodeJS.LTS
   ```

3. **Install FFmpeg development libraries:**
   ```powershell
   # Use the provided setup script
   .\scripts\setup-ffmpeg-windows.ps1

   # Or manually:
   # Download FFmpeg shared/dev from https://github.com/BtbN/FFmpeg-Builds/releases
   # Extract to C:\ffmpeg
   # Set environment variable: FFMPEG_DIR=C:\ffmpeg
   # Add C:\ffmpeg\bin to PATH
   ```

4. **Build the application:**
   ```powershell
   npm install
   npm run tauri build
   ```

   The installer will be at `src-tauri/target/release/bundle/msi/`.

### macOS

1. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Install Node.js:**
   ```bash
   brew install node
   ```

3. **Install FFmpeg development libraries:**
   ```bash
   # Use the provided setup script
   chmod +x scripts/setup-ffmpeg-macos.sh
   ./scripts/setup-ffmpeg-macos.sh

   # Or manually:
   brew install ffmpeg
   ```

4. **Build the application:**
   ```bash
   npm install
   npm run tauri build
   ```

   The .dmg will be at `src-tauri/target/release/bundle/dmg/`.

### Linux

1. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Install Node.js:**
   ```bash
   # Using NodeSource
   curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
   sudo apt install -y nodejs
   ```

3. **Install system dependencies and FFmpeg:**
   ```bash
   # Use the provided setup script
   chmod +x scripts/setup-ffmpeg-linux.sh
   ./scripts/setup-ffmpeg-linux.sh

   # Or manually (Debian/Ubuntu):
   sudo apt install -y \
     libavcodec-dev \
     libavformat-dev \
     libavutil-dev \
     libavfilter-dev \
     libavdevice-dev \
     libswscale-dev \
     libswresample-dev \
     libwebkit2gtk-4.1-dev \
     libgtk-3-dev \
     libappindicator3-dev \
     librsvg2-dev \
     patchelf
   ```

4. **Build the application:**
   ```bash
   npm install
   npm run tauri build
   ```

   Packages will be at `src-tauri/target/release/bundle/` (.deb, .AppImage).

### Development Mode

For development with hot-reload:

```bash
npm install
npm run tauri dev
```

---

## Architecture

```
+------------------------------------------------------------------+
|                    Squicky Player Desktop                          |
+------------------------------------------------------------------+
|                                                                    |
|  +----------------------------+  +-----------------------------+  |
|  |      Frontend (WebView)     |  |    Backend (Rust/Tauri)     |  |
|  |                            |  |                             |  |
|  |  index.html                |  |  main.rs (app bootstrap)   |  |
|  |  css/ (themes, layout)     |  |  commands.rs (IPC bridge)  |  |
|  |  js/  (player, playlist,   |  |  state.rs (app state)      |  |
|  |       library, effects)    |  |  library.rs (media DB)     |  |
|  |                            |  |  shortcuts.rs (hotkeys)    |  |
|  |  Communicates via          |  |                             |  |
|  |  Tauri IPC Commands  <-----|--|-->  media/                  |  |
|  |                            |  |    player.rs (playback)     |  |
|  +----------------------------+  |    formats.rs (detection)   |  |
|                                  |    hwaccel.rs (GPU decode)  |  |
|                                  |    subtitles.rs (parsing)   |  |
|                                  |    audio.rs (equalizer)     |  |
|                                  |    streaming.rs (HLS/DASH)  |  |
|                                  |                             |  |
|                                  +-----------------------------+  |
|                                              |                    |
|                                  +-----------v-----------+        |
|                                  |    FFmpeg Libraries    |        |
|                                  |  libavcodec            |        |
|                                  |  libavformat           |        |
|                                  |  libavutil             |        |
|                                  |  libavfilter           |        |
|                                  |  libswscale            |        |
|                                  |  libswresample         |        |
|                                  +-----------------------+        |
+------------------------------------------------------------------+
```

**Technology Stack:**
- **Tauri 1.x** - Native desktop shell with minimal resource usage
- **FFmpeg 6.0+** - Industry-standard media processing
- **Rust** - Safe, fast backend for media operations
- **HTML/CSS/JS** - Flexible, themeable frontend UI

---

## Themes

Squicky Player Desktop includes 4 carefully designed themes, each with dark and light variants:

| Theme | Style | Best For |
|-------|-------|----------|
| **Original** | Classic dark player look | Users who prefer traditional media players |
| **Minimal** | Clean, distraction-free | Focus on content with minimal UI chrome |
| **Modern** | Gradient accents, rounded | Contemporary look with vibrant colors |
| **Professional** | Flat, muted tones | Studio/editing environments |

Switch themes with `Ctrl + T` or through Settings. Toggle dark/light mode with `Ctrl + Shift + T`.

---

## Contributing

Contributions are welcome! Here is how to get started:

1. **Fork** the repository
2. **Create** a feature branch: `git checkout -b feature/my-feature`
3. **Commit** your changes: `git commit -m "feat: add my feature"`
4. **Push** to the branch: `git push origin feature/my-feature`
5. **Open** a Pull Request

### Development Guidelines

- Follow existing code style and conventions
- Use conventional commit messages (`feat:`, `fix:`, `docs:`, `refactor:`, `chore:`)
- Add comments for complex logic
- Test on all supported platforms when possible
- Keep PRs focused and atomic

### Reporting Issues

- Use GitHub Issues for bug reports and feature requests
- Include OS version, app version, and steps to reproduce
- Attach relevant logs from the console (DevTools: `Ctrl + Shift + I`)

---

## License

This project is licensed under the MIT License. See [LICENSE](./LICENSE) for details.

---

## Credits

- **[FFmpeg](https://ffmpeg.org/)** - The backbone of all media decoding and processing
- **[Tauri](https://tauri.app/)** - Framework for building lightweight desktop apps
- **[Rust](https://www.rust-lang.org/)** - Systems programming language for the backend
- **Original Squicky Player** - Web-based predecessor that inspired the desktop version

---

## Roadmap

- [ ] Plugin system for extensibility
- [ ] Chromecast/DLNA streaming support
- [ ] Video editor (trim, cut, merge)
- [ ] Cloud sync for settings and playlists
- [ ] Mobile remote control companion app
- [ ] Hardware-accelerated AV1 on all platforms
- [ ] Lyrics display for music playback
- [ ] Multi-window support

---

*Made with Rust, FFmpeg, and Tauri*
