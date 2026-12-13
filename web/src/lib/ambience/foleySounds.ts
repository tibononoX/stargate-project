// The characters' sounds, made by code (docs/SOUND_PLAN.md, "The characters"; the owner, 2026-12-07: "bring it to a really
// nice and immersive level"): boots on every ground, hands and knees on what is climbed, cloth, gear, breath, a flashlight's switch. Nothing
// recorded. Pure: each a strip of several takes made from a seeded random (render.ts, in the worker); what plays when is
// foley.ts.
//
// A step is the weight coming down: the boot's blow (a dull thud: rubber over a heavy foot), then what is under it giving way
// as the load comes on: grains sliding (sand), stones turning over (gravel), stems and leaves breaking, snow packing (cold, its
// grains bond and tear apart: it creaks), water thrown aside. Loose ground is all in the second, hard ground in the first.
import { seededRandom } from '@stargate/shared/random';
import { Field, between, plunge, scaled, spray } from './waterDrops.ts';
import { Voice } from './vocal.ts';

/** What gives way under a boot: the surfaces of the characters' cues (lib/character/cues.ts), and what wet or cold makes of them. */
export const MATERIALS = ['sand', 'soil', 'grass', 'leaves', 'moss', 'mud', 'gravel', 'rock', 'ash', 'salt', 'crystal', 'snow', 'ice', 'puddle', 'slab', 'concrete', 'grating', 'steel', 'gate', 'seabed', 'dampSand', 'wetLeaves', 'slush', 'film', 'coldSnow'] as const;
export type Material = (typeof MATERIALS)[number];

/** What a boot or a hand does on it: the heel, then the ball of a walk's step; a run's one strike; the toes leaving; a foot turning; a skid; both feet landing; a palm; a knee or a boot's side. */
export const ACTS = ['heel', 'ball', 'run', 'push', 'scuff', 'skid', 'land', 'palm', 'knock'] as const;
export type Act = (typeof ACTS)[number];

export type Sex = 'man' | 'woman';
/** How long the breaths made are (s): one asked for plays as the nearest. */
export const BREATHS = [0.3, 0.45, 0.7, 1.1, 1.7] as const;

/** A strip of takes of one sound. */
export type FoleyStrip =
  | { of: 'step'; on: Material; act: Act }
  | { of: 'cloth' | 'gear' | 'bubbles' | 'brush' | 'switch' }
  /** A breath, `seconds` long: through the nose, or (hard) the mouth. */
  | { of: 'breath'; who: Sex; way: 'in' | 'out'; hard: boolean; seconds: (typeof BREATHS)[number] }
  /** An effort: the breath held, then let go. */
  | { of: 'effort'; who: Sex };

/** Nothing of them above 16 kHz. */
export const FOLEY_RATE = 32000;

/** Each act's takes, and how long one is (s). */
const STRIP: Record<Act, [takes: number, seconds: number]> = { heel: [7, 0.26], ball: [7, 0.3], run: [7, 0.38], push: [5, 0.22], scuff: [4, 0.5], skid: [2, 1.15], land: [4, 0.7], palm: [4, 0.3], knock: [4, 0.34] };
/** What rings, or falls back, goes on longer. */
const LASTS: Partial<Record<Material, number>> = { grating: 1.7, steel: 1.7, gate: 2, crystal: 1.5, puddle: 1.6, film: 1.2, leaves: 1.2 };

export function stripOf(strip: FoleyStrip): { takes: number; seconds: number } {
  if (strip.of === 'step') return { takes: STRIP[strip.act][0], seconds: STRIP[strip.act][1] * (LASTS[strip.on] ?? 1) };
  if (strip.of === 'breath') return { takes: 3, seconds: strip.seconds + 0.05 };
  return { cloth: { takes: 10, seconds: 0.3 }, gear: { takes: 10, seconds: 0.34 }, bubbles: { takes: 4, seconds: 1.1 }, brush: { takes: 8, seconds: 0.5 }, switch: { takes: 4, seconds: 0.16 }, effort: { takes: 4, seconds: 0.5 } }[strip.of];
}

type Random = () => number;

/** One foot (or hand) coming down: how long the load takes to come on (`span`, s), what it shakes loose (`weight`), its blow (`blow`, how sharp `edge`), dragged or not. */
type Load = { span: number; weight: number; blow: number; edge: number; drag: boolean };
const LOADS: Record<Act, Load> = {
  heel: { span: 0.1, weight: 1, blow: 1, edge: 1, drag: false },
  ball: { span: 0.15, weight: 0.9, blow: 0.4, edge: 0.45, drag: false },
  run: { span: 0.13, weight: 1.5, blow: 1.5, edge: 1, drag: false },
  push: { span: 0.1, weight: 0.5, blow: 0, edge: 0.2, drag: true },
  scuff: { span: 0.34, weight: 0.9, blow: 0, edge: 0.2, drag: true },
  skid: { span: 0.95, weight: 2.2, blow: 0.5, edge: 0.5, drag: true },
  land: { span: 0.17, weight: 2.3, blow: 2.2, edge: 1, drag: false },
  palm: { span: 0.07, weight: 0.5, blow: 0.5, edge: 0.4, drag: false },
  knock: { span: 0.06, weight: 0.4, blow: 0.9, edge: 0.25, drag: false },
};

