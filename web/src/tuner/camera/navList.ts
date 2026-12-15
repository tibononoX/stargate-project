// The puddle jumper's nav (docs/jumper-plan/13-nav.md; the owner, 2026-12-14: "It'll list everything in the system including the moons, with body nested under
// their parents"): every body of its star system as its map has it (shared bodies.ts), each under what it goes round: the stars first, then each planet
// under them with its moons under it, the gate's world under its giant if it goes round one; named as the map names them (lib/starMapCards.ts, read, the 2D
// game's). Pure, tested (test/jumperNav.test.ts).
import type { SystemBodies, SystemBody } from '@stargate/shared';
import { bodyName, shortKind, type BodyCard } from '../../lib/starMapCards.ts';

/** The gate's row: a place on its world, not a body of the map (`bodyOfRow`). */
export const GATE_ROW = 'place:gate';
/** The body of the map a row is, or is on. */
export const bodyOfRow = (map: SystemBodies, id: string): string => (id === GATE_ROW ? map.gate.id : id);
/** The gate's card in the nav: no body of the map's. */
export const gateCard = (world: string): BodyCard => ({ title: 'Stargate', kind: `A place on ${world}`, rows: [{ label: 'It stands on', value: world }] }) as BodyCard;

/** A row of the nav: the body (its id on the map), its name, how far in it is (what it goes round, and that's), what it is in two words; the gate's world; a place on
 * the body over it and not a body (the owner, 2026-12-15: "POIs like the stargate should also appear, nested under their planet"). */
export type NavRow = { id: string; name: string; depth: number; kind: string; gate: boolean; star: boolean; place?: boolean };

/** How far in a body is: a star none; a planet under its stars; a moon under its planet (and a giant's world's moon under that). */
export function depthOf(map: SystemBodies, body: SystemBody): number {
  if (body.star) return 0;
  let depth = 1;
  for (let b = body; b.parent; b = map.byId.get(b.parent)!) depth++;
  return depth;
}

/** The nav's rows, in the map's order (each after what it goes round, its own before the next of its kind): `gateName`, what the gate's world is called. */
export function navRows(map: SystemBodies, gateName?: string): NavRow[] {
  const stars = map.bodies.filter((b) => b.star);
  // (What goes round each body, in the map's order.)
  const under = new Map<string | null, SystemBody[]>();
  for (const b of map.bodies) if (!b.star) under.set(b.parent, [...(under.get(b.parent) ?? []), b]);
  const rows: NavRow[] = [];
  const add = (b: SystemBody) => {
    rows.push({ id: b.id, name: bodyName(map, b, gateName), depth: depthOf(map, b), kind: shortKind(map, b), gate: b.gate, star: !!b.star });
    if (b.gate) rows.push({ id: GATE_ROW, name: 'Stargate', depth: depthOf(map, b) + 1, kind: '', gate: false, star: false, place: true });
    for (const c of under.get(b.id) ?? []) add(c);
  };
  for (const s of stars) add(s);
  for (const b of under.get(null) ?? []) add(b);
  return rows;
}
