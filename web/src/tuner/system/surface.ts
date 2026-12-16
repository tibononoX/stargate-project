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
import { CHOICE, COVERS, coverWeights, FAR_SOFT, forestMargin, crownsOver, firShare, GRASSY, growingWarmth, inland, MEADOW_MEAN, N_COVERS, standOf, STONE_MEAN, THIN, tonesNow, TONES_EACH, TUNDRA_SOIL, unrusted, WOOD_HIDES, WOODED, type Cover, type CoverClimate } from '../camera/cover.ts';
import { CROWNS_OVER, FIR_CROWN } from '../camera/canopy.ts';
import { grassed } from '../camera/grassSeen.ts';
import { wetEnough } from '../camera/climate.ts';
import { coverShares } from '../camera/coverMap.ts';
import { RIBBON_FAR } from '../camera/wetGround.ts';
import type { KitNumbers } from '../camera/kit.ts';
import { BARE_UNDER } from '../camera/biomes.ts';
import { seaAt } from '../camera/coasts.ts';
import { STEEP_ROCK } from '../camera/relief.ts';
import { globeLand, landCover, type Biome, type Rgb, type Variant } from '@stargate/shared';
import { aside, CHANNELS, mapAt, noise3, toMap, WET, type GatePlace, type V3 } from '../camera/globeMap.ts';
import { noise, woodsMean } from '../camera/land.ts';
import { COUNTRY_GOES } from '../camera/look.ts';
import type { Lod } from '../camera/lod.ts';
import { BY_SEA, hilled, pointOf, reliefAt, seenAbout, shored } from '../camera/relief.ts';
import { MIDS, midShift, ridgesOf, ruggedOf } from '../camera/place.ts';
import { CHANGING, inSeason, KEPT, LEAVES, SAVANNA, SNOW, type SeasonNow } from './season.ts';
import type { Baked } from './surfaceTexture.ts';

export type C3 = [number, number, number];
/** What the surface's colours need of a world (made.ts Made). */
/** A world as its ground is painted from: its place on its map (a gate's, or where one would stand on a planet with none: camera/neighbours.ts neighbourPlace) lays its small patterns. */
export type World = Pick<import('./made.ts').Made, 'env' | 'seed' | 'body' | 'system' | 'map' | 'tuning'> & { place: GatePlace & { latitude: number } };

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
/** `kit`: what the world can have (camera/kit.ts); `tones`: every cover's in its summer (camera/cover.ts tonesNow, its north's half), the savanna's plants in
 * what season.ts turns them from (SAVANNA). */
export type Palette = { grass: C3; leaf: C3; rock: C3; snow: C3; lapse: number; radius: number; ridges: number; turn: number[]; kit: KitNumbers; tones: Float32Array };
/** Every cover's tones in its summer, the savanna's plants in what the viewer's season turns them from (season.ts SAVANNA, its tints). */
function summerTones(env: World['env'], seed: number): Float32Array {
  const tones = tonesNow(env, seed, 0).slice(0, N_COVERS * TONES_EACH * 3);
  tones.set(SAVANNA, COVERS.indexOf('savanna') * TONES_EACH * 3);
  return tones;
}
/** Where in COVERS: the bare soil's covers (no grass, but ice and bare rock, laid over as themselves), and those read by name. */
const BARE_SOIL = COVERS.flatMap((c, i) => (!GRASSY[c] && c !== 'ice' && c !== 'bare rock' ? [i] : []));
const AT = (c: Cover) => COVERS.indexOf(c);
const SHARES = new Float32Array(N_COVERS);
/** The bare grounds, as its legend names them. */
const BARE_NAMES = { badlands: 'badlands', 'frost-broken stone': 'frost-broken stone', 'dried sea bed': 'old seas’ floors', 'high ground': 'old high ground', 'lava plain': 'old lava plains' } as const;
/** A cover's soil in its summer, as the palette has it. */
const soilTone = (p: Palette, cover: Cover): C3 => {
  const o = (AT(cover) * TONES_EACH + 2) * 3;
  return [p.tones[o]!, p.tones[o + 1]!, p.tones[o + 2]!];
};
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
    kit: made.map.kit,
    tones: summerTones(env, seed),
  };
}