/** A foot on the ground, and the ways it is heard. */
class Foot {
  constructor(readonly field: Field, readonly act: Act, readonly at: number, readonly load: Load, readonly pan: number) {}
  get random(): Random {
    return this.field.random;
  }

  /** The load along its span (0 to 1): on quickly, off slowly; dragged, up and down; a skid hardest as it bites. */
  readonly shape = (u: number) => (this.act === 'skid' ? Math.min(1, 12 * u) * (1 - u) ** 0.7 : this.load.drag ? Math.max(0, Math.sin(Math.PI * u ** 0.7)) ** 0.8 : Math.min(1, u / 0.14) * Math.exp(-3 * Math.max(0, u - 0.14)) * (1 - u));

  /** The blow: the boot's mass stopped by what gives little or much (Hz, how many cycles). */
  thud(f: number, gain: number, cycles = 0.9) {
    const { random, load } = this;
    if (load.blow === 0) return;
    const struck = f * between(random, 0.88, 1.13) * (load.blow > 2 ? 0.8 : 1);
    gain *= 0.65;
    this.field.knock(this.at, gain * load.blow * between(random, 0.85, 1.1), this.pan, [[struck, cycles, 1], [struck * between(random, 1.8, 2.2), 0.8 * cycles, 0.4]]);
    // (Flesh, sock and rubber: no edge to it, a short soft breath of noise.)
    this.field.burst(this.at, 0.9 * gain * load.blow, this.pan, 0.009, 40, 4.5 * f, 0.003);
  }

  /** What breaks or turns over as the load comes on: `n` at full weight, each by `each` (when, how loud, from where); few loud ones, many faint. */
  grains(n: number, gain: number, each: (t: number, a: number, pan: number) => void, late = 0) {
    const { random, load } = this;
    for (let k = Math.round(n * load.weight * between(random, 0.8, 1.2)); k > 0; k--) {
      const u = load.drag ? random() : random() ** 1.5;
      each(this.at + late + u * load.span, gain * (0.35 + 0.65 * this.shape(u)) * Math.min(1, 0.07 * random() ** -0.75), this.pan + between(random, -0.35, 0.35));
    }
  }

  /** Too many grains to tell apart: a rub of them, between `low` and `high` Hz. */
  hush(gain: number, low: number, high: number, rough = 0.5, grain = 140, longer = 1) {
    const { random, load } = this;
    const loud = gain * Math.sqrt(load.weight) * between(random, 0.85, 1.15);
    const seconds = load.span * (load.drag ? 1.05 : longer * 1.1);
    // (Two, one to each side: as wide as a boot near the ear.)
    for (const side of [-0.22, 0.22]) this.field.rub(this.at + 0.004 * random(), seconds * between(random, 0.87, 1.13), loud, this.pan + side, low * between(random, 0.9, 1.1), high * between(random, 0.88, 1.1), this.shape, rough, grain);
  }

  /** Rubber on something hard: its dull tock, at the ground's own pitches. */
  tock(gain: number, f: number, cycles: number, high: number) {
    const { random, load, at, pan } = this;
    if (load.edge * load.blow === 0) return;
    const a = gain * load.blow * load.edge;
    this.field.burst(at, 2 * a, pan, 0.0034, 350, high, 0.0005);
    const struck = f * between(random, 0.9, 1.1);
    this.field.knock(at, 0.8 * a, pan, [[struck, 1.5 * cycles, 1], [struck * between(random, 1.7, 1.95), 1.3 * cycles, 0.5], [struck * between(random, 2.6, 3.1), 1.1 * cycles, 0.22]]);
    // The sole following the heel down: a few softer touches, and its rubber settling.
    for (let t = at + 0.012; t < at + 0.07; t += between(random, 0.008, 0.026)) this.field.burst(t, 0.45 * a * Math.exp(-(t - at) / 0.035) * random(), pan + between(random, -0.2, 0.2), 0.004, 250, 0.6 * high, 0.0015);
    this.field.rub(at + 0.006, 0.075, 0.32 * a, pan, 400, 0.7 * high, (u) => Math.min(1, 5 * u) * (1 - u) ** 1.2, 0.7, 170);
  }

  /** Grit under the sole. */
  grit(n: number, gain: number, low = 2200, high = 9500) {
    const { random } = this;
    this.grains(n, gain, (t, a, pan) => this.field.burst(t, 3 * a, pan, scaled(random, 0.0003, 0.0012), low, scaled(random, 0.6 * high, high)));
  }

  /** Metal, rung: its modes (Hz, how long each rings, s, its share), each strike somewhere else along it. */
  ring(gain: number, modes: readonly (readonly [number, number, number])[]) {
    const { random, load, at, pan } = this;
    const a = gain * Math.max(0.12, load.blow * (0.35 + 0.65 * load.edge));
    for (const [f, seconds, share] of modes) {
      // (Each note a close pair, never the same two steps running: a clank, not a chord.)
      for (let k = 0; k < 2; k++) this.field.knock(at + 0.0008 * random(), 0.75 * a * share * between(random, 0.15, 1), pan + between(random, -0.3, 0.3), [[f * between(random, 0.9, 1.11), f * seconds * between(random, 0.5, 1.1), 1]]);
    }
  }

