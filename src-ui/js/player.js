/**
 * Squicky Player Desktop - Player Controller
 * Handles playback, seeking, volume, speed, fullscreen, PiP, A-B loop
 */

'use strict';

class PlayerController {
  constructor() {
    this.video = null;
    this.isPlaying = false;
    this.position = 0;
    this.duration = 0;
    this.volume = 1.0;
    this.speed = 1.0;
    this.muted = false;
    this.isFullscreen = false;
    this.isPiP = false;
    this.idleTimer = null;
    this.idleTimeout = 3000;
    this.abLoop = { a: null, b: null, enabled: false };
    this.animFrameId = null;
    this.mediaInfo = null;
  }

  init() {
    this.video = document.getElementById('video-player');
    this.container = document.querySelector('.player-container');
    this.progressBar = document.querySelector('.progress-bar');
    this.progressPlayed = document.querySelector('.progress-played');
    this.progressBuffer = document.querySelector('.progress-buffer');
    this.progressHandle = document.querySelector('.progress-handle');
    this.progressTooltip = document.querySelector('.progress-tooltip');
    this.progressContainer = document.querySelector('.progress-container');
    this.timeDisplay = document.querySelector('.time-current');
    this.durationDisplay = document.querySelector('.time-duration');
    this.playBtn = document.querySelector('.btn-play');
    this.volumeSlider = document.querySelector('.volume-slider');
    this.volumeBtn = document.querySelector('.btn-volume');
    this.speedBtn = document.querySelector('.speed-btn');
    this.speedMenu = document.querySelector('.speed-menu');

    this.setupEventListeners();
    this.startUpdateLoop();
    this.resetIdleTimer();
  }

  setupEventListeners() {
    // Play/Pause button
    if (this.playBtn) {
      this.playBtn.addEventListener('click', () => this.togglePlayPause());
    }

    // Video events
    if (this.video) {
      this.video.addEventListener('play', () => this.onPlay());
      this.video.addEventListener('pause', () => this.onPause());
      this.video.addEventListener('ended', () => this.onPlaybackEnded());
      this.video.addEventListener('timeupdate', () => this.onTimeUpdate());
      this.video.addEventListener('loadedmetadata', () => this.onMetadataLoaded());
      this.video.addEventListener('progress', () => this.updateBufferProgress());
      this.video.addEventListener('dblclick', () => this.toggleFullscreen());
      this.video.addEventListener('click', () => this.togglePlayPause());
    }

    // Progress bar interaction
    if (this.progressContainer) {
      this.progressContainer.addEventListener('click', (e) => this.onProgressClick(e));
      this.progressContainer.addEventListener('mousemove', (e) => this.onProgressHover(e));
      this.progressContainer.addEventListener('mouseleave', () => {
        if (this.progressTooltip) this.progressTooltip.style.opacity = '0';
      });

      // Drag seeking
      let isDragging = false;
      this.progressContainer.addEventListener('mousedown', (e) => {
        isDragging = true;
        this.onProgressClick(e);
      });
      document.addEventListener('mousemove', (e) => {
        if (isDragging) this.onProgressDrag(e);
      });
      document.addEventListener('mouseup', () => { isDragging = false; });
    }

    // Volume
    if (this.volumeSlider) {
      this.volumeSlider.addEventListener('input', (e) => {
        this.setVolume(parseFloat(e.target.value) / 100);
      });
    }

    if (this.volumeBtn) {
      this.volumeBtn.addEventListener('click', () => this.toggleMute());
    }

    // Speed control
    if (this.speedBtn) {
      this.speedBtn.addEventListener('click', () => {
        this.speedMenu.classList.toggle('open');
      });
    }

    if (this.speedMenu) {
      this.speedMenu.querySelectorAll('.speed-option').forEach(opt => {
        opt.addEventListener('click', () => {
          const speed = parseFloat(opt.dataset.speed);
          this.setSpeed(speed);
          this.speedMenu.classList.remove('open');
        });
      });
    }

    // Fullscreen button
    const fullscreenBtn = document.querySelector('.btn-fullscreen');
    if (fullscreenBtn) {
      fullscreenBtn.addEventListener('click', () => this.toggleFullscreen());
    }

    // PiP button
    const pipBtn = document.querySelector('.btn-pip');
    if (pipBtn) {
      pipBtn.addEventListener('click', () => this.togglePiP());
    }

    // Subtitle toggle
    const subtitleBtn = document.querySelector('.btn-subtitle');
    if (subtitleBtn) {
      subtitleBtn.addEventListener('click', () => {
        if (subtitlesModule) subtitlesModule.toggle();
      });
    }

    // Idle detection for controls auto-hide
    if (this.container) {
      this.container.addEventListener('mousemove', () => this.resetIdleTimer());
      this.container.addEventListener('mousedown', () => this.resetIdleTimer());
    }

    // Close speed menu on outside click
    document.addEventListener('click', (e) => {
      if (this.speedMenu && !e.target.closest('.speed-control')) {
        this.speedMenu.classList.remove('open');
      }
    });
  }

