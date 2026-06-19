/**
 * Squicky Player Desktop - Playlist Manager
 * Add/remove/reorder, drag-drop, shuffle, repeat, save/load
 */

'use strict';

class PlaylistManager {
  constructor() {
    this.items = [];
    this.currentIndex = null;
    this.repeatMode = 'off'; // off, all, one
    this.shuffleEnabled = false;
    this.shuffleOrder = [];
    this.container = null;
    this.listEl = null;
    this.dragState = { dragging: null, over: null };
  }

  init() {
    this.container = document.querySelector('.playlist-panel');
    this.listEl = document.querySelector('.playlist-items');
    this.emptyEl = document.querySelector('.playlist-empty');
    this.countEl = document.querySelector('.playlist-count');
    this.totalDurationEl = document.querySelector('.playlist-total-duration');
    this.searchInput = document.querySelector('.playlist-search input');

    this.setupEventListeners();
    this.refresh();
  }

  setupEventListeners() {
    // Add files button
    const addBtn = document.querySelector('.playlist-header-btn[data-action="add"]');
    if (addBtn) {
      addBtn.addEventListener('click', () => openFileDialog());
    }

    // Clear button
    const clearBtn = document.querySelector('.playlist-header-btn[data-action="clear"]');
    if (clearBtn) {
      clearBtn.addEventListener('click', () => this.clearAll());
    }

    // Shuffle button
    const shuffleBtn = document.querySelector('.playlist-footer-btn[data-action="shuffle"]');
    if (shuffleBtn) {
      shuffleBtn.addEventListener('click', () => this.toggleShuffle());
    }

    // Repeat button
    const repeatBtn = document.querySelector('.playlist-footer-btn[data-action="repeat"]');
    if (repeatBtn) {
      repeatBtn.addEventListener('click', () => this.cycleRepeatMode());
    }

    // Search filter
    if (this.searchInput) {
      this.searchInput.addEventListener('input', (e) => this.filterItems(e.target.value));
    }

    // Keyboard navigation
    if (this.listEl) {
      this.listEl.addEventListener('keydown', (e) => this.onKeyDown(e));
    }
  }

  async refresh() {
    try {
      const data = await invoke('get_playlist');
      if (data) {
        this.items = data.items || [];
        this.currentIndex = data.current_index;
        this.repeatMode = data.repeat_mode ? data.repeat_mode.toLowerCase() : 'off';
        this.shuffleEnabled = data.shuffle || false;
      }
    } catch (e) {
      console.warn('[Playlist] Could not fetch playlist:', e);
      this.items = [];
    }
    this.render();
  }

  render() {
    if (!this.listEl) return;

    if (this.items.length === 0) {
      this.listEl.innerHTML = '';
      if (this.emptyEl) this.emptyEl.classList.remove('hidden');
      if (this.countEl) this.countEl.textContent = '0';
      if (this.totalDurationEl) this.totalDurationEl.textContent = '0:00';
      return;
    }

    if (this.emptyEl) this.emptyEl.classList.add('hidden');
    if (this.countEl) this.countEl.textContent = this.items.length.toString();

    // Calculate total duration
    const total = this.items.reduce((sum, item) => sum + (item.duration || 0), 0);
    if (this.totalDurationEl) this.totalDurationEl.textContent = formatTime(total);

    this.listEl.innerHTML = this.items.map((item, index) => `
      <div class="playlist-item${index === this.currentIndex ? ' active' : ''}"
           data-index="${index}" draggable="true" tabindex="0"
           aria-label="${item.title}">
        <span class="drag-handle" aria-hidden="true">
          <svg viewBox="0 0 24 24" fill="currentColor"><circle cx="9" cy="6" r="1.5"/><circle cx="15" cy="6" r="1.5"/><circle cx="9" cy="12" r="1.5"/><circle cx="15" cy="12" r="1.5"/><circle cx="9" cy="18" r="1.5"/><circle cx="15" cy="18" r="1.5"/></svg>
        </span>
        <span class="item-index">${index + 1}</span>
        <div class="item-info">
          <div class="item-title">${this.escapeHtml(item.title)}</div>
          <div class="item-meta">${this.getFileType(item.path)}</div>
        </div>
        <span class="item-duration">${item.duration ? formatTime(item.duration) : '--:--'}</span>
        <button class="item-remove" data-index="${index}" aria-label="Remove from playlist">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M18 6L6 18M6 6l12 12"/></svg>
        </button>
      </div>
    `).join('');

    // Re-attach event listeners
    this.attachItemListeners();
  }

