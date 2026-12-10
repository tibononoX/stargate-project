// What the 3D planet's ground looks like, all of it (the 3D planet viewer's last step, "From space"; the owner's requests, 2026-12-09: "I just want to
// visualize the actual texture of the planet that comes out of the biomes, don't bother with light etc"; then "it needs to look much better than this,
// and retain details, and accuracy with the data of lower LODs. This will be the visual we'll slap onto planets in space, before the actual LOD kicks
// in with elevation"). Each way's colour as the 3D world paints its ground from space (camera/globeGlsl.ts globeOver, highAt, midAt and groundAt, by
// the same rules and the same noises where they show from space: a change to one is a change to the other): its map read aside, its rolling uplands
// over it (midAt) and its hills and ranges (highAt: from space, their mean); its biomes in their flat tones from its map and its climate, its plants,
// its rock and its snow its world's own (shared palette.ts landCover, its plants by its star's light, in their summer); its sea by its depth and
// frozen where it is cold, its lakes, rivers, salt and gravel. No light, no air, no clouds. Its finer sizes only where they show (globeGlsl.ts `lost`).
// Two differences from the 3D world, as the owner asked: what lies under a pixel is mixed by how much its ground rises and falls within it (`RELIEF`),
// not by the pixel's size alone, which from far off spread every snow line over tens of degrees and every coast over a kilometre of height: its
// plains and its ice sheets crisp, its ranges mottled; and baked (surfaceTexture.ts), its edges are as wide as a texel (`Widths`), never stairs. The
// small patterns of its woods and rocks (some hundreds of metres) are its own, not the 3D world's: only their sizes and their means are the same. Pure.
import { globeLand, landCover, type Biome, type Rgb, type Variant } from '@stargate/shared';
import { aside, CHANNELS, mapAt, noise3, toMap, WET, type V3 } from '../camera/globeMap.ts';
import { noise } from '../camera/land.ts';
import type { Lod } from '../camera/lod.ts';
import { MIDS, ridgesOf, ruggedOf } from '../camera/place.ts';
import type { Baked } from './surfaceTexture.ts';

export type C3 = [number, number, number];
/** What the surface's colours need of a world (made.ts Made). */
export type World = Pick<import('./made.ts').Made, 'env' | 'seed' | 'body' | 'system' | 'map' | 'tuning' | 'place'>;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const mixN = (a: number, b: number, t: number) => a + (b - a) * t;
const mix3 = (a: C3, b: readonly number[], t: number): C3 => [a[0] + (b[0]! - a[0]) * t, a[1] + (b[1]! - a[1]) * t, a[2] + (b[2]! - a[2]) * t];
const times = (a: readonly number[], b: readonly number[]): C3 => [a[0]! * b[0]!, a[1]! * b[1]!, a[2]! * b[2]!];
const scaled = (a: readonly number[], k: number): C3 => [a[0]! * k, a[1]! * k, a[2]! * k];
const of = (c: Rgb, k = 1): C3 => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
/** How much of a size (m) is smaller than a pixel (m): its mean where it all is (globeGlsl.ts `lost`). */
export const lost = (px: number, size: number) => smooth(0.22, 0.8, px / size);
/** A seasonal land's summer look, as the 3D world paints its own (world.ts `SUMMER`). */
const SUMMER: Partial<Record<Biome, Variant>> = { forest: 'mixed', taiga: 'spruce', tundra: 'summer', savanna: 'green' };
/**
 * How much its ground rises and falls under a pixel (m), at most: `flat` on its plains and its seas' floors, up to `flat + ranges` in its highest
 * ranges (its map's mountains, as high as its rock bears them). Its snow line and its coasts mixed by that, never more than half a pixel (the 3D world's).
 */
export const RELIEF = { flat: 40, ranges: 1500 };

