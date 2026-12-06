// A beach's sea (lib/sea.ts, lib/glSea.ts): its waves, the soundscape's own, its colours, where it lies on every screen.
import { ATMOSPHERE_PRESETS, deriveEnvironment, seededRandom, variantOf, type Environment, type Rgb } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { seaIce, surfOf, surfWave, waveOf, waveStrike } from '../src/lib/ambience/ground.ts';
import { WAVE_BREAKS } from '../src/lib/ambience/liquids.ts';
import { passBox } from '../src/lib/glGround.ts';
import { FS_SEA, VS_SEA } from '../src/lib/glSea.ts';
import { buildMount } from '../src/lib/mount.ts';
import { buildScene } from '../src/lib/scene.ts';
import { EYE, LAMPS, SEA_REACH, WAVES, leanOf, paceOf, runUp, seaBox, seaLook, seaOf, seaRough, surge, swashNow, swashTime, underLight, waveHeight, wavesAt, whitecaps, type Sea, type SeaLamp } from '../src/lib/sea.ts';

const beach = (seed: number, patch: Partial<Environment> = {}): Environment => ({ ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome: 'beach', rock: undefined, variant: undefined, ...patch }) as Environment;
const seaAt = (seed: number, gravity = 1, patch: Partial<Environment> = {}): Sea => {
  const env = beach(seed, patch);
  return seaOf(env, seed, variantOf(env, seed), gravity)!;
};
const SEEDS = Array.from({ length: 40 }, (_, i) => 1 + i * 7);
const NOW = 1_796_500_000_000;
/** How high a wave is against the water's depth where it is. */
const ripe = (sea: Sea, [left, height]: readonly [number, number, ...unknown[]]) => height / (sea.slope * paceOf(sea) * left * left);

