// How fast the star map's time runs in Play in 3D, and how it says so: counted from real life, as its world's clock is (../dayClock.ts; the owner, 2026-12-17:
// 1x is real life). The 2D game's map keeps its own (lib/starMap.ts), whose clock goes EARTH_PACE times as fast. Pure.
import { EARTH_PACE } from '@stargate/shared';
import { momentWords, speedWords as ownWords, type MapLayout } from '../../../lib/starMap.ts';
import { REAL } from '../dayClock.ts';

const [HOUR, DAY] = [3600, 86_400];
const YEAR = 365.25 * DAY;
/** The paces, real time a second (1: live; 0: stopped), each way. */
const PACES = [60, 600, HOUR, 6 * HOUR, DAY, 10 * DAY, 100 * DAY, YEAR, 10 * YEAR, 100 * YEAR];

/** The speeds a system's map offers: backwards, stopped, live, forwards, up to its slowest planet going round in some seconds. */
export function speedsOf(layout: MapLayout): number[] {
  // (Its planets' rounds are told in the game's clock's hours: so many times as long in life.)
  const slowest = Math.max(1, ...layout.items.filter((it) => it.body.role === 'planet').map((it) => it.body.orbit!.hours).filter(Number.isFinite));
  const most = (slowest * EARTH_PACE * HOUR) / 4;
  const up = PACES.filter((p, i) => i < 3 || p <= most);
  return [...up.map((p) => -p).reverse(), 0, 1, ...up];
}

/** A speed in words: "Live", "1 h a second", "Back 10 years a second". */
export function speedWords(speed: number): string {
  const years = Math.round(Math.abs(speed) / YEAR);
  return years > 1 ? `${speed < 0 ? 'Back ' : ''}${years} years a second` : ownWords(speed);
}

/**
 * How far the map's moment has been run from its world's clock after a beat of `dt` ms, on the game's clock, ms: live it goes with that clock, whatever its
 * pace; else at its own, that clock having gone `went` meanwhile.
 */
export const runOn = (offset: number, speed: number, dt: number, went: number): number => (speed === 1 ? offset : offset + speed * REAL * dt - went);

/** What the map's clock shows, `offset` as `runOn` has it: in real time from now. */
export const fromNow = (offset: number): string => momentWords(offset / REAL);
