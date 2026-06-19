/**
 * Squicky Player Desktop - Chapter/Bookmark Management
 * Create bookmarks, navigate, show markers on progress bar
 */

'use strict';

class ChapterManager {
  constructor() {
    this.bookmarks = {}; // keyed by file path
    this.currentFile = null;
    this.container = null;
  }

  init() {
    this.container = document.querySelector('.chapters-list');
    this.loadBookmarks();

    // Add bookmark button
    const addBtn = document.getElementById('btn-add-bookmark');
    if (addBtn) {
      addBtn.addEventListener('click', () => this.addBookmark());
    }
  }

  getCurrentBookmarks() {
    if (!this.currentFile) return [];
    return this.bookmarks[this.currentFile] || [];
  }

  setCurrentFile(filePath) {
    this.currentFile = filePath;
    this.render();
    this.renderMarkers();
  }

  addBookmark(label) {
    if (!this.currentFile || !AppState.position) return;

    const timestamp = AppState.position;
    const name = label || `Bookmark at ${formatTime(timestamp)}`;

    if (!this.bookmarks[this.currentFile]) {
      this.bookmarks[this.currentFile] = [];
    }

    this.bookmarks[this.currentFile].push({
      time: timestamp,
      label: name,
      id: Date.now()
    });

    // Sort by time
    this.bookmarks[this.currentFile].sort((a, b) => a.time - b.time);

    this.saveBookmarks();
    this.render();
    this.renderMarkers();
    showToast(`Bookmark added at ${formatTime(timestamp)}`, 'success');
  }

  removeBookmark(id) {
    if (!this.currentFile || !this.bookmarks[this.currentFile]) return;

    this.bookmarks[this.currentFile] = this.bookmarks[this.currentFile].filter(b => b.id !== id);
    this.saveBookmarks();
    this.render();
    this.renderMarkers();
  }

  navigateTo(time) {
    if (playerModule) {
      playerModule.seek(time);
    }
  }

  render() {
    if (!this.container) return;

    const marks = this.getCurrentBookmarks();
    if (marks.length === 0) {
      this.container.innerHTML = '<p class="text-muted" style="font-size:11px;padding:8px;">No bookmarks</p>';
      return;
    }

    this.container.innerHTML = marks.map(mark => `
      <div class="chapter-item" data-id="${mark.id}" data-time="${mark.time}">
        <span class="chapter-time">${formatTime(mark.time)}</span>
        <span class="chapter-label">${this.escapeHtml(mark.label)}</span>
        <button class="chapter-remove" data-id="${mark.id}" aria-label="Remove bookmark">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" width="12" height="12"><path d="M18 6L6 18M6 6l12 12"/></svg>
        </button>
      </div>
    `).join('');

    // Click to navigate
    this.container.querySelectorAll('.chapter-item').forEach(el => {
      el.addEventListener('click', (e) => {
        if (e.target.closest('.chapter-remove')) return;
        const time = parseFloat(el.dataset.time);
        this.navigateTo(time);
      });
    });

    // Remove buttons
    this.container.querySelectorAll('.chapter-remove').forEach(btn => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        const id = parseInt(btn.dataset.id);
        this.removeBookmark(id);
      });
    });
  }

  renderMarkers() {
    const progressBar = document.querySelector('.progress-bar');
    if (!progressBar) return;

    // Remove existing markers
    progressBar.querySelectorAll('.chapter-marker').forEach(m => m.remove());

    const marks = this.getCurrentBookmarks();
    const duration = AppState.duration || 0;
    if (duration <= 0) return;

    marks.forEach(mark => {
      const percent = (mark.time / duration) * 100;
      const marker = document.createElement('div');
      marker.className = 'chapter-marker';
      marker.style.left = percent + '%';
      marker.title = `${mark.label} (${formatTime(mark.time)})`;
      progressBar.appendChild(marker);
    });
  }

  saveBookmarks() {
    localStorage.setItem('squicky-bookmarks', JSON.stringify(this.bookmarks));
  }

  loadBookmarks() {
    try {
      const saved = localStorage.getItem('squicky-bookmarks');
      if (saved) this.bookmarks = JSON.parse(saved);
    } catch (e) {
      this.bookmarks = {};
    }
  }

  escapeHtml(str) {
    const div = document.createElement('div');
    div.textContent = str || '';
    return div.innerHTML;
  }
}
