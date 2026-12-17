// What facts.ts does not tell of a seed: its ground's rock and colours, its history, its bodies' places and what comes next, its wet ground, its gusts and its
// flashes; worlds set by hand; Earth; gates driven at random. `more.jsonl`, `earth.jsonl`, `dials.jsonl`.
import {
  EARTH_ENVIRONMENT, EMPTY_WORLD, GLYPHS, addressGlyphs, checkAddress, flashPace, flashesOf, giantCycle, globeLand, groundWetness, gustFactor, gustIntensity, historyOf, inShadow, landCover,
  lightningAt, nextEclipse, nextFull, nextHorizon, nextLightning, nextNearest, nextWakeAt, rainRate, raisersOf, resolveEnvironment, rockOf, routeKind, seasonOf, seasonTemperature, seasonTurn,
  seededAddress, seededEnvironment, seededPlanet, seededRandom, skyClock, skyOf, spellMs, squallsBetween, starSystem, step, stormFlashes, sunlightOn, systemBodies, systemMs, systemSky, tidesOf,
  variantOf, weatherAt, withSeason, type Environment, type GateEvent, type GateWorld, type HistoryFacts, type PlanetInfo, type SystemBodies, type WeatherKind,
} from '@stargate/shared';
import { MOMENTS, STORED } from './facts.ts';
import type { Out } from './out.ts';

export function more(out: Out, many: number): void {
  const put = out.lines('more');
  for (const seed of new Set([...STORED, ...Array.from({ length: many }, (_, k) => k + 1)])) put(moreOf(seed));
  out.lines('earth')(earth());
  dials(out);
}

/** Where every body is and looks, and what it does next. */
const bodiesAt = (map: SystemBodies, now: number) => {
  const places = map.places(now);
  return map.bodies.map((b) => ({
    id: b.id, angle: b.orbit ? b.orbit.at(now) : 0, place: places.get(b.id), facing: b.facing(now), dark: inShadow(map, b.id, now),
    nearest: nextNearest(map, b.id, now), full: nextFull(map, b.id, now),
  }));
};

function moreOf(seed: number) {
  const env = seededPlanet(seed);
  const system = starSystem(env, seed);
  const body = system.planet;
  const map = systemBodies(system, env, seed);
  const { raisers, steadied } = raisersOf(env, seed);
  const land = globeLand(env, seed, body, system.star.age);
  const facts: HistoryFacts[] = [
    { regime: body.regime, gravity: body.gravity, coldLand: true, sea: land.sea, steadied },
    { regime: body.regime, gravity: body.gravity, coldLand: false, sea: land.sea, steadied },
    { regime: 'plates', gravity: 1, coldLand: true, sea: 0.4, steadied: false, warmth: 8, water: 2, longSea: 'high' },
    { regime: 'plates', gravity: 1, coldLand: true, sea: 0.7, steadied: true, iceAges: 'mild', longSea: 'low' },
  ];
  const now = MOMENTS[seed % MOMENTS.length]! + (seed % 97) * 1_234_567;
  const weather = weatherAt(env, seed, now);
  const kind = (['rain', 'storm', 'snow', 'fog', 'few'] as WeatherKind[])[seed % 5]!;
  const set = byHand(env, seed);
  return {
    seed, now,
    address: seededAddress(seed),
    again: seededAddress(seed, (a) => a === seededAddress(seed).address),
    rock: rockOf(env, seed), variant: variantOf(env, seed), season: seasonOf(env, seed),
    cover: landCover(env, seed),
    history: facts.map((f) => ({ facts: f, history: historyOf(env, seed, f) })),
    tides: tidesOf(body, raisers),
    cycle: system.giant ? giantCycle(system.giant) : null,
    turn: seasonTurn(env, seed, now), look: withSeason(env, seed, now).variant ?? null, land: seasonTemperature(env, seed, now),
    stars: systemSky(system, env, seed, now),
    places: bodiesAt(map, now),
    horizons: seed % 5 ? [] : map.bodies.filter((b) => b.role !== 'moon' || b.skyMoon !== undefined).map((b) => nextHorizon(map, b.id, now)),
    weather, forced: { kind, weather: weatherAt(env, seed, now, kind) },
    falls: rainRate(weather), sunlight: sunlightOn(env, weather, skyClock(env, seed, now).sun.altitude), pace: [systemMs(env), spellMs(env)],
    ground: groundWetness(env, seed, now), soaked: groundWetness(env, seed, now, kind),
    gusts: [0.22, 0.5, 0.8].map((i) => gustFactor(seed, now, i)), swing: gustIntensity(weather.wind, weather.power),
    squalls: squallsBetween(seed, now, now + 90_000),
    flashes: stormFlashes(seed, now, now + 40_000, 0.2 + 0.1 * (seed % 9), weather.power),
    far: flashesOf({ seed, salt: 500, strength: 0.6, direction: seed % 6, middle: 15.5, spread: 5.5, rate: 0.055 * flashPace(weather.power) }, now, now + 60_000),
    lightning: [0, 20, 40].map((k) => lightningAt(env, seed, now + k * 100, 0.9, weather.power)), next: nextLightning(env, seed, now, 0.5, weather.power),
    hand: { env: set, resolved: resolveEnvironment(set, seed), back: seededEnvironment(set, seed).day, rock: rockOf(set, seed), system: starSystem(set, seed), eclipse: nextEclipse(systemBodies(starSystem(set, seed), set, seed), now) },
  };
}

