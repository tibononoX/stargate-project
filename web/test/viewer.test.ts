import { EARTH_ENVIRONMENT, deriveEnvironment, skyClock, type Environment } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { planetGiant } from '@stargate/shared';
import { changedControls, controlValues, decodeShort, decodeView, earthOrNot, encodeShort, encodeView, giantFor, hourAndDay, presetName, readPresets, savePreset, timeAt, withGiant } from '../src/viewer/conditions.ts';

// Seed 42's world is tidally locked (shared system.ts): the viewer's clock is tried on it turning, and locked below.
const seeded = deriveEnvironment(42, { front: 'red', mid: 'green', sky: 'blue' });
const env = { ...seeded, day: (({ locked: _locked, ...day }) => day)(seeded.day) };

describe('the scene viewer (web/viewer.html)', () => {
  it('picks the moment of the planet hour asked for, today or days away', () => {
    const now = 1_800_000_000_000;
    for (const hour of [0, 6.5, 12, 21.25]) expect(skyClock(env, 42, timeAt(env, hour, 0, now)).hour).toBeCloseTo(hour, 6);
    const dayMs = env.day.minutes * 60_000;
    expect(timeAt(env, 12, 3, now) - timeAt(env, 12, 0, now)).toBeCloseTo(3 * dayMs, 3);
  });

  it("carries a tidally locked world's place in a short link", () => {
    const locked = { ...env, day: { ...env.day, locked: -93.4 } };
    const view = { planetId: null, seed: 42, at: 1_800_000_000_000, weather: '', open: false, chevrons: 0, frame: 'Desktop 1920 × 1080', giant: { mode: 'seed' as const }, env: locked };
    const day = decodeShort(encodeShort(view, ['Desktop 1920 × 1080']), ['Desktop 1920 × 1080'])!.env!.day;
    expect(day.locked).toBe(-93.4);
    expect(day.latitude).toBeCloseTo(locked.day.latitude, 6);
    expect(decodeShort(encodeShort({ ...view, env }, ['Desktop 1920 × 1080']), ['Desktop 1920 × 1080'])!.env!.day.locked).toBeUndefined();
  });

  it("forces a gas giant: the seed's, none, or one of a kind placed by hand", () => {
    expect(giantFor({ mode: 'seed' })).toBeUndefined();
    expect(giantFor({ mode: 'none' })).toBeNull();
    const g = giantFor({ mode: 'kind', kind: 'saturnian', size: 400, altitude: 20, across: 0.2, tilt: -10 })!;
    expect(g.kind).toBe('saturnian');
    expect(g.rings).not.toBeNull();
    expect([g.size, g.altitude, g.across, g.tilt, g.orbit]).toEqual([400, 20, 0.2, -10, 'very close']);
    expect(g.motion).toEqual({ kind: 'locked', sway: 0, phase: 0 });
  });

  it('makes the giant the full planet editor would for this planet, with its colour, storm and rings', () => {
    const choice = { mode: 'kind' as const, kind: 'jovian' as const, size: 200, altitude: 30, across: 0.1, tilt: 5 };
    const plain = giantFor(choice, 77, env)!;
    const editor = planetGiant(77, { ...env, world: 'chosen', giant: { kind: 'jovian', size: 200, tilt: 5 } })!;
    expect(plain.bands).toEqual(editor.bands);
    const dressed = giantFor({ ...choice, color: '#3366cc', storm: false, rings: { material: 'metallic', width: 0.8, open: 0.3 } }, 77, env)!;
    expect(dressed.spot).toBeNull();
    expect(dressed.bands).not.toEqual(plain.bands);
    expect(dressed.rings!.material).toBe('metallic');
    expect(dressed.rings!.open).toBe(0.3);
    expect(dressed.rings!.outer - dressed.rings!.inner).toBeCloseTo(0.8, 3);
    expect(giantFor({ ...choice, rings: 'none' }, 77, env)!.rings).toBeNull();
    // Sizes past the editor's limits are kept within them.
    expect(giantFor({ ...choice, size: 900 }, 77, env)!.size).toBe(620);
  });
});