describe("the sea's waves", () => {
  it('are the ones heard, the same for every player: each breaks at the moment its sound does', () => {
    for (const seed of SEEDS) {
      const sea = seaAt(seed);
      const slot = Math.floor(NOW / (sea.period * 1000)) + 3;
      for (const height of [0.4, 1.5, 4]) {
        const heard = surfWave(seed, sea.salt, sea.period, slot);
        const waves = wavesAt(sea, heard.breaks, height);
        // (Breaking: its height 0.78 of the depth.)
        const breaking = waves.filter((w) => w[0] > 0 && Math.abs(ripe(sea, w) / 0.78 - 1) < 0.001);
        expect(breaking, `seed ${seed}, ${height} m`).toHaveLength(1);
        expect(breaking[0]![2]).toBeCloseTo(46 * heard.pan, 6);
        expect(wavesAt(sea, heard.breaks, height)).toEqual(waves);
      }
    }
  });

  it("leave the sound as it was: the same waves at the same moments as before the scene drew them", () => {
    for (let slot = 900; slot < 940; slot++) {
      const [planet, salt, period] = [4242, 64, 9.3];
      // (As lib/ambience/score.ts drew them.)
      const r = seededRandom(Math.imul(planet, 3371) ^ Math.imul(slot, 0x2c1b3c6d) ^ Math.imul(salt, 0x165667b1), 97);
      const size = 0.85 + 0.3 * r();
      const at = (slot + 0.3 * r()) * period * 1000;
      const strike = waveStrike(0.7 * size, false, r);
      const pan = -0.6 + 1.2 * r();
      const w = surfWave(planet, salt, period, slot);
      expect([w.size, w.at, w.pan]).toEqual([size, at, pan]);
      expect(waveOf(0.7 * w.size, false, w.take, w.pace)).toEqual(strike);
      // It breaks in its sound as far in as its pace puts it.
      expect(w.breaks - w.at).toBeCloseTo((1000 * WAVE_BREAKS) / w.pace, 6);
    }
  });

  it('come in one after the other, the farthest first, never more than are drawn, some always on their way', () => {
    for (const seed of SEEDS) {
      const sea = seaAt(seed);
      for (let k = 0; k < 12; k++) {
        const waves = wavesAt(sea, NOW + k * 3170, 1);
        expect(waves.length, `seed ${seed}`).toBeLessThanOrEqual(WAVES);
        expect(waves.filter((w) => w[0] > 0).length, `seed ${seed}`).toBeGreaterThanOrEqual(4);
        for (let i = 1; i < waves.length; i++) expect(waves[i]![0]).toBeLessThan(waves[i - 1]![0]);
        for (const w of waves) expect(w[0]).toBeGreaterThan(-swashTime(sea));
      }
    }
  });

  it('run in without a jump: a moment later each is that much nearer', () => {
    const sea = seaAt(8);
    const before = wavesAt(sea, NOW, 1.2);
    const after = wavesAt(sea, NOW + 100, 1.2);
    for (const w of after) {
      const same = before.find((b) => b[3] === w[3] && b[1] === w[1]);
      if (same) expect(same[0] - w[0]).toBeCloseTo(0.1, 6);
    }
    expect(after.filter((w) => before.some((b) => b[3] === w[3])).length).toBeGreaterThanOrEqual(after.length - 1);
  });

  it('are higher in a stronger wind and under a weaker gravity, never over 5 m; flat under the ice', () => {
    for (const seed of SEEDS) {
      const sea = seaAt(seed);
      const heights = [0, 3, 7, 12, 20, 31, 60].map((wind) => waveHeight(sea, wind));
      for (let i = 1; i < heights.length; i++) expect(heights[i]!, `seed ${seed}`).toBeGreaterThanOrEqual(heights[i - 1]!);
      // (A swell from afar rolls in even in a calm: knee to waist high; a storm's are over the gate's steps.)
      expect(heights[0]).toBeGreaterThan(0.25);
      expect(heights[0]).toBeLessThan(1.2);
      expect(heights[4]).toBeGreaterThan(2.5);
      expect(heights.at(-1)).toBeLessThanOrEqual(5);
      expect(waveHeight(seaAt(seed, 0.4), 7)).toBeGreaterThan(heights[2]!);
      expect(waveHeight(sea, 20, 1)).toBe(0);
    }
    expect(wavesAt(seaAt(5), NOW, 0)).toEqual([]);
    expect([seaIce(-5), seaIce(-20)]).toEqual([0, 1]);
  });

  it("run up the sand, higher ones farther, and drain back within the sea's reach", () => {
    const sea = seaAt(12);
    let most = 0;
    for (let t = 0; t < 120_000; t += 250) {
      const up = swashNow(sea, wavesAt(sea, NOW + t, 1));
      expect(up).toBeGreaterThanOrEqual(0);
      most = Math.max(most, up);
    }
    expect(most).toBeGreaterThan(10);
    expect(most).toBeLessThanOrEqual(runUp(1.4));
    expect(runUp(3)).toBeGreaterThan(runUp(0.5));
    // (A storm's, on the water it piles up; a few px to spare.)
    expect(runUp(6) + surge(5) + 3).toBeLessThan(SEA_REACH);
  });

  it('belong to the beaches alone', () => {
    const forest = { ...beach(3), biome: 'forest' } as Environment;
    expect(surfOf(forest, 3, variantOf(forest, 3))).toBeNull();
    expect(seaOf(forest, 3, variantOf(forest, 3), 1)).toBeNull();
    expect(surfOf(beach(3), 3, variantOf(beach(3), 3))).not.toBeNull();
  });
});

