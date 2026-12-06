// The soundscape's voices (docs/SOUND_PLAN.md): each a small synthesiser on the browser's own Web Audio nodes. A bed
// plays until stopped and follows its level and figures by AudioParam automation (so between two of the mixer's
// updates it moves on the audio clock, with no JavaScript running); a hit plays once and takes itself down when done.
// What they play (levels, figures, thunder's rolls) is the score's (score.ts); their raw material, the kit's. Slow
// noise in a parameter makes it wander (the leaves' flutter, the rain's unevenness): organic variation on the audio
// clock, at no cost to the page. What a voice isn't heard doing (no needles there, no gale, a thin rain) isn't built
// (kit.ts Part).
import type { BedVoice, Hit, Thunder, Through } from './score.ts';
import { GALE } from './score.ts';
import { THUNDER_RATE, THUNDER_TUNING, type ThunderTuning } from './thunder.ts';
import { Graph, HAIL, bufferOf, byBlock, chain, clamp01, held, to, type BedPlayer, type Kit, type Outs, type Part } from './kit.ts';
import type { Rendered, Roll } from './render.ts';
import type { HailSurface } from './textures.ts';
import type { DropField } from './waterDrops.ts';
import type { Chorus, Drone } from './life.ts';
import { chorusBed, droneBed, songHit, windHoles } from './lifeVoices.ts';
import { breathBed, fallsBed, seaBed, steamBed, strikeHit, textureBed, washBed } from './groundVoices.ts';
import type { Texture } from './ground.ts';


/**
 * The wind, from its speed (m/s, shared windAt: the weather's wind with its gusts):
 * - the air's own rush, its band rising and widening with the speed, wandering;
 * - what it blows through: the leaves' rustle (growing faster than the wind, fluttering), the needles' sough, the
 *   grass's swish;
 * - the trees upwind, a little farther and duller, hearing each gust 1.5 s before the near ones (`ahead`): a gust is
 *   heard coming from its side and sweeping past;
 * - over about 9 m/s, the whistle of edges and twigs: aeolian tones at 0.2 times the speed over their thickness
 *   (Strouhal), so they rise and fall with the gusts.
 */
