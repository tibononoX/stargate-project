// What the star system map says of each body (features/StarMap.tsx): its name, what it is, its figures, whether people
// could live there, where it is in the gate's sky right now and what comes next (an eclipse, its nearest pass, a full
// moon), in plain words, from the same figures the map and the sky are drawn from (shared bodies.ts, moons.ts). Pure,
// tested (test/starMap.test.ts).
import {
  AU_KM,
  BIOME_LABELS,
  GIANT_LABELS,
  RING_LABELS,
  SEASON_LABELS,
  SUN,
  inShadow,
  length3,
  nextEclipse,
  nextFull,
  nextHorizon,
  nextNearest,
  normalizedGases,
  seasonNow,
  skyClock,
  skyOf,
  starName,
  sub3,
  yearLength,
  yearOf,
  type SkyPlace,
  type Star,
  type StarSystem,
  type SystemBodies,
  type SystemBody,
  type SystemPlanet,
  type World,
} from '@stargate/shared';
import { age, duration, lockedDay, percent, pressure, starClass, starTemperature, times } from './planetDetails.ts';
import { realmOf } from './realms.ts';
import { span } from './starMap.ts';
import { peopleWords } from './survivalWords.ts';
import { planetClock } from './state.ts';

export type CardRow = { label: string; value: string };
export type BodyCard = { title: string; kind: string; rows: CardRow[] };

const ROMAN = ['', 'I', 'II', 'III', 'IV', 'V', 'VI', 'VII', 'VIII', 'IX', 'X', 'XI', 'XII', 'XIII', 'XIV', 'XV', 'XVI', 'XVII', 'XVIII', 'XIX', 'XX'];
const capital = (s: string) => s.charAt(0).toUpperCase() + s.slice(1);
const figures = (v: number, digits = 3) => v.toLocaleString('en', { maximumSignificantDigits: digits });

/** Distances across a system: "0.39 AU", "5.2 AU", "120 AU"; near ones in km. */
export function distanceWords(au: number): string {
  if (au < 0.01) return `${figures(au * AU_KM, 3)} km`;
  return `${au < 0.1 ? au.toFixed(3) : au < 10 ? au.toFixed(2) : figures(au, 3)} AU`;
}

/** How long light takes over a distance (AU): 499 seconds each. */
export function lightTime(au: number): string {
  const s = au * 499.005;
  if (s < 1.5) return `${figures(s, 2)} s`;
  if (s < 90) return `${Math.round(s)} s`;
  return duration(s / 60);
}

/** A round's length as physics has it: hours, days, years. */
export function roundWords(days: number): string {
  if (days < 2) return `${figures(days * 24, 3)} h`;
  if (days < 1000) return `${figures(days, 3)} days`;
  return `${figures(days / 365.25, 3)} years`;
}

/** A planet's number, a moon's letter after its planet's. */
export function bodyName(map: SystemBodies, body: SystemBody, gateName?: string): string {
  if (body.gate && gateName) return gateName;
  if (body.name) return body.name;
  if (body.gate) return "The gate's world";
  if (body.star) return capital(shortStar(body.star));
  if (body.role === 'planet') return ROMAN[body.order] ?? String(body.order);
  const parent = map.byId.get(body.parent!)!;
  const letter = String.fromCharCode(96 + body.order);
  return parent.gate ? `Moon ${letter}` : `${bodyName(map, parent)} ${letter}`;
}

/** A star in two or three words: "orange star", "red dwarf", "black hole". */
export function shortStar(star: Star): string {
  return starName(star)
    .replace(/^an? /, '')
    .replace(/^[A-Z] /, '')
    .replace(/ \(.*\)$/, '')
    .replace(/ and its glowing disc$/, '');
}

const sameStar = (a: Star, b: Star) => shortStar(a) === shortStar(b);
const starWords = (star: Star) => (star.kind === 'black hole' && star.disc ? 'black hole with a glowing disc' : shortStar(star));

