// The time bar over a render's foot (the scene viewer's, the planet editor's, sign-up's; the owner's requests): live, or a moment picked by hand, held or
// played on from there at its real pace or faster (play.ts); the day before and after; the hour on a slider.
import { skyClock, type Environment } from '@stargate/shared';
import type { CSSProperties } from 'react';
import { planetClock } from '../../lib/state.ts';
import { hourAndDay } from '../../lib/look.ts';
import { serverNow } from '../../lib/store.ts';
import { dayAt, SPEEDS, usePlayTime, type Play } from './play.ts';

const Icon = ({ d }: { d: string }) => (
  <svg viewBox="0 0 16 12" width="16" height="12" fill="currentColor" aria-hidden="true">
    <path d={d} />
  </svg>
);
const PLAY = 'M4 0v12l9-6z';
const PAUSE = 'M4 0h3v12H4zM9 0h3v12H9z';

export function TimeBar({ env, seed, live, play, time, style, onLive, onHold, onPlay, onHour, onDays }: {
  env: Environment;
  seed: number;
  live: boolean;
  play: Play | null;
  /** The moment shown while it isn't playing (server time, ms). */
  time: number;
  style: CSSProperties;
  onLive: () => void;
  /** Held where it is. */
  onHold: () => void;
  /** Played on from where it is, this many times the real pace. */
  onPlay: (speed: number) => void;
  /** None: its hour never moves (a tidally locked world's). */
  onHour: ((hour: number) => void) | undefined;
  onDays: (days: number) => void;
}) {
  const dayMs = env.day.minutes * 60_000;
  const now = usePlayTime(play, dayMs) ?? time;
  const { hour } = skyClock(env, seed, now);
  const { days } = hourAndDay(env, now, serverNow());
  const locked = env.day.locked !== undefined;
  const moving = live || play !== null;
  return (
    <div className="vw-timebar" style={style}>
      <button type="button" className={live ? 'vw-timebar-on' : undefined} aria-pressed={live} onClick={onLive} title="The planet's time now, as in the game">
        Live
      </button>
      <span className="vw-timebar-play" role="group" aria-label="Play">
        <button type="button" className={play?.asked === 1 ? 'vw-timebar-on' : undefined} onClick={() => (moving ? onHold() : onPlay(1))} title={moving ? 'Pause' : 'Play from this time, at its real pace'} aria-label={moving ? 'Pause' : 'Play'}>
          <Icon d={moving ? PAUSE : PLAY} />
        </button>
        {SPEEDS.map((speed) => {
          const on = play !== null && play.asked === speed;
          return (
            <button key={speed} type="button" className={on ? 'vw-timebar-on' : undefined} aria-pressed={on} onClick={() => (on ? onPlay(1) : onPlay(speed))} title={`${on ? 'Back to its real pace. Now: a' : 'Faster: a'} day in ${dayAt(speed, dayMs)}`}>
              ×{speed}
            </button>
          );
        })}
      </span>
      {!locked && (
        <button type="button" onClick={() => onDays(days - 1)} title="The day before" aria-label="The day before">
          ‹
        </button>
      )}
      <output className="vw-timebar-when">
        {planetClock(hour)}
        {locked ? ', for good' : live ? '' : ` · day ${days >= 0 ? '+' : ''}${days}`}
      </output>
      {!locked && (
        <button type="button" onClick={() => onDays(days + 1)} title="The day after" aria-label="The day after">
          ›
        </button>
      )}
      <span className="vw-slider vw-timebar-hour">
        <input type="range" aria-label="Hour" min={0} max={24} step={0.05} value={hour} style={{ '--fill': `${(hour / 24) * 100}%` } as CSSProperties} disabled={!onHour} onChange={(e) => onHour?.(e.target.valueAsNumber)} />
      </span>
    </div>
  );
}
