// The puddle jumper's inside (web/src/tuner/ships/cabin.ts, cockpit.ts, dash.ts, controls.ts, seat.ts, bulkhead.ts, room.ts, sheet.ts), as today's real code
// makes it at each of its four levels of detail. `jumperCabinCases.jsonl`: a line a level, how many numbers each mesh and each list holds;
// `jumperCabin/<what>.<level>.f32`: the two rooms' meshes and both leaves', as `makeJumper` has `cabin` make them (held here to what `makeJumper` itself
// gives: the rooms at the end of its solid, its leaves), 16 floats a corner; `jumperCabin/half.<level>.f64`, `glass.f64`: what `cabin` was given, the hull's
// section (5 numbers a corner: p, n, s; jumper.ts's stops written again here, they are not told outside it) and the windshield's outline;
// `jumperCabin/pure.<what>.f64`: what the pure rules answer by themselves, `jumperCabinPure.jsonl` how many numbers each of their lists holds.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { DOORS, LEAF, LEAN, OUT, PASSAGE, THICK, aftFace, foreFace, sidesOf } from '../../../../web/src/tuner/ships/bulkhead.ts';
import { BULKHEAD, FLOOR, LAMPS, SPOTS, cabin } from '../../../../web/src/tuner/ships/cabin.ts';
import { HUNG, LONG, SEATS } from '../../../../web/src/tuner/ships/cockpit.ts';
import { DIMMERS } from '../../../../web/src/tuner/ships/controls.ts';
import { DASH, dimmersAt } from '../../../../web/src/tuner/ships/dash.ts';
import { madeAt, type Level } from '../../../../web/src/tuner/ships/detail.ts';
import { STEPS, makeJumper } from '../../../../web/src/tuner/ships/jumper.ts';
import { Mesh } from '../../../../web/src/tuner/ships/mesh.ts';
import { BAY } from '../../../../web/src/tuner/ships/pods.ts';
import type { P2, V3 } from '../../../../web/src/tuner/ships/relief.ts';
import { GROOVE, Inside, RECESS, TRAY, VAULT, WALL, WARM, outAt, tubesOf, type Bay, type Side, type Tube } from '../../../../web/src/tuner/ships/room.ts';
import { GROWN, HIP, SEAT, SHOULDER } from '../../../../web/src/tuner/ships/seat.ts';
import { SHAPE, heightAt, section } from '../../../../web/src/tuner/ships/shape.ts';
import { holes, within } from '../../../../web/src/tuner/ships/sheet.ts';
import { OPENING } from '../../../../web/src/tuner/ships/weapons.ts';
import { GLASS } from '../../../../web/src/tuner/ships/windshield.ts';
import type { Out } from './out.ts';

/** How far round the sides' plates run out at the hull's ends (jumper.ts SIDE_PLATES, read off it), then as its SIDE_STEPS makes its stops of them. */
const ROUND = [5.45, 4.95, 4.47, 4.405, 4.06, 4.36, 3.17, 3.92, 3.42, 3.12, 2.44, 2.16, 1.84, 1.3, 2.125, 1.665, 1.58];
const stops = () => [SHAPE.lip, 0.18, heightAt(SHAPE, 3.12), heightAt(SHAPE, 4.06), ...[...ROUND, ...BAY.steps, OPENING.low, OPENING.high].filter((r) => r > SHAPE.keel + 1e-6 && r < 5.4).map((r) => heightAt(SHAPE, r))];
const same = (a: ArrayLike<number>, b: ArrayLike<number>) => a.length === b.length && Array.prototype.every.call(a, (v: number, k: number) => Object.is(v, b[k]));

