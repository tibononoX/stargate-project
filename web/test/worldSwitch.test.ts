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

/**
 * What a page holds of its world, each value made of it, its land's heights round where one comes down among them: all as it opens, before its planet is
 * made (nothing of the last world's); or all once it is (`made`: its map made here, as the tests make it).
 */
function seen(m: Modules, made: boolean) {
  if (made) m.globe.planet();
  const p = m.planet;
  return {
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
    heights: SPOTS.map(([x, z]) => m.land.heightAt(x!, z!)),
    sea: m.land.limits.sea,
    here: { ...m.land.here },
    craters: m.land.craters.world,
  };
}
const SPOTS = [
  [0, 0],
  [1500, -800],
  [-40_000, 25_000],
] as const;

afterEach(() => vi.unstubAllGlobals());

describe('another world placed in the page\'s stead, in place (planet.ts setWorld)', () => {
  it('is, every value made of it, as a page opened on it; and back', { timeout: 240_000 }, async () => {
    // (Planet II of seed 3000's system, come down on where the owner's flight did: 2026-12-15.)
    const there = { body: '1', land: [-3.939, -143.003] as const };
    const o = await modules('?seed=3000&body=1&land=-3.939,-143.003');
    const [opens, opened] = [seen(o, false), seen(o, true)];
    const gate = seen(await modules('?seed=3000'), false);
    expect(opened.radius).not.toBe(gate.radius);
    // (Its land's heights read, and its own: not one height everywhere; its craters' numbers set.)
    expect(opened.heights.every(Number.isFinite) && new Set(opened.heights).size).toBe(3);
    expect(opened.craters).not.toEqual(opens.craters);
    // (A page on the gate's world, its land made, then switched to planet II in place: as it opens, then once its planet is made.)
    const m = await modules('?seed=3000');
    seen(m, true);
    m.planet.setWorld(there);
    expect(seen(m, false)).toEqual(opens);
    expect(seen(m, true)).toEqual(opened);
    // (And back to the gate's world: as a page opened there.)
    m.planet.setWorld({ body: null, land: null });
    expect(seen(m, false)).toEqual(gate);
  });
});

describe('another world made ahead in the page, unseen, then placed in its stead (globe.ts makeAhead, takeAhead: docs/ONE_SYSTEM_PLAN.md phase 2)', () => {
  const there = { body: '1', land: [-3.939, -143.003] as const };

  it('touches nothing of the page\'s own world while it is made; placed, it is as a page opened on it', { timeout: 240_000 }, async () => {
    const o = await modules('?seed=3000&body=1&land=-3.939,-143.003');
    seen(o, false);
    const opened = seen(o, true);
    const m = await modules('?seed=3000');
    const before = seen(m, true);
    const ahead = m.globe.makeAhead(there);
    const p = await ahead.planet;
    expect(ahead.made()).toBe(p);
    expect(p.map.radiusKm * 1000).toBe(opened.radius);
    expect(ahead.progress().planetIn).not.toBeNull();
    // (The page's world, its land's heights, as they were: none of it touched.)
    expect(seen(m, true)).toEqual(before);
    expect(m.globe.planetMade()?.map.radiusKm).not.toBe(p.map.radiusKm);
    // (Placed: the page's planet that one, as a page opened there has it.)
    expect(m.globe.takeAhead(ahead)).toBe(p);
    expect(m.globe.planetMade()).toBe(p);
    expect(seen(m, true)).toEqual(opened);
  });

  it('has its finer levels made round where it is aimed, by its own worker', { timeout: 240_000 }, async () => {
    const m = await modules('?seed=3000');
    const ahead = m.globe.makeAhead(there);
    await ahead.planet;
    expect(ahead.progress().tiles).toBe(0);
    // (Aimed at where one comes down, a kilometre over its ground.)
    ahead.aim(m.planet.worldOf(there).land!, 1000);
    for (let i = 0; i < 400 && ahead.progress().tiles === 0; i++) await new Promise((r) => setTimeout(r, 10));
    expect(ahead.progress().tiles).toBeGreaterThan(0);
    ahead.stop();
  });

  it('cannot be placed before its planet is made', async () => {
    const m = await modules('?seed=3000');
    expect(() => m.globe.takeAhead({ ...m.globe.makeAhead(there), made: () => null })).toThrow(/not made/);
  }, 240_000);

  it('drops a planet still coming for a world left (another placed in its stead meanwhile)', { timeout: 240_000 }, async () => {
    const m = await modules('?seed=3000');
    // (The gate's world's planet asked for of its worker, and planet II placed in its stead before it comes.)
    const coming = m.globe.planetReady();
    m.planet.setWorld(there);
    let came = false;
    void coming.then(() => (came = true));
    await new Promise((r) => setTimeout(r, 50));
    expect(came).toBe(false);
    expect(m.globe.planetMade()).toBeNull();
    expect(m.globe.planet().map.radiusKm * 1000).toBe(m.globe.RADIUS);
  });
});

describe('what the page placed over another world in place has ready from ahead (docs/ONE_SYSTEM_PLAN.md phase 3)', () => {
  const there = { body: '1', land: [-3.939, -143.003] as const };

  it("works out ahead the very air the world will have once placed: its light scattered many times, made aside, is the one it asks for", { timeout: 240_000 }, async () => {
    const m = await modules('?seed=3000');
    const sky = await import('../src/tuner/camera/skyLight.ts');
    const ahead = m.world.airOf(there);
    // (Without workers, nothing made aside: worked out when asked for.)
    expect(m.world.airAhead(there)()).toBe(true);
    m.planet.setWorld(there);
    const placed = m.world.globeAt(1765000000000, 'clear').air;
    expect(sky.airKey(placed)).toBe(sky.airKey(ahead));
    // (And not the world it left's.)
    m.planet.setWorld({ body: null, land: null });
    expect(sky.airKey(m.world.globeAt(1765000000000, 'clear').air)).not.toBe(sky.airKey(ahead));
  });
});
