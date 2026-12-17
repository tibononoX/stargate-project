// Play in 3D's clock (src/tuner/camera/dayClock.ts): it runs by itself, as real life does (1x, the owner, 2026-12-17: an Earth's day a real day), from the real date; the sky it shows (heavens.ts, from the star
// map's bodies) turns once in the day the star map gives the world ("Its day: ... in the game": env.day.minutes), its sun at noon as high through
// the year as the axis the map leans it on lets it; a world locked to its sun keeps it where it stands; held by the address and the shots; carried
// through the gate.
import { EARTH_PACE, seededPlanet, skyClock, solarTime, yearOf, yearPhase } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { hourAndDay } from '../src/lib/look.ts';
import { DAY_LEAST, HELD_HOUR, PACES, REAL, arrivedWith, dayMsOf, dayWords, hourDayOf, isLive, liveClock, momentOf, openingClock, paceOf, paced, realMoment, setHourDay, skyEvery } from '../src/tuner/camera/dayClock.ts';
import { heavensAt } from '../src/tuner/camera/heavens.ts';

const T0 = 1.8e12;
const DEG = 180 / Math.PI;
/** Worlds whose axes lean (seeds 1, 7, 13, 14: north and south, near the equator and far from it), and two locked to their suns (0, 15). */
const TILTED = [1, 7, 13, 14].map((seed) => ({ seed, env: seededPlanet(seed) }));
const LOCKED = [0, 15].map((seed) => ({ seed, env: seededPlanet(seed) }));
const sunHigh = (w: { seed: number; env: ReturnType<typeof seededPlanet> }, t: number) => Math.asin(heavensAt(w.env, w.seed, t, w.env.day.latitude, 0).sun[1]) * DEG;

