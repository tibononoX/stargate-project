// Water, wherever it moves, bubble by bubble and splash by splash (the owner, 2026-12-06: "do a pass on all liquid sounds
// to make them sound much more realistic too"), from the parts waterDrops.ts makes the rain of. Nothing recorded. Pure:
// the textures' loops (groundTextures.ts), a torrent's and the far surf's, and the events made one by one: a wave, a
// geyser, the gate's rush of bubbles under the sea (render.ts, in the worker).
//
// What makes water sound like water is the air in it: each bubble rings at its size for a few cycles. And that it comes
// in groups: a brook babbles because one hollow pinches off a run of bubbles of about one size, then another; marsh gas
// comes up in trains from one spot; a small wave gurgles out from under the bank it slapped.
import { seededRandom } from '@stargate/shared/random';
import { blub } from './undersea.ts';
import { Field, between, place, plunge, scaled, spray, soften } from './waterDrops.ts';

/** The textures that are water (ground.ts TextureId). */
export type LiquidId = 'lapping' | 'bubbles' | 'springs' | 'seaBubbles' | 'drips' | 'trickle' | 'stream';
/** Each one's loop (s). */
export const LIQUID_SECONDS: Record<LiquidId, number> = { lapping: 15, bubbles: 18, springs: 8, seaBubbles: 21, drips: 19, trickle: 9, stream: 11 };
export const isLiquid = (id: string): id is LiquidId => id in LIQUID_SECONDS;

const side = (pan: number) => Math.max(-1, Math.min(1, pan));
/** A big bubble is no sphere: it wobbles, tears, dies sooner (from 4 mm up). */
const torn = (radius: number) => Math.max(1, (radius / 0.004) ** 0.8);

/** A run of bubbles of about one size from one spot: `n` of them, `gap` s apart. */
function run(field: Field, at: number, gain: number, pan: number, n: number, radius: number, gap: number, rise = 0.12) {
  const { random } = field;
  let when = at;
  for (let k = 0; k < n; k++) {
    const r = radius * between(random, 0.75, 1.3);
    field.bubble(when, gain * between(random, 0.35, 1), side(pan + 0.12 * (random() - 0.5)), r, rise * random(), torn(r));
    when += gap * between(random, 0.4, 1.7);
  }
}

