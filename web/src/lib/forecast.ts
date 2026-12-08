// The weather to come on a planet (the owner's request, 2026-12-08), for the planet's panel (features/PlanetDetails.tsx): the weather
// is worked out from the server's time (shared weather.ts), so what is told here is what will happen, the same for every player.
// Told as spells (a weather lasts 6 to 30 minutes, whatever the planet's day), then the next bad one if none of them is. Pure, tested.
import { WEATHER_LABELS, climate, rainRate, skyClock, weatherAt, windSpeed, type Environment, type Weather, type WeatherKind } from '@stargate/shared';
import { planetClock } from './state.ts';

/**
 * A spell of one weather: from when to when (server time, ms; `to` null: it lasts past what was looked at), what it is in words, the warmth in its middle (°C), its
 * strongest mean wind (km/h) and downpour (mm an hour), whether the sun is down then (the spell there is now: all of it as it is now), the planet's own time as it begins (null: none, its sun never moves).
 */
export type Spell = { kind: WeatherKind; words: string; bad: boolean; from: number; to: number | null; temperature: number; wind: number; rain: number; night: boolean; clock: string | null };

const MINUTE = 60_000;
/** A weather shorter than this only passes through, minutes: it is told with those round it, unless it is a bad one. */
const SHORT = 5;
/** The weathers one stays out of. */
const BAD: readonly WeatherKind[] = ['storm', 'blizzard', 'dust'];
/** A storm's mean wind past this (m/s) is no ordinary world's (shared weather.ts: its squalls). */
const VIOLENT = 27;

/** A weather in words: a violent world's storm said so. */
export function weatherWords(kind: WeatherKind, wind: number): string {
  const name = WEATHER_LABELS[kind];
  return BAD.includes(kind) && wind > VIOLENT ? `Violent ${name.toLowerCase()}` : name;
}

/** Whether a planet has any weather: some air to make it. */
export const hasWeather = (env: Environment) => env.atmosphere.pressure >= 0.003;

type Minute = { at: number; weather: Weather; wind: number };
const minuteAt = (env: Environment, seed: number, at: number): Minute => {
  const weather = weatherAt(env, seed, at);
  return { at, weather, wind: windSpeed(weather.wind, weather.power) };
};

function spellOf(env: Environment, seed: number, kind: WeatherKind, minutes: Minute[], to: number | null, now = false): Spell {
  const told = now ? minutes.slice(0, 1) : minutes;
  const middle = told[Math.floor(told.length / 2)]!;
  const wind = Math.max(...minutes.map((m) => m.wind));
  const from = minutes[0]!.at;
  return {
    kind,
    words: weatherWords(kind, wind),
    bad: BAD.includes(kind),
    from,
    to,
    temperature: Math.round(middle.weather.temperature),
    wind: Math.round((Math.max(...told.map((m) => m.wind)) * 3.6) / 5) * 5,
    rain: Math.round(Math.max(...told.map((m) => rainRate(m.weather)))),
    night: skyClock(env, seed, middle.at).sun.altitude < -2,
    clock: env.day.locked === undefined ? planetClock(skyClock(env, seed, from).hour) : null,
  };
}

type Run = { kind: WeatherKind; minutes: Minute[] };

/** Weathers that only pass through, told with those round them: several in a row as the longest of them; a storm is never left out nor made longer. */
function gathered(runs: readonly Run[]): Run[] {
  const kept: Run[] = [];
  const add = (run: Run) => {
    const last = kept.at(-1);
    if (last?.kind === run.kind) last.minutes.push(...run.minutes);
    else kept.push({ kind: run.kind, minutes: [...run.minutes] });
  };
  let passing: Run[] = [];
  const settle = () => {
    if (passing.length === 0) return;
    const minutes = passing.flatMap((r) => r.minutes);
    const last = kept.at(-1)!;
    const longest = passing.reduce((a, b) => (b.minutes.length >= a.minutes.length ? b : a));
    add({ kind: minutes.length < SHORT && !BAD.includes(last.kind) ? last.kind : longest.kind, minutes });
    passing = [];
  };
  runs.forEach((run, i) => {
    // (The first is the weather there is now; the last goes on past what was looked at.)
    if (i > 0 && i < runs.length - 1 && run.minutes.length < SHORT && !BAD.includes(run.kind)) {
      passing.push(run);
      return;
    }
    settle();
    add(run);
  });
  return kept;
}

/** The spells from now on, the one there is now first, over the next `minutes` (real ones), at most `most` of them. */
export function forecast(env: Environment, seed: number, now: number, minutes = 150, most = 9): Spell[] {
  const start = Math.floor(now / MINUTE) * MINUTE;
  const runs: Run[] = [];
  for (let i = 0; i <= minutes; i++) {
    // (Now as it is now; then on the minute.)
    const m = minuteAt(env, seed, i === 0 ? now : start + i * MINUTE);
    const last = runs.at(-1);
    if (last?.kind === m.weather.kind) last.minutes.push(m);
    else runs.push({ kind: m.weather.kind, minutes: [m] });
  }
  const kept = gathered(runs);
  return kept.slice(0, most).map((run, i) => spellOf(env, seed, run.kind, run.minutes, kept[i + 1]?.minutes[0]!.at ?? null, i === 0));
}

/** The next bad weather from `from` on, looked for over so many hours (null: none, or the planet has no such weather). */
export function nextBad(env: Environment, seed: number, from: number, hours = 12): Spell | null {
  const usual = climate(env);
  if (!hasWeather(env) || !BAD.some((k) => (usual[k] ?? 0) > 0)) return null;
  const step = 3 * MINUTE;
  const start = Math.ceil(from / MINUTE) * MINUTE;
  for (let at = start; at < start + hours * 60 * MINUTE; at += step) {
    if (!BAD.includes(weatherAt(env, seed, at).kind)) continue;
    const { kind } = weatherAt(env, seed, at);
    let first = at;
    while (first > start && first > at - step + MINUTE && weatherAt(env, seed, first - MINUTE).kind === kind) first -= MINUTE;
    const run: Minute[] = [];
    for (let t = first; run.length < 180; t += MINUTE) {
      const m = minuteAt(env, seed, t);
      if (m.weather.kind !== kind) return spellOf(env, seed, kind, run, t);
      run.push(m);
    }
    return spellOf(env, seed, kind, run, null);
  }
  return null;
}

/** How long until a moment, or how long something lasts: "under a minute", "12 min", "1 h 05". */
export function span(ms: number): string {
  const m = Math.round(ms / MINUTE);
  if (m < 1) return 'under a minute';
  return m < 60 ? `${m} min` : `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, '0')}`;
}
