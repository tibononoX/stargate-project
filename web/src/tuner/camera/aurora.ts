// Play in 3D's aurora (docs/real-sky-plan/05 phase 5; the owner: "Yes, port it"): the 2D game's (lib/aurora.ts, lib/glAurora.ts), copied here and
// changed here (CLAUDE.md: the 2D game is a separate game), taken to the real planet and its light. Where it is: the planet's own oval round its
// magnetic pole (shared system.ts, by its field and its stars' wind; both poles), pushed towards the equator in a storm, shifted to its night side and
// brightest there, as the Earth's is; not hung in front of the gate as the 2D's view has it. When: its star's space weather, its breakups, as the 2D's.
// How bright: its lines' own light, in kilorayleighs, by its strength as the International Brightness Coefficient's classes are, seen by the eye's
// threshold of seeing as all the sky's light is (a faint one grey, a bright one green). Its colours: its lines', by what the air is made of. Its light on
// the land: worked out over the sky round the gate, as the moons'. Pure.
import { normalizedGases, seededRandom, spaceWeather, type Environment, type StarSystem } from '@stargate/shared';

type V3 = readonly [number, number, number];
const RAD = Math.PI / 180;
const clamp = (v: number, lo = 0, hi = 1) => Math.min(hi, Math.max(lo, v));
const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;

/** Its strength at `now` (ms), 0 to 1: the planet's space weather (shared system.ts spaceWeather), as the 2D's (lib/aurora.ts auroraActivity). */
export const auroraActivity = (system: StarSystem, seed: number, now: number) => spaceWeather(system, seed, now);

/** A breakup's slot (ms): one may start in each. */
const BREAKUP_SLOT = 240_000;
/**
 * How hard it dances at `now` (ms), 0 to 1: now and then a breakup (a substorm's onset), up within seconds, calming over a minute or two; seeded, the same
 * for every player, rarer and weaker the quieter it is (none under 0.3). The 2D's (lib/aurora.ts auroraDance).
 */
export function auroraDance(seed: number, now: number, activity: number): number {
  const a = clamp(activity);
  if (a < 0.3) return 0;
  const slot = Math.floor(now / BREAKUP_SLOT);
  let dance = 0;
  for (let s = slot - 1; s <= slot; s++) {
    const random = seededRandom(Math.imul(seed, 2246822519) ^ Math.imul(s, 3266489917), 92);
    if (random() > 0.15 + 0.5 * (a - 0.3)) continue;
    const start = (s + random() * 0.8) * BREAKUP_SLOT;
    const dt = (now - start) / 1000;
    if (dt < 0) continue;
    dance = Math.max(dance, (0.5 + 0.5 * a) * (1 - Math.exp(-dt / 4)) * Math.exp(-dt / (50 + 70 * random())) * 1.6);
  }
  return Math.min(1, dance);
}

/** How far a storm pushes an edge of the oval towards the equator, degrees of latitude: the magnetopause pressed in, its field lines from nearer in (the 2D's). */
const squeeze = (latitude: number, by: number) => {
  const L = 1 / Math.sin((90 - latitude) * RAD) ** 2;
  return 90 - Math.asin(Math.sqrt(1 / Math.max(1.02, L * by))) / RAD;
};
/**
 * A giant's moon's ovals (no field of its own on its card): where its giant's particles reach it, as Ganymede's lie, at 40° to 55° of latitude on the side
 * its giant's plasma flows onto, down to 10° to 30° on the other (McGrath et al. 2013, HST): the first side's.
 */
const GIANTS_MOON = { equatorward: 40, poleward: 52 };
/**
 * The oval at a strength, degrees of magnetic latitude (its equatorward and poleward edges, on its night side), or none (no field, not a giant's moon): the
 * planet's own quiet oval (the system's: shared system.ts, every star's wind in it), a storm pressing its edge in (the Earth's from 64° to about 50°), and
 * how far it is shifted to the night side (degrees: its day side's edges that much nearer the pole; the Earth's some 5°, Feldstein and Starkov 1967).
 */