/** One loop of a liquid texture: `tune` its planet's own (its bubbles a little bigger or smaller). */
export function liquidField(id: LiquidId, rate: number, seconds: number, seed: number, layer: number): [Float32Array, Float32Array] {
  const field = new Field(rate, seconds, seededRandom(seed, 70 + layer));
  const own = seededRandom(seed, 601);
  const tune = 2 ** ((own() - 0.5) * 0.5);
  const { random } = field;
  const each = (perSecond: number, event: (at: number) => void) => {
    for (let k = Math.round(perSecond * seconds); k > 0; k--) event(random() * seconds);
  };
  if (id === 'lapping') {
    // Small waves coming in, one every couple of seconds, now and then two together; each a slosh up the bank, sometimes
    // its slap, and the water gurgling back out of what it filled.
    const waves = Math.round(seconds / 2.1);
    for (let w = 0; w < waves; w++) {
      const at = ((w + 0.8 * (random() - 0.5)) * seconds) / waves;
      const { pan, gain } = place(random, 2, 7);
      const a = gain * between(random, 0.35, 1);
      for (const way of [-0.25, 0.25]) field.burst(at, 0.5 * a, side(pan + way), between(random, 0.1, 0.26), 280, scaled(random, 900, 2400), between(random, 0.07, 0.18));
      if (random() < 0.4) {
        const slap = at + between(random, 0.08, 0.22);
        field.burst(slap, 1.1 * a, pan, between(random, 0.008, 0.02), 250, 1800, 0.002);
        field.knock(slap, 0.35 * a, pan, [[between(random, 120, 230), 0.7, 1]]);
      }
      let gurgle = at + between(random, 0.15, 0.45);
      for (let k = 1 + Math.floor(3 * random()); k > 0; k--) {
        run(field, gurgle, 0.7 * a, pan, 2 + Math.floor(6 * random()), tune * scaled(random, 0.0014, 0.006), between(random, 0.025, 0.07));
        gurgle += between(random, 0.15, 0.5);
      }
      spray(field, at + 0.15, 0.4 * a, pan, Math.floor(6 * random()), 0.7);
    }
    each(3, (at) => field.bubble(at, between(random, 0.02, 0.09), random() * 2 - 1, scaled(random, 0.0006, 0.002), 0.1 * random()));
  } else if (id === 'bubbles') {
    // Marsh gas: let go by the mud in trains, one spot then another, a lone one between; each breaks with a small spit.
    const spots = Array.from({ length: 4 }, () => place(random, 2, 8));
    each(0.32, (at) => {
      const { pan, gain } = spots[Math.floor(random() * spots.length)]!;
      const size = tune * scaled(random, 0.003, 0.012);
      let when = at;
      for (let k = 1 + Math.floor(9 * random() ** 2); k > 0; k--) {
        const r = size * between(random, 0.6, 1.35);
        const a = gain * between(random, 0.4, 1);
        field.bubble(when, a, pan, r, between(random, 0.08, 0.22), 1.6 * torn(r));
        field.burst(when + between(random, 0.004, 0.015), 0.22 * a, pan, between(random, 0.0006, 0.002), 1200, 7000);
        if (random() < 0.5) run(field, when + 0.01, 0.35 * a, pan, 1 + Math.floor(3 * random()), r * 0.3, 0.02);
        when += between(random, 0.05, 0.32);
      }
    });
  } else if (id === 'springs') {
    // Water boiling up in a few vents, in surges: the fine bubbles' rush, the big ones heaving through, the splashes.
    const vents = Array.from({ length: 6 }, (_, v) => ({ ...place(random, 2.5, 9), pan: (v % 2 ? 1 : -1) * between(random, 0.45, 1), phase: random() * 2 * Math.PI, beats: 2 + Math.floor(5 * random()) }));
    const surging = (perSecond: number, event: (at: number, pan: number, gain: number) => void) =>
      each(perSecond, (at) => {
        const vent = vents[Math.floor(random() * vents.length)]!;
        const surge = 0.5 + 0.5 * Math.sin((2 * Math.PI * vent.beats * at) / seconds + vent.phase);
        if (random() < 0.25 + 0.75 * surge) event(at, side(vent.pan + 0.25 * (random() - 0.5)), vent.gain * (0.5 + 0.5 * surge));
      });
    surging(330, (at, pan, gain) => field.bubble(at, gain * between(random, 0.08, 0.5, 2), pan, tune * scaled(random, 0.0007, 0.004, 1.2), 0.15 * random()));
    surging(34, (at, pan, gain) => {
      const r = tune * scaled(random, 0.004, 0.015, 1.3);
      field.bubble(at, gain * between(random, 0.35, 1), pan, r, between(random, 0.05, 0.25), 1.4 * torn(r));
    });
    surging(26, (at, pan, gain) => field.burst(at, gain * between(random, 0.15, 0.7), pan, scaled(random, 0.004, 0.02), 450, scaled(random, 1800, 6000), 0.002));
  } else if (id === 'seaBubbles') {
    // Under the sea: a column of air let go from the bottom now and then, rumbling up past and away: great dull bubbles
    // tumbling over each other (undersea.ts blub), the small ones only a seethe among them.
    const columns = Math.max(1, Math.round(seconds / 10));
    for (let c = 0; c < columns; c++) {
      const at = ((c + 0.7 * (random() - 0.5)) * seconds) / columns;
      const pan = between(random, -0.25, 0.25);
      const length = between(random, 1.1, 3.4);
      const size = tune * scaled(random, 0.007, 0.015);
      const loud = between(random, 0.45, 1);
      for (let t = 0; t < length; t += between(random, 0.035, 0.13)) {
        const near = Math.sin(Math.PI * Math.min(1, t / length) ** 0.6) ** 1.5;
        blub(field, at + t, loud * near * between(random, 0.35, 1), side(pan + 0.2 * (random() - 0.5)), size * scaled(random, 0.6, 1.7));
        field.burst(at + t, 0.25 * loud * near, side(pan + 0.4 * (random() - 0.5)), between(random, 0.03, 0.08), 110, 420, 0.02);
      }
    }
    soften(field, 420);
  } else if (id === 'drips') {
    // A cave's drip points, each as steady as a drip is: into a pool (always about the same bubble), on wet rock, into a
    // shallow film. Short and dry: the ringing is the cave's.
    const points = 3 + Math.floor(own() * 4);
    for (let p = 0; p < points; p++) {
      const pan = (own() < 0.5 ? -1 : 1) * (0.15 + 0.75 * own());
      const lands = p === 0 ? 0 : own();
      const radius = tune * scaled(own, 0.0009, 0.003);
      const closes = between(own, 0.012, 0.03);
      const count = Math.max(1, Math.round(seconds / scaled(own, 0.9, 8)));
      const loud = between(own, 0.45, 1);
      const phase = random() * seconds;
      for (let k = 0; k < count; k++) {
        const at = phase + ((k + 0.06 * (random() - 0.5)) * seconds) / count;
        const a = loud * between(random, 0.8, 1);
        if (lands < 0.65) {
          plunge(field, at, a, pan, { radius: [radius * 0.96, radius * 1.04], often: 0.93, splash: 0.25, after: [closes * 0.95, closes * 1.05] });
          spray(field, at, 0.25 * a, pan, Math.floor(4 * random()), 0.2);
        } else {
          field.burst(at, 1.2 * a, pan, scaled(random, 0.0006, 0.0018), 700, lands < 0.85 ? 6000 : 9000);
          field.knock(at, 0.3 * a, pan, [[between(random, 500, 1400), 1.2, 1]]);
          spray(field, at, 0.5 * a, pan, 1 + Math.floor(5 * random()), 0.1);
        }
      }
    }
  } else if (id === 'stream') {
    // A stream somewhere in a cave's passages: over two sills into its pools, gulping air; its small sounds lost on the way.
    for (let f = 0; f < 2; f++) {
      const pan = f === 0 ? -0.35 : 0.3;
      each(7, (at) => run(field, at, between(random, 0.25, 1), pan, 3 + Math.floor(8 * random()), tune * scaled(random, 0.0035, 0.011, 1.2), scaled(random, 0.014, 0.05)));
      each(26, (at) => field.burst(at, between(random, 0.15, 0.5), side(pan + 0.5 * (random() - 0.5)), scaled(random, 0.02, 0.09), 180, scaled(random, 600, 1700), 0.015));
    }
  } else {
    // Meltwater running over ice: three small falls, each babbling (runs of bubbles, the hollow's size of the moment)
    // over its own fine rush.
    for (let f = 0; f < 3; f++) {
      const { pan, gain } = place(random, 1.5, 5);
      each(6, (at) => run(field, at, gain * between(random, 0.25, 0.9), pan, 3 + Math.floor(9 * random()), tune * scaled(random, 0.0009, 0.0048, 1.2), scaled(random, 0.008, 0.03)));
      each(60, (at) => field.bubble(at, gain * between(random, 0.05, 0.3, 2), side(pan + 0.2 * (random() - 0.5)), tune * scaled(random, 0.0005, 0.0018), 0.1 * random()));
      each(9, (at) => field.burst(at, gain * between(random, 0.1, 0.4), pan, scaled(random, 0.003, 0.014), 700, scaled(random, 2500, 8000), 0.0015));
    }
  }
  return [field.left, field.right];
}

