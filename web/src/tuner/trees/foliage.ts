// A species' leaves, from its place and its world (docs/seeded-trees-plan/06-their-leaves.md, its figures and where they come from): how long, how wide,
// toothed, lobed or made of leaflets, how thick, how many over each square metre of ground, how steep they stand and how they hang. Then the numbers
// glTrees.ts draws them by (GROWN_GLSL: a card is a twig with its leaves in pairs). Pure.

/** A place and its world, as leaves feel them: °C (its mean, its hottest), its rain over what the air could dry up, its wind, m/s; its air's density, its
 * gravity and the light plants can use (ours 1); how poor its soil is (0 to 1), how tall the tree, m; whether it keeps its leaves. */
export type LeafPlace = { mean: number; hottest: number; moist: number; wind: number; air: number; gravity: number; light: number; poor: number; tall: number; kept: boolean };
/** What grows there on the whole: its usual leaf, m long, its width over that; how many species in a hundred have teeth, lobes, leaflets; grams a square metre;
 * square metres of leaf over each of ground; how steep they stand on top, degrees; how far their ends sink, a share of their length. */
export type LeafWays = { long: number; ratio: number; toothed: number; lobed: number; compound: number; mass: number; area: number; tilt: number; sink: number };

const clamp = (x: number, a: number, b: number) => Math.min(b, Math.max(a, x));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;

export function leafWays(p: LeafPlace): LeafWays {
  const wet = clamp(p.moist * 1100, 150, lerp(1100, 3500, clamp((p.mean - 8) / 14, 0, 1)));
  let long = 8 * (wet / 1100) ** 0.55 * clamp(0.45 + 0.055 * p.mean, 0.35, 1.35) * (1 - 0.35 * p.poor) * p.gravity ** -0.2 * Math.max(1, p.air * (p.wind / 4) ** 2) ** (-1 / 6) * p.light ** -0.12;
  const ratio = clamp(0.62 - 0.008 * p.mean, 0.36, 0.65) * clamp(p.moist / 0.65, 0.3, 1);
  // What a night's frost, a hot dry noon, and the tree's own height allow.
  let most = 1930 / p.tall;
  if (p.kept && p.mean < 12) most = Math.min(most, (8 * p.air) / ratio);
  if (p.moist < 0.5 && p.hottest > 28) most = Math.min(most, (3.5 * p.wind * (Math.max(0, 46 - p.hottest) / 8) ** 3) / p.light ** 2 / ratio);
  long = clamp(long, p.tall < 100 ? 200 / (104 - p.tall) - 2 : 18, Math.max(1.5, most));
  const smooth = 41 + 2.84 * (p.mean - 13) + (p.mean < 16 ? (p.kept ? 15 : -12) : 0);
  return {
    long: long / 100,
    ratio,
    toothed: clamp(100 - smooth, 0, 100),
    lobed: p.kept ? 3 : 100 * Math.max(0.03, 0.22 - 0.009 * p.mean),
    compound: 100 * clamp(0.03 + 0.0095 * p.mean + (p.moist < 0.65 && p.mean > 18 ? 0.08 : 0), 0.03, 0.5),
    mass: (p.kept ? 130 : 80) * 2 ** (0.642 * ((40 * p.light) ** 0.324 - 3.3)) * (1 + 0.5 * p.poor) * lerp(1.25, 1, clamp(p.moist / 0.65, 0, 1)),
    area: Math.max(0.5, Math.min(6 * Math.min(1, p.moist / (p.kept ? 2 : 1.1)) ** 0.8 * clamp((p.mean + 10) / 19, 0.2, 1), 6 + 2 * Math.log(p.light))),
    tilt: Math.min(75, 25 + 25 * p.light + 20 * clamp((0.65 - p.moist) / 0.5, 0, 1)),
    sink: (0.12 * p.gravity * long) / 8,
  };
}

/** One leaf's shape: its width over its length; widest low (under 1) or high; lobes and how deep, teeth and a long tip (0 to 1); leaflets a side, or none. */
export type LeafShape = { ratio: number; belly: number; lobes: number; deep: number; teeth: number; tip: number; leaflets: number };
/**
 * Needles, in place of blades (a conifer's): along shoots, each needle standing off it (`comb`: a spruce's, a fir's, a yew's); in brushes at the ends of its shoots (`tuft`: a
 * pine's); in little rosettes along them (`knot`: a larch's); or scales pressed to cords that fork flat as a fern (`cord`: a cypress's). `needle`: how long one is in life, m; `thick`:
 * how close they stand (0 to 1).
 */
export type Needles = { make: 'comb' | 'tuft' | 'knot' | 'cord'; needle: number; thick: number };
/** Its leaf as a species has it: its shape, its length in life, how thick (g/m²), how many over the ground, how steep on top, how far it hangs (0 to 1). */
export type Leaf = LeafShape & { long: number; mass: number; area: number; tilt: number; hang: number; needles?: Needles };

