#!/bin/bash
# setup-ffmpeg-linux.sh
# Squicky Player Desktop - FFmpeg Development Libraries Setup for Linux
# This script installs FFmpeg dev libraries required for building.

set -e

echo "============================================"
echo "  Squicky Player - FFmpeg Setup (Linux)"
echo "============================================"
echo ""

# Detect package manager
detect_distro() {
    if [ -f /etc/os-release ]; then
        . /etc/os-release
        echo "$ID"
    elif [ -f /etc/debian_version ]; then
        echo "debian"
    elif [ -f /etc/redhat-release ]; then
        echo "fedora"
    else
        echo "unknown"
    fi
}

DISTRO=$(detect_distro)
echo "Detected distribution: $DISTRO"
echo ""

install_debian() {
    echo "Installing FFmpeg development libraries (apt)..."
    echo ""
    sudo apt update
    sudo apt install -y \
        libavcodec-dev \
        libavformat-dev \
        libavutil-dev \
        libavfilter-dev \
        libavdevice-dev \
        libswscale-dev \
        libswresample-dev \
        pkg-config \
        libwebkit2gtk-4.1-dev \
        libgtk-3-dev \
        libappindicator3-dev \
        librsvg2-dev \
        patchelf
}

install_fedora() {
    echo "Installing FFmpeg development libraries (dnf)..."
    echo ""
    echo "NOTE: You may need to enable RPM Fusion repositories first:"
    echo "  sudo dnf install https://mirrors.rpmfusion.org/free/fedora/rpmfusion-free-release-\$(rpm -E %fedora).noarch.rpm"
    echo ""
    sudo dnf install -y \
        ffmpeg-devel \
        ffmpeg-libs \
        pkg-config \
        webkit2gtk4.1-devel \
        gtk3-devel \
        libappindicator-gtk3-devel \
        librsvg2-devel \
        patchelf
}

install_arch() {
    echo "Installing FFmpeg development libraries (pacman)..."
    echo ""
    sudo pacman -S --needed --noconfirm \
        ffmpeg \
        pkg-config \
        webkit2gtk-4.1 \
        gtk3 \
        libappindicator-gtk3 \
        librsvg \
        patchelf
}

install_opensuse() {
    echo "Installing FFmpeg development libraries (zypper)..."
    echo ""
    sudo zypper install -y \
        ffmpeg-devel \
        pkg-config \
        webkit2gtk3-devel \
        gtk3-devel \
        libappindicator3-devel \
        librsvg-devel \
        patchelf
}

# Install based on distro
case "$DISTRO" in
    ubuntu|debian|linuxmint|pop)
        install_debian
        ;;
    fedora|rhel|centos|rocky|alma)
        install_fedora
        ;;
    arch|manjaro|endeavouros)
        install_arch
        ;;
    opensuse*|sles)
        install_opensuse
        ;;
    *)
        echo "WARNING: Unrecognized distribution '$DISTRO'"
        echo ""
        echo "Please install the following packages manually:"
        echo "  - FFmpeg development libraries (libavcodec-dev, etc.)"
        echo "  - pkg-config"
        echo "  - WebKit2GTK 4.1 development files"
        echo "  - GTK3 development files"
        echo "  - librsvg development files"
        echo "  - patchelf"
        echo ""
        echo "Then set PKG_CONFIG_PATH if needed:"
        echo "  export PKG_CONFIG_PATH=/usr/local/lib/pkgconfig:\$PKG_CONFIG_PATH"
        exit 1
        ;;
esac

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

if [ "$ALL_FOUND" = true ]; then
    echo "============================================"
    echo "  FFmpeg setup complete!"
    echo "============================================"
    echo ""
    echo "All required libraries are available."
    echo ""
    echo "You can now build Squicky Player:"
    echo "  npm install"
    echo "  npm run tauri build"
else
    echo "WARNING: Some libraries were not found via pkg-config."
    echo ""
    echo "If the libraries are installed in a non-standard location,"
    echo "set PKG_CONFIG_PATH:"
    echo "  export PKG_CONFIG_PATH=/path/to/lib/pkgconfig:\$PKG_CONFIG_PATH"
    echo ""
    echo "Then re-run this script to verify."
    exit 1
fi
