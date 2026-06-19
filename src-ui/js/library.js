/**
 * Squicky Player Desktop - Media Library UI
 * Folder scanning, grid/list view, search, filter, sort
 */

'use strict';

class LibraryManager {
  constructor() {
    this.items = [];
    this.folders = [];
    this.viewMode = 'list'; // list or grid
    this.sortBy = 'name'; // name, date, duration, size
    this.filterType = 'all'; // all, video, audio
    this.searchQuery = '';
    this.isScanning = false;
    this.container = null;
  }

  init() {
    this.container = document.querySelector('.library-panel');
    if (!this.container) return;
    this.setupEventListeners();
    this.loadLibrary();
  }

  setupEventListeners() {
    // Add folder button
    const addFolderBtn = document.querySelector('.library-header-btn[data-action="add-folder"]');
    if (addFolderBtn) {
      addFolderBtn.addEventListener('click', () => this.addFolder());
    }

    // Scan button
    const scanBtn = document.querySelector('.library-header-btn[data-action="scan"]');
    if (scanBtn) {
      scanBtn.addEventListener('click', () => this.scanFolders());
    }

    // Search input
    const searchInput = document.querySelector('.library-search input');
    if (searchInput) {
      searchInput.addEventListener('input', (e) => {
        this.searchQuery = e.target.value;
        this.renderItems();
      });
    }

    // Filter chips
    document.querySelectorAll('.library-filters .filter-chip').forEach(chip => {
      chip.addEventListener('click', () => {
        this.filterType = chip.dataset.filter || 'all';
        document.querySelectorAll('.library-filters .filter-chip').forEach(c => c.classList.remove('active'));
        chip.classList.add('active');
        this.renderItems();
      });
    });

    // Sort dropdown
    const sortSelect = document.querySelector('.sort-dropdown');
    if (sortSelect) {
      sortSelect.addEventListener('change', (e) => {
        this.sortBy = e.target.value;
        this.renderItems();
      });
    }

    // View toggle
    document.querySelectorAll('.view-toggle-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        this.viewMode = btn.dataset.view || 'list';
        document.querySelectorAll('.view-toggle-btn').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        this.renderItems();
      });
    });

    // Empty state scan button
    const emptyScanBtn = document.querySelector('.library-empty .btn-scan');
    if (emptyScanBtn) {
      emptyScanBtn.addEventListener('click', () => this.addFolder());
    }
  }

  async loadLibrary() {
    try {
      this.items = await invoke('get_library');
    } catch (e) {
      this.items = [];
    }
    this.renderItems();
  }

  async addFolder() {
    try {
      const selected = await window.__TAURI__.dialog.open({ directory: true });
      if (selected) {
        const added = await invoke('add_library_folder', { folder: selected });
        if (added) {
          this.folders.push(selected);
          showToast('Folder added to library', 'success');
          await this.scanFolders();
        }
      }
    } catch (e) {
      console.error('[Library] Add folder error:', e);
    }
  }

  async scanFolders() {
    if (this.isScanning) return;
    this.isScanning = true;
    this.showScanProgress();

    try {
      const count = await invoke('scan_folders');
      showToast(`Scan complete: ${count} file(s) found`, 'success');
      await this.loadLibrary();
    } catch (e) {
      console.error('[Library] Scan error:', e);
      showToast('Scan failed', 'error');
    } finally {
      this.isScanning = false;
      this.hideScanProgress();
    }
  }

  renderItems() {
    const contentEl = document.querySelector('.library-content');
    if (!contentEl) return;

    let filtered = this.getFilteredItems();

    if (filtered.length === 0) {
      contentEl.innerHTML = `
        <div class="library-empty">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
            <path d="M3 7v10a2 2 0 002 2h14a2 2 0 002-2V9a2 2 0 00-2-2h-6l-2-2H5a2 2 0 00-2 2z"/>
          </svg>
          <p>No media files found</p>
          <button class="btn-scan" onclick="libraryModule.addFolder()">Add folder</button>
        </div>
      `;
      return;
    }

    if (this.viewMode === 'grid') {
      contentEl.innerHTML = `<div class="library-grid">
        ${filtered.map(item => this.renderGridItem(item)).join('')}
      </div>`;
    } else {
      contentEl.innerHTML = `<div class="library-list">
        ${filtered.map(item => this.renderListItem(item)).join('')}
      </div>`;
    }

    this.attachItemListeners(contentEl);
  }

  renderListItem(item) {
    const ext = (item.path || '').split('.').pop().toUpperCase();
    const icon = this.isVideoFile(item.path) ?
      '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="5,3 19,12 5,21"/></svg>' :
      '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>';

    return `
      <div class="library-list-item" data-path="${this.escapeAttr(item.path)}">
        <div class="item-icon">${icon}</div>
        <div class="item-info">
          <div class="item-name">${this.escapeHtml(item.title || item.file_name || 'Unknown')}</div>
          <div class="item-meta">${item.duration ? formatTime(item.duration) : ''}</div>
        </div>
        <span class="codec-badge">${ext}</span>
      </div>
    `;
  }

  renderGridItem(item) {
    return `
      <div class="library-grid-item" data-path="${this.escapeAttr(item.path)}">
        <div class="grid-thumb">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="5,3 19,12 5,21"/></svg>
        </div>
        <div class="grid-info">
          <div class="grid-name">${this.escapeHtml(item.title || item.file_name || 'Unknown')}</div>
          <div class="grid-duration">${item.duration ? formatTime(item.duration) : ''}</div>
        </div>
      </div>
    `;
  }

  attachItemListeners(contentEl) {
    const items = contentEl.querySelectorAll('.library-list-item, .library-grid-item');
    items.forEach(el => {
      el.addEventListener('dblclick', () => {
        const path = el.dataset.path;
        if (path) this.playFile(path);
      });

      el.addEventListener('contextmenu', (e) => {
        e.preventDefault();
        const path = el.dataset.path;
        this.showContextMenu(e, path);
      });
    });
  }

  async playFile(path) {
    try {
      await invoke('open_file', { path });
      playerModule.loadCurrentMedia();
      playlistModule.refresh();
    } catch (e) {
      showToast('Could not play file', 'error');
    }
  }

  getFilteredItems() {
    let items = [...this.items];

    // Filter by type
    if (this.filterType === 'video') {
      items = items.filter(i => this.isVideoFile(i.path));
    } else if (this.filterType === 'audio') {
      items = items.filter(i => !this.isVideoFile(i.path));
    }

    // Search filter
    if (this.searchQuery) {
      const q = this.searchQuery.toLowerCase();
      items = items.filter(i =>
        (i.title || '').toLowerCase().includes(q) ||
        (i.file_name || '').toLowerCase().includes(q) ||
        (i.path || '').toLowerCase().includes(q)
      );
    }

    // Sort
    items.sort((a, b) => {
      switch (this.sortBy) {
        case 'name': return (a.title || '').localeCompare(b.title || '');
        case 'duration': return (b.duration || 0) - (a.duration || 0);
        case 'date': return (b.modified || 0) - (a.modified || 0);
        case 'size': return (b.size || 0) - (a.size || 0);
        default: return 0;
      }
    });

    return items;
  }

  showContextMenu(e, path) {
    const menu = document.querySelector('.context-menu');
    if (!menu) return;

    menu.innerHTML = `
      <div class="context-menu-item" data-action="play">Play</div>
      <div class="context-menu-item" data-action="add-playlist">Add to playlist</div>
      <div class="context-menu-separator"></div>
      <div class="context-menu-item" data-action="show-folder">Show in folder</div>
      <div class="context-menu-separator"></div>
      <div class="context-menu-item danger" data-action="remove">Remove from library</div>
    `;

    menu.style.left = e.clientX + 'px';
    menu.style.top = e.clientY + 'px';
    menu.classList.add('open');

    const handleAction = (action) => {
      switch (action) {
        case 'play': this.playFile(path); break;
        case 'add-playlist': invoke('add_to_playlist', { path }); playlistModule.refresh(); break;
        case 'show-folder': window.__TAURI__.shell.open(path.replace(/[^/\\]+$/, '')); break;
        case 'remove': this.removeFromLibrary(path); break;
      }
      menu.classList.remove('open');
    };

    menu.querySelectorAll('.context-menu-item').forEach(item => {
      item.addEventListener('click', () => handleAction(item.dataset.action));
    });

    const closeMenu = (ev) => {
      if (!menu.contains(ev.target)) {
        menu.classList.remove('open');
        document.removeEventListener('click', closeMenu);
      }
    };
    setTimeout(() => document.addEventListener('click', closeMenu), 0);
  }

  async removeFromLibrary(path) {
    this.items = this.items.filter(i => i.path !== path);
    this.renderItems();
  }

  showScanProgress() {
    const progressEl = document.querySelector('.scan-progress');
    if (progressEl) progressEl.classList.remove('hidden');
  }

  hideScanProgress() {
    const progressEl = document.querySelector('.scan-progress');
    if (progressEl) progressEl.classList.add('hidden');
  }

  isVideoFile(path) {
    if (!path) return false;
    const ext = path.split('.').pop().toLowerCase();
    return ['mp4', 'mkv', 'avi', 'webm', 'mov', 'flv', 'wmv', 'm4v', 'ts'].includes(ext);
  }

  escapeHtml(str) {
    const div = document.createElement('div');
    div.textContent = str || '';
    return div.innerHTML;
  }

  escapeAttr(str) {
    return (str || '').replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }
}
