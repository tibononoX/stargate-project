// A world's biomes as Play in 3D paints its land near one, counted (src/tuner/camera/coverMap.ts; docs/biomes-plan/05, phase 0): which cover each cell
// of its map is, each cover's share beside the Earth's, the nearest place of each, and what kind of world it is; on a dozen seeds' small maps.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { cellAreas, cellWay, COVERS, coversOf, coverShares, EARTH_SHARES, FLAT, kindOf, nearestCover } from '../src/tuner/camera/coverMap.ts';
import { globeSteps, neighboursOf } from '../src/tuner/camera/globeMap.ts';
import { kitOf } from '../src/tuner/camera/kit.ts';
import { planetBody } from '@stargate/shared';

const SEEDS = [3000, 161, 107, 17, 8, 126, 13, 41, 2, 5, 14, 21];
const mapOf = (seed: number) => {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  return { env, body: system.planet, map: globeSteps(env, seed, system.planet, system.star.age, 32).map };
};

describe("a world's biomes, counted", () => {
  it('weighs each cell by how much of the sphere it is', () => {
    const areas = cellAreas(32);
    expect(areas.reduce((s, v) => s + v, 0)).toBeCloseTo(1, 6);
    // (A face's corner smaller than its middle.)
    expect(areas[0]).toBeLessThan(0.6 * areas[16 * 32 + 16]!);
  });

  it('gives each world its kind, by its air, its water and its life', () => {
    const kinds = Object.fromEntries(SEEDS.map((seed) => [seed, ((w) => kindOf(w.env, w.body))({ env: seededPlanet(seed), body: starSystem(seededPlanet(seed), seed).planet })]));
    // (21, a breathable desert world, has plants by the owner's B1: kit.ts.)
    expect(kinds).toMatchObject({ 3000: 'living', 161: 'mars', 107: 'titan', 17: 'microbes', 8: 'alien', 126: 'airless', 13: 'dry', 41: 'dry', 21: 'living' });
    expect(kindOf(seededPlanet(33), starSystem(seededPlanet(33), 33).planet)).toBe('lifeless');
  });

  it("shares out each world's land among its covers, finds the nearest place of each, and none of what it hasn't", { timeout: 60_000 }, () => {
    for (const seed of SEEDS) {
      const { map } = mapOf(seed);
      const shares = coverShares(map);
      const covers = coversOf(map);
      expect(shares.reduce((s, v) => s + v, 0), String(seed)).toBeCloseTo(covers.some((c) => c >= 0) ? 1 : 0, 9);
      const next = neighboursOf(map.size);
      const whole = (c: number, k: number) => Array.from(next.subarray(c * 8, c * 8 + 8)).every((b) => b < 0 || covers[b] === k);
      for (let k = 0; k < COVERS.length; k++) {
        const at = covers.indexOf(k);
        // (From anywhere, one of its own: inside it, on a plain, where it has cells with no other round them on one; from such a cell, that one.)
        if (at >= 0) {
          const found = nearestCover(map, k, [0, 1, 0]);
          expect(covers[found], `${seed} ${COVERS[k]}`).toBe(k);
          const inside = covers.findIndex((v, c) => v === k && whole(c, k));
          const plain = covers.findIndex((v, c) => v === k && whole(c, k) && map.cells[c * 4 + 3]! < FLAT);
          if (inside >= 0) expect(whole(found, k), `${seed} ${COVERS[k]}`).toBe(true);
          if (plain >= 0) {
            expect(map.cells[found * 4 + 3], `${seed} ${COVERS[k]}`).toBeLessThan(FLAT);
            expect(nearestCover(map, k, cellWay(map.size, plain))).toBe(plain);
          }
        } else {
          expect(shares[k]).toBe(0);
          expect(nearestCover(map, k, [0, 1, 0])).toBe(-1);
        }
      }
    }
  });

  it("sets the Earth's land beside them, its meadows and steppes together", () => {
    const known = COVERS.filter((c) => c !== 'steppe').map((c) => EARTH_SHARES[c] ?? 0);
    expect(known.reduce((s, v) => s + v, 0)).toBeGreaterThan(0.85);
    expect(known.reduce((s, v) => s + v, 0)).toBeLessThanOrEqual(1);
    expect(EARTH_SHARES.meadows).toBe(EARTH_SHARES.steppe);
  });
});

