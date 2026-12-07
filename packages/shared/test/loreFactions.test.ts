// The Milky Way's powers (src/loreFactions.ts): every world they hold is one of the canon worlds, every era is whole.
import { describe, expect, it } from 'vitest';
import { LORE_ERAS, LORE_FACTIONS, LORE_HELD, LORE_WORLDS, type LoreFactionId } from '../src/index.js';

describe("the galaxy's powers", () => {
  const ids = Object.keys(LORE_FACTIONS) as LoreFactionId[];
  it('hold canon worlds only, and only while they are there', () => {
    const worlds = new Set(['Earth', ...LORE_WORLDS.map((w) => w.name)]);
    for (const [world, eras] of Object.entries(LORE_HELD)) {
      expect(worlds, world).toContain(world);
      expect(eras, world).toHaveLength(LORE_ERAS.length);
      expect(eras.some(Boolean), world).toBe(true);
      eras.forEach((id, era) => {
        if (!id) return;
        expect(ids, world).toContain(id);
        expect(LORE_FACTIONS[id].power[era], `${id} on ${world} in era ${era}`).toBeGreaterThan(0);
      });
    }
  });
  it('each have their time, a name and a word on who they are', () => {
    for (const id of ids) {
      const f = LORE_FACTIONS[id];
      expect(f.power.every((p) => p >= 0 && p <= 10)).toBe(true);
      expect(f.power.some((p) => p > 0)).toBe(true);
      expect(f.about.length).toBeGreaterThan(30);
    }
    expect(new Set(ids.map((id) => LORE_FACTIONS[id].name)).size).toBe(ids.length);
  });
  it("follow the show: Chulak goes from Apophis to the Free Jaffa, the Ori and back; Dakara was Ba'al's", () => {
    expect(LORE_HELD['Chulak']).toEqual(['apophis', 'apophis', null, 'jaffa', 'jaffa', 'ori', 'jaffa']);
    expect(LORE_HELD['Dakara']).toEqual(['baal', 'baal', 'baal', 'baal', 'jaffa', 'jaffa', 'jaffa']);
  });
});
