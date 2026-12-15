// The sky and the planet's turning smooth from beat to beat (the owner, 2026-12-15: "The planets rotation day/night cycle jumps like the moon used to on
// their orbit"): the sky's weather and colours are worked out again every so often (dayClock.ts skyEvery), everything in it, the planet's light with it, each
// beat (world.ts skyPlaced, placedAt); the shadows by how far they move (glTrial.ts).
import { readFileSync } from 'node:fs';
import { afterEach, describe, expect, it, vi } from 'vitest';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
/** world.ts as a page opened at `search` has it. */
async function worldAt(search: string) {
  vi.resetModules();
  vi.stubGlobal('location', { search, href: `http://localhost/tools/camera${search}`, hash: '', pathname: '/tools/camera' });
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => undefined, removeEventListener: () => undefined }));
  const world = await import('../src/tuner/camera/world.ts');
  const { ENV } = await import('../src/tuner/camera/planet.ts');
  return { world, dayMs: ENV.day.minutes * 60_000 };
}
afterEach(() => vi.unstubAllGlobals());

const T = 1.7658e12;
const BEAT = 1000 / 60;
const apart = (a: readonly number[], b: readonly number[]) =>
  Math.atan2(Math.hypot(a[1]! * b[2]! - a[2]! * b[1]!, a[2]! * b[0]! - a[0]! * b[2]!, a[0]! * b[1]! - a[1]! * b[0]!), a[0]! * b[0]! + a[1]! * b[1]! + a[2]! * b[2]!);

describe('between two skies worked out, every body where it is at the beat', () => {
  it.each(['?seed=3000', '?seed=10', '?seed=3000&body=1&land=-3.939,-143.003'])('%s: the sky and the planet from above as they would be worked out at that moment, the weather kept', { timeout: 60_000 }, async (search) => {
    const { world } = await worldAt(search);
    const [sky, globe] = [world.skyAt(T, 'clear'), world.globeAt(T, 'clear')];
    for (const later of [BEAT, 9 * BEAT, 4000]) {
      const [placed, fresh] = [world.skyPlaced(sky, T + later), world.skyAt(T + later, 'clear')];
      for (const k of ['sun', 'glare', 'moons', 'stars', 'sunRadius', 'eclipsed', 'giant', 'suns', 'planets'] as const) expect(placed[k], k).toEqual(fresh[k]);
      expect(placed.look).toBe(sky.look);
      expect(placed.picked).toBe(sky.picked);
      const [above, anew] = [world.placedAt(globe, T + later), world.globeAt(T + later, 'clear')];
      for (const k of ['sun', 'suns', 'moons', 'giant', 'moonLights', 'bodyLights', 'drift', 'aurora'] as const) expect(above[k], k).toEqual(anew[k]);
      expect(above.air).toBe(globe.air);
      expect(above.cover).toBe(globe.cover);
    }
  });

  it('turning as much each beat, as its day has it: the sun, the stars and the day\'s edge on it', { timeout: 60_000 }, async () => {
    const { world, dayMs } = await worldAt('?seed=3000');
    const [sky, globe] = [world.skyAt(T, 'clear'), world.globeAt(T, 'clear')];
    const beats = Array.from({ length: 40 }, (_, i) => T + i * BEAT);
    const full = (2 * Math.PI * BEAT) / dayMs;
    const ways = { sun: beats.map((t) => world.skyPlaced(sky, t).sun), light: beats.map((t) => world.placedAt(globe, t).sun), star: beats.map((t) => world.skyPlaced(sky, t).stars.slice(0, 3)) };
    for (const [name, of] of Object.entries(ways)) {
      const steps = of.slice(1).map((w, i) => apart(of[i]!, w));
      const mean = steps.reduce((a, b) => a + b, 0) / steps.length;
      expect(mean, name).toBeGreaterThan(full * 0.05);
      expect(mean, name).toBeLessThan(full * 1.1);
      for (const s of steps) expect(Math.abs(s - mean) / mean, name).toBeLessThan(0.01);
    }
  });

  it('so in the page: each beat, at the gate, elsewhere on it and from above', () => {
    const trial = source('CameraTrial.tsx');
    expect(trial).toContain('const globe = placedAt(skies.globe, beat);');
    expect(trial).toContain('let sky = afar && there ? skyPlaced(there.sky, beat, afar.up) : skyPlaced(home_, beat);');
    // (The beat's moment before the sky is worked out, for both.)
    expect(trial.indexOf('const beat = momentOf(clock, serverNow());')).toBeLessThan(trial.indexOf('time: beat, sky: skyAt(beat, weather), globe: globeAt(beat, weather) };'));
  });
});

describe('the shadows as the sun goes', () => {
  it('the land\'s made again as its mountains\' move by a texel: rarely with the sun high, often near the day\'s edge, never past 0.15 degrees', async () => {
    vi.stubGlobal('location', { search: '?seed=3000', href: 'http://localhost/tools/camera?seed=3000', hash: '', pathname: '/tools/camera' });
    vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => undefined, removeEventListener: () => undefined }));
    const { landShadeTurn } = await import('../src/tuner/camera/glTrial.ts');
    const TEXEL = 80_000 / 2048;
    const sine = (deg: number) => Math.sin((deg * Math.PI) / 180);
    expect(landShadeTurn(sine(60), TEXEL)).toBe(1 / 400);
    for (const deg of [3, 5, 10]) {
      // (How far the end of a 2,000 m mountain's shadow goes meanwhile: a texel, where 0.15 degrees was hundreds of metres.)
      const long = (a: number) => 2000 / Math.tan(a);
      const at = (deg * Math.PI) / 180;
      expect(long(at - landShadeTurn(sine(deg), TEXEL)) - long(at), String(deg)).toBeLessThan(1.1 * TEXEL);
    }
    expect(2000 / Math.tan((5 * Math.PI) / 180 - 1 / 400) - 2000 / Math.tan((5 * Math.PI) / 180)).toBeGreaterThan(600);
    // (From high up, no finer than a pixel of the view there.)
    expect(landShadeTurn(sine(5), 15_000)).toBe(1 / 400);
  });

  it('what stands near drawn into its shadows no oftener than before, its light held till it has turned a twelve-thousandth', () => {
    const gl = source('glTrial.ts');
    expect(gl).toContain('if (!this.shadeFrom || turnedFrom(this.shadeFrom, back) > SHADE_TURN) this.shadeFrom = [back[0]!, back[1]!, back[2]!];');
    expect(gl).toContain('if (!bare) this.shade(v, this.shadeFrom);');
    expect(gl).toContain('const SHADE_TURN = (2 * Math.PI) / 12_000;');
    expect(source('dayClock.ts')).toContain('dayMs / 12_000 / speed');
  });
});
