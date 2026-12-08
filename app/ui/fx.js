// The mark, the chained crest of the lock screen, and the sound of the chains.
// Nothing here is loaded from a file: the drawing is SVG, the sound is synthesized.

const APP = 'FoxLocker';

// A fox with a key in its mouth. Geometry from design/logo.py.
const MARK = (size) => `<svg class="mark" width="${size}" height="${size}" viewBox="170 68 660 660" aria-hidden="true">
<polygon class="fox-head" points="592,262 735,104 726,300 766,398 698,448 500,692 302,448 234,398 274,300 265,104 408,262" fill="var(--fox)"/>
<g class="fox-eyes" fill="var(--seal)"><polygon points="547.1,389.8 601.1,386.1 644.9,354.2 592.9,363.5"/><polygon points="452.9,389.8 398.9,386.1 355.1,354.2 407.1,363.5"/></g>
<g fill="var(--mark-gap, var(--bg))" stroke="var(--mark-gap, var(--bg))" stroke-width="20" stroke-linejoin="round"><rect x="266" y="582" width="540" height="32"/><circle cx="266" cy="598" r="70"/></g>
<g class="fox-key" fill="var(--seal)"><circle cx="266" cy="598" r="51.5" fill="none" stroke="var(--seal)" stroke-width="37"/><rect x="330" y="582" width="476" height="32"/><rect x="770" y="598" width="36" height="84"/><rect x="712" y="598" width="36" height="60"/><rect x="358" y="573" width="11" height="50"/><rect x="382" y="573" width="11" height="50"/></g>
</svg>`;

// The crest: the mark inside two rings of chain. Each link sits at the centre
// and is carried to its place by CSS (--a, --r), so the rings can turn and the
// links can fly off when the vault opens.
const CREST = (() => {
  const ring = (cls, radius, pairs, long, wide) => {
    let links = '';
    const n = pairs * 2;
    for (let i = 0; i < n; i++) {
      const angle = (360 / n) * i;
      const shape = i % 2
        ? `<rect x="${-long * 0.36}" y="-2.6" width="${long * 0.72}" height="5.2" rx="2.6" class="edge"/>`
        : `<rect x="${-long / 2}" y="${-wide / 2}" width="${long}" height="${wide}" rx="${wide / 2}" class="face"/>`;
      links += `<g class="lk" style="--a:${angle.toFixed(2)}deg;--r:${radius}px;--d:${(i * 7) % 90}ms">${shape}</g>`;
    }
    return `<g class="ring ${cls}">${links}</g>`;
  };
  const chains = `<svg class="chains" viewBox="-150 -150 300 300" aria-hidden="true">${ring('outer', 128, 15, 30, 15)}${ring('inner', 101, 12, 29, 14)}</svg>`;
  return () => `<div class="crest">${chains}${MARK(132)}</div>`;
})();

