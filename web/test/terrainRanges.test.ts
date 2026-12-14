// Mountain ranges' look (docs/TERRAIN_PLAN.md phase 2, TERRAIN_RULES 3.8): each a wedge, worn down to its glaciers' snow line where it had ice ages,
// its rain growing with height.
import { seededPlanet, starSystem, type History } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { faceWay, globeSteps, iceCap, iceEdge, rainUp, summerOver, worn, wedge } from '../src/tuner/camera/globeMap.ts';

const RAD = Math.PI / 180;
const icehouse = (iceAges: History['iceAges']): History => ({ climate: 'icehouse', iceAges, iceReach: 15, seaFall: 100, longSea: 0, mayHaveDried: false, steadied: true });

describe("mountain ranges' look", () => {
  it('rises steeply on the side its rock is pushed up from, gently on the other', () => {
    expect(wedge(170, 170, 110, 300)).toBe(1);
    // (100 km out from the crest: towards the trench, far lower than inland.)
    expect(wedge(70, 170, 110, 300)).toBeLessThan(0.5);
    expect(wedge(270, 170, 110, 300)).toBeGreaterThan(0.85);
  });

  it("is worn down to some 300 m over its last ice age's snow line, only its peaks a quarter as high again over it", () => {
    const summer = 10 + summerOver(45, 1);
    expect(iceCap(icehouse('none'), 6.5, summer)).toBe(Infinity);
    // (Frozen for good: glaciers all the same, at today's snow line.)
    expect(iceCap({ ...icehouse('none'), climate: 'frozen' }, 6.5, -10 + summerOver(45, 1))).toBeLessThan(Infinity);
    const [mild, strong] = [iceCap(icehouse('mild'), 6.5, summer), iceCap(icehouse('strong'), 6.5, summer)];
    expect(strong).toBeLessThan(mild);
    // (The summer some 4 °C colder at a mild one's height: its snow line 4 / 6.5 km lower than today's.)
    expect(mild).toBeCloseTo(((10 + 4 + 14 * Math.sin(45 * RAD) - 4) / 6.5) * 1000 + 300, 6);
    // Nearer the poles, lower; and lower where its year is too short for a summer (none of one: its year's own snow line).
    expect(iceCap(icehouse('mild'), 6.5, -5 + summerOver(70, 1))).toBeLessThan(mild);
    expect(iceCap(icehouse('mild'), 6.5, 10 + summerOver(45, 0.2))).toBeLessThan(mild - 1000);
    expect(summerOver(45, 0)).toBe(0);
    expect(worn(1000, 2000)).toBe(1000);
    expect(worn(6000, 2000)).toBe(3000);
  });

  it('lies at its sea from where its summer stays under −1 °C: so far from its equator, or from under a sun that never moves', () => {
    expect(iceEdge((lat) => 30 - 0.5 * lat, false)).toBe(62.5);
    expect(iceEdge(() => 5, false)).toBe(90);
    // (By how high its sun stands: 20 °C under it, 0 on its twilight ring, colder in its night.)
    expect(iceEdge((height) => (20 * height) / 90, true)).toBe(95);
    expect(iceEdge(() => 5, true)).toBe(180);
  });

  it('has more rain up its slopes, to some 2.5 km in the middle latitudes and some 1.25 km in the tropics, drier above', () => {
    expect(rainUp(0, 45, 28)).toBe(1);
    expect(rainUp(-200, 45, 28)).toBe(1);
    const at = (lat: number) => Array.from({ length: 100 }, (_, k) => k * 50).reduce((best, h) => (rainUp(h, lat, 28) > rainUp(best, lat, 28) ? h : best), 0);
    expect(at(45)).toBe(2500);
    expect(at(10)).toBe(1250);
    expect(rainUp(3500, 10, 28)).toBeLessThan(rainUp(3500, 45, 28));
  });

  it("wears its map's land down by its own history: none over its cap but a quarter of what stood over it", () => {
    const seed = 3000;
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    const size = 32;
    const { map, steps, plan } = globeSteps(env, seed, system.planet, system.star.age, size);
    expect(map.history.iceAges).not.toBe('none');
    let worn = 0;
    for (let c = 0; c < steps.raw.length; c++) {
      // (Its volcanoes stand over the land its glaciers wore.)
      const over = steps.raw[c]! - steps.rose[c]! - steps.level;
      const [f, j, i] = [Math.floor(c / size / size), Math.floor(c / size) % size, c % size];
      const lat = Math.asin(faceWay(f, (i + 0.5) / size, (j + 0.5) / size)[1]) / RAD;
      const cap = iceCap(map.history, plan.land.lapse, plan.summers[Math.round((lat + 90) * 10)]!);
      if (steps.cut[c]! > 0) {
        worn++;
        // (What stands over its cap, a quarter of what stood: three times as much was worn off.)
        expect(steps.cut[c]!, String(c)).toBeCloseTo(3 * (over - cap), 0);
      } else expect(over <= 300 || over <= cap, String(c)).toBe(true);
      expect(steps.cut[c]).toBeGreaterThanOrEqual(0);
    }
    // (Some of its land was worn, most of it never stood that high.)
    expect(worn).toBeGreaterThan(0);
    expect(worn).toBeLessThan(steps.raw.length / 4);
    expect(plan.history).toEqual(map.history);
  });
});