describe('what a world can have (its kit: docs/biomes-plan/02)', () => {
  const kit = (seed: number, life?: 'none' | 'microbial' | 'complex') => {
    const env = seededPlanet(seed);
    return kitOf(env, planetBody(env, seed), life);
  };
  it('has plants wherever its air has the oxygen and its water is liquid, but on a crystal world (the owner\'s B1)', () => {
    expect(kit(3000)).toEqual({ water: true, plants: true, alien: false });
    // (A breathable desert world, its 2D biome lifeless: plants.)
    expect(kit(21)).toMatchObject({ water: true, plants: true });
    expect(kit(17)).toMatchObject({ water: true, plants: false });
    // (No oxygen: none; no liquid water, a Mars, a world of lava: none, and no water.)
    expect(kit(33)).toMatchObject({ water: true, plants: false });
    expect(kit(161)).toMatchObject({ water: false, plants: false });
    expect(kit(41)).toMatchObject({ water: false, plants: false });
    // (Its life set by hand wins, but no plant without water.)
    expect(kit(3000, 'none').plants).toBe(false);
    expect(kit(161, 'complex').plants).toBe(false);
    expect(kit(8).alien).toBe(true);
  });

  it('leaves water without plants on some one world in ten, as the plan counted', () => {
    let [bare, changed] = [0, 0];
    for (let seed = 1; seed <= 2000; seed++) {
      const env = seededPlanet(seed);
      const body = planetBody(env, seed);
      const k = kitOf(env, body);
      if (k.water && !k.plants) bare++;
      if (k.plants !== (body.life === 'complex')) changed++;
    }
    expect(bare / 2000).toBeGreaterThan(0.08);
    expect(bare / 2000).toBeLessThan(0.14);
    expect(changed / 2000).toBeGreaterThan(0.1);
  });
});


describe("the biomes' table (biomeKit.ts: a row a biome)", () => {
  it('gives every row every field, and the covers, their steps, the gate and the viewer read it from there', async () => {
    const { BIOME_ROWS } = await import('../src/tuner/camera/biomeKit.ts');
    const { COVERS: covers, GRASSY, WOODED, coverGround } = await import('../src/tuner/camera/cover.ts');
    const { gameBiome } = await import('../src/tuner/camera/place.ts');
    const { BIOME_COLOURS } = await import('../src/tuner/system/made.ts');
    for (const r of BIOME_ROWS) {
      for (const k of ['name', 'after', 'wooded', 'grassy', 'damp', 'tall', 'colour', 'game', 'rough', 'rocky', 'soil', 'shrubs', 'lichen'] as const) expect(r[k], `${r.name} ${k}`).toBeDefined();
      expect(r.colour).toHaveLength(3);
    }
    expect(covers).toEqual(BIOME_ROWS.map((r) => r.name));
    // (As they were before it, 2026-12-13: nothing drawn or heard moved; then the kits' bare grounds, none wooded nor grassy; then no grass on the taiga's
    // floor, its berry shrubs and lichen in its place: the plan's phase 2.)
    const bare = { badlands: 0, 'high ground': 0, 'lava plain': 0, 'frost-broken stone': 0, 'dried sea bed': 0, 'sand sea': 0 };
    // (A beach: palms on one in ten of its places, where it is warm; no grass, but dune grass.)
    const cold = { 'polar desert': 0, 'cold desert': 0, 'tussock moor': 0 };
    expect(WOODED).toEqual({ ice: 0, 'bare rock': 0, tundra: 0, taiga: 1, woods: 1, meadows: 0, steppe: 0, savanna: 0.25, jungle: 1, desert: 0, ...bare, beach: 0.1, ...cold, 'evergreen forest': 1, mediterranean: 0.35, 'heath and moor': 0.02, 'temperate rainforest': 1, marsh: 0.5, 'swamp forest': 0.7, bog: 0.12, mangrove: 1, 'salt marsh': 0, 'green ribbon': 0.6, 'fresh lava': 0, 'old lava': 0.4 });
    // (The evergreen forest's dry side grassy under its gums: phase 7.)
    expect(GRASSY).toEqual({ ice: 0, 'bare rock': 0, tundra: 1, taiga: 0, woods: 1, meadows: 1, steppe: 1, savanna: 1, jungle: 0, desert: 0, ...bare, beach: 0, ...cold, 'evergreen forest': 0.5, mediterranean: 1, 'heath and moor': 0.5, 'temperate rainforest': 0.3, marsh: 1, 'swamp forest': 0, bog: 0.5, mangrove: 0, 'salt marsh': 1, 'green ribbon': 1, 'fresh lava': 0, 'old lava': 0.35 });
    expect(coverGround('woods', 0.26)).toEqual({ biome: 'forest', variant: 'autumn' });
    expect(coverGround('steppe', 0)).toEqual({ biome: 'plains' });
    expect(['ice', 'sea ice', 'bare rock', 'woods', 'meadows', 'steppe', 'desert', 'sea'].map((q) => gameBiome(q as never, false))).toEqual(['ice', 'ice', 'rocky', 'forest', 'plains', 'plains', 'desert', 'beach']);
    expect([gameBiome('meadows', true), gameBiome('woods', false, true), gameBiome('meadows', false, true)]).toEqual(['saltflat', 'mediterranean', 'mediterranean']);
    expect(BIOME_COLOURS.taiga).toEqual([38, 74, 64]);
    expect(BIOME_COLOURS.sea).toEqual([14, 44, 70]);
  });
});