describe('the scene viewer share link', () => {
  it('carries a view whole through a link, and refuses what is not one', () => {
    const view = { planetId: 6, seed: 170579, env, at: 1_800_000_123_456, weather: 'fog', giant: { mode: 'kind' as const, kind: 'saturnian' as const, size: 300, altitude: 25, across: -0.3, tilt: 12 }, open: true, chevrons: 7, frame: 'Desktop 1920 × 1080' };
    const text = encodeView(view);
    expect(text).toMatch(/^[A-Za-z0-9_-]+$/);
    expect(decodeView(text)).toEqual(view);
    expect(decodeView('not-a-view')).toBeNull();
    expect(decodeView(encodeView({ ...view, env: {} as never }))).toBeNull();
    // Anyone can write a link: out-of-range or unknown parts are refused.
    expect(decodeView(encodeView({ ...view, weather: '<script>' }))).toBeNull();
    expect(decodeView(encodeView({ ...view, chevrons: 99 }))).toBeNull();
    expect(decodeView(encodeView({ ...view, giant: { ...view.giant, kind: 'brown' as never } }))).toBeNull();
    expect(decodeView(encodeView({ ...view, env: { ...env, atmosphere: { ...env.atmosphere, pressure: -5 } } }))).toBeNull();
  });

  it('opens on the same moment, whenever the link is opened', () => {
    const at = 1_800_000_123_456;
    for (const later of [0, 3_600_000, 86_400_000 * 5]) {
      const { hour, days } = hourAndDay(env, at, at + later);
      expect(timeAt(env, hour, days, at + later)).toBeCloseTo(at, -1);
    }
  });
});

describe('the scene viewer short link', () => {
  const FRAMES = ['Desktop 1920 × 1080', 'Phone 390 × 844'];
  const base = { planetId: 6, seed: 170579, at: 1_800_000_123_456, weather: 'fog', giant: { mode: 'seed' as const }, open: false, chevrons: 4, frame: 'Phone 390 × 844' };

  it('is short when the conditions are the planet own: only the planet, moment and choices', () => {
    const text = encodeShort({ ...base, env: null }, FRAMES);
    expect(text.length).toBeLessThan(40);
    expect(text).toMatch(/^[0-9a-z_.-]+$/);
    expect(decodeShort(text, FRAMES)).toEqual({ ...base, env: null });
  });

  it('carries edited conditions and a placed giant, rounded', () => {
    const giant = { mode: 'kind' as const, kind: 'saturnian' as const, size: 300, altitude: 25.5, across: -0.3, tilt: 12 };
    const text = encodeShort({ ...base, env, giant, open: true, chevrons: 7 }, FRAMES);
    expect(text.length).toBeLessThan(220);
    const back = decodeShort(text, FRAMES)!;
    expect(back.giant).toEqual(giant);
    expect(back.open).toBe(true);
    expect(back.env!.biome).toBe(env.biome);
    expect(back.env!.atmosphere.pressure).toBeCloseTo(env.atmosphere.pressure, 2);
    expect(back.env!.day.latitude).toBeCloseTo(env.day.latitude, 1);
    expect(back.env!.star.temperature).toBe(Math.round(env.star.temperature));
  });

  it("carries the biome's look or season and the giant's parts, and still opens the older links", () => {
    const giant = { mode: 'kind' as const, kind: 'saturnian' as const, size: 300, altitude: 25, across: -0.3, tilt: 12, color: '#aa5500', storm: true, rings: { material: 'rocky' as const, width: 1.2, open: 0.25 } };
    const seasonal = { ...env, biome: 'forest' as const, variant: 'autumn' };
    const text = encodeShort({ ...base, env: seasonal, giant }, FRAMES);
    const back = decodeShort(text, FRAMES)!;
    expect(back.giant).toEqual(giant);
    expect(back.env!.variant).toBe('autumn');
    // A year set by hand rides along.
    const yearly = decodeShort(encodeShort({ ...base, env: { ...env, year: { hours: 37.5, tilt: 23.4, offset: 0.25 } }, giant }, FRAMES), FRAMES)!;
    expect(yearly.env!.year).toEqual({ hours: 37.5, tilt: 23.4, offset: 0.25 });
    // So does a planet's size set by hand, with or without a year.
    const sized = decodeShort(encodeShort({ ...base, env: { ...env, body: { radius: 0.42 } }, giant }, FRAMES), FRAMES)!;
    expect(sized.env!.body).toEqual({ radius: 0.42 });
    expect(sized.env!.year).toBeUndefined();
    expect(decodeShort(encodeShort({ ...base, env: { ...env, year: { hours: 37.5, tilt: 23.4, offset: 0.25 }, body: { radius: 1.7 } }, giant }, FRAMES), FRAMES)!.env!.body).toEqual({ radius: 1.7 });
    // So do the stars set by hand (an admin's star system), with or without a size, and only what was chosen.
    for (const stars of [
      { layout: 'single' as const, stars: [{ kind: 'main' as const, temperature: 5780 }] },
      { layout: 'wide pair' as const, stars: [{ kind: 'main' as const, temperature: 3100 }, { kind: 'black hole' as const, disc: true }], separation: 120 },
      { layout: 'triple' as const, stars: [{ kind: 'pulsar' as const }, { kind: 'white dwarf' as const }, { kind: 'black hole' as const, disc: false }], separation: 0.05 },
    ]) {
      expect(decodeShort(encodeShort({ ...base, env: { ...env, stars }, giant }, FRAMES), FRAMES)!.env!.stars).toEqual(stars);
      const both = decodeShort(encodeShort({ ...base, env: { ...env, stars, body: { radius: 0.8 } }, giant }, FRAMES), FRAMES)!.env!;
      expect([both.stars, both.body]).toEqual([stars, { radius: 0.8 }]);
    }
    expect(decodeShort(encodeShort({ ...base, env: { ...env, body: { radius: 0.42 } }, giant }, FRAMES), FRAMES)!.env!.stars).toBeUndefined();
    expect(decodeShort(`${encodeShort({ ...base, env: { ...env, body: { radius: 0.42 } }, giant }, FRAMES)}_9.0`, FRAMES)).toBeNull();
    expect(decodeShort(`${encodeShort({ ...base, env: { ...env, body: { radius: 0.42 } }, giant }, FRAMES)}_0.0-zz.4-d`, FRAMES)).toBeNull();
    for (const rings of ['none' as const, {}, { open: 0.1 }]) expect(decodeShort(encodeShort({ ...base, env: null, giant: { ...giant, rings } }, FRAMES), FRAMES)!.giant).toEqual({ ...giant, rings });
    // An older link: no look, no parts.
    const old = encodeShort({ ...base, env, giant: { mode: 'kind', kind: 'ice', size: 100, altitude: 10, across: 0, tilt: 0 } }, FRAMES).replace(/(_x){4}$/, '');
    expect(decodeShort(old, FRAMES)!.env!.variant).toBeUndefined();
    // Parts out of the editor's range are refused.
    expect(decodeShort(encodeShort({ ...base, env: null, giant: { ...giant, rings: { width: 9 } } }, FRAMES), FRAMES)).toBeNull();
    expect(decodeShort(encodeShort({ ...base, env: null, giant: { ...giant, color: 'red' } }, FRAMES), FRAMES)).toBeNull();
    expect(decodeView(encodeView({ planetId: null, seed: 5, env, at: 0, weather: '', giant: { ...giant, storm: 'yes' as never }, open: true, chevrons: 7, frame: 'x' }))).toBeNull();
  });

  it('refuses what is not one of its links', () => {
    // Puddles set by hand ride along (before the edited conditions); out of range, the link is refused.
    const water = { puddles: 0.62, flood: 0.15, rain: 0.8 };
    const wet = encodeShort({ ...base, env: null, water }, FRAMES);
    expect(wet).toContain('_w_0.62_0.15_0.8');
    expect(decodeShort(wet, FRAMES)).toEqual({ ...base, env: null, water });
    expect(decodeShort(`${encodeShort({ ...base, env: null }, FRAMES)}_w_2_0_0`, FRAMES)).toBeNull();
    expect(decodeShort('2_6_1_1_0_o_0_s', FRAMES)).toBeNull();
    expect(decodeShort('1_6_3nm0_1dkx0g_99_o_0_s', FRAMES)).toBeNull();
    expect(decodeShort('1_6_3nm0_1dkx0g_0_9_0_s', FRAMES)).toBeNull();
    expect(decodeShort('1_6_3nm0_1dkx0g_0_o_0_s_e_1_2', FRAMES)).toBeNull();
  });
});