/** A star system in a few short lines (the world panel, the game's star system panel): its stars, how old, how strong, the gate's world's round. */
export function systemRows(system: StarSystem): CardRow[] {
  const { layout, stars, star, orbit } = system;
  const rows: CardRow[] = [];
  const row = (label: string, value: string) => rows.push({ label, value });
  const sun = star.id === SUN.id;
  const pair = layout === 'close pair' || layout === 'triple';
  if (pair) row('Stars', `${sameStar(stars[0]!, stars[1]!) ? `Two ${shortStar(stars[0]!)}s` : `${capital(starWords(stars[0]!))} and ${starWords(stars[1]!)}`}, ${distanceWords(system.separation)} apart`);
  else row('Star', sun ? 'The Sun' : capital(starWords(star)));
  const far = stars[pair ? 2 : 1];
  if (far) row('Companion', `${capital(starWords(far))}, ${layout === 'triple' ? 'far off' : `${distanceWords(system.separation)} away`}`);
  row('Age', `${age(star.age)} years`);
  // (The Sun against itself says nothing.)
  if (!sun) row(pair ? 'Main star' : 'Strength', `${figures(star.mass, 2)} mass, ${star.luminosity > 0 ? times(star.luminosity) : 'no'} light, ${figures(star.activity, 2)} storms (Sun = 1)`);
  row('Orbit', `${roundWords(orbit.periodDays)}${system.giant ? ', as a moon of its giant' : ''}`);
  if (orbit.tides > 0) row('Tides', `Give ${percent(orbit.tides)} of its warmth, its light ${times(orbit.starlight)} × Earth's`);
  return rows;
}

/** A planet in the world panel's list. */
export function planetLabel(p: SystemPlanet, system: StarSystem): string {
  if (p.name) return p.name;
  if (p.gate) return system.giant ? `Gate's ${p.kind}` : "Gate's world";
  return capital(PLANET[p.kind].replace(/^An? /, ''));
}

/** A distance in that list, AU: "0.086", "5.20", "39.5", "2,479". */
export const listedDistance = (au: number) => (au < 0.1 ? au.toFixed(3) : au < 10 ? au.toFixed(2) : au < 100 ? au.toFixed(1) : Math.round(au).toLocaleString('en'));

const PLANET = { rocky: 'A rocky world', dwarf: 'A dwarf planet', 'gas giant': 'A gas giant', 'ice giant': 'An ice giant' } as const;
const MOON = { rock: 'A rocky moon', dark: 'A dark, rubbly moon', ice: 'An icy moon', sulphur: 'A volcanic moon, yellow with sulphur', haze: 'A moon under a thick haze' } as const;
const MOON_SHORT = { rock: 'rocky moon', dark: 'dark moon', ice: 'icy moon', sulphur: 'volcanic moon', haze: 'hazy moon' } as const;

/** What a planet or a moon is in two words, for the list, and how many moons it has. */
export function shortKind(map: SystemBodies, body: SystemBody): string {
  if (body.star) return '';
  const moons = map.bodies.filter((b) => b.parent === body.id).length + body.small;
  const what = body.role === 'moon' ? MOON_SHORT[body.surface ?? 'rock'] : PLANET[body.planet!.kind].replace(/^An? /, '');
  return moons ? `${what}, ${moons} moon${moons > 1 ? 's' : ''}` : what;
}

export function bodyKind(map: SystemBodies, body: SystemBody): string {
  if (body.star) return body.name ? 'A G yellow star' : capital(starName(body.star));
  if (body.gate) {
    if (body.name) return 'Our own world';
    const land = BIOME_LABELS[map.env.biome].replace(/ \(.*\)$/, '').toLowerCase();
    return body.parent ? `A moon of ${bodyName(map, map.byId.get(body.parent)!)}: ${land}` : `A world of ${land}`;
  }
  if (body.giant) return GIANT_LABELS[body.giant.kind];
  if (body.role === 'planet') return PLANET[body.planet!.kind];
  const parent = map.byId.get(body.parent!)!;
  if (parent.gate && parent.parent) return 'A moon of a moon';
  return MOON[body.surface ?? 'rock'];
}

