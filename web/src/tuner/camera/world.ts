// The world the free camera walks in (CameraTrial.tsx) and the event horizon's tool shows its gate in (Kawoosh.tsx): its sky and its light at a moment, its
// colours; where its gate stands once its planet is made (planet.ts ENV).
import { LORE_SEEDS, LORE_WORLDS, landCover, loreAddress, seededPlanet, starSystem, weatherAt, windSpeed, type Biome, type MoonView, type Rgb, type SkyClock, type Variant, type WeatherKind } from '@stargate/shared';
import { addressPlace } from '../../lib/galaxy/places.ts';
import { galaxyPicture, galaxyTurn, milkyFrom, starCells, starsFrom, sunSeen, turned, type GalaxyStar } from './galaxyStars.ts';
import { GALAXIES, galaxiesFrom, placeIn, type GalaxySeen } from './galaxies.ts';
import { nightGlow, optics, skyExposure, skyLook, starColor } from '../../lib/atmosphere.ts';
import { parseColor } from '../../lib/glPath.ts';
import { decksOf } from '../../lib/skyDecks.ts';
import { weatherAir, weatherLook } from '../../lib/weather.ts';
import { HOME_SLOT, MOON_SLOT, NEAR_MOONS, STAR_CELLS, SUN_CD, STAR_LIGHT, type SkyClose, type SkyGiant, type SkyNow, type SkyPlanet, type SkySun } from './glSky360.ts';
import { airLayers, mistOf, sunLeft } from './air.ts';
import { keepMany, manyHeld } from './skyLight.ts';
import { RADIUS, UP, frameAt, outOf, planetMade, type V3 } from './globe.ts';
import { albedoOf, covered, gateBasis, heavensAt, lawOf, litShare, seenMiddle, systemMapOf, moonPhase, planetAlbedo, planetshine, sunOnMoon, type Heavens, type PhaseLaw } from './heavens.ts';
import { fineGroundOf, fineIf, groundIf, groundOf, letGoFine, neighbourGroundOf, onGround } from './maps/ground.ts';
import { groundLight, groundTurn, moonFace, neighbourLight, neighbourLightsOf, neighboursFrom, planetAsSeen, type AsDrawn, type Neighbour } from './neighbours.ts';
import { latLonOnPlanet, moonSeed } from './otherWorld.ts';
import { HOME_DISC, sunFrom, sunsFrom } from './space.ts';
import { reachOf, spreadOf } from './planetAir.ts';
import { auroraActivity, auroraDance, auroraHeights, auroraKr, auroraLight, auroraOnLand, auroraOval, type AuroraNow } from './aurora.ts';
import type { Colors } from './glTrial.ts';
import { lightOf, reflects, type LandLight } from './light.ts';
import { CHANNELS, type GlobeMap } from './globeMap.ts';
import { CLIMATE } from './climate.ts';
import { BODIES_LIT, MOONS_LIT } from './globeGlsl.ts';
import { BODY, ENV, GATE, GATE_INDEX, GATE_WORLD, GATED, HOME_INDEX, INDEX, LAND, MOON, MOON_OF, SEED, SYSTEM_SEED, WHICH, onPlaced, onWorld, worldOf, type WorldAsked } from './planet.ts';

export { ENV, SEED };
let picked = 0;
const of = (c: Rgb, k = 1): [number, number, number] => [(c.r / 255) * k, (c.g / 255) * k, (c.b / 255) * k];
const STILL_PLANTS = new URLSearchParams(location.search).has('still') || matchMedia('(prefers-reduced-motion: reduce)').matches;
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
/**
 * How far the gate's view is turned from the 2D's (which faces the equator), to its right, radians: where the planet placed it (globe.ts `planet`), its sky
 * turned with it. 0 till the free camera sets it: the event horizon's tool has the 2D's.
 */
let facing = 0;
export const faceTo = (turned: number) => {
  facing = turned;
};
/** The sky's bodies where they really are at a moment (heavens.ts), the gate's latitude its map's, its view turned as the planet placed it. */
let lastHeavens: { time: number; facing: number; heavens: Heavens } | null = null;
/**
 * The page's world in its system (docs/real-sky-plan/10 phase 8): the gate's world's environment and seed, what its system is made from; on another planet,
 * which and how far east of its prime meridian its place is (heavens.ts From; before its planet is made, where one comes down, or its prime meridian).
 */
const systemEnv = () => (GATED ? ENV : GATE_WORLD);
function fromHere(): { index: number; longitude: number; moon?: string } | null {
  if (GATED) return null;
  const up = planetMade()?.place.up ?? LAND;
  // (On a moon, its planet's place and its own id: docs/real-sky-plan/11 phase 5.)
  return { index: INDEX ?? MOON_OF!, longitude: up ? latLonOnPlanet(SEED, up)[1] : 0, ...(MOON ? { moon: MOON } : {}) };
}
function heavensNow(time: number): Heavens {
  if (lastHeavens?.time === time && lastHeavens.facing === facing) return lastHeavens.heavens;
  const heavens = heavensAt(systemEnv(), SYSTEM_SEED, time, planetMade()?.place.latitude ?? ENV.day.latitude, facing, fromHere());
  lastHeavens = { time, facing, heavens };
  return heavens;
}
type SkyThere = SkyNow & { light: LandLight; wind: [number, number, number] };
/** An other sun's light at the planet, by colour, as a share of the sun's: its share, its colour over the sun's (lib/atmosphere.ts starColor), unhidden. */
function sunTint(s: Heavens['suns'][number]): V3 {
  const [own, sun] = [starColor(s.temperature), starColor(ENV.star.temperature)];
  return own.map((c, i) => (s.share * c) / Math.max(1e-6, sun[i]!)) as unknown as V3;
}
/** A moon in its world's shadow, lit only by its world's sunsets all round it: a dim copper. */
const UMBRA: V3 = [0.11, 0.035, 0.012];
/** So much of its full light, by UMBRA's colour, a moon wholly in its world's shadow keeps (glSky360.ts: the home planet's own moons, `u_umbra * 1e-3`). */
const UMBRA_SHARE = 1e-3;
/** The Sun's radius in the sky from Earth, radians: what the game's sky measures its bodies' sizes by (shared MoonView `size`). */
const SUN_SIZE = 0.00465;
/**
 * The sky as it is seen from a place of the planet's ground (`up`: the way there from its middle, as the gate's land has it), in the game's terms (its
 * SkyClock: each body's height, and where it is across and ahead as the ground there lies, x right and z back), from the bodies where they are: the
 * moons from where one stands (as near as they are, they are not quite where they are from the gate), lit as they are from there, as big; how much of
 * the sun a moon hides (`eclipsed`); how much of the sun's light reaches each moon (`lit`: its world's shadow).
 */