export function auroraOval(activity: number, oval: { equatorward: number; poleward: number } | null, giant: boolean): { equatorward: number; poleward: number; shift: number } | null {
  const own = oval ?? (giant ? GIANTS_MOON : null);
  if (!own) return null;
  const a = clamp(activity);
  const equatorward = squeeze(own.equatorward, 1 - 0.54 * a);
  const poleward = squeeze(own.poleward, 1 - 0.2 * a);
  return { equatorward, poleward, shift: 0.45 * (poleward - equatorward) };
}

/**
 * How bright its brightest is, the green line's kilorayleighs seen through a curtain along its field, by its strength and a breakup: the International
 * Brightness Coefficient's classes (Seaton 1954, Hunten 1955: I 1 kR, II 10, III 100, IV 1000; as the Milky Way, thin moonlit cirrus, moonlit cumulus, the
 * land lit as by the full Moon, Chamberlain 1961; class I with little colour, II slightly greenish, III plainly coloured, WMO's cloud atlas) and arcs as
 * measured (0.2 to 200 kR, 15 on the mean: Knudsen et al. 2001): a quiet night's arc (0.2) 3 kR, an active one (0.5) 18, a great storm 300, its breakup
 * to 1,200.
 */
export const auroraKr = (activity: number, dance: number) => 10 ** (2.5 * clamp(activity)) * (1 + 3 * clamp(dance));

/**
 * Its lines (CIE 1931's colour matching functions there, x̄ ȳ z̄): oxygen's green (557.7 nm) and red (630.0 nm), nitrogen's ion's violet-blue (427.8
 * nm, its first negative band) and nitrogen's first positive bands, red (some 670 nm), its pink lower border with that blue in a storm.
 */
const LINES = {
  green: { nm: 557.7, cmf: [0.5566, 0.9973, 0.0047] },
  red: { nm: 630.0, cmf: [0.6424, 0.265, 0.0] },
  blue: { nm: 427.8, cmf: [0.2535, 0.0097, 1.233] },
  first: { nm: 670.0, cmf: [0.0874, 0.032, 0.0] },
} as const;
type Line = keyof typeof LINES;
/** A kilorayleigh of a line (10^13/4π photons a second a m² a steradian), cd/m²: 683 lm/W times ȳ times the photons' energy (hc/λ). */
export const cdPerKr = (line: Line) => (683 * LINES[line].cmf[1] * 1e13 * 6.62607e-34 * 2.99792e8) / (4 * Math.PI * LINES[line].nm * 1e-9);
/**
 * A line's colour, linear, its luminance 1: CIE's XYZ to sRGB's (IEC 61966-2-1); out of what a screen shows (a single wavelength always is), white added
 * till it is in, its luminance kept: its hue as near as a screen shows it (oxygen's green a yellowish green, as it is: not a photograph's blue-green).
 */
export function lineColor(line: Line): V3 {
  const [x, y, z] = LINES[line].cmf;
  const c = [3.2406 * x - 1.5372 * y - 0.4986 * z, -0.9689 * x + 1.8758 * y + 0.0415 * z, 0.0557 * x - 0.204 * y + 1.057 * z];
  const lo = Math.min(0, ...c);
  const shown = c.map((v) => v - lo);
  return shown.map((v) => v / lum(shown)) as unknown as V3;
}

/**
 * How bright each part of it is beside its green, in kilorayleighs (an Earth's air): oxygen's red high up, 0.2 of the green (for a class III, 2 to 100 kR of
 * it beside the green's 100: Vallance Jones 1974); nitrogen's ion's blue with the green low down, 0.29 (Steele and McEwen 1990: 0.29 kR of it, the green
 * 1 kR, Feldstein et al. 2014, for each erg a cm² a second the electrons bring); the lower border's red in a storm (a type B: Shemansky and Vallance Jones
 * 1968, always class III or brighter; how much of its red is seen, not measured here: 0.6 of the green), with its blue.
 */
