// The galaxies near enough to be seen, each where it is from the Milky Way (docs/real-sky-plan/12, the night sky's third; the owner, 2026-12-15: "1. / 2. /
// 3."): ours, Andromeda, the Triangulum and the two Magellanic Clouds where they are in our sky, and the show's own (Pegasus, Ida, Destiny's). Each seen
// from a place in one of them as a smudge as wide and as bright as it is from there, leaning as its disc does. Pure.
import { dustBetween, type V3 } from './galaxyStars.ts';

/** A galaxy of the game's: where it is, light years in the Milky Way's own ways (lib/galaxy/system.ts: its middle the origin, its disc x and y); its disc's axis; how wide its disc is (light years); how bright it is on the whole (absolute magnitude, V); a spiral's or an irregular one's; its light's colour. */
export type Galaxy = { id: GalaxyId; at: V3; axis: V3; radius: number; abs: number; irregular: boolean; color: V3 };
export type GalaxyId = 'milky-way' | 'pegasus' | 'ida' | 'destiny' | 'andromeda' | 'triangulum' | 'lmc' | 'smc';

/** The Earth's place in the Milky Way (lib/galaxy/system.ts SUN): our sky's galaxies placed from it, as we see them. */
const EARTH: V3 = [-26_700, 0, 60];
const DEG = Math.PI / 180;
const unit = (v: readonly number[]): V3 => {
  const l = Math.hypot(v[0]!, v[1]!, v[2]!);
  return [v[0]! / l, v[1]! / l, v[2]! / l];
};
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** A way from the Earth's place by galactic longitude and latitude (degrees: longitude 0 towards the galaxy's middle, its +x; 90 its +y). */
const galactic = (l: number, b: number): V3 => [Math.cos(b * DEG) * Math.cos(l * DEG), Math.cos(b * DEG) * Math.sin(l * DEG), Math.sin(b * DEG)];
/**
 * A galaxy seen from the Earth's place at (l, b) so far off, its disc leaning so its outline's short axis is `q` of its long one, the long one turned
 * `angle` degrees round the way to it: where it is, and its disc's axis.
 */
function placed(l: number, b: number, far: number, q: number, angle: number): { at: V3; axis: V3 } {
  const way = galactic(l, b);
  const side = unit(cross(way, [0, 0, 1]));
  const up = cross(side, way);
  const across: V3 = unit([0, 1, 2].map((i) => side[i]! * Math.cos(angle * DEG) + up[i]! * Math.sin(angle * DEG)));
  // (Its axis as far from the way to it as its outline's short axis says: cos of its lean is q.)
  const tilt = cross(way, across);
  return { at: [EARTH[0] + way[0] * far, EARTH[1] + way[1] * far, EARTH[2] + way[2] * far], axis: unit([0, 1, 2].map((i) => -way[i]! * q + tilt[i]! * Math.sqrt(1 - q * q))) };
}

/**
 * The galaxies: our neighbours as we see them (their galactic longitudes and latitudes, distances and absolute magnitudes: the Large Magellanic
 * Cloud 163,000 light years off, the Small 203,000, Andromeda 2.54 million, the Triangulum 2.73 million), and the show's: Pegasus some 3 million
 * light years off (as the show has it), Ida farther (its place the game's own), Destiny's worlds' far beyond any other (billions of light years).
 */
export const GALAXIES: readonly Galaxy[] = [
  { id: 'milky-way', at: [0, 0, 0], axis: [0, 0, 1], radius: 52_000, abs: -20.9, irregular: false, color: [1, 0.95, 0.88] },
  { id: 'lmc', ...placed(280.5, -32.9, 163_000, 0.85, 170), radius: 7000, abs: -18.1, irregular: true, color: [0.92, 0.95, 1] },
  { id: 'smc', ...placed(302.8, -44.3, 203_000, 0.6, 45), radius: 3500, abs: -16.8, irregular: true, color: [0.92, 0.95, 1] },
  { id: 'andromeda', ...placed(121.2, -21.6, 2_540_000, 0.31, 38), radius: 67_000, abs: -21.5, irregular: false, color: [1, 0.93, 0.82] },
  { id: 'triangulum', ...placed(133.6, -31.3, 2_730_000, 0.6, 23), radius: 30_000, abs: -18.8, irregular: false, color: [0.95, 0.96, 1] },
  { id: 'pegasus', ...placed(205, 38, 3_000_000, 0.5, 120), radius: 50_000, abs: -20.5, irregular: false, color: [0.97, 0.96, 1] },
  { id: 'ida', ...placed(62, -55, 5_200_000, 0.4, 70), radius: 60_000, abs: -21, irregular: false, color: [1, 0.94, 0.86] },
  { id: 'destiny', ...placed(300, 20, 4e9, 0.7, 10), radius: 50_000, abs: -21, irregular: false, color: [1, 0.95, 0.9] },
];

