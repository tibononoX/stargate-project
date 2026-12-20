// The puddle jumper's side as a surface, its drive pods and its weapon bays (web/src/tuner/ships/side.ts, engine.ts, pods.ts, weapons.ts), as today's real
// code makes them at each of its four levels of detail. `jumperPodsCases.jsonl`: a line a level, the hull's section and its side's corners as they were given
// (as jumper.ts `make` builds them, its stops written again here: the plates' own are not told outside it), the part of the face that goes out with a weapon
// bay, and how many numbers each mesh holds; `jumperPods/<what>.<level>[.<k>].f32`: each mesh, 16 floats a corner; `jumperPodsPure.jsonl`: one line, what the
// pure rules answer by themselves.
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import { madeAt, type Level } from '../../../../web/src/tuner/ships/detail.ts';
import { FOLDED, HEAD, LIGHTS, RAILS_SHORT, RAMS, STAGES, plateOf } from '../../../../web/src/tuner/ships/engine.ts';
import { FACE_OUT, STEPS } from '../../../../web/src/tuner/ships/jumper.ts';
import { Mesh } from '../../../../web/src/tuner/ships/mesh.ts';
import { BAR, BAY, CARRIAGE, HINGE, LEDGE, POD_PARTS, ROOT, SHARES, SLIDE, WELL, across, bay, facing, mirrored, openAt, podPlaces, pods, put, type Place } from '../../../../web/src/tuner/ships/pods.ts';
import type { P2, V3 } from '../../../../web/src/tuner/ships/relief.ts';
import { SHAPE, heightAt, section } from '../../../../web/src/tuner/ships/shape.ts';
import { STAND, cutIn, flankOf, roundAt, roundTo, sideSurface, slant, standing, tilted } from '../../../../web/src/tuner/ships/side.ts';
import { DRONES, OPENING, WEAPONS, WEAPON_PANEL, WEAPON_PARTS, droneAt, plateAft, seamAt, weaponAt, weaponBay, weaponOpenAt, weapons } from '../../../../web/src/tuner/ships/weapons.ts';
import type { Out } from './out.ts';

/** How far round the sides' plates run out at the hull's ends (jumper.ts SIDE_PLATES, read off it), then as its SIDE_STEPS makes its stops of them. */
const ROUND = [5.45, 4.95, 4.47, 4.405, 4.06, 4.36, 3.17, 3.92, 3.42, 3.12, 2.44, 2.16, 1.84, 1.3, 2.125, 1.665, 1.58];
const stops = () => [SHAPE.lip, 0.18, heightAt(SHAPE, 3.12), heightAt(SHAPE, 4.06), ...[...ROUND, ...BAY.steps, OPENING.low, OPENING.high].filter((r) => r > SHAPE.keel + 1e-6 && r < 5.4).map((r) => heightAt(SHAPE, r))];
/** A test outline on the side, a hole in it, a slanted floor under it. */
const POLY: P2[] = [[2.2, 2.3], [3.4, 2.25], [3.9, 2.9], [3.1, 3.4], [2.5, 3.1], [2.05, 2.8]];
const HOLE: P2[] = [[2.7, 2.6], [3.1, 2.6], [3.1, 2.9], [2.7, 2.9]];
const FLOOR = [[2.2, 2.3, -0.06], [3.9, 2.9, -0.02], [2.05, 2.8, -0.001]] as const;

