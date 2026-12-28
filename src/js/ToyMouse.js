// ToyMouse.js: while Mimi is chasing, the Windows pointer becomes a little mouse
const SIZE = 48;

// Drawn with the nose at the top left, which is the point that clicks
function mousePixels() {
  const canvas = document.createElement('canvas');
  canvas.width = canvas.height = SIZE;
  const g = canvas.getContext('2d');
  g.translate(2, 2);
  g.rotate(Math.PI / 4);
  g.lineWidth = 2.5;
  g.lineCap = g.lineJoin = 'round';
  g.strokeStyle = '#5A3424';

  const shape = (path, fill) => {
    const p = new Path2D(path);
    if (fill) { g.fillStyle = fill; g.fill(p); }
    g.stroke(p);
  };
  shape('M38 0C50 0 46 14 58 8');                                  // tail
  shape('M0 0C8 -10 26 -14 36 -8C42 -4 42 4 36 8C26 14 8 10 0 0Z', '#B9BDC7');
  shape('M15 -10a6 6 0 1 1 12 0a6 6 0 1 1 -12 0', '#FFAFB9');      // ears
  shape('M15 10a6 6 0 1 1 12 0a6 6 0 1 1 -12 0', '#FFAFB9');
  shape('M9 -3a1.5 1.5 0 1 0 0.1 0', '#3A2016');                   // eyes
  shape('M9 3a1.5 1.5 0 1 0 0.1 0', '#3A2016');
  return Array.from(g.getImageData(0, 0, SIZE, SIZE).data);
}

export class ToyMouse {
  constructor() {
    this.chasing = false;
    this.sent = 0;
  }

  update(x, y, chasing) {
    const invoke = window.__TAURI__?.core?.invoke;
    if (!invoke) return;
    if (!chasing) {
      if (this.chasing) invoke('reset_cursor').catch(console.error);
      this.chasing = false;
      return;
    }
    // Sent again each second, so it comes back after Mimi has been hidden
    if (this.chasing && Date.now() - this.sent < 1000) return;
    this.chasing = true;
    this.sent = Date.now();
    this.pixels ||= mousePixels();
    invoke('set_mouse_cursor', { pixels: this.pixels }).catch(console.error);
  }
}