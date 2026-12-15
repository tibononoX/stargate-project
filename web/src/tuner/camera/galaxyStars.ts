// The galaxy's own stars round a system, as its sky shows them (docs/real-sky-plan/12, the night sky's first; the owner, 2026-12-15: "1. / 2. / 3."): the
// same stars for every world, each where the game's galaxy has it (lib/galaxy/system.ts: light years from its middle, its disc in x and y, z its height),
// seen from where the system lies as bright as it is from there. Space cut into cubes, each one's stars from its own place's seed, as many as the galaxy's
// density there (starsAt) of each kind by its share of all stars; each kind looked for as far as it could be seen. Dimmed by the disc's dust. Kept down to
// the faintest the sky draws. Baked into the sky's cells (glSky360.ts starsAt: a star a cell at most). Pure.
import { starsAt } from '../../lib/galaxy/system.ts';

export type V3 = readonly [number, number, number];
/** A star seen from the system: its way, in the galaxy's axes; how bright it looks (magnitude); its surface's temperature (K); how far it is (light years). */
export type GalaxyStar = { way: V3; mag: number; temperature: number; far: number };

/**
 * The kinds of star: their absolute magnitude (V) on the whole and its spread, their surface's temperature, their share of all stars (as near the Sun:
 * three quarters M dwarfs, a few in a thousand giants, an O star some in ten million); the young ones kept to the disc's thin middle (`layer`, light
 * years; 0, as the galaxy's own layers).
 */
export const KINDS = [
  { kind: 'O', abs: -4.5, spread: 1, temperature: 38_000, share: 3e-7, layer: 150 },
  { kind: 'B', abs: -1.2, spread: 1.1, temperature: 16_000, share: 1.2e-3, layer: 150 },
  { kind: 'A', abs: 1.4, spread: 0.6, temperature: 8800, share: 6e-3, layer: 300 },
  { kind: 'F', abs: 3.3, spread: 0.6, temperature: 6600, share: 0.03, layer: 0 },
  { kind: 'G', abs: 4.9, spread: 0.6, temperature: 5600, share: 0.076, layer: 0 },
  { kind: 'K', abs: 6.6, spread: 1, temperature: 4400, share: 0.12, layer: 0 },
  { kind: 'M', abs: 11.5, spread: 2, temperature: 3200, share: 0.76, layer: 0 },
  { kind: 'giant', abs: 0.6, spread: 0.9, temperature: 4600, share: 4e-3, layer: 0 },
  { kind: 'supergiant', abs: -6, spread: 1.2, temperature: 9000, share: 1e-6, layer: 150 },
] as const;
/**
 * Each kind's share times so much: the game's galaxy is thinner by the Sun than ours (0.00095 stars a cubic light year where ours has some 0.004), and
 * from the Earth's place its sky shows as many as ours so (some 9,000 down to the 6.5th magnitude).
 */
export const NEAR_SUN = 1.5;
/** The faintest star kept: the faintest the sky draws (glSky360.ts starsAt, the 7.5th magnitude). */
export const FAINTEST = 7.5;
/** How far a kind is looked for at most, light years (beyond, the disc's dust hides all but a few). */
export const REACH_MOST = 16_000;
/** The disc's dust: so many magnitudes a light year in its plane (some 1.8 a kiloparsec), thinning out of it over so many light years. */
export const DUST = { perLy: 0.00055, height: 350 } as const;
/** Light years in ten parsecs: where a star's absolute magnitude is its seen one. */
const TEN_PC = 32.6156;

/** The dust between two places of the galaxy, magnitudes: its plane's by the way, as thin as the mean of its layer along it. */
export function dustBetween(a: V3, b: V3): number {
  const far = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
  const [z0, z1] = [a[2], b[2]];
  const h = DUST.height;
  const layer = (z: number) => Math.sign(z) * (1 - Math.exp(-Math.abs(z) / h)) * h;
  const mean = Math.abs(z1 - z0) < 1e-6 ? Math.exp(-Math.abs(z0) / h) : Math.abs(layer(z1) - layer(z0)) / Math.abs(z1 - z0);
  return DUST.perLy * far * mean;
}

