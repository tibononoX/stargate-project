// The puddle jumper's drive pods (src/tuner/ships/pods.ts, engine.ts): shut, each a panel of its side, its plates those of the show's film, the bay and what
// is in it hidden; out, where that film has its panel and its engine; on their way gentle, held by their bars and their piston all along, running through nothing,
// whole from wherever they are seen.
import { describe, expect, it } from 'vitest';
import { inOne, makeJumper, podAt } from '../src/tuner/ships/jumper.ts';
import { COLOURS, MAT, STRIDE } from '../src/tuner/ships/mesh.ts';
import { FOLDED, LIGHTS, RAILS_SHORT, STAGES, plateOf } from '../src/tuner/ships/engine.ts';
import { BAR, BAY, CARRIAGE, facing, FOOT, HINGE, LEDGE, LOWER, openAt, POD_PARTS, podPlaces, PODS, podsOn, put, RECESS, ROOT, SHARES, SIDE_DEEP, SINK, SLIDE, type PodPart, UPPER, WELL } from '../src/tuner/ships/pods.ts';
import type { RampWay } from '../src/tuner/ships/ramp.ts';
import { SHAPE, ends, section } from '../src/tuner/ships/shape.ts';
import { STAND, flankOf, sideSurface } from '../src/tuner/ships/side.ts';
import { corners, dot, holesIn, meet, mul, skin, sub, type Faces, type V3 } from './shipRays.ts';

const jumper = makeJumper();
const flank = flankOf(SHAPE, section(SHAPE, 0.02));
const e = ends();
/** (Without the dark lines along its plates' steps either: paint, a hair off what it is on.) */
const bare = (data: Float32Array): Faces => skin(data).filter((f) => f.mat !== MAT.gap);
const SHUT = bare(inOne(jumper));
const OUT = bare(inOne(jumper, 0, 1));
const places = (c: Float32Array): V3 => [c[0]!, c[1]!, c[2]!];
/** A part of one of its pods, shut; its faces so much of the way out. */
const partOf = (part: PodPart, side: 1 | -1 = 1) => jumper.pods.find((p) => p.part === part && p.side === side)!;
function facesAt(part: PodPart, out: number): Faces {
  const pod = partOf(part);
  const place = podAt(pod, podPlaces(out));
  return skin(pod.data).map((f) => {
    const [p, a, b] = [f.p, [0, 1, 2].map((i) => f.p[i]! + f.e1[i]!) as V3, [0, 1, 2].map((i) => f.p[i]! + f.e2[i]!) as V3].map((q) => put(place, q)) as [V3, V3, V3];
    const [e1, e2] = [sub(a, p), sub(b, p)];
    return { ...f, p, e1, e2, n: [e1[1] * e2[2] - e1[2] * e2[1], e1[2] * e2[0] - e1[0] * e2[2], e1[0] * e2[1] - e1[1] * e2[0]] };
  });
}
/** Only those that reach into a box. */
const near = (faces: Faces, lo: V3, hi: V3) =>
  faces.filter((f) => [0, 1, 2].every((i) => Math.max(f.p[i]!, f.p[i]! + f.e1[i]!, f.p[i]! + f.e2[i]!) >= lo[i]! && Math.min(f.p[i]!, f.p[i]! + f.e1[i]!, f.p[i]! + f.e2[i]!) <= hi[i]!));
/** How far under the hull's surface what is met is, coming straight at a place on its side (along from the roof's rear end, round from the floor's middle). */
const deep = (side: 1 | -1, u: number, r: number, faces = SHUT) => {
  const surf = sideSurface(SHAPE, flank, side);
  const { far, back, mat } = meet(surf.at(u, r, 1), mul(surf.out(u, r), -1), faces);
  expect(back, `${u}, ${r}`).toBe(false);
  return { deep: far - 1, mat };
};

