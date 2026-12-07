// The star system map made ready in the background (lib/mapRenderers.ts), and the planet's scene asleep behind it
// (lib/glCompositor.ts `sleep`), on renderers and a context that only count.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const fake = vi.hoisted(() => ({ made: [] as { canvas: object; usable: boolean; gone: boolean; warm: number }[], asked: [] as string[], compiling: false, ready: true }));

vi.mock('../src/lib/glMap.ts', () => ({
  MAP_PROGRAMS: [['v', 'space'], ['v', 'star'], ['v', 'world']],
  MapRenderer: {
    context: () => ({ isContextLost: () => false }),
    create: (canvas: object) => {
      const r = { canvas, usable: true, gone: false, warm: 0, dispose: () => (r.gone = true), warmGalaxy: () => void r.warm++ };
      fake.made.push(r);
      return r;
    },
  },
}));
vi.mock('../src/lib/glProgram.ts', async (original) => ({
  ...(await original<object>()),
  compiling: () => fake.compiling,
  requestProgram: (_: unknown, __: string, fs: string) => {
    fake.asked.push(fs);
    return { get: () => fake.ready, failed: false };
  },
}));

type Renderers = typeof import('../src/lib/mapRenderers.ts');
let maps: Renderers;
beforeEach(async () => {
  vi.useFakeTimers();
  vi.stubGlobal('document', { createElement: () => ({ width: 300, height: 150, remove: () => {} }) });
  Object.assign(fake, { made: [], asked: [], compiling: false, ready: true });
  vi.resetModules();
  maps = await import('../src/lib/mapRenderers.ts');
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

describe('the star system map, ready before it is opened', () => {
  it('has the galaxy map’s programs after its own where there is one, then draws it once unseen', () => {
    maps.prepareMap();
    vi.advanceTimersByTime(20_000);
    expect(fake.asked).toHaveLength(3);
    expect(fake.made[0]!.warm).toBe(0);
    const r = maps.takeMapRenderer()!;
    fake.made[0]!.usable = false;
    maps.giveMapRenderer(r);
    fake.asked = [];
    maps.prepareMap(true);
    vi.advanceTimersByTime(20_000);
    expect(fake.asked.slice(0, 3)).toEqual(['space', 'star', 'world']);
    expect(fake.asked).toHaveLength(7);
    expect(fake.made[1]!.warm).toBe(1);
  });

  it('is made after the scene’s own programs, its own one at a time', () => {
    fake.compiling = true;
    fake.ready = false;
    maps.prepareMap();
    vi.advanceTimersByTime(10_000);
    expect(fake.asked).toEqual([]);
    fake.compiling = false;
    vi.advanceTimersByTime(2000);
    expect(fake.asked).toEqual(['space']);
    fake.ready = true;
    vi.advanceTimersByTime(3000);
    expect(fake.asked).toEqual(['space', 'star', 'world']);
    expect(fake.made).toHaveLength(1);
    expect(maps.takeMapRenderer()).toBe(fake.made[0]);
    expect(fake.made).toHaveLength(1);
  });

  it('is kept when the map closes, for the next one; never one whose context was lost', () => {
    const first = maps.takeMapRenderer()!;
    maps.giveMapRenderer(first);
    expect(maps.takeMapRenderer()).toBe(first);
    maps.giveMapRenderer(first);
    (first as unknown as { usable: boolean }).usable = false;
    expect(maps.takeMapRenderer()).not.toBe(first);
    expect(fake.made[0]!.gone).toBe(true);
  });

  it('is made again when the world panel’s still picture took it, and not while a map is open', () => {
    maps.prepareMap();
    vi.advanceTimersByTime(6000);
    expect(maps.stillRenderer()).toBe(fake.made[0]);
    expect(maps.stillRenderer()).toBe(fake.made[0]);
    vi.advanceTimersByTime(6000);
    expect(fake.made).toHaveLength(2);
    const map = maps.takeMapRenderer()!;
    expect(map).toBe(fake.made[1]);
    maps.prepareMap();
    vi.advanceTimersByTime(10_000);
    expect(fake.made).toHaveLength(2);
  });

  it('taken half ready, goes on as the map’s own', () => {
    fake.ready = false;
    maps.prepareMap();
    vi.advanceTimersByTime(3200);
    expect(fake.asked).toEqual(['space']);
    const map = maps.takeMapRenderer()!;
    vi.advanceTimersByTime(10_000);
    expect(fake.made).toEqual([map]);
    maps.giveMapRenderer(map);
    expect(maps.takeMapRenderer()).toBe(map);
  });
});

describe('the planet’s scene behind the map', () => {
  it('draws nothing, once it has drawn a while; back, draws at once', async () => {
    const { Compositor } = await import('../src/lib/glCompositor.ts');
    vi.stubGlobal('requestAnimationFrame', () => 0);
    // A context that answers anything.
    const gl = new Proxy({}, { get: (_, name) => (typeof name === 'string' && /^[A-Z_0-9]+$/.test(name) ? 1 : name === 'isContextLost' ? () => false : () => ({})) });
    const box = { left: 0, top: 0, width: 800, height: 600 };
    const c = Compositor.create({ getContext: () => gl, addEventListener: () => {}, removeEventListener: () => {}, style: {}, getBoundingClientRect: () => box } as unknown as HTMLCanvasElement)!;
    const draw = vi.fn();
    c.add({ closest: () => null, style: {}, getBoundingClientRect: () => box } as unknown as HTMLElement).setDraw(draw);
    c.sleep(true);
    for (let i = 0; i < 1000; i++) c.frame(i * 16);
    const warm = draw.mock.calls.length;
    expect(warm).toBeGreaterThan(0);
    expect(warm).toBeLessThan(300);
    c.sleep(false);
    expect(draw).toHaveBeenCalledTimes(warm + 1);
    c.frame(20_000);
    c.sleep(true);
    c.frame(20_016);
    expect(draw).toHaveBeenCalledTimes(warm + 2);
  });
});