  /** It sticks and slips: a creak of so many little jerks a second (`from` to `to`), ringing `modes`. */
  creak(late: number, seconds: number, gain: number, from: number, to: number, modes: readonly (readonly [number, number, number])[], uneven = 0.14) {
    const { random, at, pan } = this;
    for (let t = 0; t < seconds; ) {
      const u = t / seconds;
      const a = gain * Math.sin(Math.PI * u ** 0.6) ** 0.7 * between(random, 0.55, 1);
      this.field.knock(at + late + t, a, pan, modes.map(([f, cycles, share]) => [f * between(random, 0.94, 1.06) * (0.92 + 0.16 * u), cycles, share]));
      t += (1 + uneven * (2 * random() - 1)) / (from * (to / from) ** u);
    }
  }

  /** Once in so many. */
  often(share: number) {
    return this.random() < share;
  }
}

/** Dry grass and leaves, stems, crusts: one thing snapping or tearing. */
const snap = (f: Foot, t: number, a: number, pan: number, low: number, high: number, tau: [number, number]) => f.field.burst(t, 3.4 * a, pan, scaled(f.random, ...tau), low, high, 0.0002);
/** One stone knocked against another, at its own note. */
const stone = (f: Foot, t: number, a: number, pan: number, from: number, to: number) => {
  const { field, random } = f;
  const note = scaled(random, from, to);
  field.knock(t, a, pan, [[note, between(random, 1, 2.6), 1], [note * between(random, 1.5, 1.9), 1.4, 0.55]]);
  field.burst(t, 1.6 * a, pan, 0.0006, 0.5 * note, Math.min(13000, 3.2 * note));
};

/** A panel of the ramp's grating: its bars' notes (Hz), how long each rings (s), its share. */
const GRATING = [[187, 0.05, 0.8], [331, 0.065, 0.9], [523, 0.08, 0.9], [797, 0.085, 0.8], [1190, 0.08, 0.65], [1730, 0.07, 0.5], [2460, 0.06, 0.36], [3560, 0.045, 0.24], [5140, 0.03, 0.14]] as const;

/** A rubber sole's squeak: short, not loud. */
function squeak(f: Foot) {
  const pitch = scaled(f.random, 520, 900);
  f.creak(f.load.span * between(f.random, 0.1, 0.4), between(f.random, 0.035, 0.08), 0.13, pitch, pitch * between(f.random, 1.1, 1.35), [[pitch * 2, 1.5, 1], [pitch * 4, 2, 0.4]], 0.02);
}

