// The gates Play in 3D's can be dialled to (the owner's request, 2026-12-12): the canon ones of the game's address book, for now. Which world one is on
// among them, its address and point of origin, what is said when an address answers or doesn't. Pure, tested (test/cameraDhd.test.ts).
import { ADDRESS_LENGTH, LORE_SEEDS, LORE_WORLDS, glyphLetters, loreAddress, seededAddress, type Environment, type GateState, type GlyphId } from '@stargate/shared';
import type { Planet } from '../../lib/api.ts';
import { addressBook, isCanon } from '../../lib/state.ts';

/** The address and point of origin of a seed's world: canon's own if it is a canon world's, as the game gives it (shared loreWorlds.ts). */
export function gateOfSeed(seed: number): { address: string; poo: GlyphId } {
  const lore = LORE_WORLDS.find((w) => LORE_SEEDS[w.name]?.[0] === seed);
  return lore ? loreAddress(lore, seed) : seededAddress(seed);
}

/** The id of a world that is no planet of the game's (theirs begin at 1). */
export const NOWHERE = 0;
/** The world of a seed where the game has no planet of it, as the address book shows it. */
export function worldOf(seed: number, environment: Environment): Planet {
  return { id: NOWHERE, name: `World ${seed}`, seed, colors: { front: '', mid: '', sky: '' }, ...gateOfSeed(seed), dialMode: 'dhd', hasIris: false, alarm: false, environment, environmentChosen: false, privateIris: false, lore: null, gone: false, hidden: false, about: null, goneWhy: null };
}

/** The address book's worlds from the game's list of planets: its canon ones, and `here`, the one of this seed, the game's own if it is one of them. */
export function canonGates(planets: readonly Planet[], world: Planet): { here: Planet; planets: Planet[] } {
  const canon = planets.filter(isCanon);
  const here = canon.find((p) => p.lore !== null && p.seed === world.seed) ?? world;
  return { here, planets: [here, ...canon.filter((p) => p !== here)] };
}

/** A whole sequence to dial when none is picked: the first gate of the book one could come back from; none: null. */
export const anyGate = (here: Planet, planets: readonly Planet[]): string | null =>
  addressBook(planets, here, { oneWay: false, unreachable: false, players: false, canon: true, found: false }).find((e) => e.kind === 'twoWay' && !e.planet.gone)?.sequence ?? null;

/** What is said as the gate goes from one state to the next, dialled from `here`: which gate it opens to, or why none answers; null: nothing. */
export function saidOf(before: GateState, after: GateState, here: Pick<Planet, 'poo'>, planets: readonly Planet[]): string | null {
  if (after.direction !== 'outbound' || after.phase === before.phase) return null;
  if (after.phase === 'opening') {
    const to = planets.find((p) => p.id === after.peer);
    return to ? `The gate opens to ${to.name}.` : null;
  }
  if (after.phase !== 'failed') return null;
  const clears = 'Its red button clears the symbols.';
  if (after.dialed[ADDRESS_LENGTH] !== here.poo) return `An address ends with the point of origin of the gate you dial from. ${clears}`;
  const address = glyphLetters(after.dialed.slice(0, ADDRESS_LENGTH));
  const lost = planets.find((p) => p.gone && p.address === address);
  return lost ? `${lost.name}'s gate is gone: ${lost.goneWhy ?? 'it leads nowhere now.'}` : `No gate answers at that address. ${clears}`;
}