describe("the kits' bare grounds (phase 1: kit.ts, cover.ts coverWeights and bareTone)", () => {
  it('give each world what it can have: plants, water, caps, its old high ground, its rust', async () => {
    const { kitNumbers, kitOf, FROST } = await import('../src/tuner/camera/kit.ts');
    const { seededPlanet, planetBody } = await import('@stargate/shared');
    const numbers = (seed: number) => {
      const env = seededPlanet(seed);
      const body = planetBody(env, seed);
      // (A small map of its own: four numbers a cell, its heights and its summers, enough for the kit's numbers.)
      const cells = new Float32Array(4 * 100).map((_, i) => (i % 4 === 0 ? (i / 4) * 10 : i % 4 === 1 ? -60 + i / 8 : 0));
      return kitNumbers(kitOf(env, body), cells, new Float32Array(4 * 100), env, seed);
    };
    expect(numbers(3000)).toMatchObject({ noWater: 0, noPlants: 0, rust: 1 });
    expect(numbers(33)).toMatchObject({ noWater: 0, noPlants: 1 });
    // (A Mars: no water, its caps under its frost, rusted red; an airless world: no caps, its seas its lowest 12 to 32 %; a dry world: no caps.)
    const mars = numbers(161);
    expect(mars).toMatchObject({ noWater: 1, noPlants: 1, rust: 1 });
    expect(mars.caps).toBeLessThanOrEqual(FROST);
    const airless = numbers(126);
    expect(airless.caps).toBe(-999);
    expect(airless.rust).toBe(0);
    expect(airless.high).toBeGreaterThanOrEqual(110);
    expect(airless.high).toBeLessThanOrEqual(330);
    expect(numbers(13)).toMatchObject({ noWater: 1, caps: -999, high: 330 });
    expect(numbers(107).caps).toBe(-999);
  });

  it('put badlands in the plants’ place where none grow, frost-broken stone in the cold, and without water its caps and its ground by its past alone', async () => {
    const { coverWeights, COVERS: covers, PLANT_COVERS } = await import('../src/tuner/camera/cover.ts');
    const { EARTHLIKE } = await import('../src/tuner/camera/kit.ts');
    const climate = { summer: 18, warm: 12, winter: 5, wets: 1.6, growing: 14, dry: 0, belts: 0, term: 0.14 } as never;
    const at = (name: string) => covers.indexOf(name as never);
    const earth = coverWeights(climate, 0, 0.1, new Float32Array(covers.length));
    const bare = coverWeights(climate, 0, 0.1, new Float32Array(covers.length), { ...EARTHLIKE, noPlants: 1 });
    expect(PLANT_COVERS.reduce((s, p) => s + earth[at(p)]!, 0)).toBeGreaterThan(0.5);
    for (const p of PLANT_COVERS) expect(bare[at(p)]).toBe(0);
    expect(bare[at('badlands')]).toBeCloseTo(PLANT_COVERS.reduce((s, p) => s + earth[at(p)]!, 0), 6);
    // (Where tundra or taiga would grow, frost-broken stone.)
    const chill = { summer: 6, warm: -4, winter: -14, wets: 1.4, growing: 4, dry: 0, belts: 0, term: 0.14 } as never;
    const tundra = coverWeights(chill, 0, 0.1, new Float32Array(covers.length));
    const stone = coverWeights(chill, 0, 0.1, new Float32Array(covers.length), { ...EARTHLIKE, noPlants: 1 });
    expect(tundra[at('tundra')]! + tundra[at('taiga')]!).toBeGreaterThan(0.5);
    expect(stone[at('frost-broken stone')]).toBeCloseTo(tundra[at('tundra')]! + tundra[at('taiga')]!, 6);
    for (const k of ['ice', 'bare rock', 'desert']) expect(bare[at(k)]).toBeCloseTo(earth[at(k)]!, 6);
    const dry = { ...EARTHLIKE, noWater: 1, noPlants: 1, caps: -60, high: 500 };
    const low = coverWeights(climate, 0, 0.1, new Float32Array(covers.length), dry, 0);
    const up = coverWeights(climate, 0, 0.1, new Float32Array(covers.length), dry, 1000);
    const cold = coverWeights({ ...(climate as object), summer: -80 } as never, 0, 0.1, new Float32Array(covers.length), dry, 1000);
    for (const w of [low, up, cold]) {
      expect(w.reduce((s, v) => s + v, 0)).toBeCloseTo(1, 6);
      covers.forEach((k, i) => !['ice', 'high ground', 'lava plain'].includes(k) && expect(w[i], k).toBe(0));
    }
    expect([low[at('lava plain')], up[at('high ground')], cold[at('ice')]]).toEqual([1, 1, 1]);
    // (Its old seas' floors under their height, where it has air.)
    const seabed = coverWeights(climate, 0, 0.1, new Float32Array(covers.length), { ...dry, oldSea: 200 }, 0);
    expect(seabed[at('dried sea bed')]).toBe(1);
  });

  it('colour them by their rock and their rust: no red without oxygen, a Mars red, an airless world grey, its high ground paler than its plains', async () => {
    const { bareTone } = await import('../src/tuner/camera/cover.ts');
    const { seededPlanet } = await import('@stargate/shared');
    const tone = (seed: number, paint: 'clay' | 'stone' | 'seabed' | 'dust' | 'basalt') => bareTone(seededPlanet(seed), seed, paint);
    const light = (c: readonly number[]) => c[0]! + c[1]! + c[2]!;
    const [mars, airless, rock] = [tone(161, 'dust'), tone(126, 'dust'), tone(13, 'dust')];
    expect(mars[0] - mars[2]).toBeGreaterThan(0.25);
    expect(Math.abs(airless[0] - airless[2])).toBeLessThan(0.04);
    // (World 107, a Titan without oxygen; world 33 has a little, and rusts.)
    const titan = tone(107, 'basalt');
    expect(titan[0]).toBeGreaterThan(titan[2]);
    for (const seed of [161, 126, 13, 107]) expect(light(tone(seed, 'dust')), `${seed}`).toBeGreaterThan(light(tone(seed, 'basalt')) * 1.5);
    expect(rock[0]).toBeGreaterThan(rock[2]);
    const noOxygen = { ...seededPlanet(33), atmosphere: { ...seededPlanet(33).atmosphere, gases: { ...seededPlanet(33).atmosphere.gases, o2: 0 } } };
    const grey = bareTone(noOxygen as never, 33, 'clay');
    expect(grey[0] - grey[1]).toBeLessThan(0.02);
    // (Green-grey where water and air wear it; on an airless world, none of it: the owner, 2026-12-15. Its green never over the mean of its red and its blue
    // by more than its own rock's is.)
    const green = (c: readonly number[]) => c[1]! - (c[0]! + c[2]!) / 2;
    expect(green(grey)).toBeGreaterThan(0.01);
    const { worldOfPlanet } = await import('../src/tuner/camera/otherWorld.ts');
    const { unrusted } = await import('../src/tuner/camera/cover.ts');
    for (const [seed, index] of [[3000, 0], [3000, 1], [3003, 2], [3006, 4], [12, 2]] as const) {
      const w = worldOfPlanet(seed, index)!;
      expect(w.env.atmosphere.pressure).toBe(0);
      for (const paint of ['dust', 'basalt', 'stone', 'seabed'] as const) expect(green(bareTone(w.env, w.seed, paint)), `${seed} ${index} ${paint}`).toBeLessThan(0.005);
    }
    expect(unrusted([0.5, 0.5, 0.5], 0, true)).toEqual([0.5, 0.5, 0.5]);
  });
});