const RATIOS = { red: 0.2, blue: 0.29, first: 0.6, firstBlue: 0.29 };
/**
 * Its three parts' light per kilorayleigh of the green it is scaled by, in the sky's units (as a share of the Sun's light from the Earth a steradian: cd/m²
 * over `sunCd`), linear: `main` (its green and its blue low down), `top` (its red), `low` (its pink lower border in a storm); by what its air is made of:
 * oxygen's lines as its oxygen is beside the Earth's (some from carbon dioxide's, broken by its sun), nitrogen's as its nitrogen is. No oxygen, no green:
 * a nitrogen world's faint and violet.
 */
export function auroraLight(env: Environment, sunCd: number): { main: V3; top: V3; low: V3 } {
  const x = normalizedGases(env.atmosphere);
  const o = Math.min(2, (x.o2 + 0.1 * x.co2) / 0.209);
  const n = Math.min(2, x.n2 / 0.781);
  const of = (line: Line, kr: number) => lineColor(line).map((c) => (c * cdPerKr(line) * kr) / sunCd) as unknown as V3;
  const sum = (...parts: V3[]) => [0, 1, 2].map((i) => parts.reduce((s, p) => s + p[i]!, 0)) as unknown as V3;
  return {
    main: sum(of('green', o), of('blue', RATIOS.blue * n)),
    top: of('red', RATIOS.red * o),
    low: sum(of('first', RATIOS.first * n), of('blue', RATIOS.firstBlue * n)),
  };
}

/**
 * Its heights, km: its lower edge, its green's thickness above it, where its red begins and ends, as the Earth's (the green line from some 100 km, the red
 * over 200; its tops 230 km when quiet, 530 in a great storm: the 2D's), as high as the world's air is tall beside the Earth's (its scale height: the airglow's
 * rule, world.ts airglowOf). `scaleKm`: the air's scale height at the ground.
 */
export const auroraHeights = (activity: number, scaleKm: number) => {
  const k = Math.max(0.2, Math.min(5, scaleKm / 8));
  return { k, floor: 88 * k, base: 100 * k, top: (230 + 300 * clamp(activity)) * k };
};

/** Its ribbons (at most three drawn), km poleward of the oval's edge: the bright arcs crowd there (the 2D's lib/aurora.ts auroraCurtains). */
export const RIBBONS = [0, 150, 360] as const;

/** What the sky shader needs of it at a moment (glAurora.ts), or none. */
export type AuroraNow = {
  /** Its oval's edges, magnetic latitude (degrees), the night side's; how far it is shifted to the night side (degrees). */
  equatorward: number;
  poleward: number;
  shift: number;
  /** Its strength, its breakup, its brightest (kR), its heights (km, and their scale beside the Earth's). */
  activity: number;
  dance: number;
  kr: number;
  heights: ReturnType<typeof auroraHeights>;
  /** Its parts' light per kR (auroraLight). */
  light: ReturnType<typeof auroraLight>;
  /** Its world's seed: its ribbons' own. */
  seed: number;
};

/**
 * The aurora's light on the land at a place and over its sky, by a coarse twin of how the sky draws it (its ribbons smoothed over a band: a mean curtain),
 * per unit of what the land faces: its light on level ground (in the sky's units, as a share of the Sun's light from the Earth, by colour), the
 * way its light comes from on the whole (the place's frame: x right, y up, z back), and the mean of its light over the sky's upper half (a steradian: what the
 * eye's meter adds). `up`: the place's way from the planet's middle; `pole`: the magnetic north pole's; `night`: the way away from the sun (all in one frame);
 * `radiusKm`: the planet's. The real Earth: a great aurora overhead lights the land as the full Moon does (IBC IV).
 */
