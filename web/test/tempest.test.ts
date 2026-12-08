// The violent worlds' storms (lib/ambience/tempest.ts): nothing of them on an ordinary world, whatever its weather; past any
// ordinary gale, a roar and a howl that follow every gust, blows as the gusts land, things flying and falling.
import { ATMOSPHERE_PRESETS, deriveEnvironment, seededRandom, squallsBetween, windAt, windSpeed, type Environment, type Weather } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { bedsOf, conditionsAt, furyOf, hitsBetween, rainInFury, seasOf, stormLoud, thunderstorm, sheetOf, tempestHits, thundersBetween, type Conditions } from '../src/lib/ambience/score.ts';
import { ONSLAUGHT_LANDS, SLAM_LANDS, TEMPEST_SECONDS, overGale, shaken, tempestEvent, tempestLevel, tempestLoop, type TempestEvent } from '../src/lib/ambience/tempest.ts';
import { underStorm } from '../src/lib/ambience/gate.ts';
import { CEILING_CURVE, roundOff } from '../src/lib/ambience/kit.ts';
import { howlAt } from '../src/lib/ambience/tempestVoices.ts';
import { rms } from '../src/lib/ambience/textures.ts';
import { heavier, thunderEnvelope } from '../src/lib/ambience/thunder.ts';
import { waterEvent } from '../src/lib/ambience/liquids.ts';
import { soundWorld } from '../src/lib/ambience/world.ts';

const SEED = 4242;
const NOW = 1_800_000_000_000;
const place = (biome: Environment['biome'], variant: string) => {
  const env = { ...deriveEnvironment(SEED), atmosphere: ATMOSPHERE_PRESETS.earth.atmosphere, biome, variant } as Environment;
  return { env, world: soundWorld(env, SEED) };
};
const JUNGLE = place('jungle', 'lowland');
const STORM: Weather = {
  kind: 'storm', cover: 1, rain: 1, snow: 0, fog: 0, dust: 0, ash: 0, wind: 1, dark: 1, lightning: 1, liquid: 'water', sleet: 0, hail: 0.5,
  temperature: 24, eclipse: 0, front: null, layers: { high: 1, mid: 1, low: 1, convective: 1 }, anvil: 0, power: 1,
};
const when = (power: number, at = NOW, { env, world } = JUNGLE): Conditions => conditionsAt(world, env, at, at, { weather: { ...STORM, power }, ground: { snow: 0, wet: 1, puddles: 0.8 } });
const bed = (c: Conditions, id: string, { world } = JUNGLE) => bedsOf(world, c).find((b) => b.id === id);

