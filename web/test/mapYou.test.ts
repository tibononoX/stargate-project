// Where the player is on Play in 3D's star system map, out in space too, and the body whose pull holds them (src/tuner/camera/maps/you.ts; the owner,
// 2026-12-14: "it needs to show you where you are at all times, now in the star system too. It also will need to tell you which planet you are
// 'referenced' in"). Its wiring read as text: the map needs a page.
import { readFileSync } from 'node:fs';
import { AU_KM, planetBody, seededPlanet, starSystem, systemBodies, type SystemBodies, type Vec3 } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { layoutOf, scenePlaces, type MapLayout } from '../src/lib/starMap.ts';
import { heavensAt } from '../src/tuner/camera/heavens.ts';
import { PIN, pinned, roomOf, spreadAt, spreadOf, youPlace, type YouInSpace } from '../src/tuner/camera/maps/you.ts';
import { bodiesOf } from '../src/tuner/camera/space.ts';

const source = (file: string) => readFileSync(new URL(`../src/tuner/camera/${file}`, import.meta.url), 'utf8');
const T = 1.765e12;
const AU_M = AU_KM * 1000;
const len = (v: readonly number[]) => Math.hypot(v[0]!, v[1]!, v[2]!);
const minus = (a: readonly number[], b: readonly number[]): Vec3 => [a[0]! - b[0]!, a[1]! - b[1]!, a[2]! - b[2]!];
const unit = (v: readonly number[]): Vec3 => [v[0]! / len(v), v[1]! / len(v), v[2]! / len(v)];

/** A system as the map lays it out now, and how far each body's pull holds as the 3D view has it (heavens.ts, space.ts), by its id on the map. */
function systemOf(seed: number) {
  const env = seededPlanet(seed);
  const map: SystemBodies = systemBodies(starSystem(env, seed), env, seed);
  const layout: MapLayout = layoutOf(map);
  const real = map.places(T);
  const h = heavensAt(env, seed, T, env.day.latitude, 0);
  const bodies = bodiesOf(h, planetBody(env, seed).radiusKm * 1000);
  const spheres = Object.fromEntries(bodies.flatMap((b) => (b.id && b.sphere > 0 ? [[b.id, b.sphere] as const] : [])));
  return { map, layout, real, h, bodies, spheres, places: (truth: number) => scenePlaces(layout, real, truth) };
}
/** The player so far (m) along a way from a body's middle, held by it: placed on the map. */
const at = (s: ReturnType<typeof systemOf>, id: string, way: Vec3, metres: number, truth = 0) =>
  youPlace(s.layout, s.real, s.places(truth), truth, { of: id, at: [way[0] * metres, way[1] * metres, way[2] * metres], spheres: s.spheres });
/** The same place, held by another body (`by`): where it is from that one's middle. */
const heldBy = (s: ReturnType<typeof systemOf>, from: string, by: string, way: Vec3, metres: number): YouInSpace => {
  const off = minus(s.real.get(from)!, s.real.get(by)!);
  return { of: by, at: [off[0] * AU_M + way[0] * metres, off[1] * AU_M + way[1] * metres, off[2] * AU_M + way[2] * metres], spheres: s.spheres };
};