describe('its look', () => {
  const grey: Rgb = { r: 150, g: 150, b: 150 };
  const view = { horizon: 460, middle: 960, width: 1920, focal: 1000, k: 1, coast: [140, 150, 145], land: 40 };
  const look = (air: Partial<Parameters<typeof seaLook>[4]> = {}, lit: Partial<Parameters<typeof seaLook>[3]> = {}, lamps: SeaLamp[] = []) =>
    seaLook(seaAt(5), view, { sea: { r: 40, g: 120, b: 140 }, sand: { r: 210, g: 190, b: 140 } }, { light: grey, top: { r: 60, g: 110, b: 190 }, low: { r: 190, g: 210, b: 230 }, white: { r: 235, g: 238, b: 242 }, altitude: 40, ...lit }, { wind: 5, across: 0.5, temperature: 15, rain: 0, haze: 0.3, fog: grey, veil: 0, flash: 0, ...air }, lamps);

  it('is a mirror only in a dead calm, whitecaps from a fresh breeze up, the lights’ paths wider in the wind', () => {
    expect(seaRough(0.5)).toBe(0);
    expect(seaRough(2)).toBeGreaterThan(0.2);
    expect(seaRough(15)).toBeGreaterThan(0.95);
    expect(whitecaps(4)).toBeLessThan(0.0005);
    expect(whitecaps(10)).toBeGreaterThan(0.003);
    expect(whitecaps(20)).toBeGreaterThan(0.06);
    expect(whitecaps(80)).toBeLessThanOrEqual(0.3);
    expect(leanOf(12)).toBeGreaterThan(3 * leanOf(2));
  });

  it("is lit from overhead at dawn and dusk: blue under an orange sun, by day the land's own light, never black on a lit land", () => {
    const orange: Rgb = { r: 230, g: 120, b: 50 };
    const overhead: Rgb = { r: 90, g: 100, b: 130 };
    for (const altitude of [-4, 0, 3]) {
      const into = underLight(overhead, orange, altitude);
      expect(into.b, `${altitude}°`).toBeGreaterThan(into.r);
    }
    expect(underLight(overhead, orange, 40)).toEqual(orange);
    const lum = (c: Rgb) => 0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b;
    expect(lum(underLight({ r: 2, g: 2, b: 4 }, orange, 0))).toBeGreaterThanOrEqual(0.299 * lum(orange));
    // A yellow sky overhead leaves less blue to come back up than a blue one.
    const share = (c: Rgb) => c.b / lum(c);
    expect(share(underLight({ r: 170, g: 150, b: 70 }, orange, 2))).toBeLessThan(share(underLight(overhead, orange, 2)));
  });

  it('is paler over the shallows, its foam as white as snow in the same light', () => {
    const l = look();
    const sum = (c: readonly number[]) => c[0]! + c[1]! + c[2]!;
    expect(sum(l.shallow)).toBeGreaterThan(sum(l.deep));
    expect(sum(l.foam)).toBeGreaterThan(2.6);
    expect(sum(l.shade)).toBeLessThan(sum(l.foam));
    expect(sum(look({}, { white: { r: 20, g: 22, b: 30 }, low: { r: 10, g: 12, b: 20 }, altitude: -20 }).foam)).toBeLessThan(0.4);
  });

  it('freezes in a hard frost, its waves gone; the rain pocks it, a drizzle hardly', () => {
    expect(look({ temperature: -5 }).ice).toBe(0);
    const frozen = look({ temperature: -20, wind: 12 });
    expect([frozen.ice, frozen.height]).toEqual([1, 0]);
    expect(look({ rain: 0.1 }).pocked).toBe(0);
    expect(look({ rain: 30 }).pocked).toBeGreaterThan(look({ rain: 3 }).pocked);
  });

  it(`shows the ${LAMPS} brightest lights over it, none once it has set`, () => {
    const lamp = (strength: number, altitude = 10): SeaLamp => ({ x: 500, altitude, strength, color: grey, radius: 12 });
    expect(look({}, {}, [lamp(0.2), lamp(1), lamp(0.5), lamp(0.7), lamp(0.9, -4), lamp(0)]).lamps.map((l) => l.strength)).toEqual([1, 0.7, 0.5]);
  });

  it('is drawn in a box of its own, whole px: from just over the horizon to as far as its water comes', () => {
    const box = seaBox(view);
    for (const v of Object.values(box)) expect(v).toBe(Math.round(v));
    expect(box.y).toBeLessThan(view.horizon);
    expect(box.y + box.h).toBeGreaterThanOrEqual(view.horizon + 150 + SEA_REACH);
    expect(box.y + box.h).toBeLessThan(view.horizon + 150 + SEA_REACH + 2);
    expect(passBox({ kind: 'sea', ...look() }, 1920, 1080)).toEqual(box);
  });

  it("takes its waves four to a vector in its shaders, worked out once a column", () => {
    expect(WAVES % 4).toBe(0);
    expect(VS_SEA).toContain(`u_wave[${WAVES}]`);
    expect(FS_SEA).not.toContain('for (int i = 0; i < 8;');
  });
});

// The scene's box and its gate on a window, as the game lays them (GatePage.tsx, app.css: 6 % down, a phone's 5 %).
const screen = (w: number, h: number) => ({ w, h, width: Math.max(1920, w), height: Math.max(1080, h), k: w > 650 ? 1 : w / 638, gate: { cx: w / 2, top: Math.round(h * (w > 650 ? 0.06 : 0.05)), size: Math.min(650, w) } });
const points = (clip: string) => [...clip.matchAll(/(-?[\d.]+)px (-?[\d.]+)px/g)].map((m) => [Number(m[1]), Number(m[2])] as const);
const colors = { front: 'rgb(210, 190, 140)', mid: 'rgb(40, 120, 140)', sky: '#87ceeb' };