const GROUNDS: Record<Material, (f: Foot) => void> = {
  // Dry sand: hardly a blow, the grains sliding out from under the boot.
  sand(f) {
    f.thud(72, 0.8);
    f.hush(1.5, 1900, 7000, 0.3, 300, 1.9);
    f.hush(0.7, 350, 1200, 0.3, 120, 1.3);
    f.grit(20, 0.12, 2500, 9000);
  },
  // Wet sand: packed firm, a short dull crunch.
  dampSand(f) {
    f.thud(88, 1.5);
    f.hush(1.1, 450, 1700, 0.6, 150, 1.1);
    f.grit(18, 0.2, 1200, 5000);
  },
  soil(f) {
    f.thud(98, 1.4, 1.1);
    f.hush(0.8, 280, 1300, 0.6, 110, 1.3);
    f.grains(16, 0.3, (t, a, pan) => f.field.burst(t, 2.4 * a, pan, scaled(f.random, 0.0008, 0.003), 500, scaled(f.random, 1800, 5500)));
  },
  // The blades swishing aside and pressed down, a stem or two giving.
  grass(f) {
    const { field, random, load } = f;
    f.thud(82, 1.3);
    for (let k = 4 + Math.floor(4 * random()); k > 0; k--) field.rub(f.at + load.span * (f.load.drag ? 1 : 0.9) * random(), between(random, 0.03, 0.14), between(random, 0.3, 1.3, 1.6) * Math.sqrt(load.weight), f.pan + between(random, -0.5, 0.5), scaled(random, 1800, 3600), scaled(random, 5000, 9500), (u) => Math.sin(Math.PI * u ** 0.7), 0.5, scaled(random, 60, 260));
    f.hush(0.45, 350, 1300, 0.5, 90, 1.2);
    f.grains(9, 0.28, (t, a, pan) => snap(f, t, a, pan, 1500, scaled(random, 4000, 9000), [0.0004, 0.0018]));
  },
  // Dry leaves: curled edges cracking, whole leaves torn and rustled.
  leaves(f) {
    const { field, random } = f;
    f.thud(84, 0.9);
    f.grains(85, 0.6, (t, a, pan) => snap(f, t, a, pan, 1000, scaled(random, 3500, 11000), [0.0003, 0.0026]), 0.002);
    f.grains(12, 0.6, (t, a, pan) => field.rub(t, between(random, 0.012, 0.05), 2.2 * a, pan, 1200, scaled(random, 4500, 9000), (u) => Math.sin(Math.PI * u ** 0.6), 0.9, 320));
    // What was stirred settling back.
    if (!f.load.drag) for (let k = 4 + Math.floor(6 * random()); k > 0; k--) snap(f, f.at + f.load.span + 0.12 * random(), 0.06 * random(), f.pan, 1800, 8000, [0.0004, 0.0016]);
  },
  wetLeaves(f) {
    f.thud(88, 1.4);
    f.hush(1, 300, 1500, 0.8, 60, 1.2);
    f.grains(20, 0.35, (t, a, pan) => snap(f, t, a, pan, 400, scaled(f.random, 1500, 4200), [0.001, 0.005]));
  },
  moss(f) {
    f.thud(70, 1.1, 0.7);
    f.hush(0.9, 160, 700, 0.3, 60, 1.7);
    f.hush(0.18, 1200, 3600, 0.5, 90, 1.2);
  },
  // Mud: a flat wet smack, air squeezed out; the boot pulled out with a suck.
  mud(f) {
    const { field, random, at, load } = f;
    f.thud(92, 1.5);
    if (load.blow > 0) field.burst(at, 1.2 * load.blow * load.edge, f.pan, 0.012, 250, 2200, 0.002);
    // (Air forced out through it: many small pops run together, none a note.)
    f.hush(1.1, 320, 1900, 1, 42, 1.6);
    f.hush(0.35, 1500, 4200, 1, 60, 1.6);
    f.grains(15, 0.7, (t, a, pan) => field.bubble(t + 0.02 * random(), a, pan, scaled(random, 0.0016, 0.0045), 0.12 * random(), 4));
    if (f.act === 'push' || f.act === 'scuff') {
      // (The suck: it tightens, then lets go.)
      for (let k = 0, n = 4 + Math.floor(4 * random()); k < n; k++) field.rub(at + (0.1 * k) / n, 0.05, 0.5 + (0.8 * k) / n, f.pan, 260 * 2.4 ** (k / n), 620 * 2.4 ** (k / n), (u) => Math.sin(Math.PI * u), 0.8, 70);
      field.burst(at + 0.115, 0.9, f.pan, 0.003, 500, 3200, 0.0008);
    }
  },
  // Stones turning over and grinding together.
  gravel(f) {
    f.thud(90, 1);
    f.grains(46, 0.8, (t, a, pan) => stone(f, t, a, pan, 1400, 5200));
    f.grains(8, 1, (t, a, pan) => stone(f, t, a, pan, 700, 1700));
    f.hush(0.45, 900, 3200, 1, 110, 1.2);
  },
  rock(f) {
    f.thud(125, 1.1, 1.5);
    f.tock(0.75, 520, 1.1, 3400);
    f.hush(f.load.drag ? 0.8 : 0.16, 1100, 4200, 0.95, 180);
    f.grit(20, 0.3);
  },
  // Ash and cinders: a puff of powder, light glassy clinkers crushed.
  ash(f) {
    f.thud(66, 0.7, 0.7);
    f.hush(1.2, 350, 1700, 0.25, 90, 2);
    f.grains(22, 0.3, (t, a, pan) => stone(f, t, a, pan, 3000, 7500));
  },
  // A salt crust: it holds, then breaks in plates, and crumbles.
  salt(f) {
    const { random } = f;
    f.thud(96, 1);
    f.tock(0.35, 760, 1.2, 5000);
    for (let k = 1 + Math.floor(3 * random() * Math.sqrt(f.load.weight)); k > 0; k--) {
      const t = f.at + f.load.span * between(random, 0.08, 0.7);
      snap(f, t, between(random, 0.25, 0.5), f.pan, 700, 8000, [0.0012, 0.003]);
      f.field.knock(t, 0.35, f.pan, [[scaled(random, 900, 2100), 1.6, 1]]);
    }
    f.grains(55, 0.42, (t, a, pan) => snap(f, t, a, pan, 2200, scaled(random, 5500, 12000), [0.0003, 0.0013]));
    f.hush(0.2, 2000, 6500, 1, 160, 1.3);
  },
  // Crystal: glass hard, its chips ringing as they break and scatter.
  crystal(f) {
    const { field, random } = f;
    f.thud(128, 0.85, 1.4);
    f.tock(0.6, 1150, 2.2, 6000);
    f.grains(26, 0.5, (t, a, pan) => {
      const note = scaled(random, 2600, 9000);
      field.knock(t, 0.8 * a, pan, [[note, between(random, 6, 24), 1], [note * between(random, 1.4, 1.7), 9, 0.4]]);
      field.burst(t, 1.1 * a, pan, 0.0005, 2500, 13000);
    });
    f.hush(f.load.drag ? 0.3 : 0.12, 2500, 9000, 0.95, 280);
  },
  // Snow near freezing: packed down, a soft deep crump.
  snow(f) {
    f.thud(68, 0.9, 0.7);
    f.hush(1.7, 260, 1100, 0.7, 70, 1.9);
    f.hush(0.65, 1200, 3600, 0.9, 130, 1.7);
    f.grains(26, 0.22, (t, a, pan) => snap(f, t, a, pan, 800, scaled(f.random, 2200, 5500), [0.0006, 0.0022]));
  },
  // Snow in a hard frost: its bonds tearing as it packs, a dry creak climbing under the weight.
  coldSnow(f) {
    const { random, load } = f;
    f.thud(74, 0.8, 0.7);
    f.hush(0.5, 450, 2400, 0.95, 120, 1.6);
    f.hush(0.2, 2600, 7500, 0.9, 200, 1.5);
    for (let k = load.drag ? 2 : 2 + Math.floor(2 * random()); k > 0; k--) {
      const from = scaled(random, 120, 230);
      const body = scaled(random, 760, 1250);
      f.creak(load.span * between(random, 0.05, 0.45), load.span * between(random, 0.5, 0.95), 0.5 * Math.sqrt(load.weight), from, from * between(random, 1.2, 1.9), [[body, 1.7, 1], [body * between(random, 2.1, 2.6), 2.2, 0.6], [body * 4.3, 2.5, 0.25]]);
    }
  },
  slush(f) {
    const { field, random } = f;
    f.thud(84, 1);
    f.hush(1.2, 350, 1800, 0.95, 55, 1.6);
    f.hush(0.5, 1800, 5200, 0.9, 80, 1.5);
    f.grains(18, 0.45, (t, a, pan) => field.bubble(t + 0.01, a, pan, scaled(random, 0.0007, 0.0022), 0.1 * random(), 2.5));
    spray(field, f.at, 0.14 * f.load.weight, f.pan, Math.round(6 * f.load.weight), 0.12);
  },
  // Hard ice: a tight knock in the thickness of it, frost crushed, a hair crack running off now and then.
  ice(f) {
    const { field, random } = f;
    f.thud(135, 0.9, 1.6);
    f.tock(0.7, 980, 2, 5200);
    f.grit(30, 0.35, 3000, 11000);
    if (f.load.drag) f.hush(0.4, 1800, 8000, 0.6, 300);
    if (f.often(0.3)) f.creak(0.03, 0.05, 0.12, 700, 260, [[scaled(random, 1800, 3400), 3, 1]], 0.5);
    if (f.load.blow > 1 && f.often(0.5)) field.knock(f.at + 0.01, 0.25, f.pan, [[between(random, 210, 340), 6, 1]]);
  },
  // To the ankles in water: the slap, the hollow closing on its bubbles, the spray falling back.
  puddle(f) {
    const { field, random, at, load } = f;
    const big = Math.sqrt(load.weight);
    f.thud(105, 0.7);
    if (load.drag) field.rub(at, Math.min(1.1, load.span * 1.5), 0.9 * big, f.pan, 500, 3800, (u) => Math.sin(Math.PI * u), 0.8, 60);
    else {
      field.burst(at, 1.6 * load.edge * big, f.pan, 0.014 * big, 350, 4200, 0.003);
      field.rub(at + 0.01, 0.16 * big, 1.7 * big, f.pan, 700, 4200, (u) => (1 - u) ** 1.6 * Math.min(1, 8 * u), 0.95, 60);
    }
    for (let k = Math.round(26 * load.weight); k > 0; k--) field.bubble(at + between(random, 0.012, 0.13, 1.4), between(random, 0.06, 0.4, 2), f.pan + between(random, -0.45, 0.45), scaled(random, 0.0009, 0.0042), 0.12 * random(), 2.2);
    for (let k = Math.round(3 * load.weight); k > 0; k--) plunge(field, at + between(random, 0.08, 0.26), between(random, 0.08, 0.25), f.pan + between(random, -0.5, 0.5), { radius: [0.0007, 0.0018], often: 0.8, splash: 0.5, after: [0.004, 0.015] });
    spray(field, at + 0.03, 0.42 * big, f.pan, Math.round(22 * load.weight), 0.3);
  },
  // A film of water over something hard: pressed out with a spit, the sole peeling off it.
  film(f) {
    const { field, random, at, load } = f;
    if (!load.drag) field.rub(at, 0.05, 1.1 * Math.sqrt(load.weight), f.pan, 1500, 7500, (u) => Math.min(1, 6 * u) * (1 - u) ** 1.5, 0.7, 180);
    else field.rub(at, load.span, 0.8, f.pan, 1600, 8000, f.shape, 0.75, 160);
    f.grains(13, 0.5, (t, a, pan) => field.bubble(t, a, pan, scaled(random, 0.0004, 0.0014), 0.1));
    for (let k = f.act === 'push' ? 12 : 3; k > 0; k--) field.burst(at + between(random, 0.01, 0.09), between(random, 0.1, 0.4), f.pan, 0.0008, 1500, 6000);
    spray(field, at, 0.12 * load.weight, f.pan, Math.round(6 * load.weight), 0.14);
  },
  // A platform's stone: thick, dense, a little worn grit on it.
  slab(f) {
    f.thud(112, 1.35, 1.8);
    f.tock(0.7, 430, 1.1, 2900);
    f.hush(f.load.drag ? 0.45 : 0.08, 800, 4200, 0.85, 240);
    f.grit(9, 0.25);
  },
  // The gate room's painted floor: tighter and cleaner; a sole squeaks on it now and then as it turns.
  concrete(f) {
    f.thud(142, 1.05, 1.5);
    f.tock(0.8, 640, 1.2, 3800);
    if (f.load.drag) f.hush(0.28, 700, 3600, 0.7, 300);
    f.grit(5, 0.2);
    if (f.load.drag && f.act !== 'push' && f.often(0.5)) squeak(f);
  },
  // The ramp: a grating that rings, loose in its frame, over a hollow deck that booms.
  grating(f) {
    const { field, random, load } = f;
    f.thud(58, 1.9, 2.4);
    f.thud(96, 1.1, 2);
    f.tock(0.5, 760, 1.6, 5000);
    f.ring(0.42, GRATING);
    // The panel clattering back on its bars.
    if (load.blow > 0) {
      for (let k = f.often(0.65) ? 2 : 1; k > 0; k--) {
        const t = f.at + between(random, 0.012, 0.05);
        field.burst(t, 0.45 * load.blow, f.pan, 0.0012, 1200, 8000);
        for (const [note, seconds, share] of GRATING.slice(2)) field.knock(t, 0.12 * load.blow * share * random(), f.pan, [[note, note * seconds * 0.5, 1]]);
      }
    }
    if (load.drag) {
      // The sole's lugs over the bars, one after the other.
      const bars = between(random, 45, 80);
      f.creak(0, load.span, 0.3, 1.3 * bars, 0.7 * bars, [[scaled(random, 430, 700), 1.6, 0.8], [scaled(random, 1100, 1700), 2.2, 0.7], [scaled(random, 2100, 3000), 2.5, 0.4]], 0.45);
      f.hush(0.25, 1500, 7000, 0.9, 120);
    }
  },
  // Plates, rails, treads.
  steel(f) {
    f.thud(88, 1.5, 1.4);
    f.tock(0.55, 840, 1.5, 4600);
    f.ring(0.5, [[214, 0.05, 0.8], [467, 0.065, 1], [905, 0.065, 0.7], [1480, 0.055, 0.45], [2290, 0.045, 0.3], [3650, 0.03, 0.16]]);
    if (f.load.drag) {
      f.hush(0.35, 1200, 5600, 0.7, 320);
      if (f.act !== 'push' && f.often(0.35)) squeak(f);
    }
  },
  // The gate: tonnes of it. A dead knock, and far down, a note that takes its time.
  gate(f) {
    f.thud(104, 2, 1.1);
    f.tock(0.6, 380, 1.4, 3000);
    f.ring(0.2, [[61, 0.24, 1], [97, 0.2, 0.8], [148, 0.12, 0.6], [733, 0.04, 0.3], [1610, 0.03, 0.2]]);
    if (f.load.drag) f.hush(0.4, 700, 3800, 0.8, 260);
  },
  // Under the sea: a soft thump, the sand heaved up and slowly falling.
  seabed(f) {
    const { field, at, load } = f;
    f.thud(62, 1.6, 0.8);
    field.rub(at + 0.01, Math.min(0.9, 2 * load.span), 1, f.pan, 130, 900, (u) => Math.sin(Math.PI * u ** 0.6), 0.5, 45);
    f.grains(16, 0.3, (t, a, pan) => field.burst(t + 0.02, 2 * a, pan, 0.004, 300, 1200, 0.002));
  },
};

