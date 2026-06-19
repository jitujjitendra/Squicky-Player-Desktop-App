/**
 * Squicky Player Desktop - Main Application Entry Point
 * Initializes all modules and manages app lifecycle
 */

'use strict';

// IPC wrapper for Tauri commands
const invoke = window.__TAURI__.invoke;
const listen = window.__TAURI__.event.listen;

// Application State
const AppState = {
  isPlaying: false,
  currentFile: null,
  position: 0,
  duration: 0,
  volume: 1.0,
  speed: 1.0,
  muted: false,
  isMiniPlayer: false,
  isFullscreen: false,
  theme: 'original',
  darkMode: true
};

// Module references
let playerModule = null;
let playlistModule = null;
let themesModule = null;
let subtitlesModule = null;
let equalizerModule = null;
let filtersModule = null;
let libraryModule = null;
let shortcutsModule = null;
let visualizerModule = null;
let streamingModule = null;
let recentModule = null;
let dragdropModule = null;
let screenshotsModule = null;
let chaptersModule = null;

/**
 * Initialize the application
 */
async function initApp() {
  console.log('[Squicky] Initializing desktop app...');

  // Load saved state from backend
  try {
    const state = await invoke('get_app_state');
    if (state) {
      AppState.volume = state.volume;
      AppState.speed = state.speed;
      AppState.muted = state.muted;
      AppState.darkMode = state.dark_mode;
      AppState.isMiniPlayer = state.mini_player;

      // Map theme number to name
      const themeNames = ['original', 'minimal', 'modern', 'professional'];
      AppState.theme = themeNames[state.theme] || 'original';
    }
  } catch (e) {
    console.warn('[Squicky] Could not load app state:', e);
  }

  // Initialize all modules
  themesModule = new ThemeSwitcher();
  themesModule.init(AppState.theme, AppState.darkMode);

  playerModule = new PlayerController();
  playerModule.init();

  playlistModule = new PlaylistManager();
  playlistModule.init();

  subtitlesModule = new SubtitleManager();
  subtitlesModule.init();

  equalizerModule = new EqualizerUI();
  equalizerModule.init();

  filtersModule = new VideoFilters();
  filtersModule.init();

  libraryModule = new LibraryManager();
  libraryModule.init();

  shortcutsModule = new ShortcutHandler();
  shortcutsModule.init();

  visualizerModule = new AudioVisualizer();
  visualizerModule.init();

  streamingModule = new StreamingUI();
  streamingModule.init();

  recentModule = new RecentFiles();
  recentModule.init();

  dragdropModule = new DragDropHandler();
  dragdropModule.init();

  screenshotsModule = new ScreenshotCapture();
  screenshotsModule.init();

  chaptersModule = new ChapterManager();
  chaptersModule.init();

  // Setup Tauri event listeners
  setupTauriEvents();

  // Setup window controls
  setupWindowControls();

  // Setup sidebar toggles
  setupSidebarToggles();

  // Setup settings panel
  setupSettingsPanel();

  // If mini player mode was saved, activate it
  if (AppState.isMiniPlayer) {
    document.querySelector('.app').classList.add('mini-player');
  }

  console.log('[Squicky] App initialized successfully');
}

/**
 * Setup Tauri event listeners
 */
function setupTauriEvents() {
  // File drop
  listen('tauri://file-drop', (event) => {
    const files = event.payload;
    if (files && files.length > 0) {
      dragdropModule.handleFileDrop(files);
    }
  });

  // File drop hover
  listen('tauri://file-drop-hover', () => {
    dragdropModule.showDropZone();
  });

  // File drop cancelled
  listen('tauri://file-drop-cancelled', () => {
    dragdropModule.hideDropZone();
  });

  // Window resize
  listen('tauri://resize', () => {
    if (visualizerModule) {
      visualizerModule.resize();
    }
  });

  // Window focus
  listen('tauri://focus', () => {
    document.body.classList.remove('window-blurred');
  });

  // Window blur
  listen('tauri://blur', () => {
    document.body.classList.add('window-blurred');
  });

  // Backend playback events
  listen('playback-ended', () => {
    playerModule.onPlaybackEnded();
    playlistModule.onTrackEnded();
  });

  listen('playback-error', (event) => {
    showToast('Playback error: ' + (event.payload || 'Unknown error'), 'error');
  });

  listen('media-loaded', (event) => {
    const info = event.payload;
    playerModule.onMediaLoaded(info);
  });
}

/**
 * Setup custom titlebar window controls
 */
function setupWindowControls() {
  const appWindow = window.__TAURI__.window.appWindow;

  const minimizeBtn = document.getElementById('btn-minimize');
  const maximizeBtn = document.getElementById('btn-maximize');
  const closeBtn = document.getElementById('btn-close');

  if (minimizeBtn) {
    minimizeBtn.addEventListener('click', () => appWindow.minimize());
  }
  if (maximizeBtn) {
    maximizeBtn.addEventListener('click', async () => {
      const maximized = await appWindow.isMaximized();
      if (maximized) {
        appWindow.unmaximize();
      } else {
        appWindow.maximize();
      }
    });
  }
  if (closeBtn) {
    closeBtn.addEventListener('click', async () => {
      await invoke('save_preferences');
      appWindow.close();
    });
  }

  // Titlebar drag
  const titlebar = document.querySelector('.titlebar');
  if (titlebar) {
    titlebar.addEventListener('mousedown', (e) => {
      if (e.target === titlebar || e.target.classList.contains('titlebar-title')) {
        appWindow.startDragging();
      }
    });

    titlebar.addEventListener('dblclick', async (e) => {
      if (e.target === titlebar || e.target.classList.contains('titlebar-title')) {
        const maximized = await appWindow.isMaximized();
        if (maximized) {
          appWindow.unmaximize();
        } else {
          appWindow.maximize();
        }
      }
    });
  }
}

