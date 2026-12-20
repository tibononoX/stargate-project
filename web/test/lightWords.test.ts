// Play in 3D's distances out in space, in light-seconds and light-years (src/tuner/camera/lightWords.ts; the owner, 2026-12-15: "Replace the AU unit display
// for distanc with ls and ly"); the 2D game's cards as they were.
import { readFileSync } from 'node:fs';
import { seededPlanet, starSystem, systemBodies } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bodyCard as cardOf } from '../src/lib/starMapCards.ts';
import { LIGHT_YEAR, bodyCard, lightWords } from '../src/tuner/camera/lightWords.ts';
import { LIGHT } from '../src/tuner/camera/space.ts';

const NOW = 1.765e12;
const mapOf = (seed: number) => {
  const env = seededPlanet(seed);
  return systemBodies(starSystem(env, seed), env, seed);
};

describe("Play in 3D's distances, as far as light goes", () => {
  it('in kilometres by a planet, light-seconds between them, light-years from a tenth of one', () => {
    expect([384_400_000, 4.9 * LIGHT, 5 * LIGHT, 99.94 * LIGHT, 499 * LIGHT, 30_439 * LIGHT].map(lightWords)).toEqual(['384,400 km', '1,468,983 km', '5.0 ls', '99.9 ls', '499 ls', '30,439 ls']);
    expect([0.099 * LIGHT_YEAR, 0.1 * LIGHT_YEAR, 4.24 * LIGHT_YEAR, 26_000 * LIGHT_YEAR].map(lightWords)).toEqual(['3,124,202 ls', '0.1 ly', '4.24 ly', '26,000 ly']);
  });

  it("on every body's card, nothing else of it changed but how long it takes (mapSpeeds.test.ts), the 2D game's still in astronomical units", () => {
    let said = 0;
    for (const seed of [3000, 1234, 33, 63, 18]) {
      const map = mapOf(seed);
      for (const b of map.bodies) {
        const [theirs, ours] = [cardOf(map, b.id, NOW), bodyCard(map, b.id, NOW)];
        expect(ours.rows.map((r) => r.label)).toEqual(theirs.rows.map((r) => r.label));
        expect(ours.rows.filter((r) => /\bAU\b/.test(r.value))).toEqual([]);
        said += ours.rows.filter((r) => /\b(ls|ly)\b/.test(r.value)).length;
        for (const [i, r] of theirs.rows.entries()) if (!/\bAU\b/.test(r.value) && r.label !== 'From the gate' && !/ in the game\)?$/.test(r.value)) expect(ours.rows[i]!.value).toBe(r.value);
      }
      expect(map.bodies.some((b) => cardOf(map, b.id, NOW).rows.some((r) => /\bAU\b/.test(r.value)))).toBe(true);
    }
    expect(said).toBeGreaterThan(30);
  });

  it('is what the nav and the star system map show', () => {
    for (const f of ['CameraTrial.tsx', 'maps/StarMap.tsx', 'navMark.ts']) expect(readFileSync(new URL(`../src/tuner/camera/${f}`, import.meta.url), 'utf8')).toMatch(/from '\.\.?\/lightWords\.ts'/);
  });
});