const pickOf = (random: () => number) => <T>(list: readonly T[]): T => list[Math.floor(random() * list.length)]!;

/** A world as the full editor could set it. */
function byHand(env: Environment, seed: number): Environment {
  const random = seededRandom(seed, 9001);
  const pick = pickOf(random);
  const kinds = ['main', 'brown dwarf', 'white dwarf', 'giant', 'supergiant', 'wolf-rayet', 'neutron star', 'pulsar', 'magnetar', 'black hole'] as const;
  const layout = pick(['single', 'close pair', 'wide pair', 'triple'] as const);
  const stars = {
    layout,
    stars: Array.from({ length: 1 + Math.floor(random() * 3) }, () => {
      const kind = random() < 0.5 ? 'main' : pick(kinds);
      return { kind, ...(kind === 'main' && random() < 0.7 ? { temperature: 2400 + Math.round(random() * 20_000) } : {}), ...(kind === 'black hole' ? { disc: random() < 0.6, view: pick(['edge', 'face'] as const) } : {}) };
    }),
    ...(random() < 0.4 ? { separation: 0.05 + 100 * random() ** 4 } : {}),
  };
  const giant = {
    ...(random() < 0.7 ? { kind: pick(['jovian', 'saturnian', 'ice', 'neptunian'] as const) } : {}), ...(random() < 0.5 ? { size: 45 + Math.round(random() * 570) } : {}),
    ...(random() < 0.5 ? { color: pick(['#c04060', '#2f8f5f', '#808080', '#3050f0']) } : {}), ...(random() < 0.5 ? { tilt: Math.round(random() * 60) } : {}),
    ...(random() < 0.6 ? { storm: random() < 0.7 } : {}),
    ...(random() < 0.6 ? { rings: random() < 0.3 ? ('none' as const) : { ...(random() < 0.5 ? { material: pick(['icy', 'rocky', 'metallic'] as const) } : {}), ...(random() < 0.5 ? { width: 0.4 } : {}), ...(random() < 0.5 ? { open: 0.3 } : {}) } } : {}),
  };
  return {
    ...env, world: 'chosen',
    ...(random() < 0.4 ? { giant: random() < 0.2 ? 'none' : giant } : {}), ...(random() < 0.6 ? { stars } : { star: { temperature: 4000 + Math.round(random() * 5000), insolation: 1 } }),
    ...(random() < 0.3 ? { year: { hours: 100, tilt: 30, offset: 0.25 } } : {}), ...(random() < 0.3 ? { body: { radius: 1.3 } } : {}),
  } as Environment;
}