/**
 * Setup sidebar toggle buttons
 */
function setupSidebarToggles() {
  const libraryToggle = document.getElementById('btn-toggle-library');
  const playlistToggle = document.getElementById('btn-toggle-playlist');
  const libraryPanel = document.querySelector('.library-panel');
  const playlistPanel = document.querySelector('.playlist-panel');

  if (libraryToggle && libraryPanel) {
    libraryToggle.addEventListener('click', () => {
      libraryPanel.classList.toggle('collapsed');
      libraryToggle.classList.toggle('active');
    });
  }

  if (playlistToggle && playlistPanel) {
    playlistToggle.addEventListener('click', () => {
      playlistPanel.classList.toggle('collapsed');
      playlistToggle.classList.toggle('active');
    });
  }
}

/**
 * Setup settings panel open/close
 */
function setupSettingsPanel() {
  const settingsBtn = document.getElementById('btn-settings');
  const overlay = document.querySelector('.settings-overlay');
  const closeBtn = document.querySelector('.settings-close');
  const tabs = document.querySelectorAll('.settings-tab');
  const sections = document.querySelectorAll('.settings-section');

  if (settingsBtn && overlay) {
    settingsBtn.addEventListener('click', () => {
      overlay.classList.add('open');
    });
  }

  if (overlay) {
    overlay.addEventListener('click', (e) => {
      if (e.target === overlay) {
        overlay.classList.remove('open');
      }
    });
  }

  if (closeBtn) {
    closeBtn.addEventListener('click', () => {
      overlay.classList.remove('open');
    });
  }

  // Tab switching
  tabs.forEach(tab => {
    tab.addEventListener('click', () => {
      const target = tab.dataset.tab;
      tabs.forEach(t => t.classList.remove('active'));
      sections.forEach(s => s.classList.remove('active'));
      tab.classList.add('active');
      const targetSection = document.getElementById('settings-' + target);
      if (targetSection) targetSection.classList.add('active');
    });
  });
}

/**
 * Show a toast notification
 */
function showToast(message, type = 'info', duration = 3000) {
  const container = document.querySelector('.toast-container');
  if (!container) return;

  const toast = document.createElement('div');
  toast.className = `toast toast-${type}`;
  toast.innerHTML = `
    <span class="toast-icon">${getToastIcon(type)}</span>
    <span>${message}</span>
  `;

  container.appendChild(toast);

  setTimeout(() => {
    toast.classList.add('toast-exit');
    setTimeout(() => toast.remove(), 200);
  }, duration);
}

function getToastIcon(type) {
  const icons = {
    success: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M20 6L9 17l-5-5"/></svg>',
    error: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><path d="M15 9l-6 6M9 9l6 6"/></svg>',
    warning: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 9v4M12 17h.01M10.29 3.86L1.82 18a2 2 0 001.71 3h16.94a2 2 0 001.71-3L13.71 3.86a2 2 0 00-3.42 0z"/></svg>',
    info: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/></svg>'
  };
  return icons[type] || icons.info;
}

/**
 * Format time in seconds to HH:MM:SS or MM:SS
 */
function formatTime(seconds) {
  if (!seconds || isNaN(seconds)) return '0:00';
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  if (h > 0) {
    return `${h}:${m.toString().padStart(2, '0')}:${s.toString().padStart(2, '0')}`;
  }
  return `${m}:${s.toString().padStart(2, '0')}`;
}

/**
 * Open file dialog via Tauri
 */
async function openFileDialog() {
  try {
    const selected = await window.__TAURI__.dialog.open({
      multiple: true,
      filters: [{
        name: 'Media Files',
        extensions: ['mp4', 'mkv', 'avi', 'webm', 'mov', 'flv', 'wmv', 'm4v',
                     'mp3', 'flac', 'wav', 'ogg', 'aac', 'm4a', 'wma', 'opus']
      }]
    });

    if (selected) {
      const files = Array.isArray(selected) ? selected : [selected];
      if (files.length > 0) {
        await invoke('open_files', { paths: files });
        playlistModule.refresh();
        playerModule.loadCurrentMedia();
      }
    }
  } catch (e) {
    console.error('[Squicky] File dialog error:', e);
  }
}

/**
 * Open folder dialog via Tauri
 */
async function openFolderDialog() {
  try {
    const selected = await window.__TAURI__.dialog.open({
      directory: true
    });

    if (selected) {
      const files = await invoke('open_folder', { path: selected });
      if (files && files.length > 0) {
        playlistModule.refresh();
        playerModule.loadCurrentMedia();
        showToast(`Added ${files.length} file(s) from folder`, 'success');
      }
    }
  } catch (e) {
    console.error('[Squicky] Folder dialog error:', e);
  }
}

// Initialize on DOM ready
document.addEventListener('DOMContentLoaded', initApp);
