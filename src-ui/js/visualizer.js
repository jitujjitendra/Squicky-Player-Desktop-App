/**
 * Squicky Player Desktop - Audio Visualization
 * Canvas-based frequency bars, waveform, circular spectrum
 */

'use strict';

class AudioVisualizer {
  constructor() {
    this.canvas = null;
    this.ctx = null;
    this.container = null;
    this.mode = 'bars'; // bars, waveform, circular
    this.modes = ['bars', 'waveform', 'circular'];
    this.isActive = false;
    this.animFrameId = null;
    this.data = new Array(64).fill(0);
    this.smoothData = new Array(64).fill(0);
    this.pollInterval = null;
  }

  init() {
    this.container = document.querySelector('.visualizer-container');
    this.canvas = document.getElementById('visualizer-canvas');
    if (this.canvas) {
      this.ctx = this.canvas.getContext('2d');
    }

    // Mode button
    const modeBtn = document.querySelector('.visualizer-mode-btn');
    if (modeBtn) {
      modeBtn.addEventListener('click', () => this.cycleMode());
    }

    this.resize();
  }

  show() {
    if (this.container) {
      this.container.classList.add('active');
      this.container.setAttribute('data-mode', this.mode);
    }
    this.isActive = true;
    this.startPolling();
    this.startAnimation();
  }

  hide() {
    if (this.container) {
      this.container.classList.remove('active');
    }
    this.isActive = false;
    this.stopPolling();
    this.stopAnimation();
  }

  resize() {
    if (!this.canvas || !this.container) return;
    const rect = this.container.getBoundingClientRect();
    this.canvas.width = rect.width * window.devicePixelRatio;
    this.canvas.height = rect.height * window.devicePixelRatio;
    this.canvas.style.width = rect.width + 'px';
    this.canvas.style.height = rect.height + 'px';
    if (this.ctx) {
      this.ctx.scale(window.devicePixelRatio, window.devicePixelRatio);
    }
  }

  cycleMode() {
    const idx = this.modes.indexOf(this.mode);
    this.mode = this.modes[(idx + 1) % this.modes.length];
    if (this.container) {
      this.container.setAttribute('data-mode', this.mode);
    }
    showToast(`Visualizer: ${this.mode}`, 'info');
  }

  startPolling() {
    this.pollInterval = setInterval(async () => {
      try {
        const newData = await invoke('get_visualization_data');
        if (newData && newData.length > 0) {
          this.data = newData;
        }
      } catch (e) {
        // Generate synthetic data for preview
        this.data = this.data.map((val, i) => {
          const target = AppState.isPlaying ? Math.random() * 0.8 : 0;
          return val + (target - val) * 0.3;
        });
      }
    }, 50); // 20fps data polling
  }

  stopPolling() {
    if (this.pollInterval) {
      clearInterval(this.pollInterval);
      this.pollInterval = null;
    }
  }

  startAnimation() {
    const animate = () => {
      if (!this.isActive) return;
      this.draw();
      this.animFrameId = requestAnimationFrame(animate);
    };
    this.animFrameId = requestAnimationFrame(animate);
  }

  stopAnimation() {
    if (this.animFrameId) {
      cancelAnimationFrame(this.animFrameId);
      this.animFrameId = null;
    }
  }

  draw() {
    if (!this.ctx || !this.canvas) return;

    const width = this.canvas.width / window.devicePixelRatio;
    const height = this.canvas.height / window.devicePixelRatio;

    this.ctx.clearRect(0, 0, width, height);

    // Smooth the data
    for (let i = 0; i < this.data.length; i++) {
      this.smoothData[i] += (this.data[i] - this.smoothData[i]) * 0.2;
    }

    // Get theme color
    const brandColor = getComputedStyle(document.documentElement).getPropertyValue('--brand-primary').trim() || '#ff3446';

    switch (this.mode) {
      case 'bars': this.drawBars(width, height, brandColor); break;
      case 'waveform': this.drawWaveform(width, height, brandColor); break;
      case 'circular': this.drawCircular(width, height, brandColor); break;
    }
  }

