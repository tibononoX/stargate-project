// What the world panel shows of a world (features/world: the scene viewer's, the game's planet editor's): its star
// system, its body, its air, its day and year, its land. The same numbers the scene uses (shared stars.ts,
// system.ts, limits.ts, calendar.ts); a player sees them in place of the controls only admins have.
import {
  BIOME_LABELS,
  GASES,
  GAS_LABELS,
  GIANT_LABELS,
  GIANT_ORBIT_LABELS,
  ROCK_LABELS,
  SEASON_LABELS,
  SURVIVAL_MESSAGES,
  skyClock,
  isSeasonal,
  layoutName,
  normalizedGases,
  planetGiant,
  rockOf,
  seasonNow,
  starName,
  survival,
  variantOf,
  VARIANT_LABELS,
  yearLength,
  yearOf,
  type Environment,
  type StarSystem,
  type SystemPlanet,
} from '@stargate/shared';
import { age, orbitTime, ovalWords, times } from '../../lib/planetDetails.ts';

/** Fewer digits for small numbers (two figures below the digits shown: "0.0012", never "1.2e-3"). */
export const short = (v: number, digits: number) => (v < 10 ** -digits ? times(v) : v.toFixed(digits));
const round = (v: number, digits = 3) => Number(v.toPrecision(digits));
const capital = (s: string) => s[0]!.toUpperCase() + s.slice(1);
const au = (d: number) => (d < 0.1 ? d.toFixed(3) : d.toFixed(2));

/** A share of the air for people: per cent, or parts per million when it is a trace. */
export function percent(fraction: number): string {
  if (fraction <= 0) return '0';
  if (fraction >= 0.01) return `${round(fraction * 100, 3)} %`;
  if (fraction >= 0.0001) return `${round(fraction * 100, 2)} %`;
  return `${round(fraction * 1e6, 2)} ppm`;
}

/** A length of time in minutes, for people. */
export function duration(minutes: number): string {
  if (minutes < 60) return `${Math.round(minutes)} min`;
  const h = Math.floor(minutes / 60);
  const m = Math.round(minutes - h * 60);
  return m ? `${h} h ${m} min` : `${h} h`;
}

/** The kinds of the system's planets, for people, with their article. */
const PLANET_KIND: Record<SystemPlanet['kind'], string> = { rocky: 'a rocky world', dwarf: 'a dwarf', 'gas giant': 'a gas giant', 'ice giant': 'an ice giant' };

/** The star system: its stars and how they are laid out, the planet's star, its planets from the star out. */
export function SystemFacts({ system }: { system: StarSystem }) {
  const { star, orbit } = system;
  return (
    <dl className="vw-facts">
      <dt>{system.stars.length > 1 ? 'Stars' : 'Star'}</dt>
      <dd>
        {system.stars.map(starName).join(', ')}
        {system.stars.length > 1 ? `: ${layoutName(system.layout, system.separation)}` : ''}
      </dd>
      <dt>{system.stars.length > 1 ? 'Its sun' : 'Its light'}</dt>
      <dd>
        {system.stars.length > 1 ? `${capital(starName(star))}: ` : ''}
        {star.mass.toFixed(2)} Suns, {times(star.luminosity)} × the Sun&apos;s light, {age(star.age)} years old; its storms × {star.activity.toFixed(1)} the Sun&apos;s
      </dd>
      <dt>Planets</dt>
      <dd>
        {system.planets.map((p, i) => (
          <span key={p.id} className={p.gate ? 'vw-gate-world' : undefined}>
            {i > 0 ? ', ' : ''}
            {p.name ? `${p.name}${p.gate ? ", the gate's world" : ''}` : p.gate ? (system.giant ? `the gate's world, a moon of ${PLANET_KIND[p.kind]}` : "the gate's world") : PLANET_KIND[p.kind]} ({au(p.distance)} AU)
          </span>
        ))}
      </dd>
      <dt>Orbit</dt>
      <dd>
        {au(orbit.distance)} AU from {system.layout === 'close pair' || system.layout === 'triple' ? 'its pair of stars' : 'its star'}, {orbitTime(orbit.periodDays)} round
        {orbit.tides > 0 ? `; ${times(orbit.starlight)} × Earth's light, its star's tides giving ${percent(orbit.tides)} of its warmth` : ''}
      </dd>
    </dl>
  );
}