/** A world's own colours, how fast its air cools with height (°C a metre), its radius (m), how high its ranges stand (its crests' share of 2,500 m), and its turn: from the gate's land's ways to its map's (globeMap.ts toMap). */
export type Palette = { grass: C3; leaf: C3; rock: C3; snow: C3; lapse: number; radius: number; ridges: number; turn: number[] };
export function paletteOf(made: World): Palette {
  const { env, seed } = made;
  const cover = landCover({ ...env, variant: SUMMER[env.biome] ?? env.variant }, seed);
  // (Its world's own, as world.ts gives the 3D world's: its leaves a little brighter than its forest's tone.)
  return {
    grass: of(cover.grass),
    leaf: of(cover.forest, 1.3),
    rock: of(cover.rock),
    snow: of(cover.snow),
    lapse: globeLand(env, seed, made.body, made.system.star.age, made.tuning.water).lapse / 1000,
    radius: made.map.radiusKm * 1000,
    ridges: ridgesOf(made.map),
    turn: toMap(made.place, made.place.latitude),
  };
}

/** A noise in the flat land round the gate (camera/land.ts `noise`, the shaders' `same`), its mean where a pixel hides it (globeGlsl.ts `lod`). */
const lod2 = (x: number, z: number, size: number, n: number, px: number) => {
  const k = lost(px, size);
  return k >= 1 ? 0.5 : mixN(noise(x / size, z / size, n), 0.5, k);
};
/** Its ridges' (globeGlsl.ts `ridged`): 0.64 their mean. */
const ridged2 = (x: number, z: number, size: number, n: number, px: number) => {
  const k = lost(px, size);
  return k >= 1 ? 0.64 : mixN(1 - Math.abs(2 * noise(x / size, z / size, n) - 1), 0.64, k);
};
/** Its hills and its ranges over its map, m, at the flat place (x, z) round the gate (globeGlsl.ts highAt: the same): `up` how mountainous, `cut` how cut into hills. */
export function hillsAt(x: number, z: number, up: number, cut: number, px: number): number {
  const relief = 0.45 + 0.55 * smooth(0, 0.6, up);
  const h = relief * (400 * (lod2(x, z, 1900, 11, 3 * px) - 0.34) + 120 * (lod2(x, z, 620, 12, 3 * px) - 0.5) + 34 * (lod2(x, z, 210, 13, 3 * px) - 0.5));
  if (up <= 0 && cut <= 0) return h;
  const [qx, qz] = [x + 2600 * (lod2(x, z, 3900, 18, px) - 0.5), z + 2600 * (lod2(x, z, 3900, 19, px) - 0.5)];
  const hills = h + cut * 420 * (0.6 * ridged2(qx, qz, 9000, 23, px) + 0.4 * ridged2(qx, qz, 3700, 24, px) - 0.64);
  if (up <= 0) return hills;
  const r = ridged2(qx, qz, 5200, 14, px);
  const s = ridged2(qx, qz, 2100, 15, px);
  return hills + up * 2500 * (0.17 + 0.38 * r * r + 0.25 * (0.3 + 0.7 * r) * s + 0.14 * (0.2 + 0.8 * s) * ridged2(qx, qz, 860, 16, px) + 0.06 * ridged2(x, z, 340, 17, px));
}
/** Its rolling uplands and lowlands over some tens of km, m (globeGlsl.ts midAt: the same), the way d of the gate's land, `over` how high over its sea its map has it. */
export function midAt(d: V3, px: number, over: number, radius: number): number {
  let [sum, k, a] = [0, radius / 80_000, 700];
  for (let i = 0; i < MIDS; i++) {
    const gone = lost(px, radius / k);
    if (gone >= 1) break;
    sum += a * (noise3(d[0] * k + 5.3, d[1] * k + 1.9, d[2] * k + 8.1, 60 + i) - 0.5) * (1 - gone);
    k *= 2.1;
    a *= 0.5;
    // (So far over the sea or under it that the smaller sizes could never make a coast: no more of them.)
    if (Math.abs(over + sum) > a + 450) break;
  }
  return sum;
}

/** What a way's colour is made from (`fieldsAt`), each at its place in a row of `FIELDS`. */
export const F = { high: 0, surface: 1, lakes: 2, mx: 3, river: 4, salt: 5, gravel: 6, warm: 7, rain: 8, summer: 9, winter: 10, wets: 11, kz: 12, country: 13, relief: 14, ny: 15, x: 16, z: 17 } as const;
export const FIELDS = 18;

/**
 * What its ground is the way d (the map's), seen over `px` metres, into `out` from `o`: `m` its land there (height over the sea, warmth, rain, how
 * mountainous) and `w` its water (its surface, its river, its salt, its gravel), both read aside as the 3D world reads them; `k` its climate (half its
 * year's swing, its rain's season, its driest moment).
 */