  // Playback Control
  async togglePlayPause() {
    try {
      if (this.isPlaying) {
        await invoke('pause');
      } else {
        await invoke('play');
      }
    } catch (e) {
      console.error('[Player] Toggle play/pause error:', e);
    }

    // Also control the local video element
    if (this.video) {
      if (this.video.paused) {
        this.video.play().catch(() => {});
      } else {
        this.video.pause();
      }
    }
  }

  async play() {
    try {
      await invoke('play');
      if (this.video) this.video.play().catch(() => {});
    } catch (e) {
      console.error('[Player] Play error:', e);
    }
  }

  async pause() {
    try {
      await invoke('pause');
      if (this.video) this.video.pause();
    } catch (e) {
      console.error('[Player] Pause error:', e);
    }
  }

  async stop() {
    try {
      await invoke('stop');
      if (this.video) {
        this.video.pause();
        this.video.currentTime = 0;
        this.video.src = '';
      }
      this.isPlaying = false;
      this.position = 0;
      this.duration = 0;
      this.updateUI();
    } catch (e) {
      console.error('[Player] Stop error:', e);
    }
  }

  // Seeking
  async seek(position) {
    try {
      await invoke('seek', { position });
      if (this.video) this.video.currentTime = position;
      this.position = position;
      this.updateProgressBar();
    } catch (e) {
      console.error('[Player] Seek error:', e);
    }
  }

  async seekRelative(offset) {
    const newPos = Math.max(0, Math.min(this.duration, this.position + offset));
    await this.seek(newPos);
  }

  // Volume
  async setVolume(vol) {
    this.volume = Math.max(0, Math.min(1, vol));
    this.muted = false;
    try {
      await invoke('set_volume', { volume: this.volume });
    } catch (e) {
      console.error('[Player] Set volume error:', e);
    }
    if (this.video) this.video.volume = this.volume;
    if (this.volumeSlider) this.volumeSlider.value = this.volume * 100;
    this.updateVolumeIcon();
    AppState.volume = this.volume;
    AppState.muted = false;
  }

  async toggleMute() {
    this.muted = !this.muted;
    try {
      await invoke('set_volume', { volume: this.muted ? 0 : this.volume });
    } catch (e) {
      console.error('[Player] Toggle mute error:', e);
    }
    if (this.video) this.video.muted = this.muted;
    this.updateVolumeIcon();
    AppState.muted = this.muted;
  }

  // Speed
  async setSpeed(speed) {
    this.speed = Math.max(0.25, Math.min(4, speed));
    try {
      await invoke('set_speed', { speed: this.speed });
    } catch (e) {
      console.error('[Player] Set speed error:', e);
    }
    if (this.video) this.video.playbackRate = this.speed;
    if (this.speedBtn) this.speedBtn.textContent = this.speed + 'x';

    // Update active state in menu
    if (this.speedMenu) {
      this.speedMenu.querySelectorAll('.speed-option').forEach(opt => {
        opt.classList.toggle('active', parseFloat(opt.dataset.speed) === this.speed);
      });
    }
    AppState.speed = this.speed;
  }

  // Fullscreen
  async toggleFullscreen() {
    const appWindow = window.__TAURI__.window.appWindow;
    try {
      this.isFullscreen = !this.isFullscreen;
      await appWindow.setFullscreen(this.isFullscreen);
      document.querySelector('.app').classList.toggle('fullscreen', this.isFullscreen);
    } catch (e) {
      // Fallback to document fullscreen API
      if (!document.fullscreenElement) {
        document.documentElement.requestFullscreen();
        this.isFullscreen = true;
      } else {
        document.exitFullscreen();
        this.isFullscreen = false;
      }
    }
    AppState.isFullscreen = this.isFullscreen;
  }

