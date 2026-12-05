// What the planet editor offers (server access.ts, as the page can tell it). Pure, tested (test/editor.test.ts).
import type { Me, Planet } from './api.ts';

/** `seed`: may move the planet's seed (the super admin only: it is final once made); `rename`: may name it. */
export type EditorRights = { fullEditor: boolean; rename: boolean; iris: boolean; seed: boolean };

/**
 * What the editor offers on `planet` (the server's access.ts, as the page can tell it): the super admin
 * everything, anywhere; a player their own planet's name (its seed, and everything from it, final once made); an admin
 * also the full editor and the iris of their own.
 */
export function editorRights(me: Pick<Me, 'role' | 'planetId' | 'superAdmin'> | null | undefined, planet: Pick<Planet, 'id'> & { environment?: { world?: string } | null } | null): EditorRights {
  if (me?.superAdmin) return { fullEditor: true, rename: true, iris: true, seed: true };
  const own = !!me && planet !== null && me.planetId === planet.id;
  const admin = own && me!.role === 'admin';
  // A planet's seed is final once made (the owner's rule, 2026-12-05): only the super admin moves one.
  return { fullEditor: admin, rename: own, iris: admin, seed: false };
}

/** The planet a player edits: their own; the super admin may ask for any (`?id=`). */
export function editedPlanet(me: { superAdmin?: boolean; planetId: number | null } | null | undefined, asked: number): number | null {
  return me?.superAdmin && Number.isSafeInteger(asked) && asked > 0 ? asked : me?.planetId ?? null;
}

/**
 * The account as the page treats it: an admin or the super admin seeing the game as a player sees it (the menu's
 * toggle: the owner's request, 2026-12-05) is a player there, their own planet still theirs. Only what the page
 * shows changes: the server's rights stay theirs (access.ts).
 */
export function seenAs<T extends Pick<Me, 'role' | 'superAdmin'>>(me: T | null | undefined, asPlayer: boolean): T | null | undefined {
  return me && asPlayer && (me.role === 'admin' || me.superAdmin) ? { ...me, role: 'user', superAdmin: false } : me;
}

/** Whether the account may see the game as a player sees it (an admin or the super admin). */
export const canSeeAsPlayer = (me: Pick<Me, 'role' | 'superAdmin'> | null | undefined) => !!me && (me.role === 'admin' || me.superAdmin);
