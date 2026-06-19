#!/bin/bash
# setup-ffmpeg-macos.sh
# Squicky Player Desktop - FFmpeg Development Libraries Setup for macOS
# This script installs FFmpeg via Homebrew and configures the build environment.

set -e

echo "============================================"
echo "  Squicky Player - FFmpeg Setup (macOS)"
echo "============================================"
echo ""

# Check for Homebrew
if ! command -v brew &>/dev/null; then
    echo "Homebrew not found. Installing..."
    echo ""
    /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"

    # Add to PATH for Apple Silicon
    if [ -f "/opt/homebrew/bin/brew" ]; then
        eval "$(/opt/homebrew/bin/brew shellenv)"
    fi
else
    echo "Homebrew found: $(brew --version | head -1)"
fi

echo ""

# Install FFmpeg
echo "Installing FFmpeg via Homebrew..."
echo ""
brew install ffmpeg pkg-config

echo ""

# Determine Homebrew prefix (different on Intel vs Apple Silicon)
BREW_PREFIX=$(brew --prefix)
FFMPEG_PREFIX=$(brew --prefix ffmpeg)

echo "Homebrew prefix: $BREW_PREFIX"
echo "FFmpeg prefix: $FFMPEG_PREFIX"
echo ""

# Set environment variables
echo "Configuring environment variables..."
echo ""

# Export for current session
export FFMPEG_DIR="$FFMPEG_PREFIX"
export PKG_CONFIG_PATH="$FFMPEG_PREFIX/lib/pkgconfig:$PKG_CONFIG_PATH"

# Detect shell config file
if [ -n "$ZSH_VERSION" ] || [ "$SHELL" = "/bin/zsh" ]; then
    SHELL_RC="$HOME/.zshrc"
elif [ -n "$BASH_VERSION" ] || [ "$SHELL" = "/bin/bash" ]; then
    SHELL_RC="$HOME/.bashrc"
else
    SHELL_RC="$HOME/.profile"
fi

# Add to shell config if not already present
if ! grep -q "FFMPEG_DIR" "$SHELL_RC" 2>/dev/null; then
    echo "" >> "$SHELL_RC"
    echo "# Squicky Player - FFmpeg configuration" >> "$SHELL_RC"
    echo "export FFMPEG_DIR=\"$FFMPEG_PREFIX\"" >> "$SHELL_RC"
    echo "export PKG_CONFIG_PATH=\"$FFMPEG_PREFIX/lib/pkgconfig:\$PKG_CONFIG_PATH\"" >> "$SHELL_RC"
    echo "Added FFMPEG_DIR to $SHELL_RC"
else
    echo "FFMPEG_DIR already configured in $SHELL_RC"
fi

echo ""
echo "Verifying installation..."
echo ""

# Verify pkg-config can find FFmpeg
REQUIRED_LIBS="libavcodec libavformat libavutil libavfilter libswscale libswresample"
ALL_FOUND=true

for lib in $REQUIRED_LIBS; do
    if pkg-config --exists "$lib" 2>/dev/null; then
        VERSION=$(pkg-config --modversion "$lib" 2>/dev/null || echo "unknown")
        echo "  [OK] $lib ($VERSION)"
    else
        echo "  [MISSING] $lib"
        ALL_FOUND=false
    fi
done

echo ""

# Check ffmpeg binary
if command -v ffmpeg &>/dev/null; then
    FFMPEG_VER=$(ffmpeg -version 2>&1 | head -1)
    echo "FFmpeg binary: $FFMPEG_VER"
else
    echo "WARNING: ffmpeg binary not in PATH"
fi

echo ""

if [ "$ALL_FOUND" = true ]; then
    echo "============================================"
    echo "  FFmpeg setup complete!"
    echo "============================================"
    echo ""
    echo "Environment variables:"
    echo "  FFMPEG_DIR = $FFMPEG_PREFIX"
    echo "  PKG_CONFIG_PATH includes $FFMPEG_PREFIX/lib/pkgconfig"
    echo ""
    echo "You can now build Squicky Player:"
    echo "  npm install"
    echo "  npm run tauri build"
    echo ""
    echo "NOTE: If building in a new terminal, run:"
    echo "  source $SHELL_RC"
else
    echo "WARNING: Some libraries were not found."
    echo ""
    echo "Try running:"
    echo "  brew reinstall ffmpeg"
    echo "  export PKG_CONFIG_PATH=\"$FFMPEG_PREFIX/lib/pkgconfig:\$PKG_CONFIG_PATH\""
    exit 1
fi
