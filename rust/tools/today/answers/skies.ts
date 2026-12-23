// What the sky and its light are made from, of a system alone: its worlds' airs and what they do to light, their auroras, the sky's bodies at a few moments from
// the gate's world, from its other planets and their moons (web/src/tuner/camera/{air,skyLight,planetAir,aurora,heavens}.ts). `airs.jsonl`, `heavens.jsonl`.
import { seededPlanet, seededRandom, starSystem, systemBodies, weatherAt, type Environment, type PlanetBody, type WeatherKind } from '@stargate/shared';
import { nightGlow, optics, skyExposure, skyLook, starColor, sunAbove } from '../../../../web/src/lib/atmosphere.ts';
import { airLayers, airMassTable, mistAtEye, mistOf, mistVeil, sunLeft, sunOnLand, TABLE } from '../../../../web/src/tuner/camera/air.ts';
import { auroraActivity, auroraDance, auroraHeights, auroraKr, auroraLight, auroraOnLand, auroraOval } from '../../../../web/src/tuner/camera/aurora.ts';
import { covered, gateBasis, heavensAt, hillOf, planetAlbedo, planetshine, seenMiddle, sunOnMoon, type From } from '../../../../web/src/tuner/camera/heavens.ts';
import { airOf } from '../../../../web/src/tuner/camera/neighbours.ts';
import { worldOfPlanet } from '../../../../web/src/tuner/camera/otherWorld.ts';
import { spreadOf } from '../../../../web/src/tuner/camera/planetAir.ts';
import { manyTable, skyLightAt } from '../../../../web/src/tuner/camera/skyLight.ts';
import { addressPlace } from '../../../../web/src/lib/galaxy/places.ts';
import { galaxySkyOf } from '../../../../web/src/tuner/camera/galaxySky.ts';
import { gateOfSeed } from '../../../../web/src/tuner/camera/gates.ts';
import { MOMENTS, STORED } from './facts.ts';
import type { Out } from './out.ts';

const SUN_CD = 127_000;
const ALTITUDES = [-20, -7, -0.4, 0.1, 5, 40, 88];

export function skies(out: Out, many: number): void {
  const [airs, heavens] = [out.lines('airs'), out.lines('heavens')];
  for (const seed of new Set([...STORED, ...Array.from({ length: many }, (_, k) => k + 1)])) {
    const env = seededPlanet(seed);
    const system = starSystem(env, seed);
    airs({ seed, ...aired(env, system.planet, seed, STORED.includes(seed)) });
    system.planets.forEach((_, k) => {
      const own = worldOfPlanet(seed, k);
      if (own && own.env.atmosphere.pressure > 0.003) airs({ seed, planet: k, ...aired(own.env, own.body, own.seed, false) });
    });
    for (const told of heavensOf(seed, env)) heavens({ seed, ...told });
  }
}

function aired(env: Environment, body: PlanetBody, seed: number, whole: boolean) {
  const random = seededRandom(seed, 9100);
  const [scale, radius] = [body.scaleHeight * 1000, body.radiusKm * 1000];
  const air = airLayers(env, scale, radius);
  const seen = airOf(env, body);
  const [high, sun] = [random() ** 3 * air.top, 2 * random() - 1];
  const now = MOMENTS[seed % 3]!;
  const kinds: WeatherKind[] = ['fog', 'dust', 'rain', 'clear'];
  const system = starSystem(seededPlanet(seed), seed);
  const activity = random();
  const oval = auroraOval(activity, body.oval ?? null, system.giant !== null);
  const dance = auroraDance(seed, now, activity);
  const light = auroraLight(env, SUN_CD);
  const aurora = oval && { ...oval, activity, dance, kr: auroraKr(activity, dance), heights: auroraHeights(activity, body.scaleHeight), light, seed };
  const [, , axis] = ((b) => [b.meridian, b.east, b.axis])(gateBasis(60 * random(), 1));
  const sunny = skyLook(env, { phase: 0, hour: 0, sun: { altitude: 3, across: 0, ahead: 1 }, moons: [], starRotation: 0 } as never, null, 0.3);
  return {
    optics: optics(env.atmosphere), star: starColor(env.star.temperature), glow: nightGlow(env.atmosphere), exposure: skyExposure(env), above: ALTITUDES.map((a) => sunAbove(env, a)),
    night: sunny.night, overcast: sunny.overcast.opacity,
    layers: air, high, sun, left: sunLeft(air, high, sun), land: sunOnLand(air, high, sun, true),
    row: Array.from(airMassTable(air).subarray(37 * TABLE.sun * 4, 37 * TABLE.sun * 4 + TABLE.sun * 4)).filter((_, k) => k % 60 < 4),
    mist: kinds.map((k) => { const m = mistOf(weatherAt(env, seed, now, k)); return [m, mistAtEye(m, 120), mistVeil(mistAtEye(m, 120), { direct: [1, 0.8, 0.5], ambient: [0.1, 0.2, 0.3], from: [0.3, 0.6, 0.2] })]; }),
    ...(whole ? (() => { const t = manyTable(air); return { many: [0.1, 0.4].map((h) => t.at(h * air.top, 0.3)), sky: [[0, 0.5], [0.2 * air.top, -0.05], [0, 1]].map(([h, s]) => skyLightAt(air, h!, s!, t)) }; })() : {}),
    seen, spread: [0, 1, 2.6].map((a) => [spreadOf(seen, false, [0.1, 0.2, 0.3], a), spreadOf(null, false, [0.1, 0.2, 0.3], a), spreadOf(null, true, [0.1, 0.2, 0.3], a)]),
    albedo: planetAlbedo({ sea: 0.5, ice: 0.1, land: [0.1, 0.2, 0.3], clouds: env.atmosphere.clouds, air }),
    aurora: env.atmosphere.pressure > 0.05 ? aurora : null, activity, weather: auroraActivity(system, seed, now),
    ...(aurora && env.atmosphere.pressure > 0.05 ? { pole: axis, onLand: auroraOnLand(aurora as never, [0, 1, 0], axis!, [0.6, -0.8, 0], body.radiusKm) } : {}),
  };
}