/** A torrent falling (a moulin's): the splashes and the great masses of air it drags down, over a voice's roar. A loop. */
export function torrent(field: Field, seconds: number) {
  const { random } = field;
  const each = (perSecond: number, event: (at: number) => void) => {
    for (let k = Math.round(perSecond * seconds); k > 0; k--) event(random() * seconds);
  };
  each(800, (at) => field.bubble(at, between(random, 0.05, 0.6, 2), random() * 1.6 - 0.8, scaled(random, 0.0006, 0.004), 0.1 * random()));
  each(110, (at) => {
    const r = scaled(random, 0.004, 0.014);
    field.bubble(at, between(random, 0.2, 0.9), random() * 1.4 - 0.7, r, 0.1 * random(), 1.5 * torn(r));
  });
  each(160, (at) => field.burst(at, between(random, 0.1, 0.8, 1.5), random() * 1.8 - 0.9, scaled(random, 0.003, 0.03), 300, scaled(random, 1500, 8000), 0.002));
}

/** The far surf along a shore: breakers hundreds of metres off, each swelling, running along the beach, dying; more than one at a time. A loop. */
export function farSurf(field: Field, seconds: number) {
  const { random } = field;
  const waves = Math.round(seconds / 2.6);
  for (let w = 0; w < waves; w++) {
    const at = ((w + 0.9 * random()) * seconds) / waves;
    const from = random() * 2 - 1;
    const way = (random() < 0.5 ? -1 : 1) * between(random, 0.3, 1);
    const a = between(random, 0.25, 1);
    const high = scaled(random, 180, 600);
    // (Four stretches of beach, one after the other.)
    for (let k = 0; k < 4; k++) field.burst(at + k * between(random, 0.35, 0.8), a * (1 - 0.15 * k), side(from + (way * k) / 3), between(random, 0.7, 1.5), 60, high, between(random, 0.5, 1.4));
  }
}

