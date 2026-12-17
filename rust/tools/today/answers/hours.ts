// A world's sky and light at hours, in weathers and from places that no view was taken at: what the sky's program and the land's are told (web/src/tuner/camera/
// glSky360.ts, with a card that only takes it down), how far the eye opens, the light on the land. A process a world, as samples.ts. `hours/<own seed>.jsonl`.
import { LAG, seasonAt, seededRandom, yearPhase, type WeatherKind } from '@stargate/shared';
import { mistAtEye, mistVeil, sunOnLand } from '../../../../web/src/tuner/camera/air.ts';
import { frameAt, gateOff, planet, RADIUS, spaceAt, UP, type V3 } from '../../../../web/src/tuner/camera/globe.ts';
import { type Aloft, Sky360, type SkyNow } from '../../../../web/src/tuner/camera/glSky360.ts';
import { groundLight, reflects, starLight } from '../../../../web/src/tuner/camera/light.ts';
import { ENV, GATED, SEED, SYSTEM_SEED, WHICH } from '../../../../web/src/tuner/camera/planet.ts';
import { leavesNow } from '../../../../web/src/tuner/camera/canopy.ts';
import { COVERS, N_COVERS, season, tonesNow, TONES_EACH, WOODED } from '../../../../web/src/tuner/camera/cover.ts';
import { landsGround } from '../../../../web/src/tuner/camera/foot.ts';
import { coversAt, woodedAt } from '../../../../web/src/tuner/camera/land.ts';
import { COLORS, faceTo, globeAt, heavensFor, homeDust, skyAt, skyFrom, skyPlaced } from '../../../../web/src/tuner/camera/world.ts';
import { MOMENTS } from './facts.ts';
import type { Out } from './out.ts';

const CASES = 16;
const KINDS: WeatherKind[] = ['clear', 'cloudy', 'fog', 'storm', 'dust', 'scattered', 'snow'];
const ORBIT_FROM = 100_000;

/** The sky's light on the land, a table made up: no card has made one. */
export const tableAt = (k: number, c: number) => Math.fround((0.01 + (0.2 * (k % 64)) / 63) * (1 - (0.3 * Math.floor(k / 64)) / 15) * (1 + 0.1 * c));

/** A card that takes down the numbers it is told; what it is asked for, it makes up. */
function card(told: Record<string, number[]>, read: [below: number, sky: number]) {
  const put = (name: string, v: ArrayLike<number>) => void (told[name] = Array.from(v));
  return new Proxy({}, {
    get: (_, how: string) => {
      if (/^[A-Z]/.test(how)) return how;
      const m = /^uniform(\d|Matrix\d)(f|i|ui)v?$/.exec(how);
      if (m) return (name: string, ...v: unknown[]) => put(name, how.startsWith('uniformMatrix') ? (v[1] as number[]) : how.endsWith('v') ? (v[0] as ArrayLike<number>) : (v as number[]));
      if (how === 'clientWaitSync') return () => 'ALREADY_SIGNALED';
      if (how === 'checkFramebufferStatus') return () => 'FRAMEBUFFER_COMPLETE';
      if (how === 'getBufferSubData') return (_t: unknown, _o: number, to: Float32Array) => to.forEach((_v, k) => (to[k] = read[k < to.length / 2 ? 0 : 1]!));
      if (how === 'readPixels') return (...a: unknown[]) => { const to = a.at(-1); if (to instanceof Float32Array) to.forEach((_v, k) => (to[k] = tableAt(k >> 2, k % 4))); };
      return () => ({});
    },
  }) as unknown as WebGL2RenderingContext;
}
const NAMES = new Proxy({}, { get: (_, name: string) => name }) as Record<string, WebGLUniformLocation>;

export function hours(out: Out): void {
  const p = planet();
  faceTo(p.place.facing);
  const put = out.lines(`hours/${SEED}`);
  const random = seededRandom(SEED, 9200);
  const dayMs = ENV.day.minutes * 60_000;
  put({ system: SYSTEM_SEED, which: WHICH === null ? null : String(WHICH), place: p.place.up, facing: p.place.facing });
  for (let k = 0; k < CASES; k++) {
    const time = MOMENTS[k % 3]! + (Math.floor(random() * 300) + k / CASES) * dayMs;
    const kind = KINDS[Math.floor(random() * KINDS.length)]!;
    put(hour(time, k % 2 ? 'clear' : kind, k, random));
  }
}