/** A cube's own random numbers, from its place and the kind: the same for everyone (mulberry32 over a mix of them). */
function randomOf(i: number, j: number, k: number, kind: number): () => number {
  let s = Math.imul(i, 0x27d4eb2d) ^ Math.imul(j, 0x165667b1) ^ Math.imul(k, 0x9e3779b1) ^ Math.imul(kind + 1, 0x85ebca77);
  s = Math.imul(s ^ (s >>> 15), 0x2c1b3c6d);
  return () => {
    s = (s + 0x6d2b79f5) | 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const gauss = (r: () => number) => Math.sqrt(-2 * Math.log(Math.max(r(), 1e-12))) * Math.cos(2 * Math.PI * r());
function poisson(mean: number, r: () => number): number {
  if (mean > 30) return Math.max(0, Math.round(mean + Math.sqrt(mean) * gauss(r)));
  const l = Math.exp(-mean);
  let [n, p] = [0, r()];
  while (p > l) {
    n++;
    p *= r();
  }
  return n;
}

/** The galaxy's stars seen from a place in it (light years), brighter than FAINTEST: the same stars from anywhere, as bright as they are from there. */
export function starsFrom(place: V3): GalaxyStar[] {
  const out: GalaxyStar[] = [];
  KINDS.forEach((k, kind) => {
    // (As far as its brightest could be seen, in cubes some sixteen a side.)
    const reach = Math.min(REACH_MOST, TEN_PC * 10 ** ((FAINTEST - (k.abs - 2.5 * k.spread)) / 5));
    const cube = Math.max(4, reach / 16);
    const n = Math.ceil(reach / cube);
    const [ci, cj, ck] = [Math.floor(place[0] / cube), Math.floor(place[1] / cube), Math.floor(place[2] / cube)];
    for (let i = ci - n; i <= ci + n; i++)
      for (let j = cj - n; j <= cj + n; j++)
        for (let l = ck - n; l <= ck + n; l++) {
          const mid: V3 = [(i + 0.5) * cube, (j + 0.5) * cube, (l + 0.5) * cube];
          if (Math.hypot(mid[0] - place[0], mid[1] - place[1], mid[2] - place[2]) - 0.87 * cube > reach) continue;
          // (The young ones, born in the disc's thin middle, kept to it: some `layer` light years of it; the rest as the galaxy's own layers.)
          const mean = starsAt(mid) * k.share * NEAR_SUN * cube ** 3 * (k.layer > 0 ? Math.exp(-Math.abs(mid[2]) / k.layer) : 1);
          if (!(mean > 1e-7)) continue;
          const r = randomOf(i, j, l, kind);
          const count = poisson(mean, r);
          for (let s = 0; s < count; s++) {
            const at: V3 = [(i + r()) * cube, (j + r()) * cube, (l + r()) * cube];
            const abs = k.abs + k.spread * gauss(r);
            const temperature = k.temperature * Math.exp((k.kind === 'supergiant' ? 0.6 : 0.08) * gauss(r));
            const to: V3 = [at[0] - place[0], at[1] - place[1], at[2] - place[2]];
            const far = Math.hypot(...to);
            // (Never one within a light year: the system's own.)
            if (far < 1 || far > reach) continue;
            const mag = abs + 5 * Math.log10(far / TEN_PC) + dustBetween(place, at);
            if (mag > FAINTEST) continue;
            out.push({ way: [to[0] / far, to[1] / far, to[2] / far], mag, temperature, far });
          }
        }
  });
  return out;
}

/** A star's light by its luminosity (the Sun's 1): its absolute magnitude (V), as the Sun's 4.83, from its bolometric light near enough. */
export const absOf = (luminosity: number) => 4.83 - 2.5 * Math.log10(Math.max(luminosity, 1e-9));
/** One sun seen from a place (both light years): as bright as it is from there, through the dust between. */
export function sunSeen(place: V3, at: V3, luminosity: number, temperature: number): GalaxyStar | null {
  const to: V3 = [at[0] - place[0], at[1] - place[1], at[2] - place[2]];
  const far = Math.hypot(...to);
  if (far < 1) return null;
  const mag = absOf(luminosity) + 5 * Math.log10(far / TEN_PC) + dustBetween(place, at);
  return mag > FAINTEST ? null : { way: [to[0] / far, to[1] / far, to[2] / far], mag, temperature, far };
}

/**
 * The galaxy's ways turned into the system's (as its sky's stars are drawn: heavens.ts axes), by columns: a turn of its own from its seed, any way at all
 * (a rotation drawn evenly, Shoemake's: three numbers into a unit quaternion). The disc's plane and its middle somewhere in every world's sky.
 */
export function galaxyTurn(seed: number): number[] {
  const r = randomOf(seed, 7, 11, 13);
  const [u1, u2, u3] = [r(), r(), r()];
  const [a, b] = [Math.sqrt(1 - u1), Math.sqrt(u1)];
  const [x, y, z, w] = [a * Math.sin(2 * Math.PI * u2), a * Math.cos(2 * Math.PI * u2), b * Math.sin(2 * Math.PI * u3), b * Math.cos(2 * Math.PI * u3)];
  // (Its matrix by columns: where each of the galaxy's axes goes.)
  return [
    1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y),
    2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x),
    2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y),
  ];
}
/** A way of the galaxy's in the system's axes (`turn` by columns, galaxyTurn). */
export const turned = (turn: readonly number[], v: V3): V3 => [
  turn[0]! * v[0] + turn[3]! * v[1] + turn[6]! * v[2],
  turn[1]! * v[0] + turn[4]! * v[1] + turn[7]! * v[2],
  turn[2]! * v[0] + turn[5]! * v[1] + turn[8]! * v[2],
];