/** The events of water made one by one. */
export type WaterEvent = { of: 'wave'; size: number; cliffs: boolean; seed: number } | { of: 'geyser'; seed: number } | { of: 'rush'; seed: number };

const CRASH = 1.35;
/** A geyser's course (s): its first heaves, its jet held, and all of it to the last of its water. */
export function geyserCourse(seed: number) {
  const random = seededRandom(seed, 83);
  const lead = between(random, 5, 9);
  const hold = between(random, 11, 24);
  return { lead, hold, length: lead + hold + 9 };
}
/** How long each lasts (s); when a wave breaks in it. */
export const waterSeconds = (event: WaterEvent) => (event.of === 'wave' ? 9.5 : event.of === 'rush' ? 4 : geyserCourse(event.seed).length);
export const WAVE_BREAKS = CRASH;

/**
 * A wave on the shore: it heaves up, breaks from one end to the other (each stretch its thump, its roar, its spray), its
 * foam fizzes as it runs up the sand and dies, and the water drains back through it. Against cliffs: a boom, the
 * spray thrown up and raining back, the water sucked out of the rocks.
 */
function wave(field: Field, size: number, cliffs: boolean, heavy = 0) {
  const { random } = field;
  const way = random() < 0.5 ? -1 : 1;
  const start = -way * between(random, 0.3, 0.9);
  for (const pan of [-0.5, 0.5]) field.burst(0.1, 1.3, pan, 0.4, 70, 420, CRASH - 0.1);
  const stretches = cliffs ? 5 : 12;
  const sweep = cliffs ? 0.25 : between(random, 0.5, 1.5);
  // A violent storm's: metres of water falling on the shore, the ground shaking under it, then tumbling on in a roar, one fall after another.
  for (let k = Math.round(9 * heavy), t = CRASH; k > 0; k--, t += between(random, 0.12, 0.5)) {
    const a = heavy * size * between(random, 0.5, 1) * Math.exp(-(t - CRASH) / 2.4);
    const pan = side(start + way * (t - CRASH) * 0.7);
    const low = scaled(random, 44, 62);
    field.knock(t, 2 * a, pan * 0.4, [[low, 1.6, 0.7], [1.9 * low, 1.5, 1], [3.3 * low, 1.4, 0.7]]);
    field.burst(t, 11 * a, pan * 0.6, scaled(random, 0.3, 0.9), 70, scaled(random, 260, 560), between(random, 0.015, 0.06));
    field.burst(t, 2 * a, pan, scaled(random, 0.4, 1), 250, scaled(random, 900, 2400), between(random, 0.03, 0.12));
  }
  for (let k = 0; k < stretches; k++) {
    const at = CRASH + (sweep * (k + 0.5 * random())) / stretches;
    const pan = side(start + (way * 1.5 * k) / stretches);
    const a = size * between(random, 0.6, 1) * (cliffs ? 1.6 : 1);
    field.knock(at, (cliffs ? 1.6 : 0.7) * a, pan * 0.5, [[cliffs ? between(random, 32, 52) : between(random, 55, 95), cliffs ? 3 : 1, 1]]);
    field.burst(at, 2.4 * a, pan, between(random, 0.3, 0.75), 70, scaled(random, 350, 1100), between(random, 0.02, 0.07));
    field.burst(at + 0.06, 0.4 * a, pan, between(random, 0.2, 0.5), 1500, 7000, 0.08);
    for (let s = 0; s < 9; s++) field.burst(at + between(random, 0, 0.5, 1.5), a * between(random, 0.2, 0.9), side(pan + 0.3 * (random() - 0.5)), scaled(random, 0.004, 0.025), 350, scaled(random, 1500, 6000), 0.002);
  }
  // The air it drowned: the big bubbles first, the small ones after.
  for (let k = Math.round(650 * size); k > 0; k--) {
    const late = -0.75 * Math.log(1 - 0.98 * random());
    const r = scaled(random, 0.0005, 0.009 / (1 + 2 * late));
    field.bubble(CRASH + sweep * random() + late, size * between(random, 0.04, 0.35, 2), random() * 2 - 1, r, 0.1 * random(), torn(r));
  }
  if (cliffs) {
    for (let k = Math.round(420 * size); k > 0; k--) field.burst(CRASH + 0.5 + between(random, 0, 2.6, 1.2), size * between(random, 0.12, 0.9, 2), random() * 2 - 1, scaled(random, 0.001, 0.007), 700, scaled(random, 2500, 9000), 0.0006);
    for (let k = 0; k < 7; k++) run(field, CRASH + between(random, 1.8, 5.5), size * between(random, 0.2, 0.6), random() * 1.6 - 0.8, 4 + Math.floor(10 * random()), scaled(random, 0.004, 0.013), between(random, 0.03, 0.09), 0.2);
    // The water churning at their foot all the while.
    for (const pan of [-0.6, 0.6]) for (const [late, gain] of [[0.5, 0.6], [2.3, 0.4], [4, 0.25]] as const) field.burst(CRASH + late, gain * size, pan, between(random, 0.8, 1.1), 200, 2000, 0.8);
    return;
  }
  // Up the sand, hissing; the foam's thousand small pops, fewer and fewer; then back, draining through it.
  for (const pan of [-0.7, 0, 0.7]) {
    field.burst(CRASH + sweep * 0.6 + 0.2 * random(), 0.75 * size, pan, between(random, 0.8, 1.2), 900, 5500, 0.8);
    field.burst(CRASH + sweep * 0.6 + between(random, 2, 2.6), 0.5 * size, pan, between(random, 0.9, 1.2), 450, 3200, 1);
  }
  for (let k = Math.round(2600 * size); k > 0; k--) {
    const at = CRASH + sweep * random() + 0.5 - 1.5 * Math.log(1 - 0.97 * random());
    if (random() < 0.5) field.bubble(at, size * between(random, 0.05, 0.25, 2), random() * 2 - 1, scaled(random, 0.0003, 0.0009), 0);
    else field.burst(at, size * between(random, 0.07, 0.35, 2), random() * 2 - 1, between(random, 0.0002, 0.0006), 3000, 11000);
  }
  for (let k = 0; k < 9; k++) run(field, CRASH + between(random, 2.6, 6), size * between(random, 0.05, 0.16), random() * 2 - 1, 3 + Math.floor(8 * random()), scaled(random, 0.001, 0.0035), 0.03);
}