const POINTS = ['north', 'north-east', 'east', 'south-east', 'south', 'south-west', 'west', 'north-west'];
export const compass = (azimuth: number) => POINTS[Math.round((((azimuth % 360) + 360) % 360) / 45) % 8]!;

/** How bright something looks, by its magnitude. */
const brightness = (m: number) =>
  m < -9 ? 'brilliant, even by day' : m < -4.5 ? 'brighter than any star' : m < -1 ? 'very bright' : m < 2 ? 'as bright as a star' : m < 4.5 ? 'a faint star' : m < 6.2 ? 'barely visible' : 'too faint for the eye';
/** A disc's phase, by how much of it is lit. */
const phase = (lit: number) => (lit < 0.03 ? 'new' : lit < 0.38 ? 'a crescent' : lit < 0.62 ? 'half lit' : lit < 0.97 ? 'more than half lit' : 'full');

/** Where a body is in the gate's sky, in words; `next`: when it rises or sets, in words. */
export function skyWords(place: SkyPlace, body: SystemBody, sunUp: boolean, next: string | null = null): string {
  const parts: string[] = [];
  const up = Math.round(place.altitude);
  if (place.altitude < 0) return `Below the horizon${next ? `, ${next}` : ''}`;
  const where = up > 75 ? 'Nearly overhead' : up < 3 ? `On the horizon in the ${compass(place.azimuth)}` : `${up}° up in the ${compass(place.azimuth)}`;
  if (body.role === 'moon' || body.giant) {
    if (place.lit !== null) parts.push(phase(place.lit));
    if (body.giant) parts.push(`${Math.round(place.across)}° across`);
  } else if (!body.star || place.magnitude !== null) {
    if (place.fromSun < 9) parts.push("lost in its sun's glare");
    else if (place.magnitude !== null) parts.push(sunUp && place.magnitude > -4.5 && place.magnitude < 6.2 ? `${brightness(place.magnitude)} once it is dark` : brightness(place.magnitude));
  }
  return `${[where, ...parts].join(', ')}${next ? `; ${next}` : ''}`;
}

/** A world's air in words. */
export function airWords(w: World): string {
  const bar = w.atmosphere ? `, ${pressure(w.atmosphere.pressure)}` : '';
  switch (w.air) {
    case 'none':
      return 'None';
    case 'giant':
      return 'Hydrogen and helium, no ground under them';
    case 'ice giant':
      return 'Hydrogen, helium and methane, no ground under them';
    default: {
      const x = normalizedGases(w.atmosphere!);
      const names = { n2: 'nitrogen', o2: 'oxygen', ar: 'argon', co2: 'carbon dioxide', ch4: 'methane', h2o: 'water vapour', so2: 'sulphur dioxide' } as const;
      const main = (Object.entries(x) as [keyof typeof names, number][])
        .filter(([, v]) => v >= 0.03)
        .sort((a, b) => b[1] - a[1])
        .slice(0, 2)
        .map(([g]) => names[g]);
      return `${capital(main.join(' and '))}${bar}`;
    }
  }
}

function people(w: World): string {
  if (w.people === null) return 'Nothing to stand on';
  return peopleWords(w.people, w.gravity, { free: 'Could live here unprotected', most: 2 });
}

/** How far a body is from the gate's world now, and how long its light takes to come. */
function away(map: SystemBodies, body: SystemBody, now: number): CardRow[] {
  const places = map.places(now);
  const au = length3(sub3(places.get(body.id)!, places.get(map.gate.id)!));
  return [{ label: 'From the gate', value: `${distanceWords(au)} now: light takes ${lightTime(au)}` }];
}

