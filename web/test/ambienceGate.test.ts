// The gate in its place (lib/ambience/gate.ts; docs/SOUND_PLAN.md, phase 5): what the place does to the gate's own
// sounds, what the gate does to the place (the hush, the startle, the kawoosh), the ducking.
import { ATMOSPHERE_PRESETS, deriveEnvironment, windSpeed, type Biome, type Environment, type GatePhase, type GateState, type Weather } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { DUCK, HUSH_BACK, alarmSounds, gateEvents, gatePlaceOf, gusts, hushOf, kawooshHits, startleHits, stirring } from '../src/lib/ambience/gate.ts';
import { lifeBeds, lifeHits, type Conditions } from '../src/lib/ambience/score.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';
import { WHEN } from '../src/lib/vortex.ts';

const world = (biome: Biome, variant?: string, seed = 4242, patch: Partial<Environment> = {}, earth = false) => {
  const env = { ...deriveEnvironment(seed), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome, ...(variant ? { variant } : {}), ...patch } as Environment;
  return soundWorld(env, seed, earth);
};
const gate = (phase: GatePhase, since = 0, patch: Partial<GateState> = {}): GateState => ({
  planetId: 1, phase, direction: phase === 'idle' ? null : 'outbound', since, until: null, timeoutAt: null, dialed: [], chevrons: 0, litAt: null, peer: null,
  ring: { from: 0, to: 0, startedAt: 0, durationMs: 0 }, iris: null, queued: [], auto: false, autoAt: null, aborting: false, ...patch,
});
const CALM: Weather = {
  kind: 'clear', cover: 0, rain: 0, snow: 0, fog: 0, dust: 0, ash: 0, wind: 0.1, dark: 0, lightning: 0, liquid: 'water', sleet: 0, hail: 0,
  temperature: 22, eclipse: 0, front: null, layers: { high: 0, mid: 0, low: 0, convective: 0 }, anvil: 0, power: 1,
};
const when = (sun: number, rest: Partial<Conditions> = {}): Conditions => {
  const speed = windSpeed(CALM.wind);
  return { weather: CALM, lightning: 0, snowCover: 0, wet: 0, puddles: 0, speed: 343, wind: { mean: speed, speed, gust: 1, direction: 0 }, windAhead: speed, windPast: speed, change: { now: 0, soon: 0, upwind: 0, downwind: 0 }, sun, rising: true, season: 'spring', aurora: 0, hush: 0, farStorm: 0, rainSwing: 1, ...rest };
};

describe('the place on the gate', () => {
  it("rings the gate's sounds in a cave and the SGC's room, softly in the open, muffles them under the sea", () => {
    const forest = gatePlaceOf(world('forest', 'mixed'));
    const room = gatePlaceOf(world('plains', undefined, 1, {}, true));
    const cave = gatePlaceOf(world('cavern', 'dark'));
    const sea = gatePlaceOf(world('undersea', 'coral'));
    expect(forest.send).toBeLessThan(room.send);
    expect(room.send).toBeGreaterThan(0.5);
    expect(cave.send).toBeGreaterThan(forest.send);
    expect(cave.decay).toBeGreaterThan(forest.decay);
    expect(forest).toMatchObject({ level: 1, cutoff: 20000 });
    expect(sea.cutoff).toBe(700);
  });

  it('carries them as the air does every sound: far fainter and dull in a thin one, a little louder in a thick one, none without', () => {
    const thin = gatePlaceOf(world('rocky', undefined, 4242, { atmosphere: ATMOSPHERE_PRESETS.mars.atmosphere }));
    // A Mars: about 20 dB down (as measured there), the highs gone within metres.
    expect(20 * Math.log10(thin.level)).toBeGreaterThan(-25);
    expect(20 * Math.log10(thin.level)).toBeLessThan(-18);
    expect(thin.cutoff).toBeLessThan(1200);
    const thick = gatePlaceOf(world('rocky', undefined, 4242, { atmosphere: ATMOSPHERE_PRESETS.titan.atmosphere }));
    expect(thick.level).toBeGreaterThan(1);
    expect(thick.level).toBeLessThanOrEqual(1.3);
    const none = gatePlaceOf(world('rocky', undefined, 4242, { atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }));
    expect(none.level).toBe(0);
    // An airless world's cave is as silent; the SGC's room has Earth's air.
    expect(gatePlaceOf(world('cavern', 'dark', 4242, { atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere })).level).toBe(0);
    expect(gatePlaceOf(world('plains', undefined, 1, { atmosphere: ATMOSPHERE_PRESETS.airless.atmosphere }, true)).level).toBe(1);
  });
});

