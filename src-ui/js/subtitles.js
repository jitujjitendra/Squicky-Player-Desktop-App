/**
 * Squicky Player Desktop - Subtitle Manager
 * Load, parse, display, and style subtitles (SRT, ASS, VTT)
 */

'use strict';

class SubtitleManager {
  constructor() {
    this.tracks = [];
    this.activeTrack = null;
    this.visible = true;
    this.offset = 0; // timing offset in seconds
    this.style = {
      fontFamily: 'sans-serif',
      fontSize: 22,
      color: '#ffffff',
      backgroundColor: 'rgba(0, 0, 0, 0.7)',
      bgOpacity: 0.7,
      position: 'bottom', // top or bottom
      outline: true
    };
    this.overlay = null;
    this.textEl = null;
    this.currentCue = null;
    this.updateInterval = null;
  }

  init() {
    this.overlay = document.querySelector('.subtitle-overlay');
    this.textEl = document.querySelector('.subtitle-text');
    this.setupSettingsUI();
    this.startUpdateLoop();
    this.loadSavedStyle();
  }

  setupSettingsUI() {
    // Load subtitle button
    const loadBtn = document.getElementById('btn-load-subtitle');
    if (loadBtn) {
      loadBtn.addEventListener('click', () => this.loadSubtitleFile());
    }

    // Font family select
    const fontSelect = document.getElementById('subtitle-font');
    if (fontSelect) {
      fontSelect.addEventListener('change', (e) => {
        this.style.fontFamily = e.target.value;
        this.applyStyle();
      });
    }

    // Font size
    const sizeSlider = document.getElementById('subtitle-size');
    if (sizeSlider) {
      sizeSlider.addEventListener('input', (e) => {
        this.style.fontSize = parseInt(e.target.value);
        this.applyStyle();
      });
    }

    // Text color
    const colorInput = document.getElementById('subtitle-color');
    if (colorInput) {
      colorInput.addEventListener('input', (e) => {
        this.style.color = e.target.value;
        this.applyStyle();
      });
    }

    // Background color
    const bgInput = document.getElementById('subtitle-bg-color');
    if (bgInput) {
      bgInput.addEventListener('input', (e) => {
        const hex = e.target.value;
        const r = parseInt(hex.slice(1, 3), 16);
        const g = parseInt(hex.slice(3, 5), 16);
        const b = parseInt(hex.slice(5, 7), 16);
        this.style.backgroundColor = `rgba(${r}, ${g}, ${b}, ${this.style.bgOpacity})`;
        this.applyStyle();
      });
    }

    // Background opacity
    const opacitySlider = document.getElementById('subtitle-bg-opacity');
    if (opacitySlider) {
      opacitySlider.addEventListener('input', (e) => {
        this.style.bgOpacity = parseFloat(e.target.value) / 100;
        this.applyStyle();
      });
    }

    // Position toggle
    const posBtn = document.getElementById('subtitle-position');
    if (posBtn) {
      posBtn.addEventListener('click', () => {
        this.style.position = this.style.position === 'bottom' ? 'top' : 'bottom';
        this.applyStyle();
      });
    }

    // Timing offset controls
    const delayBtn = document.getElementById('subtitle-delay');
    if (delayBtn) {
      delayBtn.addEventListener('click', () => this.adjustOffset(-0.1));
    }
    const advanceBtn = document.getElementById('subtitle-advance');
    if (advanceBtn) {
      advanceBtn.addEventListener('click', () => this.adjustOffset(0.1));
    }
  }

  async loadSubtitleFile() {
    try {
      const path = await window.__TAURI__.dialog.open({
        filters: [{
          name: 'Subtitle Files',
          extensions: ['srt', 'ass', 'ssa', 'vtt']
        }]
      });

      if (path) {
        const filePath = Array.isArray(path) ? path[0] : path;
        const trackId = await invoke('load_subtitle_file', { path: filePath });
        await this.refreshTracks();
        this.setActiveTrack(trackId);
        showToast('Subtitle loaded', 'success');
      }
    } catch (e) {
      console.error('[Subtitles] Load error:', e);
      showToast('Failed to load subtitles', 'error');
    }
  }

