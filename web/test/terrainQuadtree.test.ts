// The planet's land as one surface, its quadtree (src/tuner/camera/quadtree.ts; docs/PLANET_TERRAIN_PLAN.md phase 1): what is drawn covers the
// planet once, neighbours one level apart at most, their shared edges the same points whatever their morph, nothing seen culled, within budgets.
import { seededPlanet, starSystem } from '@stargate/shared';
import { describe, expect, it } from 'vitest';
import { aside, faceWay, globeMap, levelSize, mapAt, type V3 } from '../src/tuner/camera/globeMap.ts';
import {
  GRID,
  LEAF,
  MapBounds,
  TERRAIN_DEFAULTS,
  across,
  fineDepth,
  gridAt,
  hidden,
  morphOf,
  nodeAt,
  nodeSide,
  rangesOf,
  selected,
  shareFor,
  sphereOf,
  vertexAt,
  wayAt,
  type Culling,
  type Drawn,
  type Node,
} from '../src/tuner/camera/quadtree.ts';

const SEED = 3000;
const env = seededPlanet(SEED);
const system = starSystem(env, SEED);
const map = globeMap(env, SEED, system.planet, system.star.age, 96);
const R = map.radiusKm * 1000;
const bounds = new MapBounds(map);
/** The same made again from its numbers alone, as they come from its map's worker (mapWorker.ts). */
const sent = new MapBounds(structuredClone(bounds.parts()));
/** What the relief may add over the map, m (phase 2 works it out node by node). */
const LIFT = [-1500, 4000] as const;
const cull: Culling = { heights: (n) => [bounds.of(n).low + LIFT[0], bounds.of(n).high + LIFT[1]], lowest: bounds.lowest + LIFT[0] };

const unit = (v: V3): V3 => {
  const l = Math.hypot(...v);
  return [v[0] / l, v[1] / l, v[2] / l];
};
const random = (() => {
  let s = 12345;
  return () => ((s = (Math.imul(s, 1103515245) + 12345) >>> 0) / 4294967296);
})();
/** A way near another, so far off (m on the ground). */
const near = (d: V3, m: number): V3 => {
  const r = unit([random() - 0.5, random() - 0.5, random() - 0.5]);
  return unit([d[0] + (r[0] * m) / R, d[1] + (r[1] * m) / R, d[2] + (r[2] * m) / R]);
};
// (So high over the ground there, its sea's surface where it is under it; and at a cube's corner and on a face's edge, where faces meet.)
const over = (name: string, way: V3, high: number): { name: string; eye: V3; high: number; ground: number } => {
  const d = unit(way);
  const ground = Math.max(0, mapAt(map.cells, map.size, aside(d, map.radiusKm))[0]!);
  return { name, eye: d.map((c) => c * (R + ground + high)) as unknown as V3, high, ground };
};
const eyes = [
  ...[2, 40, 300, 3000, 30_000, 300_000, 4_000_000, 40_000_000].map((high, k) => over(`${high} m up`, [0.31 + k * 0.17, -0.62 + k * 0.11, 0.45 - k * 0.07], high)),
  over('over a corner', [1, 1, 1], 500),
  over('over an edge', [1, 0.2, 1], 50),
];