describe('the gate on the place', () => {
  it('stirs from its first chevron (or its ring rolling, a link coming in), not from the first DHD presses', () => {
    expect(stirring(null)).toBe(false);
    expect(stirring(gate('idle'))).toBe(false);
    expect(stirring(gate('dialing'))).toBe(false);
    expect(stirring(gate('dialing', 0, { chevrons: 1 }))).toBe(true);
    expect(stirring(gate('encoding'))).toBe(true);
    expect(stirring(gate('dialing', 0, { direction: 'inbound', chevrons: 2 }))).toBe(true);
    for (const phase of ['locked', 'opening', 'open', 'closing', 'failing', 'resetting'] as const) expect(stirring(gate(phase)), phase).toBe(true);
  });

  it('hushes the wildlife while it stirs, back over a minute or two once idle: the same for every player', () => {
    expect(hushOf(gate('open', 1000), 50_000)).toBe(1);
    const idle = gate('idle', 1_000_000);
    expect(hushOf(idle, 1_000_000)).toBe(1);
    expect(hushOf(idle, 1_000_000 + HUSH_BACK[0])).toBe(1);
    expect(hushOf(idle, 1_000_000 + (HUSH_BACK[0] + HUSH_BACK[1]) / 2)).toBeCloseTo(0.5, 9);
    expect(hushOf(idle, 1_000_000 + HUSH_BACK[1])).toBe(0);
    expect(hushOf(null, 5)).toBe(0);
    // Hushed, life falls silent: no chorus, no phrase.
    const jungle = world('jungle', 'lowland', 3);
    const night = when(-20);
    expect(lifeBeds(jungle, night).length).toBeGreaterThan(0);
    expect(lifeBeds(jungle, { ...night, hush: 1 })).toEqual([]);
    expect(lifeHits(jungle, when(2), 0, 600_000).length).toBeGreaterThan(0);
    expect(lifeHits(jungle, { ...when(2), hush: 1 }, 0, 600_000)).toEqual([]);
  });

  it('startles the wildlife at its first stir, and is the kawoosh as it opens', () => {
    expect(gateEvents(gate('idle'), gate('dialing', 0, { chevrons: 1 }))).toEqual(['startle']);
    expect(gateEvents(gate('dialing'), gate('dialing', 0, { chevrons: 0 }))).toEqual([]);
    expect(gateEvents(gate('locked'), gate('opening'))).toEqual(['kawoosh']);
    expect(gateEvents(gate('opening'), gate('open'))).toEqual([]);
    // Nothing comes through a shut iris, so no gust either.
    expect(gusts(gate('opening'))).toBe(true);
    expect(gusts(gate('opening', 0, { iris: { closed: true, movingUntil: null } }))).toBe(false);
    expect(gateEvents(gate('open'), gate('idle'))).toEqual([]);
    // Only a change seen happen: not a gate found stirring as the page opens, nor another planet's on arriving.
    expect(gateEvents(null, gate('opening'))).toEqual([]);
    expect(gateEvents(gate('idle'), gate('opening', 0, { planetId: 2 }))).toEqual([]);
  });

  it("startles birds into a flurry of wings and alarm calls; nothing flies up under the sea, in a cave or on an alien world", () => {
    const hits = startleHits(world('forest', 'mixed', 7), 10_000);
    const wings = hits.filter((h) => h.voice === 'strike');
    const calls = hits.filter((h) => h.voice === 'song');
    expect(wings.length).toBeGreaterThanOrEqual(3);
    expect(calls.length).toBeGreaterThanOrEqual(2);
    for (const h of hits) {
      expect(h.at).toBeGreaterThanOrEqual(10_000);
      expect(h.at).toBeLessThan(11_600);
    }
    expect(new Set(hits.map((h) => h.id)).size).toBe(hits.length);
    expect(startleHits(world('undersea', 'coral'), 10_000)).toEqual([]);
    expect(startleHits(world('cavern', 'fungi'), 10_000)).toEqual([]);
    expect(startleHits(world('fungal', 'columns'), 10_000)).toEqual([]);
  });

  it("gusts from the gate as it opens, stirring what is round it; under the sea a thump and a rush of bubbles", () => {
    const forest = kawooshHits(world('forest', 'mixed'), 5_000);
    expect(forest).toHaveLength(1);
    const gust = forest[0]!;
    // (As the vortex bursts out: lib/vortex.ts.)
    expect(gust.at).toBe(5_000 + WHEN.burst + 260);
    expect(gust.voice === 'strike' && gust.strike.bursts.length).toBe(2);
    const desert = kawooshHits(world('desert', 'erg'), 5_000)[0]!;
    expect(desert.voice === 'strike' && desert.strike.bursts.some((b) => b.band >= 5000)).toBe(true);
    const sea = kawooshHits(world('undersea', 'coral'), 5_000)[0]!;
    expect(sea.voice === 'strike' && sea.strike.partials[0]!.from).toBeLessThan(60);
  });
});

describe('the ducking', () => {
  it("dips the soundscape under the SGC's alarms (on Earth), and a moment under the kawoosh", () => {
    expect(DUCK.alarm).toBeGreaterThan(0.5);
    expect(DUCK.alarm).toBeLessThan(0.75);
    expect(alarmSounds(gate('dialing', 0, { direction: 'inbound', chevrons: 2 }), true)).toBe(true);
    expect(alarmSounds(gate('dialing', 0, { dialed: [3] }), true)).toBe(true);
    expect(alarmSounds(gate('idle'), true)).toBe(false);
    expect(alarmSounds(gate('dialing', 0, { direction: 'inbound', chevrons: 2 }), false)).toBe(false);
    expect(DUCK.kawoosh).toBeLessThan(DUCK.alarm);
  });
});
