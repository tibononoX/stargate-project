// Today's puddle jumper as Play in 3D draws it (web/src/tuner/ships/): its model, what the card is told as it is drawn, what one walks on in it.
// `jumper/section.<level>.f64`: its hull's section at each level of detail (5 numbers a corner: p, n, s), and `jumperShape.jsonl` its shape's pure rules.
// `jumperModel.jsonl`: a line a level, what `makeJumper` gives but its meshes; `jumper/<part>.<level>.f32`: each mesh as it is made (16 floats a corner),
// `jumper/<part>.<level>.corners.f32` and `.triangles.u32`: the same as the renderer hands it to the card (mesh.ts `indexed`).
// `jumper/trig.f64`: angles, each with its sine and its cosine. The draw list and the solid are written by `jumperTold.ts` and `jumperSolid.ts`.
import { LEVELS } from '../../../../web/src/tuner/ships/detail.ts';
import { AFT_FLAG, AFT_RECESS, FACE_KEPT, FACE_OUT, FORE_FACE, HEADLIGHT, HEXAGON_PLATE, LINTEL_PLATE, STEPS, WINDSHIELD, inOne, leafAt, makeJumper, onGlass, seen } from '../../../../web/src/tuner/ships/jumper.ts';
import { indexed } from '../../../../web/src/tuner/ships/mesh.ts';
import { DOOR, RAMP, doorway, rampAt, rampDown } from '../../../../web/src/tuner/ships/ramp.ts';
import { JUMPER, SHAPE, ends, halfAt, heightAt, section } from '../../../../web/src/tuner/ships/shape.ts';
import { GLASS, FRAME, glyphOutlines, smooth } from '../../../../web/src/tuner/ships/windshield.ts';
import { seededRandom } from '../../../../packages/shared/src/index.ts';
import type { Out } from './out.ts';
import { jumperSolid } from './jumperSolid.ts';
import { jumperTold } from './jumperTold.ts';

export async function jumperDrawn(out: Out): Promise<void> {
  const random = seededRandom(9107, 3);
  // Its shape.
  const e = ends(SHAPE);
  const heights = Array.from({ length: 40 }, (_, k) => 0.2 + (5.2 * k) / 39);
  const ys = Array.from({ length: 40 }, (_, k) => -0.1 + (2.85 * k) / 39);
  out.lines('jumperShape')({
    size: [JUMPER.long, JUMPER.wide, JUMPER.tall, JUMPER.hang], heights, heightAt: heights.map((r) => heightAt(SHAPE, r)), ys, halfAt: ys.map((y) => halfAt(y)),
    ends: { front: e.front, rear: e.rear, faceOut: e.faceOut, chinOut: e.chinOut, rearOut: e.rearOut, faceAt: ys.map(e.faceAt), noseAt: ys.map(e.noseAt), rearAt: ys.map(e.rearAt) },
    ramp: { hinge: RAMP.hinge, long: RAMP.long, thick: RAMP.thick, down: [0, 0.1, JUMPER.hang, 0.4, 0.77, 3].map(rampDown), door: DOOR, doorway: doorway(), doorwayAt: doorway(0.3), at: [0, 0.3, 1.1, 2].map((t) => rampAt([0.4, 1.3, -3.9], t)) },
    hull: { AFT_FLAG, AFT_RECESS, FACE_KEPT, FACE_OUT, FORE_FACE, HEADLIGHT, HEXAGON_PLATE, LINTEL_PLATE, WINDSHIELD, onGlass: [onGlass(0, 2.7), onGlass(-0.8, 2.1), onGlass(0.5, 3.4)], leafAt: [-0.5, 0, 0.3, 1, 1.5].flatMap((o) => [leafAt(1, o), leafAt(-1, o)]) },
    windshield: { GLASS, FRAME, smooth: smooth([[0, 0], [1, 0.2], [1.5, 1.1], [0.7, 1.9], [0.1, 1.2]], 3), glyphs: glyphOutlines() },
  });
  for (const level of LEVELS) out.raw(`jumper/section.${level}`, new Float64Array(section(SHAPE, STEPS[level]!).flatMap((c) => [...c.p, ...c.n, c.s])));
  // Its model.
  const model = out.lines('jumperModel');
  const ships = LEVELS.map((level) => makeJumper(SHAPE, level));
  for (const level of LEVELS) {
    const j = ships[level]!;
    const parts: [string, Float32Array][] = [
      ['outside', j.outside], ['fore', j.fore], ['aft', j.aft], ['ramp', j.ramp], ['glass', j.glass],
      ...j.pods.map((p, k): [string, Float32Array] => [`pod.${k}`, p.data]), ...j.weapons.map((p, k): [string, Float32Array] => [`weapon.${k}`, p.data]), ...j.leaves.map((p, k): [string, Float32Array] => [`leaf.${k}`, p.data]),
    ];
    const counts: Record<string, number[]> = {};
    for (const [name, data] of parts) {
      const { corners, triangles } = indexed(data);
      out.raw(`jumper/${name}.${level}`, data);
      out.raw(`jumper/${name}.${level}.corners`, corners);
      out.raw(`jumper/${name}.${level}.triangles`, triangles);
      counts[name] = [data.length, corners.length, triangles.length];
    }
    // (Seen from places in and round it, its ramp shut or down, its door shut or open.)
    const sees = Array.from({ length: 60 }, (_, k) => {
      const at = k % 3 === 0 ? [3 * random() - 1.5, 3 * random(), 10 * random() - 5] : [30 * random() - 15, 12 * random() - 2, 30 * random() - 15];
      const [turn, door] = [k % 5 === 0 ? 0.6 : 0, k % 4 === 0 ? 0.5 : 0];
      return { at, turn, door, seen: seen(j, at as [number, number, number], { turn, door }) };
    });
    model({ level, counts, box: j.box, window: j.window, centre: j.centre, radius: j.radius, pods: j.pods.map((p) => [p.part, p.side]), weapons: j.weapons.map((p) => [p.part, p.side]), leaves: j.leaves.map((p) => p.side), sees });
    if (level === 0 || level === 2) for (const [k, [turn, o, door, armed]] of ([[0, 0, 1, 0], [0.7, 0.4, 0.3, 0.6], [rampDown(JUMPER.hang), 1, 0, 1]] as const).entries()) out.raw(`jumper/inOne.${level}.${k}`, inOne(j, turn, o, door, armed));
  }
  // The sine and the cosine themselves, at chance angles near and far, and at the turns' own (forms::jumper::trig is held to them).
  const angles = [0, -0, Math.PI, Math.PI / 2, -Math.PI / 2, (3 * Math.PI) / 2, 2 * Math.PI, Math.PI / 4, 1e-9, -1e-9, 1e7, 1e22];
  for (let k = 0; k < 200000; k++) angles.push((random() * 2 - 1) * (k < 100000 ? 8 : k % 3 ? 200 : 1e5));
  out.raw('jumper/trig', new Float64Array(angles.flatMap((x) => [x, Math.sin(x), Math.cos(x)])));
  await jumperTold(out, ships);
  jumperSolid(out, ships);
}
