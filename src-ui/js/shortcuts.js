/**
 * Squicky Player Desktop - Keyboard Shortcut Handler
 * 40+ VLC-style shortcuts with display panel
 */

'use strict';

class ShortcutHandler {
  constructor() {
    this.shortcuts = [];
    this.enabled = true;
  }

  init() {
    this.defineShortcuts();
    this.attachListener();
    this.populateDisplay();
  }

  defineShortcuts() {
    this.shortcuts = [
      // Playback
      { key: ' ', action: 'play_pause', label: 'Play/Pause', category: 'Playback' },
      { key: 'k', action: 'play_pause', label: 'Play/Pause', category: 'Playback' },
      { key: 'f', action: 'fullscreen', label: 'Toggle Fullscreen', category: 'Playback' },
      { key: 'Escape', action: 'exit_fullscreen', label: 'Exit Fullscreen', category: 'Playback' },
      { key: '.', action: 'next_frame', label: 'Next Frame', category: 'Playback' },
      { key: ',', action: 'prev_frame', label: 'Previous Frame', category: 'Playback' },

      // Seeking
      { key: 'ArrowRight', action: 'seek_forward', label: 'Seek Forward (+5s)', category: 'Navigation' },
      { key: 'ArrowLeft', action: 'seek_backward', label: 'Seek Backward (-5s)', category: 'Navigation' },
      { key: 'l', action: 'seek_forward', label: 'Seek Forward (+5s)', category: 'Navigation' },
      { key: 'j', action: 'seek_backward', label: 'Seek Backward (-5s)', category: 'Navigation' },
      { key: 'ArrowRight', ctrl: true, action: 'seek_forward_long', label: 'Seek Forward (+1min)', category: 'Navigation' },
      { key: 'ArrowLeft', ctrl: true, action: 'seek_backward_long', label: 'Seek Backward (-1min)', category: 'Navigation' },
      { key: 'ArrowRight', shift: true, action: 'seek_forward_short', label: 'Seek Forward (+1s)', category: 'Navigation' },
      { key: 'ArrowLeft', shift: true, action: 'seek_backward_short', label: 'Seek Backward (-1s)', category: 'Navigation' },
      { key: 'Home', action: 'seek_start', label: 'Go to Start', category: 'Navigation' },
      { key: 'End', action: 'seek_end', label: 'Go to End', category: 'Navigation' },

      // Volume
      { key: 'ArrowUp', action: 'volume_up', label: 'Volume Up (+5%)', category: 'Volume' },
      { key: 'ArrowDown', action: 'volume_down', label: 'Volume Down (-5%)', category: 'Volume' },
      { key: 'ArrowUp', ctrl: true, action: 'volume_up_fine', label: 'Volume Up (+1%)', category: 'Volume' },
      { key: 'ArrowDown', ctrl: true, action: 'volume_down_fine', label: 'Volume Down (-1%)', category: 'Volume' },
      { key: 'm', action: 'mute', label: 'Mute/Unmute', category: 'Volume' },

      // Speed
      { key: ']', action: 'speed_up', label: 'Speed Up (+0.25x)', category: 'Playback' },
      { key: '[', action: 'speed_down', label: 'Speed Down (-0.25x)', category: 'Playback' },
      { key: '\\', action: 'speed_reset', label: 'Reset Speed (1x)', category: 'Playback' },

      // Playlist
      { key: 'n', action: 'next_track', label: 'Next Track', category: 'Playlist' },
      { key: 'p', action: 'prev_track', label: 'Previous Track', category: 'Playlist' },
      { key: 'n', shift: true, action: 'next_track', label: 'Next Track', category: 'Playlist' },
      { key: 'p', shift: true, action: 'prev_track', label: 'Previous Track', category: 'Playlist' },

      // Subtitles
      { key: 'v', action: 'toggle_subtitles', label: 'Toggle Subtitles', category: 'Subtitles' },
      { key: 'g', action: 'subtitle_delay_dec', label: 'Subtitle Delay -100ms', category: 'Subtitles' },
      { key: 'h', action: 'subtitle_delay_inc', label: 'Subtitle Delay +100ms', category: 'Subtitles' },

      // A-B Loop
      { key: 'a', action: 'set_loop_a', label: 'Set Loop Point A', category: 'Playback' },
      { key: 'b', action: 'set_loop_b', label: 'Set Loop Point B', category: 'Playback' },
      { key: 'a', shift: true, action: 'clear_loop', label: 'Clear A-B Loop', category: 'Playback' },

      // Window
      { key: 't', action: 'toggle_always_on_top', label: 'Always on Top', category: 'Window' },
      { key: 'i', action: 'toggle_mini_player', label: 'Mini Player Mode', category: 'Window' },
      { key: 'l', ctrl: true, action: 'toggle_library', label: 'Toggle Library', category: 'Window' },
      { key: 'p', ctrl: true, action: 'toggle_playlist', label: 'Toggle Playlist', category: 'Window' },

      // App
      { key: 'o', ctrl: true, action: 'open_file', label: 'Open File', category: 'App' },
      { key: 'o', ctrl: true, shift: true, action: 'open_folder', label: 'Open Folder', category: 'App' },
      { key: 'u', ctrl: true, action: 'open_url', label: 'Open URL', category: 'App' },
      { key: 's', ctrl: true, action: 'screenshot', label: 'Take Screenshot', category: 'App' },
      { key: ',', ctrl: true, action: 'settings', label: 'Settings', category: 'App' },
      { key: '?', action: 'show_shortcuts', label: 'Show Shortcuts', category: 'App' }
    ];
  }