/** What the land reflects there, of its covers as they are told (glTrial.ts `landAround`, its own lines: it can be asked of no other). */
function reflected(k: number) {
  const [x, z] = [400 * Math.cos(k) * k, 400 * Math.sin(k) * k];
  const { shares, north } = coversAt(x, z, 20 * k, 0);
  const wooded = Math.min(1, Math.max(0, woodedAt(x, z, 20 * k)));
  const tones = tonesNow(ENV, SEED, season.phase - 0.25 - LAG);
  const { floor, rock } = COLORS;
  const tone = (cover: number, t: number, c: number) => north * tones[(cover * TONES_EACH + t) * 3 + c]! + (1 - north) * tones[((N_COVERS + cover) * TONES_EACH + t) * 3 + c]!;
  const [ground, canopy] = [[0, 0, 0], [0, 0, 0]];
  let woods = 0;
  for (let i = 0; i < N_COVERS; i++) {
    const s = shares[i]!;
    if (!(s > 0)) continue;
    const lays = landsGround(COVERS[i]!);
    const w = s * WOODED[COVERS[i]!];
    woods += w;
    for (let c = 0; c < 3; c++) {
      const [soil, grass] = [tone(i, 2, c), tone(i, 0, c)];
      ground[c]! += s * (lays === 'litter' ? 0.6 * floor[c]! + 0.4 * soil : lays === 'grass' ? 0.2 * soil + 0.8 * grass : lays === 'rock' ? rock[c]! : lays === 'snow' ? 0.93 : soil);
      canopy[c]! += w * tone(i, 1, c);
    }
  }
  return { shares: Array.from(shares), north, wooded, light: ground.map((g, c) => reflects(Math.min(1, Math.max(0, g + ((woods > 0 ? canopy[c]! / woods : g) - g) * wooded)))) };
}

function eyeOf(k: number, time: number, random: () => number): { up: V3; y: number; aloft: boolean } {
  const way = (off: number): V3 => { const a = random() * 2 * Math.PI; return [Math.sin(off) * Math.cos(a), Math.cos(off), Math.sin(off) * Math.sin(a)]; };
  if (k % 4 === 0) return { up: UP, y: 1.7, aloft: false };
  if (k % 4 === 1) return { up: way(3000 / RADIUS), y: 900 + 4000 * random(), aloft: true };
  if (k % 4 === 2) return { up: way(0.2 + 2.5 * random()), y: 20_000 + 70_000 * random(), aloft: true };
  // (Out in space: over the world, far from it, by another planet.)
  const h = heavensFor(time);
  if (k === 7) return { up: way(1), y: 450 * RADIUS, aloft: true };
  if (k === 11 && h.planets.length) {
    const near = h.planets[Math.floor(random() * h.planets.length)]!;
    const side = way(1);
    const at = near.way.map((c, i) => c * near.far + side[i]! * near.radius * 12);
    const far = Math.hypot(...at);
    return { up: at.map((c) => c / far) as unknown as V3, y: far - RADIUS, aloft: true };
  }
  return { up: way(0.5 + random()), y: 150_000 + 3 * RADIUS * random(), aloft: true };
}

