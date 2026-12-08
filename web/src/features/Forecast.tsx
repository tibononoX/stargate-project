// The weather now and to come on a planet (lib/forecast.ts; the owner's request, 2026-12-08): what it is like there, what comes next
// and when, in real minutes and by the planet's own clock, and the next bad weather where none of it is.
import { useMemo } from 'react';
import type { Planet } from '../lib/api.ts';
import { forecast, hasWeather, nextBad, span, type Spell } from '../lib/forecast.ts';
import { worldOf } from '../lib/planetDetails.ts';
import { realmOf } from '../lib/realms.ts';
import { WeatherIcon } from './WeatherIcon.tsx';

const MINUTE = 60_000;
const figures = (s: Spell) => [`${s.temperature} °C`, s.wind > 0 ? `wind ${s.wind} km/h` : 'no wind', ...(s.rain >= 1 ? [`${s.rain} mm/h`] : [])];

/** `now`: the server's time. */
export function Forecast({ planet, now }: { planet: Planet; now: number }) {
  const { env } = useMemo(() => worldOf(planet), [planet]);
  const minute = Math.floor(now / MINUTE);
  const weather = !planet.alarm && hasWeather(env);
  // Worked out each minute; the next bad weather, far ahead, every ten.
  const spells = useMemo(() => (weather ? forecast(env, planet.seed, minute * MINUTE) : []), [weather, env, planet.seed, minute]);
  const tens = Math.floor(minute / 10);
  const ahead = useMemo(() => (weather ? nextBad(env, planet.seed, tens * 10 * MINUTE) : null), [weather, env, planet.seed, tens]);
  const [first, ...coming] = spells;
  const realm = realmOf(env);

  if (!first)
    return (
      <section className="forecast">
        <h3>Weather</h3>
        <p className="detailsText">{planet.alarm ? 'Stargate Command is deep under the mountain: no weather reaches it.' : 'None: too little air to make any.'}</p>
      </section>
    );
  const left = first.to === null ? null : first.to - now;
  // (Only when the list doesn't come to it.)
  const bad = ahead && !spells.some((s) => s.bad) && ahead.from > now ? ahead : null;
  return (
    <section className="forecast">
      <h3>{realm ? 'Weather above' : 'Weather'}</h3>
      <div className={first.bad ? 'fcNow bad' : 'fcNow'}>
        <WeatherIcon kind={first.kind} night={first.night} size={46} />
        <div>
          <strong>{first.words}</strong>
          <span>{figures(first).join(' · ')}</span>
          <span className="fcFor">{left === null ? 'For over two hours' : left < MINUTE ? 'About to change' : `For another ${span(left)}`}</span>
        </div>
      </div>
      {coming.length > 0 && (
        <ol className="fcList" aria-label="What comes next">
          {coming.map((s) => (
            <li key={s.from} className={s.bad ? 'bad' : undefined} title={`${s.words}, ${figures(s).join(', ')}${s.to === null ? '' : `, for ${span(s.to - s.from)}`}`}>
              <span className="fcWhen">
                in {span(Math.max(MINUTE, s.from - now))}
                {s.clock && <small>{s.clock} there</small>}
              </span>
              <WeatherIcon kind={s.kind} night={s.night} />
              <span className="fcWhat">
                {s.words}
                <small>{[`${s.temperature} °C`, `${s.wind} km/h`, ...(s.to === null ? [] : [`for ${span(s.to - s.from)}`])].join(' · ')}</small>
              </span>
            </li>
          ))}
        </ol>
      )}
      {bad && (
        <p className="fcAhead">
          Next {bad.words.toLowerCase()} in {span(bad.from - now)}
          {bad.to === null ? '' : `, for ${span(bad.to - bad.from)}`}.
        </p>
      )}
    </section>
  );
}