  async refreshTracks() {
    try {
      this.tracks = await invoke('get_subtitle_tracks');
    } catch (e) {
      this.tracks = [];
    }
    this.updateTrackSelector();
  }

  async setActiveTrack(trackId) {
    this.activeTrack = trackId;
    try {
      await invoke('set_subtitle_track', { trackId: trackId });
    } catch (e) {
      console.error('[Subtitles] Set track error:', e);
    }
  }

  updateTrackSelector() {
    const selector = document.getElementById('subtitle-track-select');
    if (!selector) return;

    selector.innerHTML = '<option value="">None</option>';
    this.tracks.forEach((track, idx) => {
      const opt = document.createElement('option');
      opt.value = idx;
      opt.textContent = track.name || track.language || `Track ${idx + 1}`;
      if (idx === this.activeTrack) opt.selected = true;
      selector.appendChild(opt);
    });

    selector.addEventListener('change', (e) => {
      const val = e.target.value;
      if (val === '') {
        this.setActiveTrack(null);
      } else {
        this.setActiveTrack(parseInt(val));
      }
    });
  }

  toggle() {
    this.visible = !this.visible;
    if (this.overlay) {
      this.overlay.style.display = this.visible ? '' : 'none';
    }
    const btn = document.querySelector('.btn-subtitle');
    if (btn) btn.classList.toggle('active', this.visible);
  }

  adjustOffset(delta) {
    this.offset += delta;
    try {
      invoke('set_subtitle_offset', { offset: this.offset });
    } catch (e) {
      console.error('[Subtitles] Set offset error:', e);
    }
    showToast(`Subtitle offset: ${this.offset >= 0 ? '+' : ''}${this.offset.toFixed(1)}s`, 'info');
  }

  applyStyle() {
    if (!this.textEl) return;
    this.textEl.style.fontFamily = this.style.fontFamily;
    this.textEl.style.fontSize = this.style.fontSize + 'px';
    this.textEl.style.color = this.style.color;
    this.textEl.style.background = this.style.backgroundColor;
    this.textEl.style.textShadow = this.style.outline ? '1px 1px 2px rgba(0,0,0,0.8)' : 'none';

    if (this.overlay) {
      if (this.style.position === 'top') {
        this.overlay.style.bottom = 'auto';
        this.overlay.style.top = '40px';
      } else {
        this.overlay.style.top = 'auto';
        this.overlay.style.bottom = '80px';
      }
    }

    this.persistStyle();
  }

  async persistStyle() {
    try {
      await invoke('set_subtitle_style', {
        fontSize: this.style.fontSize,
        color: this.style.color,
        bgOpacity: this.style.bgOpacity
      });
    } catch (e) {
      // Fallback to localStorage
      localStorage.setItem('squicky-subtitle-style', JSON.stringify(this.style));
    }
  }

  loadSavedStyle() {
    try {
      const saved = localStorage.getItem('squicky-subtitle-style');
      if (saved) {
        Object.assign(this.style, JSON.parse(saved));
        this.applyStyle();
      }
    } catch (e) {
      // Use defaults
    }
  }

  // Display subtitle text
  showText(text) {
    if (!this.textEl || !this.overlay) return;
    if (text && this.visible) {
      this.textEl.innerHTML = text;
      this.overlay.style.display = '';
    } else {
      this.textEl.innerHTML = '';
      this.overlay.style.display = 'none';
    }
  }

  // Update loop to check for subtitle cues
  startUpdateLoop() {
    this.updateInterval = setInterval(() => {
      if (!this.visible || this.activeTrack === null) {
        this.showText('');
        return;
      }
      // The backend sends subtitle text via events, or we poll
      // For now, subtitle rendering relies on timeupdate from video element
    }, 100);
  }

  destroy() {
    if (this.updateInterval) clearInterval(this.updateInterval);
  }
}
