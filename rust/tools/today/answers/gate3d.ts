// Today's gate as its meshes are made (web/src/lib/gate3d/mesh.ts): a ninth of the frame, a blade of the iris, some gates' symbol rings, and the pieces the
// gate's back is made of too, called as it calls them. `gate3d.jsonl`: what each mesh tells of itself (how many numbers, each column's sum, eight corners whole,
// its triangles' count; a number made of all the bytes of its corners, of its triangles, of its lines); each whole beside, in `gate3d/`, as the machine holds it,
// so that a last place can be told from a fault. `gate3dSigns.jsonl`: each sign as it lies on the ring, whole. `gate3dNumbers.jsonl`: the measures worked out.
import { OWN_ORIGIN, glyphById, originOf, ringOf, type GateSymbols } from '@stargate/shared';
import { PLATES } from '../../../../web/src/lib/gate3d/carving.ts';
import { mazeAt, rimAt, swingFor } from '../../../../web/src/lib/gate3d/layout.ts';
import { Build, CORNER, arm, bladeEdges, bladeMesh, cutAngle, foot, frame, pastEdge, plates, raise, rim, ringMesh, sectorMesh, shoulder, wedge, type Mesh } from '../../../../web/src/lib/gate3d/mesh.ts';
import { originSign, ringSigns, signBox, signOf } from '../../../../web/src/lib/gate3d/signs.ts';
import type { Out } from './out.ts';

/// Earth's; one whose point of origin every gate has; Abydos's; three with their own.
const GATES: readonly GateSymbols[] = [
  { address: 'ABCDEF', poo: 1 },
  { address: 'QRSTUV', poo: 7 },
  { address: 'KLMNOP', poo: 40 },
  { address: 'abcdef', poo: OWN_ORIGIN },
  { address: 'GHIJKL', poo: OWN_ORIGIN },
  { address: 'XYZabc', poo: OWN_ORIGIN },
];
const LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmn';

const fnv = (v: Float32Array | Uint16Array) => {
  let h = 0x811c9dc5;
  for (const b of new Uint8Array(v.buffer, v.byteOffset, v.byteLength)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
function told(out: Out, name: string, m: Mesh) {
  const a = m.corners;
  const sums = new Array<number>(CORNER).fill(0);
  for (let i = 0; i < a.length; i++) sums[i % CORNER]! += a[i]!;
  const corners = a.length / CORNER;
  const some = corners ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (corners - 1)) / 7)).map((c) => Array.from(a.subarray(c * CORNER, (c + 1) * CORNER))) : [];
  out.raw(`gate3d/${name}.corners`, m.corners);
  out.raw(`gate3d/${name}.triangles`, m.triangles);
  out.raw(`gate3d/${name}.lines`, m.lines);
  return { name, n: a.length, sums, some, triangles: m.triangles.length, count: m.count, hash: fnv(a), order: fnv(m.triangles), lines: fnv(m.lines) };
}

/** The pieces the gate's back is made of too, as it asks for them: no lamps, on another floor, the other way round; a piece raised with a hole in it, looking down. */
function pieces(): Mesh {
  const b = new Build();
  for (const side of [-1, 1] as const) {
    arm(b, side, false);
    wedge(b, side, false, (y) => 0.05 + 0.01 * y);
    plates(b, side > 0 ? PLATES.left : PLATES.right, mazeAt, -1);
    frame(b, side);
    shoulder(b, side);
  }
  foot(b);
  rim(b, (r) => 0.02 - rimAt(r), true);
  const edges = [{ hole: false, at: [[0, 0], [10, 0], [10, 8], [0, 8]] }, { hole: true, at: [[3, 2], [7, 2], [7, 6], [3, 6]] }] as const;
  raise(b, edges, ([x, y], up) => [0.001 * x, 0.9 - up, 0.001 * y], { low: 0, high: 0.003, fine: 0.5, bevel: 0.3, edge: 0 }, 5, [0, -1, 0], 6);
  return b.done();
}

export function gate3d(out: Out): void {
  const put = out.lines('gate3d');
  put(told(out, 'sector', sectorMesh()));
  put(told(out, 'blade', bladeMesh()));
  put(told(out, 'pieces', pieces()));
  const signs = out.lines('gate3dSigns');
  for (const letter of LETTERS) signs({ letter, box: signBox(letter), pieces: signOf(letter) });
  GATES.forEach((gate, k) => {
    const own = gate.poo === OWN_ORIGIN;
    const letters = ringOf(gate).map((id) => (id === OWN_ORIGIN ? null : glyphById(id)!.letter));
    const origin = own ? originOf(gate.address).map(({ at, hole }) => ({ at, hole: hole ?? null })) : null;
    if (own) signs({ address: gate.address, origin, pieces: originSign(gate.address) });
    put({ ...told(out, `ring${k}`, ringMesh(ringSigns(gate))), gate, letters, origin });
  });
  const radii = [0.9, 0.9128, 0.911, 0.9255, 0.9261, 0.944, 0.963, 0.982, 0.994, 0.9985, 1];
  out.lines('gate3dNumbers')({
    cutAngle: radii.map(cutAngle),
    pastEdge: [[8.9, 7.9], [17.5, 16.4], [-17.4, -16.5]].map(([a0, a1]) => pastEdge(a0!, a1!)),
    bladeEdges: Array.from({ length: 41 }, (_, i) => bladeEdges(-3 + i * 2.3)),
    swingFor: Array.from({ length: 23 }, (_, i) => swingFor(1.02 - i * 0.05)),
  });
}