const ranges = rangesOf(R, TERRAIN_DEFAULTS);
const key = (n: Node) => `${n.face},${n.depth},${n.i},${n.j}`;
/** The drawn quarter a way is in, and how many there are. */
const lookups = new WeakMap<Drawn[], Map<string, number>>();
function owners(drawn: Drawn[], d: V3): Node[] {
  let by = lookups.get(drawn);
  if (!by) lookups.set(drawn, (by = new Map(drawn.map((x) => [key(x.node), x.quarters]))));
  const out: Node[] = [];
  for (let depth = 0; depth <= LEAF; depth++) {
    const { node, a, b } = nodeAt(d, depth);
    const q = by.get(key(node));
    if (q !== undefined && q & (1 << ((a >= GRID / 2 ? 1 : 0) + (b >= GRID / 2 ? 2 : 0)))) out.push(node);
  }
  return out;
}
/** Where a way is on a face's grid, that face's (globeMap.ts faceWay, back), wherever on the cube it is: a point on two faces' edge on either. */
function onFace(face: number, d: V3): [number, number] {
  const [x, y, z] = d;
  const [m, k] = ([[x, 1], [x, -1], [y, 1], [y, -1], [z, 1], [z, -1]] as const)[face]!;
  const v = [x * (k / m), y * (k / m), z * (k / m)] as const;
  const [a, b] = ([[-v[2], -v[1]], [v[2], -v[1]], [v[0], v[2]], [v[0], -v[2]], [v[0], -v[1]], [-v[0], -v[1]]] as const)[face]!;
  return [(a + 1) / 2, (b + 1) / 2];
}
/** Points just past each quarter a node draws, round it (its corners, its edges' middles): on its grid, a hundredth of a quad out. */
const around = ({ node, quarters }: Drawn): [number, number][] =>
  [0, 1, 2, 3].filter((q) => quarters & (1 << q)).flatMap((q) => {
    const [a, b] = [(q & 1) * (GRID / 2), (q >> 1) * (GRID / 2)];
    const [lo, mid, hi] = [-0.01, GRID / 4, GRID / 2 + 0.01];
    return [[lo, lo], [hi, hi], [lo, hi], [hi, lo], [lo, mid], [hi, mid], [mid, lo], [mid, hi]].map(([x, y]) => [a + x!, b + y!] as [number, number]);
  });
/** A land for the tests: its octaves faded by a node's spacing, as phase 2's are; a function of the depth and the way alone. */
const OCTAVES = [
  [1500, 2_000_000],
  [400, 90_000],
  [120, 9000],
  [30, 900],
  [6, 60],
  [1.5, 9],
] as const;
const spacing = (depth: number) => (2 * R) / (across(depth) * GRID);
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
function heightAt(depth: number, d: V3): number {
  let h = 0;
  for (const [amp, wave] of OCTAVES) {
    const k = (2 * Math.PI * R) / wave;
    const v = Math.sin(d[0] * k + 1.3) * Math.sin(d[1] * k * 0.93 + 0.4) * Math.sin(d[2] * k * 1.07 + 2.1);
    h += amp * v * (1 - smooth(1, 4, spacing(depth) / (wave / 8)));
  }
  return h;
}