export function jumperPods(out: Out): void {
  const cases = out.lines('jumperPodsCases');
  const flanks: ReturnType<typeof flankOf>[] = [];
  for (const level of [0, 1, 2, 3] as Level[])
    madeAt(level, () => {
      const half = section(SHAPE, STEPS[level]!, stops(), [1.33]);
      const flank = flankOf(SHAPE, half);
      flanks.push(flank);
      const sizes: Record<string, number> = {};
      const raw = (name: string, data: Float32Array | number[]) => {
        sizes[name] = data.length;
        out.raw(`jumperPods/${name}.${level}`, data instanceof Float32Array ? data : new Float32Array(data));
      };
      pods(SHAPE, flank).forEach((p, k) => raw(`pod.${k}`, p.data));
      weapons(SHAPE, flank, FACE_OUT).forEach((p, k) => raw(`weapon.${k}`, p.data));
      const bays = new Mesh();
      for (const to of [bays, mirrored(bays)]) {
        bay(to, SHAPE, flank);
        weaponBay(to, SHAPE, flank);
      }
      raw('bays', bays.out);
      const on = sideSurface(SHAPE, flank);
      const stood = new Mesh();
      standing(stood, on, tilted(on, () => STAND), POLY, [0.3, 0.4, 0.5], [HOLE]);
      raw('standing', stood.out);
      const cut = new Mesh();
      cutIn(cut, on, tilted(on, slant(...FLOOR)), POLY, [0.3, 0.4, 0.5], 0.3, [HOLE]);
      cutIn(cut, on, tilted(on, () => -0.04), HOLE, [0.5, 0.4, 0.3], 0.12, [], false);
      raw('cutIn', cut.out);
      cases({ level, half, flank, face: FACE_OUT, sizes });
    });
  const flank = flanks[0]!;
  const random = seededRandom(7311, 5);
  const between = (lo: number, hi: number) => lo + (hi - lo) * random();
  const outs = [-0.2, 0, 1, 1.3, ...SHARES, 0.56, 0.44, ...Array.from({ length: 50 }, () => random())];
  const surf = sideSurface(SHAPE, flank);
  const star = sideSurface(SHAPE, flank, -1);
  const high = slant(...FLOOR);
  const tilt = tilted(surf, high);
  const spots = Array.from({ length: 80 }, (): V3 => [between(-0.3, 9.5), between(-0.2, 5.6), between(-0.2, 0.1)]);
  const place: Place = podPlaces(0.7).engine;
  out.lines('jumperPodsPure')({
    consts: {
      folded: FOLDED, head: [HEAD.from, HEAD.to, HEAD.side, HEAD.under], railsShort: RAILS_SHORT, rams: RAMS, stages: STAGES, lights: [LIGHTS.engine, LIGHTS.half],
      plates: [1, 2, 3].map((k) => plateOf(k, SLIDE.long)).map((p) => [p.thick, p.wide, p.from, p.to]),
      bar: BAR, baySteps: BAY.steps, bayBack: BAY.back, carriage: { way: CARRIAGE.way, long: CARRIAGE.long }, hinge: HINGE, ledge: LEDGE, root: ROOT, shares: SHARES, slide: SLIDE, well: WELL,
      opening: OPENING, weaponsOut: WEAPONS.out, panel: WEAPON_PANEL, parts: POD_PARTS, weaponParts: WEAPON_PARTS,
    },
    places: outs.map((o) => ({ out: o, places: POD_PARTS.map((part) => podPlaces(o)[part]) })),
    moved: { across: across(place), put: put(place, [0.3, -0.7, 1.1]), facing: facing(place, [0.3, -0.7, 1.1]) },
    weaponAt: outs.slice(0, 12).flatMap((o) => WEAPON_PARTS.flatMap((part) => ([1, -1] as const).map((side) => ({ part, side, out: o, at: weaponAt(part, side, o) })))),
    open: [...flank.slice(1).map((b, k): P2 => [flank[k]!.s, b.s]), ...Array.from({ length: 40 }, (): P2 => [between(1.4, 3), between(1.4, 3)])].map(([lo, hi]) => ({ lo, hi, pod: openAt(lo, hi), weapon: weaponOpenAt(lo, hi) })),
    edges: Array.from({ length: 20 }, () => between(1, 3)).map((r) => ({ r, seam: seamAt(r), plate: plateAft(r) })),
    drones: DRONES.at.map((at) => ({ place: at, ...droneAt(surf, at) })),
    round: Array.from({ length: 60 }, () => between(-0.3, 5.6)).map((r) => ({ r, at: roundAt(flank, r) })),
    roundTo: Array.from({ length: 60 }, () => between(-0.2, 2.8)).map((y) => ({ y, r: roundTo(flank, y) })),
    slant: spots.slice(0, 20).map(([u, r]) => ({ u, r, high: high(u, r) })),
    bends: surf.bends,
    side: spots.map(([u, r, h]) => ({ u, r, h, at: surf.at(u, r, h), out: surf.out(u, r), atStar: star.at(u, r, h), outStar: star.out(u, r), tiltAt: tilt.at(u, r, h), tiltOut: tilt.out(u, r) })),
  });
}
