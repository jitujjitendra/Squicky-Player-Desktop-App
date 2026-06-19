/**
 * Squicky Player Desktop - Recent Files Management
 * Track last 50 played files, display, persist via backend
 */

'use strict';

class RecentFiles {
  constructor() {
    this.files = [];
    this.maxFiles = 50;
    this.container = null;
  }

  init() {
    this.container = document.querySelector('.recent-files-list');
    this.loadRecent();
  }

  async loadRecent() {
    try {
      this.files = await invoke('get_recent_files');
    } catch (e) {
      this.files = [];
    }
    this.render();
  }

  render() {
    if (!this.container) return;

    if (this.files.length === 0) {
      this.container.innerHTML = '<p class="text-muted" style="font-size:11px;padding:8px 12px;">No recent files</p>';
      return;
    }

    this.container.innerHTML = this.files.slice(0, 20).map((file, idx) => `
      <div class="library-list-item recent-item" data-path="${this.escapeAttr(file.path)}" data-index="${idx}">
        <div class="item-icon">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>
          </svg>
        </div>
        <div class="item-info">
          <div class="item-name">${this.escapeHtml(file.title || file.file_name || 'Unknown')}</div>
          <div class="item-meta">${this.formatDate(file.last_played)}</div>
        </div>
        <span class="item-duration">${file.duration ? formatTime(file.duration) : ''}</span>
      </div>
    `).join('');

    // Attach click handlers
    this.container.querySelectorAll('.recent-item').forEach(el => {
      el.addEventListener('dblclick', () => {
        const path = el.dataset.path;
        if (path) this.playFile(path);
      });
    });
  }

  async playFile(path) {
    try {
      await invoke('open_file', { path });
      playerModule.loadCurrentMedia();
      playlistModule.refresh();
    } catch (e) {
      showToast('Could not open file', 'error');
    }
  }

  async clearHistory() {
    try {
      await invoke('clear_recent');
      this.files = [];
      this.render();
      showToast('Recent history cleared', 'success');
    } catch (e) {
      console.error('[Recent] Clear error:', e);
    }
  }

  formatDate(timestamp) {
    if (!timestamp) return '';
    const date = new Date(timestamp * 1000);
    const now = new Date();
    const diff = now.getTime() - date.getTime();
    const minutes = Math.floor(diff / 60000);
    const hours = Math.floor(minutes / 60);
    const days = Math.floor(hours / 24);

    if (minutes < 1) return 'Just now';
    if (minutes < 60) return `${minutes}m ago`;
    if (hours < 24) return `${hours}h ago`;
    if (days < 7) return `${days}d ago`;
    return date.toLocaleDateString();
  }

  escapeHtml(str) {
    const div = document.createElement('div');
    div.textContent = str || '';
    return div.innerHTML;
  }

  escapeAttr(str) {
    return (str || '').replace(/"/g, '&quot;');
  }
}