/** A noise in the flat land round the gate (camera/land.ts `noise`, the shaders' `same`), its mean where a pixel hides it (globeGlsl.ts `lod`). */
const lod2 = (x: number, z: number, size: number, n: number, px: number) => {
  const k = lost(px, size);
  return k >= 1 ? 0.5 : mixN(noise(x / size, z / size, n), 0.5, k);
};
/** The same for what tints a whole country, gone sooner (camera/look.ts COUNTRY_GOES; globeGlsl.ts `blurred`): never specks. */
const tint2 = (x: number, z: number, size: number, n: number, px: number) => {
  const k = smooth(COUNTRY_GOES[0], COUNTRY_GOES[1], px / size);
  return k >= 1 ? 0.5 : mixN(noise(x / size, z / size, n), 0.5, k);
};
/** Along the flat land round the gate's x and z at the way d (globe.ts frameAt's first and last, carried from the gate), m a metre. */
const sideways = (d: V3): [V3, V3] => {
  const k = 1 + d[1];
  if (k < 1e-9) return [[1, 0, 0], [0, 0, 1]];
  const along = (v: V3): V3 => {
    const t = (d[0] * v[0] + (d[1] + 1) * v[1] + d[2] * v[2]) / k;
    return [v[0] - d[0] * t + 2 * d[0] * v[1], v[1] - (d[1] + 1) * t + 2 * d[1] * v[1], v[2] - d[2] * t + 2 * d[2] * v[1]];
  };
  return [along([1, 0, 0]), along([0, 0, 1])];
};
/** Its rolling uplands and lowlands over some tens of km, m (globeGlsl.ts midAt: the same, in full since 2026-12-10, the owner's: no shortcut far from the coasts; less of them near its sea's level since
 * 2026-12-12, camera/relief.ts `shored`), the way d of the gate's land. */
