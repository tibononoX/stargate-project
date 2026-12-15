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

  it('has its land round its gate made first, by its own worker, its heights from there; then round where it is aimed', { timeout: 240_000 }, async () => {
    // (The gate's world made ahead from another's page, as the ship comes back to it: levelled on its first level alone, its gate stood 246 m under its
    // ground, 2026-12-15.)
    const m = await modules('?seed=3000&body=1&land=-3.939,-143.003');
    m.globe.planet();
    const ahead = m.globe.makeAhead({ body: null, land: null });
    // (Aimed at the other side of it from the start: its gate's land first all the same.)
    ahead.aim([0, 0, 1], 100_000_000);
    const p = await ahead.planet;
    expect(ahead.ready()).toBe(false);
    const [focus] = [p.lod as unknown as { focus: number[] }].map((l) => [...l.focus]);
    for (let i = 0; i < 2000 && !ahead.ready(); i++) await new Promise((r) => setTimeout(r, 10));
    expect(ahead.ready()).toBe(true);
    const held = m.globe.holdAhead(ahead);
    expect(Math.abs(m.planet.within(held, () => m.land.groundAt(0, 0)))).toBeLessThan(0.01);
    // (Held, where it is aimed.)
    expect([...(p.lod as unknown as { focus: number[] }).focus]).not.toEqual(focus);
    held.leave();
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

describe("a world held beside the page's own (planet.ts keepWorld, globe.ts holdAhead: docs/ONE_SYSTEM_PLAN.md phase 4)", () => {
  const there = { body: '1', land: [-3.939, -143.003] as const };
  const sun = (m: Modules) => m.world.heavensFor(1765000000000).sun.map((c) => Math.round(c * 1e9) / 1e9);

  it("is, asked of, as a page opened on it; the page's own as it was, before and after; and each placed again as it was left", { timeout: 240_000 }, async () => {
    const o = await modules('?seed=3000&body=1&land=-3.939,-143.003');
    o.world.faceTo(o.globe.planet().place.facing);
    const [opened, itsSun] = [seen(o, true), sun(o)];
    const m = await modules('?seed=3000');
    m.world.faceTo(m.globe.planet().place.facing);
    const [before, ownSun] = [seen(m, true), sun(m)];
    let told = 0;
    m.planet.onPlaced(() => void (m.planet.isApart() || told++));
    const ahead = m.globe.makeAhead(there);
    await ahead.planet;
    const held = m.globe.holdAhead(ahead, () => m.world.faceTo(m.globe.planet().place.facing));
    expect(told).toBe(0);
    expect([seen(m, true), sun(m)]).toEqual([before, ownSun]);
    for (let i = 0; i < 2; i++) {
      expect(m.planet.within(held, () => [seen(m, true), sun(m)])).toEqual([opened, itsSun]);
      expect([seen(m, true), sun(m)]).toEqual([before, ownSun]);
    }
    // (Its chart moved while it is asked of: kept so with it, the page's own where it was.)
    const at = m.planet.within(held, () => (m.globe.recentre({ x: 5000, z: 2000 }), { ...m.globe.origin }));
    expect(m.globe.origin.atGate).toBe(true);
    expect(m.planet.within(held, () => ({ ...m.globe.origin }))).toEqual(at);
    // (What fails in it leaves the page's world the page's.)
    expect(() => m.planet.within(held, () => { throw new Error('in it'); })).toThrow('in it');
    expect(seen(m, true)).toEqual(before);
    // (Its frame the page's now, the world left held in turn; then back.)
    const own = m.globe.holdOwn();
    m.planet.placeKept(held.kept);
    expect(m.globe.planetMade()).toBe(held.planet);
    expect({ ...m.globe.origin }).toEqual(at);
    m.globe.recentre('gate');
    expect([seen(m, true), sun(m)]).toEqual([opened, itsSun]);
    m.planet.placeKept(own.kept);
    expect([seen(m, true), sun(m)]).toEqual([before, ownSun]);
  });

  it('costs next to nothing to place', { timeout: 240_000 }, async () => {
    const m = await modules('?seed=3000');
    m.globe.planet();
    const ahead = m.globe.makeAhead(there);
    await ahead.planet;
    const held = m.globe.holdAhead(ahead);
    m.planet.within(held, () => 0);
    const from = performance.now();
    for (let i = 0; i < 1000; i++) m.planet.within(held, () => 0);
    expect((performance.now() - from) / 1000).toBeLessThan(0.1);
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