export function auroraOnLand(now: AuroraNow, up: V3, pole: V3, night: V3, radiusKm: number): { light: V3; from: V3; sky: V3 } {
  // (A frame at the place: up, and two ways across it.)
  const across = Math.abs(up[1]) < 0.9 ? norm(cross(up, [0, 1, 0])) : norm(cross(up, [1, 0, 0]));
  const ahead = cross(across, up);
  const R = radiusKm;
  const { floor, top } = now.heights;
  const e = now.equatorward * RAD;
  const sum = [0, 0, 0];
  const from = [0, 0, 0];
  const skySum = [0, 0, 0];
  let weight = 0;
  const N = 24;
  const M = 8;
  for (let i = 0; i < N; i++)
    for (let j = 0; j < M; j++) {
      // (Ways over the sky's upper half, as many in each solid angle.)
      const mu = (j + 0.5) / M;
      const phi = ((i + 0.5) / N) * 2 * Math.PI;
      const s = Math.sqrt(1 - mu * mu);
      const d = [0, 1, 2].map((k) => across[k]! * s * Math.cos(phi) + ahead[k]! * s * Math.sin(phi) + up[k]! * mu) as unknown as V3;
      // (Along it through the aurora's layer: its column, its parts by height.)
      const o = up.map((c) => c * R) as unknown as V3;
      const [t0, t1] = [sphere(o, d, R + floor), sphere(o, d, R + top)];
      if (!(t1 > t0)) continue;
      const steps = 24;
      const dt = (t1 - t0) / steps;
      let column = 0;
      for (let k = 0; k < steps; k++) {
        const t = t0 + (k + 0.5) * dt;
        const q = o.map((c, n) => c + d[n]! * t) as unknown as V3;
        const r = Math.hypot(...q);
        const h = r - R;
        const w = norm(q);
        // (Its magnetic latitude, the night side's oval there: its day side's nearer the pole.)
        const lat = Math.asin(Math.abs(dot(w, pole)));
        const nightward = dot(norm(sub(w, scale(pole, dot(w, pole)))), night);
        const at = lat - (0.5 - 0.5 * nightward) * now.shift * RAD;
        // (Where its ribbons wander: within their last's distance of the oval's edge, as far again either way as they sweep; glAurora.ts.)
        const sweep = (300 + 250 * now.activity) / R;
        const inBand = smoothstep(e - sweep, e - 0.5 * sweep, at) * (1 - smoothstep(e + RIBBONS[2] / R + 0.5 * sweep, e + RIBBONS[2] / R + sweep, at));
        if (inBand <= 0) continue;
        // (A mean curtain: the green's fall with height above its lower edge; three ribbons, each some 20 km of sheet, over where they wander.)
        const above = h - now.heights.base;
        const green = above < -4 * now.heights.k ? 0 : Math.exp(-Math.max(0, above) / ((45 + 65 * now.activity) * now.heights.k));
        const share = Math.min(1, (3 * 20) / ((RIBBONS[2] / R + 1.5 * sweep) * R));
        column += green * share * inBand * (0.25 + 0.75 * (0.5 + 0.5 * nightward)) * dt;
      }
      if (column <= 0) continue;
      // (Its brightest is `kr` along a curtain's field: per km of the green's thickness.)
      const kr = (now.kr * column) / ((45 + 65 * now.activity) * now.heights.k * 0.65);
      const radiance = now.light.main.map((c) => c * kr) as unknown as V3;
      const dOmega = (2 * Math.PI) / (N * M);
      for (let k = 0; k < 3; k++) {
        sum[k]! += radiance[k]! * mu * dOmega;
        skySum[k]! += radiance[k]! * dOmega;
        from[k]! += lum(radiance) * mu * dOmega * d[k]!;
      }
      weight += lum(radiance) * mu * dOmega;
    }
  const way = weight > 0 ? norm(from as unknown as V3) : up;
  return { light: sum as unknown as V3, from: way, sky: skySum.map((c) => c / (2 * Math.PI)) as unknown as V3 };
}

const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: readonly number[]): V3 => [a[1] * b[2]! - a[2] * b[1]!, a[2] * b[0]! - a[0] * b[2]!, a[0] * b[1]! - a[1] * b[0]!];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const scale = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const norm = (a: V3): V3 => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
const smoothstep = (a: number, b: number, v: number) => {
  const t = clamp((v - a) / (b - a));
  return t * t * (3 - 2 * t);
};
/** Where a way from `o` leaves a ball of radius `r` about the middle (its far side), or NaN. */
function sphere(o: V3, d: V3, r: number): number {
  const b = dot(o, d);
  const c = dot(o, o) - r * r;
  const disc = b * b - c;
  return disc < 0 ? NaN : -b + Math.sqrt(disc);
}