describe('what is heard where nothing grows (phase 1: no rustling leaves where there are none)', () => {
  it('gives every cover a world without plants can have a sound of no leaves, no grass and no singers', async () => {
    const { seededPlanet, planetBody } = await import('@stargate/shared');
    const { soundWorld } = await import('../src/lib/ambience/world.ts');
    const { kitOf } = await import('../src/tuner/camera/kit.ts');
    const { BIOME_ROWS } = await import('../src/tuner/camera/biomeKit.ts');
    const { PLANT_COVERS } = await import('../src/tuner/camera/cover.ts');
    // (World 33 has water and grows nothing; 161 is a Mars, 13 dry rock, 17 a crystal world, 126 airless.)
    for (const seed of [33, 161, 13, 17, 126]) {
      const env = seededPlanet(seed);
      expect(kitOf(env, planetBody(env, seed)).plants, `${seed}`).toBe(false);
      for (const row of BIOME_ROWS.filter((r) => !PLANT_COVERS.includes(r.name))) {
        const { cover, life } = soundWorld({ ...env, biome: row.after.biome }, seed, false);
        expect([cover.leaves, cover.needles, cover.grass, cover.plants.length, life.singers.length, life.choruses.length], `${seed} ${row.name}`).toEqual([0, 0, 0, 0, 0, 0]);
      }
    }
  });
});