  // Picture-in-Picture
  async togglePiP() {
    try {
      this.isPiP = await invoke('toggle_pip');
    } catch (e) {
      // Fallback: use browser PiP if available
      if (this.video) {
        if (document.pictureInPictureElement) {
          document.exitPictureInPicture();
          this.isPiP = false;
        } else if (this.video.requestPictureInPicture) {
          await this.video.requestPictureInPicture();
          this.isPiP = true;
        }
      }
    }
  }

  // Frame-by-frame
  async nextFrame() {
    try {
      await invoke('next_frame');
      // Approximate: advance by one frame (1/30 sec)
      if (this.video) {
        this.video.currentTime += 1 / 30;
      }
    } catch (e) {
      console.error('[Player] Next frame error:', e);
    }
  }

  async prevFrame() {
    try {
      await invoke('prev_frame');
      if (this.video) {
        this.video.currentTime -= 1 / 30;
      }
    } catch (e) {
      console.error('[Player] Prev frame error:', e);
    }
  }

  // A-B Loop
  async setLoopA() {
    this.abLoop.a = this.position;
    showToast(`Loop point A set at ${formatTime(this.abLoop.a)}`, 'info');
    if (this.abLoop.a !== null && this.abLoop.b !== null) {
      await this.enableABLoop();
    }
  }

  async setLoopB() {
    this.abLoop.b = this.position;
    showToast(`Loop point B set at ${formatTime(this.abLoop.b)}`, 'info');
    if (this.abLoop.a !== null && this.abLoop.b !== null) {
      await this.enableABLoop();
    }
  }

  async enableABLoop() {
    if (this.abLoop.a !== null && this.abLoop.b !== null) {
      this.abLoop.enabled = true;
      try {
        await invoke('set_ab_loop', { pointA: this.abLoop.a, pointB: this.abLoop.b });
      } catch (e) {
        console.error('[Player] Set A-B loop error:', e);
      }
      showToast('A-B Loop enabled', 'success');
    }
  }

  async clearABLoop() {
    this.abLoop = { a: null, b: null, enabled: false };
    try {
      await invoke('clear_ab_loop');
    } catch (e) {
      console.error('[Player] Clear A-B loop error:', e);
    }
    showToast('A-B Loop cleared', 'info');
  }

  // Progress bar interaction
  onProgressClick(e) {
    const rect = this.progressContainer.getBoundingClientRect();
    const percent = (e.clientX - rect.left) / rect.width;
    const seekTime = percent * this.duration;
    this.seek(seekTime);
  }

  onProgressDrag(e) {
    const rect = this.progressContainer.getBoundingClientRect();
    const percent = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const seekTime = percent * this.duration;
    this.seek(seekTime);
  }

  onProgressHover(e) {
    if (!this.duration || !this.progressTooltip) return;
    const rect = this.progressContainer.getBoundingClientRect();
    const percent = (e.clientX - rect.left) / rect.width;
    const time = percent * this.duration;
    this.progressTooltip.textContent = formatTime(time);
    this.progressTooltip.style.left = (e.clientX - rect.left) + 'px';
    this.progressTooltip.style.opacity = '1';
  }

  // Update loop
  startUpdateLoop() {
    const update = () => {
      if (this.video && !this.video.paused) {
        this.position = this.video.currentTime;
        this.updateProgressBar();
        this.updateTimeDisplay();

        // A-B loop enforcement
        if (this.abLoop.enabled && this.abLoop.b !== null) {
          if (this.position >= this.abLoop.b) {
            this.video.currentTime = this.abLoop.a;
            this.position = this.abLoop.a;
          }
        }
      }
      this.animFrameId = requestAnimationFrame(update);
    };
    this.animFrameId = requestAnimationFrame(update);
  }

  updateProgressBar() {
    if (!this.duration || !this.progressPlayed) return;
    const percent = (this.position / this.duration) * 100;
    this.progressPlayed.style.width = percent + '%';
    if (this.progressHandle) {
      this.progressHandle.style.left = percent + '%';
    }
  }