/** A galaxy's own frame in the Milky Way's ways, by columns (its x, y in its disc, z its axis): where a place of its own is. */
export function frameOf(g: Galaxy): [V3, V3, V3] {
  const x = unit(cross(Math.abs(g.axis[2]) < 0.9 ? [0, 0, 1] : [1, 0, 0], g.axis));
  return [x, cross(g.axis, x), g.axis];
}
/** A place of its own galaxy (its own ways) in the Milky Way's. */
export const inMilkyWay = (g: Galaxy, p: V3): V3 => {
  const [x, y, z] = frameOf(g);
  return [0, 1, 2].map((i) => g.at[i]! + x[i]! * p[0] + y[i]! * p[1] + z[i]! * p[2]) as unknown as V3;
};
/** A way of the Milky Way's in a galaxy's own. */
export const intoGalaxy = (g: Galaxy, v: V3): V3 => {
  const [x, y, z] = frameOf(g);
  return [dot(v, x), dot(v, y), dot(v, z)];
};
/** A world's place in a galaxy not ours (its own ways, light years): as far out as the Earth is in ours, round it by its seed, a little over or under its plane. */
export function placeIn(seed: number): V3 {
  const a = ((Math.imul(seed, 0x9e3779b1) >>> 0) / 4294967296) * 2 * Math.PI;
  const z = (((Math.imul(seed ^ 0x5bd1e995, 0x85ebca77) >>> 0) / 4294967296) - 0.5) * 300;
  return [Math.cos(a) * 26_700, Math.sin(a) * 26_700, z];
}

/** The profile of a smudge's light from its middle, by its radius (r 1 its disc's edge): a disc falling off over a third of it, a bulge. Its sum over its outline (r < infinity, a unit circle's ways, times its short axis's share): CPU and shader alike. */
export const SMUDGE = { fall: 0.35, bulge: 0.07 } as const;
const bulgeOf = (g: Galaxy) => (g.irregular ? 0.5 : 3);
const profileSum = (g: Galaxy) => 2 * Math.PI * SMUDGE.fall ** 2 + bulgeOf(g) * Math.PI * SMUDGE.bulge ** 2;
/** How faint a galaxy may be and still be drawn (its whole light, magnitude): fainter, none is seen at all. */
export const GALAXY_FAINTEST = 10;
/** Light years in ten parsecs: where a light's absolute magnitude is its seen one. */
const TEN_PC = 32.6156;

/**
 * A galaxy seen from a place (light years, in the Milky Way's ways), its ways in those of the galaxy one is in (`home`): its way, how wide it looks
 * (its disc's radius, radians), its disc's axis, the bulge's share, its light at its middle by colour (per steradian, as a share of a magnitude 0
 * star's), how lumpy. None if it is the one one is in, or too faint (GALAXY_FAINTEST).
 */
export type GalaxySeen = { id: GalaxyId; way: V3; wide: number; axis: V3; bulge: number; light: V3; lumpy: number; mag: number };
export function galaxySeen(g: Galaxy, from: V3, home: Galaxy): GalaxySeen | null {
  if (g.id === home.id) return null;
  const to: V3 = [g.at[0] - from[0], g.at[1] - from[1], g.at[2] - from[2]];
  const far = Math.hypot(...to);
  const mw: V3 = [to[0] / far, to[1] / far, to[2] / far];
  // (Through our disc's dust from within the Milky Way: its plane hides what lies behind it.)
  const dust = home.id === 'milky-way' ? dustBetween(from, [from[0] + mw[0] * 60_000, from[1] + mw[1] * 60_000, from[2] + mw[2] * 60_000]) : 0;
  const mag = g.abs + 5 * Math.log10(far / TEN_PC) + dust;
  if (mag > GALAXY_FAINTEST) return null;
  const wide = Math.atan(g.radius / far);
  const way = intoGalaxy(home, mw);
  const axis = intoGalaxy(home, g.axis);
  const q = Math.max(Math.abs(dot(g.axis, mw)), 0.1);
  const middle = 10 ** (-0.4 * mag) / (wide * wide * q * profileSum(g));
  return { id: g.id, way, wide, axis, bulge: bulgeOf(g), light: g.color.map((c) => c * middle) as unknown as V3, lumpy: g.irregular ? 1 : 0, mag };
}
/** The galaxies seen from a world: from its place in its own galaxy (that one's ways), every other near enough, in that galaxy's ways. */
export function galaxiesFrom(home: Galaxy, place: V3): GalaxySeen[] {
  const from = home.id === 'milky-way' ? place : inMilkyWay(home, place);
  return GALAXIES.flatMap((g) => galaxySeen(g, from, home) ?? []);
}