/** A step, a landing, a hand: one take. */
function stepTake(field: Field, on: Material, act: Act) {
  const { random } = field;
  const load = LOADS[act];
  if (act === 'land') {
    // Two boots, never quite together: heavier on one.
    const first = random() < 0.5 ? 1 : 0.75;
    GROUNDS[on](new Foot(field, act, 0.003, { ...load, blow: load.blow * first, weight: load.weight * 0.6 }, -0.12));
    GROUNDS[on](new Foot(field, act, 0.003 + between(random, 0.012, 0.042), { ...load, blow: load.blow * (1.75 - first) * 0.8, weight: load.weight * 0.6 }, 0.12));
    return;
  }
  if (act === 'palm' || act === 'knock') {
    // A gloved palm's slap, or a knee in its pad: soft, the cloth with it; what is struck answers a little.
    const palm = act === 'palm';
    field.burst(0.003, palm ? 2 : 1, 0, palm ? 0.006 : 0.011, palm ? 260 : 90, palm ? scaled(random, 1700, 2600) : 900, 0.0012);
    field.knock(0.003, palm ? 0.7 : 1.7, 0, [[palm ? between(random, 190, 260) : between(random, 88, 120), 0.8, 1]]);
    field.rub(0.006, palm ? 0.07 : 0.1, 0.3, 0, 900, 4500, (u) => (1 - u) * Math.min(1, 6 * u), 0.6, 220);
  }
  GROUNDS[on](new Foot(field, act, 0.003, load, 0));
}