function sky(map: SystemBodies, body: SystemBody, now: number): CardRow[] {
  const place = skyOf(map, body.id, now);
  if (!place) return [];
  const sun = skyOf(map, map.system.star.id, now);
  const hidden = realmOf(map.env) !== null && !map.gate.name;
  const next = soon(map, `horizon ${body.id}`, now, () => nextHorizon(map, body.id, now), (n) => n.at);
  return [{ label: map.gate.name ? 'Over Cheyenne Mountain' : hidden ? 'In the sky above' : "In the gate's sky", value: skyWords(place, body, (sun?.altitude ?? -90) > -4, next && `${next.rises ? 'rises' : 'sets'} ${when(next.at, now)}`) }];
}

const when = (at: number, now: number) => (at - now < 30_000 ? 'now' : `in ${span(at - now)}`);

/**
 * What comes next, found once and kept till it has come (the card is written again each second, and looking through the
 * days ahead for an eclipse takes a while); nothing found, looked for again a minute later.
 */
const ahead = new WeakMap<SystemBodies, Map<string, { from: number; to: number; value: unknown }>>();
function soon<T>(map: SystemBodies, key: string, now: number, find: () => T | null, until: (value: T) => number): T | null {
  const kept = ahead.get(map) ?? new Map<string, { from: number; to: number; value: unknown }>();
  ahead.set(map, kept);
  const had = kept.get(key);
  if (had && now >= had.from && now < had.to) return had.value as T | null;
  const value = find();
  kept.set(key, { from: now, to: value === null ? now + 60_000 : until(value), value });
  return value;
}

/** A star's size, as people can picture it. */
function starSizeWords(star: Star): string {
  if (star.kind === 'black hole') return `${figures(2.95 * star.mass, 2)} km in radius: its point of no return`;
  if (star.radius < 0.001) return `${figures(star.radius * 695_700, 2)} km in radius`;
  if (star.radius < 0.06) return `${figures(star.radius * 109.1, 2)} × Earth's`;
  return `${times(star.radius)} × the Sun's`;
}

