// The planets' life as sound (docs/SOUND_PLAN.md, phase 2): its voices on the browser's own Web Audio nodes, as the
// weather's are (voices.ts). A chorus loops its species' rendered buffers (creatures.ts), made at the pace the warmth
// gives it, thickening and thinning; a drone is a loop (the bees passing, the floaters' bladders humming) or a small
// synthesiser (the wind through holes sounding their notes, through the fronds sweeping); a phrase (life.ts songOf) is
// made whole in the worker (vocal.ts) and played from where the creature is, near or far.
import { CHORUS_RATE, chorusSeconds, warmedCall } from './creatures.ts';
import { chain, to, type BedPlayer, type Graph, type Outs, type Part } from './kit.ts';
import type { Chorus, Drone } from './life.ts';
import type { Hit } from './score.ts';

/** How finely a chorus's pace is made anew (a step of it); between two, its loops are played a shade faster or slower. */
const PACE_STEP = 0.125;

/**
 * A chorus: its two loops (each half its individuals, of lengths that never line up), its slow swell. Its pace in the
 * warmth is in the loops themselves (creatures.ts warmedCall: quicker calls, hardly higher): as the night cools, new ones
 * are made and crossfaded in.
 */
export function chorusBed(g: Graph, outs: Outs, at: number, ch: Chorus): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(0.3);
  out.connect(wet);
  wet.connect(outs.echo);
  const paces = new Map<number, Part<{ layers: AudioBufferSourceNode[]; gain: GainNode }>>();
  const paced = (step: number) => {
    const call = warmedCall(ch.call, step);
    return g.part((p, t) => {
      const gain = p.gain();
      gain.connect(out);
      const layers = [0, 1].map((layer) => {
        const source = p.play(`chorus:${ch.seed}:${ch.call.period}:${step}:${layer}`, { kind: 'chorus', chorus: { ...ch, call }, rate: CHORUS_RATE, seconds: chorusSeconds(call, layer), layer }, t);
        source.connect(gain);
        return source;
      });
      return { layers, gain };
    });
  };
  // The chorus thickening and thinning, slowly, as individuals join in and stop.
  const swell = g.wander(out.gain, 0.003, 0, at);
  let now = 0;
  return {
    set(level, p, t) {
      to(out.gain, level, t);
      to(swell.gain, 0.35 * level, t);
      const pace = p.pace ?? 1;
      // (Held to the step it is on until well past it: a warmth between two doesn't switch back and forth.)
      if (now === 0 || Math.abs(pace - now) > 0.7 * PACE_STEP) now = Math.max(PACE_STEP, Math.round(pace / PACE_STEP) * PACE_STEP);
      if (!paces.has(now)) paces.set(now, paced(now));
      for (const [step, part] of paces) {
        const made = part.on(step === now, t);
        if (!made) continue;
        to(made.gain.gain, step === now ? 1 : 0, t);
        for (const source of made.layers) to(source.playbackRate, (pace / step) ** 0.5, t, 6);
      }
    },
    stop: (t) => g.stop(t),
  };
}

/** A drone made as a loop (creatures.ts renderDrone): bees coming and going over a meadow, a floater grove's bladders. */
function looped(g: Graph, outs: Outs, at: number, drone: Extract<Drone, { kind: 'bees' | 'bladders' }>, echo: number, loud: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const wet = g.gain(echo);
  out.connect(wet);
  wet.connect(outs.echo);
  g.play(`drone:${JSON.stringify(drone)}`, { kind: 'drone', drone }, at).connect(out);
  return {
    set(level, _p, t) {
      to(out.gain, level * loud, t);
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
      return looped(g, outs, at, drone, 0.1, 1.5);
    case 'bladders':
      return looped(g, outs, at, drone, 0.4, 1);
    case 'pipes':
      return windHoles(g, outs, at, drone.pitches, drone.q);
    case 'fronds':
      return fronds(g, outs, at, drone.band);
  }
}

/**
 * A creature's phrase, made whole in the worker (vocal.ts): as loud as it is near, its highs as far through the air as
 * it is, its share of the place's echo, from where it is. Takes itself down when done.
 */
export function songHit(g: Graph, outs: Outs, at: number, hit: Extract<Hit, { voice: 'song' }>): number {
  const s = hit.song;
  const out = g.gain(hit.level);
  const panner = g.panner(hit.pan);
  chain(out, g.filter('lowpass', Math.min(16000, hit.cutoff)), panner, outs.dry);
  const wet = g.gain(hit.echo);
  panner.connect(wet);
  wet.connect(outs.echo);
  const end = at + s.length + 0.2;
  g.made(`song:${JSON.stringify(s.spec)}`, { kind: 'song', song: s.spec }, at, s.pace, () => g.stop(end)).connect(out);
  return end;
}