function hour(time: number, kind: WeatherKind, k: number, random: () => number) {
  season.phase = seasonAt(ENV, SEED, 0) === null ? 0.25 + LAG : yearPhase(ENV, SEED, time);
  const { up, y, aloft } = eyeOf(k, time, random);
  const [globe, home] = [globeAt(time, kind), skyAt(time, kind)];
  const afar = aloft && gateOff(up) > 5000;
  let sky: SkyNow = afar ? skyPlaced(skyAt(time, kind, { up, was: home }), time, up) : skyPlaced(home, time);
  if (y > ORBIT_FROM) sky = { ...sky, ...skyFrom(heavensFor(time), up.map((c) => c * (RADIUS + y)) as unknown as V3, afar ? up : UP) };
  const high = Math.max(0, y - 400);
  const eye: Aloft = { up, y, high, space: aloft ? spaceAt(high) : 0, globe };
  const told: Record<string, number[]> = {};
  const read: [number, number] = [0.02 * random(), 0.1 * random()];
  const sky360 = new Sky360(card(told, read), () => ({ p: {} as WebGLProgram, u: NAMES }));
  const round = { reflects: 0.05 + 0.3 * random(), lamps: k % 5 === 1 ? [1e-5, 2e-5, 1e-5] : [0, 0, 0], room: k % 6 === 3 ? { share: 0.7, lux: 40, day: 0.2, lighting: false } : { share: 0, lux: 0, day: 0 } };
  Object.assign(sky360, { landReflects: round.reflects, lampLight: round.lamps, room: round.room, dust: homeDust() });
  const turn = random() * 2 * Math.PI;
  const way = [1, 0, 0, 0, 1, 0, 0.6 * Math.sin(turn), -0.3, 0.6 * Math.cos(turn)];
  // (Three beats: the sky's picture asked for, then read; the eye opening as it goes.)
  const beats: { at: number; adapt: number; lift: number; scale: number }[] = [];
  const clock = performance.now;
  for (const at of [100, 350, 1100]) {
    performance.now = () => at;
    sky360.see(eye, sky);
    const its = sky360 as unknown as { starsLift: number; meter: { scale: number } };
    beats.push({ at, adapt: sky360.adapt, lift: its.starsLift, scale: its.meter.scale });
    for (const n of Object.keys(told)) delete told[n];
    sky360.draw(sky, way, aloft ? eye : null);
  }
  performance.now = clock;
  const drawnAt = (sky360 as unknown as { view: { drawnAt: number } }).view.drawnAt;
  const over = 2500 * random();
  const open = globe.exposure * sky360.adapt;
  const bodies = globe.bodyLights.map((b) => ({ at: (b.kind === 'moon' ? sky.moons[b.which]?.at : b.kind === 'giant' ? sky.giant?.at : b.kind === 'sun' ? sky.suns?.[b.which]?.at : null) ?? ([b.at[0], b.at[1], -b.at[2]] as V3), light: b.light }));
  const high_ = over / RADIUS;
  const dry = (planet().map.kit?.noWater ?? 0) > 0.5;
  const lit = starLight({ sun: sky.sun, bodies, star: globe.star, eclipsed: sky.eclipsed, through: (s) => sunOnLand(globe.air, high_, s, dry), sky: (s) => sky360.skyLightOn(globe.air, high_, s)!, eye: open, night: globe.night });
  const light = { ...lit, ...mistVeil(mistAtEye(globe.mist, y), lit) };
  const around: V3 = [0.1, 0.12, 0.08];
  for (const n of ['u_map', 'u_water', 'u_climate', 'u_tiles', 'u_where', 'u_fade', 'u_mapFocus', 'u_levelReach', 'u_levelSeen', 'u_through', 'u_skyLight', 'u_manyTimes', 'u_skyView', 'u_aurora', 'u_planetAirs', 'u_planetGrounds', 'u_planetNear', 'u_starCells', 'u_farAirs', 'u_here', 'u_chart', 'u_land', 'u_sea', 'u_toMap', 'u_mistFog', 'u_mistDust', 'u_view']) delete told[n];
  return {
    time, kind, up, y, high, aloft: aloft ? eye.space : null, frame: frameAt(up), gated: GATED, read, round, look: way.slice(6), beats, drawnAt, told, hour: heavensFor(time).hour,
    light: { over, from: light.from, direct: light.direct, ambient: light.ambient, ground: groundLight(light, around) }, cover: globe.cover, night: sky.look.night,
    aurora: globe.aurora && { pole: globe.aurora.pole, night: globe.aurora.night, land: globe.aurora.land, from: globe.aurora.from, sky: globe.aurora.sky },
    planets: sky.planets!.length, leaves: Array.from(leavesNow(tonesNow(ENV, SEED, season.phase - 0.25 - LAG), tonesNow(ENV, SEED, 0))), reflected: reflected(k),
  };
}