function wind(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const rush = g.filter('bandpass', 300, 0.8);
  const rushGain = g.gain();
  chain(g.loop('brown', at), rush, rushGain, out);
  g.wander(rush.frequency, 0.004, 120, at);
  // The whole rush breathes a little too.
  g.wander(rushGain.gain, 0.003, 0.9, at);
  // What it blows through, each from one of two noises (shared: built while any of theirs is heard).
  const a = g.part((p, t) => p.loop('pink', t));
  const b = g.part((p, t) => p.loop('pink', t, 0.97));
  /** A part fed by one of the noises, `noise` there by then. */
  const from = <T>(noise: Part<AudioBufferSourceNode>, build: (p: Graph, t: number, source: AudioNode) => T) => g.part((p, t) => build(p, t, noise.on(true, t)!));
  // The near leaves, fluttering.
  const near = from(a, (p, t, source) => {
    const rustle = p.filter('bandpass', 4000, 0.6);
    const gain = p.gain();
    chain(source, p.filter('highpass', 1800), rustle, gain, p.panner(-0.15), out);
    return { rustle, gain, flutter: p.wander(gain.gain, 0.05, 0, t) };
  });
  // The trees upwind, the gust there first.
  const far = from(b, (p, _t, source) => {
    const leaves = p.filter('bandpass', 3200, 0.6);
    const pan = p.panner(0);
    byBlock(pan.pan);
    const gain = p.gain();
    chain(source, p.filter('highpass', 1400), leaves, p.filter('lowpass', 3200), gain, pan, out);
    return { leaves, pan, gain };
  });
  const sough = from(b, (p, _t, source) => {
    const gain = p.gain();
    chain(source, p.filter('bandpass', 900, 1.1), gain, p.panner(0.3), out);
    return gain;
  });
  const swish = from(a, (p, t, source) => {
    const gain = p.gain();
    chain(source, p.filter('bandpass', 2600, 0.8), gain, out);
    return { gain, flutter: p.wander(gain.gain, 0.03, 0, t) };
  });
  // Two whistles, two edges' thickness.
  const whistles = [0, 1].map((i) =>
    from(i === 0 ? b : a, (p, t, source) => {
      const tone = i === 0 ? p.filter('bandpass', 400, 35) : p.filter('bandpass', 250, 25);
      const gain = p.gain();
      chain(source, tone, gain, p.panner(i === 0 ? 0.4 : -0.4), out);
      return { tone, gain, wander: p.wander(tone.frequency, 0.01, 0, t) };
    }),
  );
  return {
    set(level, p, t) {
      const v = p.speed ?? 0;
      const s = clamp01(v / GALE);
      const ahead = clamp01((p.ahead ?? v) / GALE);
      const leaves = p.leaves ?? 0, needles = p.needles ?? 0, grass = p.grass ?? 0, open = p.open ?? 0;
      to(out.gain, level * 1.3, t);
      to(rush.frequency, 160 + 26 * v, t);
      to(rush.Q, 0.9 - 0.4 * s, t);
      to(rushGain.gain, 2.2 * (0.6 + 0.4 * open), t);
      const whistling = (open + 0.4 * leaves + 0.3 * needles) * 9 * clamp01((v - 9) / 12) ** 1.5;
      const hasA = a.on(leaves > 0 || grass > 0 || whistling > 0, t) !== null;
      const hasB = b.on(leaves + needles > 0 || whistling > 0, t) !== null;
      const n = near.on(hasA && leaves > 0, t);
      if (n) {
        to(n.rustle.frequency, p.tone ?? 4000, t);
        const rustling = leaves * (0.15 + 1.6 * s ** 1.5);
        to(n.gain.gain, rustling, t);
        to(n.flutter.gain, 1.6 * rustling, t);
      }
      const f = far.on(hasB && leaves + needles > 0, t);
      if (f) {
        to(f.leaves.frequency, 0.8 * (p.tone ?? 4000), t);
        to(f.gain.gain, (leaves + needles) * 0.8 * (0.15 + 1.6 * ahead ** 1.5), t);
        to(f.pan.pan, 0.8 * Math.max(-1, Math.min(1, p.upwind ?? 0)), t);
      }
      const so = sough.on(hasB && needles > 0, t);
      if (so) to(so.gain, needles * 1.6 * (0.2 + 1.4 * s ** 1.3), t);
      const sw = swish.on(hasA && grass > 0, t);
      if (sw) {
        const swishing = grass * 1.2 * (0.2 + 1.3 * s ** 1.4);
        to(sw.gain.gain, swishing, t);
        to(sw.flutter.gain, 1.2 * swishing, t);
      }
      [p.edge1 ?? 6, p.edge2 ?? 15].forEach((edge, i) => {
        const w = whistles[i]!.on((i === 0 ? hasB : hasA) && whistling > 0, t);
        if (!w) return;
        const pitch = Math.min(2500, Math.max(120, (0.2 * v) / (edge / 1000)));
        to(w.tone.frequency, pitch, t);
        to(w.wander.gain, 0.04 * pitch, t);
        to(w.gain.gain, whistling * (i === 0 ? 1 : 0.7), t);
      });
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Rain: the far rain's hiss (driven in sheets by the gusts), the near drops in three layers (left, right, middle,
 * joining as it pours, each wandering on its own), coloured by what they fall on (leaves patter, hard ground ticks,
 * soft ground thuds; snow on the ground takes them), drops on open water (a fine sizzle, and as it pours the big ones'
 * bubbles: waterDrops.ts) and in puddles (a thin film's wet slaps), sleet's ticks. Methane rain:
 * big drops falling slow (the textures played slower: lower and sparser). Matched to two recordings the owner chose
 * (2026-12-05): a rain's energy about alike in every third octave from 63 Hz to 8 kHz (the hiss reaching down to its
 * body: the many drops' thrum), wide (each side its own hiss, the layers spread).
 */
function rain(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const hissHigh = g.filter('lowpass', 8000);
  const hiss = g.gain();
  chain(hissHigh, hiss, out);
  // Each side its own hiss: wide, as a rain all round is.
  const bodies = ([[1, -1], [0.97, 1]] as const).map(([rate, pan]) => {
    const body = g.filter('highpass', 60);
    chain(g.loop('pink', at, rate), body, g.panner(pan), hissHigh);
    return body;
  });
  // (Each layer as the rain thickens, each ground by what there is of it: only those heard.)
  const all = g.gain(1);
  const layers = ([
    [1, -0.8],
    [1.13, 0.8],
    [0.91, 0],
  ] as const).map(([rate, pan]) => ({
    rate,
    part: g.part((q, t) => {
      const source = q.loop('patter', t, rate);
      const gain = q.gain();
      chain(source, gain, q.panner(pan), all);
      return { source, gain, wander: q.wander(gain.gain, 0.006, 0, t) };
    }),
  }));
  const on = (type: BiquadFilterType, frequency: number, q: number) =>
    g.part((p) => {
      const band = p.filter(type, frequency, q);
      const gain = p.gain();
      chain(all, band, gain, out);
      return { band, gain };
    });
  const leaves = on('bandpass', 2600, 0.7);
  const hard = on('highpass', 2800, 0.7071);
  const soft = on('lowpass', 1100, 0.7071);
  // The water's drops: each field (a stereo loop at its own pace: nothing to resample), a second of the thick ones from
  // its own point as it pours.
  const water = (['waterFine', 'waterBig', 'waterBig', 'puddle', 'puddle'] as const).map((field) =>
    g.part((q, t) => {
      const source = q.loop(field, t);
      const gain = q.gain();
      chain(source, gain, out);
      return { source, gain };
    }),
  );
  const ticks = g.part((q, t) => {
    const gain = q.gain();
    chain(q.loop('patter', t, 1.7), q.filter('highpass', 4500), gain, out);
    return gain;
  });
  return {
    set(level, p, t) {
      const r = p.rain ?? 0;
      const methane = (p.methane ?? 0) > 0;
      const slow = methane ? 0.55 : 1;
      const muffled = 1 - 0.85 * (p.snow ?? 0);
      const gust = p.gust ?? 1;
      to(out.gain, level * 2.2, t);
      to(hissHigh.frequency, methane ? 3000 : 8000, t);
      to(hiss.gain, 0.5 * (0.25 + 0.75 * r) * Math.max(0.5, 0.8 + 0.35 * (gust - 1)), t);
      const density = [Math.min(1, r * 3), clamp01((r - 0.3) / 0.35), clamp01((r - 0.6) / 0.3)];
      layers.forEach(({ rate, part }, i) => {
        const loud = 2.4 * muffled * density[i]!;
        const layer = part.on(loud > 0, t);
        if (!layer) return;
        to(layer.source.playbackRate, rate * slow, t);
        to(layer.gain.gain, loud, t);
        to(layer.wander.gain, 1.1 * loud, t);
      });
      for (const [ground, pitch, loud] of [
        [leaves, 2600, p.leaves ?? 0],
        [hard, 2800, 0.45 * (p.hard ?? 0)],
        [soft, 1100, 0.8 * (p.soft ?? 0)],
      ] as const) {
        const made = ground.on(loud > 0, t);
        if (!made) continue;
        to(made.band.frequency, pitch * slow, t);
        to(made.gain.gain, loud, t);
      }
      // Far off over open water the rain has no thrum under its hiss: nothing there to drum on.
      const open = p.water ?? 0;
      for (const body of bodies) to(body.frequency, 60 * 8 ** open, t);
      const film = p.puddle ?? 0;
      [open * (0.35 + 0.25 * r), 0.6 * open * clamp01((r - 0.08) / 0.5), 0.55 * open * clamp01((r - 0.5) / 0.4), film * (0.4 + 0.35 * r), 0.6 * film * clamp01((r - 0.4) / 0.4)].forEach((loud, i) => {
        const field = water[i]!.on(loud > 0.01, t);
        if (!field) return;
        to(field.source.playbackRate, slow, t);
        to(field.gain.gain, loud, t);
      });
      const sleet = ticks.on((p.sleet ?? 0) > 0, t);
      if (sleet) to(sleet.gain, 1.5 * (p.sleet ?? 0), t);
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Big drops from the leaves (waterDrops.ts), landing on what is under the trees (`leaves`, `ground`, `water`: shares):
 * fewer as the leaves dry rather than fainter (`rate`: more and more drip points, then a thick patter of them), a
 * conifer's finer (`fine`: higher, lighter), and a shower of them shaken loose by a gust (`shake`).
 */
function drip(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const field = (name: DropField) =>
    g.part((q, t) => {
      const source = q.loop(name, t);
      const gain = q.gain();
      chain(source, gain, out);
      return { source, gain };
    });
  // The rate each layer joins at; each surface's, how much later and how loud.
  const LAYERS = [-0.08, 0.2];
  const SURFACES = [['dripLeaves', 0, 1], ['dripGround', 0.12, 1.5], ['dripWater', 0.06, 0.8]] as const;
  const surfaces = SURFACES.map(([name]) => LAYERS.map(() => field(name)));
  const shower = field('dripShower');
  return {
    set(level, p, t) {
      const rate = p.rate ?? 0;
      const pitch = 1 + 0.3 * (p.fine ?? 0);
      to(out.gain, level * 1.1, t);
      [p.leaves ?? 1, p.ground ?? 0, p.water ?? 0].forEach((share, s) => {
        const [, later, loudness] = SURFACES[s]!;
        LAYERS.forEach((from, i) => {
          const loud = loudness * Math.sqrt(Math.max(0, share)) * clamp01((rate - from - later) / 0.12);
          const made = surfaces[s]![i]!.on(loud > 0.02, t);
          if (!made) return;
          to(made.source.playbackRate, pitch, t);
          to(made.gain.gain, loud, t);
        });
      });
      // Under a heavy rain the drops are past telling apart: one thick field of them, as a gust's.
      const shaken = Math.max(3 * clamp01(p.shake ?? 0) * clamp01(rate * 2), 1.2 * clamp01((rate - 0.45) / 0.5));
      const loose = shower.on(shaken > 0.02, t);
      if (loose) {
        to(loose.source.playbackRate, pitch, t);
        to(loose.gain.gain, shaken, t);
      }
    },
    stop: (t) => g.stop(t),
  };
}

/**
 * Hail: as the rain is made, but harder and fuller (the owner: "like rain but a bit more solid"). Its stones' patter on
 * what is there (textures.ts hailstones: rock's taps, the ground's thuds, the leaves' slaps, the water's splashes),
 * each surface by its share of the ground (built when first heard); three layers as it thickens (one from the first
 * stones, a second from 0.3, a third from 0.6, each from its own point in the texture, a shade faster or slower);
 * over a hiss of the countless far ones, fuller than the rain's. Lying snow takes the rock under it and muffles all.
 */
function hail(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const muffle = g.filter('lowpass', 16000);
  muffle.connect(out);
  const surfaces = new Map<HailSurface, { share: GainNode; layers: Part<GainNode>[] }>();
  const hissBand = g.filter('lowpass', 6000);
  const hiss = g.gain();
  chain(hissBand, hiss, muffle);
  // The hiss swells and eases as the cells pass.
  const hissWander = g.wander(hiss.gain, 0.006, 0, at);
  // Each side its own hiss, down to the many stones' thrum, as the rain's.
  for (const [rate, pan] of [[0.93, -1], [0.9, 1]] as const) chain(g.loop('pink', at, rate), g.filter('highpass', 60), g.panner(pan), hissBand);
  return {
    set(level, p, t) {
      const snow = clamp01(p.snow ?? 0);
      const shares: Record<HailSurface, number> = { hard: (p.hard ?? 0) * (1 - snow), soft: (p.soft ?? 0) + (p.hard ?? 0) * snow, leaves: p.leaves ?? 0, water: p.water ?? 0 };
      const sum = Object.values(shares).reduce((a, b) => a + b, 0) || 1;
      const thick = clamp01(p.hail ?? 0);
      const layers = [Math.min(1, thick * 3), clamp01((thick - 0.3) / 0.35), clamp01((thick - 0.6) / 0.3)];
      for (const surface of Object.keys(shares) as HailSurface[]) {
        const share = shares[surface] / sum;
        let playing = surfaces.get(surface);
        if (!playing && share > 0.03) {
          playing = { share: g.gain(), layers: [] };
          const into = playing.share;
          into.connect(muffle);
          for (const rate of [1, 1.06, 0.95]) {
            playing.layers.push(
              g.part((q, start) => {
                const layer = q.gain();
                chain(q.loop(HAIL[surface].buffer, start, rate), layer, into);
                return layer;
              }),
            );
          }
          surfaces.set(surface, playing);
        }
        if (!playing) continue;
        // By power: the surfaces' stones are each their own, so their shares add as energies.
        to(playing.share.gain, Math.sqrt(share), t);
        playing.layers.forEach((part, k) => {
          const layer = part.on(layers[k]! > 0, t);
          if (layer) to(layer.gain, layers[k]!, t);
        });
      }
      to(out.gain, level * 1.6, t);
      to(hissBand.frequency, (shares.hard * 7000 + shares.leaves * 6000 + shares.soft * 4000 + shares.water * 5000) / sum, t);
      const hissLevel = 0.3 * (0.25 + 0.75 * thick);
      to(hiss.gain, hissLevel, t);
      to(hissWander.gain, 0.4 * hissLevel, t);
      to(muffle.frequency, 16000 * (1 - snow) + 2500 * snow, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Blown grains: the hiss of sand hopping over the ground (saltation), or of snow, higher and softer, in gusts. */
function drift(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const high = g.filter('highpass', 2500);
  const band = g.filter('bandpass', 6000, 0.5);
  chain(g.loop('white', at), high, band, out);
  const swirl = g.wander(out.gain, 0.008, 0, at);
  return {
    set(level, p, t) {
      const snow = (p.snow ?? 0) > 0;
      to(out.gain, level * 0.56, t);
      to(swirl.gain, level * 0.25, t);
      to(high.frequency, snow ? 4000 : 2500, t);
      to(band.frequency, (snow ? 7500 : 5500) * (0.85 + 0.3 * (p.speed ?? 0)), t);
    },
    stop: (t) => g.stop(t),
  };
}

/** Ash falling: the faintest ticks, dulled. */
function ash(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  chain(g.loop('ash', at, 0.9), g.filter('lowpass', 3000), out);
  return {
    set(level, _p, t) {
      to(out.gain, level * 5, t);
    },
    stop: (t) => g.stop(t),
  };
}

/** The gate room's air handling: a steady low rush, and the vents' softer hiss above it. */
function roomTone(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  chain(g.loop('brown', at), g.filter('lowpass', 220), out);
  const vent = g.gain(0.12);
  chain(g.loop('pink', at), g.filter('bandpass', 1100, 0.5), vent, out);
  return {
    set(level, _p, t) {
      to(out.gain, level * 1.25, t, 2);
    },
    stop: (t) => g.stop(t),
  };
}

/** The mains' hum: its frequency and two harmonics, and a light's buzz (twice the mains, its highs only). */
function hum(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const parts: [number, number][] = [
    [1, 1],
    [2, 0.5],
    [3, 0.3],
  ];
  const oscillators = parts.map(([k, a]) => {
    const o = g.oscillator('sine', 60 * k, at);
    const gain = g.gain(a);
    chain(o, gain, out);
    return [o, k] as const;
  });
  const buzz = g.oscillator('sawtooth', 120, at);
  const buzzGain = g.gain();
  chain(buzz, g.filter('highpass', 1500), buzzGain, out);
  return {
    set(level, p, t) {
      const mains = p.mains ?? 60;
      for (const [o, k] of oscillators) o.frequency.setValueAtTime(mains * k, t);
      buzz.frequency.setValueAtTime(2 * mains, t);
      to(out.gain, level * 0.26, t, 2);
      to(buzzGain.gain, 0.12 * (p.buzz ?? 0), t, 2);
    },
    stop: (t) => g.stop(t),
  };
}

const BEDS: Record<Exclude<BedVoice, 'chorus' | Drone['kind'] | 'texture' | 'wash' | 'tones' | 'sea' | 'steam' | 'falls' | 'breath'>, (g: Graph, outs: Outs, at: number) => BedPlayer> = { wind, rain, drip, hail, drift, ash, roomTone, hum };

type Own = { chorus?: Chorus; drone?: Drone; texture?: Texture; tones?: { pitches: number[]; q: number } };

/** A bed's voice, started silent at `at`, heard once its buffers are there; life's (lifeVoices.ts) with its species' own chorus or drone (`own`). */
export function startBed(kit: Kit, voice: BedVoice, outs: Outs, at: number, own: Own = {}): BedPlayer {
  const g = new Graph(kit.ctx, kit);
  return held(g, voiceOf(g, voice, outs, at, own));
}

function voiceOf(g: Graph, voice: BedVoice, outs: Outs, at: number, own: Own): BedPlayer {
  if (voice === 'texture') {
    if (!own.texture) throw new Error('a texture bed needs its texture');
    return textureBed(g, outs, at, own.texture);
  }
  if (voice === 'wash') return washBed(g, outs, at);
  if (voice === 'sea') return seaBed(g, outs, at);
  if (voice === 'steam') return steamBed(g, outs, at);
  if (voice === 'falls') return fallsBed(g, outs, at);
  if (voice === 'breath') {
    if (!own.tones) throw new Error('a breath bed needs its notes');
    return breathBed(g, outs, at, own.tones.pitches);
  }
  if (voice === 'tones') {
    if (!own.tones) throw new Error('a tones bed needs its tones');
    return windHoles(g, outs, at, own.tones.pitches, own.tones.q);
  }
  if (voice === 'chorus') {
    if (!own.chorus) throw new Error('a chorus bed needs its chorus');
    return chorusBed(g, outs, at, own.chorus);
  }
  if (voice === 'bees' || voice === 'bladders' || voice === 'pipes' || voice === 'fronds') {
    if (own.drone?.kind !== voice) throw new Error(`a ${voice} bed needs its drone`);
    return droneBed(g, outs, at, own.drone);
  }
  return BEDS[voice](g, outs, at);
}

/**
 * A full-strength thunder's blast loudness (RMS, 100 dB SPL in the game's scale): -7 dB of full scale; its peaks held
 * 12 dB over it (matched to the owner's recording of a close strike: denser and the roar drowns the blast, sparser and
 * it is all clicks). The mixer's limiter takes what is left over full scale.
 */
export const THUNDER_LOUDNESS = 0.45;
export const THUNDER_CREST = 12;

/**
 * What a hit played: when it ends, and how to stop it before; a thunder's loudness over time (RMS every 0.1 s, as played) for the beds to dip
 * under, and its sound and gain, for the ranges to send back (engine.ts).
 */
export type Played = { end: number; stop(at: number): void; envelope?: Float32Array; buffer?: AudioBuffer; gain?: number };

/**
 * Thunder: its bolt's channel rendered (thunder.ts: every piece's shock wave arriving after its own distance, left or
 * right where it is), made dense (its peaks limited to 12 dB over its blast, as the ear hears one and recordings keep
 * it), its loudness set by its blast's (not its sharpest peak's: a crack is nearly all peak, and the rest came out
 * quiet under the rain), a share into the place's echo, and in the open air into the long echo off the land and the
 * cloud base that rolls it on.
 */
/**
 * A thunder's figures: the model's (THUNDER_TUNING), its flash's own (how crisp its hits, how distinct its peals:
 * score.ts thunderOf), and over them the sound tuner's (its comparisons and sliders).
 */
export function figuresOf(th: Thunder): ThunderTuning {
  const own: Partial<ThunderTuning> = {};
  if (th.bolt.micro !== undefined) own.micro = th.bolt.micro;
  if (th.bolt.beam !== undefined) own.beam = th.bolt.beam;
  if (th.bolt.along !== undefined) own.along = th.bolt.along;
  return { ...THUNDER_TUNING, ...own, ...th.tuning };
}

/** Renders a thunder (render.ts, in the worker), as it comes through what covers the gate, with its `roll` in the open air; `use` plays it (playThunder). */
export function makeThunder(kit: Kit, th: Thunder, through: Through | null, roll: Roll | null, use: (out: Rendered, buffer: AudioBuffer) => void): void {
  // A close one's crack stands higher over the rest (up to 6 dB more within about 300 m of its nearest part, nothing
  // beyond 1.2 km): a ground strike near the gate, or a flash low overhead. Not through water or rock: no crack there.
  const nearest = (th.delay * th.speed) / 1000;
  const close = through ? 0 : Math.min(1, Math.max(0, (1.2 - nearest) / 0.9));
  // (The tuner may ask for the same flash with some figures changed, or at another rate.) Through water or rock it
  // comes from nowhere in particular, or from the cave's opening: its spread narrowed.
  kit.once({ kind: 'thunder', bolt: th.bolt, speed: th.speed, rate: th.rate ?? THUNDER_RATE, figures: figuresOf(th), crest: THUNDER_CREST + 6 * close, width: through?.width ?? 1, ...(roll ? { roll } : {}) }, use);
}

/** Plays a thunder made by makeThunder at `at` (from where it would be by now, if that has passed). */
export function playThunder(kit: Kit, outs: Outs, at: number, th: Thunder, through: Through | null, made: Rendered, buffer: AudioBuffer): Played {
  const g = new Graph(kit.ctx, kit);
  const k = (THUNDER_LOUDNESS * th.level * (through?.level ?? 1)) / (made.loudness || 1);
  const out = g.gain(k);
  out.connect(outs.dry);
  // In the open air its echo is the land's and the cloud base's (the roll, tens to hundreds of ms on), never a
  // room's: the place's short echo made a close crack sound "reverby and tin can" (the owner, 2026-12-05). Under the
  // sea and in a cave, the place's own (the water's, the cave's), as much as what came through gives it.
  if (!outs.roll || !made.roll) {
    const echo = g.gain(through?.echo ?? 0.35);
    out.connect(echo);
    echo.connect(outs.echo);
  } else {
    chain(g.once(bufferOf(kit.ctx, { channels: made.roll, rate: made.rate }), at), g.gain(k * figuresOf(th).echo), outs.roll);
  }
  // Its highs as the water or the rock leaves them: two lowpasses in a row (steep: the crack gone, not just dulled).
  let head: AudioNode = out;
  if (through) {
    const first = g.filter('lowpass', through.cutoff);
    const second = g.filter('lowpass', through.cutoff);
    first.connect(second);
    second.connect(out);
    head = first;
  }
  g.once(buffer, at).connect(head);
  const end = at + (made.roll ? made.roll[0]!.length / made.rate : buffer.duration) + 0.05;
  g.stop(end);
  return { end, stop: (t) => g.stop(t), envelope: made.envelope!.map((v) => v * k), buffer, gain: k };
}

/** A clank of metal far off in the base: a few inharmonic partials (a struck bar's), dulled, mostly echo. */
function clank(g: Graph, outs: Outs, at: number, pan: number, level: number, pitch: number): number {
  const panner = g.panner(pan);
  const dull = g.filter('lowpass', 2200);
  chain(dull, panner);
  const dry = g.gain(0.35);
  const wet = g.gain(1);
  chain(panner, dry, outs.dry);
  chain(panner, wet, outs.echo);
  let end = at;
  for (const [ratio, amp, decay] of [
    [1, 1, 0.9],
    [2.76, 0.6, 0.5],
    [5.4, 0.35, 0.3],
    [8.93, 0.2, 0.18],
  ] as const) {
    const o = g.oscillator('sine', pitch * ratio, at);
    const env = g.gain(0);
    env.gain.setValueAtTime(level * amp, at);
    env.gain.setTargetAtTime(0, at + 0.002, decay / 4);
    chain(o, env, dull);
    end = Math.max(end, at + decay * 1.6);
  }
  g.stop(end);
  return end;
}

/** A heavy door closing far off: a deep thud and its latch, mostly echo. */
function door(g: Graph, outs: Outs, at: number, pan: number, level: number): number {
  const panner = g.panner(pan);
  const dry = g.gain(0.35);
  const wet = g.gain(1);
  chain(panner, dry, outs.dry);
  chain(panner, wet, outs.echo);
  const thud = g.gain(0);
  thud.gain.setValueAtTime(0, at);
  thud.gain.linearRampToValueAtTime(level * 3, at + 0.01);
  thud.gain.setTargetAtTime(0, at + 0.02, 0.09);
  chain(g.loop('brown', at), g.filter('lowpass', 180), thud, panner);
  const latch = g.gain(0);
  const click = at + 0.12;
  latch.gain.setValueAtTime(0, click);
  latch.gain.linearRampToValueAtTime(level * 0.6, click + 0.002);
  latch.gain.setTargetAtTime(0, click + 0.003, 0.004);
  chain(g.loop('white', at), g.filter('bandpass', 3000, 2), latch, panner);
  const end = at + 0.7;
  g.stop(end);
  return end;
}

/** Plays a hit at `at`, at once (a thunder is rendered first: makeThunder, playThunder). */
export function playHit(kit: Kit, hit: Exclude<Hit, { voice: 'thunder' }>, outs: Outs, at: number): Played {
  const g = new Graph(kit.ctx, kit);
  const end =
    hit.voice === 'song' ? songHit(g, outs, at, hit)
    : hit.voice === 'strike' ? strikeHit(g, outs, at, hit)
    : hit.voice === 'clank' ? clank(g, outs, at, hit.pan, hit.level, hit.pitch)
    : door(g, outs, at, hit.pan, hit.level);
  return { end, stop: (t) => g.stop(t) };
}
