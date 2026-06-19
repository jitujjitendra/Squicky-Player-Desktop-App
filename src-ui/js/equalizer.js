/**
 * Squicky Player Desktop - 10-Band Audio Equalizer UI
 * Frequency bands, presets, custom save
 */

'use strict';

class EqualizerUI {
  constructor() {
    this.bands = [
      { freq: '31', label: '31Hz', gain: 0 },
      { freq: '62', label: '62Hz', gain: 0 },
      { freq: '125', label: '125Hz', gain: 0 },
      { freq: '250', label: '250Hz', gain: 0 },
      { freq: '500', label: '500Hz', gain: 0 },
      { freq: '1k', label: '1kHz', gain: 0 },
      { freq: '2k', label: '2kHz', gain: 0 },
      { freq: '4k', label: '4kHz', gain: 0 },
      { freq: '8k', label: '8kHz', gain: 0 },
      { freq: '16k', label: '16kHz', gain: 0 }
    ];

    this.presets = {
      'Flat': [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
      'Bass Boost': [8, 6, 4, 2, 0, 0, 0, 0, 0, 0],
      'Treble Boost': [0, 0, 0, 0, 0, 2, 4, 6, 8, 10],
      'Rock': [5, 4, 3, 1, -1, -1, 2, 4, 5, 6],
      'Pop': [-1, 2, 4, 5, 4, 2, 0, -1, -1, -1],
      'Jazz': [3, 2, 1, 2, -1, -1, 0, 2, 3, 4],
      'Classical': [4, 3, 2, 1, -1, -1, 0, 2, 3, 5],
      'Electronic': [5, 4, 2, 0, -2, 2, 1, 3, 5, 6],
      'Vocal': [-2, -1, 0, 3, 5, 5, 3, 1, 0, -1],
      'Custom': null
    };

    this.currentPreset = 'Flat';
    this.container = null;
  }

  init() {
    this.container = document.getElementById('settings-equalizer');
    if (!this.container) return;
    this.render();
    this.loadSavedState();
  }

  render() {
    if (!this.container) return;

    // Build preset buttons
    const presetsHtml = Object.keys(this.presets).map(name => `
      <button class="eq-preset-btn${name === this.currentPreset ? ' active' : ''}"
              data-preset="${name}">${name}</button>
    `).join('');

    // Build band sliders
    const bandsHtml = this.bands.map((band, idx) => `
      <div class="eq-band" data-index="${idx}">
        <span class="eq-value">${band.gain > 0 ? '+' : ''}${band.gain}dB</span>
        <input type="range" min="-12" max="12" value="${band.gain}" step="1"
               aria-label="${band.label} gain" data-band="${idx}">
        <label>${band.label}</label>
      </div>
    `).join('');

    this.container.innerHTML = `
      <div class="equalizer-container">
        <div class="equalizer-presets">${presetsHtml}</div>
        <div class="equalizer-bands">${bandsHtml}</div>
        <button class="eq-reset-btn">Reset to Flat</button>
      </div>
    `;

    this.attachListeners();
  }

  attachListeners() {
    // Preset buttons
    this.container.querySelectorAll('.eq-preset-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        const preset = btn.dataset.preset;
        this.applyPreset(preset);
      });
    });

    // Band sliders
    this.container.querySelectorAll('input[type="range"]').forEach(slider => {
      slider.addEventListener('input', (e) => {
        const bandIdx = parseInt(e.target.dataset.band);
        const gain = parseInt(e.target.value);
        this.setBandGain(bandIdx, gain);
      });
    });

    // Reset button
    const resetBtn = this.container.querySelector('.eq-reset-btn');
    if (resetBtn) {
      resetBtn.addEventListener('click', () => this.applyPreset('Flat'));
    }
  }

  async setBandGain(index, gain) {
    this.bands[index].gain = gain;
    this.currentPreset = 'Custom';
    this.updateUI();

    try {
      await invoke('set_equalizer_band', { bandIndex: index, gain: gain });
    } catch (e) {
      console.error('[Equalizer] Set band error:', e);
    }
  }

  async applyPreset(presetName) {
    const values = this.presets[presetName];
    if (!values && presetName !== 'Custom') return;

    this.currentPreset = presetName;

    if (values) {
      values.forEach((gain, idx) => {
        this.bands[idx].gain = gain;
      });
    }

    this.updateUI();

    try {
      const result = await invoke('set_equalizer_preset', { preset: presetName });
      if (result) {
        result.forEach((band, idx) => {
          if (idx < this.bands.length) {
            this.bands[idx].gain = band.gain || 0;
          }
        });
        this.updateUI();
      }
    } catch (e) {
      console.error('[Equalizer] Set preset error:', e);
    }

    this.saveState();
  }

  updateUI() {
    if (!this.container) return;

    // Update slider values
    this.bands.forEach((band, idx) => {
      const slider = this.container.querySelector(`input[data-band="${idx}"]`);
      if (slider) slider.value = band.gain;
      const valueEl = this.container.querySelectorAll('.eq-value')[idx];
      if (valueEl) valueEl.textContent = `${band.gain > 0 ? '+' : ''}${band.gain}dB`;
    });

    // Update preset active state
    this.container.querySelectorAll('.eq-preset-btn').forEach(btn => {
      btn.classList.toggle('active', btn.dataset.preset === this.currentPreset);
    });
  }

  saveState() {
    localStorage.setItem('squicky-eq-preset', this.currentPreset);
    localStorage.setItem('squicky-eq-bands', JSON.stringify(this.bands.map(b => b.gain)));
  }

  loadSavedState() {
    try {
      const preset = localStorage.getItem('squicky-eq-preset');
      const bands = localStorage.getItem('squicky-eq-bands');
      if (preset) {
        this.currentPreset = preset;
        if (bands) {
          const values = JSON.parse(bands);
          values.forEach((gain, idx) => {
            if (idx < this.bands.length) this.bands[idx].gain = gain;
          });
        } else if (this.presets[preset]) {
          this.presets[preset].forEach((gain, idx) => {
            this.bands[idx].gain = gain;
          });
        }
        this.updateUI();
      }
    } catch (e) {
      // Use defaults
    }
  }
}