/** A geyser: its water heaving and slopping over first, then the jet, in pulses, its water raining back; the steam; the last gulps. */
function geyser(field: Field, seed: number) {
  const { random } = field;
  const { lead, hold } = geyserCourse(seed);
  const heaves = 5 + Math.floor(6 * random());
  for (let k = 0; k < heaves; k++) {
    // Each nearer the next, and bigger.
    const grown = (k + 1) / heaves;
    const at = lead * (1 - (1 - k / heaves) ** 1.3) + 0.3 * random();
    run(field, at, 0.35 + 0.4 * grown, 0.4 * (random() - 0.5), 4 + Math.floor(8 * random()), scaled(random, 0.008, 0.022), between(random, 0.05, 0.12), 0.2);
    field.burst(at + 0.15, 0.6 * grown, 0.3 * (random() - 0.5), between(random, 0.12, 0.35), 250, 2800, 0.06);
    spray(field, at + 0.3, 0.6 * grown, 0, 8, 0.8);
  }
  for (const pan of [-0.35, 0.35]) {
    // The jet: puff upon puff, thick at first; its steam over it, lasting after the water.
    for (let t = lead; t < lead + hold; t += between(random, 0.16, 0.5)) {
      const full = Math.min(1, (t - lead) / 1.5) * Math.min(1, (lead + hold - t) / 4 + 0.15);
      field.burst(t, full * between(random, 0.4, 1), pan, between(random, 0.2, 0.4), 70, scaled(random, 700, 2600), between(random, 0.05, 0.15));
    }
    for (let t = lead + 1; t < lead + hold + 4; t += 0.8) field.burst(t, 0.28 * Math.min(1, (lead + hold + 5 - t) / 5), pan * 2, 0.6, 1800, 9000, 0.5);
  }
  // Its water coming down: heavy splats on rock and in its pool.
  for (let k = Math.round(120 * hold); k > 0; k--) {
    const u = random();
    const at = lead + 1.6 + u * (hold + 1.5);
    const a = between(random, 0.1, 0.65, 2) * Math.min(1, 4 * u) * Math.min(1, 4 * (1 - u) + 0.1);
    const pan = random() * 1.6 - 0.8;
    field.burst(at, a, pan, scaled(random, 0.0012, 0.009), 500, scaled(random, 2000, 8000), 0.0006);
    if (random() < 0.3) field.bubble(at + 0.015, 0.6 * a, pan, scaled(random, 0.0008, 0.005), 0.1);
  }
  for (let k = 0; k < 5; k++) run(field, lead + hold + between(random, 1.5, 6), between(random, 0.2, 0.5), 0.3 * (random() - 0.5), 3 + Math.floor(7 * random()), scaled(random, 0.008, 0.02), between(random, 0.07, 0.16), 0.2);
}

