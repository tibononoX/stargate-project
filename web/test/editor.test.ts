// The planet editor offers what the server allows (server access.ts): the page's side of the same rules.
import { describe, expect, it } from 'vitest';
import { editedPlanet, editorRights } from '../src/lib/rights.ts';

const player = { role: 'user' as const, planetId: 6, superAdmin: false };
const admin = { role: 'admin' as const, planetId: 6, superAdmin: false };
const boss = { role: 'admin' as const, planetId: 1, superAdmin: true };

describe('the planet editor', () => {
  it('gives an admin the full editor, the name and the iris of their own planet only; the super admin all, anywhere', () => {
    const none = { fullEditor: false, rename: false, iris: false, seed: false };
    expect(editorRights(player, { id: 6 })).toEqual(none);
    expect(editorRights(admin, { id: 6 })).toEqual({ fullEditor: true, rename: true, iris: true, seed: false });
    expect(editorRights(admin, { id: 7 })).toEqual(none);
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
