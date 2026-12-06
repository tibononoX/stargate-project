// The planets' life as sound (docs/SOUND_PLAN.md, phase 2): its voices on the browser's own Web Audio nodes, as the
// weather's are (voices.ts). A chorus loops its species' rendered buffers (creatures.ts), at the pace the warmth
// gives it, thickening and thinning; a drone is a small synthesiser (the bees passing, the floaters' bladders humming,
// the wind through holes sounding their notes, through the fronds sweeping); a phrase (life.ts songOf) is one
// oscillator, or a breath of noise, whose pitch and loudness follow its notes on the audio clock, near or far.
import { CHORUS_RATE, chorusSeconds, renderChorus } from './creatures.ts';
import { chain, to, type BedPlayer, type Graph, type Outs } from './kit.ts';
import type { Chorus, Drone, Song } from './life.ts';
import type { Hit } from './score.ts';

/** A chorus: its two loops (each half its individuals, of lengths that never line up), its pace, its slow swell. */
export function chorusBed(g: Graph, outs: Outs, at: number, ch: Chorus): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.3);
  out.connect(wet);
  wet.connect(outs.echo);
  const layers = [0, 1].map((layer) => {
    const seconds = chorusSeconds(ch.call, layer);
    const buffer = g.kit.rendered(`chorus:${ch.seed}:${layer}`, CHORUS_RATE, () => renderChorus(ch, CHORUS_RATE, seconds, layer));
    const source = g.play(buffer, at);
    source.connect(out);
    return source;
  });
  // The chorus thickening and thinning, slowly, as individuals join in and stop.
  const swell = g.wander(out.gain, 0.003, 0, at);
  return {
    set(level, p, t) {
      to(out.gain, level, t);
      to(swell.gain, 0.35 * level, t);
      for (const source of layers) to(source.playbackRate, p.pace ?? 1, t, 6);
    },
    stop: (t) => g.stop(t),
  };
}