/** Fatigues rubbing as a limb swings: the weave catching on itself. */
function clothTake(field: Field) {
  const { random } = field;
  for (let k = 1 + Math.floor(2.4 * random()), at = 0.005; k > 0; k--, at += between(random, 0.05, 0.1)) {
    const seconds = between(random, 0.07, 0.17);
    const bright = scaled(random, 2600, 5200);
    const top = between(random, 0.3, 0.6);
    for (const side of [-0.25, 0.25]) field.rub(at, seconds, between(random, 0.6, 1), side, 450, bright, (u) => Math.max(0, u < top ? Math.sin((Math.PI * u) / top / 2) : Math.cos((Math.PI * (u - top)) / (1 - top) / 2)) ** 1.4, 0.45, scaled(random, 160, 420));
  }
}

/**
 * A leg swinging through tall grass (the owner, 2026-12-11: footsteps "more realistic"): the shin and the trouser pushing the blades aside, a rush
 * swelling and dying with the swing, and the blades flicking back off the cloth one by one as it passes, from both sides of the leg.
 */
function brushTake(field: Field) {
  const { random } = field;
  const swing = between(random, 0.26, 0.4);
  const top = between(random, 0.35, 0.55);
  const shape = (u: number) => Math.max(0, u < top ? Math.sin((Math.PI * u) / top / 2) : Math.cos((Math.PI * (u - top)) / (1 - top) / 2)) ** 1.3;
  for (const side of [-0.3, 0.3]) field.rub(0.004 + 0.01 * random(), swing * between(random, 0.9, 1.1), between(random, 0.7, 1), side, scaled(random, 1300, 2000), scaled(random, 6500, 9500), shape, 0.55, scaled(random, 180, 360));
  // (Blades flicking off it: many, faint, most where the swing is fastest.)
  for (let k = 14 + Math.floor(16 * random()); k > 0; k--) {
    const u = between(random, 0.05, 1);
    field.burst(0.004 + u * swing, 0.35 * shape(u) * between(random, 0.2, 1), between(random, -0.55, 0.55), scaled(random, 0.0003, 0.0011), 2200, scaled(random, 5500, 10500), 0.0002);
  }
}