function clockFrom(time: number, up: V3): SkyClock & { eclipsed: number; glare: SkyClock['sun']; lit: number[]; heavens: Heavens; giant: SkyGiant | null; suns: SkySun[] } {
  const h = heavensNow(time);
  const frame = frameAt(up);
  const local = (v: V3) => {
    const [across, high, back] = outOf(frame, v);
    return { altitude: (Math.asin(Math.min(1, Math.max(-1, high))) * 180) / Math.PI, across, ahead: -back };
  };
  const eye: V3 = [up[0] * RADIUS, up[1] * RADIUS, up[2] * RADIUS];
  let eclipsed = 0;
  // (The discs before the sun, from the eye: where what is seen of it is, its glare's middle (heavens.ts seenMiddle).)
  const covers: { way: V3; radius: number }[] = [];
  const moons: MoonView[] = h.moons.map((m) => {
    const to = m.at.map((c, i) => c - eye[i]!);
    const far = Math.hypot(...to);
    const way = to.map((c) => c / far) as unknown as V3;
    const wide = m.radius / far;
    covers.push({ way, radius: Math.asin(Math.min(0.9999, wide)) });
    eclipsed = Math.max(eclipsed, covered(h.sunRadius, wide, Math.acos(Math.min(1, Math.max(-1, way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2])))));
    return { ...local(way), illumination: litShare(m.at, eye, h.sun), waxing: m.elongation < Math.PI, size: wide / SUN_SIZE, tint: m.tint };
  });
  // (The ways as the sky has them there: right, up, ahead.)
  const inSky = (v: V3): V3 => {
    const [across, high, back] = outOf(frame, v);
    return [across, high, -back];
  };
  // (The giant it goes round, from where one stands: as near as it is, not quite where it is from the gate; how much of the sun it hides; where the planet's
  // middle is from the eye, and its radius, in the giant's distance (its shadow on the giant).)
  let giant: SkyGiant | null = null;
  if (h.giant) {
    const to = h.giant.at.map((c, i) => c - eye[i]!);
    const far = Math.hypot(...to);
    const way = to.map((c) => c / far) as unknown as V3;
    const wide = Math.min(0.9999, h.giant.radius / far);
    eclipsed = Math.max(eclipsed, covered(h.sunRadius, Math.asin(wide), Math.acos(Math.min(1, Math.max(-1, way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2])))));
    covers.push({ way, radius: Math.asin(wide) });
    const home = inSky(eye.map((c) => -c / far) as unknown as V3);
    giant = { at: inSky(way), wide, axis: inSky(h.giant.axis), meridian: inSky(h.giant.meridian), home: [...home, RADIUS / far], face: h.giant.face };
  }
  // (Its other suns, far enough to be where they are from anywhere on it: a nearer one hiding the sun where they meet.)
  for (const s of h.suns) eclipsed = Math.max(eclipsed, s.hides);
  const suns = h.suns.map((s) => ({ at: inSky(s.way), radius: s.radius, light: sunTint(s), behind: s.behind }));
  return { phase: h.phase, hour: h.hour, sun: local(h.sun), glare: local(seenMiddle(h.sun, h.sunRadius, covers)), moons, starRotation: 0, eclipsed, lit: h.moons.map((m) => sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS)), heavens: h, giant, suns };
}
/** A body's way in the sky as it has them: right, up, ahead. */
const skyWay = (b: { altitude: number; across: number; ahead: number }) => [b.across, Math.sin((b.altitude * Math.PI) / 180), b.ahead] as const;
/** The sky's bodies as it draws them, from where one stands (clockFrom): all of it that moves as the planet turns and everything goes round, nothing of its weather. */
function bodiesThere(clock: ReturnType<typeof clockFrom>) {
  // (Each moon's ground: what it reflects and how it darkens from full; the planet's light on it, its dark side's (planetshine).)
  const reflected = planetReflects();
  const moons = clock.moons.map((m, i) => {
    const { albedo, law, at } = clock.heavens.moons[i]!;
    const shine = planetshine(at, clock.heavens.sun, RADIUS);
    return { at: skyWay(m), size: m.size, tint: m.tint, lit: clock.lit[i] ?? 1, albedo, law, shine: reflected.map((c) => c * shine) as unknown as V3 };
  });
  return {
    sun: skyWay(clock.sun),
    glare: skyWay(clock.glare),
    moons,
    // (The stars where they are among the bodies: from the land's ways to the system's, by columns.)
    stars: clock.heavens.axes.flat(),
    sunRadius: clock.heavens.sunRadius,
    eclipsed: clock.eclipsed,
    giant: clock.giant,
    suns: clock.suns,
    planets: planetsFrom(clock.heavens, null),
  };
}
/**
 * The sky as it was last worked out (`was`: skyAt, its weather and its colours, every so often: dayClock.ts skyEvery), everything in it where it is at
 * this beat's moment, as seen from a place (`up`). Every beat: the sun, the stars and the day's edge stood still between two skies, six a second on world
 * 3000, then hopped 0.03 degrees on (the owner, 2026-12-15: "The planets rotation day/night cycle jumps like the moon used to on their orbit").
 */
export const skyPlaced = (was: SkyThere, time: number, up: V3 = UP): SkyThere => ({ ...was, ...bodiesThere(clockFrom(time, up)) });
/** The sky at a moment, as the game works it out (src/tuner/skies.ts does the same); `there`: elsewhere on the planet than at the gate, its hour and its light with it, the clouds going on (`was`). */
export function skyAt(time: number, kind: WeatherKind, there?: { up: V3; was: SkyNow }): SkyThere {
  const clock = clockFrom(time, there ? there.up : UP);
  const w = weatherAt(ENV, SEED, time, kind);
  // (A moon in its world's shadow gives as little light as it gets: lib/atmosphere.ts by how lit it is.)
  const shown = { ...clock, moons: clock.moons.map((m, i) => ({ ...m, illumination: m.illumination * (clock.lit[i] ?? 1) })) };
  const look = weatherLook(skyLook(weatherAir(ENV, w), shown, null, clock.eclipsed), w);
  const moonless = weatherLook(skyLook(weatherAir(ENV, w), { ...shown, moons: [] }, null, clock.eclipsed), w);
  const decks = decksOf(w, ENV, SEED, BODY);
  const { low, convection } = decks;
  const blown = Math.hypot(...low.wind) || 1;
  const bodies = bodiesThere(clock);
  return {
    ...bodies,
    look,
    picked: there ? there.was.picked : ++picked,
    umbra: ENV.atmosphere.pressure > 0.003 ? UMBRA : [0, 0, 0],
    light: lightOf({ light: of(look.light), moonless: of(moonless.light), sky: parseColor(look.stops[1]!.color).slice(0, 3) as [number, number, number], sun: bodies.sun, moons: bodies.moons, shows: look.sun.shows * (1 - look.overcast.opacity), wash: look.wash }),
    wind: [low.wind[0] / blown, -low.wind[1] / blown, STILL_PLANTS ? 0 : Math.min(0.9, 0.12 + windSpeed(w.wind, w.power) / 22)],
  };
}
let AIR = airLayers(ENV, BODY.scaleHeight * 1000, RADIUS);
/**
 * Another world's air, as it will be once placed in this one's stead (planet.ts setWorld: its own environment, before its gate's place), its light
 * scattered many times worked out aside as the ship nears it (airWorker.ts, skyLight.ts manyValues: some half a second), kept for it: the page placed
 * over it in place does not stop for it (docs/ONE_SYSTEM_PLAN.md phase 3). Without workers (the tests), worked out when it is asked for.
 */
let airWorker: Worker | null = null;
/** A world's air as it will be once placed in this one's stead: as `AIR` is made again then (planet.ts setWorld, its environment before its gate's place). */
export function airOf(asked: WorldAsked) {
  const w = worldOf(asked);
  return airLayers(w.seeded, w.body.scaleHeight * 1000, w.body.radiusKm * 1000);
}
export function airAhead(asked: WorldAsked): () => boolean {
  const air = airOf(asked);
  // (Whether it is kept: without workers, worked out when asked for.)
  const held = () => typeof Worker === 'undefined' || manyHeld(air);
  if (held()) return held;
  airWorker ??= new Worker(new URL('./airWorker.ts', import.meta.url), { type: 'module' });
  airWorker.onmessage = (e: MessageEvent<{ air: typeof air; values: [number, number, number][] }>) => keepMany(e.data.air, e.data.values);
  airWorker.postMessage({ air });
  return held;
}
/** The 3D sky's exposure, a share of the 2D's (glSky360.ts: a day's eye; it adapts from there). */
const EYE = 0.55;
/**
 * The air's own glow at night (airglow: docs/REAL_SKY_PLAN.md phase 4), in its layer's middle, per radius: as bright, straight up, as Earth's (some 1e-4 cd/m², 8e-10
 * of the Sun's light from Earth a steradian), in the colour of the world's air at night (lib/atmosphere.ts nightGlow); none without air.
 */