  attachListener() {
    document.addEventListener('keydown', (e) => {
      if (!this.enabled) return;

      // Do not capture shortcuts when typing in input fields
      const target = e.target;
      if (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT') {
        return;
      }

      const shortcut = this.findShortcut(e);
      if (shortcut) {
        e.preventDefault();
        e.stopPropagation();
        this.executeAction(shortcut.action);
      }
    });
  }

  findShortcut(e) {
    const key = e.key;
    const ctrl = e.ctrlKey || e.metaKey;
    const shift = e.shiftKey;
    const alt = e.altKey;

    return this.shortcuts.find(s => {
      if (s.key !== key) return false;
      if (!!s.ctrl !== ctrl) return false;
      if (!!s.shift !== shift) return false;
      if (!!s.alt !== alt) return false;
      return true;
    });
  }

  executeAction(action) {
    switch (action) {
      // Playback
      case 'play_pause': playerModule.togglePlayPause(); break;
      case 'fullscreen': playerModule.toggleFullscreen(); break;
      case 'exit_fullscreen':
        if (AppState.isFullscreen) playerModule.toggleFullscreen();
        else {
          const overlay = document.querySelector('.settings-overlay');
          if (overlay) overlay.classList.remove('open');
        }
        break;
      case 'next_frame': playerModule.nextFrame(); break;
      case 'prev_frame': playerModule.prevFrame(); break;

      // Seeking
      case 'seek_forward': playerModule.seekRelative(5); break;
      case 'seek_backward': playerModule.seekRelative(-5); break;
      case 'seek_forward_long': playerModule.seekRelative(60); break;
      case 'seek_backward_long': playerModule.seekRelative(-60); break;
      case 'seek_forward_short': playerModule.seekRelative(1); break;
      case 'seek_backward_short': playerModule.seekRelative(-1); break;
      case 'seek_start': playerModule.seek(0); break;
      case 'seek_end': playerModule.seek(AppState.duration - 1); break;

      // Volume
      case 'volume_up': playerModule.setVolume(AppState.volume + 0.05); break;
      case 'volume_down': playerModule.setVolume(AppState.volume - 0.05); break;
      case 'volume_up_fine': playerModule.setVolume(AppState.volume + 0.01); break;
      case 'volume_down_fine': playerModule.setVolume(AppState.volume - 0.01); break;
      case 'mute': playerModule.toggleMute(); break;

      // Speed
      case 'speed_up': playerModule.setSpeed(AppState.speed + 0.25); break;
      case 'speed_down': playerModule.setSpeed(AppState.speed - 0.25); break;
      case 'speed_reset': playerModule.setSpeed(1.0); break;

      // Playlist
      case 'next_track': playlistModule.playNext(); break;
      case 'prev_track': playlistModule.playPrevious(); break;

      // Subtitles
      case 'toggle_subtitles': subtitlesModule.toggle(); break;
      case 'subtitle_delay_dec': subtitlesModule.adjustOffset(-0.1); break;
      case 'subtitle_delay_inc': subtitlesModule.adjustOffset(0.1); break;

      // A-B Loop
      case 'set_loop_a': playerModule.setLoopA(); break;
      case 'set_loop_b': playerModule.setLoopB(); break;
      case 'clear_loop': playerModule.clearABLoop(); break;

      // Window
      case 'toggle_always_on_top':
        invoke('set_always_on_top', { enabled: !AppState.alwaysOnTop }).then(r => {
          AppState.alwaysOnTop = !AppState.alwaysOnTop;
          showToast(`Always on top: ${AppState.alwaysOnTop ? 'ON' : 'OFF'}`, 'info');
        });
        break;
      case 'toggle_mini_player':
        invoke('toggle_mini_player').then(isMini => {
          AppState.isMiniPlayer = isMini;
          document.querySelector('.app').classList.toggle('mini-player', isMini);
        });
        break;
      case 'toggle_library':
        document.querySelector('.library-panel').classList.toggle('collapsed');
        break;
      case 'toggle_playlist':
        document.querySelector('.playlist-panel').classList.toggle('collapsed');
        break;

      // App
      case 'open_file': openFileDialog(); break;
      case 'open_folder': openFolderDialog(); break;
      case 'open_url': streamingModule.showDialog(); break;
      case 'screenshot': screenshotsModule.capture(); break;
      case 'settings':
        document.querySelector('.settings-overlay').classList.add('open');
        break;
      case 'show_shortcuts':
        document.querySelector('.settings-overlay').classList.add('open');
        document.querySelector('.settings-tab[data-tab="shortcuts"]').click();
        break;
    }
  }

