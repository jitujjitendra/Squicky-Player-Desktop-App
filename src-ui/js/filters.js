/**
 * Squicky Player Desktop - Video Filter Controls
 * Brightness, contrast, saturation, hue with CSS filter preview
 */

'use strict';

class VideoFilters {
  constructor() {
    this.filters = {
      brightness: 100,
      contrast: 100,
      saturation: 100,
      hue: 0
    };

    this.presets = {
      'Normal': { brightness: 100, contrast: 100, saturation: 100, hue: 0 },
      'Cinema': { brightness: 95, contrast: 110, saturation: 90, hue: 0 },
      'Warm': { brightness: 105, contrast: 100, saturation: 110, hue: 15 },
      'Cool': { brightness: 100, contrast: 105, saturation: 95, hue: -15 },
      'Vintage': { brightness: 110, contrast: 90, saturation: 70, hue: 20 },
      'High Contrast': { brightness: 100, contrast: 150, saturation: 120, hue: 0 }
    };

    this.currentPreset = 'Normal';
    this.container = null;
    this.video = null;
  }

  init() {
    this.container = document.getElementById('settings-filters');
    this.video = document.getElementById('video-player');
    if (!this.container) return;
    this.render();
    this.loadSavedState();
  }

  render() {
    if (!this.container) return;

    const presetsHtml = Object.keys(this.presets).map(name => `
      <button class="filter-preset-btn${name === this.currentPreset ? ' active' : ''}"
              data-preset="${name}">${name}</button>
    `).join('');

    this.container.innerHTML = `
      <div class="filters-container">
        <div class="filter-presets">${presetsHtml}</div>
        <div class="filter-slider-group">
          <div class="filter-slider">
            <label>Brightness</label>
            <input type="range" min="0" max="200" value="${this.filters.brightness}"
                   data-filter="brightness" aria-label="Brightness">
            <span class="filter-value">${this.filters.brightness}%</span>
          </div>
          <div class="filter-slider">
            <label>Contrast</label>
            <input type="range" min="0" max="200" value="${this.filters.contrast}"
                   data-filter="contrast" aria-label="Contrast">
            <span class="filter-value">${this.filters.contrast}%</span>
          </div>
          <div class="filter-slider">
            <label>Saturation</label>
            <input type="range" min="0" max="200" value="${this.filters.saturation}"
                   data-filter="saturation" aria-label="Saturation">
            <span class="filter-value">${this.filters.saturation}%</span>
          </div>
          <div class="filter-slider">
            <label>Hue</label>
            <input type="range" min="0" max="360" value="${this.filters.hue}"
                   data-filter="hue" aria-label="Hue Rotation">
            <span class="filter-value">${this.filters.hue}&deg;</span>
          </div>
        </div>
        <button class="filter-reset-btn">Reset All</button>
      </div>
    `;

    this.attachListeners();
  }

  attachListeners() {
    // Preset buttons
    this.container.querySelectorAll('.filter-preset-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        this.applyPreset(btn.dataset.preset);
      });
    });

    // Sliders
    this.container.querySelectorAll('input[type="range"]').forEach(slider => {
      slider.addEventListener('input', (e) => {
        const filterName = e.target.dataset.filter;
        const value = parseInt(e.target.value);
        this.setFilter(filterName, value);
      });
    });

    // Reset button
    const resetBtn = this.container.querySelector('.filter-reset-btn');
    if (resetBtn) {
      resetBtn.addEventListener('click', () => this.applyPreset('Normal'));
    }
  }

  setFilter(name, value) {
    this.filters[name] = value;
    this.currentPreset = 'Custom';
    this.applyToVideo();
    this.updateUI();
    this.notifyBackend(name, value);
    this.saveState();
  }

  applyPreset(presetName) {
    const preset = this.presets[presetName];
    if (!preset) return;

    this.currentPreset = presetName;
    Object.assign(this.filters, preset);
    this.applyToVideo();
    this.updateUI();
    this.saveState();

    // Notify backend for each filter
    Object.entries(this.filters).forEach(([name, value]) => {
      this.notifyBackend(name, value);
    });
  }

  applyToVideo() {
    if (!this.video) return;
    const filterString = [
      `brightness(${this.filters.brightness / 100})`,
      `contrast(${this.filters.contrast / 100})`,
      `saturate(${this.filters.saturation / 100})`,
      `hue-rotate(${this.filters.hue}deg)`
    ].join(' ');

    this.video.style.filter = filterString;
  }

  async notifyBackend(name, value) {
    try {
      // Normalize to backend expected range
      let backendValue = value;
      if (name === 'brightness') backendValue = (value - 100) / 100; // -1 to 1
      if (name === 'contrast') backendValue = value / 100; // 0 to 2
      if (name === 'saturation') backendValue = value / 100; // 0 to 2
      if (name === 'hue') backendValue = value; // 0 to 360

      await invoke('set_video_filter', { filterName: name, value: backendValue });
    } catch (e) {
      // Non-critical, CSS filter is the real-time preview
    }
  }

  updateUI() {
    if (!this.container) return;

    // Update sliders
    Object.entries(this.filters).forEach(([name, value]) => {
      const slider = this.container.querySelector(`input[data-filter="${name}"]`);
      if (slider) slider.value = value;
      const valueEl = slider ? slider.parentElement.querySelector('.filter-value') : null;
      if (valueEl) {
        valueEl.textContent = name === 'hue' ? `${value}\u00B0` : `${value}%`;
      }
    });

    // Update preset active state
    this.container.querySelectorAll('.filter-preset-btn').forEach(btn => {
      btn.classList.toggle('active', btn.dataset.preset === this.currentPreset);
    });
  }

  saveState() {
    localStorage.setItem('squicky-video-filters', JSON.stringify(this.filters));
    localStorage.setItem('squicky-filter-preset', this.currentPreset);
  }

  loadSavedState() {
    try {
      const saved = localStorage.getItem('squicky-video-filters');
      const preset = localStorage.getItem('squicky-filter-preset');
      if (saved) {
        Object.assign(this.filters, JSON.parse(saved));
        this.currentPreset = preset || 'Custom';
        this.applyToVideo();
        this.updateUI();
      }
    } catch (e) {
      // Use defaults
    }
  }

  reset() {
    this.applyPreset('Normal');
  }
}