function airglowOf(): { light: V3; at: [number, number] } {
  const at = AIR.glow;
  const k = ENV.atmosphere.pressure > 0.003 ? 8e-10 / (at[1] * Math.sqrt(Math.PI)) : 0;
  return { light: nightGlow(ENV.atmosphere).map((c) => c * k) as unknown as V3, at };
}
/**
 * Starlight with the zodiacal light and the Milky Way's, on level ground under a clear sky, as a share of the Sun's light from the Earth: some 5e-4 lux of
 * a natural moonless night's 0.001 to 0.002 (Roach and Gordon 1973, The Light of the Night Sky; Kyba et al. 2017), its colour a cool star's.
 */
export const STARLIGHT = 5e-4 / 127_000;
/**
 * The night's own light on level ground, by colour, as a share of the Sun's from the Earth (docs/real-sky-plan/05 phase 5): its airglow's (a glowing shell
 * sends level ground 2 pi times its radiance straight up, its brightening towards the horizon and the air's dimming of it there about even; through the
 * air under it) and the starlight's (STARLIGHT). Earth's: some 6e-4 lux of airglow and 5e-4 of starlight, 0.001 lux; an airless world's, the stars'.
 */
function nightLightOf(): V3 {
  const glow = airglowOf();
  // (Its light per radius times its path straight up, twice its half width over the root of pi: its radiance straight up.)
  const up = 2 * Math.PI * Math.sqrt(Math.PI) * glow.at[1];
  const through = sunLeft(AIR, 0, 1);
  const star = starColor(5000);
  return glow.light.map((c, i) => c * up * through[i]! + STARLIGHT * star[i]!) as unknown as V3;
}
/**
 * Every other body's light on the air and the land (docs/real-sky-plan/05 phase 4), the brightest first, at most BODIES_LIT, as a share of the star's, by
 * colour: its moons' (moonLightsOf); the giant it goes round, a ball of its clouds as Lambert's, as bright full as its kind (heavens.ts giantFace: 2/3
 * of what it reflects, (R/d)² of it), by its phase; its other suns', as much as is not hidden; its system's other planets', as the sky draws them
 * (docs/real-sky-plan/08 phase 5: a tight system's near a red dwarf can outshine a moon). Each its way from the planet's middle; what it is, and which
 * (the sky's moon or sun: its way where the eye is; a planet's its place in the system); bright enough to count by day (a ten-thousandth of the sun's: a
 * second sun, a lit giant).
 */
export type BodyLight = { at: V3; light: V3; kind: 'moon' | 'giant' | 'sun' | 'aurora' | 'planet'; which: number; bright: boolean };
function bodyLightsOf(h: Heavens, aurora: AuroraSky | null = null): BodyLight[] {
  const all: BodyLight[] = moonLightsOf(h).map((m) => ({ ...m, kind: 'moon' as const, bright: false }));
  // (And the aurora's, from where its light comes on the whole at the gate (auroraSkyAt).)
  if (aurora && aurora.land[0] + aurora.land[1] + aurora.land[2] > 0) all.push({ at: aurora.from, light: aurora.land, kind: 'aurora', which: 0, bright: false });
  if (h.giant) {
    const far = Math.hypot(...h.giant.at);
    const way = h.giant.at.map((c) => c / far) as unknown as V3;
    const alpha = Math.acos(Math.max(-1, Math.min(1, -(way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2]))));
    const phase = (Math.sin(alpha) + (Math.PI - alpha) * Math.cos(alpha)) / Math.PI;
    const k = (2 / 3) * (Math.min(0.9999, h.giant.radius / far) ** 2) * phase;
    all.push({ at: way, light: h.giant.face.mean.map((c) => c * k) as unknown as V3, kind: 'giant', which: 0, bright: false });
  }
  h.suns.forEach((s, i) => all.push({ at: s.way, light: sunTint(s).map((c) => c * (1 - s.hidden)) as unknown as V3, kind: 'sun', which: i, bright: false }));
  for (const { p, light } of neighbourLightsOf(h, neighboursNow(), [0, 0, 0], RADIUS, [0, 0, 0], airPhase)) all.push({ at: p.way, light, kind: 'planet', which: p.index, bright: false });
  const lum = (c: V3) => 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  return all
    .filter((b) => lum(b.light) > 0)
    .sort((a, b) => lum(b.light) - lum(a.light))
    .slice(0, BODIES_LIT)
    .map((b) => ({ ...b, bright: lum(b.light) > 1e-4 }));
}
/** How much the air bends light near the horizon, Earth's 1 (its refractivity, by its column and what it is made of). */
let REFRACT = Math.min(2.5, Math.sqrt((optics(ENV.atmosphere).rayleigh[1] / 0.097) * ENV.atmosphere.pressure));
/**
 * Every moon's light on the air and the land (docs/real-sky-plan/05 phase 4), the brightest first, as a share of the star's: as bright as the sky draws it
 * (glSky360.ts: its albedo by its ground times its colour, heavens.ts albedoOf: rock 0.15, ice some 4.7 times that; (R/d)² of it full), by its ground's phase
 * law (heavens.ts moonPhase, lawOf: the Moon's, a quarter 0.09 of its full, where a Lambert ball's (2/3 of it full) had been 0.32), as much of the sun as reaches it (none in the planet's
 * shadow: sunOnMoon); its way from the planet's middle; which it is among the heavens' moons, the sky's too (skyAt's, in the same order). Before, the
 * brightest alone: a second moon is half as bright as the first on most worlds, nine in ten up to 0.9 of it.
 */
function moonLightsOf(h: Heavens): { at: V3; light: V3; which: number }[] {
  const all: { at: V3; light: V3; which: number; k: number }[] = [];
  for (const [i, m] of h.moons.entries()) {
    const far = Math.hypot(...m.at);
    const way = m.at.map((c) => c / far) as unknown as V3;
    // (Its phase angle: between the sun from it and the planet from it.)
    const alpha = Math.acos(Math.max(-1, Math.min(1, -(way[0] * h.sun[0] + way[1] * h.sun[1] + way[2] * h.sun[2]))));
    const k = m.albedo * (m.radius / far) ** 2 * moonPhase(alpha, m.law) * sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS);
    if (k > 0) all.push({ at: way, light: [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint].map((c) => c * k) as unknown as V3, k, which: i });
  }
  return all.sort((a, b) => b.k - a.k).slice(0, MOONS_LIT).map(({ at, light, which }) => ({ at, light, which }));
}
/**
 * How far the eye opens by day (the 2D's curve, lib/atmosphere.ts skyExposure); with no air, as for the same sunlit ground under Earth's: the 2D's curve,
 * with no sky to read, opened it all the way (200 times: 250 times world 3000's), its sun's glare, its stars and its moons blown white and the black of an
 * airless sky a dark blue (P3W-451, 2026-12-13).
 */
