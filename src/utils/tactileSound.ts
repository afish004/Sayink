class TactileSoundEngine {
  private ctx: AudioContext | null = null;
  public enabled = true;

  private ensure(): AudioContext | null {
    if (!this.enabled) return null;
    if (!this.ctx) {
      const AC =
        window.AudioContext ||
        (window as unknown as { webkitAudioContext?: typeof AudioContext })
          .webkitAudioContext;
      if (!AC) return null;
      this.ctx = new AC();
    }
    if (this.ctx.state === "suspended") {
      this.ctx.resume().catch(() => {});
    }
    return this.ctx;
  }

  /** Warm porcelain water-drop pop */
  drop(pitch = 1): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    const o = c.createOscillator();
    const g = c.createGain();
    o.type = "sine";
    o.frequency.setValueAtTime(350 * pitch, t);
    o.frequency.exponentialRampToValueAtTime(540 * pitch, t + 0.045);
    o.frequency.exponentialRampToValueAtTime(400 * pitch, t + 0.13);
    g.gain.setValueAtTime(0.001, t);
    g.gain.linearRampToValueAtTime(0.11, t + 0.008);
    g.gain.exponentialRampToValueAtTime(0.0004, t + 0.14);
    o.connect(g);
    g.connect(c.destination);
    o.start(t);
    o.stop(t + 0.15);
  }

  /** Precision mechanical micro-tick */
  tick(): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    const o = c.createOscillator();
    const g = c.createGain();
    o.type = "triangle";
    o.frequency.setValueAtTime(880, t);
    o.frequency.exponentialRampToValueAtTime(240, t + 0.009);
    g.gain.setValueAtTime(0.055, t);
    g.gain.exponentialRampToValueAtTime(0.0008, t + 0.01);
    o.connect(g);
    g.connect(c.destination);
    o.start(t);
    o.stop(t + 0.012);
  }

  /** Leica / B&O rotary dial metallic notch detent */
  detent(ratio = 0.5): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    const baseFreq = 620 + ratio * 420;
    const o = c.createOscillator();
    const g = c.createGain();
    o.type = "triangle";
    o.frequency.setValueAtTime(baseFreq, t);
    o.frequency.exponentialRampToValueAtTime(baseFreq * 0.28, t + 0.008);
    g.gain.setValueAtTime(0.065, t);
    g.gain.exponentialRampToValueAtTime(0.0006, t + 0.011);
    o.connect(g);
    g.connect(c.destination);
    o.start(t);
    o.stop(t + 0.013);
  }

  /** Soft porcelain clink on elastic wall bounce */
  clink(speed = 1): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    const o = c.createOscillator();
    const g = c.createGain();
    o.type = "sine";
    o.frequency.setValueAtTime(680 + Math.min(280, speed * 22), t);
    o.frequency.exponentialRampToValueAtTime(420, t + 0.07);
    g.gain.setValueAtTime(Math.min(0.13, 0.04 + speed * 0.01), t);
    g.gain.exponentialRampToValueAtTime(0.0005, t + 0.08);
    o.connect(g);
    g.connect(c.destination);
    o.start(t);
    o.stop(t + 0.09);
  }

  /** Gentle rose-gold petting purr */
  purr(): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    const o = c.createOscillator();
    const g = c.createGain();
    o.type = "sine";
    o.frequency.setValueAtTime(440, t);
    o.frequency.exponentialRampToValueAtTime(554.37, t + 0.16);
    g.gain.setValueAtTime(0.001, t);
    g.gain.linearRampToValueAtTime(0.055, t + 0.04);
    g.gain.exponentialRampToValueAtTime(0.0004, t + 0.24);
    o.connect(g);
    g.connect(c.destination);
    o.start(t);
    o.stop(t + 0.26);
  }

  /** 4-note celebratory harp arpeggio */
  harp(): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    [523.25, 659.25, 783.99, 1046.5].forEach((f, i) => {
      const o = c.createOscillator();
      const g = c.createGain();
      o.type = "sine";
      o.frequency.setValueAtTime(f, t + i * 0.042);
      g.gain.setValueAtTime(0.0001, t + i * 0.042);
      g.gain.linearRampToValueAtTime(0.06, t + i * 0.042 + 0.01);
      g.gain.exponentialRampToValueAtTime(0.0004, t + i * 0.042 + 0.36);
      o.connect(g);
      g.connect(c.destination);
      o.start(t + i * 0.042);
      o.stop(t + i * 0.042 + 0.4);
    });
  }

  /** Airy Apple-grade crystal chime on text commit / copy */
  chime(): void {
    const c = this.ensure();
    if (!c) return;
    const t = c.currentTime;
    [587.33, 880, 1174.66].forEach((f, i) => {
      const o = c.createOscillator();
      const g = c.createGain();
      o.type = "sine";
      o.frequency.setValueAtTime(f, t + i * 0.022);
      g.gain.setValueAtTime(0.0001, t + i * 0.022);
      g.gain.linearRampToValueAtTime(0.07 / (i + 1), t + i * 0.022 + 0.01);
      g.gain.exponentialRampToValueAtTime(0.0004, t + 0.38);
      o.connect(g);
      g.connect(c.destination);
      o.start(t + i * 0.022);
      o.stop(t + 0.44);
    });
  }
}

export const tactileSound = new TactileSoundEngine();