/** Test fields for the cut sheet, and where its tile's middle is in each; shapes to keep the part of in them. */
const FIELDS: readonly { field: P2[]; at: P2 }[] = [
  { field: [[-0.648, 1.43], [-0.446, 1.43], [-0.405, 1.3755], [-0.535, 1.226], [-0.648, 1.225]], at: [-0.441, 1.379] },
  { field: [[0.022, 0.788], [0.2, 0.788], [0.2, 0.906], [0.022, 0.906]], at: [0.14, 0.85] },
  { field: [[0, 0], [0.31, 0.02], [0.36, 0.17], [0.12, 0.26], [-0.04, 0.12]], at: [0.1, 0.1] },
];
const SHAPES: readonly P2[][] = [[[0.05, 0.05], [0.2, 0.04], [0.4, 0.2], [0.1, 0.3]], [[-0.2, -0.1], [0.5, -0.1], [0.5, 0.4], [-0.2, 0.4]], [[0.6, 0.6], [0.7, 0.6], [0.7, 0.7]], [[0.1, 0.1], [0.14, 0.1], [0.14, 0.13], [0.1, 0.14]]];
/** Rooms' sides and bays whose lamps light test places. */
const SIDES: readonly Side[] = [{ side: 1, floor: 0.2, wider: (z) => Math.max(0, z - 1) * 0.15 }, { side: -1, floor: 0.2, wider: () => 0 }];
const BAYS: readonly Bay[] = [{ post: 0.5, shell: 0.345, to: -0.3, strut: [1.12, 1.33] }, { post: 1.3, shell: 0.345, to: 0.5 }, { post: 2.1, shell: 0.33, to: 1.3, wall: 3.2 }];
const MORE: readonly Tube[] = [
  { a: [0.3, 1.1, 2.3], b: [0.95, 1.1, 2.3], power: 0.075, soft: 0.05, up: true, pale: true },
  { a: [-0.8, 1.5, 0.2], b: [-0.8, 1.5, 1.1], power: 0.011, soft: 0.02 },
  { a: [0.9, 1.9, 0.1], b: [0.9, 1.9, 0.9], power: 0.2, soft: 0.03, up: true, roof: true },
];

export function jumperCabin(out: Out): void {
  const cases = out.lines('jumperCabinCases');
  out.raw('jumperCabin/glass', new Float64Array(GLASS.flat()));
  for (const level of [0, 1, 2, 3] as Level[]) {
    const jumper = makeJumper(SHAPE, level);
    madeAt(level, () => {
      const half = section(SHAPE, STEPS[0]!, stops(), [1.33]);
      const rooms = { fore: new Mesh(), aft: new Mesh() };
      const leaves: [Mesh, Mesh] = [new Mesh(), new Mesh()];
      cabin(rooms, SHAPE, half, GLASS, leaves);
      // (As `makeJumper` has them: the two rooms the end of its solid, its leaves.)
      const [fore, aft] = [new Float32Array(rooms.fore.out), new Float32Array(rooms.aft.out)];
      const tail = jumper.solid.subarray(jumper.solid.length - fore.length - aft.length);
      if (!same(tail, [...fore, ...aft])) throw new Error(`level ${level}: the rooms are not those makeJumper makes`);
      leaves.forEach((m, k) => {
        if (!same(jumper.leaves[k]!.data, new Float32Array(m.out))) throw new Error(`level ${level}: leaf ${k} is not the one makeJumper makes`);
      });
      const sizes: Record<string, number> = {};
      const raw = (name: string, data: Float32Array | Float64Array) => {
        sizes[name] = data.length;
        out.raw(`jumperCabin/${name}.${level}`, data);
      };
      raw('half', new Float64Array(half.flatMap((c) => [...c.p, ...c.n, c.s])));
      raw('fore', fore);
      raw('aft', aft);
      leaves.forEach((m, k) => raw(`leaf.${k}`, new Float32Array(m.out)));
      cases({ level, sizes });
    });
  }
  pure(out);
}

