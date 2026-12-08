// A storm's lightning (lightning.ts): flashes alone and cells breaking out, where and when, the same for everyone.
import { describe, expect, it } from 'vitest';
import { FLASHES_APART, flashesOf, lightningAt, nextLightning, outbreak, seededRandom, stormFlashes, type Flash } from '../src/index.js';

const NOW = 1_800_000_000_000;
const HOUR = 3_600_000;
const SEEDS = Array.from({ length: 20 }, (_, i) => i + 1);
const hours = (strength: number) => SEEDS.map((seed) => stormFlashes(seed, NOW, NOW + HOUR, strength));
const median = (values: number[]) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)]!;
/** The outbreaks wholly within a storm's flashes, each its flashes in order. */
function outbreaks(flashes: Flash[]): Flash[][] {
  const bySlot = new Map<number, Flash[]>();
  for (const f of flashes) if (f.of > 1) bySlot.set(f.id - f.nth, [...(bySlot.get(f.id - f.nth) ?? []), f]);
  return [...bySlot.values()].filter((o) => o.length === o[0]!.of);
}

describe("a storm's flashes", () => {
  it('come only in a storm, as many as it is strong: about ten a minute at full', () => {
    expect(stormFlashes(2, NOW, NOW + HOUR, 0)).toEqual([]);
    const perMinute = (strength: number) => hours(strength).flat().length / SEEDS.length / 60;
    expect(perMinute(1)).toBeGreaterThan(8.5);
    expect(perMinute(1)).toBeLessThan(11.5);
    expect(perMinute(0.5) / perMinute(1)).toBeCloseTo(0.5, 1);
  });

  it('are one alone as often as a whole cell breaking out: 3 to 14 of them, seconds apart, in one part of the sky', () => {
    const storms = hours(1);
    const alone = storms.flat().filter((f) => f.of === 1).length;
    const broken = storms.flatMap(outbreaks);
    expect(broken.length / alone).toBeGreaterThan(0.6);
    expect(broken.length / alone).toBeLessThan(1.6);
    for (const cell of broken) {
      expect(cell.length).toBeGreaterThanOrEqual(3);
      expect(cell.length).toBeLessThanOrEqual(14);
      expect(cell.at(-1)!.at - cell[0]!.at).toBeLessThanOrEqual(45_000);
      // All within the cell: no two farther apart than a few kilometres.
      const distances = cell.map((f) => f.distance);
      expect(Math.max(...distances) - Math.min(...distances)).toBeLessThan(6);
    }
    // About two seconds from one to the next (a storm's evenly strewn ones would be six), some outbreaks long.
    expect(median(broken.flatMap((cell) => cell.slice(1).map((f, i) => f.at - cell[i]!.at)))).toBeLessThan(2500);
    expect(broken.filter((cell) => cell.length >= 10).length).toBeGreaterThan(50);
    // Near each other as against the storm's others.
    const step = median(broken.flatMap((cell) => cell.slice(1).map((f, i) => Math.abs(f.distance - cell[i]!.distance))));
    const any = storms.flat();
    expect(step).toBeLessThan(0.5 * median(any.slice(1).map((f, i) => Math.abs(f.distance - any[(i * 37) % any.length]!.distance))));
  });

  it('break out from the same few cells again for minutes', () => {
    // Outbreaks one after the other within two minutes: closer to each other than those an hour apart.
    const middles = hours(1).map((storm) => outbreaks(storm).map((cell) => ({ at: cell[0]!.at, x: median(cell.map((f) => f.x)), d: median(cell.map((f) => f.distance)) })));
    const alike = (gap: [number, number]) => {
      let same = 0, all = 0;
      for (const storm of middles) for (const a of storm) for (const b of storm) {
        if (b.at - a.at < gap[0] || b.at - a.at > gap[1] || a === b) continue;
        all++;
        if (Math.abs(a.x - b.x) < 0.1 && Math.abs(a.d - b.d) < 1) same++;
      }
      return same / all;
    };
    expect(alike([1, 120_000])).toBeGreaterThan(1.8 * alike([1_200_000, 3_000_000]));
  });

  it('never flicker faster than is safe to watch', () => {
    for (const storm of hours(1)) storm.slice(1).forEach((f, i) => expect(f.at - storm[i]!.at).toBeGreaterThanOrEqual(FLASHES_APART));
  });

  it('strike close as often as not under a full storm, only far at its edge', () => {
    const far = (strength: number) => median(hours(strength).flat().map((f) => f.distance));
    expect(far(1)).toBeLessThan(4);
    expect(far(0.5)).toBeGreaterThan(7);
    const full = hours(1).flat();
    expect(Math.min(...full.map((f) => f.distance))).toBeGreaterThanOrEqual(0.15);
    // Now and then one within a kilometre: every minute or two.
    expect(full.filter((f) => f.distance < 1).length / SEEDS.length).toBeGreaterThan(30);
    expect(Math.min(...hours(0.5).flat().map((f) => f.distance))).toBeGreaterThan(2);
  });

  it('strike the ground with a tenth to a third of them, a breaking cell more towards its end', () => {
    const share = (flashes: Flash[]) => flashes.filter((f) => f.ground).length / flashes.length;
    expect(share(hours(0.1).flat())).toBeGreaterThan(0.24);
    expect(share(hours(0.1).flat())).toBeLessThan(0.38);
    expect(share(hours(1).flat())).toBeGreaterThan(0.07);
    expect(share(hours(1).flat())).toBeLessThan(0.14);
    const cells = hours(0.8).flatMap(outbreaks);
    expect(share(cells.map((c) => c.at(-1)!))).toBeGreaterThan(1.5 * share(cells.map((c) => c[0]!)));
  });

  it("strike nearer and the ground more in a violent world's storm, never closer together than is safe", () => {
    const of = (power: number) => SEEDS.flatMap((seed) => stormFlashes(seed, NOW, NOW + HOUR, 0.9, power));
    const share = (flashes: Flash[]) => flashes.filter((f) => f.ground).length / flashes.length;
    expect(median(of(5).map((f) => f.distance))).toBeLessThan(0.7 * median(of(1).map((f) => f.distance)));
    expect(share(of(5))).toBeGreaterThan(0.25);
    for (const seed of SEEDS) {
      const flashes = stormFlashes(seed, NOW, NOW + HOUR, 1, 5);
      for (let i = 1; i < flashes.length; i++) expect(flashes[i]!.at - flashes[i - 1]!.at).toBeGreaterThanOrEqual(FLASHES_APART);
    }
  });

  it('are the same for everyone, whatever moment they are asked from', () => {
    const whole = stormFlashes(7, NOW, NOW + 600_000, 0.8);
    expect(whole.length).toBeGreaterThan(20);
    const pieces: Flash[] = [];
    for (let t = NOW; t < NOW + 600_000; t += 1700) pieces.push(...stormFlashes(7, t, Math.min(t + 1700, NOW + 600_000), 0.8));
    expect(pieces).toEqual(whole);
    expect(new Set(whole.map((f) => f.id)).size).toBe(whole.length);
  });

  it('come from upwind in a storm far off, spread over its side of the sky', () => {
    const storm = { seed: 3, salt: 1, strength: 1, middle: 15, spread: 5, rate: 0.1 };
    const mean = (direction: number) => {
      const f = flashesOf({ ...storm, direction }, NOW, NOW + HOUR);
      return f.reduce((a, b) => a + b.x, 0) / f.length;
    };
    // The wind blows to the right: from the left. And the other way.
    expect(mean(0)).toBeLessThan(0.3);
    expect(mean(Math.PI)).toBeGreaterThan(0.7);
  });
});