describe('the scene viewer presets', () => {
  const valid = (v: unknown): v is { n: number } => typeof (v as { n?: unknown })?.n === 'number';

  it('keeps named sets of settings, a name used again replaced, by name', () => {
    let list = savePreset([], '  Lava   at night ', { n: 1 }, 5);
    list = savePreset(list, 'Autumn', { n: 2 }, 6);
    list = savePreset(list, 'Lava at night', { n: 3 }, 7);
    expect(list.map((p) => [p.name, p.settings.n])).toEqual([['Autumn', 2], ['Lava at night', 3]]);
    expect(savePreset(list, '   ', { n: 9 })).toBe(list);
    expect(presetName('x'.repeat(60))).toHaveLength(40);
    expect(readPresets(JSON.stringify(list), valid)).toEqual(list);
  });

  it("reads back only what is one of its presets (anything can be in the browser's storage)", () => {
    expect(readPresets(null, valid)).toEqual([]);
    expect(readPresets('not json', valid)).toEqual([]);
    expect(readPresets('{"name":"a"}', valid)).toEqual([]);
    expect(readPresets(JSON.stringify([{ name: 'ok', settings: { n: 1 }, saved: 3 }, { name: '', settings: { n: 1 } }, { name: 'bad', settings: { n: 'x' } }, null, 7]), valid)).toEqual([{ name: 'ok', settings: { n: 1 }, saved: 3 }]);
  });

  it('finds the controls changed since a preset was saved, and only those', () => {
    const view = { planetId: null, seed: 5, live: false, weather: '', giant: { mode: 'seed' as const }, open: true, chevrons: 7, frame: 'Desktop', water: { on: false, puddles: 0.5, flood: 0, rain: 0.5 }, gl: null };
    const picked = { hour: 21, days: 0 };
    const saved = controlValues(view, env, picked);
    expect(changedControls(controlValues(view, env, picked), saved).size).toBe(0);
    const edited = { ...env, atmosphere: { ...env.atmosphere, haze: env.atmosphere.haze + 0.2, gases: { ...env.atmosphere.gases, co2: env.atmosphere.gases.co2 + 0.1 } } };
    expect([...changedControls(controlValues(view, edited, picked), saved)].sort()).toEqual(['gas:co2', 'haze']);
    const placed = { ...view, giant: { mode: 'kind' as const, kind: 'ice' as const, size: 100, altitude: 10, across: 0, tilt: 0, rings: 'none' as const }, live: true };
    expect([...changedControls(controlValues(placed, env, picked), saved)].sort()).toEqual(['days', 'giant', 'giantAcross', 'giantAltitude', 'giantSize', 'giantTilt', 'hour', 'live', 'rings']);
    // Sliders moved by hand but kept off (the weather's own puddles) are not changes.
    expect(changedControls(controlValues({ ...view, water: { ...view.water, flood: 0.9 } }, env, picked), saved).size).toBe(0);
  });
});