/** Pouches and pack shifting on their straps, a buckle, something hard in a pocket: two to five small things, close together. */
function gearTake(field: Field) {
  const { random } = field;
  for (let k = 2 + Math.floor(4 * random()), at = 0.004; k > 0; k--, at += between(random, 0.012, 0.07)) {
    const pan = between(random, -0.4, 0.4);
    const what = random();
    const a = between(random, 0.4, 1);
    if (what < 0.5) {
      // Webbing and what it holds: a soft thump.
      field.knock(at, 0.45 * a, pan, [[scaled(random, 130, 300), 0.8, 1]]);
      field.burst(at, 0.8 * a, pan, 0.008, 250, 1500, 0.0015);
    } else if (what < 0.8) {
      const note = scaled(random, 650, 1500);
      field.knock(at, 0.35 * a, pan, [[note, 1.8, 1], [note * 1.63, 1.8, 0.5]]);
      field.burst(at, 0.5 * a, pan, 0.0015, 500, 3500);
    } else {
      const note = scaled(random, 2100, 4600);
      field.knock(at, 0.13 * a, pan, [[note, between(random, 5, 12), 1], [note * 1.47, 6, 0.5]]);
      field.burst(at, 0.2 * a, pan, 0.0005, 2000, 9000);
    }
    field.rub(at, 0.06, 0.18 * a, pan, 700, 3600, (u) => Math.sin(Math.PI * u), 0.6, 200);
  }
}

/**
 * A flashlight's tail switch pressed home and let go (the owner's request, 2026-12-13): two hard little clicks of plastic over a spring, a few hundredths of
 * a second apart, the second lighter and higher; a dull knock of the body in the hand under the first.
 */
function switchTake(field: Field) {
  const { random } = field;
  const pan = between(random, -0.15, 0.15);
  let at = 0.004;
  for (const [a, up] of [[1, 1], [0.55, 1.15]] as const) {
    const note = scaled(random, 2600, 3800) * up;
    field.knock(at, 0.5 * a, pan, [[note, between(random, 3, 6), 1], [note * 1.71, 4, 0.6], [note * 2.6, 5, 0.25]]);
    field.burst(at, 0.9 * a, pan, 0.0007, 2500, 12000);
    if (up === 1) field.knock(at, 0.15, pan, [[scaled(random, 320, 520), 1.2, 1]]);
    at += between(random, 0.035, 0.06);
  }
}

/** A breath's resonances (Hz, width, share), a man's: the nose's, the open mouth's, each way. */
const TRACT = {
  nose: { in: [[980, 420, 0.5], [2300, 800, 0.8], [4100, 1300, 0.55]], out: [[420, 260, 0.9], [1050, 380, 0.5], [2250, 700, 0.3]] },
  mouth: { in: [[880, 260, 0.55], [1650, 360, 0.8], [2850, 520, 0.75], [4300, 900, 0.5]], out: [[590, 190, 1], [1230, 240, 0.75], [2550, 420, 0.4], [3600, 700, 0.22]] },
} as const;
/** A woman's throat and mouth are shorter: all of it higher. */
const SHORTER: Record<Sex, number> = { man: 1, woman: 1.17 };

/** Air through a throat and a mouth from `at` s: no voice in it. */
function breathe(out: Float32Array, rate: number, random: Random, at: number, seconds: number, gain: number, who: Sex, way: 'in' | 'out', hard: boolean) {
  const tract = TRACT[hard ? 'mouth' : 'nose'][way].map(([f, width, share]) => ({ f: f * SHORTER[who] * between(random, 0.95, 1.05), width, share, y1: 0, y2: 0, a1: 0, a2: 0, g: 0 }));
  const n = Math.round(seconds * rate);
  const start = Math.round(at * rate);
  // In: drawn faster and faster, then stopped. Out: let go at once, then dying away.
  const top = way === 'in' ? between(random, 0.6, 0.75) : hard ? between(random, 0.1, 0.18) : between(random, 0.2, 0.32);
  const shape = (u: number) => (u < top ? Math.sin((Math.PI * u) / top / 2) ** 1.6 : Math.max(0, Math.cos((Math.PI * (u - top)) / (1 - top) / 2)) ** (way === 'in' ? 1.2 : 2));
  let [a, da, waver, air] = [0, 0, 0, 0];
  for (let i = 0; i < n && start + i < out.length; i++) {
    if (i % 32 === 0) {
      const u = i / n;
      waver += 0.05 * (random() * 2 - 1 - waver);
      da = (gain * shape(Math.min(1, (i + 32) / n)) * (1 + 1.2 * waver) - a) / 32;
      for (const b of tract) {
        // (The mouth closing a little as it ends.)
        const f = b.f * (1 + (way === 'in' ? 0.06 : -0.1) * u);
        const r = Math.exp((-Math.PI * b.width) / rate);
        b.a1 = 2 * r * Math.cos((2 * Math.PI * f) / rate);
        b.a2 = -r * r;
        // (As loud whatever its width: noise through it loses by it.)
        b.g = Math.sqrt(1 - r) * 2 * Math.sin((2 * Math.PI * f) / rate);
      }
    }
    a += da;
    const x = random() * 2 - 1;
    air += 0.35 * (x - air);
    let v = 0.05 * air;
    for (const b of tract) {
      const y = b.g * x + b.a1 * b.y1 + b.a2 * b.y2;
      b.y2 = b.y1;
      b.y1 = y;
      v += b.share * y;
    }
    out[start + i]! += a * v;
  }
}

