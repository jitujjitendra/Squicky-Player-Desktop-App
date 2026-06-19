/**
 * Squicky Player Desktop - Network Streaming UI
 * URL input, protocol detection, stream history
 */

'use strict';

class StreamingUI {
  constructor() {
    this.history = [];
    this.maxHistory = 20;
    this.dialog = null;
  }

  init() {
    this.dialog = document.getElementById('url-dialog');
    this.loadHistory();
    this.setupEventListeners();
  }

  setupEventListeners() {
    // Open URL button
    const openUrlBtn = document.getElementById('btn-open-url');
    if (openUrlBtn) {
      openUrlBtn.addEventListener('click', () => this.showDialog());
    }

    // Dialog form
    const form = document.getElementById('url-form');
    if (form) {
      form.addEventListener('submit', (e) => {
        e.preventDefault();
        this.handleSubmit();
      });
    }

    // Close dialog
    const closeBtn = document.querySelector('#url-dialog .dialog-close');
    if (closeBtn) {
      closeBtn.addEventListener('click', () => this.hideDialog());
    }

    // Cancel button
    const cancelBtn = document.querySelector('#url-dialog .btn-cancel');
    if (cancelBtn) {
      cancelBtn.addEventListener('click', () => this.hideDialog());
    }

    // Click outside to close
    if (this.dialog) {
      this.dialog.addEventListener('click', (e) => {
        if (e.target === this.dialog) this.hideDialog();
      });
    }
  }

  showDialog() {
    if (this.dialog) {
      this.dialog.classList.add('open');
      const input = document.getElementById('stream-url-input');
      if (input) {
        input.value = '';
        input.focus();
      }
      this.renderHistory();
    }
  }

  hideDialog() {
    if (this.dialog) {
      this.dialog.classList.remove('open');
    }
  }

  async handleSubmit() {
    const input = document.getElementById('stream-url-input');
    if (!input || !input.value.trim()) return;

    const url = input.value.trim();
    const protocol = this.detectProtocol(url);

    showToast(`Opening ${protocol} stream...`, 'info');
    this.hideDialog();

    try {
      const info = await invoke('open_url', { url });
      this.addToHistory(url, protocol);
      playerModule.loadCurrentMedia();
      showToast('Stream opened successfully', 'success');
    } catch (e) {
      console.error('[Streaming] Open URL error:', e);
      showToast(`Failed to open stream: ${e}`, 'error');
    }
  }

  detectProtocol(url) {
    const lower = url.toLowerCase();
    if (lower.startsWith('rtsp://')) return 'RTSP';
    if (lower.includes('.m3u8') || lower.includes('/hls/')) return 'HLS';
    if (lower.includes('.mpd') || lower.includes('/dash/')) return 'DASH';
    if (lower.startsWith('http://') || lower.startsWith('https://')) return 'HTTP';
    return 'Unknown';
  }

  addToHistory(url, protocol) {
    // Remove duplicate if exists
    this.history = this.history.filter(h => h.url !== url);
    // Add to front
    this.history.unshift({
      url,
      protocol,
      timestamp: Date.now()
    });
    // Trim
    if (this.history.length > this.maxHistory) {
      this.history = this.history.slice(0, this.maxHistory);
    }
    this.saveHistory();
  }

  renderHistory() {
    const listEl = document.getElementById('stream-history-list');
    if (!listEl) return;

    if (this.history.length === 0) {
      listEl.innerHTML = '<p class="text-muted" style="font-size:12px;padding:8px;">No recent streams</p>';
      return;
    }

    listEl.innerHTML = this.history.map((item, idx) => `
      <div class="stream-history-item" data-index="${idx}">
        <span class="stream-protocol">${item.protocol}</span>
        <span class="stream-url">${this.escapeHtml(item.url)}</span>
        <button class="stream-remove" data-index="${idx}" aria-label="Remove">&times;</button>
      </div>
    `).join('');

    // Click to fill URL
    listEl.querySelectorAll('.stream-history-item').forEach(el => {
      el.addEventListener('click', (e) => {
        if (e.target.classList.contains('stream-remove')) return;
        const idx = parseInt(el.dataset.index);
        const input = document.getElementById('stream-url-input');
        if (input && this.history[idx]) {
          input.value = this.history[idx].url;
        }
      });
    });

    // Remove buttons
    listEl.querySelectorAll('.stream-remove').forEach(btn => {
      btn.addEventListener('click', (e) => {
        e.stopPropagation();
        const idx = parseInt(btn.dataset.index);
        this.history.splice(idx, 1);
        this.saveHistory();
        this.renderHistory();
      });
    });
  }

  saveHistory() {
    localStorage.setItem('squicky-stream-history', JSON.stringify(this.history));
  }

  loadHistory() {
    try {
      const saved = localStorage.getItem('squicky-stream-history');
      if (saved) this.history = JSON.parse(saved);
    } catch (e) {
      this.history = [];
    }
  }

  escapeHtml(str) {
    const div = document.createElement('div');
    div.textContent = str;
    return div.innerHTML;
  }
}