function earth() {
  const env = EARTH_ENVIRONMENT;
  const system = starSystem(env, 0);
  const map = systemBodies(system, env, 0);
  return {
    env, system, bodies: map.bodies, biome: variantOf(env, 0),
    moments: MOMENTS.map((now) => ({
      now, clock: skyClock(env, 0, now), stars: systemSky(system, env, 0, now), places: bodiesAt(map, now),
      sky: map.bodies.map((b) => [b.id, skyOf(map, b.id, now)]), horizon: nextHorizon(map, 'moon', now), weather: weatherAt(env, 0, now),
    })),
  };
}

/** Four gates, one of them hidden: mostly what leads somewhere is pressed, now and then anything. */
function dials(out: Out): void {
  const put = out.lines('dials');
  const planets = new Map<number, PlanetInfo>([3000, 114, 41, 6].map((seed, k) => [k + 1, { id: k + 1, ...seededAddress(seed), dialMode: k % 2 ? 'earth' : 'dhd', hasIris: k !== 2, hidden: k === 3 }]));
  put({ planets: [...planets.values()], routes: [...planets.values()].flatMap((a) => [...planets.values()].map((b) => routeKind(a, b))), checked: ['aBcDeF', 'aBcDe', 'aacDeF', 'ABcDeF', '?BcDeF'].flatMap((a) => [1, 2, 3, 99].map((poo) => checkAddress(a, poo))) });
  const known = new Map([...planets].filter(([, p]) => !p.hidden));
  const random = seededRandom(20_261_217, 5);
  const pick = pickOf(random);
  let world: GateWorld = EMPTY_WORLD;
  let now = 1_000_000;
  const told = (event: GateEvent) => {
    const r = step(world, event, { now, planets: r0(), findHidden: (address) => (planets.get(4)!.address === address ? planets.get(4) : undefined) });
    world = r.world;
    put({ now, event, cues: r.cues, changed: r.changed, outcome: r.outcome, world });
  };
  // (A hidden world is among the planets once it is found.)
  const r0 = () => (Object.values(world.gates).some((g) => g.peer === 4 || g.planetId === 4) ? planets : new Map([...known, [4, planets.get(4)!]]));
  const aims = new Map<number, number>();
  for (let k = 0; k < 1600; k++) {
    const planetId = random() < 0.02 ? 9 : pick([1, 1, 1, 2, 2, 2, 3, 4]);
    const gate = world.gates[planetId];
    if (!gate || gate.phase === 'idle') aims.set(planetId, pick([1, 2, 3, 4]));
    const whole = [...addressGlyphs(planets.get(aims.get(planetId) ?? 1)!.address), planets.get(planetId)?.poo ?? 1];
    const enter: GateEvent = { type: 'enterWormhole', planetId, ...(random() < 0.15 ? { behind: true } : {}), ...(random() < 0.15 ? { vortex: true } : {}) };
    const press: GateEvent = { type: 'pressActivate', planetId, ...(random() < 0.5 ? { canCloseInbound: true } : {}) };
    const glyph: GateEvent = { type: 'pressGlyph', planetId, glyph: whole[Math.max(gate?.dialed.length ?? 0, gate?.queued.length ?? 0) % 7]! };
    const odd = random() < 0.12;
    const event: GateEvent = odd
      ? pick<GateEvent>([enter, press, { type: 'toggleIris', planetId }, { type: 'toggleIris', planetId }, { type: 'pressGlyph', planetId, glyph: pick(GLYPHS).id }, { type: 'queueGlyphs', planetId, glyphs: whole.slice(0, 3) }, { type: 'tick' }])
      : gate?.phase === 'open' || gate?.phase === 'opening' ? (random() < 0.8 ? enter : press)
      : gate?.phase === 'locked' || gate?.phase === 'failed' || gate?.queued.length === 7 ? (random() < 0.5 ? press : { type: 'tick' })
      : planets.get(planetId)?.dialMode === 'earth' && random() < 0.5 ? { type: 'queueGlyphs', planetId, glyphs: whole }
      : glyph;
    told(event);
    const wake = nextWakeAt(world);
    now = wake !== null && random() < 0.6 ? Math.max(now + 1, wake) : now + Math.floor(random() * (random() < 0.03 ? 40_000 : 900));
  }
}
