// Today's rings and points of origin (packages/shared ring.ts, origin.ts): for Earth's gate, Abydos's and some 200 made up by a seeded chance, which signs
// the ring bears, where each stands, where its own is on the DHD, the address's number and its own point of origin, whole. `origin.jsonl`: a gate a line.
// `originRings.jsonl`: for twenty of them, what the symbol ring's mesh tells of itself, as gate3d.ts tells its own (the mesh itself is not written out).
// `originMore.jsonl`: 4000 more addresses' points of origin, whole (the rarer kinds are one in some twenty: a few of each are among so many).
import { GLYPHS, OWN_ORIGIN, addressSeed, originKey, originOf, ringAngleOf, ringOf, ringSlotOf, seededRandom, type GateSymbols } from '@stargate/shared';
import { CORNER, ringMesh, type Mesh } from '../../../../web/src/lib/gate3d/mesh.ts';
import { ringSigns } from '../../../../web/src/lib/gate3d/signs.ts';
import type { Out } from './out.ts';

/** Earth's and Abydos's, as the server has them built in (server/src/db/builtins.ts). */
const BUILT_IN: readonly GateSymbols[] = [
  { address: 'bZEjKc', poo: 1 },
  { address: 'aGOfLd', poo: 40 },
];
const MADE_UP = 200;
const MESHES = 20;

/** Gates made up: an address of six of the glyphs every gate has; most with their own point of origin, some with one of the shared, Abydos's or Earth's. */
function gates(): GateSymbols[] {
  const random = seededRandom(20261220, 41);
  const shared = GLYPHS.filter((g) => !g.exclusive);
  return Array.from({ length: MADE_UP }, () => {
    const left = [...shared];
    const address = Array.from({ length: 6 }, () => left.splice(Math.floor(random() * left.length), 1)[0]!.letter).join('');
    const kind = random();
    const poo = kind < 0.7 ? OWN_ORIGIN : kind < 0.9 ? left[Math.floor(random() * left.length)]!.id : kind < 0.95 ? 40 : 1;
    return { address, poo };
  });
}

const MORE = 4000;
const fnv = (v: Float32Array | Uint16Array) => {
  let h = 0x811c9dc5;
  for (const b of new Uint8Array(v.buffer, v.byteOffset, v.byteLength)) h = Math.imul(h ^ b, 0x01000193) >>> 0;
  return h;
};
function told(m: Mesh) {
  const a = m.corners;
  const sums = new Array<number>(CORNER).fill(0);
  for (let i = 0; i < a.length; i++) sums[i % CORNER]! += a[i]!;
  const corners = a.length / CORNER;
  const some = corners ? Array.from({ length: 8 }, (_, k) => Math.floor((k * (corners - 1)) / 7)).map((c) => Array.from(a.subarray(c * CORNER, (c + 1) * CORNER))) : [];
  return { n: a.length, sums, some, triangles: m.triangles.length, count: m.count, hash: fnv(a), order: fnv(m.triangles), lines: fnv(m.lines) };
}

export function origin(out: Out): void {
  const all = [...BUILT_IN, ...gates()];
  const put = out.lines('origin');
  for (const gate of all) {
    const ring = ringOf(gate);
    put({
      gate,
      seed: addressSeed(gate.address),
      ring,
      slots: [1, 2, 20, 39, 40, OWN_ORIGIN].map((id) => ringSlotOf(gate, id)),
      angles: ring.map((id) => ringAngleOf(gate, id)),
      key: originKey(gate),
      origin: originOf(gate.address).map(({ at, hole }) => ({ at, hole: hole ?? null })),
    });
  }
  const rings = out.lines('originRings');
  for (const gate of all.slice(0, MESHES)) rings({ gate, ...told(ringMesh(ringSigns(gate))) });
  const more = out.lines('originMore');
  const random = seededRandom(20261220, 42);
  const letters = GLYPHS.filter((g) => !g.exclusive).map((g) => g.letter);
  for (let k = 0; k < MORE; k++) {
    const address = Array.from({ length: 6 }, () => letters[Math.floor(random() * letters.length)]!).join('');
    more({ address, origin: originOf(address).map(({ at, hole }) => ({ at, hole: hole ?? null })) });
  }
}
