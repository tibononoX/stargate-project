// Hot springs (the owner's request, 2026-12-05: the pools' three plain ellipses redone, on the graphics card): a pool of
// hot water on the near ground, seen nearly edge on, its rim irregular, its water deep blue in the middle and paler to
// its shallow edge, the sky caught in it; round it the bands of what grows in water as it cools outwards, where life
// can live (green, yellow, orange and brown mats, the colours of thermophile microbes); where none can, the minerals
// it leaves (sulphur yellow, iron red); its runoff in channels out across a pale crust of sinter. lib/glGround.ts draws
// it (its `spring` pass); this says its colours in the light of the hour. Pure.
import type { Rgb } from '@stargate/shared';

/** A spring on the near ground: its middle and its half axes (px: a circle on the ground, foreshortened), its seed. */
export type SpringSite = { x: number; y: number; rx: number; ry: number; seed: number };

/** Its colours from the middle out (0 to 1, lit): deep water, shallow water, three bands, the runoff, the sinter. */
export type SpringLook = SpringSite & {
  deep: [number, number, number];
  shallow: [number, number, number];
  bands: [number, number, number][];
  runoff: [number, number, number];
  sinter: [number, number, number];
  /** The sky caught in its water. */
  sky: [number, number, number];
};

const hex = (h: string): Rgb => {
  const n = parseInt(h.slice(1), 16);
  return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
};

/** Living mats (thermophile microbes: blue-green nearest the heat, then yellow, orange, brown as the water cools). */
const LIVING = { deep: '#1d5a86', shallow: '#3c9e9c', bands: ['#86a845', '#ddb23c', '#c8652b'], runoff: '#8b4a2b', sinter: '#d8d1c2' };
/** A dead world's: acid water, sulphur and iron on white salt and sinter. */
const MINERAL = { deep: '#2a6670', shallow: '#68ad96', bands: ['#d9d24c', '#c9a43a', '#b5532a'], runoff: '#7a3a22', sinter: '#e4ded0' };

/** A spring's colours: `life` whether something can live in it; `light` the land's light now; `sky` what its water shows. */
export function springLook(site: SpringSite, life: boolean, light: Rgb, sky: Rgb): SpringLook {
  const set = life ? LIVING : MINERAL;
  const lit = (h: string): [number, number, number] => {
    const c = hex(h);
    return [(c.r * light.r) / 255 / 255, (c.g * light.g) / 255 / 255, (c.b * light.b) / 255 / 255];
  };
  return {
    ...site,
    deep: lit(set.deep),
    shallow: lit(set.shallow),
    bands: set.bands.map(lit),
    runoff: lit(set.runoff),
    sinter: lit(set.sinter),
    sky: [sky.r / 255, sky.g / 255, sky.b / 255],
  };
}

/** The box a spring covers (px): its rim's lobes, its crust and its channels round it. */
export function springBox(s: SpringSite): { x: number; y: number; w: number; h: number } {
  return { x: s.x - 2.6 * s.rx, y: s.y - 2.6 * s.ry, w: 5.2 * s.rx, h: 5.2 * s.ry };
}