describe("Play in 3D's clock", () => {
  it("live, shows the real moment, going on as life does, and stays live through the gate", () => {
    const { env } = TILTED[0]!;
    const c = liveClock(T0);
    expect(isLive(c)).toBe(true);
    expect(momentOf(c, T0 + 60_000) - momentOf(c, T0)).toBeCloseTo(1000, 2);
    // (A reload an hour on: the same moment as the page left open.)
    expect(momentOf(liveClock(T0 + 3_600_000), T0 + 3_600_000)).toBeCloseTo(momentOf(c, T0 + 3_600_000), 2);
    expect(isLive(paced(c, 1, dayMsOf(env), T0 + 7000))).toBe(true);
    const there = arrivedWith(c, TILTED[1]!.env, T0 + 9000);
    expect(isLive(there)).toBe(true);
    expect(momentOf(there, T0 + 12_000)).toBeCloseTo(realMoment(T0 + 12_000), 2);
  });

  it("1x is real life: the Solar System at its real date, whenever it is; an Earth's day a real day, every other world's in proportion", () => {
    for (const real of [Date.UTC(2026, 11, 17, 8, 30), Date.UTC(2027, 0, 1), Date.UTC(2031, 5, 2)]) expect(Math.abs(solarTime(momentOf(liveClock(real), real)) - real)).toBeLessThan(100);
    expect(REAL).toBe(1 / 60);
    expect(paceOf(1, 1440 / EARTH_PACE * 60_000)).toBe(REAL);
    expect(dayWords(REAL, (1440 / EARTH_PACE) * 60_000)).toBe('24 h');
    expect(dayWords(REAL, 40 * 60_000)).toBe('40 h');
    // (60x: as the 2D game's clock goes, a minute a minute.)
    expect(paceOf(60, 24 * 60_000)).toBe(1);
    const { env } = TILTED[0]!;
    const c = setHourDay(liveClock(T0), env, T0, { hour: 3 });
    expect(hourDayOf(c, env, T0)).toEqual({ hour: 3, days: 0 });
    expect(hourDayOf(liveClock(T0), env, T0).days).toBe(0);
  });

  it('opens live, or held where the address asks (?hour=, ?day=, ?now=, the shots), going on from there at ?pace=', () => {
    const { env } = TILTED[1]!;
    const open = (q: string) => openingClock(env, T0, new URLSearchParams(q));
    expect(isLive(open(''))).toBe(true);
    const held = open('hour=18&day=2');
    expect(held.speed).toBe(0);
    expect(hourAndDay(env, momentOf(held, T0 + 3_600_000), T0)).toEqual({ hour: 18, days: hourAndDay(env, realMoment(T0), T0).days + 2 });
    for (const q of ['now=1797292800000', 'shot', 'day=0']) {
      const c = open(q);
      expect(c.speed, q).toBe(0);
      expect(hourAndDay(env, momentOf(c, T0 + 99_000), T0).hour, q).toBeCloseTo(HELD_HOUR, 6);
    }
    const runs = open('hour=6&pace=1');
    expect(runs.speed).toBe(REAL);
    expect(hourDayOf(runs, env, T0 + (EARTH_PACE * dayMsOf(env)) / 4).hour).toBeCloseTo(12, 5);
    const fast = open('pace=60');
    expect(fast.speed).toBe(paceOf(60, dayMsOf(env)));
    expect(momentOf(fast, T0)).toBe(realMoment(T0));
  });

  it('held at ?moment= itself, whatever the world\'s day: a planet\'s page and its moon\'s at the same moment (docs/real-sky-plan/11 phase 5)', () => {
    const [a, b] = [TILTED[0]!.env, TILTED[1]!.env];
    for (const env of [a, b]) {
      const c = openingClock(env, T0, new URLSearchParams('moment=1765010449950'));
      expect(c.speed).toBe(0);
      expect(momentOf(c, T0 + 99_000)).toBe(1765010449950);
    }
    // (With ?now=, each world's own ten o'clock that day: not the same moment.)
    expect(momentOf(openingClock(a, T0, new URLSearchParams('now=1765005000000')), T0)).not.toBe(momentOf(openingClock(b, T0, new URLSearchParams('now=1765005000000')), T0));
  });

  it('sets an hour or a day by hand and goes on from there at its pace', () => {
    const { env } = TILTED[2]!;
    const c = setHourDay(liveClock(T0), env, T0, { hour: 7.5 });
    expect(hourDayOf(c, env, T0)).toEqual({ hour: 7.5, days: 0 });
    expect(isLive(c)).toBe(false);
    expect(hourDayOf(c, env, T0 + (EARTH_PACE * dayMsOf(env)) / 24).hour).toBeCloseTo(8.5, 5);
    expect(hourDayOf(setHourDay(c, env, T0, { days: 3 }), env, T0)).toEqual({ hour: 7.5, days: 3 });
    const still = setHourDay(paced(c, 0, dayMsOf(env), T0), env, T0, { hour: 20 });
    expect(hourDayOf(still, env, T0 + 1e7).hour).toBeCloseTo(20, 6);
  });

  it('never swings light and dark faster than a day in four seconds, however short its days; held stays; never slower than life', () => {
    expect(PACES).toEqual([0, 1, 10, 60, 300]);
    for (const minutes of [2, 12, 36, 60, 1440]) {
      const dayMs = minutes * 60_000;
      expect(paceOf(0, dayMs)).toBe(0);
      expect(paceOf(1, dayMs)).toBe(REAL);
      for (const asked of PACES.filter((p) => p > 1)) {
        const speed = paceOf(asked, dayMs);
        expect(speed).toBeGreaterThanOrEqual(REAL);
        expect(dayMs / speed).toBeGreaterThanOrEqual(DAY_LEAST - 1e-6);
      }
    }
    expect(paceOf(300, 12 * 60_000)).toBe(5);
    expect(paceOf(1e6, 12 * 60_000)).toBeCloseTo(180, 9);
    expect([1, 10, 60, 180].map((s) => dayWords(s, 12 * 60_000))).toEqual(['12 min', '1 min 12 s', '12 s', '4 s']);
    expect(dayWords(1, 1440 * 60_000)).toBe('24 h');
    expect(dayWords(0, 60_000)).toBeNull();
  });

  it('carries the same moment through the gate, at the pace picked as the days of the world arrived at allow it', () => {
    const [a, b] = [{ ...TILTED[0]!.env, day: { ...TILTED[0]!.env.day, minutes: 40 } }, { ...TILTED[1]!.env, day: { ...TILTED[1]!.env.day, minutes: 0.2 } }];
    const c = paced(setHourDay(liveClock(T0), a, T0, { hour: 3 }), 300, dayMsOf(a), T0);
    expect(c.speed).toBe(5);
    const at = T0 + 20_000;
    const there = arrivedWith(c, b, at);
    expect(momentOf(there, at)).toBe(momentOf(c, at));
    expect(there.speed).toBeCloseTo(3, 9);
    expect(there.asked).toBe(300);
    // (And back to longer days: the pace asked again.)
    expect(arrivedWith(there, a, at + 1000).speed).toBe(5);
  });

  it('works its sky out again each time the sun has moved a quarter of a pixel, every beat at most; held, never', () => {
    expect(skyEvery(1, 12 * 60_000)).toBe(60);
    expect(skyEvery(60, 12 * 60_000)).toBe(1);
    expect(skyEvery(0, 12 * 60_000)).toBe(Infinity);
  });
});

