/**
 * Squicky Player Desktop - Screenshot Capture
 * Save current frame as image, copy to clipboard
 */

'use strict';

class ScreenshotCapture {
  constructor() {
    this.saveDir = null;
  }

  init() {
    // Screenshot button in controls
    const screenshotBtn = document.querySelector('.btn-screenshot');
    if (screenshotBtn) {
      screenshotBtn.addEventListener('click', () => this.capture());
    }
  }

  async capture() {
    try {
      const path = await invoke('take_screenshot');
      if (path) {
        showToast(`Screenshot saved: ${this.getFileName(path)}`, 'success');
        this.copyToClipboard(path);
      }
    } catch (e) {
      console.error('[Screenshot] Capture error:', e);
      // Fallback: capture from canvas if video is available
      this.fallbackCapture();
    }
  }

  fallbackCapture() {
    const video = document.getElementById('video-player');
    if (!video || video.readyState < 2) {
      showToast('No video frame to capture', 'warning');
      return;
    }

    try {
      const canvas = document.createElement('canvas');
      canvas.width = video.videoWidth;
      canvas.height = video.videoHeight;
      const ctx = canvas.getContext('2d');
      ctx.drawImage(video, 0, 0);

      canvas.toBlob((blob) => {
        if (blob) {
          // Copy to clipboard
          const item = new ClipboardItem({ 'image/png': blob });
          navigator.clipboard.write([item]).then(() => {
            showToast('Screenshot copied to clipboard', 'success');
          }).catch(() => {
            showToast('Screenshot captured (clipboard unavailable)', 'info');
          });
        }
      }, 'image/png');
    } catch (e) {
      showToast('Failed to capture screenshot', 'error');
    }
  }

  async copyToClipboard(filePath) {
    try {
      await window.__TAURI__.clipboard.writeText(filePath);
    } catch (e) {
      // Non-critical
    }
  }

  getFileName(path) {
    return path.split(/[/\\]/).pop() || 'screenshot.png';
  }
}
