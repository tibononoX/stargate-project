// What the planet editor offers (server access.ts, as the page can tell it). Pure, tested (test/editor.test.ts).
import type { Me, Planet } from './api.ts';

/** `seed`: may change the planet's seed (it is its own for good: the super admin only, to one no planet has). */
export type EditorRights = { fullEditor: boolean; rename: boolean; iris: boolean; seed: boolean };

/**
 * What the editor offers on `planet` (the server's access.ts, as the page can tell it): the super admin
 * everything, anywhere; an admin the full editor, the name and the iris of their own planet; a player its look.
 */
export function editorRights(me: Pick<Me, 'role' | 'planetId' | 'superAdmin'> | null | undefined, planet: Pick<Planet, 'id'> | null): EditorRights {
  if (me?.superAdmin) return { fullEditor: true, rename: true, iris: true, seed: true };
  const admin = !!me && me.role === 'admin' && planet !== null && me.planetId === planet.id;
  return { fullEditor: admin, rename: admin, iris: admin, seed: false };
}

/** The planet a player edits: their own; the super admin may ask for any (`?id=`). */
export function editedPlanet(me: { superAdmin?: boolean; planetId: number | null } | null | undefined, asked: number): number | null {
  return me?.superAdmin && Number.isSafeInteger(asked) && asked > 0 ? asked : me?.planetId ?? null;
}
