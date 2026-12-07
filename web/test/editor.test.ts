// The planet editor offers what the server allows (server access.ts): the page's side of the same rules.
import { normalizedGases, seededPlanet, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { editedControls } from '../src/lib/look.ts';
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

describe("what the planet editor hasn't saved yet", () => {
  const seeded = seededPlanet(54);
  const saved = { seed: 54, sky: '#87ceeb', environment: seeded, name: 'Here', hasIris: false };
  const changed = (patch: Partial<typeof saved>) => [...editedControls({ ...saved, ...patch }, saved)].sort();
  const byHand = (patch: Partial<Environment>): Environment => ({ ...seeded, ...patch, world: 'chosen' });

  it('is nothing at first, then each control moved', () => {
    expect(changed({})).toEqual([]);
    expect(changed({ name: ' Here ' })).toEqual([]);
    expect(changed({ name: 'There', hasIris: true })).toEqual(['iris', 'name']);
    expect(changed({ environment: byHand({ detail: 0.1 }) })).toEqual(['detail', 'world']);
    expect(changed({ environment: byHand({ giant: { kind: 'jovian', rings: 'none' } }) })).toEqual(['giant', 'rings', 'world']);
  });

  it("is only the seed when a world its seed makes gets another one, not all that came of it", () => {
    expect(changed({ seed: 141, environment: seededPlanet(141) })).toEqual(['seed']);
  });

  it('is no gas when they are only written to add up to 1, and the local time when it was moved on its own', () => {
    const a = seeded.atmosphere;
    expect(changed({ environment: byHand({ atmosphere: { ...a, gases: normalizedGases(a) } }) })).toEqual(['world']);
    const day = { ...seeded.day, offset: seeded.day.offset + 0.2 };
    expect(changed({ environment: byHand({ day }) })).toEqual(['localTime', 'world']);
    expect(changed({ environment: byHand({ day: { ...day, minutes: day.minutes * 2 } }) })).toEqual(['dayLength', 'world']);
  });
});