/** How many cells a side the sky's stars have on each of a cube's six faces (glSky360.ts starsAt). */
export const STAR_CELLS = 180;
/** The sky's star cells (STAR_CELLS a side of each of a cube's six faces), as its starsAt finds a way's. */
export function cellOf(s: V3, cells: number): { face: number; x: number; y: number; dx: number; dy: number } {
  const a = s.map(Math.abs);
  let f: [number, number, number];
  let face: number;
  if (a[0]! >= a[1]! && a[0]! >= a[2]!) [f, face] = [[s[1], s[2], a[0]!], s[0] > 0 ? 0 : 1];
  else if (a[1]! >= a[2]!) [f, face] = [[s[2], s[0], a[1]!], s[1] > 0 ? 2 : 3];
  else [f, face] = [[s[0], s[1], a[2]!], s[2] > 0 ? 4 : 5];
  const gx = (Math.atan(f[0] / f[2]) * (4 / Math.PI) * 0.5 + 0.5) * cells;
  const gy = (Math.atan(f[1] / f[2]) * (4 / Math.PI) * 0.5 + 0.5) * cells;
  const [x, y] = [Math.min(cells - 1, Math.floor(gx)), Math.min(cells - 1, Math.floor(gy))];
  return { face, x, y, dx: gx - x, dy: gy - y };
}
/** The brightest the cells keep, and how a magnitude is written in a byte: from BRIGHTEST to FAINTEST. */
export const BRIGHTEST = -2;
/** A temperature as the sky's colours take it, 0 the hottest (bluish) to 1 the coolest (orange): glSky360.ts starsAt's `t`. */
export const hueOf = (temperature: number) => Math.min(1, Math.max(0, Math.log(30_000 / temperature) / Math.log(30_000 / 2800)));

/**
 * The sky's star cells from its stars (in the system's ways), each four bytes: where in its cell it is (kept from its edges, 0.2 to 0.8), its magnitude
 * (BRIGHTEST to FAINTEST), its colour (hueOf, 1 to 255; 0, none there). The brightest of a cell's kept. Rows of `cells`, the six faces side by side.
 */