export function fieldsAt(d: V3, m: ArrayLike<number>, w: ArrayLike<number>, k: ArrayLike<number>, px: number, p: Palette, out: Float32Array, o = 0): void {
  const R = p.radius;
  const t = p.turn;
  // The same way in the gate's land (the 3D world's own), and as a place of its flat land round the gate (globe.ts flatAt).
  const at: V3 = [t[0]! * d[0] + t[1]! * d[1] + t[2]! * d[2], t[3]! * d[0] + t[4]! * d[1] + t[5]! * d[2], t[6]! * d[0] + t[7]! * d[1] + t[8]! * d[2]];
  const flat = Math.hypot(at[0], at[2]);
  const off = flat < 1e-12 ? 0 : R * Math.atan2(flat, at[1]);
  const [x, z] = flat < 1e-12 ? [0, 0] : [(at[0] / flat) * off, (at[2] / flat) * off];
  // How high its ground stands, as the 3D world raises it over its map: its rolling uplands, its hills and its ranges.
  const up = Math.max(0, m[3]!) * p.ridges;
  const cut = ruggedOf(at, m[0]!, R);
  const hills = hillsAt(x, z, up, cut, px);
  const high = m[0]! + midAt(at, px, m[0]!, R) + hills;
  // (Its slopes, while they are bigger than a pixel, never drawn steeper from space: globeGlsl.ts globeOver.)
  let ny = 1;
  if (px < 4000) {
    const e = Math.max(70, px);
    const [dx, dz] = [hills - hillsAt(x + e, z, up, cut, px), hills - hillsAt(x, z + e, up, cut, px)];
    ny = e / Math.hypot(dx, e, dz);
  }
  // Its warmth over the year, cooler as it stands higher than its map has it, and its rain, their borders never the map's cells.
  const s1 = R / 150_000;
  const s2 = R / 90_000;
  const warm = m[1]! - p.lapse * (high - m[0]!) + 3 * (mixN(noise3(at[0] * s1 + 3.1, at[1] * s1 + 3.1, at[2] * s1 + 3.1, 70), 0.5, lost(px, 150_000)) - 0.5);
  const rain = m[2]! * (1 + 0.9 * (mixN(noise3(at[0] * s2 + 8.7, at[1] * s2 + 8.7, at[2] * s2 + 8.7, 71), 0.5, lost(px, 90_000)) - 0.5));
  out[o + F.high] = high;
  out[o + F.surface] = w[0]!;
  out[o + F.lakes] = smooth(1, 3, Math.abs(w[0]!));
  out[o + F.mx] = m[0]!;
  out[o + F.river] = w[1]!;
  out[o + F.salt] = w[2]!;
  out[o + F.gravel] = w[3]!;
  out[o + F.warm] = warm;
  out[o + F.rain] = rain;
  out[o + F.summer] = warm + k[0]!;
  out[o + F.winter] = warm - k[0]!;
  out[o + F.wets] = rain / Math.max(0.02, 0.02 * warm + k[1]!);
  out[o + F.kz] = k[2]!;
  out[o + F.country] = 0.6 * lod2(x, z, 26_000, 97, px) + 0.4 * lod2(x, z, 7300, 98, px);
  out[o + F.relief] = Math.min(0.5 * px, RELIEF.flat + RELIEF.ranges * Math.min(1, up));
  out[o + F.ny] = ny;
  out[o + F.x] = x;
  out[o + F.z] = z;
}

/** How much more its crisp edges are spread, each in its own units, as fast as what makes them changes from one texel to the next (surfaceTexture.ts): its coasts' (m), its lakes' (m), its slopes', its summer's (°C). */
export type Widths = { sea: number; lake: number; steep: number; summer: number };
const NONE: Widths = { sea: 0, lake: 0, steep: 0, summer: 0 };

