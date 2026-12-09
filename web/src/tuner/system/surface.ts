// What the 3D planet's ground looks like, all of it (the 3D planet viewer's last step, "From space"; the owner's request, 2026-12-09: "I just want to
// visualize the actual texture of the planet that comes out of the biomes, don't bother with light etc"): each way's colour as the 3D world paints its
// ground (camera/globeGlsl.ts groundAt, by the same rule: a change to one is a change to the other), its biomes in their flat tones from its own map
// and climate, its plants, its rock and its snow its world's own (shared palette.ts landCover, its plants by its star's light, in their summer); its
// sea by its depth and frozen where it is cold, its lakes, rivers, salt and gravel. No light, no air, no clouds. Its finer sizes only where a pixel
// shows them (globeGlsl.ts `lost`). Pure.
import { globeLand, landCover, type Biome, type Rgb, type Variant } from '@stargate/shared';
import { aside, CHANNELS, mapAt, noise3, WET, type V3 } from '../camera/globeMap.ts';
import type { Lod } from '../camera/lod.ts';

type C3 = [number, number, number];
/** What the surface's colours need of a world: its environment and seed, its body and its star's age, its map (made.ts Made). */
type World = Pick<import('./made.ts').Made, 'env' | 'seed' | 'body' | 'system' | 'map' | 'tuning'>;

const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const mixN = (a: number, b: number, t: number) => a + (b - a) * t;
const mix3 = (a: C3, b: readonly number[], t: number): C3 => [a[0] + (b[0]! - a[0]) * t, a[1] + (b[1]! - a[1]) * t, a[2] + (b[2]! - a[2]) * t];
const times = (a: readonly number[], b: readonly number[]): C3 => [a[0]! * b[0]!, a[1]! * b[1]!, a[2]! * b[2]!];
const scaled = (a: readonly number[], k: number): C3 => [a[0]! * k, a[1]! * k, a[2]! * k];
const of = (c: Rgb, k = 1): C3 => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
/** How much of a size (m) is smaller than a pixel (m): its mean where it all is (globeGlsl.ts `lost`). */
const lost = (px: number, size: number) => smooth(0.22, 0.8, px / size);
/** A seasonal land's summer look, as the 3D world paints its own (world.ts `SUMMER`). */
const SUMMER: Partial<Record<Biome, Variant>> = { forest: 'mixed', taiga: 'spruce', tundra: 'summer', savanna: 'green' };

/** A colour a way (0 to 255 into \`out\` at \`o\`), told first how big a pixel is (\`look\`: in radii). */
export type SurfacePaint = { colour: (d: V3, out: Uint8ClampedArray, o: number) => void; look: (radiiPerPixel: number) => void; swatches: { colour: C3; label: string }[] };