describe('how far past an ordinary storm one is', () => {
  it("is nothing on an ordinary world, at its very worst; all of it at the most violent one's", () => {
    // (The wind freshens by up to 15 % within a weather: shared windAt.)
    expect(furyOf(STORM, windSpeed(1, 1) * 1.15)).toEqual({ wind: 0, rain: 0, sky: 0 });
    const worst = furyOf({ ...STORM, power: 5 }, windSpeed(1, 5));
    expect(worst.wind).toBe(1);
    expect(worst.rain).toBeCloseTo(1, 1);
    expect(worst.sky).toBe(1);
    const twice = furyOf({ ...STORM, power: 2 }, windSpeed(1, 2));
    for (const part of ['wind', 'rain', 'sky'] as const) expect(twice[part], part).toBeLessThan(0.4);
    // A violent world's fair day is a fair day.
    expect(furyOf({ rain: 0, snow: 0, lightning: 0, power: 5 }, windSpeed(0.2, 5))).toEqual({ wind: 0, rain: 0, sky: 0 });
  });

  it("is a thunderstorm's own weight on any world (the owner's baseline), none of it in a plain rain", () => {
    const now = (weather: Partial<Weather>) => conditionsAt(JUNGLE.world, JUNGLE.env, NOW, NOW, { weather: { ...STORM, ...weather } });
    expect([thunderstorm(STORM), thunderstorm({ ...STORM, lightning: 0 }), thunderstorm({ rain: 0, snow: 0, lightning: 1 })]).toEqual([1, 0, 0]);
    const [storm, plain] = [now({}), now({ lightning: 0 })];
    const over = (id: string) => 20 * Math.log10(bed(storm, id)!.level / bed(plain, id)!.level);
    expect(over('rain')).toBeGreaterThan(8);
    expect(over('wind')).toBeGreaterThan(9);
    expect([bed(plain, 'rain')!.params.heavy, bed(plain, 'rain')!.params.deluge, bed(plain, 'growl')]).toEqual([0, 0, undefined]);
    expect(bed(storm, 'growl')!.level).toBeGreaterThan(0.1);
    // The gate is still heard: the storm gives way while it dials, not while a wormhole only stands open.
    const gate = (phase: string, chevrons = 3) => ({ phase, chevrons }) as never;
    expect([stormLoud(plain), stormLoud(storm)]).toEqual([0, 7]);
    expect(stormLoud(when(5))).toBeGreaterThan(9);
    expect(20 * Math.log10(underStorm(gate('dialing'), 7))).toBeCloseTo(-7, 9);
    for (const g of [null, gate('idle', 0), gate('open', 7)]) expect(underStorm(g, 11)).toBe(1);
    // Nothing of a storm ever clips.
    expect(Math.max(...CEILING_CURVE)).toBeLessThan(0.985);
    expect(CEILING_CURVE[2048 + 512]).toBeCloseTo(0.5, 6);
  });

  it('adds nothing of a violent one to an ordinary storm', () => {
    for (let t = 0; t < 120; t++) {
      const c = when(1, NOW + t * 1000);
      expect(bed(c, 'tempest')).toBeUndefined();
      expect(bed(c, 'hail')!.params.fierce).toBe(0);
    }
    expect(tempestHits(JUNGLE.env, JUNGLE.world, when(1), NOW, NOW + 600_000)).toEqual([]);
    expect(shaken(0, 100)).toBe(1);
  });
});