describe('the player on the star system map (maps/you.ts)', () => {
  const s = systemOf(3000);
  const gate = s.layout.byId.get(s.map.gate.id)!;
  const it_ = s.layout.items[gate]!;
  const way = unit([0.3, -0.5, 0.8]);

  it('knows each body that may hold the eye by its id on the map: the planet the sky is seen from, its sun, its other planets, its giant', () => {
    const held = s.bodies.filter((b) => b.sphere > 0);
    expect(held.length).toBeGreaterThan(3);
    for (const b of held) expect(s.map.byId.has(b.id!), b.key).toBe(true);
    expect(s.bodies[0]!.id).toBe(s.map.gate.id);
    expect(s.map.byId.get(s.h.sunId)!.role).toBe('star');
    for (const p of s.h.planets) expect(s.map.byId.get(p.id)!.role, p.id).toBe('planet');
    // (From another of its planets, that one is the eye's home: docs/real-sky-plan/10 phase 8.)
    const env = seededPlanet(3000);
    const index = s.h.planets[0]!.index;
    expect(heavensAt(env, 3000, T, 0, 0, { index, longitude: 0 }).home.id).toBe(s.h.planets[0]!.id);
  });

  it('marks one on the ground on its world as drawn: on its edge, readable; where it is, at true scale', () => {
    const R = it_.real * AU_M;
    expect(len(minus(at(s, s.map.gate.id, way, R)!, s.places(0)[gate]!)) / it_.size).toBeCloseTo(1, 9);
    const scale = s.layout.scale;
    const there = s.real.get(s.map.gate.id)!.map((c, i) => (c + (way[i]! * R) / AU_M) * scale);
    const drawn = at(s, s.map.gate.id, way, R, 1)!;
    for (const i of [0, 1, 2]) expect(drawn[i]! / len(there)).toBeCloseTo(there[i]! / len(there), 9);
  });

  it('as far out from a world as its moons are, as far as the map draws them', () => {
    const moons = s.layout.items.filter((m) => m.parent === gate && m.body.orbit);
    expect(moons.length).toBeGreaterThan(1);
    for (const m of moons) expect(len(minus(at(s, s.map.gate.id, way, m.body.orbit!.distance * AU_M)!, s.places(0)[gate]!)) / m.ring).toBeCloseTo(1, 9);
    // (Each farther drawn no nearer: a spread outward, to the edge of its room at the edge of its pull.)
    const knots = spreadOf(s.layout, gate, s.spheres[s.map.gate.id]! / AU_M);
    for (let k = 1; k < knots.length; k++) expect(knots[k]![0] > knots[k - 1]![0] && knots[k]![1] >= knots[k - 1]![1], String(k)).toBe(true);
    expect(knots[knots.length - 1]![1]).toBe(roomOf(it_));
    expect(spreadAt(knots, 1e9)).toBe(roomOf(it_));
  });

  it('leaving a planet for its star: no jump as one pull hands it to the next, never back into its room', () => {
    for (const p of [s.h.planets[0]!, s.h.planets[3]!, s.h.planets[6]!]) {
      const i = s.layout.byId.get(p.id)!;
      const item = s.layout.items[i]!;
      const lastMoon = Math.max(item.size, ...s.layout.items.filter((m) => m.parent === i).map((m) => m.ring));
      const outward = unit(minus(s.real.get(p.id)!, s.real.get(s.h.sunId)!));
      for (const w of [outward, way]) {
        let was: Vec3 | null = null;
        for (let k = 0; k <= 600; k++) {
          const d = p.radius * 1.001 * ((4 * p.sphere) / p.radius) ** (k / 600);
          const you = d < p.sphere ? { of: p.id, at: w.map((c) => c * d) as Vec3, spheres: s.spheres } : heldBy(s, p.id, s.h.sunId, w, d);
          const drawn = youPlace(s.layout, s.real, s.places(0), 0, you)!;
          if (was) expect(len(minus(drawn, was)) / roomOf(item), `${p.id} step ${k}`).toBeLessThan(0.05);
          if (d > (s.layout.items.filter((m) => m.parent === i).map((m) => m.body.orbit!.distance * AU_M).sort((a, b) => b - a)[0] ?? p.radius)) {
            expect(len(minus(drawn, s.places(0)[i]!)) / lastMoon, `${p.id} step ${k}`).toBeGreaterThan(0.999);
          }
          was = drawn;
        }
      }
    }
  });

  it('round a giant: from the world that goes round it, to the giant, to the star, no jump', () => {
    const g = systemOf(9);
    expect(g.map.gate.parent).toBeTruthy();
    const giant = g.h.giant!;
    expect(giant.id).toBe(g.map.gate.parent);
    const home = g.bodies[0]!;
    const w = unit([0.6, 0.2, -0.7]);
    let was: Vec3 | null = null;
    const room = roomOf(g.layout.items[g.layout.byId.get(home.id!)!]!);
    for (let k = 0; k <= 900; k++) {
      const d = home.radius * 1.001 * ((3 * giant.sphere) / home.radius) ** (k / 900);
      // (Where it is from the giant's middle: held by the world, then the giant, then the star.)
      const fromGiant = minus(g.real.get(home.id!)!, g.real.get(giant.id)!).map((c, i) => c * AU_M + w[i]! * d);
      const you: YouInSpace =
        d < home.sphere ? { of: home.id!, at: w.map((c) => c * d) as Vec3, spheres: g.spheres } : len(fromGiant) < giant.sphere ? heldBy(g, home.id!, giant.id, w, d) : heldBy(g, home.id!, g.h.sunId, w, d);
      const drawn = youPlace(g.layout, g.real, g.places(0), 0, you)!;
      if (was) expect(len(minus(drawn, was)) / room, `step ${k}`).toBeLessThan(0.05);
      was = drawn;
    }
  });

  it('kept in sight: in the room the panels leave, where it is; out of it, on its edge on the way to it, its way told', () => {
    const room = { width: 1000, height: 600, top: 46, right: 326, bottom: 62, left: 214 };
    expect(pinned(500, 300, 5, room)).toEqual({ x: 500, y: 300, off: false, turn: 0 });
    // (Far off to the left: on the left edge, pointing left; below and right, on the bottom or right edge, pointing there.)
    const left = pinned(-3000, (46 + PIN + 600 - 62 - PIN) / 2, 5, room);
    expect(left).toMatchObject({ x: 214 + PIN, off: true });
    expect(Math.abs(left.turn)).toBeCloseTo(Math.PI, 9);
    const low = pinned(900, 5000, 5, room);
    expect(low.off).toBe(true);
    expect(low.y).toBeCloseTo(600 - 62 - PIN, 9);
    expect(low.turn).toBeGreaterThan(0);
    // (Behind the eye: the other way.)
    const behind = pinned(-3000, 300, -5, room);
    expect(behind.off).toBe(true);
    expect(behind.x).toBeCloseTo(1000 - 326 - PIN, 9);
  });

  it('nowhere for a body not on the map', () => {
    expect(youPlace(s.layout, s.real, s.places(0), 0, { of: 'nothing', at: [0, 0, 0], spheres: {} })).toBeNull();
  });

  it('is told where the player is by the 3D view, through the map screens; the ground\'s own mark on the gate\'s world near its ground', () => {
    const page = source('CameraTrial.tsx');
    expect(page).toContain('you={youInSpace}');
    expect(page).toContain('const by = frameOf(bodies, at);');
    expect(page).toContain("...(GATED && !(eyeNow.current?.at && eyeNow.current.high >= ORBIT_FROM) ? [{ id: 'you',");
    expect(source('MapScreen.tsx')).toContain('you={you}');
    expect(source('maps/Maps.tsx')).toContain('you={away ? undefined : you}');
    const map = source('maps/StarMap.tsx');
    expect(map).toContain('youAt(real, places, eased, camera);');
    expect(map).toContain('const pin = pinned(s.x, s.y, s.depth, { width: l.width, height: l.height, ...insets() });');
    expect(map).toContain('In the pull of <b>{nameOf(heldIndex)}</b>');
  });
});