/** Bees over a meadow: three, each a buzz coming and going, its pitch bending as it passes (a Doppler), wandering across. */
function bees(g: Graph, outs: Outs, at: number, pitch: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const dull = g.filter('lowpass', 1400);
  dull.connect(out);
  for (let i = 0; i < 3; i++) {
    const buzz = g.oscillator('sawtooth', pitch * (0.9 + 0.1 * i), at);
    g.wander(buzz.frequency, 0.02, pitch * 0.04, at);
    const near = g.gain(0);
    g.wander(near.gain, 0.006 + 0.002 * i, 0.45, at);
    const side = g.panner(0);
    g.wander(side.pan, 0.004, 0.8, at);
    chain(buzz, near, side, dull);
  }
  return {
    set(level, _p, t) {
      to(out.gain, level * 3.8, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** A floater grove's gas bladders: low hums, each its own note, slowly beating and swelling, spread across. */
function bladders(g: Graph, outs: Outs, at: number, pitches: number[]): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.4);
  out.connect(wet);
  wet.connect(outs.echo);
  const dull = g.filter('lowpass', 420);
  dull.connect(out);
  pitches.forEach((f, i) => {
    const hum = g.oscillator('triangle', f, at);
    g.wander(hum.frequency, 0.002, f * 0.03, at);
    const swell = g.gain(0.25);
    g.wander(swell.gain, 0.003, 0.2, at);
    chain(hum, swell, g.panner(-0.7 + (1.4 * i) / Math.max(1, pitches.length - 1)), dull);
  });
  return {
    set(level, _p, t) {
      to(out.gain, (level * 1.7) / Math.sqrt(pitches.length), t, 3);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * The wind through holes (a spire reef's towers, a fungal forest's hollow columns, a drifting floater's vents, a rocky
 * world's pillars: groundVoices.ts): each
 * hole a narrow resonance of the wind's noise at its note (a chord no instrument tunes), speaking as the gusts reach it.
 */
export function windHoles(g: Graph, outs: Outs, at: number, pitches: number[], q: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.5);
  out.connect(wet);
  wet.connect(outs.echo);
  const air = g.loop('pink', at);
  pitches.forEach((f, i) => {
    const hole = g.filter('bandpass', f, q);
    const speaks = g.gain(0);
    g.wander(speaks.gain, 0.004 + 0.001 * i, 1, at);
    chain(air, hole, speaks, g.panner(-0.8 + (1.6 * i) / Math.max(1, pitches.length - 1)), out);
  });
  return {
    set(level, _p, t) {
      to(out.gain, (level * 17 * Math.sqrt(q)) / Math.sqrt(pitches.length), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** A frond forest in the wind: slow sweeping swishes, a band of noise wandering up and down, on both sides. */
function fronds(g: Graph, outs: Outs, at: number, band: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  for (const [pan, rate] of [[-0.6, 0.97], [0.6, 1.02]] as const) {
    const sweep = g.filter('bandpass', band, 1.2);
    g.wander(sweep.frequency, 0.003, band * 0.45, at);
    const swish = g.gain(0.5);
    g.wander(swish.gain, 0.004, 0.5, at);
    chain(g.loop('pink', at, rate), g.filter('highpass', 200), sweep, swish, g.panner(pan), out);
  }
  return {
    set(level, _p, t) {
      to(out.gain, level * 4.7, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** A drone's voice, by its kind. */
export function droneBed(g: Graph, outs: Outs, at: number, drone: Drone): BedPlayer {
  switch (drone.kind) {
    case 'bees':
      return bees(g, outs, at, drone.pitch);
    case 'bladders':
      return bladders(g, outs, at, drone.pitches);
    case 'pipes':
      return windHoles(g, outs, at, drone.pitches, drone.q);
    case 'fronds':
      return fronds(g, outs, at, drone.band);
  }
}

/**
 * Each wave's gain for about -14 dB RMS at level 1, as every voice: a pure tone, a softer one, a throat's or a reed's
 * through its resonance (a train of slow clicks four times that: a click is mostly silence), a breath of noise in its band.
 */
const SONG_GAIN: Record<Song['wave'], number> = { sine: 0.28, triangle: 0.35, sawtooth: 0.8, square: 0.8, noise: 4 };

/**
 * A creature's phrase: its notes' pitch and loudness on the audio clock (a note running on from the last glides on
 * without a break: a howl, a bugle), its timbre (a tone, a throat's resonance, a breath of noise), wavering or
 * throbbing if it does; as loud as it is near, its highs as far through the air as it is, its share of the place's
 * echo, from where it is. Takes itself down when done.
 */
export function songHit(g: Graph, outs: Outs, at: number, hit: Extract<Hit, { voice: 'song' }>): number {
  const s = hit.song;
  const first = s.notes[0];
  if (!first) return at;
  const env = g.gain(0);
  const slowClicks = (s.wave === 'sawtooth' || s.wave === 'square') && first.from < 80;
  const out = g.gain(hit.level * SONG_GAIN[s.wave] * (slowClicks ? 4 : 1) * 10 ** ((s.trim ?? 0) / 20));
  if (s.tremolo) {
    const throb = g.gain(1 - s.tremolo.depth / 2);
    const lfo = g.oscillator('sine', s.tremolo.rate, at);
    const depth = g.gain(s.tremolo.depth / 2);
    chain(lfo, depth);
    depth.connect(throb.gain);
    chain(env, throb, out);
  } else {
    env.connect(out);
  }
  const panner = g.panner(hit.pan);
  chain(out, g.filter('lowpass', Math.min(16000, hit.cutoff)), panner, outs.dry);
  const wet = g.gain(hit.echo);
  panner.connect(wet);
  wet.connect(outs.echo);
  let pitch: AudioParam;
  if (s.wave === 'noise') {
    const band = g.filter('bandpass', first.from, s.q ?? 1);
    chain(g.loop('white', at), band, env);
    pitch = band.frequency;
  } else {
    const voice = g.oscillator(s.wave, first.from, at);
    pitch = voice.frequency;
    if (s.vibrato) {
      const lfo = g.oscillator('sine', s.vibrato.rate, at);
      const depth = g.gain(first.from * s.vibrato.depth);
      chain(lfo, depth);
      depth.connect(voice.frequency);
    }
    const shape = s.band === undefined ? null : s.wave === 'sine' || s.wave === 'triangle' ? g.filter('lowpass', s.band, s.q ?? 0.7) : g.filter('bandpass', s.band, s.q ?? 1);
    if (shape) chain(voice, shape, env);
    else voice.connect(env);
  }
  s.notes.forEach((n, i) => {
    const t0 = at + n.at;
    const t1 = t0 + n.length;
    const prev = s.notes[i - 1];
    const next = s.notes[i + 1];
    const fromLast = prev !== undefined && Math.abs(prev.at + prev.length - n.at) < 0.005;
    const toNext = next !== undefined && Math.abs(n.at + n.length - next.at) < 0.005;
    const attack = Math.min(0.012, n.length / 4);
    const release = Math.min(0.03, n.length / 3);
    pitch.setValueAtTime(n.from, t0);
    pitch.exponentialRampToValueAtTime(Math.max(1, n.to), t1);
    if (!fromLast) {
      env.gain.setValueAtTime(0, t0);
      env.gain.linearRampToValueAtTime(n.level, t0 + attack);
    }
    if (toNext) {
      env.gain.linearRampToValueAtTime(next.level, t1);
    } else {
      env.gain.setValueAtTime(n.level, Math.max(t0 + attack, t1 - release));
      env.gain.linearRampToValueAtTime(0, t1);
    }
  });
  const end = at + s.length + 0.2;
  g.stop(end);
  return end;
}
