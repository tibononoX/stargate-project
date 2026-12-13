// Each world's own forms of its plants (the biomes plan's B12, the owner's, 2026-12-13: "Agreed, this is why we'll need variety"): a world has only some of the
// forms its climate allows, by its seed: its beeches or not, its larches or not, its pines or not, its small blossoming trees or not (their places
// another's: treePlaces.ts coniferOf, broadleafOf, and the card's twin, through worldGlsl.ts `forms_`); its own autumn, a little redder or yellower
// (cover.ts seasonsOf); its own bark, a little warmer or cooler (forest.ts); its own flowers' colours (plants.ts, treeYear.ts); and its trees taller
// where it pulls less (part 08: the same trunk holds a tree one over the cube root of g as high). Pure.
import { seededRandom } from '@stargate/shared';

type V3 = readonly [number, number, number];
/**
 * How many worlds have each: the beech, the larch, the pine, the small blossoming tree; the baobab among its savanna's trees; cacti in its deserts (part 08:
 * cacti on some worlds, hummock grass on others, never both). Its bit in `bits`.
 */
export const FORMS = { beech: 0.67, larch: 0.5, pine: 0.75, blossom: 0.5, baobab: 0.4, cactus: 0.5 } as const;
export const FORM_BITS = { beech: 1, larch: 2, pine: 4, blossom: 8, baobab: 16, cactus: 32, thickets: 64 } as const;
export const ALL_FORMS = 127;
/**
 * How many worlds have thickets on their savanna's termite mounds (Uganda's, S238), the others' mounds bare of trees (Kenya's, S237): drawn on a stream of
 * its own, so that the forms before it stay each world's (docs/biomes-plan/10).
 */
export const THICKETS = 0.5;
/**
 * A world's autumn between its yellowest and its reddest (times the woods' autumn canopy); its bark as warm as it is or warmer, lighter or darker (never
 * cooler: grey bark in the game's cool shade already shows blue).
 */
const AUTUMNS: readonly [V3, V3] = [[0.96, 1.05, 0.98], [1.06, 0.92, 0.98]];
const BARK = { warm: 0.08, light: 0.06 } as const;
/** Each flower's colours a world may have it in (the flora's first), the globe flowers' and the spikes' the same (drifts of one colour, two forms). */
export const BLOOMS = {
  cup: [[0.95, 0.85, 0.2], [0.95, 0.93, 0.86], [0.95, 0.6, 0.15]],
  globe: [[0.75, 0.35, 0.6], [0.5, 0.42, 0.85], [0.92, 0.42, 0.2]],
  umbel: [[0.92, 0.92, 0.88], [0.95, 0.84, 0.88], [0.95, 0.9, 0.7]],
  blossom: [[0.93, 0.91, 0.86], [0.95, 0.76, 0.84]],
} as const satisfies Record<string, readonly V3[]>;

export type Forms = {
  /** What it has (FORM_BITS). */
  bits: number;
  /** Times its woods' autumn canopy; times its trees' bark. */
  autumn: V3;
  bark: V3;
  /** Its flowers' colours. */
  blooms: { cup: V3; globe: V3; umbel: V3; blossom: V3 };
  /** How much taller its trees stand than on the Earth. */
  tall: number;
};

const mix = (a: V3, b: V3, t: number): V3 => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
/** A world's forms, by its seed and how hard it pulls (g; 1 the Earth's). */
export function formsOf(seed: number, gravity = 1): Forms {
  const random = seededRandom(seed, 4219);
  let bits = 0;
  for (const [form, often] of Object.entries(FORMS) as [keyof typeof FORMS, number][]) if (random() < often) bits |= FORM_BITS[form];
  if (seededRandom(seed, 4220)() < THICKETS) bits |= FORM_BITS.thickets;
  const pick = <T>(of: readonly T[]) => of[Math.min(of.length - 1, Math.floor(random() * of.length))]!;
  const autumn = mix(AUTUMNS[0], AUTUMNS[1], random());
  const [b, l] = [BARK.warm * random(), BARK.light * (2 * random() - 1)];
  return {
    bits,
    autumn,
    bark: [1 + b + l, 1 + l, 1 - b + l],
    blooms: { cup: pick(BLOOMS.cup), globe: pick(BLOOMS.globe), umbel: pick(BLOOMS.umbel), blossom: pick(BLOOMS.blossom) },
    tall: Math.cbrt(1 / Math.min(3, Math.max(0.2, gravity))),
  };
}
export const has = (forms: number, form: keyof typeof FORM_BITS) => (forms & FORM_BITS[form]) !== 0;
const made = new Map<string, Forms>();
/** The same, kept a world. */
export function formsKept(seed: number, gravity = 1): Forms {
  const key = `${seed} ${gravity}`;
  let f = made.get(key);
  if (!f) made.set(key, (f = formsOf(seed, gravity)));
  return f;
}
