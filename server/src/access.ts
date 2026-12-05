// Who may do what (the owner's request, 2026-12-04; players' part changed 2026-12-05, docs/PLANET_PLAN.md phase 4):
// - a player: their own planet's name; its seed, chosen at sign-up, is final (the owner's rule, 2026-12-05), and with
//   it everything else: its stars, its world, its biome and land, its gate address; Earth's iris, logged in.
// - an admin (role 'admin', given or taken by the super admin in the game: Settings > Accounts): on their own
//   planet, also the full editor (the whole world by hand: air, sky, star, day, local time, moons, its gas giant
//   part by part), its name, and an iris if they want one, which only they (and the super admin) work.
// - the super admin (the server's SUPER_ADMIN setting, an account id: the owner's): whatever is possible, on every
//   planet: edit it, its name, its world, its iris, its seed (to one no other planet has); work every iris; make
//   accounts admins or not. Set in the server's settings, not in the database, so nothing done in the game can
//   take it away.
// A planet's seed is unique and final: only the super admin moves one (its gate address follows it).
import type { Role } from './db/repositories.js';

export type Account = { id: number; role: Role };

export const isSuperAdmin = (superAdmin: number | null, user: Account | null): boolean => user !== null && superAdmin !== null && user.id === superAdmin;

/** An admin, or the super admin (who can do all an admin can). */
export const isAdmin = (superAdmin: number | null, user: Account | null): boolean => user !== null && (user.role === 'admin' || isSuperAdmin(superAdmin, user));

/** What `user` may do in the editor of a planet owned by `ownerId` (null: a built-in planet). */
export type EditorRights = { edit: boolean; fullEditor: boolean; rename: boolean; iris: boolean; seed: boolean };

export function editorRights(superAdmin: number | null, user: Account | null, ownerId: number | null): EditorRights {
  const all = isSuperAdmin(superAdmin, user);
  const own = user !== null && ownerId !== null && ownerId === user.id;
  const admin = all || (own && isAdmin(superAdmin, user));
  return { edit: all || own, fullEditor: admin, rename: all || own, iris: admin, seed: all };
}

/**
 * Who works a planet's iris: a built-in planet's (Earth's) any logged-in player, as in the old app; the iris of a
 * player's planet (an admin's choice) its owner and the super admin.
 */
export function mayWorkIris(superAdmin: number | null, user: Account | null, ownerId: number | null): boolean {
  if (user === null) return false;
  return ownerId === null || ownerId === user.id || isSuperAdmin(superAdmin, user);
}
