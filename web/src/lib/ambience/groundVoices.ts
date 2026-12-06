// The planets' water and ground as sound (docs/SOUND_PLAN.md, phase 3): their voices on the browser's own Web Audio
// nodes, as the weather's and life's are. A texture loops its rendered buffers (groundTextures.ts), with a lava lake's
// deep roar and the hiss where rain falls on it, a hot spring's steam; the surf's far wash swells with the swell; a
// rocky world's pillars sound in the wind (lifeVoices.ts windHoles); a strike (ground.ts) plays its tones and bursts
// of noise on the audio clock, from where it is, near or far.
import type { Strike, Texture } from './ground.ts';
import { TEXTURE_RATE, renderTexture, textureSeconds } from './groundTextures.ts';
import { chain, to, type BedPlayer, type Graph, type Outs } from './kit.ts';
import type { Hit } from './score.ts';

/**
 * A texture: its two loops (lengths that never line up), swelling a little; under a lava lake its deep roar (the melt
 * churning) and, where the rain falls on it, steam's hiss (`rain`); over a hot spring its steam.
 */
export function textureBed(g: Graph, outs: Outs, at: number, texture: Texture): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.2);
  out.connect(wet);
  wet.connect(outs.echo);
  const loops = g.gain(1);
  loops.connect(out);
  for (const layer of [0, 1]) {
    const seconds = textureSeconds(texture, layer);
    g.play(g.kit.rendered(`ground:${texture.id}:${texture.seed}:${layer}`, TEXTURE_RATE, () => renderTexture(texture, TEXTURE_RATE, seconds, layer)), at).connect(loops);
  }
  g.wander(loops.gain, 0.004, 0.25, at);
  let hiss: GainNode | null = null;
  if (texture.id === 'lava') {
    // The melt's deep roar (the owner's recordings: most of their sound under 200 Hz), wide and churning.
    for (const [pan, rate] of [[-1, 1], [1, 0.96]] as const) {
      const roar = g.gain(1.2);
      g.wander(roar.gain, 0.01, 0.45, at);
      chain(g.loop('brown', at, rate), g.filter('lowpass', 55), g.filter('lowpass', 55), roar, g.panner(pan), out);
    }
    hiss = g.gain(0);
    chain(g.loop('white', at), g.filter('highpass', 2500), hiss, out);
  }
  if (texture.id === 'springs') {
    const steam = g.gain(0.15);
    g.wander(steam.gain, 0.005, 0.08, at);
    chain(g.loop('white', at, 0.9), g.filter('bandpass', 3500, 0.6), steam, out);
  }
  return {
    set(level, p, t) {
      to(out.gain, level, t);
      if (hiss) to(hiss.gain, 0.6 * Math.min(1, p.rain ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** The surf's far wash along the shore: a low roar of water swelling and easing with the swell's period (`period` s). */
export function washBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const swell = g.gain(0.6);
  const lfo = g.oscillator('sine', 1 / 10, at);
  const depth = g.gain(0.4);
  chain(lfo, depth);
  depth.connect(swell.gain);
  for (const [pan, rate] of [[-0.8, 1], [0.8, 0.97]] as const) chain(g.loop('pink', at, rate), g.filter('lowpass', 700), g.panner(pan), swell);
  swell.connect(out);
  g.wander(out.gain, 0.003, 0, at);
  return {
    set(level, p, t) {
      to(out.gain, level * 1.5, t);
      to(lfo.frequency, 1 / Math.max(4, p.period ?? 10), t, 2);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * A strike: its tones (sine, gliding, wavering if they do) and its bursts of noise (a band gliding), each from its
 * start, rising, held and dying away (to about -43 dB at its decay's end); as loud as it is near, its highs as far
 * through the air as it is, its share of the place's echo, from where it is. Takes itself down when done.
 */
export function strikeHit(g: Graph, outs: Outs, at: number, hit: Extract<Hit, { voice: 'strike' }>): number {
  const s: Strike = hit.strike;
  const out = g.gain(hit.level * 10 ** (s.trim / 20));
  const panner = g.panner(hit.pan);
  chain(out, g.filter('lowpass', Math.min(16000, hit.cutoff)), panner, outs.dry);
  const wet = g.gain(hit.echo);
  panner.connect(wet);
  wet.connect(outs.echo);
  const envelope = (param: AudioParam, p: { at: number; level: number; attack: number; hold: number; decay: number }) => {
    const t0 = at + p.at;
    param.setValueAtTime(0, t0);
    param.linearRampToValueAtTime(p.level, t0 + Math.max(0.0005, p.attack));
    param.setValueAtTime(p.level, t0 + Math.max(0.0005, p.attack) + p.hold);
    param.setTargetAtTime(0, t0 + Math.max(0.0005, p.attack) + p.hold, p.decay / 5);
  };
  for (const p of s.partials) {
    const t0 = at + p.at;
    const end = t0 + p.attack + p.hold + p.decay;
    const voice = g.oscillator('sine', p.from, t0);
    voice.frequency.setValueAtTime(p.from, t0);
    voice.frequency.exponentialRampToValueAtTime(Math.max(1, p.to), end);
    if (p.wobble) {
      const lfo = g.oscillator('sine', 5, t0);
      const depth = g.gain(p.from * p.wobble);
      chain(lfo, depth);
      depth.connect(voice.frequency);
    }
    const env = g.gain(0);
    envelope(env.gain, p);
    chain(voice, env, out);
  }
  for (const b of s.bursts) {
    const t0 = at + b.at;
    const end = t0 + b.attack + b.hold + b.decay;
    const band = g.filter('bandpass', b.band, b.q);
    band.frequency.setValueAtTime(b.band, t0);
    band.frequency.exponentialRampToValueAtTime(Math.max(20, b.to), end);
    const env = g.gain(0);
    envelope(env.gain, b);
    // Noise through a band loses most of its power: brought back by its width (white noise's share in it).
    const fill = g.gain(Math.min(12, Math.sqrt(12000 / (b.band / b.q))));
    chain(g.loop('white', t0), band, fill, env, out);
  }
  const end = at + s.length + 0.1;
  g.stop(end);
  return end;
}