  populateDisplay() {
    const container = document.getElementById('settings-shortcuts');
    if (!container) return;

    const categories = {};
    this.shortcuts.forEach(s => {
      if (!categories[s.category]) categories[s.category] = [];
      // Avoid duplicates
      const existing = categories[s.category].find(x => x.label === s.label);
      if (!existing) {
        categories[s.category].push(s);
      }
    });

    let html = '<div class="shortcuts-container">';
    Object.entries(categories).forEach(([category, shortcuts]) => {
      html += `<div class="shortcuts-category"><h4>${category}</h4><div class="shortcuts-grid">`;
      shortcuts.forEach(s => {
        const keyDisplay = this.formatKey(s);
        html += `
          <div class="shortcut-item">
            <span class="shortcut-action">${s.label}</span>
            <span class="shortcut-key">${keyDisplay}</span>
          </div>
        `;
      });
      html += '</div></div>';
    });
    html += '</div>';

    container.innerHTML = html;
  }

  formatKey(shortcut) {
    let parts = [];
    if (shortcut.ctrl) parts.push('Ctrl');
    if (shortcut.shift) parts.push('Shift');
    if (shortcut.alt) parts.push('Alt');

    let key = shortcut.key;
    const keyNames = {
      ' ': 'Space',
      'ArrowRight': '\u2192',
      'ArrowLeft': '\u2190',
      'ArrowUp': '\u2191',
      'ArrowDown': '\u2193',
      'Escape': 'Esc',
      'Home': 'Home',
      'End': 'End'
    };
    key = keyNames[key] || key.toUpperCase();
    parts.push(key);
    return parts.join('+');
  }

  disable() { this.enabled = false; }
  enable() { this.enabled = true; }
}