describe('the planet from afar (phase 1: painted by its covers, as near one)', () => {
  it('names in the viewer’s legend what a world has: no grass nor woods where nothing grows, a dry world’s grounds, a Mars’s caps', async () => {
    const { madeOf, legendOf } = await import('../src/tuner/system/made.ts');
    const labels = (seed: number) => (legendOf(madeOf(seed, 16), 'space')?.swatches ?? []).map((s) => s.label);
    expect(labels(3000)).toEqual(['its grass', 'its woods', 'its rock', 'its snow']);
    expect(labels(33)).toEqual(['its badlands', 'its rock', 'its snow']);
    expect(labels(161)).toEqual(['its old seas’ floors', 'its old high ground', 'its old lava plains', 'its rock', 'its caps']);
    expect(labels(126)).toEqual(['its old high ground', 'its old lava plains', 'its rock']);
  });

  it('reads the covers’ chain and their tones in the far shader, and gives the near land its own shares back', async () => {
    const { GLOBE_GLSL, GROUND_FAR_GLSL } = await import('../src/tuner/camera/globeGlsl.ts');
    const { COVER_GLSL, N_COVERS } = await import('../src/tuner/camera/cover.ts');
    expect(GLOBE_GLSL).toContain(COVER_GLSL);
    expect(COVER_GLSL).toMatch(/^\s*#ifndef COVER_GLSL_\s+#define COVER_GLSL_[\s\S]*#endif\s*$/);
    const ground = GROUND_FAR_GLSL.slice(GROUND_FAR_GLSL.indexOf('vec4 groundAt('));
    expect(ground).toContain('coverWeights(summer, warm, winter, wets, growing');
    for (let i = 0; i < N_COVERS; i++) {
      expect(ground).toContain(`float was${i}_ = cw${i}_;`);
      expect(ground).toContain(`cw${i}_ = was${i}_;`);
    }
    // (The season is in the tones now: no more plants turned by hand from afar.)
    expect(ground).not.toContain('grown[i]');
  });
});

describe('the woods through their year (phase 2: bare branches in winter, with the paint under them)', () => {
  it('holds the woods’ leaves, season by season, to the flora’s broadleaves’ year, and paints them so from afar', async () => {
    const { KINDS } = await import('../src/tuner/trees/kinds.ts');
    const { WOODS_LEAVES, tonesNow, COVERS: covers, TONES_EACH } = await import('../src/tuner/camera/cover.ts');
    const { forestLooks } = await import('../src/tuner/camera/treeYear.ts');
    const { seededPlanet } = await import('@stargate/shared');
    // (Their order summer, autumn, winter, spring; the kinds' spring, summer, autumn, winter.)
    WOODS_LEAVES.forEach((share, k) => {
      const mean = (['oak', 'beech', 'birch'] as const).reduce((s, n) => s + KINDS[n].year[(k + 1) % 4]!.leaves, 0) / 3;
      expect(share, `season ${k}`).toBeCloseTo(mean, 2);
    });
    // (In the woods' winter their trees all but bare, the spruce as green; their canopy from afar their branches over their floor, not their leaves.)
    const { planet } = await import('../src/tuner/camera/globe.ts');
    const { worldTrees } = await import('../src/tuner/camera/worldBlock.ts');
    planet();
    const trees = worldTrees()!, [summer_, winter] = [forestLooks(0.25, trees), forestLooks(0.75, trees)], sheds = Object.keys(trees.species).filter((k) => winter[k as keyof typeof winter].leaves < 0.1);
    expect(sheds.length).toBeGreaterThan(1);
    for (const k of sheds) expect(summer_[k as keyof typeof winter].leaves, k).toBeGreaterThan(0.9);
    expect(winter.spruce.leaves).toBe(1);
    const env = seededPlanet(3000);
    const canopy = (season: number) => Array.from(tonesNow(env, 3000, season).slice(((covers.indexOf('woods') * TONES_EACH + 1) * 3), ((covers.indexOf('woods') * TONES_EACH + 1) * 3) + 3));
    const [summer, bare] = [canopy(0), canopy(0.5)];
    const grey = (c: number[]) => Math.max(...c) - Math.min(...c);
    expect(grey(bare)).toBeLessThan(grey(summer));
  });
});

describe('the conifers by their climate (phase 2: larch, pine, dwarf pine)', () => {
  it('chooses dwarf pines at the woods’ cold limit, larches where winters are coldest, pines on dry ground, spruces else, the same on the card', async () => {
    const { coniferOf, CONIFER_BY, FOREST_KINDS } = await import('../src/tuner/camera/treePlaces.ts');
    const share = (warm: number, wets: number, grown: number) => {
      const n = Object.fromEntries(FOREST_KINDS.map((k) => [k, 0])) as Record<string, number>;
      for (let k = 0; k < 1000; k++) n[FOREST_KINDS[coniferOf((k + 0.5) / 1000, warm, wets, grown)]!]! += 1 / 1000;
      return n;
    };
    expect(share(2, 2.5, 1).spruce).toBeCloseTo(1, 9);
    expect(share(-12, 2.5, 1).larch).toBeCloseTo(1, 9);
    expect(share(2, 0.9, 1).pine).toBeCloseTo(1, 9);
    expect(share(0, 2.5, 0.05).dwarfPine).toBeCloseTo(1, 9);
    // (No dwarf pines where it is warm, however thin the woods.)
    expect(share(8, 2.5, 0.05).dwarfPine).toBe(0);
    // (Between, a mixture: the taiga's spruces with larches as it gets colder.)
    const between = share(-6.5, 2.5, 1);
    expect(between.spruce).toBeGreaterThan(0.2);
    expect(between.larch).toBeGreaterThan(0.2);
    void CONIFER_BY;
  });
});

describe('the broadleaves by their climate (phase 2: no beech under 4 °C, blossoming trees at the woods’ edges)', () => {
  it('chooses oaks, beeches and birches where it is warm enough for each, birches alone in the cold, blossoming trees only where the wood thins', async () => {
    const { broadleafOf, FOREST_KINDS } = await import('../src/tuner/camera/treePlaces.ts');
    const share = (warm: number, wooded: number) => {
      const n = Object.fromEntries(FOREST_KINDS.map((k) => [k, 0])) as Record<string, number>;
      for (let k = 0; k < 1000; k++) n[FOREST_KINDS[broadleafOf((k + 0.5) / 1000, warm, wooded)]!]! += 1 / 1000;
      return n;
    };
    const mild = share(10, 1);
    [0.3, 0.475, 0.225].forEach((v, i) => expect([mild.oak, mild.beech, mild.birch][i]).toBeCloseTo(v, 2));
    expect(mild.blossom).toBe(0);
    expect(share(0, 1).birch).toBeCloseTo(1, 9);
    expect(share(4, 1).beech).toBeGreaterThan(0);
    expect(share(4, 1).oak).toBe(0);
    expect(share(10, 0.2).blossom).toBeGreaterThan(0.25);
  });
});
