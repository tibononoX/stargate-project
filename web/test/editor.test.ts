// The planet editor offers what the server allows (server access.ts): the page's side of the same rules.
import { describe, expect, it } from 'vitest';
import { canSeeAsPlayer, editedPlanet, editorRights, seenAs } from '../src/lib/rights.ts';

const player = { role: 'user' as const, planetId: 6, superAdmin: false };
const admin = { role: 'admin' as const, planetId: 6, superAdmin: false };
const boss = { role: 'admin' as const, planetId: 1, superAdmin: true };

describe('the planet editor', () => {
  it("gives a player their planet's name (its seed final once made); an admin also the full editor and the iris of their own; the super admin all", () => {
    const none = { fullEditor: false, rename: false, iris: false, seed: false };
    expect(editorRights(player, { id: 6 })).toEqual({ fullEditor: false, rename: true, iris: false, seed: false });
    expect(editorRights(player, { id: 7 })).toEqual(none);
    expect(editorRights(admin, { id: 6 })).toEqual({ fullEditor: true, rename: true, iris: true, seed: false });
    expect(editorRights(admin, { id: 7 })).toEqual(none);
    // Only the super admin moves a seed (and so an address).
    expect(editorRights(boss, { id: 7 })).toEqual({ fullEditor: true, rename: true, iris: true, seed: true });
    expect(editorRights(null, { id: 6 })).toEqual(none);
  });

  it("opens the player's own planet; the super admin any asked for", () => {
    expect(editedPlanet(player, 9)).toBe(6);
    expect(editedPlanet(admin, 9)).toBe(6);
    expect(editedPlanet(boss, 9)).toBe(9);
    expect(editedPlanet(boss, 0)).toBe(1);
    expect(editedPlanet(null, 9)).toBeNull();
  });
});

describe("an admin seeing the game as a player (the menu's toggle)", () => {
  it('is offered to admins and the super admin only', () => {
    expect([canSeeAsPlayer(player), canSeeAsPlayer(admin), canSeeAsPlayer(boss), canSeeAsPlayer(null)]).toEqual([false, true, true, false]);
  });

  it("gets a player's editor on their own planet, and nothing on anyone else's", () => {
    for (const who of [admin, boss]) {
      const seen = seenAs(who, true)!;
      expect(seen).toEqual({ ...who, role: 'user', superAdmin: false });
      expect(editorRights(seen, { id: who.planetId })).toEqual(editorRights(player, { id: 6 }));
      expect(editedPlanet(seen, 3)).toBe(who.planetId);
      // Off, they are themselves again.
      expect(seenAs(who, false)).toBe(who);
    }
    // A player, or no one, stays as is.
    expect(seenAs(player, true)).toBe(player);
    expect(seenAs(null, true)).toBeNull();
  });
});
