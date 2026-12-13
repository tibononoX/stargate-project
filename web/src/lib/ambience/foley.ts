// What the characters' cues sound like (docs/SOUND_PLAN.md, "The characters"; lib/character/cues.ts): for each, which sounds
// (foleySounds.ts) play, how loud, from where. Every ground its own, changed by how wet it is and how cold; and through the
// place, as every sound of the game (the owner's main rule, 2026-12-07: it depends on its medium): the planet's air carries
// them or hardly, the sea muffles them, a cave or the gate room rings with them. Without air only one's own are heard, dull,
// through one's own boots and bones. Pure, tested (test/foley.test.ts).
import { VIEW } from '../mount.ts';
import type { CharacterCue, SurfaceKind } from '../character/cues.ts';
import { BREATHS, FOLEY_LOUD, stripOf, type Act, type FoleyStrip, type Material } from './foleySounds.ts';
import type { SoundWorld } from './world.ts';

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const clamp01 = (v: number) => clamp(v, 0, 1);

/** One sound of a cue: a take of a strip, `after` s later, its loudness, its pitch, where it is, the highs it keeps (Hz), its share of the place's echo, how much of it goes through the body alone. */
export type FoleyPiece = { strip: FoleyStrip; take: number; after: number; level: number; pace: number; pan: number; cutoff: number; echo: number; body: number; /** How long of it is played (s): a skid cut short. */ seconds: number };

/** What the characters' sounds need of the moment: the warmth at the gate (°C), and the speed of sound in what they breathe, at a body's warmth, against Earth's air. */
export type FoleyMoment = { celsius: number; breath: number };

/** What is under the boot: one thing or two, their shares. Wet, dry things soften and a film of water spits; snow packs near freezing, creaks in a hard frost, is slush in a thaw. */
export function underfoot(surface: SurfaceKind, wet: number, celsius: number): [Material, number][] {
  const w = clamp01(wet);
  const parts = ((): [Material, number][] => {
    switch (surface) {
      case 'sand':
        return [['sand', 1 - w], ['dampSand', Math.sqrt(w)]];
      case 'ash':
        return [['ash', 1 - 0.8 * w], ['dampSand', 0.8 * w]];
      case 'soil':
        return [['soil', 1 - 0.5 * w], ['mud', 0.85 * clamp01((w - 0.35) / 0.5)]];
      case 'leaves':
        return [['leaves', 1 - w], ['wetLeaves', Math.sqrt(w)]];
      case 'moss':
        return [['moss', 1], ['mud', 0.4 * clamp01((w - 0.3) / 0.5)]];
      case 'grass':
        return [['grass', 1 - 0.35 * w], ['film', 0.4 * w]];
      case 'gravel':
        return [['gravel', 1 - 0.2 * w], ['film', 0.45 * w]];
      case 'salt':
        return [['salt', 1 - 0.6 * w], ['slush', 0.7 * w]];
      case 'snow': {
        const thaw = clamp01(Math.max((celsius + 0.5) / 3, (w - 0.3) / 0.5));
        const frost = clamp01((-5 - celsius) / 9) * (1 - thaw);
        return [['snow', Math.sqrt((1 - thaw) * (1 - frost))], ['slush', Math.sqrt(thaw)], ['coldSnow', Math.sqrt(frost)]];
      }
      case 'mud':
      case 'puddle':
      case 'seabed':
        return [[surface, 1]];
      default:
        return [[surface, 1 - 0.15 * w], ['film', 0.6 * w]];
    }
  })();
  return parts.filter(([, share]) => share > 0.12).sort((a, b) => b[1] - a[1]).slice(0, 2);
}

/**
 * How loud a walk's step on each is (dB, against one on packed soil): as boots are, moss hardly, gravel and a steel ramp the
 * most.
 */
export const GROUND_DB: Record<Material, number> = {
  moss: -7, sand: -4, dampSand: -2, ash: -3, grass: -2, wetLeaves: -1, soil: 0, snow: 0, coldSnow: 2, slush: 1, mud: 1, seabed: 0, film: 0,
  slab: 1, rock: 1.5, concrete: 2, ice: 2, salt: 2.5, gate: 2, leaves: 3, puddle: 3.5, crystal: 3, gravel: 4, steel: 3.5, grating: 4.5,
};
/** And what is done on it (dB, at the same force as a heel coming down). */
const ACT_DB: Record<Act, number> = { heel: 0, ball: -3.5, run: 0, push: -9, scuff: -7, skid: -3, land: 1, palm: -3, knock: -2 };
/**
 * A walk's heel on packed soil, the player's own (a level as the beds': a strip is as loud as they are). Felt, never in front:
 * measured (A-weighted, over a stride), a walk on grass is as loud as a light wind over it (3.8 m/s), on sand 7 dB under the
 * desert's, on gravel 5 dB over; a run about 7 dB more than a walk, a sprint 9.
 */
