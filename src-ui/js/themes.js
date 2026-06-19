/**
 * Squicky Player Desktop - Theme Switcher
 * 4 themes x 2 modes with persistence
 */

'use strict';

class ThemeSwitcher {
  constructor() {
    this.themes = ['original', 'minimal', 'modern', 'professional'];
    this.currentTheme = 'original';
    this.darkMode = true;
  }

  init(theme, darkMode) {
    this.currentTheme = theme || 'original';
    this.darkMode = darkMode !== undefined ? darkMode : true;
    this.applyTheme(this.currentTheme, this.darkMode, false);
    this.setupEventListeners();
  }

  setupEventListeners() {
    // Theme picker items in settings
    const pickerItems = document.querySelectorAll('.theme-picker-item');
    pickerItems.forEach(item => {
      item.addEventListener('click', () => {
        const theme = item.dataset.theme;
        if (theme) this.setTheme(theme);
      });
    });

    // Mode toggle in settings
    const modeToggle = document.getElementById('mode-toggle');
    if (modeToggle) {
      modeToggle.addEventListener('click', () => this.toggleMode());
    }

    // Quick theme toggle in titlebar
    const themeBtn = document.getElementById('btn-theme-toggle');
    if (themeBtn) {
      themeBtn.addEventListener('click', () => this.cycleTheme());
    }

    // Quick mode toggle in titlebar
    const modeBtn = document.getElementById('btn-mode-toggle');
    if (modeBtn) {
      modeBtn.addEventListener('click', () => this.toggleMode());
    }
  }

  setTheme(theme) {
    if (!this.themes.includes(theme)) return;
    this.currentTheme = theme;
    this.applyTheme(this.currentTheme, this.darkMode, true);
    this.persist();
  }

  toggleMode() {
    this.darkMode = !this.darkMode;
    this.applyTheme(this.currentTheme, this.darkMode, true);
    this.persist();
  }

  cycleTheme() {
    const idx = this.themes.indexOf(this.currentTheme);
    const nextIdx = (idx + 1) % this.themes.length;
    this.setTheme(this.themes[nextIdx]);
    showToast(`Theme: ${this.themes[nextIdx]}`, 'info');
  }

  applyTheme(theme, darkMode, animate) {
    const html = document.documentElement;

    if (animate) {
      html.classList.add('theme-transitioning');
      setTimeout(() => html.classList.remove('theme-transitioning'), 350);
    }

    html.setAttribute('data-theme', theme);
    html.setAttribute('data-mode', darkMode ? 'dark' : 'light');

    // Update active states in theme picker
    document.querySelectorAll('.theme-picker-item').forEach(item => {
      item.classList.toggle('active', item.dataset.theme === theme);
    });

    // Update mode toggle
    const modeToggle = document.getElementById('mode-toggle');
    if (modeToggle) {
      modeToggle.classList.toggle('active', darkMode);
    }

    // Update meta theme-color
    const meta = document.querySelector('meta[name="theme-color"]');
    if (meta) {
      const colors = {
        original: darkMode ? '#070708' : '#ffffff',
        minimal: darkMode ? '#000000' : '#ffffff',
        modern: darkMode ? '#0f0517' : '#faf5ff',
        professional: darkMode ? '#0f172a' : '#f8fafc'
      };
      meta.content = colors[theme] || '#070708';
    }

    AppState.theme = theme;
    AppState.darkMode = darkMode;
  }

  async persist() {
    const themeIndex = this.themes.indexOf(this.currentTheme);
    try {
      await invoke('set_theme', { theme: themeIndex, darkMode: this.darkMode });
    } catch (e) {
      // Fallback to localStorage
      localStorage.setItem('squicky-theme', this.currentTheme);
      localStorage.setItem('squicky-dark-mode', this.darkMode.toString());
    }
  }

  getThemeColor() {
    return getComputedStyle(document.documentElement).getPropertyValue('--brand-primary').trim();
  }
}
