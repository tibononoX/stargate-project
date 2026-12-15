// The world as a value (docs/ONE_SYSTEM_PLAN.md phase 1; the owner, 2026-12-15: "Do 2 and 3"): another world of the system placed in the page's stead in
// place (planet.ts setWorld) is the same, every value made of it, as a page opened on it: its world's own values, its radius and its chart, its air and
// its eye, its trees' cells, its ground's bulges, its shaders' numbers, its gravity, its land's heights. And back.
import { afterEach, describe, expect, it, vi } from 'vitest';

type Modules = Awaited<ReturnType<typeof modules>>;

/** Play in 3D's modules as a page opened at `search` has them, each made anew. */
async function modules(search: string) {
  vi.resetModules();
  vi.stubGlobal('location', { search, href: `http://localhost/tools/camera${search}`, hash: '', pathname: '/tools/camera' });
  vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: () => undefined, removeEventListener: () => undefined }));
  const planet = await import('../src/tuner/camera/planet.ts');
  const globe = await import('../src/tuner/camera/globe.ts');
  const land = await import('../src/tuner/camera/land.ts');
  const world = await import('../src/tuner/camera/world.ts');
  const trees = await import('../src/tuner/camera/treePlaces.ts');
  const bulges = await import('../src/tuner/camera/bulges.ts');
  const block = await import('../src/tuner/camera/worldBlock.ts');
  return { planet, globe, land, world, trees, bulges, block };
}

/** What a page holds of its world, each value made of it; with its land (its map made here, as the tests make it), its heights round where one comes down. */
function seen(m: Modules, withLand: boolean) {
  const p = m.planet;
  const out = {
    asked: p.ASKED,
    world: { index: p.INDEX, moon: p.MOON, which: p.WHICH, gated: p.GATED, seed: p.SEED, body: p.BODY, orbit: p.ORBIT, moonOf: p.MOON_OF, home: p.HOME_INDEX, land: p.LAND },
    env: p.ENV,
    radius: m.globe.RADIUS,
    origin: { ...m.globe.origin },
    exposed: m.world.EXPOSED,
    cells: [m.trees.BLOCKS, m.trees.CELLS, m.trees.CELL_ANGLE],
    bulges: m.bulges.BULGES,
    block: m.block.worldNumbers(),
    gravity: m.globe.gravityHere(),
    // (Its land before its planet is made, as a page has it as it opens: nothing of the last world's.)
    first: [] as number[],
    heights: [] as number[],
    sea: m.land.limits.sea,
    here: { ...m.land.here },
    craters: m.land.craters.world,
  };
  const SPOTS = [
    [0, 0],
    [1500, -800],
    [-40_000, 25_000],
  ];
  out.first = SPOTS.map(([x, z]) => m.land.heightAt(x!, z!));
  if (withLand) {
    m.globe.planet();
    out.heights = SPOTS.map(([x, z]) => m.land.heightAt(x!, z!));
    out.env = m.planet.ENV;
  }
  return out;
}

afterEach(() => vi.unstubAllGlobals());

describe('another world placed in the page\'s stead, in place (planet.ts setWorld)', () => {
  it('is, every value made of it, as a page opened on it; and back', { timeout: 240_000 }, async () => {
    // (Planet II of seed 3000's system, come down on where the owner's flight did: 2026-12-15.)
    const there = { body: '1', land: [-3.939, -143.003] as const };
    const opened = seen(await modules('?seed=3000&body=1&land=-3.939,-143.003'), true);
    const gate = seen(await modules('?seed=3000'), false);
    expect(opened.radius).not.toBe(gate.radius);
    // (Its land's heights read, and its own: not one height everywhere.)
    expect(opened.heights.every(Number.isFinite) && new Set(opened.heights).size).toBe(3);
    // (A page on the gate's world, its land made, then switched to planet II in place.)
    const m = await modules('?seed=3000');
    seen(m, true);
    m.planet.setWorld(there);
    expect(seen(m, true)).toEqual(opened);
    // (And back to the gate's world: as a page opened there.)
    m.planet.setWorld({ body: null, land: null });
    const back = seen(m, false);
    expect(back).toEqual(gate);
  });
});
