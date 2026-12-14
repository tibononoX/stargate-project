// The star system viewer (src/tuner/system/): a seed's planet step by step, as the game and the 3D planet make it.
import { EARTH_HEAT, innerHeat, seededPlanet, starSystem, tidalHeat } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { CHANNELS, globeMap, globeSteps } from '../src/tuner/camera/globeMap.ts';
import { paint, Painter, pixelOf, wayAt, type View } from '../src/tuner/system/draw.ts';
import { BIOMES, biomeAt, biomeShares, dryMonths, landStands, latOf, legendOf, lonOf, madeOf, paintOf, readout, rowsOf, STEPS, viewOf, wayOf } from '../src/tuner/system/made.ts';

/** Small maps: what is tested is how they are made, not how fine. */
const SIZE = 24;
/** A world with plates (the 3D one) and one without (one crust, flooded by lava now and then). */
const [PLATES, LID] = [3000, 6];

describe('the star system viewer', () => {
  it("shows the map the game makes, and what it was made of", () => {
    for (const seed of [PLATES, LID]) {
      const env = seededPlanet(seed);
      const system = starSystem(env, seed);
      const { map, steps } = globeSteps(env, seed, system.planet, system.star.age, SIZE);
      expect(map.cells).toEqual(globeMap(env, seed, system.planet, system.star.age, SIZE).cells);
      // Its heights over the sea are those before it, less its level, raised only where its rivers' rock settled in its hollows (water.ts) and by
      // its loess (marks.ts).
      for (let c = 0; c < steps.raw.length; c++) {
        const was = steps.raw[c]! - steps.level;
        expect(Math.abs(map.cells[c * CHANNELS]! - Math.max(was, steps.water.ground[c]!) - steps.marks.loess[c]!), String(c)).toBeLessThanOrEqual(1.01);
        if (steps.water.ground[c]! > was + 0.51) expect(steps.water.lake[c], String(c)).toBeGreaterThanOrEqual(0);
      }
      // Plates only where its crust moves in them; what they make only where they push or part.
      expect(steps.plates.length > 0, String(seed)).toBe(system.planet.regime === 'plates');
      for (let c = 0; c < steps.meet.length; c++) if (steps.meet[c]) expect(Math.abs(steps.push[c]!)).toBeGreaterThan(0.05);
      // Its volcanoes in chains, each older than the one before it.
      const vs = steps.volcanoes;
      for (let i = 1; i < vs.length; i++) if (vs[i]!.chain >= 0 && vs[i]!.chain === vs[i - 1]!.chain) expect(vs[i]!.age).toBeGreaterThan(vs[i - 1]!.age);
    }
    expect(seededPlanet(PLATES).biome).toBeDefined();
    expect(starSystem(seededPlanet(PLATES), PLATES).planet.regime).toBe('plates');
    expect(starSystem(seededPlanet(LID), LID).planet.regime).not.toBe('plates');
  });

  it('says how far its rain and its rivers have worn its land down towards its sea, its relief drawn as its plates made it', () => {
    const [worn, lid] = [madeOf(PLATES, SIZE), madeOf(LID, SIZE)];
    const { now, before } = landStands(worn);
    expect(before).toBeGreaterThan(1.25 * now);
    expect(rowsOf(worn, 'sea').find((r) => r.label === 'Its land')?.value).toContain(`worn down from ${Math.round(before).toLocaleString('en')} m`);
    // (One crust: nothing of it.)
    expect(landStands(lid).now).toBeLessThan(1.1 * landStands(lid).before + 60);
    expect(lid.steps.worn.some((v) => v > 0)).toBe(false);
    // A place: how high it stood before its sea, how much was worn off it.
    let most = 0;
    for (let c = 0; c < worn.steps.worn.length; c++) if (worn.steps.worn[c]! > worn.steps.worn[most]!) most = c;
    const rows = readout(worn, worn.ways[most]!);
    expect(rows.find((r) => r.label === 'Its rain and rivers')?.value).toBe(`wore ${Math.round(worn.steps.worn[most]!).toLocaleString('en')} m off`);
    expect(rows.find((r) => r.label === 'Before the sea')?.value).toBe(`${Math.round(worn.steps.asMade[most]!).toLocaleString('en')} m`);
  });

  it("lays its map flat or on a globe, and finds each pixel's way back", () => {
    const views: View[] = [
      { kind: 'flat', lon: 40 },
      { kind: 'globe', lat: -30, lon: 120 },
      { kind: 'globe', lat: 55, lon: -10, zoom: 40 },
    ];
    for (const view of views)
      for (const [x, y] of [
        [200, 200],
        [256, 128],
        [300, 230],
      ] as const) {
        const d = wayAt(view, x, y, 512, view.kind === 'flat' ? 256 : 512)!;
        expect(Math.hypot(...d)).toBeCloseTo(1, 9);
        const back = pixelOf(view, d, 512, view.kind === 'flat' ? 256 : 512)!;
        expect(back[0]).toBeCloseTo(x, 6);
        expect(back[1]).toBeCloseTo(y, 6);
      }
    // Latitudes and longitudes, east the map's own (globeMap.ts: cross(up, d)).
    const d = wayOf(20, 70);
    expect(latOf(d)).toBeCloseTo(20, 9);
    expect(lonOf(d)).toBeCloseTo(70, 9);
    const east = wayOf(0, 1);
    const at = wayOf(0, 0);
    // (a degree further east goes along cross(up, d): (d.z, 0, -d.x).)
    expect(east[0] * at[2] - east[2] * at[0]).toBeGreaterThan(0);
    // Off the globe, nothing.
    expect(wayAt({ kind: 'globe', lat: 0, lon: 0 }, 2, 2, 512, 512)).toBeNull();
  });

  it("names the quick biomes by the warmth, the rain and its climate (Köppen's thresholds), as the 3D planet draws them", () => {
    // (Its climate there: half its year's swing, what its rain's season adds to its dry edge, its driest moment, its belts' rain.)
    expect(biomeAt(-200, 15, 1, [4, 0.14, 0.2, 1])).toBe('sea');
    expect(biomeAt(-200, -20, 0.2, [3, 0.14, 0.3, 0.2])).toBe('sea ice');
    expect(biomeAt(300, -30, 0.2, [10, 0.14, 0.3, 0.2])).toBe('ice');
    expect(biomeAt(300, 26, 2.5, [1, 0.14, 0.2, 2.5])).toBe('jungle');
    // (Tropical, but dry for a long season.)
    expect(biomeAt(300, 24, 1.2, [2, 0.28, 0.02, 1.2])).toBe('savanna');
    expect(biomeAt(300, 24, 0.1, [6, 0.14, 0.1, 0.3])).toBe('desert');
    expect(biomeAt(300, 24, 0.45, [6, 0.14, 0.1, 0.5])).toBe('savanna');
    expect(biomeAt(300, 10, 1.2, [10, 0.14, 0.6, 1])).toBe('woods');
    expect(biomeAt(300, -4, 0.6, [16, 0.2, 0.5, 0.6])).toBe('taiga');
    expect(biomeAt(300, 10, 0.3, [10, 0.14, 0.5, 0.4])).toBe('steppe');
    expect(biomeAt(300, 10, 0.5, [10, 0.14, 0.5, 0.5])).toBe('meadows');
    expect(biomeAt(300, -8, 0.3, [14, 0.1, 0.4, 0.3])).toBe('tundra');
    // The same rain: a desert in the heat, woods in the cool (Köppen's dry edge, 20 mm a degree).
    expect(biomeAt(300, 25, 0.3, [3, 0.14, 0.2, 0.3])).toBe('desert');
    expect(biomeAt(300, 0, 0.3, [12, 0.14, 0.3, 0.3])).toBe('woods');
  });

  it('tells its inner heat as its map counts its volcanoes by: a giant’s moon’s tides in it', () => {
    // (Seed 114: a living moon with plates, kneaded by its giant; the plates' own seed has no giant.)
    const moon = madeOf(114, 16);
    const row = rowsOf(moon, 'plates').find((r) => r.label === 'Its inner heat')!;
    const heat = (tides: number) => innerHeat(moon.body.gravity, moon.system.star.age, tides) / EARTH_HEAT;
    expect(row.value).toContain(`× ${heat(tidalHeat(moon.env, 114)).toFixed(2)} Earth’s`);
    expect(row.value).toContain('its giant’s tides');
    expect(heat(tidalHeat(moon.env, 114))).toBeGreaterThan(heat(0) + 1);
    expect(rowsOf(madeOf(PLATES, 16), 'plates').find((r) => r.label === 'Its inner heat')!.value).not.toContain('tides');
  });

  it('puts every step in words and colours', () => {
    for (const seed of [PLATES, LID]) {
      const made = madeOf(seed, SIZE);
      for (const step of STEPS) {
        expect(step.how.length, step.id).toBeGreaterThan(80);
        for (const row of rowsOf(made, step.id)) expect(`${row.label}: ${row.value}`, `${seed} ${step.id}`).not.toMatch(/NaN|undefined|Infinity/);
        legendOf(made, step.id);
        if (step.id === 'system' || step.id === 'body') continue;
        const [w, h] = [64, 32];
        const data = new Uint8ClampedArray(w * h * 4);
        paint(data, w, h, { kind: 'flat', lon: 0 }, paintOf(made, step.id));
        for (let o = 0; o < data.length; o += 4) expect(data[o + 3]).toBe(255);
        // (Made a few rows at a time, the page's beats between, the same picture: a globe's too, its line drawn once all its rows are there.)
        const globe: View = { kind: 'globe', lat: 20, lon: 40, zoom: 1.5 };
        const [whole, sliced] = [new Uint8ClampedArray(w * w * 4), new Uint8ClampedArray(w * w * 4)];
        paint(whole, w, w, globe, paintOf(made, step.id));
        const painter = new Painter(sliced, w, w, globe, paintOf(made, step.id));
        let beats = 0;
        while (!painter.rows(-Infinity)) beats++;
        expect(beats, step.id).toBeGreaterThan(2);
        expect(Array.from(sliced), step.id).toEqual(Array.from(whole));
      }
      for (const row of readout(made, viewOf(made).up)) expect(row.value, row.label).not.toMatch(/NaN|undefined/);
      // The biomes' shares, of its land and of its sea, add up.
      const shares = biomeShares(made);
      const land = BIOMES.filter((b) => b !== 'sea' && b !== 'sea ice').reduce((s, b) => s + shares[b], 0);
      expect(land).toBeCloseTo(1, 6);
      // How much of its land has a dry season: some, never all of it (the Earth's, 45 %).
      expect(dryMonths(made)).toBeGreaterThan(0.1);
      expect(dryMonths(made)).toBeLessThan(0.9);
      expect(rowsOf(made, 'rain').find((r) => r.label === 'Its dry seasons')?.value).toContain(`${Math.round(100 * dryMonths(made))} %`);
      // Its gate: where it stands, and why there.
      expect(made.place.above).toBeGreaterThan(0);
      const gate = rowsOf(made, 'gate');
      for (const label of ['Where', 'Biome', 'People there', 'Water', 'Where it could stand']) expect(gate.some((r) => r.label === label), label).toBe(true);
    }
  });
});