/** The ground's colour from what it is (`fieldsAt`'s, from `o`), seen over `px` metres, 0 to 1 into `out`. */
export function paint(f: Float32Array, o: number, px: number, p: Palette, out: C3, widths: Widths = NONE): C3 {
  const [high, surface, lakes, mx] = [f[o + F.high]!, f[o + F.surface]!, f[o + F.lakes]!, f[o + F.mx]!];
  const [warm, rain, summer, winter, wets, kz, country, relief, ny, x, z] = [f[o + F.warm]!, f[o + F.rain]!, f[o + F.summer]!, f[o + F.winter]!, f[o + F.wets]!, f[o + F.kz]!, f[o + F.country]!, f[o + F.relief]!, f[o + F.ny]!, f[o + F.x]!, f[o + F.z]!];
  // Its sea and its lakes: wherever its ground lies under their surface (the sea's as it is drawn, a lake's as its map has it).
  const sea = mixN(1 - smooth(-1, 1, (high - surface) / Math.hypot(4 + 0.5 * relief, widths.sea)), 1 - smooth(-1, 1, (mx - surface) / Math.hypot(1 + 0.5 * relief, widths.lake)), lakes);
  // Its climate there: woods where it rains enough, none where it is too cold for trees.
  const broad = lod2(x, z, 420, 90, px) * 0.6 + lod2(x + 9 * 150, z + 9 * 150, 150, 91, px) * 0.4;
  const wet = smooth(1, 2.6, wets + 0.4 * (country - 0.5)) * smooth(7, 10, summer);
  const woods = smooth(-1, 1, (broad - (0.98 - wet * 0.85 + 0.5 * (country - 0.5))) / (0.03 + 0.1 * lost(px, 420)));
  const tops = lod2(x + 2 * 60, z + 2 * 60, 60, 92, px);
  const hot = smooth(13, 23, warm);
  const cold = smooth(2, -7, warm);
  // Desert under half its dry edge; tropical where its coldest season stays over 18 °C: jungle where even its driest month is wet enough.
  const dry = smooth(0.62, 0.4, wets + 0.15 * (country - 0.5));
  const jungle = smooth(14, 20, winter) * smooth(-15, 15, (rain * kz * 1000) / 12 - Math.min(60, 100 - 40 * rain));
  // Meadows; steppe as it dries, savanna's ochre where it is hot and dry for a season, tundra's browns in the cold.
  let grass = times(p.grass, mix3([0.82, 0.95, 0.8], [1.14, 1.02, 0.76], smooth(1.8, 0.7, wets)));
  grass = mix3(grass, [0.6, 0.53, 0.3], hot * (1 - jungle) * smooth(3, 1.2, wets) * 0.75);
  grass = mix3(grass, [0.5, 0.47, 0.36], smooth(10, 6, summer));
  const sand = mix3([0.58, 0.54, 0.46], mix3([0.78, 0.64, 0.42], [0.68, 0.45, 0.28], smooth(0.35, 0.7, country)), smooth(2, 16, warm));
  // Woods: the taiga's dark blue-greens in the cold, the jungle's deep ones where it is hot and wet.
  const leaf = times(times(scaled(p.leaf, 0.94 + 0.14 * smooth(0.4, 0.6, tops)), mix3([1, 1, 1], [0.72, 0.86, 0.84], cold)), mix3([1, 1, 1], [0.7, 0.95, 0.62], hot * jungle));
  // (From high up the meadows are hardly paler than the woods.)
  grass = mix3(grass, scaled(leaf, 1.25), 0.45 * (1 - dry));
  let c = mix3(mix3(grass, leaf, woods * (1 - dry)), sand, dry);
  // Bare rock over the trees and on what is too steep for soil, snow over the snow line.
  const rough = 260 * (lod2(x, z, 900, 93, px) - 0.5) + 120 * (lod2(x + 5 * 230, z + 5 * 230, 230, 94, px) - 0.5);
  const soft = Math.hypot(0.1 + 0.004 * (14 + relief), widths.summer);
  const steep = smooth(-1, 1, (0.74 - ny + 0.00012 * (high - 300)) / Math.hypot(0.02, widths.steep));
  const bare = Math.max(smooth(-1, 1, (4 - summer + 0.006 * rough) / soft), steep);
  c = mix3(c, mix3(p.rock, scaled(sand, 0.8), 0.6 * dry), bare);
  const ice = smooth(-1, 1, (-1 - summer - 5 * Math.max(0, 0.78 - ny) + 0.005 * rough) / soft);
  c = mix3(c, p.snow, ice);
  // Bare gravel: a braided river's bed, a dry fan; a salt lake's white shores and its flats.
  c = mix3(c, mix3([0.6, 0.57, 0.5], sand, 0.35 * dry), clamp01(f[o + F.gravel]!));
  const salt = clamp01(f[o + F.salt]!);
  c = mix3(c, [0.88, 0.86, 0.8], 0.85 * salt * smooth(0.35, 0.9, salt));
  // Its loess (its water's third number under 0: marks.ts): a pale yellow-brown silt, most where little grows on it.
  c = mix3(c, [0.72, 0.64, 0.44], 0.5 * clamp01(-f[o + F.salt]!) * (1 - 0.6 * woods * (1 - dry)) * (1 - ice));
  // The sea and the lakes: paler over their shallows, a salt lake's paler and greener; frozen where their summer stays under freezing (the map's warmth
  // over water is its surface's: never colder for its depth), their shallows a little sooner. Its rivers, as wide as they are.
  const under = mixN(high - surface, mx - surface, lakes);
  let water = mix3([0.025, 0.085, 0.17], [0.06, 0.24, 0.29], smooth(-600, 0, under));
  water = mix3(water, [0.2, 0.46, 0.48], 0.7 * salt);
  const river = clamp01(f[o + F.river]!) * (1 - sea);
  const floes = smooth(2, -1, summer - 1.5 * smooth(-300, 0, under) + 3 * (country - 0.5));
  c = mix3(c, mix3([0.06, 0.16, 0.24], p.snow, floes), river);
  c = mix3(c, mix3(water, p.snow, floes), sea);
  [out[0], out[1], out[2]] = c;
  return out;
}