const EARTH_AIR = { pressure: 1, gases: { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0, h2o: 0.01, so2: 0 }, dust: 0.05, haze: 0, clouds: 0 };
export let EXPOSED = ENV.atmosphere.pressure > 0 ? skyExposure(ENV) : skyExposure({ ...ENV, atmosphere: EARTH_AIR });
// (Made again for another world placed in this one's stead: planet.ts setWorld, docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => {
  AIR = airLayers(ENV, BODY.scaleHeight * 1000, RADIUS);
  REFRACT = Math.min(2.5, Math.sqrt((optics(ENV.atmosphere).rayleigh[1] / 0.097) * ENV.atmosphere.pressure));
  EXPOSED = ENV.atmosphere.pressure > 0 ? skyExposure(ENV) : skyExposure({ ...ENV, atmosphere: EARTH_AIR });
});
/** What moves round the planet seen from above, or turns as it turns: its light's ways, the bodies that give it, where they are from the gate's ground. */
function bodiesRound(h: Heavens, aurora: AuroraSky | null) {
  return {
    moonLights: moonLightsOf(h),
    bodyLights: bodyLightsOf(h, aurora),
    aurora,
    giant: h.giant && { at: [h.giant.at[0], h.giant.at[1] - RADIUS, h.giant.at[2]] as V3, radius: h.giant.radius, axis: h.giant.axis, meridian: h.giant.meridian, face: h.giant.face },
    suns: h.suns.map((s) => ({ way: s.way, radius: s.radius, light: sunTint(s), behind: s.behind, hidden: s.hidden })),
    sun: h.sun,
    sunRadius: h.sunRadius,
    moons: h.moons.map((m) => ({ at: [m.at[0], m.at[1] - RADIUS, m.at[2]] as V3, radius: m.radius, lit: sunOnMoon(m.at, m.radius, h.sun, h.sunRadius, RADIUS) })),
  };
}
/** How far its clouds have drifted from above, hours. */
const driftAt = (time: number) => (time / 3_600_000) % 1000;
/** What the planet is seen with from above (glSky360.ts): its air, its light, where the sun and the moons are, as the gate's land has them (from its ground, m), as big as they are. */
export function globeAt(time: number, kind: WeatherKind) {
  const h = heavensNow(time);
  const w = weatherAt(ENV, SEED, time, kind);
  const { low, convection } = decksOf(w, ENV, SEED, BODY);
  return {
    ...bodiesRound(h, auroraSkyAt(time, h)),
    airglow: airglowOf(),
    night: nightLightOf(),
    // (The weather's fog and blown dust in the air near the ground: air.ts mistOf.)
    mist: mistOf(w),
    refract: REFRACT,
    air: AIR,
    star: starColor(ENV.star.temperature).map((c) => c * ENV.star.insolation) as unknown as V3,
    // (Less than the 2D's: its curve whitens a bright blue sky, this one keeps it blue, so the same exposure ran it into its shoulder, the sun's aureole a white blot.)
    exposure: EXPOSED * EYE,
    cover: Math.min(1, Math.max(low.cover, 0.9 * convection.share, ENV.atmosphere.clouds * 0.9)),
    drift: driftAt(time),
  };
}
export type GlobeNow = ReturnType<typeof globeAt>;
/** A seasonal land's summer look (shared calendar.ts SEASONAL_BIOMES). */
const SUMMER: Partial<Record<Biome, Variant>> = { forest: 'mixed', taiga: 'spruce', tundra: 'summer', savanna: 'green' };
/** As the 2D scene paints its world in its summer: where its gate stands, once its planet is made (planet.ts ENV). */
function coloursOf(): Colors {
  const cover = landCover({ ...ENV, variant: SUMMER[ENV.biome] ?? ENV.variant }, SEED);
  return { grass: of(cover.grass), soil: [0.4, 0.325, 0.22], leaf: of(cover.forest, 1.3), leaf2: of(cover.forest, 1.02), rock: of(cover.rock), tuft: of(cover.grass, 1.1), moss: of(cover.grass, 0.78), bark: [0.29, 0.21, 0.155], floor: [0.33, 0.25, 0.155] };
}
export const COLORS: Colors = coloursOf();
onPlaced(() => {
  Object.assign(COLORS, coloursOf());
  lastHeavens = null;
});

/** What the planet reflects on the whole (planetReflects), once a planet's map. */
let reflectedBy: { map: GlobeMap | null; albedo: V3 } | null = null;
onPlaced(() => {
  reflectedBy = null;
});
/**
 * What the planet reflects on the whole, by colour (heavens.ts planetAlbedo): its light on its moons' dark sides (planetshine, docs/real-sky-plan/05 phase 4).
 * Its open sea, its ice and its land by their shares of its map's face (each cell as much of the ball as it covers); its ice where its summer stays under
 * freezing, as its far land has it (globeGlsl.ts: -1 °C; on a world without water its caps alone, kit.ts); its land as its colours reflect on the whole
 * (light.ts reflects: its grass, its woods, its soil, its rock); under its air (air.ts: its gas's scattering, its dust's and its haze's as much as they
 * send light back, what they all take) and its clouds where it has them (their share, the world's: Environment's `clouds`).
 */
export function planetReflects(): V3 {
  const map = planetMade()?.map ?? null;
  if (reflectedBy && reflectedBy.map === map) return reflectedBy.albedo;
  let [all, sea, ice] = [0, 0, 0];
  if (map) {
    const { size, cells, climate, kit } = map;
    const water = !kit.noWater && map.land.sea > 0;
    const cold = kit.noWater ? kit.caps : -1;
    for (let f = 0; f < 6; f++)
      for (let j = 0; j < size; j++)
        for (let i = 0; i < size; i++) {
          const [a, b] = [(2 * i + 1) / size - 1, (2 * j + 1) / size - 1];
          const w = (1 + a * a + b * b) ** -1.5;
          const c = (f * size + j) * size + i;
          all += w;
          if (cells[c * CHANNELS + 1]! + (climate[c * CLIMATE] ?? 0) < cold) ice += w;
          else if (water && cells[c * CHANNELS]! < 0) sea += w;
        }
  }
  const lands = [COLORS.grass, COLORS.leaf2, COLORS.soil, COLORS.rock];
  const land = [0, 1, 2].map((c) => lands.reduce((s, l) => s + reflects(l[c]!), 0) / lands.length) as unknown as V3;
  const albedo = planetAlbedo({
    sea: all ? sea / all : 0,
    ice: all ? ice / all : 0,
    land,
    clouds: ENV.atmosphere.pressure > 0 ? ENV.atmosphere.clouds : 0,
    air: AIR,
  });
  reflectedBy = { map, albedo };
  return albedo;
}

/**
 * The world's star system, for its aurora (its space weather, its oval, whether it goes round a giant) and its other planets: its gate's world's; on another
 * planet, that planet its own (its body, no giant).
 */