/** The kawoosh under the sea: a great mass of air torn loose, its biggest bubbles first, streaming up for seconds. */
function rush(field: Field) {
  const { random } = field;
  for (const pan of [-0.6, 0.6]) field.burst(0, 0.8, pan, 0.5, 120, 1400, 0.12);
  for (let k = 0; k < 1500; k++) {
    const late = -0.65 * Math.log(1 - 0.985 * random());
    const r = scaled(random, 0.002, Math.max(0.004, 0.03 / (1 + 2 * late)));
    field.bubble(0.05 + late, between(random, 0.06, 0.5, 1.6), random() * 2 - 1, r, 0.08 * random(), torn(r));
  }
}

/** An event of water, stereo: its loudest second at -16 dB (RMS), as every strike's (ground.ts STRIKE_TRIM), its peaks rounded off. */
export function waterEvent(event: WaterEvent, rate: number): [Float32Array, Float32Array] {
  // (A tail of silence to wrap into: what rings past its end is faint.)
  const field = new Field(rate, waterSeconds(event) + 0.2, seededRandom(event.seed, 79));
  if (event.of === 'wave') wave(field, 0.6 + 0.4 * Math.min(1, event.size), event.cliffs, Math.max(0, event.size - 1));
  else if (event.of === 'geyser') geyser(field, event.seed);
  else rush(field);
  return evented(field.left, field.right, rate);
}

/** An event as loud as every strike (its loudest second at -16 dB), its peaks rounded off, its ends faded. */
export function evented(left: Float32Array, right: Float32Array, rate: number): [Float32Array, Float32Array] {
  let loudest = 0;
  for (let from = 0; from + rate <= left.length; from += rate / 4) {
    let e = 0;
    for (let i = from; i < from + rate; i++) e += left[i]! ** 2 + right[i]! ** 2;
    loudest = Math.max(loudest, e / (2 * rate));
  }
  const scale = 0.158 / (Math.sqrt(loudest) || 1);
  const fade = Math.round(0.4 * rate);
  for (const x of [left, right]) {
    for (let i = 0; i < x.length; i++) {
      const v = Math.abs(x[i]! * scale);
      x[i] = Math.sign(x[i]!) * (v <= 0.8 ? v : 0.8 * (1 + Math.log(v / 0.8) / 2)) * Math.min(1, i / 400, (x.length - 1 - i) / fade);
    }
  }
  return [left, right];
}