/** The gate's world itself: its size and what follows, how habitable, whether people can live there unprotected. */
export function BodyFacts({ system, env }: { system: StarSystem; env: Environment }) {
  const body = system.planet;
  const problems = survival(env, body.gravity);
  return (
    <dl className="vw-facts">
      <dt>Size</dt>
      <dd>
        × {body.radius.toFixed(2)} Earth, {body.radiusKm.toLocaleString('en')} km in radius ({short(body.mass, 2)} Earth masses, {body.density.toFixed(1)} g/cm³, {Math.round(body.iron * 100)} % iron)
      </dd>
      <dt>Gravity</dt>
      <dd>
        {body.gravity.toFixed(2)} g; {body.escape.toFixed(1)} km/s to leave it
      </dd>
      <dt>Core</dt>
      <dd>
        {body.core === 'molten' ? 'Molten' : 'Frozen'}
        {body.tectonics ? ', its crust in moving plates' : ''}; {body.magnetic >= 0.05 ? `a magnetic field × ${body.magnetic.toFixed(2)} Earth's` : 'no magnetic field to speak of'}
      </dd>
      <dt>Aurorae</dt>
      <dd>
        {system.giant ? "Its giant's, at any latitude" : body.oval ? `${ovalWords(body.oval)}, nearer it in storms` : 'None: no field to guide them'}
      </dd>
      <dt>Air</dt>
      <dd>{body.scaleHeight > 0 ? `Thins by two thirds every ${body.scaleHeight.toFixed(1)} km up (clouds as high)` : 'None'}</dd>
      <dt>Life</dt>
      <dd>
        Habitable at {Math.round(body.habitability * 100)} %; {body.life === 'complex' ? 'plants and more' : body.life === 'microbial' ? 'microbes only' : 'none'}
      </dd>
      <dt>People</dt>
      <dd className={problems.length ? 'vw-hostile' : undefined}>
        {problems.length === 0 ? 'Can live here unprotected' : `Need a suit: ${problems.map((p) => SURVIVAL_MESSAGES[p]).join(', ')}`}
      </dd>
    </dl>
  );
}

/** Its air and sky, in words. */
export function AirFacts({ env }: { env: Environment }) {
  const air = env.atmosphere;
  const mix = normalizedGases(air);
  return (
    <dl className="vw-facts">
      <dt>Air</dt>
      <dd>
        {air.pressure <= 0
          ? 'None: an airless world, black sky'
          : `${round(air.pressure, 2)} bar: ${GASES.filter((g) => mix[g] >= 0.001)
              .sort((a, b) => mix[b] - mix[a])
              .slice(0, 4)
              .map((g) => `${GAS_LABELS[g].split(' ').slice(0, -1).join(' ').toLowerCase()} ${percent(mix[g])}`)
              .join(', ')}`}
      </dd>
      {air.pressure > 0 && (
        <>
          <dt>Sky</dt>
          <dd>
            {air.clouds < 0.15 ? 'Mostly clear' : air.clouds < 0.45 ? 'Some cloud' : air.clouds < 0.7 ? 'Often cloudy' : 'Overcast'}
            {air.dust >= 0.25 ? ', dusty' : ''}
            {air.haze >= 0.3 ? ', hazy' : ''}
          </dd>
        </>
      )}
    </dl>
  );
}

/** Its day, its year and seasons, its moons, the giant it circles. */
/** A tidally locked world's day (none): where its sun stands for good. */
function lockedDay(env: Environment, seed: number, now: number): string {
  const altitude = skyClock(env, seed, now).sun.altitude;
  const where = altitude >= 15 ? 'on its day side, the sun high for good' : altitude >= -2 ? 'in its twilight band, the sun forever low' : altitude >= -18 ? 'just past its twilight, the sun forever set' : 'deep in its endless night';
  return `None: tidally locked, ${where} (${Math.round(altitude)}°)`;
}

export function DayFacts({ env, seed, now }: { env: Environment; seed: number; now: number }) {
  const giant = planetGiant(seed, env);
  const year = yearOf(env, seed);
  const season = seasonNow(env, seed, now);
  return (
    <dl className="vw-facts">
      <dt>Day</dt>
      <dd>
        {env.day.locked !== undefined ? lockedDay(env, seed, now) : duration(env.day.minutes)}, the gate at {Math.abs(Math.round(env.day.latitude))}° {env.day.latitude < 0 ? 'south' : 'north'}
      </dd>
      <dt>Year</dt>
      <dd>
        {yearLength(year.hours)}
        {giant ? ', with its giant' : ''}, its axis tilted {Math.round(year.tilt)}°{season ? `; ${SEASON_LABELS[season].toLowerCase()} now` : ''}
      </dd>
      <dt>Moons</dt>
      <dd>{env.moons === 0 ? 'None' : env.moons}</dd>
      {giant && (
        <>
          <dt>Orbits</dt>
          <dd>
            {GIANT_LABELS[giant.kind]}, {GIANT_ORBIT_LABELS[giant.orbit]}
          </dd>
        </>
      )}
    </dl>
  );
}

/** Its land: the biome and its look (or season), the bedrock, how the gate stands. */
export function LandFacts({ env, seed, now }: { env: Environment; seed: number; now: number }) {
  const season = seasonNow(env, seed, now);
  return (
    <dl className="vw-facts">
      <dt>Biome</dt>
      <dd>
        {BIOME_LABELS[env.biome]}
        {isSeasonal(env.biome) ? (season ? `, in its ${SEASON_LABELS[season].toLowerCase()}` : '') : `: ${VARIANT_LABELS[variantOf(env, seed)].toLowerCase()}`}
      </dd>
      <dt>Bedrock</dt>
      <dd>{ROCK_LABELS[rockOf(env, seed)]}</dd>
      <dt>The gate</dt>
      <dd>{env.mount === 'buried' ? 'Sunk in the ground' : 'On a stone platform with steps'}</dd>
    </dl>
  );
}