let systemFor: { env: typeof ENV; system: ReturnType<typeof starSystem> } | null = null;
const systemNow = () => {
  if (systemFor?.env !== ENV) {
    const system = starSystem(systemEnv(), SYSTEM_SEED);
    systemFor = { env: ENV, system: GATED ? system : { ...system, planet: BODY, giant: null } };
  }
  return systemFor.system;
};
/** Which ground is a planet's (maps/ground.ts): the gate's world's its own seed's, another's by its place in the system. */
const groundKey = (index: number) => (index === GATE_INDEX ? null : index);
const groundThere = (index: number) => (index === GATE_INDEX ? groundIf(SYSTEM_SEED) : groundIf(SYSTEM_SEED, index));
/** The page's own world's ground, for its disc from far out: the gate's world's, or another planet's as fine as it comes. */
const homeGround = () => (GATED ? groundIf(SYSTEM_SEED) : (fineIf(SYSTEM_SEED, WHICH!) ?? groundIf(SYSTEM_SEED, WHICH!)));
/** Its ground asked for at once (a page come to by ship draws it from far out: docs/real-sky-plan/10 phase 8), and whether it is there. */
export const homeGroundAsk = () => void (GATED ? groundOf(SYSTEM_SEED) : neighbourGroundOf(SYSTEM_SEED, WHICH!));
export const homeGroundReady = () => homeGround() !== null;
/**
 * Its other planets as worlds of their own (neighbours.ts), once a world: what each reflects by colour, how its light goes with its phase; once its ground
 * is baked (maps/ground.ts), those from it, and what its disc shows of it (docs/real-sky-plan/08 phase 2). Worked out again as each ground comes.
 */
let neighboursFor: { env: typeof ENV; own: Neighbour[]; list: Neighbour[]; came: number } | null = null;
let groundsCame = 0;
onGround(() => groundsCame++);
const neighboursNow = () => {
  // (From the gate's world as its seed makes it, as every page of its system has them: docs/real-sky-plan/10 phase 8.)
  // (From a moon, every planet, its own among them: docs/real-sky-plan/11 phase 5.)
  if (neighboursFor?.env !== ENV) neighboursFor = { env: ENV, own: neighboursFrom(starSystem(GATE_WORLD, SYSTEM_SEED), GATE_WORLD, SYSTEM_SEED, MOON ? -1 : INDEX), list: [], came: -1 };
  if (neighboursFor.came !== groundsCame) {
    neighboursFor.came = groundsCame;
    neighboursFor.list = neighboursFor.own.map((n) => {
      const g = n.own && groundThere(n.index);
      return g ? groundLight(n, g.mean) : n;
    });
  }
  return neighboursFor.list;
};
/**
 * The grounds of the planets the sky shows big enough to see them on (docs/real-sky-plan/10 phase 6: some GROUND_FROM pixels across, `focal` the view's, px):
 * each asked for, in the background after all else (maps/ground.ts: its map, then its small cube, in a worker, some 2 s each); the gate's world's own for
 * its disc from far out. Never the others': most worlds bake nothing for their neighbours. None for the Earth's: the real planets are no worlds of ours.
 */
export const GROUND_FROM = 4;
/**
 * And one of them drawn some FINE_FROM pixels across (docs/real-sky-plan/10 phase 7: its small cube's texels some 2 pixels each there) from its finer ground
 * (maps/ground.ts `fineGroundOf`: as fine as the gate's world's, some 2 s in a worker, made next), let go under FINE_TO.
 */
export const FINE_FROM = 250;
export const FINE_TO = 150;
export function askShownGrounds(planets: readonly SkyPlanet[], focal: number): void {
  if (ENV.world === 'earth') return;
  for (const p of planets) {
    // (A moon's, its own world's: docs/real-sky-plan/11 phase 1.)
    if (p.moon !== undefined) {
      const px = 2 * p.wide * focal;
      if (px >= FINE_FROM) fineGroundOf(SYSTEM_SEED, p.moon);
      else if (px < FINE_TO) letGoFine(SYSTEM_SEED, p.moon);
      if (!p.ground && px >= GROUND_FROM) neighbourGroundOf(SYSTEM_SEED, p.moon, true);
      continue;
    }
    if (p.index === null) continue;
    const px = 2 * p.wide * focal;
    // (The gate's world, from another planet: its own ground is as fine already.)
    const key = p.index < 0 ? WHICH : groundKey(p.index);
    if (key !== null && p.index >= 0 && px >= FINE_FROM) fineGroundOf(SYSTEM_SEED, key);
    else if (key !== null && p.index >= 0 && px < FINE_TO) letGoFine(SYSTEM_SEED, key);
    if (p.ground || px < GROUND_FROM) continue;
    if (key === null) groundOf(SYSTEM_SEED);
    else neighbourGroundOf(SYSTEM_SEED, key, true);
  }
}
/** Within so many of a planet's radii its moons are drawn round it, though its pull does not hold the eye (CameraTrial.tsx PREPARE_FROM: its page made ahead draws them). */
const MOONS_FROM = 3000;
/** The faintest a planet is drawn: the faintest star's (glSky360.ts starsAt: the 7.5th magnitude), as a share of the Sun's light from Earth. */
const FAINTEST = STAR_LIGHT * 10 ** (-0.4 * 7.5);
/** How a planet's light lies over its disc by its phase (planetAir.ts spreadOf), so many steps from full to new, each worked out the first time it is asked for. */
const SPREAD_STEPS = 48;
const spreads = new WeakMap<AsDrawn, V3[]>();
function spreadAt(n: AsDrawn, alpha: number): V3 {
  let table = spreads.get(n);
  if (!table) spreads.set(n, (table = []));
  const at = (Math.min(Math.PI, Math.max(0, alpha)) / Math.PI) * SPREAD_STEPS;
  const k = Math.min(SPREAD_STEPS - 1, Math.floor(at));
  const step = (i: number) => (table[i] ??= spreadOf(n.air, n.lambert, n.mean, (i / SPREAD_STEPS) * Math.PI));
  const [a, b, t] = [step(k), step(k + 1), at - k];
  return [0, 1, 2].map((c) => a[c]! + (b[c]! - a[c]!) * t) as unknown as V3;
}
/**
 * A planet with air by its phase as its own air lays its light (planetAir.ts spreadOf, over its full's), by colour; none, a moon or a Lambert ball. At a
 * crescent its air's light forward round its limb, as its own page draws its land from out there: World 3000 from Moon b's sphere 148 degrees from full,
 * some 0.11 of its full where Lambert's had 0.018 (docs/real-sky-plan/11 phase 5, Option A). Its whole as bright full as its geometric albedo, as before.
 */
export function airPhase(n: AsDrawn, alpha: number): V3 | null {
  if (!n.air || n.lambert || n.law) return null;
  const [s, f] = [spreadAt(n, alpha), spreadAt(n, 0)];
  return [s[0] / f[0], s[1] / f[1], s[2] / f[2]];
}
/**
 * The page's own world as the sky draws its system's other planets, from far out: as every other planet's page draws it (neighbours.ts planetAsSeen, its
 * ground's mean once baked), so that nothing of it changes as the ship goes over from one page to the next (docs/real-sky-plan/10 phase 8).
 */
/**
 * The sky's own stars (docs/real-sky-plan/12, the night sky's first): the galaxy's round the system, where its gate's address puts it as the galaxy map
 * does (lib/galaxy/places.ts), as bright as they are from there (galaxyStars.ts), the canon worlds' own suns among them where theirs put them; turned into
 * the system's ways by its own turn (galaxyTurn), baked into the sky's cells (glSky360.ts starsAt) once a page; and the Milky Way's light from there, in
 * rows under them (milkyAt, the night sky's second), the turn with it; the galaxies near enough to be seen (galaxies.ts, the night sky's third). A world of
 * another galaxy's (shared lore.ts: Pegasus, Ida, Destiny) at a place of its own there, its stars and band as ours are made, the Milky Way among the
 * galaxies; one whose address is nowhere, none (its sky keeps the stars it had).
 */
