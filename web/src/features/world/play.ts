// A world's time played on from a moment (the scene viewer, the planet editor, sign-up), at its real pace or faster (the owner's request, 2026-12-06: its time
// bar's play button and three speeds). Only the moment the scene shows moves: lightning, gusts and the sound keep the real
// time, so no speed makes a storm flash faster than it may (shared lightning.ts). Pure but for `usePlayTime`.
import { useEffect, useRef, useState } from 'react';
import { onBeat } from '../../lib/frameClock.ts';

export type Play = {
  /** The moment it was played from (server time, ms), when (real time), and how many times the real pace. */
  from: number;
  start: number;
  speed: number;
  /** The speed asked for (`speed` is less where the planet's days are too short for it: `paceOf`). */
  asked: number;
};

/** The faster paces offered, times the real one. */
export const SPEEDS = [10, 60, 300] as const;
/** The shortest a day may look, ms: light and dark never swing faster, whatever the planet's day. */
const DAY_LEAST = 4000;

/** The pace a speed gives on a planet whose day lasts `dayMs`. */
export const paceOf = (speed: number, dayMs: number) => Math.max(1, Math.min(speed, dayMs / DAY_LEAST));

/** The moment shown at `now` (real time). */
export const playTime = (p: Play, now = Date.now()) => p.from + (now - p.start) * p.speed;

/** How long a day lasts at a pace, in words: "3 min 36 s", "36 s". */
export function dayAt(speed: number, dayMs: number): string {
  const s = Math.round(dayMs / paceOf(speed, dayMs) / 1000);
  if (s < 60) return `${s} s`;
  const m = Math.floor(s / 60);
  return s % 60 ? `${m} min ${s % 60} s` : `${m} min`;
}

/**
 * The moment playing (null: none), on the game clock's beat: again each time the sky has visibly moved (a twelve-thousandth of
 * a day: the sun a quarter of a pixel), and leaving the page half as long free as drawing the last one took.
 */
export function usePlayTime(play: Play | null, dayMs: number): number | null {
  // (The moment of the last beat, kept: read anew at each render, a scene that tells its light back drew itself for ever.)
  const [shown, show] = useState<{ play: Play; at: number } | null>(null);
  const asked = useRef(0);
  const due = useRef(0);
  useEffect(() => {
    // Drawn: what it took.
    if (asked.current === 0) return;
    const at = performance.now();
    due.current = Math.max(due.current, at + Math.min(250, (at - asked.current) / 2));
    asked.current = 0;
  });
  useEffect(() => {
    if (!play) return;
    asked.current = 0;
    return onBeat(() => {
      const at = performance.now();
      if (asked.current > 0 || at < due.current) return;
      asked.current = at;
      due.current = at + dayMs / 12_000 / play.speed;
      show({ play, at: playTime(play) });
    }, 'viewer play');
  }, [play, dayMs]);
  return play ? (shown?.play === play ? shown.at : play.from) : null;
}