export function starCells(stars: readonly { way: V3; mag: number; temperature: number }[], cells: number): Uint8Array {
  const out = new Uint8Array(6 * cells * cells * 4);
  const kept = new Float32Array(6 * cells * cells).fill(Infinity);
  for (const s of stars) {
    const c = cellOf(s.way, cells);
    const at = c.y * 6 * cells + c.face * cells + c.x;
    if (!(s.mag < kept[at]!)) continue;
    kept[at] = s.mag;
    const byte = (v: number) => Math.round(Math.min(1, Math.max(0, v)) * 255);
    out[at * 4] = byte((Math.min(0.8, Math.max(0.2, c.dx)) - 0.2) / 0.6);
    out[at * 4 + 1] = byte((Math.min(0.8, Math.max(0.2, c.dy)) - 0.2) / 0.6);
    out[at * 4 + 2] = byte((s.mag - BRIGHTEST) / (FAINTEST - BRIGHTEST));
    out[at * 4 + 3] = 1 + Math.round(hueOf(s.temperature) * 254);
  }
  return out;
}

// ------------------------------------------------------------------------------------------ the Milky Way (the night sky's second)

/** The Milky Way's picture of the sky, in the galaxy's ways: so many longitudes (and one more, its first again: no seam) by so many latitudes. */
export const MILKY = { wide: 128, high: 64 } as const;
/** How far out each way is summed (light years: past the galaxy's edge), in so many steps, each farther than the last. */
const MILKY_REACH = { most: 90_000, steps: 72 } as const;
/** How much more the dust dims each colour than the eye's (red, green, blue: the redder the less), as the galaxy's dust reddens light. */
export const REDDENS = [0.75, 1, 1.3] as const;
/** The stars' light's colour, the disc's (younger, whiter) and the bulge's (older, warmer). */
const DISC_LIGHT = [1, 0.97, 0.93] as const;
const BULGE_LIGHT = [1, 0.88, 0.72] as const;
/** How much of the galaxy's light at a place is its bulge's (system.ts: a bulge 2.2 times the disc's at the middle, its own width 3,600 light years). */
const bulgeShare = (x: number, y: number) => {
  const r = Math.hypot(x, y);
  const b = 2.2 * Math.exp(-((r / 3600) ** 2));
  return b / (b + Math.exp(-r / 11_000));
};

/** A smooth noise of the galaxy's own (0 to 1), the same for everyone: its dust's clouds. */
function cloud(x: number, y: number, z: number): number {
  const [i, j, k] = [Math.floor(x), Math.floor(y), Math.floor(z)];
  const [u, v, w] = [x - i, y - j, z - k].map((t) => t * t * (3 - 2 * t)) as [number, number, number];
  const at = (a: number, b: number, c: number) => {
    let h = Math.imul(a, 0x27d4eb2d) ^ Math.imul(b, 0x165667b1) ^ Math.imul(c, 0x9e3779b1);
    h = Math.imul(h ^ (h >>> 15), 0x2c1b3c6d);
    h ^= h >>> 13;
    return (h >>> 0) / 4294967296;
  };
  const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
  return lerp(
    lerp(lerp(at(i, j, k), at(i + 1, j, k), u), lerp(at(i, j + 1, k), at(i + 1, j + 1, k), u), v),
    lerp(lerp(at(i, j, k + 1), at(i + 1, j, k + 1), u), lerp(at(i, j + 1, k + 1), at(i + 1, j + 1, k + 1), u), v),
    w,
  );
}
/** How thick the dust is at a place, a share of its plane's mean: in clouds some 600 and 150 light years across, none between some. */
export function dustAt(x: number, y: number, z: number): number {
  const c = 0.65 * cloud(x / 600, y / 600, z / 600) + 0.35 * cloud(x / 150 + 17, y / 150 + 31, z / 150 + 7);
  return Math.exp(-Math.abs(z) / DUST.height) * Math.max(0, 2.2 * c - 0.45);
}

