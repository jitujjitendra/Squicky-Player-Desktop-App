/**
 * Squicky Player Desktop - Drag and Drop Handler
 * Handle Tauri file-drop events and HTML5 drag for playlist reorder
 */

'use strict';

class DragDropHandler {
  constructor() {
    this.overlay = null;
    this.acceptedExtensions = [
      'mp4', 'mkv', 'avi', 'webm', 'mov', 'flv', 'wmv', 'm4v', 'ts',
      'mp3', 'flac', 'wav', 'ogg', 'aac', 'm4a', 'wma', 'opus', 'ape',
      'm3u8', 'm3u', 'pls'
    ];
  }

  init() {
    this.overlay = document.querySelector('.drag-overlay');
    this.setupHTML5DragDrop();
  }

  setupHTML5DragDrop() {
    // Also handle native browser drag events as a fallback
    document.addEventListener('dragover', (e) => {
      e.preventDefault();
      e.dataTransfer.dropEffect = 'copy';
      this.showDropZone();
    });

    document.addEventListener('dragleave', (e) => {
      // Only hide if leaving the window
      if (e.relatedTarget === null || !document.contains(e.relatedTarget)) {
        this.hideDropZone();
      }
    });

    document.addEventListener('drop', (e) => {
      e.preventDefault();
      this.hideDropZone();

      const files = e.dataTransfer.files;
      if (files && files.length > 0) {
        const paths = [];
        for (let i = 0; i < files.length; i++) {
          if (files[i].path) {
            paths.push(files[i].path);
          }
        }
        if (paths.length > 0) {
          this.handleFileDrop(paths);
        }
      }
    });
  }

  async handleFileDrop(files) {
    // Filter to accepted media files
    const mediaFiles = files.filter(f => {
      const ext = f.split('.').pop().toLowerCase();
      return this.acceptedExtensions.includes(ext);
    });

    if (mediaFiles.length === 0) {
      showToast('No supported media files found', 'warning');
      return;
    }

    // Check if it is a playlist file
    const playlists = mediaFiles.filter(f => {
      const ext = f.split('.').pop().toLowerCase();
      return ['m3u8', 'm3u', 'pls'].includes(ext);
    });

    if (playlists.length > 0) {
      // Load the first playlist
      try {
        await invoke('load_playlist', { path: playlists[0] });
        playlistModule.refresh();
        showToast('Playlist loaded', 'success');
      } catch (e) {
        showToast('Failed to load playlist', 'error');
      }
      return;
    }

    // Regular media files
    try {
      await invoke('open_files', { paths: mediaFiles });
      playlistModule.refresh();
      playerModule.loadCurrentMedia();
      showToast(`Added ${mediaFiles.length} file(s)`, 'success');
    } catch (e) {
      console.error('[DragDrop] Handle files error:', e);
      showToast('Failed to open files', 'error');
    }
  }

  showDropZone() {
    if (this.overlay) {
      this.overlay.classList.add('active');
    }
  }

  hideDropZone() {
    if (this.overlay) {
      this.overlay.classList.remove('active');
    }
  }
}