describe("the planet's quadtree", { timeout: 120_000 }, () => {
  it('has a vertex every 1.8 m or so at its finest, its depths the map\'s levels: two a level', () => {
    // (On the 3D world: some 1.2 m at a face's corner to 2.4 m at its middle.)
    const mean = (1.5 * R) / (across(LEAF) * GRID);
    expect(mean).toBeGreaterThan(1.5);
    expect(mean).toBeLessThan(2.2);
    for (let l = 0; l <= 4; l++) expect(across(2 * l) * GRID).toBe(levelSize(l));
  });

  it('covers the whole planet once, whatever the height', () => {
    for (const { name, eye } of eyes) {
      const drawn = selected(eye, R, 0, ranges);
      const d = unit(eye);
      const ways = [...Array.from({ length: 600 }, () => unit([random() - 0.5, random() - 0.5, random() - 0.5])), ...[10, 100, 1000, 10_000, 100_000, 1_000_000].flatMap((m) => Array.from({ length: 80 }, () => near(d, m)))];
      for (const w of ways) expect(owners(drawn, w).length, name).toBe(1);
    }
  });

  it('covers it once too with pieces not made yet, coarser ones in their place: never a hole (the owner\'s video: black squares flying down to a moon)', () => {
    const ranges = rangesOf(R);
    const shareOf = (list: readonly Drawn[]) => list.reduce((sum, { node, quarters }) => sum + [1, 2, 4, 8].filter((q) => quarters & q).length / 4 / 4 ** node.depth, 0);
    const whole = shareOf(selected([0, 0, R * 3], R, 0, ranges));
    for (const high of [2, 3000, 60_000, 900_000]) {
      const eye = [0.2, 0.5, 0.84].map((c) => (c / Math.hypot(0.2, 0.5, 0.84)) * (R + high)) as unknown as V3;
      for (const every of [2, 3, 7]) {
        const asked: Node[] = [];
        const made = (n: Node) => n.depth === 0 || (n.i * 31 + n.j * 17 + n.depth * 7 + n.face) % every !== 0;
        const drawn = selected(eye, R, 0, ranges, null, { ready: made, used: () => {}, missing: (n) => void asked.push(n) });
        expect(shareOf(drawn), `${high} m up, one in ${every} not made`).toBeCloseTo(whole, 9);
        expect(drawn.every(({ node }) => made(node))).toBe(true);
        expect(asked.length).toBeGreaterThan(0);
      }
    }
  });

  it('has neighbours one level apart at most, across faces and corners too', () => {
    for (const { name, eye } of eyes) {
      const drawn = selected(eye, R, 0, ranges);
      for (const x of drawn)
        for (const [a, b] of around(x)) {
          const n = x.node;
          const w = unit(faceWay(n.face, ...gridAt(n, a, b)));
          const there = owners(drawn, w);
          expect(there.length, name).toBe(1);
          expect(Math.abs(there[0]!.depth - n.depth), `${name}: ${key(n)} by ${key(there[0]!)}`).toBeLessThanOrEqual(1);
        }
    }
  });

  it('has the same points on both sides of every shared edge, whatever their morph: no cracks', () => {
    let checked = 0;
    // (From the ground, from where its levels' ranges are widest, from orbit, and where faces meet: the rest as these, and slow.)
    for (const { name, eye } of [0, 3, 6, 8, 9].map((k) => eyes[k]!)) {
      const drawn = selected(eye, R, 0, ranges);
      const by = new Map(drawn.map((x) => [key(x.node), x]));
      for (const { node: n, quarters } of drawn)
        for (let q = 0; q < 4; q++) {
          if (!(quarters & (1 << q))) continue;
          const [a0, b0] = [(q & 1) * (GRID / 2), (q >> 1) * (GRID / 2)];
          // (Its quarter's outer edges, vertex by vertex.)
          const edge: [number, number][] = [];
          for (let k = 0; k <= GRID / 2; k++) edge.push([a0 + k, b0], [a0 + k, b0 + GRID / 2], [a0, b0 + k], [a0 + GRID / 2, b0 + k]);
          for (const [a, b] of edge) {
            const mine = vertexAt(n, a, b, eye, R, 0, ranges, heightAt);
            const d = wayAt(n, a, b);
            // (The other node there: the one drawn just past the point, outwards from this quarter's middle.)
            const [s, t] = gridAt(n, a, b);
            const [ms, mt] = gridAt(n, a0 + GRID / 4, b0 + GRID / 4);
            const out = unit(faceWay(n.face, s + (s - ms) * 1e-4, t + (t - mt) * 1e-4));
            const there = owners(drawn, out)[0]!;
            if (key(there) === key(n)) continue;
            // (Where the point is on its grid.)
            const [s2, t2] = there.face === n.face ? [s, t] : onFace(there.face, d);
            const whole = across(there.depth) * GRID;
            const [x, y] = [s2 * whole - there.i * GRID, t2 * whole - there.j * GRID];
            const [xi, yi] = [Math.round(x * 2) / 2, Math.round(y * 2) / 2];
            expect(Math.abs(x - xi), name).toBeLessThan(1e-6);
            expect(Math.abs(y - yi), name).toBeLessThan(1e-6);
            let theirs: V3;
            if (Number.isInteger(xi) && Number.isInteger(yi)) theirs = vertexAt(there, xi, yi, eye, R, 0, ranges, heightAt);
            else {
              const [p, r] = Number.isInteger(xi) ? [vertexAt(there, xi, yi - 0.5, eye, R, 0, ranges, heightAt), vertexAt(there, xi, yi + 0.5, eye, R, 0, ranges, heightAt)] : [vertexAt(there, xi - 0.5, yi, eye, R, 0, ranges, heightAt), vertexAt(there, xi + 0.5, yi, eye, R, 0, ranges, heightAt)];
              theirs = [(p[0] + r[0]) / 2, (p[1] + r[1]) / 2, (p[2] + r[2]) / 2];
            }
            const gap = Math.hypot(mine[0] - theirs[0], mine[1] - theirs[1], mine[2] - theirs[2]);
            expect(gap, `${name}: ${key(n)} ${a},${b} against ${key(there)}`).toBeLessThan(0.002);
            if (there.depth < n.depth) {
              // (Where a finer node meets a coarser: it is its parent there, the coarser its own self.)
              expect(morphOf(Math.hypot(d[0] * R - eye[0], d[1] * R - eye[1], d[2] * R - eye[2]), n.depth, ranges), name).toBe(1);
            }
            checked++;
          }
        }
    }
    expect(checked).toBeGreaterThan(5000);
  });

  it('keeps a node within its range, past its finer range, unless culled', () => {
    for (const { name, eye } of eyes)
      for (const { node: n } of selected(eye, R, 0, ranges)) {
        const s = sphereOf(n, R);
        const off = Math.hypot(s.c[0] - eye[0], s.c[1] - eye[1], s.c[2] - eye[2]) - s.r;
        expect(off, name).toBeLessThanOrEqual(ranges.range[n.depth]!);
      }
  });

  it('meets its neighbours exactly even with the LOD distance at its lowest, its morph shortened to', () => {
    const low = rangesOf(R, { ...TERRAIN_DEFAULTS, K: 2 });
    for (let d = 1; d < LEAF; d++) {
      expect(low.start[d]!).toBeGreaterThan(0.7);
      expect(low.start[d]!).toBeLessThan(0.95);
    }
    for (const { eye } of eyes) {
    const drawn = selected(eye, R, 0, low);
    for (const x of drawn)
      for (const [a, b] of around(x)) {
        const n = x.node;
        const there = owners(drawn, unit(faceWay(n.face, ...gridAt(n, a, b))));
        expect(there.length).toBe(1);
        expect(Math.abs(there[0]!.depth - n.depth)).toBeLessThanOrEqual(1);
      }
    }
  });

  it('still meets its neighbours drawn in detail as little far as its pieces’ room may ask: to a K of 1.4 in a face’s middle, 1 by its edge, 0.9 at its corner', () => {
    // (Its nodes smaller there: shareFor. Those in sight: the planet hides the great ones of its other faces.)
    for (const [K, d] of [[1.4, [0.04, 1, 0.07]], [1, [1, 0.2, 0.98]], [0.9, [1, 0.97, 0.98]]] as const)
      for (const high of [2, 400]) {
        const eye = unit(d).map((c) => c * (R + high)) as unknown as V3;
        const drawn = selected(eye, R, 0, rangesOf(R, { ...TERRAIN_DEFAULTS, K, finest: 48 * K }), cull);
        let [worst, met] = [0, 0];
        for (const x of drawn)
          for (const [a, b] of around(x))
            for (const there of owners(drawn, unit(faceWay(x.node.face, ...gridAt(x.node, a, b))))) [worst, met] = [Math.max(worst, Math.abs(there.depth - x.node.depth)), met + 1];
        expect(worst, `K ${K}, ${high} m up`).toBe(1);
        expect(met, `K ${K}, ${high} m up`).toBeGreaterThan(500);
      }
  });

  it('is drawn in detail less far only for want of room for its pieces, and as far as it is set again once there is', () => {
    const beat = { room: 1024, used: 1000, waiting: 0, full: false };
    // (All there, whatever room is left: as it is. Some still waiting for their tiles: as it is.)
    expect(shareFor(1, 4, beat)).toBe(1);
    expect(shareFor(0.8, 4, beat)).toBe(0.8);
    expect(shareFor(0.8, 4, { ...beat, used: 300, waiting: 5 })).toBe(0.8);
    // (No room: less far, the more the more are wanting, never under a K of 0.9.)
    const [few, many] = [10, 500].map((waiting) => shareFor(1, 4, { ...beat, used: 1024, waiting, full: true }));
    expect(few).toBeLessThan(1);
    expect(few).toBeGreaterThan(0.97);
    expect(many).toBeLessThan(0.85);
    let share = 1;
    for (let k = 0; k < 100; k++) share = shareFor(share, 4, { ...beat, used: 1024, waiting: 500, full: true });
    expect(share * 4).toBeCloseTo(0.9, 9);
    expect(shareFor(0.1, 4, { ...beat, used: 1024, waiting: 500, full: true })).toBe(0.1);
    // (Room again: a little further each beat, to all of it.)
    const next = shareFor(share, 4, { ...beat, used: 300 });
    expect(next / share).toBeCloseTo(1.01, 9);
    for (let k = 0; k < 200; k++) share = shareFor(share, 4, { ...beat, used: 300 });
    expect(share).toBe(1);
  });

  it('culls only what the solid planet hides, or what is past the eye\'s sides', () => {
    let culled = 0;
    for (const { eye } of eyes)
      for (let depth = 0; depth <= 10; depth += 2)
        for (let k = 0; k < 60; k++) {
          const { node } = nodeAt(near(unit(eye), 10 ** (2 + random() * 5)), depth);
          if (!hidden(node, eye, R, cull)) continue;
          culled++;
          const [, high] = cull.heights(node);
          const solid = R + cull.lowest;
          for (const [a, b] of [[0, 0], [GRID, 0], [0, GRID], [GRID, GRID], [GRID / 2, GRID / 2], [GRID / 2, 0], [0, GRID / 2]] as const) {
            const p = wayAt(node, a, b).map((c) => c * (R + high)) as unknown as V3;
            // (The way from the eye to it passes through the solid planet.)
            const to: V3 = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
            const l = Math.hypot(...to);
            const t = Math.max(0, Math.min(l, -(eye[0] * to[0] + eye[1] * to[1] + eye[2] * to[2]) / l));
            const closest = Math.hypot(eye[0] + (to[0] / l) * t, eye[1] + (to[1] / l) * t, eye[2] + (to[2] / l) * t);
            expect(closest).toBeLessThan(solid);
          }
        }
    expect(culled).toBeGreaterThan(50);
  });

  it('stays within its budgets from the ground to orbit, in a view, the planet hiding what is behind it', () => {
    // (Measured 2026-12-10, its heights within 50 m of the map's as phase 2's nodes will have them: from the ground, some 565 quarters in a view at a
    // face's middle, 1,100 near its edge (the cube's nodes smaller there), 512 triangles each; fewer from higher up. All round, its heights as loose as
    // the map's bounds are now, some 2,500 to 8,500 from the ground.)
    const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    const count = (x: Drawn[]) => x.reduce((s, y) => s + [1, 2, 4, 8].filter((b) => y.quarters & b).length, 0);
    const tight: Culling = { heights: (n) => [bounds.of(n).low - 50, bounds.of(n).high + 50], lowest: cull.lowest };
    for (const { name, eye, high, ground } of eyes) {
      const d = unit(eye);
      const east = unit(cross([0, 1, 0], d));
      const north = cross(d, east);
      const down = high > 50_000 ? 1.2 : 0.15;
      const ahead = unit(north.map((c, i) => c * Math.cos(down) - d[i]! * Math.sin(down)) as unknown as V3);
      const up = cross(east, ahead);
      const plane = (n: V3) => [n[0], n[1], n[2], -(n[0] * eye[0] + n[1] * eye[1] + n[2] * eye[2])] as const;
      const side = (axis: V3, half: number, sign: number) => unit(ahead.map((c, i) => c * Math.sin(half) + sign * axis[i]! * Math.cos(half)) as unknown as V3);
      // (90 degrees wide, 60 tall: level near the ground, looking down from high up.)
      const planes = [plane(side(east, Math.PI / 4, 1)), plane(side(east, Math.PI / 4, -1)), plane(side(up, Math.PI / 6, 1)), plane(side(up, Math.PI / 6, -1))];
      // (From 2 m over 1,500 places on the land of six worlds, 2026-12-12: some 1,670 on the whole, a tenth of them over 2,450. Up to twice as many near a cube's corner, its nodes
      // smallest there, or among mountains.)
      expect(count(selected(eye, R, ground, ranges, { ...tight, planes })), name).toBeLessThan(3300);
      expect(count(selected(eye, R, ground, ranges, cull)), name).toBeLessThan(10_000);
      // (Its finest wherever the eye is within the finest's range of the ground.)
      if (high < ranges.range[LEAF]!) expect(selected(eye, R, ground, ranges, cull).some((x) => x.node.depth === LEAF), name).toBe(true);
    }
  });

  it('asks for as many pieces on a small moon as on an Earth, its finest ground no finer than need be (one of 370 km asked for 156,000, 1,024 held: its land never all made)', () => {
    const asked = (radius: number, high: number) => {
      let used = 0;
      const way = [0.3, 0.1, 1].map((c) => (c / Math.hypot(0.3, 0.1, 1)) * (radius + high)) as unknown as V3;
      selected(way, radius, 0, rangesOf(radius), null, { ready: () => true, used: () => void used++, missing: () => {} });
      return used;
    };
    const earth = 6_371_000;
    expect(fineDepth(earth)).toBe(LEAF);
    for (const high of [2, 300, 3000]) for (const radius of [370_000, 1_250_000, 3_390_000]) expect(asked(radius, high), `${radius / 1000} km, ${high} m up`).toBeLessThanOrEqual(asked(earth, high));
    // (Its ground within 200 m as fine as asked: its points 2.5 m apart at most.)
    for (const radius of [370_000, 1_250_000, earth]) {
      const { range } = rangesOf(radius);
      expect(range[fineDepth(radius)]).toBeGreaterThanOrEqual(TERRAIN_DEFAULTS.finest);
      expect(nodeSide(fineDepth(radius), radius) / GRID).toBeLessThanOrEqual(2.5);
      // (Each twice the next at least: neighbours one level apart at most.)
      for (let d = 1; d < LEAF; d++) expect(range[d]! / range[d + 1]!).toBeGreaterThanOrEqual(2 - 1e-9);
    }
  });

  it('changes little for a small move of the eye', () => {
    const { eye } = eyes[1]!;
    const a = new Set(selected(eye, R, 0, ranges).map((x) => `${key(x.node)}:${x.quarters}`));
    const moved = [eye[0] + 0.6, eye[1] - 0.3, eye[2] + 0.5] as V3;
    const b = new Set(selected(moved, R, 0, ranges).map((x) => `${key(x.node)}:${x.quarters}`));
    const changed = [...a].filter((x) => !b.has(x)).length + [...b].filter((x) => !a.has(x)).length;
    expect(changed).toBeLessThan(12);
  });

  it("bounds the map under each node, read aside as the land is", () => {
    for (let k = 0; k < 3000; k++) {
      const d = unit([random() - 0.5, random() - 0.5, random() - 0.5]);
      const h = mapAt(map.cells, map.size, aside(d, map.radiusKm))[0]!;
      for (const depth of [0, 2, 5, 9]) {
        const b = bounds.of(nodeAt(d, depth).node);
        expect(sent.of(nodeAt(d, depth).node)).toEqual(b);
        expect(h).toBeGreaterThanOrEqual(b.low - 1e-3);
        expect(h).toBeLessThanOrEqual(b.high + 1e-3);
      }
    }
  });
});