/**
 * The Milky Way's light along each way from a place (light years), as its sky would have it, by colour, in the galaxy's ways (MILKY: its longitude from
 * the galaxy's x axis round its z, then its latitude from the south): each way's stars' light summed out past the galaxy's edge (the density there times
 * the way's length: a star's light falls as the square of its distance, their number in a solid angle grows so), dimmed by the dust before it, as
 * bright as the same sum from the Earth's place makes the band's brightest (MILKY_EARTH) a share of: 1 there.
 */
export function milkyFrom(place: V3): Float32Array {
  const out = new Float32Array((MILKY.wide + 1) * MILKY.high * 3);
  const { most, steps } = MILKY_REACH;
  const ratio = most ** (1 / steps);
  for (let b = 0; b < MILKY.high; b++) {
    const lat = ((b + 0.5) / MILKY.high - 0.5) * Math.PI;
    for (let a = 0; a < MILKY.wide; a++) {
      const lon = ((a + 0.5) / MILKY.wide - 0.5) * 2 * Math.PI;
      const way = [Math.cos(lat) * Math.cos(lon), Math.cos(lat) * Math.sin(lon), Math.sin(lat)];
      const sum = [0, 0, 0];
      let tau = 0;
      let s0 = 0;
      for (let k = 1; k <= steps; k++) {
        const s1 = ratio ** k;
        const s = 0.5 * (s0 + s1);
        const ds = s1 - s0;
        s0 = s1;
        const [x, y, z] = [place[0] + way[0]! * s, place[1] + way[1]! * s, place[2] + way[2]! * s];
        const light = starsAt([x, y, z]) * ds;
        const warm = bulgeShare(x, y);
        for (let c = 0; c < 3; c++) sum[c]! += light * (DISC_LIGHT[c]! + (BULGE_LIGHT[c]! - DISC_LIGHT[c]!) * warm) * Math.exp(-tau * REDDENS[c]! * 0.921);
        // (Magnitudes of dust to its optical depth: 0.4 ln 10.)
        tau += DUST.perLy * dustAt(x, y, z) * ds;
      }
      for (let c = 0; c < 3; c++) out[(b * (MILKY.wide + 1) + a) * 3 + c] = sum[c]! / MILKY_EARTH;
    }
    for (let c = 0; c < 3; c++) out[(b * (MILKY.wide + 1) + MILKY.wide) * 3 + c] = out[b * (MILKY.wide + 1) * 3 + c]!;
  }
  return out;
}
/** The brightest of milkyFrom's sums from the Earth's place (lib/galaxy/system.ts SUN), its eye's (test/galaxyStars.test.ts keeps it so). */
export const MILKY_EARTH = 322.2;
/** The Milky Way's light as its picture keeps it: log2 of its share of the Earth's brightest, from so low to so high (alpha 0 to 1). */
export const MILKY_LOG = { low: -14, high: 8 } as const;

/**
 * The stars' own picture, as the sky reads it (glSky360.ts): the cells' rows (starCells), then the Milky Way's (milkyFrom: its colour, its brightest
 * channel 255; its light in alpha, MILKY_LOG), side by side as wide as the cells' six faces.
 */
export function galaxyPicture(cells: Uint8Array, side: number, milky: Float32Array): Uint8Array {
  const wide = 6 * side;
  const out = new Uint8Array(wide * (side + MILKY.high) * 4);
  out.set(cells, 0);
  for (let b = 0; b < MILKY.high; b++)
    for (let a = 0; a <= MILKY.wide; a++) {
      const i = (b * (MILKY.wide + 1) + a) * 3;
      const [r, g, bl] = [milky[i]!, milky[i + 1]!, milky[i + 2]!];
      const l = 0.2126 * r + 0.7152 * g + 0.0722 * bl;
      if (!(l > 0)) continue;
      const most = Math.max(r, g, bl);
      const o = ((side + b) * wide + a) * 4;
      out[o] = Math.round((r / most) * 255);
      out[o + 1] = Math.round((g / most) * 255);
      out[o + 2] = Math.round((bl / most) * 255);
      out[o + 3] = Math.round(Math.min(1, Math.max(0, (Math.log2(l) - MILKY_LOG.low) / (MILKY_LOG.high - MILKY_LOG.low))) * 255);
    }
  return out;
}