describe('the puddle jumper’s pods', { timeout: 60_000 }, () => {
  it('are, shut, panels of its sides: plates with faces standing out of them flat, as high all round, a long recess cut in, its slot deepest, on both sides alike', () => {
    for (const side of [1, -1] as const) {
      const on = (u: number, r: number) => deep(side, u, r).deep;
      // (Just under each stretch of the upper one's stepped line, and just over it; just over its foot: as high there, as the owner asked, not run down flush.)
      for (const [u, r] of [[3.95, 2.59], [3.25, 2.78], [2.6, 2.64], [1.8, 2.64], [3.6, 1.785], [4.1, 1.745], [4.6, 1.68], [3.1, 1.645], [4, 2.42], [2.5, 2.42], [1.6, 2.42], [3.6, 1.625]] as const)
        expect(Math.abs(on(u, r) + STAND), `on the face at ${u}, ${r} (${side})`).toBeLessThan(0.004);
      // (As far out as the film's steps at their highest were, near enough: one sees them all round.)
      expect(on(3.25, 2.78), `how far it stands out (${side})`).toBeLessThan(-0.025);
      for (const [u, r] of [[3.95, 2.64], [3.25, 2.83], [2.6, 2.69], [1.8, 2.69], [2.24, 2.6], [3.6, 1.83], [4.6, 1.73], [4, 2.385], [2.5, 2.385]] as const) expect(Math.abs(on(u, r)), `off the face at ${u}, ${r} (${side})`).toBeLessThan(0.004);
      // (No triangle cut in the upper face: the owner's word, 2026-12-13, "That triangle on the pods plates needs to go".)
      for (const [u, r] of [[3.09, 2.5], [3.05, 2.47], [3.15, 2.45]] as const) expect(Math.abs(on(u, r) + STAND), `where the triangle was, ${u}, ${r} (${side})`).toBeLessThan(0.004);
      expect(on(2.5, 2.22), `the recess (${side})`).toBeGreaterThan(0.028);
      expect(on(3.4, 2.1), `the recess, by its slot (${side})`).toBeGreaterThan(0.035);
      expect(on(4.6, 2), `its slot (${side})`).toBeGreaterThan(0.08);
      expect(on(3.3, 2)).toBeLessThan(on(4.6, 2) - 0.02);
    }
  });

  it('hide, shut, their bay, their engine and their piston, channels round them but at the hull’s foot, which runs on under them', () => {
    const inside = new Set<number>([MAT.belly, MAT.engine]);
    let seed = 3;
    const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    for (const side of [1, -1] as const) {
      // (Straight at them, and from all over that side.)
      const beside = near(SHUT, side > 0 ? [0.9, -0.5, -4.6] : [-2.2, -0.5, -4.6], side > 0 ? [2.2, 2, 1] : [-0.9, 2, 1]);
      for (let u = 1.2; u < 5.1; u += 0.13) for (let r = 1.48; r < 3.1; r += 0.07) expect(inside.has(deep(side, u, r, beside).mat), `${u}, ${r} (${side})`).toBe(false);
      for (let k = 0; k < 160; k++) {
        const to: V3 = [side * 1.6, 0.1 + next() * 1.3, e.rear + 1.2 + next() * 3.9];
        const [turn, lift] = [(next() - 0.5) * 2.8, (next() - 0.4) * 1.8];
        const way: V3 = [-side * Math.cos(turn) * Math.cos(lift), -Math.sin(lift), Math.sin(turn) * Math.cos(lift)];
        const { back, mat } = meet(sub(to, mul(way, 8)), way, SHUT);
        expect(back || inside.has(mat), `to ${to.map((v) => v.toFixed(2)).join(' ')} (${side})`).toBe(false);
      }
      expect(deep(side, 3.5, 3.08).deep).toBeCloseTo(SIDE_DEEP, 2);
      expect(Math.abs(deep(side, 3.5, FOOT - 0.06).deep)).toBeLessThan(0.004);
      expect(Math.abs(deep(side, 5.12, FOOT - 0.06).deep)).toBeLessThan(0.004);
      expect(deep(side, 5.14, 2).deep).toBeCloseTo(SIDE_DEEP, 2);
      // (Their panels run on past the rear, in line with it at their top.)
      const last = (y: number) => corners(partOf('panel', side).data).reduce((m, c) => (Math.abs(c[1]! - y) < 0.04 ? Math.min(m, c[2]!) : m), Infinity);
      expect(last(0.7)).toBeLessThan(e.rearAt(0.7) - 0.25);
      expect(last(1.36)).toBeGreaterThan(e.rearAt(1.36) - 0.15);
    }
  });

  it('fold in beside the cabin’s walls, what is behind their panels within the bay’s own edges, but for the piston’s root, in its well under the bench', () => {
    for (const part of POD_PARTS)
      for (const c of corners(partOf(part).data)) {
        const [x, y, z] = places(c);
        const at = `${part} at ${x.toFixed(3)} ${y.toFixed(3)} ${z.toFixed(3)}`;
        if (x <= BAY.back + 0.008) {
          expect(x >= WELL.back && y >= WELL.low && y <= WELL.high && z >= WELL.aft && z <= WELL.fore, `${at}, in the well`).toBe(true);
          continue;
        }
        // (Within the hull's surface, but for what stands out of its panel.)
        const off = Math.min(...flank.map((q) => Math.hypot(q.p[0] - x, q.p[1] - y)));
        const outside = flank.reduce((m, q) => (Math.hypot(q.p[0] - x, q.p[1] - y) < Math.hypot(m.p[0] - x, m.p[1] - y) ? q : m));
        if ((x - outside.p[0]) * outside.n[0] + (y - outside.p[1]) * outside.n[1] > 0.004) expect(off, at).toBeLessThan(0.051);
        // (Deeper than the base: straight out of it, the bay is open there, a centimetre round it.)
        if (off < SIDE_DEEP + 0.005) continue;
        for (const [dy, dz] of [[0.01, 0], [-0.01, 0], [0, 0.01], [0, -0.01]] as const) {
          const k = flank.findIndex((q, i) => i > 0 && q.p[1] - q.n[1] * SIDE_DEEP > y + dy);
          const [a, b] = [flank[k - 1]!, flank[k]!];
          const open = openAt(a.s, b.s);
          expect(open, at).not.toBeNull();
          expect(z + dz - e.rear, at).toBeGreaterThan(Math.min(...open!.aft) - 0.025);
          expect(z + dz - e.rear, at).toBeLessThan(Math.max(...open!.fore) + 0.025);
        }
      }
  });

  it('are, out, where the show has them: the panel out and down, turned so its top leans well out, the engine upright on its top edge, its nozzle by its rear end', () => {
    const now = podPlaces(1);
    const on = (u: number, r: number) => put(now.panel, sideSurface(SHAPE, flank).at(u, r, 0));
    const [top, foot] = [on(3, 3), on(3.5, FOOT)];
    // (Where the ship's silhouette from behind in the owner's clip of the episodes has them, its camera fitted to the hull's own outline: the panel's top edge
    // and foot, how far round it has turned. The film of them folding had them half a metre further out and lower, its scale less sure.)
    for (const [p, [x, y]] of [[top, [3.3, 0.86]], [foot, [2.41, -0.21]]] as const) expect(Math.hypot(p[0] - x, p[1] - y), `${p}`).toBeLessThan(0.05);
    expect((Math.asin(-now.panel.x[1]) * 180) / Math.PI).toBeCloseTo(32, 1);
    // (Its engine's middle within 15 cm of where that silhouette has it, just clear of the panel's top corner; upright, its top leaning in, as the film has it.)
    const middle = put(now.engine, [1.32, 0.69, -1.3]);
    expect(Math.hypot(middle[0] - 2.83, middle[1] - 1.01), `${middle}`).toBeLessThan(0.15);
    expect((Math.asin(-now.engine.y[0]) * 180) / Math.PI).toBeCloseTo(16, 5);
    const box = (part: PodPart) => corners(partOf(part).data).filter((c) => c[2]! > -1.6 && c[2]! < -0.82 && c[0]! < 1.53).map((c) => put(now[part], places(c)));
    const outer = box('engine');
    // (As wide as the film's once its two halves are apart, some 60 cm.)
    const across = [...outer, ...box('half')].map((p) => dot(p, now.engine.x));
    expect(Math.max(...across) - Math.min(...across)).toBeGreaterThan(0.56);
    expect(Math.max(...across) - Math.min(...across)).toBeLessThan(0.64);
    // (Its nozzle a little forward of the panel's lowest aft corner, which runs on past the rear, as the episodes' shot from above has it.)
    const end = (part: PodPart) => Math.min(...corners(partOf(part).data).map((c) => put(now[part], places(c))[2]));
    expect(end('engine') - end('panel')).toBeGreaterThan(0);
    expect(end('engine') - end('panel')).toBeLessThan(0.25);
  });

  it('go out as that film shows them come in: the panel first, down as it goes, then the engine, swinging up and back', () => {
    const at = Array.from({ length: 201 }, (_, k) => ({ out: k / 200, now: podPlaces(k / 200) }));
    const middle = (k: number) => put(at[k]!.now.panel, [1.75, 1, 0]);
    // (Out so far, the film's panel is so far down and has turned so many degrees: its way's shape, scaled to where the episodes' silhouette has it end, the
    // engine's swing aside.)
    const K = { out: 1.32 / 1.78, down: 0.48 / 0.72, turn: 27.5 / 17 };
    for (const [x0, y0, t0] of [[0.464, -0.28, 7], [0.745, -0.37, 9.3], [1.045, -0.43, 11], [1.33, -0.52, 13.5], [1.58, -0.61, 15], [1.76, -0.72, 16.9]] as const) {
      const [x, y, turned] = [x0 * K.out, y0 * K.down, t0 * K.turn];
      const k = at.findIndex((_, i) => middle(i)[0] - 1.75 >= x);
      expect(Math.abs(middle(k)[1] - 1 - y), `down at ${x} out`).toBeLessThan(0.1);
      expect(Math.abs((Math.asin(-at[k]!.now.panel.x[1]) * 180) / Math.PI - turned), `turned at ${x} out`).toBeLessThan(3 * K.turn);
    }
    // (The engine stays level behind it while either is by the hull; up and back once the panel is most of the way.)
    for (const { out, now } of at) {
      const [was, is] = [[1.3, 0.7, -1.2] as V3, put(now.engine, [1.3, 0.7, -1.2])];
      if (is[0] - was[0] < 0.45) expect(Math.abs(is[1] - was[1]), `${out}`).toBeLessThan(0.02);
      if (out < 0.44) expect(now.engine.x).toEqual([1, 0, 0].map((v) => expect.closeTo(v, 9)));
    }
    expect(put(at[200]!.now.engine, [1.3, 0.7, -1.2])[2]).toBeCloseTo(-1.2 - BAR.long, 2);
    for (let k = 1; k < at.length; k++) expect(middle(k)[0]).toBeGreaterThanOrEqual(middle(k - 1)[0] - 1e-9);
  });

  it('take their time, gently, and come back when called half way', () => {
    const run = (from: RampWay, to: number, s: number) => {
      const ways = [from];
      for (let k = 0; k < s * 60; k++) ways.push(podsOn(ways.at(-1)!, to, 1 / 60));
      return ways;
    };
    for (const [from, to] of [[0, 1], [1, 0]] as const) {
      const ways = run({ at: from, speed: 0 }, to, PODS.seconds + 0.5);
      expect(Math.abs(ways.findIndex((w) => w.at === to) / 60 - PODS.seconds)).toBeLessThan(0.1);
      // (No part of it ever jumps: nowhere faster than six metres a second, and no sudden start.)
      const spots = POD_PARTS.map((part) => ({ part, p: places(corners(partOf(part).data)[0]!) }));
      for (const { part, p } of spots) {
        const way = ways.map((w) => put(podPlaces(w.at)[part], p));
        const steps = way.slice(1).map((q, k) => Math.hypot(...sub(q, way[k]!)) * 60);
        expect(Math.max(...steps), part).toBeLessThan(6);
        for (let k = 1; k < steps.length; k++) expect(Math.abs(steps[k]! - steps[k - 1]!), `${part}, step ${k}`).toBeLessThan(0.7);
      }
    }
    const there = run({ at: 0, speed: 0 }, 1, PODS.seconds / 2);
    const back = run(there.at(-1)!, 0, PODS.seconds);
    expect(Math.max(...back.map((w) => w.at))).toBeLessThan(0.75);
    expect(back.at(-1)).toEqual({ at: 0, speed: 0 });
  });

  it('are held all along: both bars pinned to the panel and to the engine; the piston turning on its root’s pin, its last length on the carriage’s, in one line, each length a hand’s breadth in the one before; the carriage straight up the panel, the root straight down its well, the piston only ever straightening as the panel goes', () => {
    const joint = (a: PodPart, b: PodPart, p: V3, out: number) => {
      const now = podPlaces(out);
      expect(Math.hypot(...sub(put(now[a], p), put(now[b], p))), `${a} and ${b}, ${out} out`).toBeLessThan(1e-9);
    };
    const root: V3 = [ROOT[0], ROOT[1], SLIDE.z];
    const pin: V3 = [HINGE[0], HINGE[1], SLIDE.z];
    const shutWay = mul(sub(pin, root), 1 / Math.hypot(...sub(pin, root)));
    const lengths = POD_PARTS.filter((p) => p === 'rails' || p.startsWith('stage'));
    expect(lengths).toEqual(['rails', ...Array.from({ length: STAGES }, (_, k) => `stage${k + 1}`)]);
    let steep = -Math.PI / 2;
    for (let out = 0; out <= 1; out += 0.05) {
      const now = podPlaces(out);
      for (const [bar, z] of [['aftBar', -1.91], ['foreBar', -1.51]] as const) {
        joint(bar, 'panel', [BAR.x, BAR.y, z], out);
        joint(bar, 'engine', [BAR.x, BAR.y, z + BAR.long], out);
      }
      joint('rails', 'socket', root, out);
      joint(lengths.at(-1)!, 'carriage', pin, out);
      // (The carriage turned as the panel is, up its way from where it is shut, no further than its top; the root's socket straight down, no further than it sinks;
      // the piston between them never sloping down more than it did a moment before, nor than shut: the owner's word, 2026-12-13, "more synched so the arms
      // don't have to bend downwards initially".)
      for (const axis of ['x', 'y', 'z'] as const) {
        expect(Math.hypot(...sub(now.carriage[axis], now.panel[axis])), `the carriage, ${out} out`).toBeLessThan(1e-9);
        expect(Math.hypot(...sub(now.socket[axis], podPlaces(0).socket[axis])), `the socket, ${out} out`).toBeLessThan(1e-9);
      }
      const [up, climb] = [sub(put(now.carriage, pin), put(now.panel, pin)), facing(now.panel, [CARRIAGE.way[0], CARRIAGE.way[1], 0])];
      expect(Math.hypot(...sub(up, mul(climb, dot(up, climb)))), `the carriage on its way, ${out} out`).toBeLessThan(1e-9);
      expect(dot(up, climb)).toBeGreaterThan(-1e-9);
      expect(dot(up, climb)).toBeLessThan(CARRIAGE.long + 1e-9);
      const down = sub(put(now.socket, root), root);
      expect(Math.hypot(down[0], down[2]), `the socket in its well, ${out} out`).toBeLessThan(1e-9);
      expect(down[1]).toBeLessThan(1e-9);
      expect(down[1]).toBeGreaterThan(-SINK - 1e-9);
      const [from, to] = [put(now.socket, root), put(now.carriage, pin)];
      const slope = Math.atan2(to[1] - from[1], to[0] - from[0]);
      expect(slope, `straightening, ${out.toFixed(2)} out`).toBeGreaterThan(steep - 1e-9);
      steep = slope;
      // (Each length so far out of the one before: never back past where it was shut, always 6 cm of it still in that one; the rails as long as the first.)
      const way = facing(now.rails, shutWay);
      for (const [k, part] of lengths.entries()) {
        if (!k) continue;
        const at = `${part}, ${out.toFixed(2)} out`;
        expect(Math.hypot(...sub(facing(now[part], shutWay), way)), at).toBeLessThan(1e-9);
        const ahead = sub(put(now[part], root), put(now[lengths[k - 1]!], root));
        const along = dot(ahead, way);
        expect(Math.hypot(...sub(ahead, mul(way, along))), at).toBeLessThan(1e-9);
        expect(along, at).toBeGreaterThan(-1e-9);
        expect((k === 1 ? SLIDE.long - RAILS_SHORT : plateOf(k - 1, SLIDE.long).to) - plateOf(k, SLIDE.long).from - along, at).toBeGreaterThan(0.06);
      }
    }
    const out = podPlaces(1);
    expect(dot(sub(put(out.carriage, pin), put(out.panel, pin)), facing(out.panel, [CARRIAGE.way[0], CARRIAGE.way[1], 0]))).toBeCloseTo(CARRIAGE.long, 9);
    // (Its shoes ride in two grooves open in the panel's inner face, deeper than 2 cm than the face between them.)
    const [side, shut] = [sideSurface(SHAPE, flank), facesAt('panel', 0)];
    const into = (way: number) => {
      const u = SLIDE.z - e.rear + way * CARRIAGE.groove.at;
      return meet(side.at(u, 1.9, -0.4), side.out(u, 1.9), shut).far;
    };
    for (const way of [-1, 1]) expect(into(way) - into(0), `the groove ${way}`).toBeGreaterThan(0.02);
    expect(put(out.socket, root)[1]).toBeCloseTo(ROOT[1] - SINK, 9);
  });

  it('hold the panel out on a level piston, low on it where the owner drew it, its root sunk in a well under the cabin’s bench that nothing in the cabin sees', () => {
    const now = podPlaces(1);
    const [root, tip] = [put(now.socket, [ROOT[0], ROOT[1], SLIDE.z]), put(now.carriage, [HINGE[0], HINGE[1], SLIDE.z])];
    expect((Math.abs(Math.atan2(tip[1] - root[1], tip[0] - root[0])) * 180) / Math.PI).toBeLessThan(0.3);
    // (A third of the way up the panel, as the owner drew it over the view from behind, 2026-12-13.)
    const on = (u: number, r: number) => put(now.panel, sideSurface(SHAPE, flank).at(u, r, 0));
    const [top, foot] = [on(3, 3), on(3.5, FOOT)];
    const up = (tip[1] - foot[1]) / (top[1] - foot[1]);
    expect(up).toBeGreaterThan(0.32);
    expect(up).toBeLessThan(0.4);
    // (Thick and broad enough to look as if it could hold an engine, the owner's word: its first length 9 cm thick and 88 wide at least, its last 7 and 66.)
    for (const [k, thick, wide] of [[1, 0.09, 0.88], [STAGES, 0.07, 0.66]] as const) {
      expect(2 * plateOf(k, SLIDE.long).thick, `length ${k}`).toBeGreaterThanOrEqual(thick);
      expect(2 * plateOf(k, SLIDE.long).wide, `length ${k}`).toBeGreaterThanOrEqual(wide);
    }
    // (Wherever one stands or sits in the cabin, shut, half way or out: the bench, the floor or the dark between the bench's halves is met before the well, the
    // root or the piston under it.)
    const cabin = new Set<number>([MAT.cabin, MAT.seat, MAT.floor, MAT.rubber]);
    for (const out of [0, 0.5, 1]) {
      const faces = bare(inOne(jumper, 0, out));
      for (const eye of [[0, 1.6, -1.1], [-0.6, 0.95, -0.7], [0.15, 0.45, -1.5], [0, 0.3, -0.4], [0.05, 0.28, -0.81]] as V3[])
        for (const to of [[0.72, 0.2, -1.06], [0.9, 0.3, -0.6], [1.0, 0.15, -1.5], [0.7, 0.35, -1.2], [1.09, 0.25, -1.06], [0.85, 0.25, -0.82]] as V3[]) {
          const span = Math.hypot(...sub(to, eye));
          const { far, mat } = meet(eye, mul(sub(to, eye), 1 / span), faces);
          expect(far < span - 0.02 && cabin.has(mat), `from ${eye} to ${to}, ${out} out: ${mat} at ${far.toFixed(3)} of ${span.toFixed(3)}`).toBe(true);
        }
    }
  });

  it('carry the show’s two white rams mid-way out, at the piston’s edges, a box round its first length’s end by the hull’s edge, and fold under the engine, raised for them', () => {
    const now = podPlaces(1);
    const of = (part: PodPart, keep: (c: Float32Array) => boolean, at = now) => corners(partOf(part).data).filter(keep).map((c) => put(at[part], places(c)));
    const [white, dark, pale] = [(c: Float32Array) => c[6]! > 0.6, (c: Float32Array) => c[6]! < 0.2, (c: Float32Array) => c[6]! > 0.45 && c[6]! < 0.5];
    const tip = put(now.carriage, [HINGE[0], HINGE[1], SLIDE.z]);
    // (Where the card's view of the show's model from behind has them, its camera fitted to our hull: from 2.08 to 2.43 m out, one by each edge, some 0.75 m
    // apart, lying on the second length; a dark band round the middle of each.)
    const rams = of('stage2', white);
    const xs = rams.map((p) => p[0]);
    expect(Math.abs(Math.min(...xs) - 2.08)).toBeLessThan(0.03);
    expect(Math.abs(Math.max(...xs) - 2.43)).toBeLessThan(0.03);
    const [aft, fore] = [rams.filter((p) => p[2] < SLIDE.z), rams.filter((p) => p[2] > SLIDE.z)];
    const middle = (ps: V3[]) => ps.reduce((m, p) => m + p[2], 0) / ps.length;
    expect(middle(fore) - middle(aft)).toBeGreaterThan(0.62);
    expect(middle(fore) - middle(aft)).toBeLessThan(0.85);
    expect(Math.min(...rams.map((p) => p[1]))).toBeGreaterThan(tip[1] + plateOf(2, SLIDE.long).thick - 0.006);
    for (const ram of [aft, fore]) {
      const centre = (Math.min(...ram.map((p) => p[0])) + Math.max(...ram.map((p) => p[0]))) / 2;
      expect(of('stage2', dark).filter((p) => Math.abs(p[0] - centre) < 0.07 && Math.abs(p[2] - middle(ram)) < 0.04).length).toBeGreaterThan(8);
    }
    // (The box: just outside the hull's edge, out, wider than the first length and deeper under its foot, as the card's "root of the arm".)
    const head = of('stage1', pale);
    expect(Math.min(...head.map((p) => p[0]))).toBeGreaterThan(1.58);
    expect(Math.max(...head.map((p) => p[0]))).toBeLessThan(1.9);
    expect(Math.max(...head.map((p) => p[2])) - Math.min(...head.map((p) => p[2]))).toBeGreaterThan(2 * plateOf(1, SLIDE.long).wide + 0.05);
    expect(Math.min(...head.map((p) => p[1]))).toBeLessThan(tip[1] - plateOf(1, SLIDE.long).thick - 0.025);
    // (The lengths share the way so: the first's end by the hull's edge, the second, the rams on it, short of the last.)
    expect(SHARES).toHaveLength(STAGES + 1);
    expect([SHARES[0], SHARES.at(-1)]).toEqual([0, 1]);
    for (let k = 1; k < SHARES.length; k++) expect(SHARES[k]).toBeGreaterThan(SHARES[k - 1]!);
    // (Shut and on their way the rams lie in the slots along the first length's top, and the box round its end is clear of the rails: nothing of either inside.)
    const ways = [[0.83, 0.39, 0.31], [-0.81, 0.41, -0.33], [0.1, 0.99, 0.05]].map((d) => mul(d as V3, 1 / Math.hypot(...d)));
    const inside = (p: V3, faces: Faces) => ways.every((way) => {
      const { far, back } = meet(p, way, faces);
      return back && far > 0.002;
    });
    const once = (ps: V3[]) => [...new Map(ps.map((p) => [p.map((v) => v.toFixed(3)).join(), p])).values()];
    for (const out of [0, 0.25, 0.5, 0.7, 0.85, 1]) {
      const at = podPlaces(out);
      for (const [part, keep, other] of [['stage2', white, 'stage1'], ['stage1', pale, 'rails'], ['rails', () => true, 'stage1']] as const) {
        const spots = once(of(part, keep, at));
        const faces = near(facesAt(other, out), spots.reduce<V3>((m, p) => [0, 1, 2].map((a) => Math.min(m[a]!, p[a]! - 0.3)) as V3, [9, 9, 9]), spots.reduce<V3>((m, p) => [0, 1, 2].map((a) => Math.max(m[a]!, p[a]! + 0.3)) as V3, [-9, -9, -9]));
        for (const p of spots) expect(inside(p, faces), `${part} at ${p.map((v) => v.toFixed(3)).join(' ')} in its ${other}, ${out} out`).toBe(false);
      }
    }
    // (Folded, the engine a centimetre at least over the rams and under the cylinders under the bay's head.)
    const engine = [...skin(partOf('engine').data), ...skin(partOf('half').data)];
    const piston = (['rails', 'stage1', 'stage2', 'stage3'] as const).flatMap((p) => skin(partOf(p).data));
    const bayHead = near(skin(jumper.solid), [1, 0.9, -3.2], [1.8, 1.5, 0]);
    // (Met from in front, so far off: a place inside what it looks for meets that from behind first.)
    const clear = (p: V3, way: V3, faces: Faces) => {
      const { far, back } = meet(p, way, faces);
      return !back && far > 0.01;
    };
    for (const p of once(corners(partOf('engine').data).concat(corners(partOf('half').data)).map(places))) {
      if (p[1] < 0.5) expect(clear([p[0], p[1] - 1e-5, p[2]], [0, -1, 0], piston), `under ${p.map((v) => v.toFixed(3)).join(' ')}`).toBe(true);
      if (p[1] > 0.9) expect(clear([p[0], p[1] + 1e-5, p[2]], [0, 1, 0], bayHead), `over ${p.map((v) => v.toFixed(3)).join(' ')}`).toBe(true);
    }
    // (Along the engine's inner edges, between their corners, over each ram.)
    for (const [x, zs] of [[1.1302, [-1.44, -1.42, -1.4]], [1.1902, [-0.72, -0.7, -0.68]]] as const)
      for (const z of zs) {
        const bottom = meet([x, 0, z], [0, 1, 0], engine).far;
        expect(clear([x, bottom - 1e-5, z], [0, -1, 0], piston), `under the engine at ${x}, ${z}`).toBe(true);
      }
    // (The bay floor's outer edge, where the piston's reckoning has it; that edge and the floor and the well's floor under the piston never inside it: a long
    // face's middle has no corner to be found inside the hull.)
    const [edge, hull] = [LEDGE, skin(jumper.solid)];
    for (const z of [SLIDE.z - 0.4, SLIDE.z, SLIDE.z + 0.4]) {
      expect(edge[1] + 0.3 - meet([edge[0] - 0.01, edge[1] + 0.3, z], [0, -1, 0], hull).far).toBeCloseTo(edge[1], 2);
      expect(edge[1] + 0.3 - meet([edge[0] + 0.02, edge[1] + 0.3, z], [0, -1, 0], hull).far).toBeLessThan(edge[1] - 0.02);
    }
    const floor = [edge[0] - 0.003, 1.4, 1.3, 1.2].flatMap((x) => [-0.45, -0.3, -0.15, 0, 0.15, 0.3, 0.45].map((dz): V3 => [x, edge[1] - 0.003, SLIDE.z + dz]));
    const well = [1.0, 0.85].flatMap((x) => [-0.4, 0, 0.4].map((dz): V3 => [x, WELL.low - 0.003, SLIDE.z + dz]));
    for (let out = 0; out <= 1.0001; out += 0.025)
      for (const part of ['rails', 'stage1', 'stage2', 'stage3'] as const) {
        const faces = facesAt(part, out);
        for (const p of [...floor, ...well]) expect(inside(p, faces), `${p.map((v) => v.toFixed(3)).join(' ')} in its ${part}, ${out.toFixed(3)} out`).toBe(false);
      }
    // (Out, it is where it was before it was raised (2f74773), within 5 mm: its bars as much shorter as it lies higher.)
    for (const [p, was] of [[[1.3, 0.7, -1.2], [2.6941, 1.0843, -2.063]], [[1.2, 1.0, -2.3], [2.5153, 1.3451, -3.163]], [[1.5, 0.35, -0.6], [2.9829, 0.803, -1.463]]] as const)
      expect(Math.hypot(...sub(put(now.engine, [p[0], p[1] + FOLDED, p[2] - FOLDED]), was as unknown as V3))).toBeLessThan(0.005);
    // (The glow of each nozzle where its light is, folded, just behind it.)
    for (const part of ['engine', 'half'] as const) {
      const lit = corners(partOf(part).data).filter((c) => c[13] === MAT.engine).map(places);
      const centre = [1, 2].map((a) => (Math.min(...lit.map((p) => p[a]!)) + Math.max(...lit.map((p) => p[a]!))) / 2);
      expect(Math.abs(centre[0]! - LIGHTS[part][1]), part).toBeLessThan(0.03);
      expect(Math.abs(centre[1]! - LIGHTS[part][2] - 0.056), part).toBeLessThan(0.01);
    }
  });

  it('run through nothing on their way: not the hull, nor each other, but for the piston’s lengths one in another', () => {
    // (Any way from a place inside something, the first face met is seen from behind.)
    const WAYS = [[0.83, 0.39, 0.31], [-0.81, 0.41, -0.33]].map((d) => mul(d as V3, 1 / Math.hypot(...d)));
    const within = (p: V3, faces: Faces) => WAYS.every((way) => {
      const { far, back } = meet(p, way, faces);
      return back && far > 0.004;
    });
    const hull = near(skin(jumper.solid), [0.6, -0.5, -4.6], [2.2, 2, 1.2]);
    const spots = new Map(POD_PARTS.map((part) => [part, [...new Map(skin(partOf(part).data).filter((f) => f.mat !== MAT.gap).map((f) => [f.p.map((v) => v.toFixed(2)).join(), f.p])).values()]]));
    const piston = POD_PARTS.filter((p) => p === 'rails' || p.startsWith('stage'));
    // (Closer together early on, while the piston swings up under the folded engine.)
    for (const out of [0, 0.04, 0.08, 0.12, 0.16, 0.2, 0.24, 0.32, 0.45, 0.55, 0.65, 0.8, 1]) {
      const now = podPlaces(out);
      const faces = new Map(POD_PARTS.map((part) => [part, facesAt(part, out)]));
      const clear = (part: PodPart, others: readonly PodPart[], every: number) => {
        for (const [k, spot] of spots.get(part)!.entries()) {
          if (k % every) continue;
          const p = put(now[part], spot);
          const at = `${part} at ${p.map((v) => v.toFixed(2)).join(' ')}, ${out} out`;
          if (p[0] < 2.2) expect(within(p, hull), `${at}, in the hull`).toBe(false);
          for (const other of others) expect(within(p, near(faces.get(other)!, sub(p, [0.6, 0.6, 0.6]), [p[0] + 0.6, p[1] + 0.6, p[2] + 0.6])), `${at}, in its ${other}`).toBe(false);
        }
      };
      clear('engine', ['panel', 'carriage', ...piston], 4);
      clear('half', ['panel', 'carriage', ...piston], 4);
      clear('panel', ['engine', 'half', 'carriage'], 12);
      // (The carriage's pin and the socket's go through the piston's eyes: those two not checked against it.)
      clear('carriage', ['engine', 'half', 'aftBar', 'foreBar', 'panel'], 1);
      clear('socket', ['engine', 'half', ...piston.filter((p) => p !== 'rails')], 1);
      for (const bar of ['aftBar', 'foreBar'] as const) clear(bar, ['engine', 'half', 'carriage', ...piston], 1);
      for (const part of piston) clear(part, ['engine', 'half', 'aftBar', 'foreBar', 'panel', 'carriage', 'socket'], 1);
    }
  });

  it('are whole, in, half way and out: from wherever they are seen, the first face met is seen from its front', () => {
    let seed = 21;
    const next = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
    for (const out of [0.2, 0.5, 1]) {
      const faces = out === 1 ? OUT : bare(inOne(jumper, 0, out));
      const through: string[] = [];
      let met = 0;
      for (let k = 0; k < 500; k++) {
        const side = k % 2 ? 1 : -1;
        const at: V3 = [side * (1.1 + next() * 2.4 * Math.min(1, out + 0.2)), -0.5 + next() * 2, e.rear + 0.9 + next() * 4.3];
        const [yaw, lift] = [next() * 2 * Math.PI, (next() * 2.4 - 1.2)];
        const way: V3 = [-Math.sin(yaw) * Math.cos(lift), -Math.sin(lift), -Math.cos(yaw) * Math.cos(lift)];
        const { far, back } = meet(sub(at, mul(way, 12)), way, faces);
        if (far === Infinity) continue;
        met++;
        if (back) through.push(`${at.map((v, a) => (v + (far - 12) * way[a]!).toFixed(2)).join(' ')} at ${out}`);
      }
      expect(met).toBeGreaterThan(250);
      expect(through).toEqual([]);
    }
  });

  // (Close up on the port side: the starboard one is the same, below.)
  const wholeIn = (faces: Faces, spots: readonly (readonly [string, number, number, number, number, number, number])[]) => {
    const found = holesIn(spots.map(([, ...box]) => box), faces);
    for (const [k, [name]] of spots.entries()) expect(found[k]!.length, `${name}: ${found[k]![0]}`).toBe(0);
  };

  it('leave their bay whole once they are out, close up too', () => {
    wholeIn(OUT, [
      ['its foot and its aft edge', 1.1, 1.75, -0.05, 0.75, -2.7, -1.9], ['its head, aft', 1.1, 1.75, 0.9, 1.5, -3.3, -2.5], ['its fore end', 1.1, 1.75, 0, 1.1, -0.2, 0.6],
      ['the corner that stays', 1.4, 1.8, -0.15, 0.65, -3.2, -2.3], ['the fork by the hull', 1.1, 1.9, 0, 0.45, -1.5, -0.8],
      ['the well under the bench', 0.62, 1.16, 0.08, 0.43, -1.63, -0.49],
    ]);
  }, 20_000);

  it('are each a closed body, close up too: nothing of what is behind them hides a hole', () => {
    const now = podPlaces(1);
    const pod = POD_PARTS.flatMap((part) => facesAt(part, 1)).filter((f) => f.mat !== MAT.gap);
    expect(now.panel.x[1]).toBeLessThan(0);
    wholeIn(pod, [
      ['the nozzle', 2.3, 3.5, 0.6, 1.6, -3.6, -3], ['the intakes', 2.3, 3.5, 0.6, 1.6, -1.6, -0.8], ['the engine’s body', 2.3, 3.5, 0.6, 1.6, -3, -2.2], ['the panel’s rear corner', 2.6, 3.8, -0.6, 0.8, -3.6, -2.4],
      ['the panel’s fore end', 2.5, 3.8, -0.7, 0.6, -0.5, 0.6], ['the bars and the arms', 1.2, 3.4, -0.6, 0.6, -1.6, -0.8],
    ]);
  });

  it('are the same on both sides, hold in the ship’s sphere all the way, and are lit where their engines are', () => {
    for (const part of POD_PARTS) {
      const [port, starboard] = [corners(partOf(part).data), corners(partOf(part, -1).data)];
      expect(starboard.length).toBe(port.length);
      const key = ([x, y, z]: V3, side: 1 | -1) => [x * side, y, z].map((v) => Math.round(v * 2000)).join(' ');
      const there = new Set(starboard.map((c) => key(places(c), -1)));
      expect(port.filter((c) => !there.has(key(places(c), 1))).length, part).toBeLessThan(port.length / 200);
      for (const out of [0, 0.4, 1]) {
        const now = podPlaces(out);
        for (const c of port.slice(0, 30)) {
          const [x, y, z] = places(c);
          const [here, other] = [put(podAt(partOf(part), now), [x, y, z]), put(podAt(partOf(part, -1), now), [-x, y, z])];
          expect(Math.hypot(here[0] + other[0], here[1] - other[1], here[2] - other[2]), `${part}, ${out} out`).toBeLessThan(1e-9);
        }
      }
    }
    for (const out of [0, 0.3, 0.5, 0.7, 1]) {
      const now = podPlaces(out);
      const far = jumper.pods.map((pod) => corners(pod.data).reduce((m, c, k) => (k % 5 ? m : Math.max(m, Math.hypot(...sub(put(podAt(pod, now), places(c)), jumper.centre)))), 0));
      expect(Math.max(...far)).toBeLessThanOrEqual(jumper.radius + 0.02);
    }
    // (Two lights a pod, facing aft, as far as the nozzle's end.)
    const lights = OUT.filter((f) => f.mat === MAT.engine);
    for (const side of [1, -1]) {
      const mine = lights.filter((f) => Math.sign(f.p[0]) === side);
      expect(mine.reduce((m, f) => m + Math.hypot(...f.n) / 2, 0)).toBeGreaterThan(0.14);
      for (const f of mine) expect(f.n[2] / Math.hypot(...f.n)).toBeLessThan(-0.99);
    }
    expect(COLOURS[MAT.engine]).toBeDefined();
    expect(jumper.pods.reduce((m, p) => m + p.data.length, 0) / STRIDE / 3).toBeLessThan(20_000);
  });
  it('has the faces on its panels run straight along the hull, the slants of the upper one and of the recess each as steep as the others that lean its way', () => {
    // (Each edge so far along and so far round: along the hull exactly level, or upright, or a slant.)
    const edges = (poly: readonly (readonly [number, number])[]) => poly.map((a, k) => [a, poly[(k + 1) % poly.length]!] as const);
    for (const [name, poly] of [['upper', UPPER], ['foot', LOWER], ['recess', RECESS]] as const)
      for (const [[u0, r0], [u1, r1]] of edges(poly)) {
        const slope = (r1 - r0) / (u1 - u0);
        if (Math.abs(slope) < 0.3) expect(r1, `${name}: ${u0}, ${r0} to ${u1}, ${r1}`).toBe(r0);
      }
    for (const [name, poly] of [['upper', UPPER], ['recess', RECESS]] as const) {
      const slants = edges(poly).filter(([[u0, r0], [u1, r1]]) => u1 !== u0 && Math.abs((r1 - r0) / (u1 - u0)) >= 0.3).map(([[u0, r0], [u1, r1]]) => (r1 - r0) / (u1 - u0));
      for (const way of [1, -1]) {
        const these = slants.filter((m) => Math.sign(m) === way);
        for (const m of these) expect(Math.abs(m - these[0]!), `${name}: ${m} against ${these[0]}`).toBeLessThan(0.01);
      }
      expect(slants.length).toBeGreaterThanOrEqual(4);
    }
  });
});