describe('a violent storm', () => {
  it('roars and howls with every gust and lull, over the rain in the gusts', () => {
    const levels = Array.from({ length: 180 }, (_, t) => bed(when(5, NOW + t * 1000), 'tempest')!.level).sort((a, b) => a - b);
    // (The owner, 2026-12-07: "the gusts need to be more obvious".)
    expect(20 * Math.log10(levels[170]! / levels[9]!)).toBeGreaterThan(14);
    const gust = Array.from({ length: 180 }, (_, t) => when(5, NOW + t * 1000)).reduce((a, b) => (b.wind.speed > a.wind.speed ? b : a));
    expect(bed(gust, 'tempest')!.level).toBeGreaterThan(bed(gust, 'rain')!.level);
    expect(bed(gust, 'growl')!.level).toBeGreaterThan(0.1);
    // Its trees too; and the howl climbs by an octave and more from a lull to a gust.
    expect(overGale(80)).toBeGreaterThan(overGale(30) + 7);
    expect(howlAt(60) / howlAt(32)).toBeGreaterThan(2);
    expect(tempestLevel(1, 1000)).toBeLessThan(1.5);
  });

  it('lands each strong gust as it rises, the same for everyone, windows of time joining', () => {
    const c = when(5);
    const all = tempestHits(JUNGLE.env, JUNGLE.world, c, NOW, NOW + 300_000);
    const parts = Array.from({ length: 100 }, (_, i) => tempestHits(JUNGLE.env, JUNGLE.world, c, NOW + i * 3000, NOW + (i + 1) * 3000)).flat();
    expect(parts.map((h) => h.id).sort()).toEqual(all.map((h) => h.id).sort());
    const slams = all.filter((h) => /^(slam|onslaught)/.test(h.id));
    expect(slams.length).toBeGreaterThan(24);
    // Heard coming for two seconds, each lands in the half second in which the wind leaps up.
    const speed = (t: number) => windAt(JUNGLE.env, SEED, t, c.weather).speed;
    const leaps: number[] = [];
    for (const { at, ...hit } of slams) {
      const lands = at + (1000 * (hit.id.startsWith('slam') ? SLAM_LANDS : ONSLAUGHT_LANDS)) / (hit.voice === 'strike' ? hit.strike.pace! : 1);
      expect(squallsBetween(SEED, lands - 1000, lands + 1000).some((q) => lands > q.at && lands < q.at + q.rise)).toBe(true);
      leaps.push(speed(lands + 450) / speed(lands - 450));
    }
    // (Now and then one comes while the last still blows.)
    expect(Math.min(...leaps)).toBeGreaterThan(0.95);
    expect(leaps.sort((a, b) => a - b)[Math.floor(leaps.length / 4)]).toBeGreaterThan(1.8);
    for (const kind of ['onslaught', 'crash', 'debris', 'pelt', 'strain']) expect(all.some((h) => h.id.startsWith(kind)), kind).toBe(true);
    expect(hitsBetween(JUNGLE.env, JUNGLE.world, c, NOW, NOW + 60_000).some((h) => h.id.startsWith('slam'))).toBe(true);
  });

  it('brings trees down only where there are tall ones, and nothing of it in a cave or under the sea', () => {
    const kinds = (p: typeof JUNGLE) => new Set(tempestHits(p.env, p.world, when(5, NOW, p), NOW, NOW + 600_000).map((h) => h.id.split(':')[0]));
    expect(kinds(place('desert', 'erg'))).toEqual(new Set(['slam', 'onslaught', 'strain', 'debris', 'pelt']));
    for (const p of [place('cavern', 'dark'), place('undersea', 'coral')]) expect(kinds(p).size).toBe(0);
  });

  it('thunders deeper, as loud as there is room for within a few kilometres, and lets go sooner: the same flashes', () => {
    // (The sky's strength alone changed: the flashes are the same.)
    const heard = (lightning: number) => thundersBetween(JUNGLE.env, JUNGLE.world, { ...when(5), weather: { ...STORM, power: 5, lightning } }, NOW, NOW + 120_000).filter((h) => h.id.startsWith('thunder'));
    const [violent, usual] = [heard(1), heard(0)];
    expect(violent.length).toBeGreaterThan(15);
    expect(violent.map((h) => h.id)).toEqual(usual.map((h) => h.id));
    violent.forEach(({ thunder }, i) => {
      const before = usual[i]!.thunder;
      expect(thunder.level).toBeGreaterThanOrEqual(Math.min(1, 2.4 * before.level));
      if (thunder.distance < 1.7) expect(thunder.level).toBe(1);
      expect(thunder.bolt.absorb).toBeCloseTo(0.4 * before.bolt.absorb!, 9);
      expect([before.bolt.fierce, thunder.bolt.fierce]).toEqual([undefined, 0]);
      expect(thunder.bolt.energy).toBeCloseTo(Math.min(30, 3 * before.bolt.energy!), 6);
    });
  });

  it('holds its thunder, every world its own a little: its later peals nearer its blast, its blows growling in the middle, no sharper', () => {
    const rate = 24000;
    const random = seededRandom(5, 1);
    // A blast and four peals, each weaker, all of it low.
    const made = () => {
      let low = 0;
      return Float32Array.from({ length: 6 * rate }, (_, i) => {
        const t = i / rate;
        low += 0.03 * (random() * 2 - 1 - low);
        return low * [0, 1.2, 2.4, 3.6, 4.8].reduce((a, at, k) => a + (t < at ? 0 : 0.4 ** k * Math.exp(-(t - at) / 0.4)), 0);
      });
    };
    const before: [Float32Array, Float32Array] = [made(), made()];
    const held = (fierce: number): [Float32Array, Float32Array] => {
      const x: [Float32Array, Float32Array] = [before[0].slice(), before[1].slice()];
      heavier(x, rate, fierce);
      return x;
    };
    const [usual, after] = [held(0), held(1)];
    const fall = (x: [Float32Array, Float32Array]) => ((e) => 20 * Math.log10(Math.max(...e.slice(0, 6)) / Math.max(...e.slice(36, 42))))([...thunderEnvelope(x, rate)]);
    expect(fall(before)).toBeGreaterThan(20);
    expect(fall(usual)).toBeLessThan(fall(before) - 4);
    expect(fall(after)).toBeLessThan(0.65 * fall(before));
    expect(fall(after)).toBeLessThan(fall(usual));
    /** The share of it between two pitches (Hz). */
    const share = ([x]: [Float32Array, Float32Array], low: number, high: number) => {
      const [k, c] = [high, low].map((f) => 1 - Math.exp((-2 * Math.PI * f) / rate)) as [number, number];
      const s = [0, 0, 0, 0];
      return rms(x.map((v) => ((s[0]! += k * (v - s[0]!)), (s[1]! += k * (s[0]! - s[1]!)), (s[2]! += c * (s[1]! - s[2]!)), (s[3]! += c * (s[1]! - s[2]! - s[3]!)), s[1]! - s[2]! - s[3]!))) / rms(x);
    };
    expect(share(after, 400, 1200)).toBeGreaterThan(share(before, 400, 1200));
    expect(share(after, 5000, 9000)).toBeLessThan(share(before, 5000, 9000));
    for (const v of after[0]) if (!Number.isFinite(v)) throw new Error('thunder');
  });

  it('breaks the sea on the shore, very loud: by the mean wind, deeper and longer past a gale', () => {
    const dB = (mean: number) => 20 * Math.log10(seasOf(mean).loud);
    expect(dB(8)).toBe(0);
    expect(dB(22)).toBeLessThan(8);
    expect(dB(42)).toBeCloseTo(18, 5);
    expect([seasOf(1).size, seasOf(42).size, seasOf(20).heavy]).toEqual([0.5, 1, 0]);
    const beach = place('beach', 'tropical');
    const waves = (power: number) => hitsBetween(beach.env, beach.world, when(power, NOW, beach), NOW, NOW + 120_000).filter((h) => h.id.startsWith('wave'));
    expect(waves(5).length).toBeGreaterThan(1.8 * waves(1).length);
    const loudest = (power: number) => Math.max(...waves(power).map((h) => (h.voice === 'strike' ? h.level : 0)));
    expect(loudest(5)).toBeGreaterThan(3 * loudest(1));
    const deep = (size: number) => ((x) => rms(x) / rms(x.map((v, i) => v - (x[i - 1] ?? 0))))(waterEvent({ of: 'wave', size, cliffs: false, seed: 3 }, 16000)[0]);
    expect(deep(2)).toBeGreaterThan(1.3 * deep(1));
  });
});

