// The planets' water and ground as sound (docs/SOUND_PLAN.md, phase 3): their voices on the browser's own Web Audio
// nodes, as the weather's and life's are. A texture loops its rendered buffers (groundTextures.ts), with a lava lake's
// deep roar and the hiss where rain falls on it, a hot spring's steam; the surf's far wash swells with the swell; a
// rocky world's pillars sound in the wind (lifeVoices.ts windHoles); a strike (ground.ts) plays its tones and bursts
// of noise on the audio clock, from where it is, near or far.
import type { Strike, Texture } from './ground.ts';
import { TEXTURE_RATE, textureSeconds } from './groundTextures.ts';
import { chain, to, type BedPlayer, type Graph, type Outs, type Part } from './kit.ts';
import { windHoles } from './lifeVoices.ts';
import type { Hit } from './score.ts';

/**
 * A texture: its two loops (lengths that never line up), swelling a little; under a lava lake its deep roar (the melt
 * churning) and, where the rain falls on it, steam's hiss (`rain`); over a hot spring its steam.
 */
export function textureBed(g: Graph, outs: Outs, at: number, texture: Texture): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  // Its share of the place's echo (`wet`: a cave's drips mostly echo).
  const wet = g.gain(0.2);
  out.connect(wet);
  wet.connect(outs.echo);
  const loops = g.gain(1);
  loops.connect(out);
  for (const layer of [0, 1]) {
    g.play(`ground:${texture.id}:${texture.seed}:${layer}`, { kind: 'texture', texture, rate: TEXTURE_RATE, seconds: textureSeconds(texture, layer), layer }, at).connect(loops);
  }
  g.wander(loops.gain, 0.004, 0.25, at);
  let hiss: Part<GainNode> | null = null;
  if (texture.id === 'lava') {
    // The melt's deep roar (the owner's recordings: most of their sound under 200 Hz), wide and churning.
    for (const [pan, rate] of [[-1, 1], [1, 0.96]] as const) {
      const roar = g.gain(1.2);
      g.wander(roar.gain, 0.01, 0.45, at);
      chain(g.loop('brown', at, rate), g.filter('lowpass', 55), g.filter('lowpass', 55), roar, g.panner(pan), out);
    }
    hiss = g.part((p, t) => {
      const gain = p.gain();
      chain(p.loop('white', t), p.filter('highpass', 2500), gain, out);
      return gain;
    });
  }
  if (texture.id === 'springs') {
    const steam = g.gain(0.15);
    g.wander(steam.gain, 0.005, 0.08, at);
    chain(g.loop('white', at, 0.9), g.filter('bandpass', 3500, 0.6), steam, out);
  }
  return {
    set(level, p, t) {
      to(out.gain, level, t);
      to(wet.gain, p.wet ?? 0.2, t);
      const steaming = hiss?.on((p.rain ?? 0) > 0, t);
      if (steaming) to(steaming.gain, 0.6 * Math.min(1, p.rain ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Under the sea: the water's low drone (deeper and darker the deeper the gate), the swell's surge passing over
 * (`period` s; little in the deep), and the rain on the surface above a hiss (`rain`, none in the deep).
 */
export function seaBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.4);
  out.connect(wet);
  wet.connect(outs.echo);
  const deep = g.filter('lowpass', 300);
  deep.connect(out);
  for (const [pan, rate] of [[-0.8, 1], [0.8, 0.95]] as const) chain(g.loop('brown', at, rate), g.panner(pan), deep);
  const surge = g.gain(0.5);
  const lfo = g.oscillator('sine', 1 / 10, at);
  // (Two swells crossing: never the same surge twice running.)
  const cross = g.oscillator('sine', 1 / 13.7, at);
  for (const [swell, deep] of [[lfo, 0.27], [cross, 0.18]] as const) {
    const depth = g.gain(deep);
    chain(swell, depth);
    depth.connect(surge.gain);
  }
  chain(g.loop('pink', at, 0.9), g.filter('lowpass', 500), surge, out);
  const rain = g.part((p, t) => {
    // (The rain's own drops on the surface above, waterDrops.ts: their bubbles are what carries down.)
    const gain = p.gain();
    for (const field of ['waterFine', 'waterBig'] as const) chain(p.loop(field, t), gain);
    chain(gain, p.filter('lowpass', 9000), out);
    return gain;
  });
  return {
    set(level, p, t) {
      const abyss = (p.depth ?? 8) > 100;
      to(out.gain, level * 0.9, t);
      to(deep.frequency, abyss ? 120 : (p.depth ?? 8) > 12 ? 220 : 320, t);
      to(lfo.frequency, 1 / Math.max(4, p.period ?? 10), t, 2);
      to(cross.frequency, 0.73 / Math.max(4, p.period ?? 10), t, 2);
      to(surge.gain, abyss ? 0.15 : 0.5, t);
      const hiss = rain.on((p.rain ?? 0) > 0, t);
      if (hiss) to(hiss.gain, 1.1 * Math.min(1, p.rain ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Steam hissing from a vent (a magma cave's, a fumarole's), its strength wavering. */
export function steamBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.5);
  out.connect(wet);
  wet.connect(outs.echo);
  const jet = g.gain(0.6);
  g.wander(jet.gain, 0.006, 0.3, at);
  chain(g.loop('white', at, 0.93), g.filter('highpass', 1500), g.filter('bandpass', 3000, 0.7), jet, out);
  return {
    set(level, _p, t) {
      to(out.gain, level, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** A moulin's falling water: the roar of a torrent dropping into the ice, the air it drags down and its splashes (liquids.ts), its spray, its echo. */
export function fallsBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.7);
  out.connect(wet);
  wet.connect(outs.echo);
  for (const [pan, rate] of [[-0.6, 1], [0.6, 0.96]] as const) {
    const roar = g.gain(0.4);
    g.wander(roar.gain, 0.004, 0.15, at);
    chain(g.loop('pink', at, rate), g.filter('bandpass', 400, 0.4), roar, g.panner(pan), out);
  }
  chain(g.loop('torrent', at), g.gain(1.4), out);
  return {
    set(level, _p, t) {
      to(out.gain, level * 1.6, t);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * A cave's breath where it opens to the sky (a shaft, a moulin): the air moaning in its mouth as the wind blows
 * outside (`wind` 0 to 1: lifeVoices.ts windHoles at its low notes, `pitches`), the rain outside muffled through it (`rain`).
 */
export function breathBed(g: Graph, outs: Outs, at: number, pitches: number[]): BedPlayer {
  const moan = windHoles(g, outs, at, pitches, 4);
  const outside = g.part((p, t) => {
    const gain = p.gain();
    chain(p.loop('pink', t, 0.85), p.filter('lowpass', 1200), gain, outs.echo);
    return gain;
  });
  return {
    set(level, p, t) {
      moan.set(level * (p.wind ?? 0), p, t);
      const rain = outside.on((p.rain ?? 0) > 0, t);
      if (rain) to(rain.gain, level * 4 * Math.min(1, p.rain ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** The surf's far wash along the shore: breakers far off, one swelling as another dies (liquids.ts farSurf), quicker or slower by the swell's period (`period` s). */
export function washBed(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const surf = g.loop('surf', at);
  chain(surf, g.filter('lowpass', 900), out);
  return {
    set(level, p, t) {
      to(out.gain, level * 1.5, t);
      to(surf.playbackRate, Math.min(1.15, Math.max(0.85, 10 / (p.period ?? 10))), t, 2);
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
    const band = g.filter('bandpass', b.band, b.q, true);
    band.frequency.setValueAtTime(b.band, t0);
    band.frequency.exponentialRampToValueAtTime(Math.max(20, b.to), end);
    const env = g.gain(0);
    envelope(env.gain, b);
    // Noise through a band loses most of its power: brought back by its width (white noise's share in it).
    const fill = g.gain(Math.min(12, Math.sqrt(12000 / (b.band / b.q))));
    chain(g.loop('white', t0), band, fill, env, out);
  }
  const end = at + s.length + 0.1;
  // (Water's, made in the worker: taken down only once it has come.)
  if (s.made) g.made(`water:${JSON.stringify(s.made)}`, { kind: 'water', event: s.made, rate: TEXTURE_RATE }, at, s.pace ?? 1, () => g.stop(end)).connect(out);
  else g.stop(end);
  return end;
}