/** The card of a body at `now` (server time). */
export function bodyCard(map: SystemBodies, id: string, now: number, gateName?: string): BodyCard {
  const body = map.byId.get(id)!;
  const rows: CardRow[] = [];
  const row = (label: string, value: string) => rows.push({ label, value });
  const kind = bodyKind(map, body);
  const title = body.star && !body.name ? kind : bodyName(map, body, gateName);
  if (body.star) {
    const star = body.star;
    const dead = /^None: (.*)$/.exec(starClass(star));
    if (!dead) row('Class', starClass(star));
    else if (star.kind !== 'black hole') row('What it is', capital(dead[1]!));
    if (star.kind === 'magnetar') row('Danger', 'The deadliest kind of star: its magnetic field tears apart any ship that comes near');
    row(star.kind === 'black hole' ? 'Its disc' : 'Its surface', star.kind === 'black hole' && !star.disc ? 'None: it gives no light' : starTemperature(star).replace(/ \(its disc\)$/, ''));
    row('Size', starSizeWords(star));
    row('Mass', `${times(star.mass)} × the Sun's`);
    row('Light', star.luminosity > 0 ? `${times(star.luminosity)} × the Sun's` : 'None');
    row('Age', `${age(star.age)} years`);
    if (star.spin) row('Turns in', star.spin < 0.1 ? `${figures(star.spin * 1000, 2)} ms` : `${star.spin} s`);
    if (body.orbit) row(Number.isFinite(body.orbit.hours) ? 'Round its twin' : 'Round the system', Number.isFinite(body.orbit.hours) ? `${roundWords(body.orbit.days)}, ${distanceWords(map.system.separation)} apart` : roundWords(body.orbit.days));
    rows.push(...away(map, body, now), ...sky(map, body, now));
    return { title: body.name ?? title, kind: body.name ? kind : capital(shortStar(star)) === title ? 'A star' : star === map.system.star ? "The gate's world's sun" : 'One of its stars', rows };
  }
  const w = body.world!;
  const orbit = body.orbit!;
  const earth = map.gate.name !== undefined;
  const parent = body.parent ? map.byId.get(body.parent)! : null;
  if (body.gate) {
    if (earth) row('The gate', 'Deep under Cheyenne Mountain');
    const clock = skyClock(map.env, map.seed, now);
    const season = seasonNow(map.env, map.seed, now);
    row(earth ? 'Above it' : 'At the gate', `${planetClock(clock.hour)}${season ? `, ${SEASON_LABELS[season].toLowerCase().replace(/^the /, '')}` : ''}`);
  }
  if (parent) {
    row(`From ${bodyName(map, parent, parent.gate ? gateName : undefined)}`, `${figures(orbit.distance * AU_KM, 3)} km`);
    row('Goes round in', `${roundWords(orbit.days)}${Number.isFinite(orbit.hours) ? ` (${span(orbit.hours * 3_600_000)} in the game)` : ''}`);
  } else {
    const pair = map.system.layout === 'close pair' || map.system.layout === 'triple';
    row(pair ? 'From its stars' : 'From its star', distanceWords(orbit.distance));
    row('Its year', `${roundWords(orbit.days)} (${body.gate ? yearLength(yearOf(map.env, map.seed).hours) : span(orbit.hours * 3_600_000)} in the game)`);
  }
  if (body.gate) row('Its day', map.env.day.locked !== undefined ? lockedDay(skyClock(map.env, map.seed, now).sun.altitude) : earth ? `24 h (${duration(map.env.day.minutes)} in the game)` : `${duration(map.env.day.minutes)} in the game`);
  else if (w.day !== null) row('Turns in', w.day > 72 ? roundWords(w.day / 24) : `${figures(w.day, 3)} h`);
  else if (body.role === 'planet') row('Turns', 'One face always to its star');
  const km = `${w.radiusKm > 900 ? w.radiusKm.toLocaleString('en') : figures(w.radiusKm, 3)} km in radius`;
  row('Size', w.radiusKm > 900 && !(earth && body.gate) ? `${figures(w.radiusKm / 6371, 2)} × Earth (${km})` : km);
  if (earth && body.gate) row('Mass', '5.97 × 10²⁴ kg');
  else if (w.mass > 0.0005) row('Mass', `${figures(w.mass, 3)} × Earth`);
  row('Gravity', w.gravity < 0.005 ? 'Next to none' : `${figures(w.gravity, 2)} g`);
  row(w.people === null ? 'At its cloud tops' : 'Warmth', `${w.temperature.toLocaleString('en')} °C`);
  row('Air', airWords(w));
  if (w.rings) row('Rings', capital(body.name === 'Saturn' ? 'bright rings of water ice' : RING_LABELS[w.rings.material].replace(/^bright /, w.rings.ringlets.some((r) => r.opacity > 0.4) ? 'bright ' : 'faint ')));
  if (body.role === 'planet' || body.gate) {
    const own = map.bodies.filter((b) => b.parent === body.id).length;
    row('Moons', own + body.small === 0 ? 'None' : body.small ? `${own + body.small}, ${body.small} of them too small to show` : String(own));
  }
  row('People', people(w));
  if (!body.gate) rows.push(...away(map, body, now), ...sky(map, body, now));
  if (parent && !body.gate && inShadow(map, id, now)) row('Now', `In ${parent.gate ? "its planet's" : `${bodyName(map, parent)}'s`} shadow: its sun eclipsed`);
  const near = soon(map, `nearest ${id}`, now, () => nextNearest(map, id, now), (n) => n.at);
  if (near) row('Nearest the gate', `${when(near.at, now)}: ${distanceWords(near.distance)}`);
  const dark = body.giant || (body.gate && body.parent) ? soon(map, 'eclipse', now, () => nextEclipse(map, now), (n) => n.until) : null;
  if (dark) row('Next hides the sun', dark.at <= now ? `now, for ${span(dark.until - now)} more` : `${when(dark.at, now)}, for ${span(dark.until - dark.at)}`);
  const full = soon(map, `full ${id}`, now, () => nextFull(map, id, now), (at) => at);
  if (full) row('Next full', when(full, now));
  return { title, kind, rows };
}
