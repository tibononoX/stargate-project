// The canon worlds as the game shows them (loreWorlds.ts, loreSeeds.ts, loreFit.ts): each one's seed fits its lore,
// each address can be dialled, none twice, canon's kept wherever the owner's rules allow.
import { describe, expect, it } from 'vitest';
import {
  LORE_BUILT,
  LORE_GONE,
  LORE_KEEPERS,
  LORE_PLANETS,
  LORE_SEEDS,
  LORE_SKIES,
  LORE_WORLDS,
  checkAddress,
  loreAbout,
  loreAddress,
  loreMisses,
  planetGiant,
  seededPlanet,
  seededStars,
  skyClock,
  starSystem,
  survival,
} from '../src/index.js';

const byName = (name: string) => LORE_WORLDS.find((w) => w.name === name)!;

describe('which canon worlds the game shows', () => {
  it("is the Milky Way's, Earth aside (the game's own home)", () => {
    expect(LORE_WORLDS.length).toBe(LORE_PLANETS.filter((w) => w.galaxy === 'milky-way').length - 1);
    expect(LORE_WORLDS.some((w) => w.name === 'Earth')).toBe(false);
    expect(LORE_WORLDS.every((w) => w.galaxy === 'milky-way')).toBe(true);
  });

  it('names only worlds it shows in its notes on buildings, skies and gates gone', () => {
    const names = new Set(LORE_WORLDS.map((w) => w.name));
    for (const name of [...Object.keys(LORE_BUILT), ...Object.keys(LORE_SKIES), ...Object.keys(LORE_GONE), ...Object.values(LORE_KEEPERS)]) expect(names.has(name), name).toBe(true);
  });
});

describe('their descriptions and the worlds gone', () => {
  it('describe every world shown, and say why each gone gate is gone', () => {
    for (const world of LORE_WORLDS) expect(loreAbout(world.name)?.length, world.name).toBeGreaterThan(10);
    expect(loreAbout(null)).toBeNull();
    for (const [name, why] of Object.entries(LORE_GONE)) expect(why.length, name).toBeGreaterThan(20);
  });

  it('take every world canon destroys out of the network, and the one whose gate broke', () => {
    const destroyed = LORE_WORLDS.filter((w) => /Destroyed\.|destroyed with its star/.test(w.notes)).map((w) => w.name);
    for (const name of destroyed) expect(LORE_GONE[name], name).toBeDefined();
    expect(Object.keys(LORE_GONE).sort()).toEqual(['Abydos', 'Icarus planet', 'Kallana', 'P3X-116', 'P3Y-229', 'PGG-002', 'Tollana', 'Vorash']);
  });
});

describe('their seeds', () => {
  it('give every world shown four seeds, the first of which fits its lore', () => {
    for (const world of LORE_WORLDS) {
      const seeds = LORE_SEEDS[world.name];
      expect(seeds, world.name).toHaveLength(4);
      expect(loreMisses(world, seeds![0]!), world.name).toEqual([]);
    }
  });

  it('never share one, and stay far above the seeds players roll', () => {
    const all = Object.values(LORE_SEEDS).flat();
    expect(new Set(all).size).toBe(all.length);
    expect(Math.min(...all)).toBeGreaterThan(1_000_000_000);
  });

  it('give the new kinds where canon says so', () => {
    const env = (name: string) => seededPlanet(LORE_SEEDS[name]![0]!);
    expect(env('Planet of the water lifeforms').biome).toBe('undersea');
    expect(env('Hadante').biome).toBe('cavern');
    const light = env('Land of Light');
    expect(light.day.locked).toBeDefined();
    expect(skyClock(light, LORE_SEEDS['Land of Light']![0]!, 0).sun.altitude).toBeLessThan(0);
    const p3w = LORE_SEEDS['P3W-451']![0]!;
    expect(seededStars(p3w).stars[0]!.kind).toBe('black hole');
  });

  it('keep the canon sky: two suns for Chulak, three moons for Abydos, a gas giant only where canon has one', () => {
    expect(seededStars(LORE_SEEDS.Chulak![0]!).layout).toBe('close pair');
    expect(seededPlanet(LORE_SEEDS.Abydos![0]!).moons).toBe(3);
    expect(seededPlanet(LORE_SEEDS.Abydos![0]!).biome).toBe('desert');
    const nem = LORE_SEEDS["Nem's planet"]![0]!;
    expect(planetGiant(nem, seededPlanet(nem))).not.toBeNull();
  });

  it('let people breathe where canon has them live, and not where it says they cannot', () => {
    const problems = (name: string) => {
      const seed = LORE_SEEDS[name]![0]!;
      const env = seededPlanet(seed);
      return survival(env, starSystem(env, seed).planet.gravity);
    };
    expect(problems('Abydos')).toEqual([]);
    expect(problems('Chulak')).toEqual([]);
    expect(problems('Tollan (planet)').length).toBeGreaterThan(0);
    expect(problems('Planet of the water lifeforms')).toEqual(['underwater']);
  });
});

describe('their addresses', () => {
  const addresses = LORE_WORLDS.map((w) => ({ world: w, ...loreAddress(w, LORE_SEEDS[w.name]![0]!) }));

  it('can all be dialled, each its own', () => {
    for (const { world, address, poo } of addresses) expect(checkAddress(address, poo, { allowExclusivePoo: world.name === 'Abydos' }), world.name).toEqual([]);
    expect(new Set(addresses.map((a) => a.address)).size).toBe(addresses.length);
  });

  it("keep canon's as they are wherever they can be dialled", () => {
    for (const { world, address, poo, canon } of addresses) {
      if (world.address && world.problems.length === 0) {
        expect(canon, world.name).toBe(true);
        expect(address, world.name).toBe(world.address);
        if (world.poo !== null) expect(poo, world.name).toBe(world.poo);
      }
    }
    const abydos = addresses.find((a) => a.world.name === 'Abydos')!;
    expect([abydos.address, abydos.poo]).toEqual(['aGOfLd', 40]);
  });

  it('change only the glyph that breaks the rules: a repeated one, or Earth’s or Abydos’s', () => {
    for (const name of ['BP6-3Q1', "Khonsu's planet", 'Vorash', "Hathor's planet", 'Vyus', 'M4C-862', 'Madrona', 'Orban', 'P9J-333']) {
      const world = byName(name);
      const { address, canon } = addresses.find((a) => a.world.name === name)!;
      expect(canon, name).toBe(true);
      const same = [...address].filter((l, i) => l === world.address![i]).length;
      expect(same, name).toBe(5);
    }
  });

  it("move Pangar's point of origin out of its address, which stays canon", () => {
    const pangar = addresses.find((a) => a.world.name === 'Pangar')!;
    expect(pangar.address).toBe('ROKDSe');
    expect(pangar.poo).not.toBe(18);
  });

  it('give a shared canon address to the best-known world only, the others theirs from their seeds', () => {
    for (const [address, keeper] of Object.entries(LORE_KEEPERS)) {
      const sharing = addresses.filter((a) => a.world.address === address);
      expect(sharing.length).toBeGreaterThan(1);
      for (const a of sharing) expect(a.address === address, a.world.name).toBe(a.world.name === keeper);
    }
  });

  it('leave a canon address to another planet only through `taken`, the world then drawing its own', () => {
    const chulak = byName('Chulak');
    const seed = LORE_SEEDS.Chulak![0]!;
    const free = loreAddress(chulak, seed, (a) => a === chulak.address);
    expect(free.canon).toBe(false);
    expect(free.address).not.toBe(chulak.address);
  });
});