const FX = (() => {
  let live;

  function context() {
    live = live || new (window.AudioContext || window.webkitAudioContext)();
    if (live.state === 'suspended') live.resume();
    return live;
  }

  function noiseBuffer(ctx, seconds) {
    const buffer = ctx.createBuffer(1, Math.ceil(ctx.sampleRate * seconds), ctx.sampleRate);
    const data = buffer.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;
    return buffer;
  }

  // One link hitting another: a few inharmonic partials and a click.
  function clink(ctx, out, noise, at, level, pitch) {
    const pan = ctx.createStereoPanner ? ctx.createStereoPanner() : ctx.createGain();
    if (pan.pan) pan.pan.value = Math.random() * 1.4 - 0.7;
    pan.connect(out);
    const decay = 0.05 + Math.random() * 0.11;
    [1, 1.47, 2.09, 2.83].forEach((ratio, k) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = 'sine';
      osc.frequency.value = pitch * ratio * (1 + (Math.random() - 0.5) * 0.02);
      gain.gain.setValueAtTime(0.0001, at);
      gain.gain.exponentialRampToValueAtTime(level / (k + 1.4), at + 0.002);
      gain.gain.exponentialRampToValueAtTime(0.0001, at + decay / (1 + k * 0.25));
      osc.connect(gain).connect(pan);
      osc.start(at);
      osc.stop(at + decay + 0.02);
    });
    const click = ctx.createBufferSource();
    const high = ctx.createBiquadFilter();
    const gain = ctx.createGain();
    click.buffer = noise;
    high.type = 'highpass';
    high.frequency.value = 2600;
    gain.gain.setValueAtTime(level * 0.9, at);
    gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.022);
    click.connect(high).connect(gain).connect(pan);
    click.start(at, Math.random() * 0.5, 0.03);
  }

  // Chains dragged off a steel door, faster and faster, then the bolt gives.
  // `ctx` may be an OfflineAudioContext, which is how the sound is checked.
  function chains(ctx, start, seconds) {
    const out = ctx.createGain();
    const squash = ctx.createDynamicsCompressor();
    out.gain.value = 0.5;
    out.connect(squash).connect(ctx.destination);
    const noise = noiseBuffer(ctx, 1.5);

    // the drag: grainy noise through a metal-sounding band
    const drag = ctx.createBufferSource();
    const band = ctx.createBiquadFilter();
    const body = ctx.createBiquadFilter();
    const dragGain = ctx.createGain();
    drag.buffer = noise;
    drag.loop = true;
    band.type = 'bandpass';
    band.frequency.setValueAtTime(900, start);
    band.frequency.linearRampToValueAtTime(2400, start + seconds);
    band.Q.value = 1.1;
    body.type = 'peaking';
    body.frequency.value = 3100;
    body.Q.value = 4;
    body.gain.value = 9;
    const grain = new Float32Array(64);
    for (let i = 0; i < grain.length; i++) {
      const rise = Math.min(1, i / 6) * Math.min(1, (grain.length - i) / 4);
      grain[i] = (0.05 + Math.random() * 0.2) * rise;
    }
    dragGain.gain.setValueCurveAtTime(grain, start, seconds);
    drag.connect(band).connect(body).connect(dragGain).connect(out);
    drag.start(start);
    drag.stop(start + seconds + 0.05);

    // the links, closer together as the chain runs
    const links = 30;
    for (let i = 0; i < links; i++) {
      const at = start + seconds * Math.pow(i / links, 0.62) + Math.random() * 0.012;
      clink(ctx, out, noise, at, 0.16 + Math.random() * 0.2, 1500 + Math.random() * 2300);
    }

    // the bolt
    const at = start + seconds;
    const thud = ctx.createOscillator();
    const thudGain = ctx.createGain();
    thud.type = 'sine';
    thud.frequency.setValueAtTime(120, at);
    thud.frequency.exponentialRampToValueAtTime(46, at + 0.18);
    thudGain.gain.setValueAtTime(0.0001, at);
    thudGain.gain.exponentialRampToValueAtTime(1.0, at + 0.004);
    thudGain.gain.exponentialRampToValueAtTime(0.0001, at + 0.26);
    thud.connect(thudGain).connect(out);
    thud.start(at);
    thud.stop(at + 0.3);
    const slam = ctx.createBufferSource();
    const low = ctx.createBiquadFilter();
    const slamGain = ctx.createGain();
    slam.buffer = noise;
    low.type = 'lowpass';
    low.frequency.value = 1100;
    slamGain.gain.setValueAtTime(0.7, at);
    slamGain.gain.exponentialRampToValueAtTime(0.0001, at + 0.07);
    slam.connect(low).connect(slamGain).connect(out);
    slam.start(at, 0.2, 0.09);
    [392, 941, 1583, 2417].forEach((freq, k) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.frequency.value = freq;
      gain.gain.setValueAtTime(0.0001, at);
      gain.gain.exponentialRampToValueAtTime(0.16 / (k + 1), at + 0.004);
      gain.gain.exponentialRampToValueAtTime(0.0001, at + 0.55 - k * 0.09);
      osc.connect(gain).connect(out);
      osc.start(at);
      osc.stop(at + 0.6);
    });
    return seconds + 0.6;
  }

  return {
    chains,
    // Called on the key press that submits the passphrase, so the sound is allowed to start later.
    prime() { try { context(); } catch (_) { /* no audio device */ } },
    unlock(seconds) {
      try {
        const ctx = context();
        chains(ctx, ctx.currentTime + 0.02, seconds);
      } catch (_) { /* no audio device: the animation runs without it */ }
    },
  };
})();