describe("the wind's change on what falls", () => {
  it('lands it in a sheet as the wind rises and thins it as it drops, by how fast it changes, not by its speed', () => {
    expect(sheetOf(0, 50, 1)).toBeCloseTo(0, 9);
    expect(sheetOf(2, 20, 0)).toBeGreaterThan(1);
    expect(sheetOf(6, 20, 0)).toBeGreaterThan(sheetOf(2, 20, 0));
    expect(sheetOf(-3, 20, 0)).toBeLessThan(-1.5);
    // Hardly anything in a breeze, a few dB in an ordinary gale, more in a violent one.
    expect(Math.abs(sheetOf(2, 4, 0))).toBeLessThan(0.5);
    expect(sheetOf(100, 20, 0)).toBeCloseTo(4.5, 9);
    expect(sheetOf(100, 50, 1)).toBeCloseTo(7, 9);
  });

  it('reaches the rain and the hail of any storm, from the side the wind blows from', () => {
    for (const power of [1, 5]) {
      const heard = Array.from({ length: 120 }, (_, t) => when(power, NOW + t * 1000)).map((c) => ({ c, rain: bed(c, 'rain')!.params, hail: bed(c, 'hail')!.params }));
      for (const { rain, hail } of heard) {
        expect(hail.lean).toBe(rain.lean);
        if (power === 1) expect([hail.sheet, hail.next]).toEqual([rain.sheet, rain.next]);
      }
      const rising = heard.reduce((a, b) => (b.c.change.now > a.c.change.now ? b : a));
      const dropping = heard.reduce((a, b) => (b.c.change.now < a.c.change.now ? b : a));
      expect(rising.rain.sheet! - dropping.rain.sheet!).toBeGreaterThan(4);
      expect(rising.hail.sheet! - dropping.hail.sheet!).toBeGreaterThan(power === 1 ? 4 : 8);
      // A gust still upwind: more of it on that side.
      const coming = heard.reduce((a, b) => (b.c.change.upwind - b.c.change.downwind > a.c.change.upwind - a.c.change.downwind ? b : a));
      expect(Math.sign(coming.rain.lean!)).toBe(-Math.sign(Math.cos(coming.c.wind.direction)));
      for (const { rain } of heard) expect(Math.abs(rain.lean!)).toBeLessThanOrEqual(0.5);
    }
  });

  it("keeps a violent storm's rain heard all the time, its waves only adding to it; an ordinary one's as it was", () => {
    const still = { sheet: 0, next: 0, lean: 0 };
    expect(rainInFury(0, 60, { sheet: -3, next: 4, lean: 0.2 })).toEqual({ level: 1, steady: 0, sheeting: { sheet: -3, next: 4, lean: 0.2 } });
    expect(20 * Math.log10(rainInFury(1, 50, still).level)).toBeCloseTo(8.4, 1);
    expect(20 * Math.log10(rainInFury(0, 10, still, 1).level)).toBeCloseTo(8.5, 9);
    expect(rainInFury(1, 50, { ...still, sheet: -6 }).sheeting.sheet).toBeCloseTo(0, 9);
    expect(rainInFury(1, 50, { ...still, sheet: 7 }).sheeting.sheet).toBeGreaterThan(5);
    // Over three minutes of the worst storm: never more than 2 dB between its quietest and its loudest but for the waves, always over an ordinary thunderstorm's.
    const levels = Array.from({ length: 180 }, (_, t) => bed(when(5, NOW + t * 1000), 'rain')!);
    const db = levels.map((b) => 20 * Math.log10(b.level));
    expect(Math.max(...db) - Math.min(...db)).toBeLessThan(5);
    for (const b of levels) expect(b.params.sheet).toBeGreaterThan(-1);
    const ordinary = Array.from({ length: 180 }, (_, t) => bed(when(1, NOW + t * 1000), 'rain')!.level);
    expect(Math.min(...levels.map((b) => b.level))).toBeGreaterThan(Math.max(...ordinary));
  });

  it("rounds off the hail's and the rain's peaks alone", () => {
    for (const v of [0, 0.2, -0.5]) expect(roundOff(v)).toBe(v);
    expect(roundOff(0.6)).toBeLessThan(0.6);
    expect(roundOff(-4)).toBeGreaterThan(-0.901);
  });
});

