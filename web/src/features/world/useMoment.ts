// The moment a world is shown at (the scene viewer, the planet editor, sign-up): live, held at one picked, or played on from
// there (play.ts), for their time bar (TimeBar.tsx) and their stage (StageView.tsx).
import type { Environment } from '@stargate/shared';
import { useEffect, useState } from 'react';
import { hourAndDay, timeAt, type Look } from '../../lib/look.ts';
import { serverNow } from '../../lib/store.ts';
import { paceOf, playTime, type Play } from './play.ts';

type When = Pick<Look, 'live' | 'hour' | 'days' | 'at'>;
export type Moment = ReturnType<typeof useMoment>;

export function useMoment(env: Environment, when: When, set: (patch: Partial<When>) => void) {
  // Its time played on from a moment picked; live, or held: none.
  const [played, setPlayed] = useState<Play | null>(null);
  const play = when.live ? null : played;
  // Live again, however: nothing left playing to come back to.
  useEffect(() => {
    if (when.live) setPlayed(null);
  }, [when.live]);
  // The scene follows the clock by itself; a render a second is enough for the controls' readouts.
  const [, tick] = useState(0);
  useEffect(() => {
    if (!when.live && !played) return;
    const t = setInterval(() => tick((n) => n + 1), 1000);
    return () => clearInterval(t);
  }, [when.live, played]);

  // An exact moment (a shared one, one held or playing), else the hour and day picked: the sliders show either.
  const dayMs = env.day.minutes * 60_000;
  const held = play ? playTime(play) : when.at;
  const picked = held !== null ? hourAndDay(env, held, serverNow()) : { hour: when.hour, days: when.days };
  const time = when.live ? undefined : (held ?? timeAt(env, when.hour, when.days, serverNow()));
  const now = time ?? serverNow();
  return {
    live: when.live,
    play,
    dayMs,
    /** The hour and day shown (live: those last picked). */
    picked,
    /** The moment shown, server time; undefined: live. */
    time,
    /** The moment shown, or now. */
    now,
    goLive: () => set({ live: true }),
    /** Held where it is. */
    hold: () => {
      set({ at: when.live ? serverNow() : play ? playTime(play) : now, live: false });
      setPlayed(null);
    },
    /** Played on from where it is, this many times the real pace. */
    playFrom: (speed: number) => {
      const from = when.live ? serverNow() : play ? playTime(play) : now;
      set({ at: from, live: false });
      setPlayed({ from, start: Date.now(), asked: speed, speed: paceOf(speed, dayMs) });
    },
    /** A moment picked: held there, or played on from there. */
    pick: (hour: number, days: number) => {
      set({ hour, days, at: null, live: false });
      setPlayed(play && { ...play, from: timeAt(env, hour, days, serverNow()), start: Date.now() });
    },
    /** On another world, or this one's days changed: the same hour there, held, playing or live as it was. What to set. */
    keepHour: (world: Environment): Partial<When> => {
      if (when.live) return {};
      if (play) setPlayed({ from: timeAt(world, picked.hour, picked.days, serverNow()), start: Date.now(), asked: play.asked, speed: paceOf(play.asked, world.day.minutes * 60_000) });
      return { ...picked, at: null };
    },
    /** Nothing played any more (other choices loaded). */
    stop: () => setPlayed(null),
  };
}
