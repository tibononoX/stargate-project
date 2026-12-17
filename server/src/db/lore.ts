// The franchise's canon worlds in the game (the owner's request, 2026-12-05; shared loreWorlds.ts): added at startup to
// a database that has its built-in planets (imported or seeded), each once (a planet's `lore` names the world), with
// its canon seed (shared loreSeeds.ts: the first one no planet has) and its land's colours, its address as the game
// takes canon's (loreAddress), canon addresses first. Where a player's planet has a canon world's address or name, the
// canon world wins (the owner's choice): that planet draws its seed's next address, or gets " (renamed)" after its
// name. A built-in canon world (Abydos, Tollan: migration 6) is given its canon seed once. Whether each canon world's
// gate is gone follows LORE_GONE, for those already there too. Run again, it changes nothing.
import { LORE_GONE, LORE_KEEPERS, LORE_SEEDS, LORE_WORLDS, biomeColors, loreAddress, originGlyph, seededAddress, seededPlanet, type LorePlanet } from '@stargate/shared';
import { BLUE_SKY } from './builtins.js';
import type { Repositories } from './repositories.js';

export type LoreReport = {
  /** Canon worlds added. */
  added: string[];
  /** Canon worlds already there given their canon seed. */
  reseeded: string[];
  /** Players' planets renamed for a canon world's name: their id, old and new names. */
  renamed: { id: number; from: string; to: string }[];
  /** Players' planets given a new address for a canon world's: their ids. */
  readdressed: number[];
  /** Canon worlds already there whose gate became gone (or came back). */
  gone: string[];
  /** Canon worlds left out: every one of their seeds was taken. */
  skipped: string[];
};

/** The built-in planets that are canon worlds: their id, their name in the game, their name in lore.ts. */
const BUILTIN_CANON: readonly [number, string, string][] = [
  [2, 'Abydos', 'Abydos'],
  [3, 'Tollan', 'Tollan (planet)'],
];

/** Whether a world's canon address is the one the game gives it (it goes first: canon addresses have priority). */
const hasCanonAddress = (w: LorePlanet) => w.address !== null && (!w.problems.includes('duplicate_address') || LORE_KEEPERS[w.address] === w.name);

export function ensureLorePlanets(repos: Repositories): LoreReport {
  const report: LoreReport = { added: [], reseeded: [], renamed: [], readdressed: [], gone: [], skipped: [] };
  // Only once the built-in planets are there: on an empty database the canon worlds would take their ids.
  if (!repos.planets.findById(1)) return report;
  const worlds = [...LORE_WORLDS].sort((a, b) => Number(hasCanonAddress(b)) - Number(hasCanonAddress(a)));
  repos.transaction(() => {
    // The built-in Abydos and Tollan are the canon ones (as migration 6 makes them; an import after the migrations
    // brings them in unclaimed).
    for (const [id, name, lore] of BUILTIN_CANON) {
      const planet = repos.planets.findById(id);
      if (planet && planet.name === name && planet.ownerId === null && planet.lore === null && !repos.planets.list().some((p) => p.lore === lore)) repos.planets.setLore(id, lore);
    }
    const byLore = new Map(repos.planets.list().filter((p) => p.lore !== null).map((p) => [p.lore!, p]));
    for (const world of worlds) {
      const seeds = LORE_SEEDS[world.name] ?? [];
      const existing = byLore.get(world.name);
      if (existing) {
        const gone = world.name in LORE_GONE;
        if (existing.gone !== gone) {
          repos.planets.setGone(existing.id, gone);
          report.gone.push(world.name);
        }
        if (!seeds.includes(existing.seed)) {
          const seed = seeds.find((s) => !repos.planets.isSeedTaken(s, existing.id));
          if (seed !== undefined) {
            repos.planets.reseed(existing.id, seed, biomeColors(seededPlanet(seed), seed));
            report.reseeded.push(world.name);
          }
        }
        continue;
      }
      const seed = seeds.find((s) => !repos.planets.isSeedTaken(s));
      if (seed === undefined) {
        report.skipped.push(world.name);
        continue;
      }
      // Its address: canon's, unless another canon world has it (a player's planet that has it draws its seed's next
      // one); else one drawn from its seed, free of every planet's.
      const canon = loreAddress(world, seed, (a) => (repos.planets.findByAddress(a)?.lore ?? null) !== null);
      let gate: { address: string; poo: number };
      if (canon.canon) {
        gate = canon;
        const holder = repos.planets.findByAddress(canon.address);
        if (holder) {
          const next = seededAddress(holder.seed, (a) => a === canon.address || repos.planets.isAddressTaken(a, holder.id));
          repos.planets.setAddress(holder.id, next.address, next.poo);
          report.readdressed.push(holder.id);
        }
      } else {
        const { address } = seededAddress(seed, (a) => repos.planets.isAddressTaken(a));
        gate = { address, poo: originGlyph(world, address) };
      }
      // Its name: a player's planet that has it is renamed.
      const namesake = repos.planets.findByName(world.name);
      if (namesake) {
        let name = `${namesake.name} (renamed)`;
        for (let i = 2; repos.planets.isNameTaken(name); i++) name = `${namesake.name} (renamed ${i})`;
        repos.planets.rename(namesake.id, name);
        report.renamed.push({ id: namesake.id, from: namesake.name, to: name });
      }
      const land = biomeColors(seededPlanet(seed), seed);
      repos.planets.create({
        name: world.name,
        seed,
        frontColor: land.front,
        midColor: land.mid,
        skyColor: BLUE_SKY,
        gateAddress: gate.address,
        pooGlyphId: gate.poo,
        dialMode: 'dhd',
        ownerId: null,
        lore: world.name,
        gone: world.name in LORE_GONE,
      });
      report.added.push(world.name);
    }
  });
  return report;
}