export const WALK_LEVEL = 0.013;
/** Walls send a step back: a hard room is that much louder than the open air. */
const roomOf = (world: SoundWorld) => (world.kind === 'gateRoom' ? 2.2 : world.kind === 'cavern' ? 1.6 : 1);
/** A walk's force (cues.ts): the level above is at it. */
const WALK_FORCE = 0.3;

/** A flashlight's switch, against a walk's step (`CharacterCue` 'switch'). */
const SWITCH_LEVEL = 0.3;

/** A leg swinging through grass to the knees at a walk, against the step's level (`CharacterCue.brush`). */
const BRUSH_LEVEL = 0.55;

/** A step quieter than a walk is put down softly: no edge to it. */
const softened = (force: number) => (force >= 0.25 ? 16000 : 16000 * (Math.max(0.03, force) / 0.25) ** 1.2);

/** The air's loudness under which a character hears himself through his own body, all of it without air. */
const THIN = 0.4;
/** How loud that is against the same in Earth's air (a thump to the bones: next to nothing else is heard there), and what is left of it (Hz). */
export const BODY = { level: 0.6, cutoff: 260 };

/** Where a character is to the ear: its side of the view, how much of it is left there, its share of echo, the highs through the air between. */
export type Where = { pan: number; gain: number; echo: number; cutoff: number; own: boolean; distance: number };

/**
 * The player's own character is near the ear wherever it walks, a little fainter at the gate's foot; another's as far as
 * he is from it (`me`: where it was last; else from the viewer), his echo as loud wherever he is.
 */
export function whereOf(cue: Pick<CharacterCue, 'who' | 'x' | 'y' | 'z' | 'behind'>, me: { x: number; y: number; z: number } | null, world: SoundWorld, placed = false): Where {
  const own = cue.who === '';
  // In a 3D world the sound is placed where he is (spatial/scene.ts): its distance, side, air and echoes are the world's.
  if (placed) return { pan: 0, gain: 1, echo: 0, cutoff: 16000, own, distance: 0 };
  const deep = Math.max(1.5, VIEW.distance - cue.z);
  const side = clamp(Math.atan2(cue.x, deep) / (Math.PI / 3), -0.9, 0.9);
  // (Under water a sound comes from nowhere: it reaches both ears at once.)
  const pan = (own ? 0.6 : 1) * side * (world.kind === 'undersea' ? 0.25 : 1);
  if (own) return { pan, gain: 1 / (1 + Math.max(0, deep - 3) / 28), echo: 0.3, cutoff: cue.behind ? 7000 : 16000, own, distance: 0 };
  const from = me ?? { x: 0, y: VIEW.eye, z: VIEW.distance };
  const distance = Math.hypot(cue.x - from.x, cue.y - from.y, cue.z - from.z);
  const gain = 0.75 / (1 + distance / 2.2);
  // The air takes the highs on the way, a thin one fast (world.ts absorbOf).
  return { pan, gain, echo: Math.min(1.2, (0.3 * 0.75) / gain), cutoff: clamp(16000 / (1 + (distance * world.air.absorb) / 90), 500, cue.behind ? 7000 : 16000), own, distance };
}

/** A number's own share (0 to 1), one of several of its own: the same on every page. */
const share = (n: number, salt: number) => ((Math.imul((Math.floor(n) ^ Math.imul(salt, 0x9e3779b1)) | 0, 0x85ebca6b) >>> 0) % 4093) / 4093;

const nearest = (seconds: number) => BREATHS.reduce((best, s) => (Math.abs(Math.log(s / seconds)) < Math.abs(Math.log(best / seconds)) ? s : best), BREATHS[0]!);

/** What a foot or a hand does, by its cue. */
function actOf(cue: CharacterCue): Act | null {
  switch (cue.kind) {
    case 'step':
      return cue.part !== 'heel' && cue.force >= 0.45 ? 'run' : (cue.part ?? 'heel');
    case 'push':
    case 'scuff':
    case 'skid':
    case 'land':
      return cue.kind;
    case 'jump':
      return 'push';
    case 'grab':
      return 'palm';
    case 'release':
      return 'push';
    case 'bump':
      return 'knock';
    default:
      return null;
  }
}

/** What only its own player hears, or another close by (m): too faint to reach further. */
const FAINT: Partial<Record<CharacterCue['kind'], number>> = { push: 3, scuff: 8, release: 3, cloth: 2.5, gear: 5, switch: 4, inhale: 2.5, exhale: 3.5 };
/** A walk's ball of the foot is lost in its heel further than this (m). */
const ONE_STEP = 6;