describe('an outbreak', () => {
  it('quickens, then slows', () => {
    const gaps = Array.from({ length: 300 }, (_, i) => outbreak(seededRandom(i, 1), 12)).filter((o) => o.length === 12).map((o) => o.slice(1).map((f, k) => f.after - o[k]!.after));
    const mean = (k: number) => gaps.reduce((a, g) => a + g[k]!, 0) / gaps.length;
    expect(mean(0)).toBeGreaterThan(1.5 * mean(5));
    expect(mean(10)).toBeGreaterThan(1.5 * mean(5));
    for (const g of gaps.flat()) expect(g).toBeGreaterThanOrEqual(1000);
  });
});

describe('the flash seen', () => {
  it('is bright at its moment, flickers once, and is over; nothing outside a storm', () => {
    const [flash] = stormFlashes(2, NOW, NOW + HOUR, 0.8);
    expect(nextLightning(null, 2, flash!.at - 5000, 0.8)).toBe(flash!.at);
    const at = (after: number) => lightningAt(null, 2, flash!.at + after, 0.8);
    expect(at(1)).toMatchObject({ id: flash!.id, x: flash!.x, distance: flash!.distance, ground: flash!.ground });
    expect(at(1).brightness).toBeGreaterThan(0.9);
    expect(at(140).brightness).toBe(0);
    expect(at(180).brightness).toBeGreaterThan(0.3);
    expect(at(300).brightness).toBe(0);
    expect(at(-5).brightness).toBe(0);
    expect(lightningAt(null, 2, NOW, 0).brightness).toBe(0);
    expect(nextLightning(null, 2, NOW, 0)).toBeNull();
  });

  it('has one for each the storm says', () => {
    const seen = new Set<number>();
    for (let t = 0; t < 600_000; t += 20) {
      const l = lightningAt(null, 2, NOW + t, 1);
      if (l.brightness > 0) seen.add(l.id);
    }
    const said = stormFlashes(2, NOW, NOW + 599_000, 1).map((f) => f.id);
    expect(said.length).toBeGreaterThan(20);
    for (const id of said) expect(seen.has(id)).toBe(true);
  });
});