export function midAt(d: V3, px: number, radius: number): number {
  let [sum, k, a] = [0, radius / 80_000, 700];
  const o = midShift(radius);
  for (let i = 0; i < MIDS; i++) {
    const gone = lost(px, radius / k);
    if (gone >= 1) break;
    sum += a * (noise3(d[0] * k + o[0], d[1] * k + o[1], d[2] * k + o[2], 60 + i) - 0.5) * (1 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}

/** What a way's colour is made from (`fieldsAt`), each at its place in a row of `FIELDS`. */
export const F = { high: 0, surface: 1, lakes: 2, mx: 3, river: 4, salt: 5, gravel: 6, warm: 7, rain: 8, summer: 9, winter: 10, wets: 11, kz: 12, country: 13, relief: 14, ny: 15, x: 16, z: 17, term: 18 } as const;
export const FIELDS = 19;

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
  const q = pointOf(at, R);
  const hills = reliefAt(q, up, cut, px);
  const high = m[0]! + shored(m[0]!, midAt(at, px, R), hills, seenAbout(up));
  // (Its slopes, while they are bigger than a pixel, never drawn steeper from space: globeGlsl.ts globeOver.)
  let ny = 1;
  if (px < 4000) {
    const e = Math.max(70, px);
    const [ex, ez] = sideways(at);
    const step = (v: V3): V3 => [q[0] + e * v[0], q[1] + e * v[1], q[2] + e * v[2]];
    const has = hilled(m[0]!);
    const [dx, dz] = [has * (hills - reliefAt(step(ex), up, cut, px)), has * (hills - reliefAt(step(ez), up, cut, px))];
    ny = e / Math.hypot(dx, e, dz);
  }
  // Its warmth over the year, cooler as it stands higher than its map has it, and its rain: as its trees have it, no noise of its own over it
  // (docs/LAND_UP_CLOSE_PLAN.md phase 1).
  const warm = m[1]! - p.lapse * (high - m[0]!);
  const rain = m[2]!;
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
  out[o + F.country] = 0.6 * tint2(x, z, 26_000, 97, px) + 0.4 * tint2(x, z, 7300, 98, px);
  out[o + F.relief] = Math.min(0.5 * px, RELIEF.flat + RELIEF.ranges * Math.min(1, up));
  out[o + F.ny] = ny;
  out[o + F.x] = x;
  out[o + F.z] = z;
  out[o + F.term] = k[1]!;
}

/** How much more its crisp edges are spread, each in its own units, as fast as what makes them changes from one texel to the next (surfaceTexture.ts): its coasts' (m), its lakes' (m), its slopes', its summer's (°C). */
export type Widths = { sea: number; lake: number; steep: number; summer: number };
const NONE: Widths = { sea: 0, lake: 0, steep: 0, summer: 0 };

/** Two colours too small to tell apart, the second's share k: their light's mean (camera/canopy.ts among). */
const among = (a: C3, b: C3, k: number): C3 => [0, 1, 2].map((i) => Math.sqrt(a[i]! ** 2 + (b[i]! ** 2 - a[i]! ** 2) * k)) as C3;
/** Its woods' crowns from above by their covers' shares (camera/canopy.ts crownsHere): each its own trees', its woods' firs among them by its warmth. */
function crownsFrom(w: ArrayLike<number>, p: Palette, warm: number): C3 {
  const [sum, firs]: [C3, number] = [[0, 0, 0], clamp01(firShare(warm, 0))];
  let all = 0;
  COVERS.forEach((c, i) => {
    const k = w[i]! * WOODED[c];
    if (!(k > 0)) return;
    const over = CROWNS_OVER[c] ?? CROWNS_OVER.woods!;
    const s = c === 'woods' ? firs : 0;
    for (let n = 0; n < 3; n++) sum[n] = sum[n]! + k * ((1 - s) * (over[n]! * p.tones[(i * TONES_EACH + 1) * 3 + n]!) ** 2 + s * FIR_CROWN[n]! ** 2);
    all += k;
  });
  return sum.map((v) => Math.sqrt(v / Math.max(all, 1e-9))) as C3;
}

/**
 * The ground's colour from what it is (`fieldsAt`'s, from `o`), seen over `px` metres, 0 to 1 into `out`: in its summer's leaves, white only where its
 * ice never melts. `kept`: what its other seasons are made from there (season.ts `KEPT`), where they are asked for.
 */
export function paint(f: Float32Array, o: number, px: number, p: Palette, out: C3, widths: Widths = NONE, kept: Float32Array | null = null): C3 {
  const [high, surface, lakes, mx] = [f[o + F.high]!, f[o + F.surface]!, f[o + F.lakes]!, f[o + F.mx]!];
  const [warm, rain, summer, winter, wets, kz, country, relief, ny, x, z] = [f[o + F.warm]!, f[o + F.rain]!, f[o + F.summer]!, f[o + F.winter]!, f[o + F.wets]!, f[o + F.kz]!, f[o + F.country]!, f[o + F.relief]!, f[o + F.ny]!, f[o + F.x]!, f[o + F.z]!];
  // Its sea and its lakes: wherever its ground lies under their surface (the sea's as it is drawn, a lake's as its map has it). (Its shores mixed by what little its land rises and falls
  // there: camera/relief.ts `shored`.)
  const shore = relief * Math.max(BY_SEA.shore, hilled(mx));
  const sea = mixN(1 - smooth(-1, 1, (high - surface) / Math.hypot(0.2 + 0.5 * shore, widths.sea)), 1 - smooth(-1, 1, (mx - surface) / Math.hypot(1 + 0.5 * relief, widths.lake)), lakes);
  // Its covers there, by the chain the land near one goes by (camera/cover.ts coverWeights), as globeGlsl.ts groundAt has them from afar: the field lost
  // so far off, their borders the band its ragged ones average to (FAR_SOFT); each in its own summer's tones, turned with the season by season.ts.
  const climate: CoverClimate = { summer, warm, winter, wets, growing: growingWarmth(warm, summer - warm), dry: wetEnough(rain * 1000) - (rain * kz * 1000) / 12, belts: 0, term: f[o + F.term]! };
  const w = coverWeights(climate, 0, FAR_SOFT, SHARES, p.kit, surface < -0.5 ? inland(high) : high);
  // (Along its rivers in a dry land, its green ribbon: globeGlsl.ts groundAt, wetGround.ts RIBBON_FAR.)
  const green = p.kit.noPlants > 0.5 ? 0 : RIBBON_FAR.most * smooth(RIBBON_FAR.river[0], RIBBON_FAR.river[1], f[o + F.river]!) * (1 - smooth(0.8, 1.2, wets)) * smooth(CHOICE.treeLine - CHOICE.warmth, CHOICE.treeLine + CHOICE.warmth, climate.growing) * Math.min(1, RIBBON_FAR.wide / Math.max(px, 1));
  if (green > 0) {
    for (let i = 0; i < N_COVERS; i++) w[i]! *= 1 - green;
    w[AT('green ribbon')]! += green;
  }
  const tones = (t: number): C3 => {
    const sum: C3 = [0, 0, 0];
    for (let i = 0; i < N_COVERS; i++) {
      const o = (i * TONES_EACH + t) * 3;
      for (let k = 0; k < 3; k++) sum[k] = sum[k]! + w[i]! * p.tones[o + k]!;
    }
    return sum;
  };
  const [grass, soil] = [tones(0), tones(2)];
  // How much of it is wooded, its woods thinning towards their limit, its trees standing as the near land's do from afar (land.ts WOODS); how much of its
  // open ground is bare soil (no grass: a desert's, the bare grounds', a tundra's patches as they average out).
  const grownTo = smooth(0, THIN.within, forestMargin(climate, 0));
  const grown = THIN.fewest + (1 - THIN.fewest) * grownTo;
  // (Standing as its covers' trees stand, under one roof or in groves: globeGlsl.ts, biomeKit.ts stand.)
  const stood = woodsMean(standOf(w, 0, 0, 0));
  const full = COVERS.reduce((sum, c, i) => sum + WOODED[c] * w[i]!, 0);
  // (As much as its crowns hide from above, as it is painted where no tree is drawn: globeGlsl.ts groundAt.)
  const woods = WOOD_HIDES.all * stood * crownsOver(w, wets, grownTo);
  const bareSoil = BARE_SOIL.reduce((sum, i) => sum + w[i]!, 0) + TUNDRA_SOIL * w[AT('tundra')]!;
  const dry = w[AT('desert')]!;
  // (Its meadows as the near land's on average, under their grass as it is seen past its last tufts (camera/grassSeen.ts); its woods their trees' crowns
  // (camera/canopy.ts CROWNS_OVER); two colours too small to tell apart by their light's mean: globeGlsl.ts groundAt.)
  const open = mix3(grassed(times(grass, MEADOW_MEAN), w, GRASSY, 1, summer, stood * full * grown), soil, bareSoil);
  let c = among(open, full > 0 ? crownsFrom(w, p, warm) : open, woods);
  // Its bare rock and its ice as covers, as near one.
  const stone = scaled(p.rock, STONE_MEAN);
  c = mix3(c, stone, w[AT('bare rock')]!);
  c = mix3(c, p.snow, w[AT('ice')]!);
  // Bare rock over the trees and on what is too steep for soil, snow over the snow line.
  const rough = 260 * (lod2(x, z, 900, 93, px) - 0.5) + 120 * (lod2(x + 5 * 230, z + 5 * 230, 230, 94, px) - 0.5);
  const soft = Math.hypot(0.1 + 0.004 * (14 + relief), widths.summer);
  const steep = smooth(-1, 1, (STEEP_ROCK.ny - ny + STEEP_ROCK.perM * (high - STEEP_ROCK.from)) / Math.hypot(0.02, widths.steep));
  const bare = Math.max(smooth(-1, 1, (BARE_UNDER - summer + 0.006 * rough) / soft) * (1 - p.kit.noWater), steep);
  c = mix3(c, stone, bare);
  // (Without water, its caps alone.)
  const ice = mixN(smooth(-1, 1, (-1 - summer - 5 * Math.max(0, 0.78 - ny) + 0.005 * rough) / soft), smooth(-1, 1, (p.kit.caps - summer) / CHOICE.warmth), p.kit.noWater);
  c = mix3(c, p.snow, ice);
  // Bare gravel: a braided river's bed, a dry fan; a salt lake's white shores and its flats.
  c = mix3(c, mix3([0.6, 0.57, 0.5], soil, 0.35), clamp01(f[o + F.gravel]!));
  const salt = clamp01(f[o + F.salt]!);
  c = mix3(c, [0.88, 0.86, 0.8], 0.85 * salt * smooth(0.35, 0.9, salt));
  // Its loess (its water's third number under 0: marks.ts): a pale yellow-brown silt, most where little grows on it.
  c = mix3(c, [0.72, 0.64, 0.44], 0.5 * clamp01(-f[o + F.salt]!) * (1 - 0.6 * woods * (1 - dry)) * (1 - ice));
  // The sea and the lakes: paler over their shallows, a salt lake's paler and greener; frozen where their summer stays under freezing (the map's warmth
  // over water is its surface's: never colder for its depth), their shallows a little sooner. Its rivers, as wide as they are.
  const under = mixN(high - surface, mx - surface, lakes);
  let water = seaAt(under);
  water = mix3(water, [0.2, 0.46, 0.48], 0.7 * salt);
  const river = clamp01(f[o + F.river]!) * (1 - sea);
  const floes = smooth(2, -1, summer - 1.5 * smooth(-300, 0, under) + 3 * (country - 0.5));
  c = mix3(c, mix3([0.06, 0.16, 0.24], p.snow, floes), river);
  c = mix3(c, mix3(water, p.snow, floes), sea);
  [out[0], out[1], out[2]] = c;
  if (kept) {
    // (Its snow's line as its ice's, steeper ground barer, ragged; its waters', their shallows sooner, its sea's salt later.)
    const ground = warm + 5 * Math.max(0, 0.78 - ny) - 0.005 * rough;
    const waters = warm - 1.5 * smooth(-300, 0, under) + 3 * (country - 0.5) + SNOW.sea * (1 - lakes);
    // (No snow lies where there is no water.)
    // (A Mars's frost, where it is as cold then as its caps are all summer: its year, as near one.)
    kept[0] = p.kit.noWater > 0.5 ? (p.kit.caps > -900 ? ground + SNOW.at - p.kit.caps : 99) : mixN(ground, waters, sea);
    // How much of it its changing plants cover (`CHANGING`), by its covers' shares: its woods' canopy where they lose their leaves (`LEAVES`), its taiga's,
    // its tundra, its savanna's open ground.
    const seen = (1 - bare) * (1 - ice) * (1 - clamp01(f[o + F.gravel]!)) * (1 - salt) * (1 - river) * (1 - sea);
    const share = (cover: Cover) => w[AT(cover)]! * seen;
    const canopy = woods / Math.max(full, 1e-6);
    const of = { woods: share('woods') * canopy * smooth(LEAVES.keep, LEAVES.fall, winter), taiga: share('taiga') * canopy, tundra: share('tundra'), savanna: share('savanna') * (1 - WOODED.savanna * canopy) };
    CHANGING.forEach((cover, i) => (kept[1 + i] = of[cover]));
  }
  return out;
}

/** A colour a way (0 to 255 into `out` at `o`), told first how big a pixel is at the map's middle (`look`: in radii), `stretch` how much bigger it is there. */
export type SurfacePaint = { colour: (d: V3, out: Uint8ClampedArray, o: number, stretch?: number) => void; look: (radiiPerPixel: number) => void; swatches: { colour: C3; label: string }[] };

/**
 * The surface of a world's 3D planet: its baked texture (surfaceTexture.ts) where it is there; where its finer levels (`lod`) have more than it, those,
 * worked out at each pixel: finer than its texture's level as long as its texels are no bigger than a pixel, any of them once they are. `now`: at
 * that moment of its year (season.ts); else in its summer's leaves, white only where its ice never melts.
 */
export function surfaceOf(made: World, lod: Lod | null, baked: Baked | null = null, now: SeasonNow | null = null): SurfacePaint {
  const { map } = made;
  const p = paletteOf(made);
  const [m, k, w] = [new Float32Array(CHANNELS), new Float32Array(CHANNELS), new Float32Array(WET)];
  const fields = new Float32Array(FIELDS);
  const kept = new Float32Array(KEPT);
  const c: C3 = [0, 0, 0];
  let radii = 1 / 512;
  return {
    // (What it has: no grass nor woods where nothing grows, its bare grounds as far as it has them; no snow without water but a Mars's caps.)
    swatches: [
      ...(p.kit.noPlants > 0.5 ? [] : [{ colour: p.grass, label: 'its grass' }, { colour: p.leaf, label: 'its woods' }]),
      ...(Object.keys(BARE_NAMES) as (keyof typeof BARE_NAMES)[]).filter((c) => coverShares(map)[AT(c)]! > 0).map((c) => ({ colour: soilTone(p, c), label: `its ${BARE_NAMES[c]}` })),
      { colour: p.rock, label: 'its rock' },
      ...(p.kit.noWater > 0.5 && p.kit.caps < -900 ? [] : [{ colour: p.snow, label: p.kit.noWater > 0.5 ? 'its caps' : 'its snow' }]),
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
        if (shown > 0) {
          baked.sample(d, out, o, seen);
          if (now) {
            const spread = baked.yearAt(d, seen, kept);
            for (let i = 0; i < 3; i++) c[i] = out[o + i]! / 255;
            inSeason(c, kept, now.place(d), spread, now.year, p.snow);
            for (let i = 0; i < 3; i++) out[o + i] = Math.round(255 * c[i]!);
          }
        }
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
      paint(fields, 0, seen * p.radius, p, c, NONE, now ? kept : null);
      // (Its snow's line as wide as its ground rises and falls under a pixel: as its ice's in `paint`.)
      if (now) inSeason(c, kept, now.place(d), 0.004 * fields[F.relief]!, now.year, p.snow);
      for (let i = 0; i < 3; i++) out[o + i] = Math.round(mixN(255 * clamp01(c[i]!), out[o + i]!, shown));
    },
  };
}
