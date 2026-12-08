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
import { plantBed } from './plantVoices.ts';
import { growlBed, tempestBed } from './tempestVoices.ts';
import { WATER_SPEED } from './world.ts';
import type { Plant } from './plants.ts';

/** The air's loop brought to -14 dB (RMS 0.2) at level 1 through the rush's band. */
const AIR = 7.7;


/**
 * The wind itself, from its speed (m/s, shared windAt: the weather's wind with its gusts); what grows in it is its own
 * (plantVoices.ts). All of it from one loop of turbulent air (plants.ts airLoop), by what the land does to it (world.ts
 * Relief):
 * - the air's rush, its band rising and widening with the speed, lower over smooth ground (a salt flat, ice, sand), less
 *   where trees and grass shelter the gate;
 * - over rough ground (rocks, cinders), a hoarse hiss over it;
 * - from about 5 m/s, hollows (a canyon's walls, sea cliffs, crevasses) moaning at their own notes, a little sharper as it
 *   blows; into the place's echo too;
 * - over about 9 m/s, the whistle of edges: aeolian tones at 0.2 times the speed over their thickness (Strouhal), so they
 *   rise and fall with the gusts; and a gale's buffets, low and heavy.
 */
function wind(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  out.connect(outs.dry);
  const air = g.loop('air', at);
  const rush = g.filter('bandpass', 300, 0.8);
  const rushGain = g.gain();
  // (Its highs fall off faster than a pink noise's: far off, the air takes them.)
  chain(air, rush, g.filter('lowpass', 3500, 0.5), rushGain, out);
  const hiss = g.part((p) => {
    const band = p.filter('bandpass', 1200, 0.5);
    const gain = p.gain();
    p.feed(air, band);
    chain(band, gain, out);
    return { band, gain };
  });
  const buffets = g.part((p) => {
    const low = p.filter('lowpass', 70);
    const gain = p.gain();
    p.feed(air, low);
    chain(low, gain, out);
    return gain;
  });
  const hollows = [-0.5, 0.5].map((side) =>
    g.part((p) => {
      const tone = p.filter('bandpass', 120, 9);
      const gain = p.gain();
      const pan = p.panner(side);
      p.feed(air, tone);
      chain(tone, gain, pan, out);
      const wet = p.gain();
      chain(pan, wet, outs.echo);
      return { tone, gain, wet };
    }),
  );
  // Two whistles, two edges' thickness.
  const whistles = [0.4, -0.4].map((side, i) =>
    g.part((p, t) => {
      const tone = i === 0 ? p.filter('bandpass', 400, 35) : p.filter('bandpass', 250, 25);
      const gain = p.gain();
      p.feed(air, tone);
      chain(tone, gain, p.panner(side), out);
      return { tone, gain, wander: p.wander(tone.frequency, 0.01, 0, t) };
    }),
  );
  return {
    set(level, p, t) {
      const v = p.speed ?? 0;
      const s = clamp01(v / GALE);
      const rough = p.rough ?? 0.3, hollow = p.hollow ?? 0, keen = p.keen ?? 0, open = p.open ?? 1;
      to(out.gain, level * AIR, t);
      to(rush.frequency, (160 + 26 * v) * (0.7 + 0.6 * rough), t);
      to(rush.Q, 0.9 - 0.4 * s, t);
      to(rushGain.gain, (0.35 + 0.65 * open) * (1 - 0.35 * s), t);
      const h = hiss.on(rough > 0.35, t);
      if (h) {
        to(h.band.frequency, 900 + 90 * v, t);
        to(h.gain.gain, (rough - 0.35) * (0.3 + 0.6 * s), t);
      }
      const heavy = 0.5 * (0.4 + 0.6 * open) * clamp01((v - 10) / 12) ** 1.5;
      const b = buffets.on(heavy > 0, t);
      if (b) to(b.gain, heavy, t);
      const moaning = 2.4 * hollow * clamp01((v - 4) / 12) ** 1.2;
      [p.note1 ?? 90, p.note2 ?? 130].forEach((note, i) => {
        const m = hollows[i]!.on(moaning > 0, t);
        if (!m) return;
        to(m.tone.frequency, note * (0.9 + 0.35 * s), t);
        to(m.gain.gain, moaning * (i === 0 ? 1 : 0.7), t);
        // (The echo takes it as the bed plays it.)
        to(m.wet.gain, 0.5 * level * AIR, t);
      });
      const whistling = keen * 5 * clamp01((v - 9) / 12) ** 1.5;
      [p.edge1 ?? 6, p.edge2 ?? 15].forEach((edge, i) => {
        const w = whistles[i]!.on(whistling > 0, t);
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

/** What falls in sheets (score.ts sheetOf): its loudness (`gain`, at `loud`) following them, now and half a second on; its side as each crosses. */
function inSheets(gain: AudioParam, balance: AudioParam, loud: number, p: Record<string, number>, t: number) {
  [p.sheet ?? 0, p.next ?? 0].forEach((dB, k) => to(gain, loud * 10 ** (dB / 20), t + 0.5 * k, 0.45));
  to(balance, p.lean ?? 0, t, 0.9);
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
  const balance = g.panner(0);
  byBlock(balance.pan);
  chain(out, balance);
  g.rounded(balance, outs.dry);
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
  // A violent world's deluge: water coming down in masses and running off everything, its weight drumming.
  const deluge = g.part((q, t) => {
    const gain = q.gain();
    chain(q.loop('torrent', t), q.filter('lowpass', 2600, 0.5), gain, out);
    const drum = q.gain();
    chain(q.loop('air', t), q.filter('lowpass', 150), drum, out);
    return { gain, drum };
  });
  const ticks = g.part((q, t) => {
    const gain = q.gain();
    chain(q.loop('patter', t, 1.7), q.filter('highpass', 4500), gain, out);
    return gain;
  });
  return {
    set(level, p, t) {
      // (A sheet is thicker, not only louder.)
      const r = (p.rain ?? 0) * (1 + 0.035 * (p.sheet ?? 0));
      const methane = (p.methane ?? 0) > 0;
      const slow = methane ? 0.55 : 1;
      const muffled = 1 - 0.85 * (p.snow ?? 0);
      const gust = p.gust ?? 1;
      inSheets(out.gain, balance.pan, level * 2.2, p, t);
      // (A violent storm's is heavy, not hissy: the storm the owner gave as the result to aim for has no more above 4 kHz than under 1.)
      const heavy = p.heavy ?? 0;
      // (Near full scale with its thunder: through the limiter.)
      if (heavy > 0.05) outs.storm?.();
      to(hissHigh.frequency, methane ? 3000 : 8000 - 3800 * heavy, t);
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
        [leaves, 2600, (p.leaves ?? 0) * (1 - 0.35 * heavy)],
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
      for (const body of bodies) to(body.frequency, Math.max(60 * 8 ** (open * (1 - 0.6 * heavy)), 60 * 2.5 ** heavy), t);
      const film = p.puddle ?? 0;
      [open * (0.35 + 0.25 * r), 0.6 * open * clamp01((r - 0.08) / 0.5), 0.55 * open * clamp01((r - 0.5) / 0.4), film * (0.4 + 0.35 * r), 0.6 * film * clamp01((r - 0.4) / 0.4)].forEach((loud, i) => {
        const field = water[i]!.on(loud > 0.01, t);
        if (!field) return;
        to(field.source.playbackRate, slow, t);
        to(field.gain.gain, loud, t);
      });
      const pours = muffled * (p.deluge ?? 0) * r;
      const masses = deluge.on(pours > 0.01, t);
      if (masses) {
        to(masses.gain.gain, 0.4 * pours * (1 - 0.15 * heavy), t);
        to(masses.drum.gain, 0.7 * pours * (1 - 0.35 * heavy), t);
      }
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
      const shaken = Math.max(1.6 * clamp01(p.shake ?? 0) * clamp01(rate * 2), 1.2 * clamp01((rate - 0.45) / 0.5));
      const loose = shower.on(shaken > 0.02, t);
      if (loose) {
        to(loose.source.playbackRate, pitch, t);
        to(loose.gain.gain, shaken, t);
      }
    },
    stop: (t) => g.stop(t),
  };
}

/** How loud a violent hail's shattering stones are over its patter. */
const SHATTER = 2;

/**
 * Hail: as the rain is made, but harder and fuller (the owner: "like rain but a bit more solid"). Its stones' patter on
 * what is there (textures.ts hailstones: rock's taps, the ground's thuds, the leaves' slaps; waterDrops.ts hailPlunge: the water's),
 * each surface by its share of the ground (built when first heard); three layers as it thickens (one from the first
 * stones, a second from 0.3, a third from 0.6, each from its own point in the texture, a shade faster or slower);
 * over a hiss of the countless far ones, fuller than the rain's. Lying snow takes the rock under it and muffles all.
 * A violent world's (`fierce`) is faster and higher, not heavier (the owner, 2026-12-07: "heavy hail storm sounds much higher
 * pitched and fast paced"): three more layers, all of them quicker, more and more of it ice clattering on the ice that lies there; and big stones shattering close by (tempest.ts).
 */
function hail(g: Graph, outs: Outs, at: number): BedPlayer {
  const out = g.gain();
  const balance = g.panner(0);
  byBlock(balance.pan);
  chain(out, balance);
  g.rounded(balance, outs.dry);
  const muffle = g.filter('lowpass', 16000);
  muffle.connect(out);
  const surfaces = new Map<HailSurface | 'water' | 'puddle', { share: GainNode; layers: Part<{ gain: GainNode; source: AudioBufferSourceNode; rate: number }>[] }>();
  const hissBand = g.filter('lowpass', 6000);
  const hiss = g.gain();
  chain(hissBand, hiss, muffle);
  // A violent world's: big stones close by, shattering as they hit.
  const shattering = [1, 1.13].map((rate) =>
    g.part((q, t) => {
      const gain = q.gain();
      const source = q.loop('shatter', t, rate);
      chain(source, gain, muffle);
      return { gain, source };
    }),
  );
  // The hiss swells and eases as the cells pass.
  const hissWander = g.wander(hiss.gain, 0.006, 0, at);
  // Each side its own hiss, down to the many stones' thrum, as the rain's.
  for (const [rate, pan] of [[0.93, -1], [0.9, 1]] as const) chain(g.loop('pink', at, rate), g.filter('highpass', 60), g.panner(pan), hissBand);
  return {
    set(level, p, t) {
      const snow = clamp01(p.snow ?? 0);
      const fierce = clamp01(p.fierce ?? 0);
      const bare = 1 - 0.7 * fierce * (1 - snow);
      const shares: Record<HailSurface | 'water' | 'puddle', number> = { hard: (p.hard ?? 0) * (1 - snow) + (p.soft ?? 0) * (1 - bare), soft: (p.soft ?? 0) * bare + (p.hard ?? 0) * snow, leaves: p.leaves ?? 0, water: p.water ?? 0, puddle: p.puddle ?? 0 };
      const sum = Object.values(shares).reduce((a, b) => a + b, 0) || 1;
      // (A sheet is thicker and drives harder, not only louder.)
      const thick = clamp01((p.hail ?? 0) * (1 + 0.035 * (p.sheet ?? 0)));
      const quick = 1 + 0.01 * (p.sheet ?? 0);
      const layers = [Math.min(1, thick * 3), clamp01((thick - 0.3) / 0.35), clamp01((thick - 0.6) / 0.3), ...[0.1, 0.3, 0.5].map((from) => clamp01((thick * fierce - from) / 0.3))];
      for (const surface of Object.keys(shares) as (keyof typeof shares)[]) {
        const share = shares[surface] / sum;
        let playing = surfaces.get(surface);
        if (!playing && share > 0.03) {
          playing = { share: g.gain(), layers: [] };
          const into = playing.share;
          into.connect(muffle);
          for (const rate of [1, 1.06, 0.95, 1.17, 1.24, 1.11]) {
            playing.layers.push(
              g.part((q, start) => {
                const gain = q.gain();
                const source = q.loop(surface === 'water' ? 'hailWater' : surface === 'puddle' ? 'hailPuddle' : HAIL[surface].buffer, start, rate);
                chain(source, gain, into);
                return { gain, source, rate };
              }),
            );
          }
          surfaces.set(surface, playing);
        }
        if (!playing) continue;
        // By power: the surfaces' stones are each their own, so their shares add as energies.
        to(playing.share.gain, Math.sqrt(share), t);
        playing.layers.forEach((part, k) => {
          // (The fierce ones only where enough of it falls.)
          const layer = part.on(layers[k]! > 0 && (k < 3 || share > 0.15), t);
          if (!layer) return;
          to(layer.gain.gain, layers[k]! * (1 - 0.45 * fierce), t);
          to(layer.source.playbackRate, layer.rate * (1 + 0.32 * fierce) * quick, t);
        });
      }
      const hits = thick * fierce * (1 - 0.8 * snow);
      shattering.forEach((part, k) => {
        const near = part.on(hits > 0.02, t);
        if (!near) return;
        to(near.gain.gain, SHATTER * hits, t);
        to(near.source.playbackRate, [1, 1.13][k]! * quick, t);
      });
      inSheets(out.gain, balance.pan, level * 1.6, p, t);
      to(hissBand.frequency, ((shares.hard * 7000 + shares.leaves * 6000 + shares.soft * 4000 + (shares.water + shares.puddle) * 5000) / sum) * (1 + 0.5 * fierce), t);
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

const BEDS: Record<Exclude<BedVoice, 'plants' | 'chorus' | Drone['kind'] | 'texture' | 'wash' | 'tones' | 'sea' | 'steam' | 'falls' | 'breath'>, (g: Graph, outs: Outs, at: number) => BedPlayer> = { wind, rain, drip, hail, drift, ash, roomTone, hum, tempest: tempestBed, growl: growlBed };

type Own = { chorus?: Chorus; drone?: Drone; texture?: Texture; tones?: { pitches: number[]; q: number }; plant?: Plant };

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
  if (voice === 'plants') {
    if (!own.plant) throw new Error('a plants bed needs its plant');
    return plantBed(g, outs, at, own.plant);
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
  if (voice === 'bees' || voice === 'bladders' || voice === 'pipes') {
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
  kit.once({ kind: 'thunder', bolt: th.bolt, speed: th.water ? WATER_SPEED : th.speed, rate: th.rate ?? THUNDER_RATE, figures: figuresOf(th), crest: THUNDER_CREST + 6 * close, width: through?.width ?? 1, ...(roll ? { roll } : {}) }, use);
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