/** A cue's sounds. */
export function foleyOf(cue: CharacterCue, world: SoundWorld, moment: FoleyMoment, me: { x: number; y: number; z: number } | null, placed = false): FoleyPiece[] {
  const where = whereOf(cue, me, world, placed);
  if (!where.own) {
    if (where.distance > (FAINT[cue.kind] ?? Infinity) || (cue.kind === 'step' && cue.part === 'ball' && cue.force < 0.45 && where.distance > ONE_STEP)) return [];
    if (world.air.level <= 0) return [];
  }
  const woman = cue.figure === 'woman';
  const room = roomOf(world);
  const body = where.own ? BODY.level * clamp01(1 - world.air.level / THIN) : 0;
  const pieces: FoleyPiece[] = [];
  const add = (strip: FoleyStrip, level: number, o: { after?: number; pace?: number; seconds?: number; cutoff?: number; salt?: number } = {}) => {
    const { takes, seconds } = stripOf(strip);
    const salt = o.salt ?? 1;
    const pace = (o.pace ?? 1) * (0.95 + 0.1 * share(cue.n, salt + 10));
    const loud = level * room * where.gain * 10 ** ((3 * share(cue.n, salt + 20) - 1.5) / 20);
    pieces.push({ strip, take: Math.floor(takes * share(cue.n, salt)), after: o.after ?? 0, level: loud, pace, pan: where.pan, cutoff: Math.min(where.cutoff, o.cutoff ?? 16000), echo: where.echo, body, seconds: Math.min(seconds, o.seconds ?? seconds) / pace });
  };
  const force = clamp(cue.force, 0.02, 1);
  const hard = (force / WALK_FORCE) ** 0.9;

  const act = actOf(cue);
  if (act) {
    // (Lighter on her feet.)
    const level = WALK_LEVEL * (woman ? 0.89 : 1) * hard * 10 ** (ACT_DB[act] / 20) * (cue.kind === 'jump' ? 1.6 : cue.kind === 'release' ? 0.6 : 1);
    underfoot(cue.surface, cue.wet, moment.celsius).forEach(([on, part], k) =>
      add({ of: 'step', on, act }, level * part * 10 ** (GROUND_DB[on] / 20), { pace: woman ? 1.06 : 1, cutoff: softened(force), salt: 1 + k, ...(act === 'skid' && cue.seconds ? { seconds: clamp(cue.seconds + 0.12, 0.3, 1.15) } : {}) }),
    );
  }
  const gear = (level: number, after = 0) => add({ of: 'gear' }, WALK_LEVEL * level, { after, salt: 5 });
  const cloth = (level: number, after = 0) => add({ of: 'cloth' }, WALK_LEVEL * level, { after, salt: 6 });
  // The leg leaving the ground swings through what grows there: faster and louder the harder he goes.
  if (cue.kind === 'push' && (cue.brush ?? 0) > 0.02) add({ of: 'brush' }, WALK_LEVEL * BRUSH_LEVEL * cue.brush! * (force / WALK_FORCE) ** 0.8, { after: 0.02, pace: clamp(0.85 + 0.6 * force, 0.9, 1.4), salt: 8 });
  switch (cue.kind) {
    case 'cloth':
      cloth(0.28 * (force / WALK_FORCE) ** 0.7);
      break;
    case 'gear':
      gear(0.32 * (force / WALK_FORCE) ** 0.8);
      break;
    case 'switch':
      // (A tail switch at his chest: sharp, but well under a step.)
      add({ of: 'switch' }, WALK_LEVEL * SWITCH_LEVEL, { salt: 9 });
      break;
    case 'jump':
      cloth(0.5);
      break;
    case 'land':
      // What he carries comes down after him.
      gear(0.9 * force, 0.045);
      if (force > 0.35) cloth(0.6 * force, 0.03);
      break;
    case 'grab':
    case 'release':
      cloth(0.25, 0.02);
      break;
    case 'inhale':
    case 'exhale':
    case 'effort': {
      const who = woman ? 'woman' : 'man';
      const through = { pace: moment.breath, salt: 7 };
      if (world.kind === 'undersea') {
        // Nothing to draw in there: what he lets go rises past him.
        if (cue.kind !== 'inhale') add({ of: 'bubbles' }, WALK_LEVEL * (0.5 + 0.5 * force), { salt: 7 });
      } else if (cue.kind === 'effort') add({ of: 'effort', who }, WALK_LEVEL * (0.35 + 0.5 * force), through);
      else {
        // At rest all but silent, through the nose; out of breath through the mouth.
        const way = cue.kind === 'inhale' ? 'in' : 'out';
        const seconds = nearest(cue.seconds ?? (force > 0.5 ? 0.5 : 1.1));
        add({ of: 'breath', who, way, hard: force >= 0.35, seconds }, WALK_LEVEL * (0.07 + 0.6 * force ** 1.4) * (way === 'in' ? 0.75 : 1), through);
      }
      break;
    }
  }
  return pieces;
}

/** The strips a surface needs as it is now: made ready as soon as the player stands on it (the rest, rarer, as they first come). */
export function stripsFor(surface: SurfaceKind, wet: number, celsius: number): FoleyStrip[] {
  const on = underfoot(surface, wet, celsius).map(([material]) => material);
  return (['heel', 'ball', 'run', 'land', 'push'] as const).flatMap((act) => on.map((material): FoleyStrip => ({ of: 'step', on: material, act })));
}

export const stripKey = (strip: FoleyStrip) => `foley:${Object.values(strip).join(':')}`;

/** How loud a piece is heard (an RMS over its loudest 50 ms), before the place: what the cap weighs. */
export const loudnessOf = (piece: FoleyPiece) => piece.level * FOLEY_LOUD;