/** The surface of a world's 3D planet: its map's finer levels where \`lod\` has them. */
export function surfaceOf(made: World, lod: Lod | null): SurfacePaint {
  const { map, env, seed } = made;
  const R = map.radiusKm * 1000;
  const cover = landCover({ ...env, variant: SUMMER[env.biome] ?? env.variant }, seed);
  // (Its world's own, as world.ts gives the 3D world's: its leaves a little brighter than its forest's tone.)
  const [G, L, ROCK, SNOW] = [of(cover.grass), of(cover.forest, 1.3), of(cover.rock), of(cover.snow)];
  const lapse = globeLand(env, seed, made.body, made.system.star.age, made.tuning.water).lapse / 1000;
  const [m, k, w] = [new Float32Array(CHANNELS), new Float32Array(CHANNELS), new Float32Array(WET)];
  let px = (2 * Math.PI * R) / 1024;
  /** A noise of a size (m) the way d, its mean where a pixel hides it (globeGlsl.ts \`same3\`, and \`noise\`/\`same\` on its flat ground: here round the globe). */
  const at = (d: V3, size: number, n: number, off = 0) => {
    const gone = lost(px, size);
    if (gone >= 1) return 0.5;
    const s = R / size;
    return mixN(noise3(d[0] * s + off, d[1] * s + off, d[2] * s + off, n), 0.5, gone);
  };
  return {
    swatches: [
      { colour: G, label: 'its grass' },
      { colour: L, label: 'its woods' },
      { colour: ROCK, label: 'its rock' },
      { colour: SNOW, label: 'its snow' },
    ],
    look: (radii) => {
      px = radii * R;
    },
    colour: (d, out, o) => {
      // (Its land and its water read a little aside, as the 3D world reads them, so that none of its cells' edges runs straight; its climate as it is.)
      const q = aside(d, map.radiusKm);
      if (lod) {
        lod.at(q, m);
        lod.at(q, w, true);
      } else {
        mapAt(map.cells, map.size, q, m);
        mapAt(map.wet, map.size, q, w);
      }
      mapAt(map.climate, map.size, d, k);
      const high = m[0]!;
      // Its sea and its lakes: where its ground lies under their surface.
      const lakes = smooth(1, 3, Math.abs(w[0]!));
      const under = high - w[0]!;
      const sea = mixN(1 - smooth(-1, 1, under / (4 + 0.05 * px)), 1 - smooth(-1, 1, under / (1 + 0.01 * px)), lakes);
      // Its warmth over the year and its rain, their borders never the map's cells.
      const warm = m[1]! + 3 * (at(d, 150_000, 70, 3.1) - 0.5);
      const rain = m[2]! * (1 + 0.9 * (at(d, 90_000, 71, 8.7) - 0.5));
      const summer = warm + k[0]!;
      const winter = warm - k[0]!;
      const wets = rain / Math.max(0.02, 0.02 * warm + k[1]!);
      const broad = at(d, 420, 90) * 0.6 + at(d, 150, 91, 9) * 0.4;
      const country = 0.6 * at(d, 26_000, 97) + 0.4 * at(d, 7300, 98);
      // Woods where it rains enough, none where it is too cold for trees.
      const wet = smooth(1, 2.6, wets + 0.4 * (country - 0.5)) * smooth(7, 10, summer);
      const woods = smooth(-1, 1, (broad - (0.98 - wet * 0.85 + 0.5 * (country - 0.5))) / (0.03 + 0.1 * lost(px, 420)));
      const tops = at(d, 60, 92, 2);
      const hot = smooth(13, 23, warm);
      const cold = smooth(2, -7, warm);
      const dry = smooth(0.62, 0.4, wets + 0.15 * (country - 0.5));
      const jungle = smooth(14, 20, winter) * smooth(-15, 15, (rain * k[2]! * 1000) / 12 - Math.min(60, 100 - 40 * rain));
      // Meadows; steppe as it dries, savanna's ochre where it is hot and dry for a season, tundra's browns in the cold.
      let grass = times(G, mix3([0.82, 0.95, 0.8], [1.14, 1.02, 0.76], smooth(1.8, 0.7, wets)));
      grass = mix3(grass, [0.6, 0.53, 0.3], hot * (1 - jungle) * smooth(3, 1.2, wets) * 0.75);
      grass = mix3(grass, [0.5, 0.47, 0.36], smooth(10, 6, summer));
      const sand = mix3([0.58, 0.54, 0.46], mix3([0.78, 0.64, 0.42], [0.68, 0.45, 0.28], smooth(0.35, 0.7, country)), smooth(2, 16, warm));
      // Woods: the taiga's dark blue-greens in the cold, the jungle's deep ones where it is hot and wet.
      const leaf = times(times(scaled(L, 0.94 + 0.14 * smooth(0.4, 0.6, tops)), mix3([1, 1, 1], [0.72, 0.86, 0.84], cold)), mix3([1, 1, 1], [0.7, 0.95, 0.62], hot * jungle));
      // (From high up the meadows are hardly paler than the woods.)
      grass = mix3(grass, scaled(leaf, 1.25), 0.45 * (1 - dry));
      let c = mix3(mix3(grass, leaf, woods * (1 - dry)), sand, dry);
      // Bare rock over the trees and where it is steep (its mountains: its map's own), snow over the snow line.
      const rough = 260 * (at(d, 900, 93) - 0.5) + 120 * (at(d, 230, 94, 5) - 0.5);
      const soft = 14 + 0.5 * px;
      const up = 1 - 0.3 * m[3]!;
      const steep = smooth(-0.02, 0.02, 0.74 - up + 0.00012 * (high - 300));
      const bare = Math.max(smooth(-1, 1, (4 - summer + 0.006 * rough) / (0.1 + 0.004 * soft)), steep);
      c = mix3(c, mix3(ROCK, scaled(sand, 0.8), 0.6 * dry), bare);
      const ice = smooth(-1, 1, (-1 - summer - 5 * Math.max(0, 0.78 - up) + 0.005 * rough) / (0.1 + 0.004 * soft));
      c = mix3(c, SNOW, ice);
      // Bare gravel; a salt lake's white shores and its flats.
      c = mix3(c, mix3([0.6, 0.57, 0.5], sand, 0.35 * dry), Math.min(1, Math.max(0, w[3]!)));
      const salt = Math.min(1, Math.max(0, w[2]!));
      c = mix3(c, [0.88, 0.86, 0.8], 0.85 * salt * smooth(0.35, 0.9, salt));
      // The sea and the lakes: paler over their shallows, a salt lake's paler and greener; frozen where it is cold all year. Its rivers.
      let water = mix3([0.025, 0.085, 0.17], [0.06, 0.24, 0.29], smooth(-600, 0, under));
      water = mix3(water, [0.2, 0.46, 0.48], 0.7 * salt);
      const river = Math.min(1, Math.max(0, w[1]!)) * (1 - sea);
      const floes = smooth(2, -1, summer + lapse * under + 3 * (country - 0.5));
      c = mix3(c, mix3([0.06, 0.16, 0.24], SNOW, floes), river);
      c = mix3(c, mix3(water, SNOW, floes), sea);
      for (let i = 0; i < 3; i++) out[o + i] = Math.round(255 * Math.min(1, Math.max(0, c[i]!)));
    },
  };
}