describe('the sky its clock shows, as the star map has the world', () => {
  it("turns once in the world's day, the star map's, noon to noon; its hour the gate's sky's", () => {
    for (const w of TILTED) {
      const dayMs = dayMsOf(w.env);
      const c = paced(liveClock(T0), 60, dayMs, T0);
      const step = dayMs / 1500;
      // (Its sun across the gate's meridian, the way it goes from east to west: once a day, a polar day's or night's too.)
      const across = (t: number) => heavensAt(w.env, w.seed, momentOf(c, t), w.env.day.latitude, 0).sun[0];
      const noons: number[] = [];
      let was = across(T0);
      for (let t = T0 + step; t < T0 + 3.2 * dayMs; t += step) {
        const x = across(t);
        if (was > 0 && x <= 0) noons.push(t - (step * x) / (x - was));
        was = x;
      }
      expect(noons.length, `seed ${w.seed}`).toBeGreaterThanOrEqual(3);
      for (let i = 1; i < noons.length; i++) expect(Math.abs(noons[i]! - noons[i - 1]! - dayMs) / dayMs, `seed ${w.seed}`).toBeLessThan(0.005);
      for (const t of [T0, T0 + dayMs * 0.37]) {
        const h = heavensAt(w.env, w.seed, momentOf(c, t), w.env.day.latitude, 0);
        expect(h.hour).toBeCloseTo(skyClock(w.env, w.seed, momentOf(c, t)).hour, 9);
        expect(hourDayOf(c, w.env, t).hour).toBeCloseTo(h.hour, 4);
      }
    }
  });

  it("climbs at noon as high as its axis, leaning as the star map leans it, lets it through the year", () => {
    for (const w of TILTED) {
      const { tilt } = yearOf(w.env, w.seed);
      const yearDays = (yearOf(w.env, w.seed).hours * 60) / w.env.day.minutes;
      for (let k = 0; k < 8; k++) {
        const c = setHourDay(liveClock(T0), w.env, T0, { hour: 12, days: Math.round((k * yearDays) / 8) });
        const t = momentOf(c, T0);
        const declination = Math.asin(Math.sin(tilt / DEG) * Math.sin(2 * Math.PI * yearPhase(w.env, w.seed, t))) * DEG;
        expect(sunHigh(w, t), `seed ${w.seed}, ${k}/8 of its year`).toBeCloseTo(90 - Math.abs(w.env.day.latitude - declination), 0);
      }
    }
  });

  it('keeps the sun of a world locked to it where it stands, the clock going on at any pace', () => {
    for (const w of LOCKED) {
      expect(w.env.day.locked).toBeDefined();
      for (const pace of [1, 300]) {
        const c = paced(liveClock(T0), pace, dayMsOf(w.env), T0);
        const first = heavensAt(w.env, w.seed, momentOf(c, T0), w.env.day.latitude, 0).sun;
        for (const dt of [1000, 60_000, 600_000]) {
          const sun = heavensAt(w.env, w.seed, momentOf(c, T0 + dt), w.env.day.latitude, 0).sun;
          expect(first[0] * sun[0] + first[1] * sun[1] + first[2] * sun[2], `seed ${w.seed}`).toBeGreaterThan(Math.cos(0.5 / DEG));
        }
      }
    }
  });
});
