// The hidden worlds (the owner's request, 2026-12-06): the Milky Way has 21,376 stargates that can be reached (a number the
// owner had drawn between 20,000 and 25,000), the canon worlds' among them, the players' on top. Those nobody owns are dialled
// by whoever has their address: such a world is made a planet (`hidden`) the first time a gate locks onto it, and listed for
// the players who have been there (`discoveries`), nobody else.
// Each server draws its own, once, and keeps them in its database (`hidden_gates`): never in the code, which anyone can read,
// nor worked out from it. At each start the list is put right (an address or a seed another planet has since taken) and
// filled up.
import { randomInt } from 'node:crypto';
import { LORE_PLANETS, biomeColors, glyphById, seededAddress, seededPlanet } from '@stargate/shared';
import { BLUE_SKY } from './builtins.js';
import type { Planet, Repositories } from './repositories.js';

/** The stargates that can be reached, the players' planets aside. */
export const MILKY_WAY_GATES = 21_376;

/** Draws the hidden gates there should still be; how many were added, and dropped for another planet's. */
export function ensureHiddenGates(repos: Repositories, total = MILKY_WAY_GATES): { added: number; dropped: number } {
  const earth = repos.planets.findById(1);
  // (Only once the built-in planets are there, as the canon worlds.)
  if (!earth) return { added: 0, dropped: 0 };
  return repos.transaction(() => {
    const dropped = repos.hiddenGates.dropTaken();
    const known = repos.planets.list().filter((p) => p.hidden || ((p.lore !== null || p.id === 1) && !p.gone)).length;
    let added = 0;
    for (let missing = total - known - repos.hiddenGates.count(); missing > 0; ) {
      // (Out of the seeds the sign-up's dice roll.)
      const seed = randomInt(1_000_001, 2_147_483_648);
      if (repos.planets.isSeedTaken(seed)) continue;
      const { address, poo } = seededAddress(seed, (a) => repos.planets.isAddressTaken(a));
      // Earth can always be dialled from there: nobody gets stuck.
      if (earth.gateAddress.includes(glyphById(poo)!.letter)) continue;
      repos.hiddenGates.add({ address, seed, poo });
      added++;
      missing--;
    }
    return { added, dropped };
  });
}

/** The canon worlds' names, those not in the game too: a designation is none of them. */
const CANON_NAMES = new Set(LORE_PLANETS.map((p) => p.name.toLowerCase()));

/** A free designation, as Stargate Command gives them: P3X-421. */
export function designation(isTaken: (name: string) => boolean): string {
  for (;;) {
    const name = `P${randomInt(2, 10)}${String.fromCharCode(65 + randomInt(26))}-${String(randomInt(1000)).padStart(3, '0')}`;
    if (!CANON_NAMES.has(name.toLowerCase()) && !isTaken(name)) return name;
  }
}

/** The hidden world at this address: its planet, made now if nobody had dialled it before; undefined: there is none. */
export function hiddenWorldAt(repos: Repositories, address: string): Planet | undefined {
  const known = repos.planets.findByAddress(address);
  if (known) return known.hidden ? known : undefined;
  return repos.transaction(() => {
    const gate = repos.hiddenGates.take(address);
    if (!gate) return undefined;
    const land = biomeColors(seededPlanet(gate.seed), gate.seed);
    return repos.planets.create({
      name: designation(repos.planets.isNameTaken),
      seed: gate.seed,
      frontColor: land.front,
      midColor: land.mid,
      skyColor: BLUE_SKY,
      gateAddress: gate.address,
      pooGlyphId: gate.poo,
      dialMode: 'dhd',
      ownerId: null,
      hidden: true,
    });
  });
}