  attachItemListeners() {
    if (!this.listEl) return;

    const items = this.listEl.querySelectorAll('.playlist-item');
    items.forEach(item => {
      // Double click to play
      item.addEventListener('dblclick', () => {
        const index = parseInt(item.dataset.index);
        this.playIndex(index);
      });

      // Right-click context menu
      item.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        const index = parseInt(item.dataset.index);
        this.showContextMenu(e, index);
      });

      // Drag and drop
      item.addEventListener('dragstart', (e) => this.onDragStart(e, item));
      item.addEventListener('dragover', (e) => this.onDragOver(e, item));
      item.addEventListener('dragenter', (e) => this.onDragEnter(e, item));
      item.addEventListener('dragleave', (e) => this.onDragLeave(e, item));
      item.addEventListener('drop', (e) => this.onDrop(e, item));
      item.addEventListener('dragend', (e) => this.onDragEnd(e, item));
    });

    // Remove buttons
    this.listEl.querySelectorAll('.item-remove').forEach(btn => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        const index = parseInt(btn.dataset.index);
        this.removeItem(index);
      });
    });
  }

  // Drag and Drop
  onDragStart(e, item) {
    this.dragState.dragging = parseInt(item.dataset.index);
    item.classList.add('dragging');
    e.dataTransfer.effectAllowed = 'move';
    e.dataTransfer.setData('text/plain', item.dataset.index);
  }

  onDragOver(e, item) {
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
  }

  onDragEnter(e, item) {
    e.preventDefault();
    item.classList.add('drag-over');
    this.dragState.over = parseInt(item.dataset.index);
  }

  onDragLeave(e, item) {
    item.classList.remove('drag-over');
  }

  onDrop(e, item) {
    e.preventDefault();
    item.classList.remove('drag-over');
    const from = this.dragState.dragging;
    const to = parseInt(item.dataset.index);
    if (from !== null && from !== to) {
      this.reorder(from, to);
    }
  }

  onDragEnd(e, item) {
    item.classList.remove('dragging');
    this.listEl.querySelectorAll('.playlist-item').forEach(el => {
      el.classList.remove('drag-over');
    });
    this.dragState = { dragging: null, over: null };
  }

  // Playlist Operations
  async addFiles(paths) {
    for (const path of paths) {
      try {
        await invoke('add_to_playlist', { path });
      } catch (e) {
        console.error('[Playlist] Add error:', e);
      }
    }
    await this.refresh();
  }

  async removeItem(index) {
    try {
      await invoke('remove_from_playlist', { index });
      await this.refresh();
    } catch (e) {
      console.error('[Playlist] Remove error:', e);
    }
  }

  async clearAll() {
    try {
      await invoke('clear_playlist');
      this.items = [];
      this.currentIndex = null;
      this.render();
    } catch (e) {
      console.error('[Playlist] Clear error:', e);
    }
  }

  async reorder(from, to) {
    try {
      await invoke('reorder_playlist', { from, to });
      await this.refresh();
    } catch (e) {
      console.error('[Playlist] Reorder error:', e);
    }
  }

  async playIndex(index) {
    if (index < 0 || index >= this.items.length) return;
    const item = this.items[index];
    try {
      await invoke('open_file', { path: item.path });
      this.currentIndex = index;
      this.render();
      playerModule.loadCurrentMedia();
    } catch (e) {
      console.error('[Playlist] Play error:', e);
      showToast('Could not play file', 'error');
    }
  }

  async playNext() {
    if (this.items.length === 0) return;

    let nextIndex;
    if (this.repeatMode === 'one') {
      nextIndex = this.currentIndex;
    } else if (this.shuffleEnabled) {
      nextIndex = this.getShuffleNext();
    } else {
      nextIndex = (this.currentIndex !== null ? this.currentIndex + 1 : 0);
      if (nextIndex >= this.items.length) {
        if (this.repeatMode === 'all') {
          nextIndex = 0;
        } else {
          return; // End of playlist
        }
      }
    }

    await this.playIndex(nextIndex);
  }

  async playPrevious() {
    if (this.items.length === 0) return;

    let prevIndex;
    if (this.shuffleEnabled) {
      prevIndex = this.getShufflePrev();
    } else {
      prevIndex = (this.currentIndex !== null ? this.currentIndex - 1 : 0);
      if (prevIndex < 0) {
        if (this.repeatMode === 'all') {
          prevIndex = this.items.length - 1;
        } else {
          prevIndex = 0;
        }
      }
    }

    await this.playIndex(prevIndex);
  }

  onTrackEnded() {
    this.playNext();
  }

  // Shuffle (Fisher-Yates)
  async toggleShuffle() {
    try {
      this.shuffleEnabled = await invoke('toggle_shuffle');
    } catch (e) {
      this.shuffleEnabled = !this.shuffleEnabled;
    }

    if (this.shuffleEnabled) {
      this.generateShuffleOrder();
    }

    const btn = document.querySelector('.playlist-footer-btn[data-action="shuffle"]');
    if (btn) btn.classList.toggle('active', this.shuffleEnabled);
    showToast(`Shuffle ${this.shuffleEnabled ? 'enabled' : 'disabled'}`, 'info');
  }

  generateShuffleOrder() {
    this.shuffleOrder = Array.from({ length: this.items.length }, (_, i) => i);
    // Fisher-Yates shuffle
    for (let i = this.shuffleOrder.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [this.shuffleOrder[i], this.shuffleOrder[j]] = [this.shuffleOrder[j], this.shuffleOrder[i]];
    }
  }

  getShuffleNext() {
    if (this.shuffleOrder.length === 0) this.generateShuffleOrder();
    const currentPos = this.shuffleOrder.indexOf(this.currentIndex);
    const nextPos = (currentPos + 1) % this.shuffleOrder.length;
    return this.shuffleOrder[nextPos];
  }

  getShufflePrev() {
    if (this.shuffleOrder.length === 0) this.generateShuffleOrder();
    const currentPos = this.shuffleOrder.indexOf(this.currentIndex);
    const prevPos = (currentPos - 1 + this.shuffleOrder.length) % this.shuffleOrder.length;
    return this.shuffleOrder[prevPos];
  }

  // Repeat Mode
  async cycleRepeatMode() {
    const modes = ['off', 'all', 'one'];
    const currentIdx = modes.indexOf(this.repeatMode);
    this.repeatMode = modes[(currentIdx + 1) % modes.length];

    try {
      await invoke('set_repeat_mode', { mode: this.repeatMode });
    } catch (e) {
      console.error('[Playlist] Set repeat mode error:', e);
    }

    const btn = document.querySelector('.playlist-footer-btn[data-action="repeat"]');
    if (btn) {
      btn.classList.toggle('active', this.repeatMode !== 'off');
      btn.title = `Repeat: ${this.repeatMode}`;
      // Update icon
      if (this.repeatMode === 'one') {
        btn.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a4 4 0 014-4h14"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a4 4 0 01-4 4H3"/><text x="12" y="14" font-size="8" fill="currentColor" text-anchor="middle">1</text></svg>';
      } else {
        btn.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M17 2l4 4-4 4"/><path d="M3 11V9a4 4 0 014-4h14"/><path d="M7 22l-4-4 4-4"/><path d="M21 13v2a4 4 0 01-4 4H3"/></svg>';
      }
    }

    showToast(`Repeat: ${this.repeatMode}`, 'info');
  }

  // Save/Load Playlist
  async savePlaylist() {
    try {
      const path = await window.__TAURI__.dialog.save({
        filters: [{ name: 'M3U8 Playlist', extensions: ['m3u8'] }]
      });
      if (path) {
        await invoke('save_playlist', { path });
        showToast('Playlist saved', 'success');
      }
    } catch (e) {
      console.error('[Playlist] Save error:', e);
      showToast('Failed to save playlist', 'error');
    }
  }

  async loadPlaylist() {
    try {
      const path = await window.__TAURI__.dialog.open({
        filters: [{ name: 'Playlist Files', extensions: ['m3u8', 'm3u', 'pls'] }]
      });
      if (path) {
        await invoke('load_playlist', { path: Array.isArray(path) ? path[0] : path });
        await this.refresh();
        showToast('Playlist loaded', 'success');
      }
    } catch (e) {
      console.error('[Playlist] Load error:', e);
      showToast('Failed to load playlist', 'error');
    }
  }

  // Filter items by search
  filterItems(query) {
    if (!this.listEl) return;
    const items = this.listEl.querySelectorAll('.playlist-item');
    const lowerQuery = query.toLowerCase();
    items.forEach(item => {
      const title = item.querySelector('.item-title').textContent.toLowerCase();
      item.style.display = title.includes(lowerQuery) ? '' : 'none';
    });
  }

  // Keyboard navigation
  onKeyDown(e) {
    const focused = document.activeElement;
    if (!focused || !focused.classList.contains('playlist-item')) return;

    const index = parseInt(focused.dataset.index);
    switch (e.key) {
      case 'ArrowDown':
        e.preventDefault();
        const next = this.listEl.querySelector(`[data-index="${index + 1}"]`);
        if (next) next.focus();
        break;
      case 'ArrowUp':
        e.preventDefault();
        const prev = this.listEl.querySelector(`[data-index="${index - 1}"]`);
        if (prev) prev.focus();
        break;
      case 'Enter':
        e.preventDefault();
        this.playIndex(index);
        break;
      case 'Delete':
        e.preventDefault();
        this.removeItem(index);
        break;
    }
  }

  // Context menu
  showContextMenu(e, index) {
    const menu = document.querySelector('.context-menu');
    if (!menu) return;

    menu.innerHTML = `
      <div class="context-menu-item" data-action="play">Play</div>
      <div class="context-menu-item" data-action="remove">Remove from playlist</div>
      <div class="context-menu-separator"></div>
      <div class="context-menu-item" data-action="show-folder">Show in folder</div>
    `;

    menu.style.left = e.clientX + 'px';
    menu.style.top = e.clientY + 'px';
    menu.classList.add('open');

    const handleAction = (action) => {
      switch (action) {
        case 'play': this.playIndex(index); break;
        case 'remove': this.removeItem(index); break;
        case 'show-folder':
          if (this.items[index]) {
            window.__TAURI__.shell.open(this.items[index].path.replace(/[^/\\]+$/, ''));
          }
          break;
      }
      menu.classList.remove('open');
    };

    menu.querySelectorAll('.context-menu-item').forEach(item => {
      item.addEventListener('click', () => handleAction(item.dataset.action));
    });

    // Close on outside click
    const closeMenu = (ev) => {
      if (!menu.contains(ev.target)) {
        menu.classList.remove('open');
        document.removeEventListener('click', closeMenu);
      }
    };
    setTimeout(() => document.addEventListener('click', closeMenu), 0);
  }

  // Helpers
  escapeHtml(str) {
    const div = document.createElement('div');
    div.textContent = str;
    return div.innerHTML;
  }

  getFileType(path) {
    if (!path) return '';
    const ext = path.split('.').pop().toLowerCase();
    const videoExts = ['mp4', 'mkv', 'avi', 'webm', 'mov', 'flv', 'wmv', 'm4v'];
    return videoExts.includes(ext) ? 'Video' : 'Audio';
  }
}