/** An effort: the breath caught, then let go hard, hardly any voice in it (a grunt would be comical). */
function effortTake(out: Float32Array, rate: number, random: Random, who: Sex) {
  const seconds = between(random, 0.2, 0.34);
  breathe(out, rate, random, 0.012, seconds, 1, who, 'out', true);
  const pitch = who === 'man' ? between(random, 98, 122) : between(random, 178, 212);
  const k = SHORTER[who];
  new Voice(out, rate, random).throat(0.008, 0.6 * seconds, [[0, pitch * 1.12], [0.3, pitch], [1, pitch * 0.82]], [[0, 0], [0.12, 0.5], [0.5, 0.3], [1, 0]], { mouth: [[470 * k, 110, 1], [1150 * k, 180, 0.3], [2500 * k, 320, 0.1]], rough: 0.06, breath: 0.5 });
}

/** A breath let go under the sea: bubbles, dull and round, tumbling up past the ears. */
function bubblesTake(field: Field) {
  const { random } = field;
  for (let k = 16 + Math.floor(14 * random()); k > 0; k--) field.bubble(0.01 + 0.8 * random() ** 1.3, between(random, 0.15, 0.7), between(random, -0.3, 0.3), scaled(random, 0.004, 0.014), between(random, 0.15, 0.45), 1.4);
}

/** How loud every strip is to the ear: each take's loudest 50 ms, on average (RMS, its lows counting for as little as the ear makes of them). */
export const FOLEY_LOUD = 0.2;
/** The highest a peak may stand: rounded off over it. */
const CEILING = 4;

/** A sound's loudest 50 ms (RMS), weighed about as the ear does (A: 26 dB off at 63 Hz, 16 at 125, 7 at 250). */
export function loudest(left: Float32Array, right: Float32Array, rate: number): number {
  const span = Math.round(0.05 * rate);
  const hop = span / 5;
  const k = 1 - Math.exp((-2 * Math.PI * 280) / rate);
  const blocks = new Float64Array(Math.ceil(left.length / hop));
  for (const x of [left, right]) {
    let [a, b] = [0, 0];
    for (let i = 0; i < x.length; i++) {
      a += k * (x[i]! - a);
      const once = x[i]! - a;
      b += k * (once - b);
      blocks[Math.floor(i / hop)]! += (once - b) ** 2;
    }
  }
  let most = 0;
  for (let j = 0; j < blocks.length; j++) most = Math.max(most, blocks.subarray(j, j + 5).reduce((x, y) => x + y, 0));
  return Math.sqrt(most / (2 * span));
}

/** A strip: its takes one after the other, stereo; every strip as loud as the others. */
export function renderStrip(strip: FoleyStrip): [Float32Array, Float32Array] {
  const rate = FOLEY_RATE;
  const { takes, seconds } = stripOf(strip);
  const n = Math.round(seconds * rate);
  const [left, right] = [new Float32Array(takes * n), new Float32Array(takes * n)];
  const key = JSON.stringify(strip);
  let hash = 7;
  for (let i = 0; i < key.length; i++) hash = (Math.imul(hash, 31) + key.charCodeAt(i)) | 0;
  let loud = 0;
  for (let take = 0; take < takes; take++) {
    const random = seededRandom((hash ^ Math.imul(take + 1, 0x9e3779b1)) >>> 0, 97);
    // (Longer than a take, so nothing wraps round to its start.)
    const field = new Field(rate, seconds + 0.5, random);
    if (strip.of === 'step') stepTake(field, strip.on, strip.act);
    else if (!('who' in strip)) ({ cloth: clothTake, gear: gearTake, bubbles: bubblesTake, brush: brushTake, switch: switchTake })[strip.of](field);
    else {
      if (strip.of === 'breath') breathe(field.left, rate, random, 0.002, strip.seconds * between(random, 0.9, 1), 1, strip.who, strip.way, strip.hard);
      else effortTake(field.left, rate, random, strip.who);
      field.right.set(field.left);
    }
    const fade = Math.round(Math.min(0.25 * seconds, 0.12) * rate);
    const from = take * n;
    for (let i = 0; i < n; i++) {
      const edge = Math.min(1, i / 24, (n - 1 - i) / fade);
      left[from + i] = field.left[i]! * edge;
      right[from + i] = field.right[i]! * edge;
    }
    loud += loudest(left.subarray(from, from + n), right.subarray(from, from + n), rate) / takes;
  }
  const scale = FOLEY_LOUD / (loud || 1);
  for (const x of [left, right]) {
    for (let i = 0; i < x.length; i++) {
      const v = Math.abs(x[i]! * scale);
      x[i] = Math.sign(x[i]!) * (v <= CEILING ? v : CEILING * (1 + Math.log(v / CEILING) / 3));
    }
  }
  return [left, right];
}