// (The system's, from its gate's address: kept when another world of it is placed in the page's stead, planet.ts setWorld.)
let galaxyCells: { picture: Uint8Array; turn: number[]; galaxies: GalaxySeen[] } | null | undefined;
export function galaxySky(): { picture: Uint8Array; turn: number[]; galaxies: GalaxySeen[] } | null {
  if (galaxyCells !== undefined) return galaxyCells;
  // (A world of another galaxy's (shared lore.ts) at a place of its own there, its galaxy made as ours is: the night sky's third.)
  const lore = LORE_WORLDS.find((w) => LORE_SEEDS[w.name]?.[0] === SYSTEM_SEED);
  const home = GALAXIES.find((g) => g.id === (lore?.galaxy ?? 'milky-way')) ?? GALAXIES[0]!;
  const place = home.id === 'milky-way' ? addressPlace(GATE.address) : placeIn(SYSTEM_SEED);
  if (!place) return (galaxyCells = null);
  const stars: GalaxyStar[] = starsFrom(place);
  for (const w of LORE_WORLDS) {
    if (home.id !== 'milky-way') break;
    const seed = LORE_SEEDS[w.name]?.[0];
    if (w.galaxy !== 'milky-way' || seed === undefined || seed === SYSTEM_SEED) continue;
    const at = addressPlace(loreAddress(w, seed).address);
    if (!at) continue;
    const { star } = starSystem(seededPlanet(seed), seed);
    const seen = sunSeen(place, at, star.luminosity, star.temperature);
    if (seen) stars.push(seen);
  }
  const turn = galaxyTurn(SYSTEM_SEED);
  // (And the Milky Way's light from there, in the galaxy's own ways: the night sky's second.)
  const cells = starCells(stars.map((s) => ({ ...s, way: turned(turn, s.way) })), STAR_CELLS);
  // (And the galaxies near enough to be seen from there, in the system's ways.)
  const galaxies = galaxiesFrom(home, place).map((g) => ({ ...g, way: turned(turn, g.way), axis: turned(turn, g.axis) }));
  return (galaxyCells = { picture: galaxyPicture(cells, STAR_CELLS, milkyFrom(place)), turn, galaxies });
}
/**
 * A moon's page's own world's dust's phase law (heavens.ts lawOf), or none: its land lit so from high up (glTrial.ts u_dust), as every other page draws its
 * ball (docs/real-sky-plan/11 phase 5, Option A).
 */
export const homeDust = (): PhaseLaw | null => (MOON ? lawOf(systemMapOf(GATE_WORLD, SYSTEM_SEED).byId.get(MOON)?.surface ?? 'rock') : null);
let homeKept: { ground: unknown; drawn: AsDrawn } | null = null;
let homeSeen: Neighbour | null = null;
function homeDrawn(): AsDrawn {
  const ground = homeGround();
  if (homeKept?.ground !== ground || !homeKept) {
    // (A moon's page, its moon as every other page draws it: `asPlanet`, docs/real-sky-plan/11 phase 5.)
    if (MOON) {
      const surface = systemMapOf(GATE_WORLD, SYSTEM_SEED).byId.get(MOON)?.surface ?? 'rock';
      homeKept = { ground, drawn: moonDrawn(albedoOf(surface), lawOf(surface)) };
      return homeKept.drawn;
    }
    homeSeen ??= planetAsSeen(starSystem(GATE_WORLD, SYSTEM_SEED), GATE_WORLD, SYSTEM_SEED, HOME_INDEX);
    homeKept = { ground, drawn: ground ? groundLight(homeSeen, ground.mean) : homeSeen };
  }
  return homeKept.drawn;
}
/**
 * Its system's other planets in its sky (docs/real-sky-plan/08 phases 1 to 3): each where heavens.ts has it, as big as it is there, its light at the eye as
 * its own world makes it (neighbours.ts neighbourLight: what it reflects, by its phase, the light it gets, its size) as a share of the star's at the planet;
 * how its air lays it over its disc and round it (planetAir.ts: its air, its ground's mean, and its whole by its phase, `spreadAt`); its ground once baked,
 * turned as it is now. One fainter than the faintest star drawn is left out. Seen from `eye` (phase 6: m, from the planet's middle, in its land's frame;
 * null its middle): each from there, and past HOME_DISC of its radii the planet itself among them, as they are drawn (its ground in the sky's last place).
 */
