"use strict";
// A/B playback of the original ("before") and the mastered track ("after") with Web Audio. Both run on one
// audio clock, so switching keeps the position exactly; an <audio> element only guesses its position.

const START_S = 0.02; // head start for scheduling a sound
const IDLE_MS = 5 * 60 * 1000; // the audio device stays open this long after a pause

// Event "change": playing, loading, side or the sources changed. Positions are read with position().
class Player extends EventTarget {
  playing = false;
  loading = false;
  side = "before";
  #fetch;
  #sync = true;
  #sources = {}; // side -> { path, duration, buffer: Promise<AudioBuffer> | undefined }
  #pos = { before: 0, after: 0 }; // seconds, while the side is not sounding
  #gains = { before: 1, after: 1 };
  #ctx = null;
  #run = null; // what is sounding: { side, from, at, src, gain }
  #request = 0; // only the newest play() may start a sound
  #idle = 0;

  // `fetchPcm(path)` returns what the `pcm` command does: u32 rate, channels and frames, then i16 planes.
  constructor(fetchPcm) {
    super();
    this.#fetch = fetchPcm;
  }

  // Stop, and use other files. `after` is null while there is no master. An unchanged original keeps its audio
  // and position.
  open(before, after) {
    this.pause();
    const same = before && this.#sources.before?.path === before.path;
    this.#sources = { before: same ? this.#sources.before : before && { ...before }, after: after && { ...after } };
    this.#pos = { before: same ? this.#pos.before : 0, after: same && this.#sync ? this.#pos.before : 0 };
    if (!after) this.side = "before";
    this.#emit();
  }

  has(side) { return !!this.#sources[side]; }
  duration(side) { return this.#sources[side]?.duration ?? 0; }
  get sync() { return this.#sync; }

  // With sync on, both sides share one position; otherwise each keeps its own. Either way both start from
  // the position of the chosen side.
  set sync(on) {
    const at = this.position(this.side);
    this.#pos = { before: at, after: at };
    this.#sync = on;
    this.#emit();
  }

  position(side) {
    const r = this.#run;
    if (!r || (!this.#sync && r.side !== side)) return Math.min(this.#pos[side], this.duration(side));
    // What is heard now, not what was handed to the device.
    return Math.min(this.duration(side), this.#scheduled(this.#ctx.currentTime - (this.#ctx.outputLatency || 0)));
  }

  // Linear gain per side, also while playing.
  setGains(gains) {
    this.#gains = gains;
    if (this.#run) this.#run.gain.gain.setTargetAtTime(gains[this.#run.side], this.#ctx.currentTime, 0.01);
  }

  // Play `side`, from `at` seconds or from its position. The old sound goes on until the new one is ready.
  async play(side = this.side, at = null) {
    if (!this.has(side)) return;
    const request = ++this.#request;
    // Opened here, inside the click: browsers refuse sound without one.
    this.#ctx ??= new AudioContext();
    clearTimeout(this.#idle);
    const ready = this.#ctx.resume();
    const source = this.#sources[side];
    this.side = side;
    this.loading = true;
    this.#emit();
    let buffer;
    try {
      source.buffer ??= this.#decode(source.path);
      [buffer] = await Promise.all([source.buffer, ready]);
    } catch (e) {
      source.buffer = undefined;
      if (request !== this.#request) return;
      this.pause();
      throw e;
    }
    if (request !== this.#request) return;
    const start = this.#ctx.currentTime + START_S;
    const shared = this.#run && (this.#sync || this.#run.side === side);
    let from = at ?? (shared ? this.#scheduled(start) : this.#pos[side]);
    if (from >= buffer.duration - 0.01) from = 0;
    this.#stop(start);
    this.#set(side, from);
    const gain = this.#ctx.createGain();
    gain.gain.value = 0;
    gain.gain.setTargetAtTime(this.#gains[side], start, 0.003);
    gain.connect(this.#ctx.destination);
    const src = this.#ctx.createBufferSource();
    src.buffer = buffer;
    src.connect(gain);
    const run = { side, from, at: start, src, gain };
    src.onended = () => {
      if (this.#run !== run) return;
      this.#run = null;
      this.#set(side, 0);
      this.pause();
    };
    src.start(start, from);
    this.#run = run;
    this.playing = true;
    this.loading = false;
    this.#emit();
  }

  pause() {
    this.#request++;
    if (this.#run) this.#stop(this.#ctx.currentTime);
    this.playing = this.loading = false;
    clearTimeout(this.#idle);
    this.#idle = setTimeout(() => this.#ctx?.suspend(), IDLE_MS);
    this.#emit();
  }

  // Choose the side to hear; while playing, the sound moves over to it.
  select(side) {
    if (!this.has(side)) return Promise.resolve();
    if (this.playing || this.loading) return this.play(side);
    this.side = side;
    this.#emit();
    return Promise.resolve();
  }

  // Move the position without starting or stopping the sound.
  seek(side, at) {
    if (this.playing && (this.#sync || side === this.side)) return this.play(this.side, at);
    this.#set(side, at);
    this.#emit();
    return Promise.resolve();
  }

  #emit() { this.dispatchEvent(new Event("change")); }

  #set(side, at) {
    if (this.#sync) this.#pos = { before: at, after: at };
    else this.#pos[side] = at;
  }

  // Position in the track of the sound scheduled for audio clock time `t`.
  #scheduled(t) { return this.#run.from + Math.max(0, t - this.#run.at); }

  #stop(at) {
    const run = this.#run;
    if (!run) return;
    this.#set(run.side, this.position(run.side));
    this.#run = null;
    // A few milliseconds of fade, or stopping would click.
    run.gain.gain.cancelScheduledValues(at);
    run.gain.gain.setTargetAtTime(0, at, 0.003);
    run.src.stop(at + 0.02);
  }

  async #decode(path) {
    const raw = await this.#fetch(path);
    const bytes = raw instanceof ArrayBuffer ? raw : new Uint8Array(raw).buffer;
    const [rate, channels, frames] = new Uint32Array(bytes, 0, 3);
    // Files with another rate than the device are resampled by Web Audio.
    const buffer = this.#ctx.createBuffer(channels, frames, rate);
    for (let c = 0; c < channels; c++) {
      const pcm = new Int16Array(bytes, 12 + c * frames * 2, frames);
      const out = buffer.getChannelData(c);
      for (let i = 0; i < frames; i++) out[i] = pcm[i] / 32768;
    }
    return buffer;
  }
}