describe('what it is made of', () => {
  it('loops as loud as every other, each side its own, the roar deep and never even', () => {
    for (const name of ['roar', 'lash', 'growl', 'shatter'] as const) {
      const { channels: [l, r] } = tempestLoop(name, 16000, seededRandom(3, 1));
      for (const v of [...l, ...r]) if (!Number.isFinite(v)) throw new Error(name);
      expect(rms(l), name).toBeGreaterThan(0.05);
      expect(rms(l), name).toBeLessThan(0.1);
      expect(l, name).not.toEqual(r);
    }
    const { channels: [roar], rate } = tempestLoop('roar', 48000, seededRandom(3, 1));
    const tenths = Array.from({ length: 120 }, (_, i) => rms(roar.subarray((i * rate) / 10, ((i + 1) * rate) / 10))).sort((a, b) => a - b);
    expect(20 * Math.log10(tenths[110]! / tenths[10]!)).toBeGreaterThan(5);
    // Hardly changing from one sample to the next: all of it low.
    expect(rms(roar.map((v, i) => v - (roar[i - 1] ?? 0))) / rms(roar)).toBeLessThan(0.2);
  });

  it('makes each event whole, over by its end, no two takes the same', () => {
    const events: TempestEvent[] = [{ of: 'slam', seed: 1, way: 1 }, { of: 'onslaught', seed: 1, way: -1 }, { of: 'strain', seed: 1 }, { of: 'crash', seed: 1 }, { of: 'pelt', seed: 1 }, { of: 'debris', seed: 1, on: 'stone', way: 1 }, { of: 'debris', seed: 1, on: 'wood', way: -1 }];
    for (const event of events) {
      const [l] = tempestEvent(event, 24000);
      expect(l.length).toBe(Math.round(24000 * TEMPEST_SECONDS[event.of]));
      for (const v of l) if (!Number.isFinite(v)) throw new Error(event.of);
      expect(rms(l.subarray(-2400)), event.of).toBeLessThan(0.2 * rms(l));
      expect(tempestEvent({ ...event, seed: 2 }, 24000)[0]).not.toEqual(l);
    }
  });
});