export function planetsFrom(h: Heavens, eye: V3 | null): SkyPlanet[] {
  const all = neighboursNow();
  const star = starColor(ENV.star.temperature).map((c) => c * ENV.star.insolation);
  const lum = (c: readonly number[]) => 0.2126 * c[0]! + 0.7152 * c[1]! + 0.0722 * c[2]!;
  const from: V3 = eye ?? [0, 0, 0];
  const sunFar = Math.hypot(...h.sun.map((c, i) => c * h.sunFar - from[i]!));
  const list: (SkyPlanet & { far: number })[] = neighbourLightsOf(h, all, planetReflects(), RADIUS, from, airPhase).flatMap(({ n, p, way, far, wide, alpha, light, shine }) => {
    if (lum(light.map((c, i) => c * star[i]!)) < FAINTEST) return [];
    // (Its ground on its disc, turned as it is now, in its place among the sky's grounds: its own among the system's other planets; its finer one near.)
    const g = n.own && groundThere(n.index);
    const turn = g ? groundTurn(p.axis, p.meridian, g.frame) : null;
    const ground = g ? { slot: all.indexOf(n), of: g, turn: turn! } : null;
    const f = n.own && (n.index === GATE_INDEX ? g : fineIf(SYSTEM_SEED, n.index));
    const near = f ? { slot: 0, of: f, turn: groundTurn(p.axis, p.meridian, f.frame) } : null;
    const { air, lambert, mean } = n;
    return [{ index: n.own ? p.index : null, at: way, wide: Math.asin(wide), sun: p.sun, light, before: far < sunFar, air, lambert, mean, spread: spreadAt(n, alpha), reach: reachOf(air), shine, ground, near, far }];
  });
  // (The moons of the planet whose pull holds the eye round it, as many as the sky draws, the biggest-looking first: phase 7.)
  // (Or of the one it nears, within MOONS_FROM of its radii, as that planet's own page draws them: docs/real-sky-plan/10 phase 8.)
  const off = (p: Heavens['planets'][number]) => Math.hypot(...p.way.map((c, i) => c * p.far - from[i]!));
  const nearest = h.planets.reduce<Heavens['planets'][number] | undefined>((best, p) => (off(p) / p.radius < (best ? off(best) / best.radius : MOONS_FROM) ? p : best), undefined);
  const held = h.planets.filter((p) => off(p) < p.sphere).sort((a, b) => a.sphere - b.sphere)[0] ?? nearest;
  const host = held && all.find((n) => n.index === held.index);
  // (Each moon as a planet is drawn (docs/real-sky-plan/11 phase 1): its light by its phase, as lit as its planet lets it, its planet's on its dark side;
  // its own ground on it once baked (its world of our own: otherWorld.ts worldOfMoon), turned as it turns, its face to its planet; finer near.)
  const sunAt = h.sun.map((c) => c * h.sunFar);
  const sunR = h.sunRadius * h.sunFar;
  const moons: (SkyPlanet & { far: number })[] = [];
  const asPlanet = (m: Heavens['moons'][number] | Heavens['planets'][number]['moons'][number], of: { at: readonly number[]; radius: number; sun: V3; light: number; reflects: V3; umbra: V3 }, own?: number): { at: V3; radius: number; light: V3 } => {
    const toPlanet = of.at.map((c, i) => c - m.at[i]!);
    const toSun = sunAt.map((c, i) => c - m.at[i]!);
    const [sunFarM, planetFar] = [Math.hypot(...toSun), Math.hypot(...toPlanet)];
    const apart = Math.acos(Math.max(-1, Math.min(1, toSun.reduce((sum, c, i) => sum + c * toPlanet[i]!, 0) / (sunFarM * planetFar))));
    // (In its planet's shadow as much as the planet hides its sun from it: covered by it, wholly in its shadow, partly in its penumbra; there its world's
    // sunsets' light all round it, a dim copper, if its world has air.)
    const lit = 1 - covered(Math.asin(Math.min(0.9999, sunR / sunFarM)), Math.asin(Math.min(0.9999, of.radius / planetFar)), apart);
    const shadowed = (light: V3) => light.map((c, i) => c * (lit + (1 - lit) * of.umbra[i]! * UMBRA_SHARE)) as unknown as V3;
    const n = moonDrawn(m.albedo, m.law);
    const onPlanet = { at: toPlanet.map((c) => -c / of.radius) as unknown as V3, radius: m.radius / of.radius, light: shadowed(neighbourLight(n, apart, of.light, Math.min(0.9999, m.radius / planetFar))) };
    const to = m.at.map((c, i) => c - from[i]!);
    const mFar = Math.hypot(...to);
    if (!(mFar > m.radius)) return onPlanet;
    const way = to.map((c) => c / mFar) as unknown as V3;
    const wide = Math.min(0.9999, m.radius / mFar);
    const alpha = Math.acos(Math.max(-1, Math.min(1, -(of.sun[0] * way[0] + of.sun[1] * way[1] + of.sun[2] * way[2]))));
    const light = shadowed(neighbourLight(n, alpha, of.light, wide));
    if (lum(light.map((c, i) => c * star[i]!)) < FAINTEST) return onPlanet;
    // (Its planet's light on its dark side, as the planet's on its own moons: planetshine.)
    const k = planetshine(m.at.map((c, i) => c - of.at[i]!) as unknown as V3, of.sun, of.radius);
    // (Its face to its planet: its prime meridian the way to it, square to its axis.)
    const faces = moonFace(m.axis, toPlanet);
    const g = groundIf(SYSTEM_SEED, m.id);
    const f = fineIf(SYSTEM_SEED, m.id);
    moons.push({
      index: null,
      moon: m.id,
      ...(own !== undefined ? { ownMoon: own } : {}),
      at: way,
      wide: Math.asin(wide),
      sun: of.sun,
      light,
      before: mFar < sunFar,
      air: null,
      lambert: false,
      mean: g ? g.mean : n.mean,
      spread: spreadAt(n, alpha),
      reach: reachOf(null),
      shine: of.reflects.map((c) => c * k) as unknown as V3,
      ground: g ? { slot: 0, of: g, turn: groundTurn(m.axis, faces, g.frame) } : null,
      near: f ? { slot: 0, of: f, turn: groundTurn(m.axis, faces, f.frame) } : null,
      far: mFar,
    });
    return onPlanet;
  };
  // (The page's own world's moons, from space: docs/real-sky-plan/11 phase 1. Under it the sky's moons as ever, glSky360.ts u_moons.)
  if (eye) {
    const umbra = ENV.atmosphere.pressure > 0.003 ? UMBRA : ([0, 0, 0] as V3);
    h.moons.forEach((m, i) => asPlanet(m, { at: [0, 0, 0], radius: RADIUS, sun: h.sun, light: 1, reflects: planetReflects(), umbra }, i));
  }
  if (held && host) {
    const pAt = held.way.map((c) => c * held.far);
    // (In its shadow a moon keeps its world's sunsets' light all round it, a dim copper, if its world has air; else none.)
    const umbra = host.own && host.own.env.atmosphere.pressure > 0.003 ? UMBRA : ([0, 0, 0] as V3);
    const closeMoons: SkyClose['moons'] = held.moons.map((m) => asPlanet(m, { at: pAt, radius: held.radius, sun: held.sun, light: held.light, reflects: host.reflects, umbra }));
    // (The planet itself, close: its relief as its finer ground has it, the sun's size from it, its moons' light and shadows on it, its air's own glow.)
    const it = list.find((p) => p.index === held.index);
    if (it) {
      const fine = it.near?.of.top ?? 0;
      const glow = glowOf(host);
      it.close = { relief: fine / held.radius, sun: Math.asin(Math.min(0.9999, sunR / Math.hypot(...sunAt.map((c, i) => c - pAt[i]!)))), moons: closeMoons.slice(0, NEAR_MOONS), glow: glow.light, glowAt: glow.at };
    }
  }
  // (Every other planet's moons, and the giant's, wherever they are seen from, as bright as they are there: drawn from the faintest star's light up, as
  // points of light far off (the owner, 2026-12-14: "In the sky, every possibly visible bodys should be visible"; docs/real-sky-plan/05, a giant's other
  // moons). Each by its planet's light, its planet's on its dark side.)
  for (const p of h.planets) {
    if (p === held || !p.moons.length) continue;
    const n = all.find((x) => x.index === p.index);
    if (!n) continue;
    const umbra = n.own && n.own.env.atmosphere.pressure > 0.003 ? UMBRA : ([0, 0, 0] as V3);
    const pAt = p.way.map((c) => c * p.far);
    for (const m of p.moons) asPlanet(m, { at: pAt, radius: p.radius, sun: p.sun, light: p.light, reflects: n.reflects, umbra });
  }
  const giant = h.giant;
  if (giant) {
    const toSun = sunAt.map((c, i) => c - giant.at[i]!);
    const n = Math.hypot(...toSun);
    const sun = toSun.map((c) => c / n) as unknown as V3;
    for (const m of giant.moons) asPlanet(m, { at: giant.at, radius: giant.radius, sun, light: 1, reflects: giant.face.mean, umbra: [0, 0, 0] });
  }
  // (As many as the sky draws, the biggest-looking first, each its ground in a place of its own after the planets'.)
  moons.sort((a, b) => b.wide - a.wide).splice(NEAR_MOONS);
  moons.forEach((m, k) => {
    if (m.ground) m.ground = { ...m.ground, slot: MOON_SLOT + k };
  });
  list.push(...moons);
  const far = Math.hypot(...from);
  if (far > HOME_DISC * RADIUS) {
    const n = homeDrawn();
    const way = from.map((c) => -c / far) as unknown as V3;
    const alpha = Math.acos(Math.max(-1, Math.min(1, -(h.sun[0] * way[0] + h.sun[1] * way[1] + h.sun[2] * way[2]))));
    const g = homeGround();
    const basis = gateBasis(planetMade()?.place.latitude ?? ENV.day.latitude, facing);
    // (Its ground turned by its prime meridian: the gate's, or so far west of the place on another planet.)
    const lon = fromHere()?.longitude ?? 0;
    const east = [basis.axis[1] * basis.meridian[2] - basis.axis[2] * basis.meridian[1], basis.axis[2] * basis.meridian[0] - basis.axis[0] * basis.meridian[2], basis.axis[0] * basis.meridian[1] - basis.axis[1] * basis.meridian[0]];
    const prime = basis.meridian.map((c, i) => c * Math.cos(lon) - east[i]! * Math.sin(lon)) as unknown as V3;
    const ground = g ? { slot: HOME_SLOT, of: g, turn: groundTurn(basis.axis, prime, g.frame) } : null;
    const wide = RADIUS / far;
    list.push({ index: ENV.world === 'earth' ? null : -1, at: way, wide: Math.asin(wide), sun: h.sun, light: neighbourLight(n, alpha, 1, wide, airPhase(n, alpha)), before: far < sunFar, air: n.air, lambert: n.lambert, mean: n.mean, spread: spreadAt(n, alpha), reach: reachOf(n.air), shine: [0, 0, 0], ground, far });
  }
  // (One finer ground is drawn, the widest-looking body's that has one: the others' small ones.)
  const widest = list.filter((p) => p.near).sort((a, b) => b.wide - a.wide)[0];
  for (const p of list) if (p.near && p !== widest) p.near = null;
  // (The farthest drawn first, the nearer over it: a moon before its planet, a planet before another.)
  return list.sort((a, b) => b.far - a.far).map(({ far: _, ...p }) => p);
}
/**
 * Another planet's air's own glow at night (airglow), as its world makes it (air.ts airLayers, lib/atmosphere.ts nightGlow): as bright straight up as the
 * planet's own would be, the Earth's (some 1e-4 cd/m²), its light a radius of its layer's middle, a share of the Sun's light from Earth a steradian; its layer's
 * middle and half width, its radii. None without air.
 */