/** A species' own leaf within its place's ways, by its free draws `r`. */
export function leafOf(p: LeafPlace, r: () => number): Leaf {
  const w = leafWays(p);
  const [size, wide, edge, cut, kind, belly, hang] = [r(), r(), r(), r(), r(), r(), r()];
  const compound = kind * 100 < w.compound;
  const lobed = !compound && cut * 100 < w.lobed;
  // (Species of one place differ by half to double; a made-up leaf is several times the blade it is made of.)
  const long = w.long * 2 ** (1.5 * (size - 0.5)) * (compound ? 2.4 : lobed ? 1.25 : 1);
  return {
    long,
    ratio: compound ? 0.5 + 0.2 * wide : clamp(w.ratio * (0.75 + 0.5 * wide) * (lobed ? 1.2 : 1), 0.12, 0.85),
    belly: 0.8 + 0.5 * belly,
    lobes: lobed ? 3 + Math.round(2 * wide) : 0,
    deep: lobed ? 0.35 + 0.3 * edge : 0,
    teeth: !compound && !lobed && edge * 100 < w.toothed ? 0.1 + 0.12 * cut : 0,
    tip: p.mean > 20 && p.moist > 1.3 && !compound ? 0.5 + 0.5 * hang : 0,
    leaflets: compound ? 4 + Math.round(5 * cut) : 0,
    mass: w.mass,
    area: w.area,
    tilt: w.tilt,
    hang: clamp(w.sink + (p.kept && p.moist < 0.5 ? 0.5 * hang : 0.12 * hang), 0, 1),
  };
}

/** How a card bears its leaves: so many pairs along its twig and one at its end, each so long (a share of the card), the card so wide (half, a share). */
export type Spray = { pairs: number; each: number; half: number };
/** The angle a leaf leaves its twig at, radians (glTrees.ts the same). */
const OFF = 0.94;
/** A card for a leaf `drawn` m long, the card near `card` m: more pairs where leaves are small, so each stays itself. */
export function sprayFor(shape: LeafShape & { needles?: Needles }, drawn: number, card: number): Spray {
  const n = shape.needles;
  if (n) {
    // (Side shoots in pairs: `each` their length; a needle drawn twice as long as in life and more, or they would be nothing but stalks.)
    const each = { comb: 0.31, tuft: 0.34, knot: 0.3, cord: 0.46 }[n.make], pairs = { comb: 9, tuft: 2, knot: 6, cord: 8 }[n.make];
    const wide = widthOf(n, card);
    return { pairs, each, half: n.make === 'tuft' ? Math.min(0.62, 0.42 + 0.6 * wide) : Math.min(0.5, each * Math.sin(SHOOT[n.make]) + wide) };
  }
  const each = clamp(drawn / card, 0.13, 0.46);
  // (Feet so far apart that neighbours lie over each other a little, each still its own.)
  const room = each * clamp(shape.ratio, 0.22, 0.7) * 0.82;
  const pairs = Math.round(clamp((1 - each - 0.1) / room, 2, 9));
  return { pairs, each, half: each * (Math.sin(OFF + 0.12) + 0.5 * shape.ratio * Math.cos(OFF)) };
}
/** The angle a side shoot of needles leaves its twig at, radians. */
const SHOOT = { comb: 0.8, tuft: 0.7, knot: 0.85, cord: 0.75 } as const;
/** How far needles stand out from their shoot, a share of the card: half the width of what is drawn. */
const widthOf = (n: Needles, card: number) => (n.make === 'cord' ? 0.026 : n.make === 'tuft' ? clamp((1.9 * n.needle) / card, 0.13, 0.36) : clamp(1.25 * n.needle, 0.017, 0.16) / card);
/** The numbers glTrees.ts reads, three vec4; a conifer's their own (GLSL `needlesOf`): the last says which. */
export const leafNumbers = (s: LeafShape & { needles?: Needles }, o: Spray, card = 0.7): number[] =>
  s.needles ? [o.pairs, o.each, widthOf(s.needles, card), o.half, SHOOT[s.needles.make], s.needles.thick, { comb: 46, tuft: 40, knot: 60, cord: 30 }[s.needles.make], 0, 0, 0, 0, { comb: 1, tuft: 2, knot: 3, cord: 4 }[s.needles.make]] : [o.pairs, o.each, s.ratio / 2, o.half, s.lobes, s.deep, s.teeth, s.tip, s.leaflets, s.belly, 0.1, 0];
/** How much leaf a card one metre long bears, m² (its leaves some 0.7 of their length times their width; a little less where they lie over each other). */
export const leafOn = (s: LeafShape & { needles?: Needles }, o: Spray) => s.needles ? 2 * o.half * (s.needles.make === 'cord' ? 0.5 : 0.4) * (0.6 + 0.4 * s.needles.thick) : Math.min(2 * o.half * 0.8, (2 * o.pairs + 1) * o.each ** 2 * s.ratio * (s.leaflets ? 0.5 : 0.7) * (1 - 0.5 * s.deep));