describe('where it lies', () => {
  const laid = (seed: number, s: ReturnType<typeof screen>, mount: Environment['mount']) => {
    const env = beach(seed, { mount });
    const scene = buildScene({ seed, environment: env, colors, width: s.width, height: s.height, viewportWidth: s.w, viewportHeight: s.h, temperature: 20 });
    const made = buildMount({ seed, environment: env, gate: s.gate, width: s.width, height: s.height, viewportWidth: s.w, viewportHeight: s.h });
    return { scene, sea: scene.sea!, made };
  };

  it('shows through the gate and on both sides of it on every window, its shore over the sand in front of the gate', () => {
    for (const [w, h] of [[1024, 1366], [1366, 768], [1920, 950], [1920, 1080], [2560, 1440], [3840, 2160]] as const) {
      const s = screen(w, h);
      for (const seed of SEEDS.slice(0, 14)) {
        for (const mount of ['ramp', 'buried'] as const) {
          const { sea, made } = laid(seed, s, mount);
          const name = `${w}x${h}, seed ${seed}, ${mount}`;
          expect(made.cut - sea.y, name).toBeGreaterThan(60);
          // Over the near sand at the view's sides, the still water's edge and what its waves wet (a tablet held upright: the sea nearly to it).
          const near = points(made.ground).filter(([, y]) => y < s.height - 1);
          for (const [side, coast] of [[near.filter(([x]) => x < 0.04 * w), sea.coast[0]!], [near.filter(([x]) => x > 0.96 * w && x <= w), sea.coast.at(-1)!]] as const) {
            const top = Math.min(...side.map(([, y]) => y));
            expect(top, name).toBeGreaterThan(w > 1100 ? sea.y + coast + 0.4 * SEA_REACH : sea.y + 0.9 * coast);
          }
        }
      }
    }
  });

  it('shows through the gate on a phone too, over its platform', () => {
    const s = screen(390, 844);
    for (const seed of SEEDS.slice(0, 14)) {
      const { sea, made } = laid(seed, s, 'ramp');
      expect(made.cut - sea.y, `seed ${seed}`).toBeGreaterThan(35);
    }
  });

  it('keeps what lies and stands on the sand out of its waves', () => {
    const s = screen(1920, 1080);
    for (const seed of SEEDS.slice(0, 14)) {
      const { scene, sea } = laid(seed, s, 'ramp');
      for (const shape of scene.details) {
        for (const part of shape.d.split('M').filter(Boolean)) {
          const n = part.match(/-?[\d.]+/g)!.map(Number);
          const x = n[0]!;
          const edge = sea.y + sea.coast[Math.min(sea.coast.length - 1, Math.max(0, Math.floor((x / 1920) * sea.coast.length)))]!;
          // (Where it starts is at or near its foot: a rock's some px up.)
          expect(n[1]!, `seed ${seed}`).toBeGreaterThan(edge + 0.5 * SEA_REACH);
        }
      }
    }
  });

  it('mirrors the land on its horizon, as high as it stands: an island, a headland, or none', () => {
    const s = screen(1920, 1080);
    const tall = SEEDS.map((seed) => {
      const { scene, sea } = laid(seed, s, 'ramp');
      const tops = scene.ranges.flatMap((r) => r.skyline.map(([, y]) => sea.y - y));
      expect(sea.land, `seed ${seed}`).toBe(Math.ceil(Math.max(0, ...tops)));
      expect(sea.land).toBeLessThan(120);
      return sea.land;
    });
    expect(tall.filter((h) => h > 12).length).toBeGreaterThan(0.6 * SEEDS.length);
    expect(tall).toContain(0);
  });

  it('is seen from a low eye: the still water’s edge some 20 m off', () => {
    const s = screen(1920, 1080);
    for (const seed of SEEDS) for (const px of laid(seed, s, 'ramp').sea.coast) {
      const metres = (1000 * EYE) / px;
      expect(metres).toBeGreaterThan(14);
      expect(metres).toBeLessThan(32);
    }
  });
});