/** A colour a way (0 to 255 into `out` at `o`), told first how big a pixel is at the map's middle (`look`: in radii), `stretch` how much bigger it is there. */
export type SurfacePaint = { colour: (d: V3, out: Uint8ClampedArray, o: number, stretch?: number) => void; look: (radiiPerPixel: number) => void; swatches: { colour: C3; label: string }[] };

/**
 * The surface of a world's 3D planet: its baked texture (surfaceTexture.ts) where it is there; where its finer levels (`lod`) have more than it, those,
 * worked out at each pixel: finer than its texture's level as long as its texels are no bigger than a pixel, any of them once they are.
 */
export function surfaceOf(made: World, lod: Lod | null, baked: Baked | null = null): SurfacePaint {
  const { map } = made;
  const p = paletteOf(made);
  const [m, k, w] = [new Float32Array(CHANNELS), new Float32Array(CHANNELS), new Float32Array(WET)];
  const fields = new Float32Array(FIELDS);
  const c: C3 = [0, 0, 0];
  let radii = 1 / 512;
  return {
    swatches: [
      { colour: p.grass, label: 'its grass' },
      { colour: p.leaf, label: 'its woods' },
      { colour: p.rock, label: 'its rock' },
      { colour: p.snow, label: 'its snow' },
    ],
    look: (r) => {
      radii = r;
    },
    colour: (d, out, o, stretch = 1) => {
      const seen = radii * stretch;
      // (Its land and its water read a little aside, as the 3D world reads them, so that none of its cells' edges runs straight; its climate as it is.)
      const q = aside(d, map.radiusKm);
      // How much of it its texture shows: all of it but where its finer levels have more.
      let shown = 0;
      if (baked?.has(d)) {
        const magnified = baked ? smooth(0.6, 1.2, baked.texelAt(d) / seen) : 0;
        shown = lod ? 1 - (magnified * lod.finerThan(q, 0) + (1 - magnified) * lod.finerThan(q, baked.level)) : 1;
        if (shown > 0) baked.sample(d, out, o, seen);
        if (shown >= 1) return;
      }
      if (lod) {
        lod.at(q, m);
        lod.at(q, w, true);
      } else {
        mapAt(map.cells, map.size, q, m);
        mapAt(map.wet, map.size, q, w);
      }
      mapAt(map.climate, map.size, d, k);
      fieldsAt(d, m, w, k, seen * p.radius, p, fields);
      paint(fields, 0, seen * p.radius, p, c);
      for (let i = 0; i < 3; i++) out[o + i] = Math.round(mixN(255 * clamp01(c[i]!), out[o + i]!, shown));
    },
  };
}