  updateBufferProgress() {
    if (!this.video || !this.progressBuffer || !this.duration) return;
    if (this.video.buffered.length > 0) {
      const buffered = this.video.buffered.end(this.video.buffered.length - 1);
      const percent = (buffered / this.duration) * 100;
      this.progressBuffer.style.width = percent + '%';
    }
  }

  updateTimeDisplay() {
    if (this.timeDisplay) {
      this.timeDisplay.textContent = formatTime(this.position);
    }
    if (this.durationDisplay) {
      this.durationDisplay.textContent = formatTime(this.duration);
    }
  }

  updateVolumeIcon() {
    if (!this.volumeBtn) return;
    let icon;
    if (this.muted || this.volume === 0) {
      icon = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M11 5L6 9H2v6h4l5 4V5z"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/></svg>';
    } else if (this.volume < 0.5) {
      icon = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M15.54 8.46a5 5 0 010 7.07"/></svg>';
    } else {
      icon = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M19.07 4.93a10 10 0 010 14.14M15.54 8.46a5 5 0 010 7.07"/></svg>';
    }
    this.volumeBtn.innerHTML = icon;
  }

  updateUI() {
    this.updateProgressBar();
    this.updateTimeDisplay();
    this.updateVolumeIcon();
    this.updatePlayButton();
  }

  updatePlayButton() {
    if (!this.playBtn) return;
    if (this.isPlaying) {
      this.playBtn.innerHTML = '<svg viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/></svg>';
      this.playBtn.setAttribute('aria-label', 'Pause');
    } else {
      this.playBtn.innerHTML = '<svg viewBox="0 0 24 24" fill="currentColor"><polygon points="5,3 19,12 5,21"/></svg>';
      this.playBtn.setAttribute('aria-label', 'Play');
    }
  }

  // Idle timer for control auto-hide
  resetIdleTimer() {
    if (this.container) {
      this.container.classList.remove('idle');
    }
    clearTimeout(this.idleTimer);
    if (this.isPlaying) {
      this.idleTimer = setTimeout(() => {
        if (this.container && this.isPlaying) {
          this.container.classList.add('idle');
        }
      }, this.idleTimeout);
    }
  }

  // Event handlers
  onPlay() {
    this.isPlaying = true;
    AppState.isPlaying = true;
    this.updatePlayButton();
    this.container.classList.remove('paused');
    this.resetIdleTimer();
  }

  onPause() {
    this.isPlaying = false;
    AppState.isPlaying = false;
    this.updatePlayButton();
    this.container.classList.add('paused');
  }

  onPlaybackEnded() {
    this.isPlaying = false;
    AppState.isPlaying = false;
    this.updatePlayButton();
    this.container.classList.add('paused');
  }

  onTimeUpdate() {
    this.position = this.video ? this.video.currentTime : 0;
    AppState.position = this.position;
  }

  onMetadataLoaded() {
    if (this.video) {
      this.duration = this.video.duration;
      AppState.duration = this.duration;
    }
    this.updateTimeDisplay();
  }

  onMediaLoaded(info) {
    if (info) {
      this.mediaInfo = info;
      this.duration = info.duration || 0;
      AppState.duration = this.duration;
      AppState.currentFile = info.file_name || null;
      this.updateTimeDisplay();

      // Show visualizer for audio-only files
      if (info.is_audio_only && visualizerModule) {
        visualizerModule.show();
      } else if (visualizerModule) {
        visualizerModule.hide();
      }
    }
  }

  async loadCurrentMedia() {
    try {
      const info = await invoke('get_video_info');
      if (info) {
        this.onMediaLoaded(info);
      }
    } catch (e) {
      console.warn('[Player] Could not get media info:', e);
    }
  }

  // Media Session
  setupMediaSession() {
    if ('mediaSession' in navigator) {
      navigator.mediaSession.setActionHandler('play', () => this.play());
      navigator.mediaSession.setActionHandler('pause', () => this.pause());
      navigator.mediaSession.setActionHandler('previoustrack', () => playlistModule.playPrevious());
      navigator.mediaSession.setActionHandler('nexttrack', () => playlistModule.playNext());
      navigator.mediaSession.setActionHandler('seekto', (details) => {
        if (details.seekTime) this.seek(details.seekTime);
      });
    }
  }
}