function heavensOf(seed: number, env: Environment) {
  const random = seededRandom(seed, 9101);
  const system = starSystem(env, seed);
  const map = systemBodies(system, env, seed);
  const moons = map.bodies.filter((b) => b.role === 'moon' && !b.gate);
  const froms: (From | null)[] = [null, null];
  system.planets.forEach((p, index) => { if (!p.gate) froms.push({ index, longitude: 6 * random() - 3 }); });
  for (const m of moons.slice(0, 4)) froms.push({ index: system.planets.findIndex((p) => p.id === m.parent), longitude: 6 * random() - 3, moon: m.id });
  return froms.map((from, k) => {
    const [now, latitude, facing] = [MOMENTS[k % 3]! + random() * 4e8, 170 * random() - 85, 6 * random() - 3];
    return { from, now, latitude, facing, heavens: heavensAt(env, seed, now, latitude, facing, from) };
  });
}

/** Discs over discs, as many as there are cases. */
export function discs(out: Out): void {
  const random = seededRandom(1, 9102);
  const put = out.lines('discs');
  const way = () => { const v = [random() - 0.5, random() - 0.5, random() - 0.5]; const l = Math.hypot(...v); return v.map((c) => c / l) as [number, number, number]; };
  for (let k = 0; k < 400; k++) {
    const [a, b, apart] = [0.01 + random() * 0.05, random() * 0.08, random() * 0.12];
    const sun = way();
    const covers = Array.from({ length: 1 + (k % 2) }, () => ({ way: ((v) => v.map((c, i) => c * 0.04 + sun[i]!) as [number, number, number])(way()), radius: 0.02 + 0.03 * random() })).map((c) => ({ ...c, way: c.way.map((v) => v / Math.hypot(...c.way)) as [number, number, number] }));
    const moon = sun.map((c, i) => -c * 4e8 + (way()[i]! * 9e6)) as [number, number, number];
    put({ a, b, apart, covered: covered(a, b, apart), sun, covers, middle: seenMiddle(sun, 0.03, covers), moon, on: sunOnMoon(moon, 1.7e6, sun, 0.0047, 6.4e6), shine: planetshine(moon, sun, 6.4e6), hill: hillOf(1e9 * a, b, 300) });
  }
}

/** A few systems' night skies whole, and where many gates are. */
export function nights(out: Out, many: number): void {
  const put = out.lines('nights');
  for (let seed = 1; seed <= many; seed++) put({ seed, place: addressPlace(gateOfSeed(seed).address) });
  for (const seed of [3000, 41, 66]) {
    const { picture, turn, galaxies } = galaxySkyOf({ seed, address: gateOfSeed(seed).address })!;
    out.raw(`nights/${seed}`, picture);
    put({ seed, place: addressPlace(gateOfSeed(seed).address), turn, galaxies: galaxies.sort((a, b) => a.mag - b.mag) });
  }
}