  drawBars(width, height, color) {
    const barCount = Math.min(this.smoothData.length, 64);
    const barWidth = (width / barCount) * 0.7;
    const gap = (width / barCount) * 0.3;

    for (let i = 0; i < barCount; i++) {
      const value = this.smoothData[i] || 0;
      const barHeight = value * height * 0.8;
      const x = i * (barWidth + gap) + gap / 2;
      const y = height - barHeight;

      // Gradient for each bar
      const gradient = this.ctx.createLinearGradient(x, y, x, height);
      gradient.addColorStop(0, color);
      gradient.addColorStop(1, this.adjustAlpha(color, 0.3));

      this.ctx.fillStyle = gradient;
      this.ctx.beginPath();
      this.ctx.roundRect(x, y, barWidth, barHeight, 2);
      this.ctx.fill();
    }
  }

  drawWaveform(width, height, color) {
    const centerY = height / 2;
    const points = this.smoothData.length;

    this.ctx.strokeStyle = color;
    this.ctx.lineWidth = 2;
    this.ctx.beginPath();

    for (let i = 0; i < points; i++) {
      const x = (i / points) * width;
      const amplitude = (this.smoothData[i] || 0) * height * 0.4;
      const y = centerY + amplitude * Math.sin(i * 0.5);

      if (i === 0) {
        this.ctx.moveTo(x, y);
      } else {
        this.ctx.lineTo(x, y);
      }
    }

    this.ctx.stroke();

    // Mirror waveform
    this.ctx.strokeStyle = this.adjustAlpha(color, 0.4);
    this.ctx.beginPath();

    for (let i = 0; i < points; i++) {
      const x = (i / points) * width;
      const amplitude = (this.smoothData[i] || 0) * height * 0.4;
      const y = centerY - amplitude * Math.sin(i * 0.5);

      if (i === 0) {
        this.ctx.moveTo(x, y);
      } else {
        this.ctx.lineTo(x, y);
      }
    }

    this.ctx.stroke();
  }

  drawCircular(width, height, color) {
    const centerX = width / 2;
    const centerY = height / 2;
    const radius = Math.min(width, height) * 0.25;
    const points = this.smoothData.length;

    this.ctx.strokeStyle = color;
    this.ctx.lineWidth = 2;
    this.ctx.beginPath();

    for (let i = 0; i <= points; i++) {
      const angle = (i / points) * Math.PI * 2 - Math.PI / 2;
      const value = this.smoothData[i % points] || 0;
      const r = radius + value * radius * 0.8;
      const x = centerX + Math.cos(angle) * r;
      const y = centerY + Math.sin(angle) * r;

      if (i === 0) {
        this.ctx.moveTo(x, y);
      } else {
        this.ctx.lineTo(x, y);
      }
    }

    this.ctx.closePath();
    this.ctx.stroke();

    // Inner circle
    this.ctx.strokeStyle = this.adjustAlpha(color, 0.3);
    this.ctx.lineWidth = 1;
    this.ctx.beginPath();
    this.ctx.arc(centerX, centerY, radius * 0.5, 0, Math.PI * 2);
    this.ctx.stroke();

    // Outer glow
    const gradient = this.ctx.createRadialGradient(centerX, centerY, radius, centerX, centerY, radius * 2);
    gradient.addColorStop(0, this.adjustAlpha(color, 0.1));
    gradient.addColorStop(1, 'transparent');
    this.ctx.fillStyle = gradient;
    this.ctx.fillRect(0, 0, width, height);
  }

  adjustAlpha(color, alpha) {
    // Simple hex to rgba conversion
    if (color.startsWith('#')) {
      const r = parseInt(color.slice(1, 3), 16);
      const g = parseInt(color.slice(3, 5), 16);
      const b = parseInt(color.slice(5, 7), 16);
      return `rgba(${r}, ${g}, ${b}, ${alpha})`;
    }
    return color;
  }
}