function pure(out: Out) {
  const sizes: Record<string, number | number[]> = {};
  const raw = (name: string, data: number[]) => {
    sizes[name] = data.length;
    out.raw(`jumperCabin/pure.${name}`, new Float64Array(data));
  };
  const random = seededRandom(7313, 5);
  const between = (lo: number, hi: number) => lo + (hi - lo) * random();
  raw('consts', [
    FLOOR, BULKHEAD, LONG, HUNG.x, HUNG.d, HUNG.high, LEAN, THICK, OUT, PASSAGE.half, PASSAGE.high, LEAF.seam, LEAF.thick, LEAF.slide, LEAF.deep, DOORS.seconds, DOORS.ease,
    RECESS.low, RECESS.high, RECESS.deep, TRAY.high, TRAY.half, TRAY.over, DASH.board, DASH.top, DASH.cream, DASH.crest, DASH.aft, DASH.front, DASH.keys,
    ...DIMMERS.at.flat(), DIMMERS.r, DIMMERS.high, DIMMERS.up, DIMMERS.sweep, SEAT.high, SEAT.top, SEAT.half, GROWN, ...WARM,
  ]);
  raw('lines', [WALL, VAULT, GROOVE, HIP, SHOULDER].flat(2));
  raw('spots', [...SPOTS, ...LAMPS].flat());
  raw('seats', SEATS.flatMap((s) => [s.x, s.d]));
  raw('dimmers', [[FLOOR, BULKHEAD], [0.3, 1.7]].flatMap(([floor, from]) => dimmersAt(floor!, from!).flatMap((d) => [...d.at, ...d.out, ...d.across])));
  raw('sides', [[FLOOR, BULKHEAD], [0.2, -0.5]].flatMap(([floor, at]) => [sidesOf(floor!, at!)].flatMap(({ fore, aft }) => [...fore.n, fore.d, ...aft.n, aft.d])));
  const highs = [0, 0.4, PASSAGE.high, 2.13, ...Array.from({ length: 20 }, () => between(-0.2, 2.3))];
  raw('highs', highs);
  raw('faces', highs.flatMap((h) => [foreFace(BULKHEAD, h), aftFace(BULKHEAD, h), foreFace(-0.7, h), aftFace(-0.7, h)]));
  const ups = [0, 1.55, 1.56, 2.041, 2.5, ...Array.from({ length: 40 }, () => between(-0.1, 2.3))];
  raw('ups', ups);
  raw('outAt', [WALL, VAULT, GROOVE].flatMap((line) => ups.map((h) => outAt(line, h))));
  // (The lamps of test bays, and how much of their light reaches test places.)
  const tubes = [...SIDES.flatMap((s) => BAYS.flatMap((b) => tubesOf(s, b))), ...MORE];
  raw('tubes', tubes.flatMap((t) => [...t.a, ...t.b, t.power, t.soft, t.up ? 1 : 0, t.pale ? 1 : 0, t.roof ? 1 : 0]));
  const room = new Inside(new Mesh(), [], tubes);
  const places = Array.from({ length: 80 }, (): [V3, V3] => {
    const n: V3 = [between(-1, 1), between(-1, 1), between(-1, 1)];
    const l = Math.hypot(...n) || 1;
    return [[between(-1.2, 1.2), between(0.1, 2.3), between(-0.5, 3.3)], [n[0] / l, n[1] / l, n[2] / l]];
  });
  raw('places', places.flat(2));
  raw('near', places.flatMap(([p, n]) => room.near(p, n)));
  // (The cut sheet's holes in test fields, how many corners each; shapes' parts in those fields.)
  const cut = FIELDS.map(({ field, at }) => holes(field, at));
  sizes.holesOf = cut.flatMap((h) => [h.length, ...h.map((p) => p.length)]);
  raw('holes', cut.flat(3));
  const parts = FIELDS.flatMap(({ field }) => SHAPES.map((shape) => within(shape, field)));
  sizes.withinOf = parts.map((p) => p.length);
  raw('within', parts.flat(2));
  out.lines('jumperCabinPure')(sizes);
}