const glows = new WeakMap<Neighbour, { light: V3; at: [number, number] }>();
function glowOf(n: Neighbour): { light: V3; at: [number, number] } {
  let g = glows.get(n);
  if (g) return g;
  const own = n.own;
  if (!own || own.env.atmosphere.pressure <= 0.003) g = { light: [0, 0, 0], at: [0, 1] };
  else {
    const at = airLayers(own.env, own.body.scaleHeight * 1000, own.body.radiusKm * 1000).glow;
    const k = 8e-10 / (at[1] * Math.sqrt(Math.PI));
    g = { light: nightGlow(own.env.atmosphere).map((c) => c * k) as unknown as V3, at };
  }
  glows.set(n, g);
  return g;
}
/** A moon of another planet as the sky draws it: airless, as bright full as its ground (heavens.ts albedoOf), darkening from full by its law; kept by its ground. */
const moonsDrawn = new Map<string, AsDrawn>();
function moonDrawn(albedo: number, law: PhaseLaw): AsDrawn {
  const key = `${albedo}:${law.join(':')}`;
  let n = moonsDrawn.get(key);
  if (!n) moonsDrawn.set(key, (n = { geometric: [albedo, albedo, albedo], law, air: null, lambert: false, mean: [albedo, albedo, albedo] }));
  return n;
}
/**
 * The sky's bodies from the eye out in space (docs/real-sky-plan/10 phase 6; m, from the planet's middle, in its land's frame), in the sky's ways there (`up`:
 * the planet's up under the eye): the sun where it is from there and as big, its light there beside the planet's; its other suns the same; its planets.
 */
export function skyFrom(h: Heavens, eye: V3, up: V3): Pick<SkyNow, 'sun' | 'glare' | 'sunRadius' | 'sunLight' | 'suns' | 'planets'> {
  const frame = frameAt(up);
  const inSky = (v: V3): V3 => {
    const [across, high, back] = outOf(frame, v);
    return [across, high, -back];
  };
  const sun = sunFrom(h, eye);
  const suns = sunsFrom(h, eye).map((s, i) => ({ at: inSky(s.way), radius: s.radius, light: sunTint({ ...h.suns[i]!, share: s.share }), behind: s.behind }));
  // (Its glare from its middle: what hides it out here is not worked out yet.)
  return { sun: inSky(sun.way), glare: inSky(sun.way), sunRadius: sun.radius, sunLight: sun.light, suns, planets: planetsFrom(h, eye) };
}
/** A moon's face to its planet (neighbours.ts, which a page loads only through here). */
export { moonFace, moonSeed };
/** The sky's bodies at a moment (heavens.ts), for skyFrom. */
export const heavensFor = (time: number): Heavens => heavensNow(time);
/** The star system as its map has it, the gate's world's, as the sky is made from it (the jumper's nav: navList.ts). */
export const systemMap = () => systemMapOf(systemEnv(), SYSTEM_SEED);
/**
 * The planet's sky from above as it was last worked out (`g`, globeAt: its air, its weather), its light and every body round it where they are at this
 * beat's moment: the day's edge on it goes round smoothly as it turns, as they do (before, its moons and its giant alone: skyPlaced).
 */
export function placedAt(g: GlobeNow, time: number): GlobeNow {
  const h = heavensNow(time);
  return { ...g, ...bodiesRound(h, auroraSkyAt(time, h)), drift: driftAt(time) };
}

/**
 * The aurora at a moment (aurora.ts, docs/real-sky-plan/05 phase 5), or none: no air to glow (under 0.05 bar, as the 2D's), no field and not a giant's moon.
 * Its oval the system's (every star's wind in it), its strength its space weather, its breakups, its heights by its air, its lines' light by what its air is.
 */
export function auroraAt(time: number): AuroraNow | null {
  if (ENV.atmosphere.pressure <= 0.05) return null;
  const system = systemNow();
  const activity = auroraActivity(system, SYSTEM_SEED, time);
  const oval = auroraOval(activity, system.planet.oval, system.giant !== null);
  if (!oval) return null;
  const dance = auroraDance(SEED, time, activity);
  return { ...oval, activity, dance, kr: auroraKr(activity, dance), heights: auroraHeights(activity, BODY.scaleHeight), light: auroraLight(ENV, SUN_CD), seed: SEED };
}
/**
 * The aurora as the sky draws it and lights the land by it: itself; its magnetic pole and the way away from the sun (the gate's land's frame, from the planet's
 * middle); its light at the gate (aurora.ts auroraOnLand): on level ground, as a share of the star's light by colour as every body's is, from the way it comes
 * from on the whole (its light on a face turned to it, so much that level ground has what it does); its light over the sky's upper half, a steradian, in the
 * sky's units (the eye's meter's). Worked out again every two seconds of its time (it changes over minutes).
 */
export type AuroraSky = { now: AuroraNow; pole: V3; night: V3; land: V3; from: V3; sky: V3 };
let auroraKept: { key: number; env: typeof ENV; facing: number; sky: AuroraSky | null } | null = null;
function auroraSkyAt(time: number, h: Heavens): AuroraSky | null {
  const key = Math.floor(time / 2000);
  // (Its night's side where it is now, as the planet turns under it: kept with the rest, its oval hopped every two seconds.)
  if (auroraKept?.key === key && auroraKept.env === ENV && auroraKept.facing === facing) return auroraKept.sky && { ...auroraKept.sky, night: h.sun.map((c) => -c) as unknown as V3 };
  const now = auroraAt(time);
  let sky: AuroraSky | null = null;
  if (now) {
    const pole = gateBasis(planetMade()?.place.latitude ?? ENV.day.latitude, facing).axis;
    const night = h.sun.map((c) => -c) as unknown as V3;
    const on = auroraOnLand(now, UP, pole, night, RADIUS / 1000);
    const star = starColor(ENV.star.temperature).map((c) => c * ENV.star.insolation);
    // (On a face turned to it as much as level ground's share: never more than three times level ground's, from low down.)
    const facingUp = Math.max(1 / 3, on.from[1]);
    const land = on.light.map((c, i) => c / facingUp / Math.max(1e-9, star[i]!)) as unknown as V3;
    sky = { now, pole, night, land, from: on.from, sky: on.sky };
  }
  auroraKept = { key, env: ENV, facing, sky };
  return sky;
}

// (Another world placed in this one's stead, in place: what was kept of this one let go, made again for the next as it is asked for. planet.ts setWorld,
// docs/ONE_SYSTEM_PLAN.md phase 1.)
onWorld(() => {
  lastHeavens = null;
  reflectedBy = null;
  systemFor = null;
  neighboursFor = null;
  groundsCame = 0;
  homeKept = null;
  homeSeen = null;
  auroraKept = null;
});
