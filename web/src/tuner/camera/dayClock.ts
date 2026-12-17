// Play in 3D's clock (the owner's request, 2026-12-13: "Make the day/night cycle active, by planet rotation (physically accurate with the star
// map)"): the moment its world shows runs on by itself, and everything in its sky follows from that one moment (heavens.ts): the planet turning
// on its leaning axis, round its sun on its orbit, its moons round it, all as the star system map has them (shared bodies.ts). Live it goes as life
// does (the owner, 2026-12-17: 1x is real life, "a day on Earth lasts a real day, and every other world's day follows in proportion"): every player's
// same moment, worked out from the server's time and the real date (`realMoment`), the Earth's sky the real one now. The 2D game's own clock runs its worlds
// EARTH_PACE times as fast (an Earth's day in 24 minutes, `env.day.minutes`): a moment here is one of that clock's, gone through so many times slower. Held
// (?hour=, ?day=, ?now=, the shots) it stays where it was put; faster, a day never passes in under DAY_LEAST, light and dark not a strobe. A world locked to its sun keeps its sun where it stands, whatever the pace.
// Through the gate the moment goes on: the world arrived at shows its own hour then. Its own rules, not the scene viewer's (features/world/play.ts):
// the 2D game is a separate game. Pure.
import { EARTH_PACE, solarTime, type Environment } from '@stargate/shared';
import { hourAndDay, timeAt } from '../../lib/look.ts';

/**
 * The moment shown: `from` (the game's clock, ms) when the server's clock read `start`, going on `speed` ms of the game's clock a ms (0: held; `REAL`: as life
 * does); `asked`: the pace picked, times real life.
 */
export type DayClock = { from: number; start: number; speed: number; asked: number };

/** As life goes, in the game's clock's time: an Earth's day in a day. */
export const REAL = 1 / EARTH_PACE;
/** The paces offered, times real life: held, real, faster (60: the 2D game's). */
export const PACES = [0, 1, 10, 60, 300] as const;
/** The shortest a day may look at a faster pace, ms: light and dark never swing faster, whatever the planet's day. */
export const DAY_LEAST = 4000;
/** The hour a world opens at when one is held without saying which (?day=, ?now=, the shots): the morning the shots are taken in. */
export const HELD_HOUR = 10;

/** A world's day on the game's clock, ms (as life goes, EARTH_PACE times as long). */
export const dayMsOf = (env: Environment) => env.day.minutes * 60_000;

/** The speed (`DayClock.speed`) a pace picked gives on a planet whose day lasts `dayMs`: never faster than a day in DAY_LEAST, never slower than life. */
export const paceOf = (asked: number, dayMs: number) => REAL * (asked <= 1 ? Math.max(0, asked) : Math.max(1, Math.min(asked, dayMs / DAY_LEAST / REAL)));

/** The game's clock's moment whose Solar System is as it really is when the server's clock reads `server`: from the first of January 2027, as life goes. */
export const realMoment = (server: number) => {
  // (`solarTime` is the other way round, a straight line through the one moment the two agree at.)
  const agree = solarTime(0) / (1 - EARTH_PACE);
  return agree + (server - agree) * REAL;
};

/** The real moment, going on as life does: what every player sees. */
export const liveClock = (server: number): DayClock => ({ from: realMoment(server), start: server, speed: REAL, asked: 1 });

/** The moment shown when the server's clock reads `server`. */
export const momentOf = (c: DayClock, server: number) => c.from + (server - c.start) * c.speed;

/** Whether it shows the real moment, as it goes (to a second). */
export const isLive = (c: DayClock) => c.speed === REAL && Math.abs(c.from - realMoment(c.start)) < 1000 * REAL;

/** Going on at another pace from the moment it shows. */
export const paced = (c: DayClock, asked: number, dayMs: number, server: number): DayClock => ({ from: momentOf(c, server), start: server, speed: paceOf(asked, dayMs), asked });

/** Showing another moment, at the same pace. */
export const movedTo = (c: DayClock, moment: number, server: number): DayClock => ({ ...c, from: moment, start: server });

/** The hour (0 to 24) and the day (from today) it shows: the gate's clock, its planet's own. */
export const hourDayOf = (c: DayClock, env: Environment, server: number) => hourAndDay(env, momentOf(c, server), realMoment(server));

/** Another hour of the day it shows, or another day at the same hour (`days` from today), going on at its pace. */
export function setHourDay(c: DayClock, env: Environment, server: number, to: { hour?: number; days?: number }): DayClock {
  const now = hourDayOf(c, env, server);
  return movedTo(c, timeAt(env, to.hour ?? now.hour, to.days ?? now.days, realMoment(server)), server);
}

/**
 * Through the gate: the same moment, going on at the pace picked as the world arrived at allows it (its days may be shorter). A live clock stays
 * live: both worlds show the real moment.
 */
export const arrivedWith = (c: DayClock, env: Environment, server: number): DayClock => paced(c, c.asked, dayMsOf(env), server);

/**
 * The clock a page opens with: the one handed through the gate; else held if the address asks for a moment (?hour=, ?day=, ?now=, or ?shot: the
 * shots must see the same sky each time), at `hour` (HELD_HOUR) of the day `day` from the one of `now` (the game's clock, ms since 1970; none: the real moment), or at
 * ?moment= itself (ms since 1970: two pages of worlds whose days differ, a planet's and its moon's, at the same moment), going on at ?pace= if asked
 * (times real life: 1 as life goes from there); else live.
 */
export function openingClock(env: Environment, server: number, asked: URLSearchParams, handed?: DayClock | null): DayClock {
  if (handed) return arrivedWith(handed, env, server);
  const number = (name: string) => (asked.has(name) && Number.isFinite(Number(asked.get(name))) ? Number(asked.get(name)) : null);
  const pace = number('pace');
  const held = ['hour', 'day', 'now', 'shot', 'moment'].some((p) => asked.has(p));
  if (!held) return pace === null ? liveClock(server) : paced(liveClock(server), pace, dayMsOf(env), server);
  const moment = number('moment') ?? timeAt(env, number('hour') ?? HELD_HOUR, number('day') ?? 0, number('now') ?? realMoment(server));
  return { from: moment, start: server, speed: paceOf(pace ?? 0, dayMsOf(env)), asked: pace ?? 0 };
}

/** How long a day lasts at a clock's pace, in words: "24 min", "2 min 24 s", "7 s"; held: null. */
export function dayWords(speed: number, dayMs: number): string | null {
  if (speed <= 0) return null;
  const s = Math.round(dayMs / speed / 1000);
  if (s < 60) return `${s} s`;
  const m = Math.floor(s / 60);
  if (m < 120) return s % 60 && m < 10 ? `${m} min ${s % 60} s` : `${m} min`;
  return `${Math.round((m / 60) * 10) / 10} h`;
}

/**
 * How often the sky's weather and colours are worked out again as the clock goes, real ms: each time it has moved a twelve-thousandth of a day (as the
 * scene viewer's), not oftener than every beat; held, never. Its bodies and the planet's turning, each beat: world.ts skyPlaced, placedAt.
 */
export const skyEvery = (speed: number, dayMs: number) => (speed <= 0 ? Infinity : dayMs / 12_000 / speed);