describe("the viewer's giant in the star system", () => {
  it('makes the gate world a moon of the giant chosen, or of none', async () => {
    const { seededPlanet, starSystem } = await import('@stargate/shared');
    const { withGiant } = await import('../src/viewer/conditions.ts');
    const env = seededPlanet(3);
    expect(withGiant(env, { mode: 'seed' })).toBe(env);
    const ringed = starSystem(withGiant(env, { mode: 'kind', kind: 'saturnian', size: 200, altitude: 20, across: 0, tilt: 0 }), 3);
    expect(ringed.giant?.kind).toBe('saturnian');
    expect(ringed.planets.find((p) => p.gate)?.kind).toBe('gas giant');
    const none = starSystem(withGiant(env, { mode: 'none' }), 3);
    expect(none.giant).toBeNull();
    expect(none.planets.find((p) => p.gate)?.kind).toBe('rocky');
  });
});

describe('Earth in the viewer', () => {
  const FRAMES = ['Desktop 1920 × 1080'];
  const view = { planetId: 1, seed: 1, at: 1_796_500_000_000, weather: '', giant: { mode: 'seed' as const }, open: false, chevrons: 0, frame: FRAMES[0]! };

  it('is the real one, in a link too, while its Sun, its Moon, its day and its year are its own', () => {
    expect(decodeShort(encodeShort({ ...view, env: EARTH_ENVIRONMENT }, FRAMES), FRAMES)!.env).toEqual(EARTH_ENVIRONMENT);
    // Its land, its air and where its gate stands may be changed.
    const elsewhere = { ...EARTH_ENVIRONMENT, biome: 'desert' as const, day: { ...EARTH_ENVIRONMENT.day, latitude: -33.9 } };
    expect(earthOrNot(elsewhere)).toEqual(elsewhere);
    expect(decodeShort(encodeShort({ ...view, env: elsewhere }, FRAMES), FRAMES)!.env).toEqual(elsewhere);
    expect(withGiant(EARTH_ENVIRONMENT, { mode: 'none' })).toBe(EARTH_ENVIRONMENT);
  });

  it('is a world set by hand once any of those changes', () => {
    const { day, star, year } = EARTH_ENVIRONMENT;
    const changes: Partial<Environment>[] = [{ moons: 2 }, { day: { ...day, minutes: 30 } }, { day: { ...day, offset: 0.5 } }, { day: { ...day, locked: 40 } }, { star: { ...star, temperature: 4000 } }, { star: { ...star, insolation: 1.4 } }, { year: { ...year!, tilt: 60 } }, { body: { radius: 1.5 } }];
    for (const change of changes) {
      const env = { ...EARTH_ENVIRONMENT, ...change };
      expect(earthOrNot(env).world, JSON.stringify(change)).toBe('chosen');
      expect(decodeShort(encodeShort({ ...view, env: earthOrNot(env) }, FRAMES), FRAMES)!.env!.world).not.toBe('earth');
    }
    expect(withGiant(EARTH_ENVIRONMENT, { mode: 'kind', kind: 'jovian', size: 200, altitude: 30, across: 0, tilt: 0 }).world).toBe('chosen');
  });
});
