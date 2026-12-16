// The forest's trees for the 3D world, in the Witness's painterly way (the owner's choice, 2026-12-10): the spruce, the oak, the beech and the birch
// they picked, each from its seed. A tree is its wood, one smooth surface (its limbs blended into each other, meshed and simplified: woodMesh,
// simplify), and its crown, clumps covered in leaf cards lit as volumes. Each corner: place, normal, colour (the wood's: the way it runs there),
// then its material, u, v; glTrees.ts paints each material. Pure; slow (a second or so a tree): made in treeWorker.ts.

type V3 = [number, number, number];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(...a) || 1));
const mix = (a: V3, b: V3, t: number): V3 => add(a, mul(sub(b, a), t));
const rot = (v: V3, axis: V3, a: number): V3 => {
  const [c, s] = [Math.cos(a), Math.sin(a)];
  return add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1 - c)));
};
function rng(seed: number) {
  let s = seed >>> 0;
  return () => ((s = (s * 1664525 + 1013904223) >>> 0) / 4294967296);
}


/**
 * Materials, as glTrees.ts paints them: the wood (its colour the tree's `bark`), the leaves (each a card cut to its shape). Those after `birch` are the
 * flora's (docs/FLORA.md: kinds.ts), none of them in Play in 3D's forest yet: pine needles in brushes, larch tufts, bare twigs, scaly bark, pine bark,
 * an acacia's feathery leaves; the jungle's: a palm's feather frond, a fan leaf, a fern's lacy frond, bamboo's narrow leaves, cecropia's hands, a ringed
 * trunk (palms, bamboo), a mossy bark; the deserts': a bud (a flower or a fruit, never a leaf), a cactus's ribbed skin, a prickly pear's pad, red earth
 * (a termite mound), an agave's sword, grass blades; the woods' and meadows': flower heads of four forms (cup, spike, umbel, globe: buds), a cushion's
 * skin, pale lichen, a mushroom (there only in autumn), a fallen trunk's bark, mossy on top; the salt's: a glasswort's fleshy beads; the jungle's
 * and the shore's: a banana's torn paddle, an elephant ear's heart, beards of moss, cast-up weed; the wet ground's: a lily's notched pad; the bare
 * worlds': the microbial mats' own stone. A grown tree's spray of leaves, its leaf drawn from its species' numbers (foliage.ts).
 */
export const MAT = { spruceBark: 7, sprig: 13, beechLeaf: 12, oakLeaf: 15, birchLeaf: 17, oak: 28, beech: 29, birch: 23, needles: 18, tufts: 19, twig: 20, scales: 30, pine: 31, feather: 21, frond: 22, fan: 24, fern: 25, lance: 26, hand: 27, rings: 32, moss: 33, bud: 34, cactus: 35, pad: 36, earth: 37, strap: 38, blade: 39, cup: 40, spike: 41, umbel: 42, globe: 43, cushion: 44, lichen: 45, fungus: 46, log: 47, bead: 48, paddle: 49, heart: 50, beard: 51, wrack: 52, lily: 53, matStone: 54, spray: 55, bark: 56, torn: 57, plume: 58 } as const;
const M = { smoothBark: MAT.spruceBark, sprig: MAT.sprig, bigLeaf: MAT.beechLeaf, oakLeaf: MAT.oakLeaf, birchLeaf: MAT.birchLeaf, oakBark: MAT.oak, beechBark: MAT.beech, birch: MAT.birch, needles: MAT.needles, tufts: MAT.tufts, twig: MAT.twig, scales: MAT.scales, pineBark: MAT.pine, lance: MAT.lance, rings: MAT.rings } as const;
/** The materials that are leaves (a crown's, darker inside it). */
export const LEAVES: readonly number[] = [MAT.sprig, MAT.beechLeaf, MAT.oakLeaf, MAT.birchLeaf, MAT.needles, MAT.tufts, MAT.feather, MAT.frond, MAT.fan, MAT.fern, MAT.lance, MAT.hand, MAT.bud, MAT.strap, MAT.blade, MAT.cup, MAT.spike, MAT.umbel, MAT.globe, MAT.fungus, MAT.bead, MAT.paddle, MAT.heart, MAT.beard, MAT.lily, MAT.spray, MAT.plume];
type UV = [number, number];
/** Floats a corner. */
export const STRIDE = 12;

class Mesh {
  out: number[] = [];
  /** The colour of its bark. */
  bark: V3 = [0.29, 0.21, 0.155];
  tri(p: [V3, V3, V3], uv: [UV, UV, UV], col: V3, mat: number, normals?: [V3, V3, V3], from?: V3) {
    let n = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
    if (from && dot(n, sub(mul(add(add(p[0], p[1]), p[2]), 1 / 3), from)) < 0) n = mul(n, -1);
    for (let i = 0; i < 3; i++) this.out.push(...p[i]!, ...(normals ? normals[i]! : n), ...col, mat, ...uv[i]!);
  }
  quad(a: V3, b: V3, c: V3, d: V3, ua: UV, ub: UV, uc: UV, ud: UV, col: V3, mat: number, na?: [V3, V3, V3, V3]) {
    this.tri([a, b, c], [ua, ub, uc], col, mat, na && [na[0], na[1], na[2]]);
    this.tri([a, c, d], [ua, uc, ud], col, mat, na && [na[0], na[2], na[3]]);
  }
}

/** The way wood runs, as a corner's colour carries it: any two pointing the same way round (ways, not directions). */
const wayOf = (d: V3): V3 => {
  const w = unit(d);
  return dot(w, [0.2, 1, 0.1]) < 0 ? mul(w, -1) : w;
};
/** A trunk or limb along points, tapering; u round it, v metres along; its colour the way it runs (the bark's is the tree's). `radii`: its radius at each point, in place of r0 to r1. */
function limb(m: Mesh, pts: V3[], r0: number, r1: number, sides: number, col: V3, mat: number, v0 = 0, wobble = 0, random = rng(1), radii?: number[]) {
  let along = v0;
  let prev: { ring: V3[]; v: number } | null = null;
  for (let i = 0; i < pts.length; i++) {
    const t = i / (pts.length - 1);
    const way = unit(sub(pts[Math.min(i + 1, pts.length - 1)]!, pts[Math.max(i - 1, 0)]!));
    const u = unit(cross(way, Math.abs(way[1]) > 0.95 ? [1, 0, 0] : [0, 1, 0]));
    const w = cross(way, u);
    const r = radii ? radii[i]! : r0 + (r1 - r0) * t;
    if (i) along += Math.hypot(...sub(pts[i]!, pts[i - 1]!));
    const ring: V3[] = [];
    for (let k = 0; k <= sides; k++) {
      const a = (k / sides) * 2 * Math.PI;
      const rr = r * (1 + wobble * (Math.sin(a * 3 + i * 1.7) * 0.5 + (random() - 0.5) * 0.4));
      ring.push(add(pts[i]!, add(mul(u, Math.cos(a) * rr), mul(w, Math.sin(a) * rr))));
    }
    if (prev) {
      for (let k = 0; k < sides; k++) {
        const n = (p: V3, c: V3) => unit(sub(p, c));
        const [a, b, c, d] = [prev.ring[k]!, prev.ring[k + 1]!, ring[k + 1]!, ring[k]!];
        const cp = pts[i - 1]!, cc = pts[i]!;
        m.quad(a, b, c, d, [k / sides, prev.v], [(k + 1) / sides, prev.v], [(k + 1) / sides, along], [k / sides, along], wayOf(sub(cc, cp)), mat, [n(a, cp), n(b, cp), n(c, cc), n(d, cc)]);
      }
    }
    prev = { ring, v: along };
  }
}

/** A curved path from a to b, sagging or rising by `bend`, with a little wander. */
function path(a: V3, b: V3, bend: number, n: number, random: () => number, wander = 0): V3[] {
  const out: V3[] = [];
  for (let i = 0; i <= n; i++) {
    const t = i / n;
    const p = mix(a, b, t);
    out.push(add(p, [(random() - 0.5) * wander * Math.sin(Math.PI * t), bend * Math.sin(Math.PI * t) + (random() - 0.5) * wander * Math.sin(Math.PI * t), (random() - 0.5) * wander * Math.sin(Math.PI * t)]));
  }
  return out;
}

/** A card along a curve: u 0..1 along it, v -1..1 across; facing `up` round the curve. `look` the normals it is lit by. */
function card(m: Mesh, pts: V3[], width: (t: number) => number, upOf: (t: number, way: V3) => V3, col: V3, mat: number, look: (p: V3) => V3) {
  const n = pts.length - 1;
  const edges = pts.map((p, i) => {
    const way = unit(sub(pts[Math.min(i + 1, n)]!, pts[Math.max(i - 1, 0)]!));
    const side = unit(cross(way, upOf(i / n, way)));
    const w = width(i / n);
    return [add(p, mul(side, -w)), add(p, mul(side, w))] as const;
  });
  for (let i = 0; i < n; i++) {
    const [a, b] = edges[i]!, [c, d] = edges[i + 1]!;
    const [t0, t1] = [i / n, (i + 1) / n];
    m.quad(a, b, d, c, [t0, -1], [t0, 1], [t1, 1], [t1, -1], col, mat, [look(a), look(b), look(d), look(c)]);
  }
}

// Play in 3D's forest colours (camera/world.ts COLORS).
const LEAF: V3 = [0.288, 0.398, 0.201], LEAF2: V3 = [0.226, 0.312, 0.158], BARK: V3 = [0.29, 0.21, 0.155], TUFT: V3 = [0.491, 0.582, 0.309];

/** A clump: an ellipsoid (centre, its three half-axes along `ax`) covered in cards; lit as a volume of its own, a little as the whole crown is. */
function clump(m: Mesh, r: () => number, o: { at: V3; ax: [V3, V3, V3]; size: V3; crown: V3; cards: number; long: number; wide: number; cols: [V3, V3]; mat: number; down?: number; along?: V3; twigs?: number; twigCol?: V3; level?: number }) {
  const { at, ax, size } = o;
  const place = (d: V3): V3 => add(at, add(add(mul(ax[0], d[0] * size[0]), mul(ax[1], d[1] * size[1])), mul(ax[2], d[2] * size[2])));
  const look = (p: V3) => unit(add(add(mul(unit(sub(p, at)), 0.8), mul(unit(sub(p, o.crown)), 0.3)), [0, 0.12, 0]));
  for (let i = 0; i < o.cards; i++) {
    const inner = i < o.cards * 0.3;
    // (More on top and outside than underneath.)
    let d = unit([r() * 2 - 1, r() * 2 - 1 + 0.35, r() * 2 - 1]);
    const p = place(mul(d, inner ? 0.55 : 0.78 + 0.25 * r()));
    const out = unit(sub(p, at));
    const tangent = unit(cross(out, unit([r() - 0.5, r() - 0.5, r() - 0.5])));
    const way = unit(add(add(mul(tangent, 0.8), mul(out, 0.55)), add([0, -(o.down ?? 0.25), 0], mul(o.along ?? [0, 0, 0], 0.7))));
            const L = o.long * (0.8 + 0.4 * r()) * (inner ? 1.2 : 1);
    // (A conifer's sprigs, the flora's: `level` of them hung along their boughs, the larch's and the young pine's. From the draws
    // already made: the crown keeps its shape.)
    const flat = o.level && o.along ? held(way, tangent, d[0], o.along, ax[2], o.down ?? 0.25, o.level) : null;
    const a = add(p, mul(flat?.way ?? way, -L * 0.35));
    const col = mul(mix(o.cols[1], o.cols[0], r()), inner ? 0.7 : 0.95 + 0.12 * r());
    const face = flat?.face ?? unit(add(out, [0, 0.6, 0]));
    // (One flat quad a leaf; the random draws of the bent one kept, so the crown is the same.)
    path(a, add(a, mul(way, L)), 0, 1, r);
    r(); r(); r();
    // (Three in ten left out, the rest a little bigger: the crown as thick, fewer cards. Their draws are made all the same.)
    if (i % 10 === 2 || i % 10 === 5 || i % 10 === 8) continue;
    // (The middle level: three in ten of them, bigger still.)
    if (MID && i % 10 !== 0 && i % 10 !== 4 && i % 10 !== 7) continue;
    const grow = LEAF_GROW * (MID ? MID_GROW : 1);
        const big = path(a, add(a, mul(flat?.way ?? way, L * grow)), 0, 1, rng(0));
    card(m, big, (t) => o.wide * L * grow, () => face, col, LOOSE ? o.mat + 0.449 * LOOSE() : o.mat, look);
  }
  if (!o.twigs) return;
  // Its twigs (the flora's trees): bare in winter, seen through its gaps the rest of the year. A stream of their own: its leaves stay where they were.
  const t = rng(Math.floor((at[0] * 73.1 + at[1] * 31.7 + at[2] * 57.3) * 1000));
  for (let i = 0; i < (MID ? Math.ceil(o.twigs / 2) : o.twigs); i++) {
    const d = unit([t() * 2 - 1, t() * 2 - 1 + 0.45, t() * 2 - 1]);
    const a0 = place(mul(d, 0.1));
    const a1 = place(mul(d, 0.8 + 0.25 * t()));
    const long = Math.hypot(...sub(a1, a0));
    const up = unit(cross(sub(a1, a0), unit([t() - 0.5, t() - 0.5, t() - 0.5])));
    card(m, [a0, a1], () => long * (MID ? 0.42 : 0.34), () => up, o.twigCol ?? BARK, M.twig, () => d);
  }
}

/**
  * A conifer's sprig hung along its bough (clump `level`: the larch's, the young pine's; the spruce has boughs of its own, `arm`): they hang below it,
 * out and down (by `down`, more or less as its random `tangent` rises), a curtain seen face on from the side, spread a little across the bough as
 * far as the tangent lies along its `side`; at the bough's end (`at`, -1 at its foot to 1 there) they turn out and up, lying flat. So much (`level`)
 * of each, the rest as it was: some sprigs still go their own way.
 */
function held(way: V3, tangent: V3, at: number, along: V3, side: V3, down: number, level: number): { way: V3; face: V3 } {
  const spread = tangent[0] * side[0] + tangent[1] * side[1] + tangent[2] * side[2];
  const tip = Math.min(1, Math.max(0, (at - 0.5) / 0.4));
  const hang = (0.45 + 1.1 * down) * (1 - tip) - 0.3 * tip + 0.3 * tangent[1];
  const to = unit(mix(way, unit(add(add(mul(along, 1 - 0.35 * (1 - tip)), mul(side, spread * 0.55)), [0, -hang, 0])), level));
  const up = unit(sub([0, 1, 0], mul(to, to[1])));
  const curtain = unit(add(side, [0, 0.25, 0]));
  return { way: to, face: unit(mix(unit(add(cross(to, side), [0, 0.3, 0])), unit(mix(curtain, up, tip)), level)) };
}

/**
 * A bottle tree's trunk (the flora's baobab, broadleaf `bottle`): `stems` stems fused in a ring into one wood, swelling out under half way (`swell`)
 * and drawn in to a neck (`neck`, a share of the ring's width at the foot) where its limbs leave; folded where the stems meet, like an elephant's leg.
 */
function bottle(segs: Seg[], r: () => number, o: Broadleaf, top: V3) {
  const { stems, swell, neck } = o.bottle!;
  // (The more stems, the further apart and the thinner: an old one's folds deeper.)
  const [ring, thick] = [o.r0 * (0.5 + 0.03 * stems), o.r0 * (0.6 - 0.025 * stems)];
  const turn = r() * 6.28;
  for (let i = 0; i < stems; i++) {
    const a = turn + (i / stems) * 6.28 + (r() - 0.5) * 0.4;
    const out: V3 = [Math.cos(a), 0, Math.sin(a)];
    const pts: V3[] = [];
    for (let j = 0; j <= 6; j++) {
      const t = j / 6;
      pts.push(add(mix([0, -0.3, 0], top, t), mul(out, ring * (1 - t + neck * t) * (1 + swell * Math.sin(Math.PI * Math.min(1, t * 1.25))))));
    }
    const chain = chainId++;
    for (let j = 0; j < 6; j++) segs.push({ chain, a: pts[j]!, b: pts[j + 1]!, ra: thick * (1 - (0.45 * j) / 6), rb: thick * (1 - (0.45 * (j + 1)) / 6) });
    traced.push({ pts, r0: thick, r1: thick * 0.55 });
  }
}

/** A tree's wood as one smooth surface: its limbs as tapered capsules blended into one another (each joint filleted), meshed by surface nets, lit by the field's own gradient. Each corner carries, in its colour, the way the wood runs there, blended between the limbs that meet: the bark painted along it in 3D (glTrees.ts) runs on through the forks. */
type Seg = { a: V3; b: V3; ra: number; rb: number; chain?: number };
function woodMesh(m: Mesh, segs: Seg[], mat: number, cell = 0.035) {
  // (A young tree's stem may be all too thin for the grid: tubes alone.)
    if (!segs.length) return;
  const lo: V3 = [Infinity, Infinity, Infinity], hi: V3 = [-Infinity, -Infinity, -Infinity];
  const blend = (s: Seg, t: number) => Math.max(0.03, 0.55 * (s.ra + (s.rb - s.ra) * t));
  for (const s of segs) for (let k = 0; k < 3; k++) {
    const pad = Math.max(s.ra, s.rb) * 1.6 + 0.1;
    lo[k] = Math.min(lo[k]!, s.a[k]! - pad, s.b[k]! - pad);
    hi[k] = Math.max(hi[k]!, s.a[k]! + pad, s.b[k]! + pad);
  }
  // (The flora's trees: nothing of it meshed deeper than 0.45 m under the ground, the rounded end of its foot left open there, out of sight;
  // its trunk goes 0.3 m down, for slopes.)
  if (THIN) lo[1] = Math.max(lo[1], -0.45);
  const n = [0, 1, 2].map((k) => Math.ceil((hi[k]! - lo[k]!) / cell) + 1) as [number, number, number];
  const F = new Float32Array(n[0] * n[1] * n[2]).fill(1);
  const idx = (x: number, y: number, z: number) => (z * n[1] + y) * n[0] + x;
  const segDist = (s: Seg, p: V3) => {
    const ba = sub(s.b, s.a);
    const t = Math.min(1, Math.max(0, dot(sub(p, s.a), ba) / (dot(ba, ba) || 1)));
    return [Math.hypot(...sub(p, add(s.a, mul(ba, t)))) - (s.ra + (s.rb - s.ra) * t), t] as const;
  };
  const chains = new Map<number, Seg[]>();
  segs.forEach((s, i) => chains.set(s.chain ?? -1 - i, [...(chains.get(s.chain ?? -1 - i) ?? []), s]));
  for (const chain of chains.values()) {
    const g0 = [0, 1, 2].map((k) => Math.max(0, Math.floor((Math.min(...chain.flatMap((s) => [s.a[k]!, s.b[k]!])) - Math.max(...chain.map((s) => Math.max(s.ra, s.rb))) * 1.6 - 0.08 - lo[k]!) / cell)));
    const g1 = [0, 1, 2].map((k) => Math.min(n[k]! - 1, Math.ceil((Math.max(...chain.flatMap((s) => [s.a[k]!, s.b[k]!])) + Math.max(...chain.map((s) => Math.max(s.ra, s.rb))) * 1.6 + 0.08 - lo[k]!) / cell)));
    for (let z = g0[2]!; z <= g1[2]!; z++)
      for (let y = g0[1]!; y <= g1[1]!; y++)
        for (let x = g0[0]!; x <= g1[0]!; x++) {
          const p: V3 = [lo[0] + x * cell, lo[1] + y * cell, lo[2] + z * cell];
          let d = Infinity, k = 0.03;
          for (const s of chain) {
            const [ds, t] = segDist(s, p);
            if (ds < d) { d = ds; k = blend(s, t); }
          }
          const i = idx(x, y, z), a = F[i]!;
          const h = Math.max(k - Math.abs(a - d), 0) / k;
          F[i] = Math.min(a, d) - h * h * k * 0.25;
        }
  }
  const at = (x: number, y: number, z: number) => F[idx(Math.min(n[0] - 1, Math.max(0, x)), Math.min(n[1] - 1, Math.max(0, y)), Math.min(n[2] - 1, Math.max(0, z)))]!;
  // Surface nets: a corner in each cell the surface crosses, at the mean of its crossings.
  const vid = new Int32Array(n[0] * n[1] * n[2]).fill(-1);
  const verts: V3[] = [];
  const C = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [1, 1, 0], [0, 0, 1], [1, 0, 1], [0, 1, 1], [1, 1, 1]];
  const E = [[0, 1], [2, 3], [4, 5], [6, 7], [0, 2], [1, 3], [4, 6], [5, 7], [0, 4], [1, 5], [2, 6], [3, 7]];
  for (let z = 0; z < n[2] - 1; z++)
    for (let y = 0; y < n[1] - 1; y++)
      for (let x = 0; x < n[0] - 1; x++) {
        const v = C.map(([a, b, c]) => F[idx(x + a!, y + b!, z + c!)]!);
        let inside = 0;
        for (const q of v) if (q < 0) inside++;
        if (inside === 0 || inside === 8) continue;
        let s: V3 = [0, 0, 0], k = 0;
        for (const [e0, e1] of E) {
          const [a, b] = [v[e0!]!, v[e1!]!];
          if (a < 0 === b < 0) continue;
          const t = a / (a - b);
          const p0 = C[e0!]!, p1 = C[e1!]!;
          s = add(s, [p0[0]! + (p1[0]! - p0[0]!) * t, p0[1]! + (p1[1]! - p0[1]!) * t, p0[2]! + (p1[2]! - p0[2]!) * t]);
          k++;
        }
        vid[idx(x, y, z)] = verts.push([lo[0] + (x + s[0] / k) * cell, lo[1] + (y + s[1] / k) * cell, lo[2] + (z + s[2] / k) * cell]) - 1;
      }
  // Each corner's normal from the field, and the way the wood runs there.
  const sample = (p: V3) => {
    const f = [0, 1, 2].map((k) => (p[k]! - lo[k]!) / cell);
    const i0 = f.map(Math.floor), t = f.map((v, k) => v - i0[k]!);
    let out = 0;
    for (const [a, b, c] of C) out += at(i0[0]! + a!, i0[1]! + b!, i0[2]! + c!) * (a ? t[0]! : 1 - t[0]!) * (b ? t[1]! : 1 - t[1]!) * (c ? t[2]! : 1 - t[2]!);
    return out;
  };
  // Its triangles, as indices into its corners.
  const tris: number[] = [];
  const quad = (a: number, b: number, c: number, d: number, flip: boolean) => tris.push(...(flip ? [a, d, c, a, c, b] : [a, b, c, a, c, d]));
  for (let z = 1; z < n[2] - 1; z++)
    for (let y = 1; y < n[1] - 1; y++)
      for (let x = 1; x < n[0] - 1; x++) {
        const v0 = F[idx(x, y, z)]! < 0;
        // (The edges from this grid point along x, y and z: the four cells round each make a quad.)
        if (v0 !== F[idx(x + 1, y, z)]! < 0) quad(vid[idx(x, y - 1, z - 1)]!, vid[idx(x, y, z - 1)]!, vid[idx(x, y, z)]!, vid[idx(x, y - 1, z)]!, v0);
        if (v0 !== F[idx(x, y + 1, z)]! < 0) quad(vid[idx(x - 1, y, z - 1)]!, vid[idx(x - 1, y, z)]!, vid[idx(x, y, z)]!, vid[idx(x, y, z - 1)]!, v0);
        if (v0 !== F[idx(x, y, z + 1)]! < 0) quad(vid[idx(x - 1, y - 1, z)]!, vid[idx(x, y - 1, z)]!, vid[idx(x, y, z)]!, vid[idx(x - 1, y, z)]!, v0);
      }
  const kept = simplify(verts, tris, MID ? MID_DECIMATE : DECIMATE, THIN ? highUp : undefined);
  // Each corner's normal from the field, and the way the wood runs there: after the simplification, so the light is the smooth surface's.
  const e = cell * 0.7;
  const normalAt = (p: V3) => unit([sample(add(p, [e, 0, 0])) - sample(add(p, [-e, 0, 0])), sample(add(p, [0, e, 0])) - sample(add(p, [0, -e, 0])), sample(add(p, [0, 0, e])) - sample(add(p, [0, 0, -e]))]);
  const wayAt = (p: V3) => {
    let w: V3 = [0, 0, 0];
    const ds = segs.map((s) => segDist(s, p)[0]);
    const best = Math.min(...ds);
    segs.forEach((s, i) => {
      const k = Math.exp(-(ds[i]! - best) / 0.06);
      if (k < 0.01) return;
      w = add(w, mul(wayOf(sub(s.b, s.a)), k));
    });
    return unit(w);
  };
  const look = new Map<number, number[]>();
  const corner = (i: number) => {
    if (!look.has(i)) look.set(i, [...verts[i]!, ...normalAt(verts[i]!), ...wayAt(verts[i]!), mat, 0, 0]);
    return look.get(i)!;
  };
  for (const i of kept) m.out.push(...corner(i));
}

/** How far the wood's simplified surface may stray from the smooth one, m. */
const DECIMATE = 0.015;
/**
 * The flora's trees (treeOf `thin`): their wood may stray the further the higher it stands, as no one comes near it: as at eye level up to 5 m,
 * then once more each 4 m, to four times at 16 m (two and a half at the middle level, already seen from 25 m and more).
 */
const highUp = (p: V3) => {
  if (SEAM && Math.abs(p[1] - SEAM.y) < 0.5 && Math.hypot(p[0], p[2]) < SEAM.r * 1.4) return 0.02;
  return Math.min(MID ? 2.5 : 4, 1 + Math.max(0, p[1] - 4) / 4);
};
/** The same, for the middle level. */
const MID_DECIMATE = 0.045;
/**
 * Garland and Heckbert's edge collapse: each corner's quadric of the planes round it, the cheapest edge folded first, never one that turns a
 * triangle over, until any fold would move the surface more than `tol`. The corners keep their places on the surface (endpoints or midpoints). Returns the triangles left.
 * `grow`: so many times `tol` where a fold would put its corner (the flora's trees: more the higher it stands).
 */
function simplify(verts: V3[], tris: number[], tol: number, grow?: (p: V3) => number): number[] {
  const Q = verts.map(() => new Float64Array(10));
  const plane = (a: V3, b: V3, c: V3) => {
    const nn = cross(sub(b, a), sub(c, a));
    const l = Math.hypot(...nn);
    if (l < 1e-12) return null;
    const nv = mul(nn, 1 / l);
    return [...nv, -dot(nv, a)] as [number, number, number, number];
  };
  const addQ = (q: Float64Array, [a, b, c, d]: [number, number, number, number], w = 1) => {
    const v = [a * a, a * b, a * c, a * d, b * b, b * c, b * d, c * c, c * d, d * d];
    for (let i = 0; i < 10; i++) q[i]! += v[i]! * w;
  };
  const errOf = (q: Float64Array, [x, y, z]: V3) =>
    q[0]! * x * x + 2 * q[1]! * x * y + 2 * q[2]! * x * z + 2 * q[3]! * x + q[4]! * y * y + 2 * q[5]! * y * z + 2 * q[6]! * y + q[7]! * z * z + 2 * q[8]! * z + q[9]!;
  const faces: number[][] = [];
  for (let i = 0; i < tris.length; i += 3) {
    const f = [tris[i]!, tris[i + 1]!, tris[i + 2]!];
    if (f[0] === f[1] || f[1] === f[2] || f[0] === f[2]) continue;
    faces.push(f);
    const p = plane(verts[f[0]!]!, verts[f[1]!]!, verts[f[2]!]!);
    if (p) for (const v of f) addQ(Q[v]!, p);
  }
  const around = verts.map(() => new Set<number>());
  faces.forEach((f, i) => f.forEach((v) => around[v]!.add(i)));
  const alive = faces.map(() => true);
  const merged = verts.map((_, i) => i);
  const find = (i: number): number => (merged[i] === i ? i : (merged[i] = find(merged[i]!)));
  const version = verts.map(() => 0);
  // A heap of candidate folds: cost, the two corners, their versions, where to.
  type Fold = { cost: number; a: number; b: number; va: number; vb: number; to: V3 };
  const heap: Fold[] = [];
  const push = (f: Fold) => {
    heap.push(f);
    let i = heap.length - 1;
    while (i > 0) {
      const p = (i - 1) >> 1;
      if (heap[p]!.cost <= heap[i]!.cost) break;
      [heap[p], heap[i]] = [heap[i]!, heap[p]!];
      i = p;
    }
  };
  const pop = () => {
    const top = heap[0]!;
    const last = heap.pop()!;
    if (heap.length) {
      heap[0] = last;
      let i = 0;
      for (;;) {
        const [l, r] = [2 * i + 1, 2 * i + 2];
        let s = i;
        if (l < heap.length && heap[l]!.cost < heap[s]!.cost) s = l;
        if (r < heap.length && heap[r]!.cost < heap[s]!.cost) s = r;
        if (s === i) break;
        [heap[s], heap[i]] = [heap[i]!, heap[s]!];
        i = s;
      }
    }
    return top;
  };
  const candidate = (a: number, b: number) => {
    const q = Q[a]!.map((v, i) => v + Q[b]![i]!);
    let best: Fold | null = null;
    for (const to of [verts[a]!, verts[b]!, mix(verts[a]!, verts[b]!, 0.5)]) {
      const cost = Math.max(0, errOf(q, to));
      if (!best || cost < best.cost) best = { cost, a, b, va: version[a]!, vb: version[b]!, to };
    }
    push(best!);
  };
  const edges = new Set<string>();
  for (const f of faces)
    for (let k = 0; k < 3; k++) {
      const [a, b] = [f[k]!, f[(k + 1) % 3]!];
      const key = a < b ? `${a},${b}` : `${b},${a}`;
      if (!edges.has(key)) {
        edges.add(key);
        candidate(a, b);
      }
    }
  const limit = grow ? (tol * 4) ** 2 : tol * tol;
  while (heap.length) {
    const f = pop();
    if (f.cost > limit) break;
    if (grow && f.cost > (tol * grow(f.to)) ** 2) continue;
    const [a, b] = [f.a, f.b];
    if (find(a) !== a || find(b) !== b || version[a] !== f.va || version[b] !== f.vb) continue;
    // (Never a fold that turns a triangle over, or leaves one squashed flat.)
    let ok = true;
    for (const v of [a, b])
      for (const fi of around[v]!) {
        if (!alive[fi]) continue;
        const face = faces[fi]!;
        if (face.includes(a) && face.includes(b)) continue;
        const P = face.map((i) => verts[i]!);
        const Pn = face.map((i) => (i === a || i === b ? f.to : verts[i]!));
        const n0 = cross(sub(P[1]!, P[0]!), sub(P[2]!, P[0]!)), n1 = cross(sub(Pn[1]!, Pn[0]!), sub(Pn[2]!, Pn[0]!));
        const l1 = Math.hypot(...n1);
        if (dot(n0, n1) <= 0 || l1 < 1e-9 || dot(unit(n0), mul(n1, 1 / l1)) < 0.5) ok = false;
      }
    if (!ok) continue;
    verts[a] = f.to;
    for (let i = 0; i < 10; i++) Q[a]![i]! += Q[b]![i]!;
    merged[b] = a;
    version[a]!++;
    version[b]!++;
    for (const fi of around[b]!) {
      if (!alive[fi]) continue;
      const face = faces[fi]!;
      if (face.includes(a)) {
        alive[fi] = false;
        continue;
      }
      faces[fi] = face.map((i) => (i === b ? a : i));
      around[a]!.add(fi);
    }
    const near = new Set<number>();
    for (const fi of around[a]!) if (alive[fi]) for (const v of faces[fi]!) if (v !== a) near.add(v);
    for (const v of near) candidate(a, v);
  }
  return faces.filter((_, i) => alive[i]).flat();
}

const bough = (m: Mesh, r: () => number, a: V3, b: V3, r0: number, r1: number, col: V3, mat: number, bend = 0.15) => {
  const pts = path(a, b, Math.hypot(...sub(b, a)) * bend, 5, r, 0.15);
  traced.push({ pts, r0, r1 });
  // (The middle level's has fewer sides; its random draws made all the same, so the rest of the tree stays as it is.)
  if (MID) {
    limb(nowhere(), pts, r0, r1, 7, col, mat, 0, 0.03, r);
    limb(m, pts, r0, r1, r0 > 0.15 ? 5 : 3, col, mat, 0, 0, rng(1));
  } else limb(m, pts, r0, r1, 7, col, mat, 0, 0.03, r);
  return pts;
};

/** The same path as `bough` draws, as segments of the tree's wood (the random draws of its tube kept, so the tree is the same tree); what is too thin for the wood's grid goes on as a tube. */
let chainId = 0;
/** Every limb laid as wood, as it goes (its path, its radius at each end): what holds the leaves up. */
let traced: { pts: V3[]; r0: number; r1: number }[] = [];
/** The wood's grid, m, and the thinnest limb it holds (thinner ones go on as tubes, inside the crown). */
let WOOD_CELL = 0.06, WOOD_MIN = 0.075;
const LEAF_GROW = 1.18;
/**
 * The middle level (seen from some 25 to 75 m): the same tree, its wood on a coarser grid and simplified further, its thin limbs and boughs
 * tubes of fewer sides (every one kept, reaching its leaves: none float, the owner's), three leaf cards in seven kept and made bigger.
 * Everything is drawn from the same random streams, so it is the same tree.
 */
let MID = false;
/** The flora's trees (treeOf `thin`): what stands high up made lighter, as no one comes near it. */
let THIN = false;
/** Where a conifer's trunk tube meets its foot (trunkTube): the foot's wood there not simplified at all, so the two meet exactly. */
let SEAM: { y: number; r: number } | null = null;
const MID_GROW = 1.5;
/** The leaves' own numbers, as they are laid (treeOf `loose`): a stream apart from the tree's, so its shape is the same with them or without. */
let LOOSE: (() => number) | null = null;
/** Where the middle level's left-out parts go (made all the same, so the random streams stay as they are). */
const nowhere = () => new Mesh();
const woody = (segs: Seg[], m: Mesh, r: () => number, a: V3, b: V3, r0: number, r1: number, col: V3, mat: number, bend = 0.15) => {
  const pts = path(a, b, Math.hypot(...sub(b, a)) * bend, 5, r, 0.15);
  for (let i = 0; i < pts.length * 8; i++) r();
  const chain = chainId++;
  const MIN = WOOD_MIN;
  const rad = (i: number) => r0 + ((r1 - r0) * i) / (pts.length - 1);
  traced.push({ pts, r0, r1 });
  // (Thinner than the wood's grid from the start: a tube all along, never left out: its leaves would float.)
  if (r0 < MIN) limb(m, pts, r0, r1, MID ? 5 : 6, col, mat, 0, 0, rng(1));
  for (let i = 0; i < pts.length - 1; i++) {
    if (rad(i) < MIN) break;
    if (rad(i + 1) >= MIN) segs.push({ a: pts[i]!, b: pts[i + 1]!, ra: rad(i), rb: rad(i + 1), chain });
    else {
      const t = (rad(i) - MIN) / (rad(i) - rad(i + 1));
      const cut = mix(pts[i]!, pts[i + 1]!, t);
      segs.push({ a: pts[i]!, b: cut, ra: rad(i), rb: MIN, chain });
      limb(m, [mix(pts[i]!, cut, 0.6), ...pts.slice(i + 1)], MIN * 0.9, r1, MID ? 4 : 6, col, mat, 0, 0, rng(1));
    }
  }
  return pts;
};

/**
 * A broadleaf's numbers: its trunk to where its limbs fork (m), how many limbs, how far out and up they reach, its trunk's radius at its foot; its
 * bark, leaves and crown. The flora's (kinds.ts): `low`, where its limbs leave the trunk (a share of it, 0.7 if not said: lower, a deeper crown);
  * `tier`, how high its upper tiers stand (1: as high as its clumps; less, a flat crown); `twigs`, bare twigs a clump, and their colour; `fill`, clumps
  * along each limb as well, round where it forks and on to its ends (a tall tree's deep crown: leaves all along its limbs, not only at their ends),
 * each with fewer cards (`fillCards` of a clump's, 0.6 if not said); `grid`, its wood's grid so many times wider (an old tree's: fewer triangles);
 * `crook`, its trunk bent once its own way (so far out, a share of its height: the savanna's crooked trees); `bottle`, its trunk a ring of stems
 * fused into one swollen, folded wood narrowing to a neck (the baobab: `bottle`); `limbR`, its limbs' thickness, a share of what the trunk's
 * would give them (1 if not said); `planks`, plank roots, so many walls of wood from high up the trunk out over the ground (the jungle giant's).
 * Its parts (the flora's): `lianas` ropes from its high limbs to the ground, `beards` of moss hung under its limbs, `perched` rosettes in its forks,
 * `brackets` of shelf fungus up one side of its trunk; `strands`, a weeping willow's curtains of leaves hanging from each limb's end; `stilts`, a
 * mangrove's arching roots from `from` up its trunk to the mud `out` from it, forking once.
 */
export type Broadleaf = { trunk: number; limbs: number; reach: number; rise: number; r0: number; bark: V3; barkMat: number; leafMat?: number; cols: [V3, V3]; clump: number; leafLong: number; cards: number; flat?: number; weep?: number; low?: number; tier?: number; twigs?: number; twigCol?: V3; fill?: number; fillCards?: number; grid?: number; crook?: number; bottle?: { stems: number; swell: number; neck: number }; limbR?: number; planks?: { n: number; high: number; out: number }; lianas?: number; beards?: number; perched?: number; brackets?: number; strands?: number; stilts?: { n: number; from: number; out: number } };
/** A broadleaf in the Witness's way: a short trunk, a few smooth limbs forking up and out, a big clump of leaves at each end. */
function witnessBroadleaf(seed: number, o: Broadleaf) {
  const m = new Mesh(), r = rng(seed);
  // (A slender tree's limbs on a finer grid: the birch's would fall below the oak's.)
  [WOOD_CELL, WOOD_MIN] = o.r0 < 0.3 ? (MID ? [0.09, 0.1] : [0.05, 0.056]) : MID ? [0.15, 0.17] : [0.075, 0.085];
  if (o.grid) [WOOD_CELL, WOOD_MIN] = [WOOD_CELL * o.grid, WOOD_MIN * o.grid];
  const segs: Seg[] = [];
  const wood = o.barkMat;
  const top0: V3 = [(r() - 0.5) * 0.4, o.trunk, (r() - 0.5) * 0.4];
  const trunk = chainId;
  // (The flora's: a crooked trunk, bent once its own way, from a stream of its own; or a bottle of stems.)
  const rc = rng(seed + 3000);
  const bent = o.crook ? rc() * 6.28 : 0;
  const bend: V3 | null = o.crook ? [Math.cos(bent) * o.crook * o.trunk, o.trunk * (0.35 + 0.25 * rc()), Math.sin(bent) * o.crook * o.trunk] : null;
  const top: V3 = bend ? [top0[0] - bend[0] * 0.45, top0[1], top0[2] - bend[2] * 0.45] : top0;
  const foot: V3 = [0, -0.3, 0];
  const onTrunk = (h: number): V3 => (!bend ? mix(foot, top, (h - foot[1]) / (top[1] - foot[1])) : h <= bend[1] ? mix(foot, bend, (h - foot[1]) / (bend[1] - foot[1])) : mix(bend, top, (h - bend[1]) / (top[1] - bend[1])));
  if (o.bottle) bottle(segs, r, o, top);
  else if (bend) {
    woody(segs, m, r, foot, bend, o.r0, o.r0 * 0.86, o.bark, o.barkMat, 0.03);
    woody(segs, m, r, bend, top, o.r0 * 0.86, o.r0 * 0.72, o.bark, o.barkMat, 0.03);
  } else woody(segs, m, r, [0, -0.3, 0], top, o.r0, o.r0 * 0.72, o.bark, o.barkMat, 0.03);
  const ofTrunk = (chain?: number) => chain === trunk || (!!bend && chain === trunk + 1);
  const k = o.limbR ?? 1;
  // (Its own stream, so the tree's shape stays as it was chosen.) Roots flaring into the ground; the forks closed by a knot of wood.
  const r2 = rng(seed + 1000);

  if (o.planks) planks(m, rng(seed + 4000), o);
  else if (o.barkMat !== M.birch && !o.bottle)
    for (let i = 0; i < 5; i++) {
      const a = (i / 5) * 6.28 + r2() * 0.8;
      const out: V3 = [Math.cos(a), 0, Math.sin(a)];
      const root = path([out[0] * o.r0 * 0.3, o.r0 * 1.4, out[2] * o.r0 * 0.3], [out[0] * o.r0 * (1.7 + 0.5 * r2()), -0.12, out[2] * o.r0 * (1.7 + 0.5 * r2())], -o.r0 * 0.2, 5, r2);
      const chain = 1000 + i;
      for (let k = 0; k < root.length - 1; k++) segs.push({ chain, a: root[k]!, b: root[k + 1]!, ra: o.r0 * (0.46 - 0.3 * k / 5), rb: o.r0 * (0.46 - 0.3 * (k + 1) / 5) });
    }
  const ends: [V3, number, number?][] = [];
  const forks: [V3, V3, V3][] = [];
  let highest = 0;
  const turn = r() * 6.28;
  for (let i = 0; i < o.limbs; i++) {
    const az = turn + (i / o.limbs) * 6.28 + (r() - 0.5) * 0.6;
    const out: V3 = [Math.cos(az), 0, Math.sin(az)];
    const f = r();
    const from = o.bottle ? add(top, [0, -0.5 * f, 0]) : bend ? onTrunk(o.trunk * ((o.low ?? 0.7) + (1 - (o.low ?? 0.7)) * f)) : mix([0, o.trunk * (o.low ?? 0.7), 0], top, f);
    const mid = add(from, add(mul(out, o.reach * 0.55), [0, o.rise * (0.5 + 0.3 * r()), 0]));
    woody(segs, m, r, from, mid, o.r0 * 0.55 * k, o.r0 * 0.32 * k, o.bark, o.barkMat);
    highest = Math.max(highest, from[1]);
    for (const s of [-1, 1]) {
      const way = rot(out, [0, 1, 0], s * (0.35 + 0.3 * r()));
      const end = add(mid, add(mul(way, o.reach * (0.45 + 0.2 * r())), [0, o.rise * (0.35 + 0.4 * r()) - (o.weep ?? 0) * 1.2, 0]));
            woody(segs, m, r, mid, end, o.r0 * 0.3 * k, o.r0 * 0.08 * k, o.bark, o.barkMat);
      ends.push([end, o.clump * (0.85 + 0.3 * r())]);
      forks.push([from, mid, end]);
    }
  }
  // The trunk ends where its last limb leaves it: nothing of it stands up out of the fork (the owner's, 2026-12-10).
  for (let i = segs.length - 1; i >= 0; i--) if (ofTrunk(segs[i]!.chain) && segs[i]!.a[1] >= highest) segs.splice(i, 1);
  for (const s of segs)
    if (ofTrunk(s.chain) && s.b[1] > highest) {
      const t = (highest - s.a[1]) / (s.b[1] - s.a[1]);
      s.b = mix(s.a, s.b, t);
      s.rb = s.ra + (s.rb - s.ra) * t;
    }
  // A tier above them, and one over the middle: a crown heaped up, never an umbrella.
  const hi = Math.max(...ends.map(([e]) => e[1]));
  const n0 = ends.length;
  for (let i = 0; i < n0; i += 2) {
    const [e] = ends[i]!;
    const p = mix(e, ends[(i + 1) % n0]![0], 0.5);
    ends.push([[p[0] * 0.55, hi + o.clump * (0.55 + 0.3 * r()) * (o.tier ?? 1), p[2] * 0.55], o.clump * (0.85 + 0.2 * r())]);
  }
    ends.push([[0, hi + o.clump * 1.15 * (o.tier ?? 1), 0], o.clump * 0.95]);
  if (o.fill) {
    // (Their own stream: the tree's shape stays as it was chosen.) Round each fork, its clump a little out from the limb; then on towards the end.
    const rf = rng(seed + 2000);
    for (let i = 0; i < forks.length; i++) {
      const [from, mid, end] = forks[i]!;
      const out = unit([mid[0] - from[0] + 1e-6, 0, mid[2] - from[2]]);
            const few = o.fillCards ?? 0.6;
      if (i % 2 === 0) ends.push([add(mix(from, mid, 0.85), add(mul(out, o.clump * 0.35), [0, o.clump * 0.2, 0])), o.clump * (0.75 + 0.2 * rf()), few]);
      for (let k = 1; k < o.fill; k++) ends.push([add(mix(mid, end, k / o.fill), [(rf() - 0.5) * o.clump * 0.4, -o.clump * 0.15, (rf() - 0.5) * o.clump * 0.4]), o.clump * (0.7 + 0.2 * rf()), few]);
    }
  }
  const crown = mul(ends.reduce((s, [e]) => add(s, e), [0, 0, 0] as V3), 1 / ends.length);
    for (const [e, R, few] of ends) {
    // (A few twigs poking into it; under a flat crown's top, the flora's tiered ones, as flat as it. None on a dead tree's, with no leaves: its thinnest
    // limbs gone.)
    const up = o.tier === undefined ? 1 : Math.min(1, (o.flat ?? 0.78) / 0.78);
    if (o.cards) for (let j = 0; j < 2; j++) limb(m, path(mix(e, crown, 0.15), add(e, [(r() - 0.5) * R * 1.4, R * (0.2 + 0.5 * r()) * up, (r() - 0.5) * R * 1.4]), 0, 3, r, 0.1), o.r0 * 0.06 * k, 0.008, 4, o.bark, o.barkMat, 0, 0, r);
    const q = 0.9 + 0.2 * r();
    clump(m, r, { at: e, ax: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], size: [R * q, R * (o.flat ?? 0.78), R * (2 - q)], crown, cards: few ? Math.round(o.cards * few) : o.cards, long: o.leafLong, wide: 0.42, cols: o.cols, mat: o.leafMat ?? M.bigLeaf, down: 0.25 + (o.weep ?? 0), twigs: o.twigs, twigCol: o.twigCol });
  }
  parts(m, rng(seed + 5000), o, forks);
  woodMesh(m, segs, wood, WOOD_CELL);
  m.bark = o.bark;
  return m;
}

/** A spruce in the same way: whorls of drooping boughs, each a flattened clump of needle sprigs, laid up a cone. */
function witnessSpruce(seed: number, tall: number) {
  const m = new Mesh(), r = rng(seed);
  bough(m, r, [0, -0.3, 0], [0, tall, 0], 0.028 * tall, 0.05, BARK, M.smoothBark, 0);
  const crown: V3 = [0, tall * 0.4, 0];
  const whorls = Math.round(tall * 0.72);
  for (let k = 0; k < whorls; k++) {
    const t = k / (whorls - 1);
    const y = tall * (0.12 + 0.82 * t);
    const long = tall * 0.25 * (1 - t) ** 0.85 + 0.65;
    const n = Math.round(6 - 2 * t);
    for (let i = 0; i < n; i++) {
      const az = k * 2.4 + ((i + (r() - 0.5) * 0.6) / n) * 6.28;
      const out: V3 = [Math.cos(az), 0, Math.sin(az)];
      const side: V3 = [-out[2], 0, out[0]];
      const L = long * (0.85 + 0.3 * r());
      const at = add([0, y, 0], add(mul(out, L * 0.5), [0, -L * 0.2, 0]));
      if (L > 1.2) bough(m, r, [0, y, 0], add(at, mul(out, L * 0.2)), 0.06, 0.02, BARK, M.smoothBark, -0.1);
      const down = unit(add([0, 1, 0], mul(out, 0.35)));
      clump(m, r, { at, ax: [out, down, side], size: [L * 0.55, L * 0.2 + 0.15, L * 0.32 + 0.2], crown, cards: Math.round(15 + L * 13), long: 0.75 + L * 0.12, wide: 0.36, cols: [LEAF2, mul(LEAF2, 0.78)], mat: M.sprig, down: 0.45, along: out });
    }
  }
  clump(m, r, { at: [0, tall + 0.2, 0], ax: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], size: [0.35, 0.9, 0.35], crown, cards: 16, long: 0.8, wide: 0.3, cols: [LEAF2, mul(LEAF2, 0.8)], mat: M.sprig, down: -0.6 });
  return m;
}

export type TreeName = 'spruce' | 'oak' | 'beech' | 'birch';
export const TREE_NAMES: readonly TreeName[] = ['spruce', 'oak', 'beech', 'birch'];
/**
 * A tree: its corners in full and at its middle level, its bark's colour, its crown's middle and half-size (for the shade inside it), and the
 * sphere round all of it (its impostor's: glTrees.ts).
 */
export type Tree = { full: Float32Array; mid: Float32Array; bark: V3; crown: V3; crownSize: V3; centre: V3; radius: number; limbs: { pts: V3[]; r0: number; r1: number }[]; /** A grown tree's leaf, in numbers (foliage.ts leafNumbers); its bark's (bark.ts barkNumbers). */ leaf?: readonly number[]; barks?: readonly number[] };

/** How many shapes of each tree there are: the one chosen, and two variants (the owner's request, 2026-12-10). */
export const VARIANTS = 3;
const OAK: Broadleaf = { trunk: 3.2, limbs: 4, reach: 3.9, rise: 3.2, r0: 0.5, bark: mul(BARK, 0.95), barkMat: M.oakBark, leafMat: M.oakLeaf, cols: [LEAF, LEAF2], clump: 2.2, leafLong: 0.42, cards: 440, flat: 0.72 };
const BEECH: Broadleaf = { trunk: 4.6, limbs: 3, reach: 3.6, rise: 3.2, r0: 0.4, bark: [0.5, 0.53, 0.58], barkMat: M.beechBark, cols: [mul(LEAF, 1.12), LEAF], clump: 1.9, leafLong: 0.38, cards: 400, flat: 0.68 };
const BIRCH: Broadleaf = { trunk: 6.4, limbs: 3, reach: 2.3, rise: 3.2, r0: 0.22, bark: [0.88, 0.86, 0.8], barkMat: M.birch, leafMat: M.birchLeaf, cols: [mix(LEAF, TUFT, 0.55), LEAF], clump: 1.35, leafLong: 0.27, cards: 320, flat: 0.95, weep: 0.35 };
/** Each tree's shapes: the chosen one first, then its variants, each from a seed of its own and a build a little its own. */
const SHAPES: Record<TreeName, readonly (() => Mesh)[]> = {
  spruce: [() => witnessSpruce(32, 11), () => witnessSpruce(41, 9.6), () => witnessSpruce(57, 12.4)],
  oak: [
    () => witnessBroadleaf(24, OAK),
    () => witnessBroadleaf(124, { ...OAK, trunk: 2.8, limbs: 5, reach: 4.2, rise: 2.9 }),
    () => witnessBroadleaf(224, { ...OAK, trunk: 3.7, limbs: 3, reach: 3.5, rise: 3.6 }),
  ],
  beech: [
    () => witnessBroadleaf(25, BEECH),
    () => witnessBroadleaf(125, { ...BEECH, trunk: 4.0, limbs: 4, reach: 3.9, rise: 3.0 }),
    () => witnessBroadleaf(225, { ...BEECH, trunk: 5.2, reach: 3.2, rise: 3.6 }),
  ],
  birch: [
    () => witnessBroadleaf(26, BIRCH),
    () => witnessBroadleaf(126, { ...BIRCH, trunk: 5.6, reach: 2.6, weep: 0.25 }),
    () => witnessBroadleaf(226, { ...BIRCH, trunk: 6.9, limbs: 4, reach: 2.2, rise: 3.4, weep: 0.3 }),
  ],
};
const grown = (name: TreeName, variant: number): Mesh => SHAPES[name][variant]!();

/** The tree as chosen (`variant` 0), or one of its variants, from its seed, in full and at its middle level. */
export function makeTree(name: TreeName, variant = 0): Tree {
  return treeOf(() => grown(name, variant));
}

/**
 * A tree from its maker (run twice: in full, then at its middle level), its bounds and its crown worked out. `loose`: each leaf carries a number of its
 * own, 0 to 1, as 0.449 times it over its material's (what the season does to it: glTrees.ts FLORA_GLSL, `yearOf`); the flora's trees, not today's.
 */
export function treeOf(grow: () => Mesh, loose = false, thin = false): Tree {
  MID = false;
  THIN = thin;
  traced = [];
  LOOSE = loose ? rng(4099) : null;
  const m = grow();
  const limbs = traced;
  MID = true;
  LOOSE = loose ? rng(4099) : null;
  const mid = grow();
  MID = false;
  THIN = false;
  LOOSE = null;
  const lo: V3 = [Infinity, Infinity, Infinity], hi: V3 = [-Infinity, -Infinity, -Infinity];
  const all: [V3, V3] = [[Infinity, Infinity, Infinity], [-Infinity, -Infinity, -Infinity]];
  for (let i = 0; i < m.out.length; i += STRIDE) {
    const leaf = LEAVES.includes(Math.round(m.out[i + 9]!));
    for (let k = 0; k < 3; k++) {
      const v = m.out[i + k]!;
      all[0][k] = Math.min(all[0][k]!, v);
      all[1][k] = Math.max(all[1][k]!, v);
      if (!leaf) continue;
      lo[k] = Math.min(lo[k]!, v);
      hi[k] = Math.max(hi[k]!, v);
    }
  }
  // (Its foot at the ground: nothing under it is seen.)
  all[0][1] = Math.max(all[0][1], 0);
  const centre = mul(add(all[0], all[1]), 0.5);
  let radius = 0;
  for (let i = 0; i < m.out.length; i += STRIDE) if (m.out[i + 1]! >= 0) radius = Math.max(radius, Math.hypot(m.out[i]! - centre[0], m.out[i + 1]! - centre[1], m.out[i + 2]! - centre[2]));
  return { full: new Float32Array(m.out), mid: new Float32Array(mid.out), bark: m.bark, crown: mul(add(lo, hi), 0.5), crownSize: mul(sub(hi, lo), 0.5), centre, radius, limbs };
}

/**
 * A conifer's numbers (and a young broadleaf's: the flora's young are narrow and leafy to the ground): how tall (m); where its boughs start and stop
 * (shares of it); storeys a metre; boughs a storey, at its foot and at its top; how long they are (a share of its height, falling off to the top as
 * that power, and so much more, m); how they rise (their clump over or under the bough); their clump's shape, its cards, its sprigs' length (m, and so
 * much more a metre of bough) and width; its leaves' colours and its bark; its trunk's radius at its foot; `barkMat` and `mat`, its bark's and its
 * leaves' materials (the spruce's if not said); `down`, how its sprigs hang; `tip`, its leader's length; `minBough`, the shortest bough drawn as wood;
     * `twigs`, bare twigs a clump, and `twigCol` their colour (its bark's, darker, if not said); `level`, how far its sprigs are held along their boughs,
 * hanging (clump `level`: 0, each its own way, as Play in 3D's spruce); `arms`, its boughs drawn as a spruce's are, in place of clumps (`arm`: how far
 * their ends turn up, twigs a metre, how they hang, how much of each bough is bare; `fat` and `cards` then unused); `ragged`, how much its boughs' lengths differ (0.2 if not said: a ragged
 * edge, some boughs standing out); `egg`, its boughs longest a third of the way up, not at its foot (0 a cone; 1 an egg: a young broadleaf's crown).
 */
export type Conifer = { tall: number; from: number; top: number; per: number; n: [number, number]; long: number; pow: number; add: number; rise: number; fat: [number, number, number]; cards: [number, number]; sprig: [number, number]; wide: number; cols: [V3, V3]; bark: V3; r0: number; barkMat?: number; mat?: number; down?: number; tip?: number; minBough?: number; twigs?: number; twigCol?: V3; egg?: number; level?: number; ragged?: number; arms?: { turn: number; perMetre: number; comb: number; bare?: number } };
/**
 * A tall conifer's trunk above its foot (`from` m up), the flora's: one plain tube along the same line, a few hundred triangles where the grid gave
 * thousands; the grid keeps its foot, where the roots flare into it, and a short stub narrowing inside the tube. Where they meet the two are
 * the same within some 3 mm: the tube round to 4 mm and laid on the true surface, the foot's wood there left as the grid made it (`SEAM`,
 * read by woodMesh), so no ledge shows. Its segments, from the stem's own (`segs`, which keeps the foot's).
 */
function trunkTube(m: Mesh, segs: Seg[], from: number, bark: V3, mat: number) {
  const k = segs.findIndex((s) => s.b[1] > from);
  if (k < 0 || segs[k]!.a[1] > from) return;
  const s = segs[k]!, t = (from - s.a[1]) / (s.b[1] - s.a[1]);
  const cut = mix(s.a, s.b, t), rCut = s.ra + (s.rb - s.ra) * t;
  const sides = MID ? Math.min(20, Math.max(8, Math.round(Math.PI / Math.acos(1 - Math.min(0.5, 0.02 / rCut))))) : Math.min(40, Math.max(10, Math.round(Math.PI / Math.acos(1 - Math.min(0.5, 0.004 / rCut)))));
  // (Its corners half its faces' sag outside the true surface: on average, on it.)
  const out = 0.5 * (1 - Math.cos(Math.PI / sides)) / Math.cos(Math.PI / sides);
  const up = segs.slice(k), pts = [cut, ...up.map((q) => q.b)], radii = [rCut, ...up.map((q) => q.rb)].map((x) => x * (1 + out));
  limb(m, pts, radii[0]!, radii[radii.length - 1]!, sides, bark, mat, 0, 0, rng(1), radii);
  SEAM = { y: cut[1], r: rCut };
  segs.splice(k, segs.length - k, { ...s, b: cut, rb: rCut }, { a: cut, b: add(cut, mul(unit(sub(s.b, s.a)), rCut * 0.8)), ra: rCut, rb: rCut * 0.55, chain: s.chain });
}

/** A conifer, or a young broadleaf: one straight stem, storeys of boughs up it, each bough a flattened clump of its sprigs or leaves. */
export function conifer(seed: number, o: Conifer): Mesh {
  const m = new Mesh(), r = rng(seed);
  const barkMat = o.barkMat ?? M.smoothBark;
  m.bark = o.bark;
  if (o.r0 >= 0.25) {
    // A grown one's trunk: one smooth wood, its foot flaring into roots, as a broadleaf's.
    [WOOD_CELL, WOOD_MIN] = MID ? [0.15, 0.17] : [0.075, 0.085];
    const segs: Seg[] = [];
    woody(segs, m, r, [0, -0.3, 0], [0, o.tall, 0], o.r0, 0.05, o.bark, barkMat, 0);
    if (THIN) trunkTube(m, segs, o.r0 * 2.5 + 2, o.bark, barkMat);
    const r2 = rng(seed + 1000);
    for (let i = 0; i < 5; i++) {
      const a = (i / 5) * 6.28 + r2() * 0.8;
      const out: V3 = [Math.cos(a), 0, Math.sin(a)];
      const root = path([out[0] * o.r0 * 0.3, o.r0 * 1.4, out[2] * o.r0 * 0.3], [out[0] * o.r0 * (1.7 + 0.5 * r2()), -0.12, out[2] * o.r0 * (1.7 + 0.5 * r2())], -o.r0 * 0.2, 5, r2);
      for (let k = 0; k < root.length - 1; k++) segs.push({ chain: 1000 + i, a: root[k]!, b: root[k + 1]!, ra: o.r0 * (0.46 - (0.3 * k) / 5), rb: o.r0 * (0.46 - (0.3 * (k + 1)) / 5) });
    }
    woodMesh(m, segs, barkMat, WOOD_CELL);
    SEAM = null;
  } else bough(m, r, [0, -0.3, 0], [0, o.tall, 0], o.r0, 0.05, o.bark, barkMat, 0);
  const crown: V3 = [0, o.tall * 0.45, 0];
  const storeys = Math.round(o.tall * o.per);
  const twigCol = o.twigCol ?? mul(o.bark, 0.8);
  for (let k = 0; k < storeys; k++) {
    const t = k / (storeys - 1);
    const y = o.tall * (o.from + (o.top - o.from) * t);
    const egg = 1 - (o.egg ?? 0) * 0.5 * (1 - Math.min(1, t / 0.35)) ** 2;
    const long = o.tall * o.long * (1 - t) ** o.pow * egg + o.add;
    const n = Math.round(o.n[0] + (o.n[1] - o.n[0]) * t);
    for (let i = 0; i < n; i++) {
      const az = k * 2.4 + ((i + (r() - 0.5) * 0.6) / n) * 6.28;
      const out: V3 = [Math.cos(az), 0, Math.sin(az)];
      const side: V3 = [-out[2], 0, out[0]];
      const L = long * (1 - (o.ragged ?? 0.2) + 2 * (o.ragged ?? 0.2) * r());
            if (o.arms) {
        arm(m, r, o, [0, y, 0], out, L, t, crown, barkMat);
        continue;
      }
      const at = add([0, y, 0], add(mul(out, L * 0.5), [0, L * o.rise, 0]));
      if (L > (o.minBough ?? 1.2)) bough(m, r, [0, y, 0], add(at, mul(out, L * 0.2)), Math.max(0.05, o.r0 * 0.16), 0.02, o.bark, barkMat, -0.1);
      const down = unit(add([0, 1, 0], mul(out, 0.35)));
      clump(m, r, { at, ax: [out, down, side], size: [L * o.fat[0], L * o.fat[1] + 0.15, L * o.fat[2] + 0.2], crown, cards: Math.round(o.cards[0] + L * o.cards[1]), long: o.sprig[0] + L * o.sprig[1], wide: o.wide, cols: o.cols, mat: o.mat ?? M.sprig, down: o.down ?? 0.45, along: out, twigs: o.twigs, twigCol, level: o.level });
    }
  }
  clump(m, r, { at: [0, o.tall + 0.2, 0], ax: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], size: [0.35, 0.9, 0.35], crown, cards: 16, long: o.tip ?? 0.8, wide: 0.3, cols: o.cols, mat: o.mat ?? M.sprig, down: -0.6 });
  return m;
}

/**
 * A spruce's bough as photographs of many show it (docs/flora/06, `spruce`, "Built"): its stalk a curve out from the stem, level half way, rising
 * near the top, a little down and sagging low down, its last part turning up (`turn`); under it a fringe of side twigs hanging straight down like
 * the teeth of a comb, longest along its middle (`comb`: 1 the comb form; 0 the plate form, its twigs spread flat to either side and a little up);
 * a few shoots on top, and its end's out and up, paler; its inner part bare (`bare`, a share of it). `perMetre`: twigs a metre of bough to either
 * side. Fewer and bigger at the middle level. `t`: how high up the crown it stands, 0 to 1.
 */
function arm(m: Mesh, r: () => number, o: Conifer, foot: V3, out: V3, L: number, t: number, crown: V3, barkMat: number) {
  const { turn, perMetre, comb, bare = 0 } = o.arms!;
  const rise = -0.12 + 0.17 * t + 0.65 * Math.min(1, Math.max(0, (t - 0.5) / 0.5)) ** 2 + (r() - 0.5) * 0.1;
  const sag = 0.25 * (1 - t);
  const dir = (a: number): V3 => add(mul(out, Math.cos(a)), [0, Math.sin(a), 0]);
  const p1 = add(foot, mul(dir(rise - sag * 0.5), L * 0.55));
  const p2 = add(p1, mul(dir(rise - sag + turn * (1 - 0.7 * t)), L * 0.5));
  const at = (s: number): V3 => add(add(mul(foot, (1 - s) ** 2), mul(p1, 2 * s * (1 - s))), mul(p2, s * s));
  const along = (s: number): V3 => unit(add(mul(sub(p1, foot), 1 - s), mul(sub(p2, p1), s)));
  // Its stalk, thin (at the middle level, the longer boughs' only).
  if (!MID || L > 2.5) limb(m, [0, 0.25, 0.5, 0.75, 1].map(at), Math.max(0.025, o.r0 * 0.14 * Math.min(1, L / 3)), 0.01, MID ? 3 : 4, o.bark, barkMat, 0, 0, r);
  const mat = o.mat ?? M.sprig;
  const look = (q: V3) => unit(add(add(mul(unit([q[0] + 1e-4, 0, q[2]]), 0.75), mul(unit(sub(q, crown)), 0.3)), [0, 0.2, 0]));
  const lay = (a: V3, way: V3, face: V3, long: number, light: number) => {
    const col = mul(mix(o.cols[1], o.cols[0], r()), light);
    card(m, [a, add(a, mul(way, long))], () => o.wide * long, () => face, col, LOOSE ? mat + 0.449 * LOOSE() : mat, look);
  };
  const frame = (s: number) => {
    const tan = along(s);
    const up = unit(sub([0, 1, 0], mul(tan, tan[1])));
    return { p: at(s), tan, up, side: unit(cross(tan, up)) };
  };
  const big = MID ? 1.5 : 1;
  // The fringe: to either side, hanging (the comb) or spread flat (the plate), longest along the bough's middle, darker under it.
  const n = Math.max(1, Math.round(L * perMetre * (MID ? 0.4 : 1) * (0.88 - bare)));
  for (let k = 0; k < n; k++) {
    const s = bare + ((0.88 - bare) * (k + 0.5 + (r() - 0.5) * 0.6)) / n;
    const { p, tan, up, side } = frame(s);
    for (const way0 of [-1, 1]) {
      const hang = unit(add(add([0, -1, 0], mul(tan, 0.28 + 0.15 * r())), mul(side, way0 * (0.12 + 0.2 * r()))));
      const flat = unit(add(add(mul(tan, 0.55), mul(side, way0 * (0.75 + 0.2 * r()))), [0, 0.12, 0]));
      const way = unit(mix(flat, hang, comb));
      // (Each twisted a little about its own way: seen along the bough, some still show their face.)
      const face = rot(unit(mix(up, side, comb)), way, (r() - 0.5) * 1.3);
      const long = o.sprig[0] * (0.4 + 0.75 * Math.sin(Math.PI * Math.min(1, (s - bare) / (0.95 - bare)))) * (0.8 + 0.4 * r()) * big;
      lay(add(p, mul(side, way0 * 0.03)), way, face, long, 0.62 + 0.25 * (1 - comb) + 0.1 * s);
    }
  }
  // A few shoots on top, out and up: the bough's lit upper edge.
  for (let k = 0; k < Math.round(n * 0.35); k++) {
    const s = bare + (0.9 - bare) * r();
    const { p, tan, up, side } = frame(s);
    lay(p, unit(add(add(mul(tan, 0.75), mul(up, 0.6)), mul(side, (r() - 0.5) * 0.8))), side, o.sprig[0] * (0.35 + 0.2 * r()) * big, 0.95 + 0.1 * s);
  }
  // Its end: the leading shoot and the last side shoots, out and up, paler.
  const { tan, up, side } = frame(1);
  for (let j = 0; j < (MID ? 2 : 4); j++) {
    const spread = MID ? (j - 0.5) * 0.7 : (j - 1.5) * 0.35;
    lay(at(0.9 + 0.025 * j), unit(add(add(mul(tan, 0.85), mul(up, 0.45)), mul(side, spread))), unit(mix(up, side, 0.5)), o.sprig[0] * (0.7 - 0.12 * Math.abs(spread)) * big, 1.08);
  }
}

/**
 * A giant's plank roots (broadleaf `planks`): walls of wood some 12 cm thick, from `high` up the trunk out to `out` over the ground, their edge curving
 * in, each its own height and reach, winding a little; both faces drawn, its bark painted up it.
 */
function planks(m: Mesh, r: () => number, o: Broadleaf) {
  const { n, high, out } = o.planks!;
  for (let i = 0; i < n; i++) {
    const a = (i / n) * 6.28 + (r() - 0.5) * 0.5;
    const way: V3 = [Math.cos(a), 0, Math.sin(a)], side: V3 = [-way[2], 0, way[0]];
    const [H, D, wind] = [high * (0.6 + 0.4 * r()), out * (0.55 + 0.45 * r()), (r() - 0.5) * 0.6];
    const rows = MID ? 3 : 6;
    const at = (k: number, outer: boolean): V3 => {
      const y = (H * k) / rows;
      const x = outer ? o.r0 * 0.8 + (D - o.r0 * 0.8) * (1 - k / rows) ** 2.2 : o.r0 * 0.8;
      return add(add(mul(way, x), mul(side, wind * x * 0.15)), [0, y - 0.1, 0]);
    };
    for (const s of [-1, 1]) {
      const off = mul(side, s * 0.06);
      for (let k = 0; k < rows; k++) {
        const [a0, b0, a1, b1] = [add(at(k, false), off), add(at(k, true), off), add(at(k + 1, false), off), add(at(k + 1, true), off)];
        const nrm = mul(side, s);
        m.quad(a0, b0, b1, a1, [0, (H * k) / rows], [1, (H * k) / rows], [1, (H * (k + 1)) / rows], [0, (H * (k + 1)) / rows], [0, 1, 0], o.barkMat, [nrm, nrm, nrm, nrm]);
      }
    }
  }
}

/**
 * Leaves or fronds round a point (the flora's palms and tree ferns): `n` of them, along an arc from `up` (radians over the level: the youngest) to
 * `low` (the oldest), each bending down by `bend` along its length; `stalk`, a share of each a bare stalk (the fan palm's), `thick` its width; the
 * card faced up, a little twisted (`stiff`: faced its own way, an agave's swords, upright or level). At the middle level, half as many bends.
 */
export type Rosette = { n: number; up: number; low: number; bend: number; long: number; wide: number; segs: number; mat: number; cols: [V3, V3]; stalk?: number; thick?: number; stiff?: boolean; hang?: number };
function rosette(m: Mesh, r: () => number, at: V3, o: Rosette, bark: V3) {
  const segs = MID ? Math.max(2, Math.ceil(o.segs / 2)) : o.segs;
  for (let i = 0; i < o.n; i++) {
    const t = i / Math.max(1, o.n - 1), az = i * 2.4 + r() * 0.3, L = o.long * (0.85 + 0.3 * r());
    let e = o.up + (o.low - o.up) * t + (r() - 0.5) * 0.12;
    const e0 = e;
    const out: V3 = [Math.cos(az), 0, Math.sin(az)];
    const pts: V3[] = [];
    let p = at;
    for (let k = 0; k <= segs; k++) {
      pts.push(p);
      e -= o.bend / segs;
      p = add(p, mul(add(mul(out, Math.cos(e)), [0, Math.sin(e), 0]), L / segs));
    }
    const col = mix(o.cols[1], o.cols[0], r());
    const tilt = (r() - 0.5) * 0.5;
    const face = o.stiff ? unit(add(mul(out, -Math.sin(e0)), [0, Math.cos(e0), 0])) : unit(add([0, 1, 0], mul([-out[2], 0, out[0]], tilt)));
    const look = () => unit(add(mul(out, 0.5), [0, 1.2, 0]));
    const mat = LOOSE ? o.mat + 0.449 * LOOSE() : o.mat;
    if (o.stalk) {
      const s = Math.max(1, Math.round(segs * o.stalk));
      limb(m, pts.slice(0, s + 1), o.thick ?? 0.03, (o.thick ?? 0.03) * 0.6, 3, bark, M.smoothBark);
      // (`hang`: the blade drooping from the stalk's end, its point down, so far: an elephant ear's.)
      const blade = o.hang ? [pts[s]!, add(pts[s]!, mul(unit(add(mul(out, 1 - o.hang), [0, -o.hang, 0])), Math.hypot(...sub(pts[segs]!, pts[s]!))))] : pts.slice(s);
      card(m, blade, () => o.wide, () => unit(add(out, [0, 0.9, 0])), col, mat, look);
    } else card(m, pts, (u) => o.wide * Math.min(1, 0.35 + 2.5 * u), () => face, col, mat, look);
  }
}

/**
 * A palm, or a tree fern (the flora's): one trunk, `tall`, from `r0` at its foot to `r1` at its top, leaning so far over at its top (`lean`, m, swelling
 * at its foot by `swell`), ringed; its crown a rosette, a skirt of dead fronds under it on some.
 */
export type Palm = { tall: number; r0: number; r1: number; bark: V3; barkMat?: number; lean?: number; crown: Rosette; skirt?: Partial<Rosette> & { cols: [V3, V3] }; mast?: { high: number; arms: number }; robe?: { rings: number; n: number; long: number; cols: [V3, V3] } };
export function palm(seed: number, o: Palm): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  const pts = path([0, -0.2, 0], [0, o.tall, 0], 0, 10, r, 0.04);
  if (o.lean) pts.forEach((p, i) => (p[0] += o.lean! * (i / 10) ** 1.6));
  limb(m, pts, o.r0, o.r1, MID ? 6 : 8, o.bark, o.barkMat ?? M.rings);
  const top = pts[10]!;
  if (o.skirt) rosette(m, r, [top[0], top[1] - 0.15, top[2]], { ...o.crown, ...o.skirt }, o.bark);
  // (A robe of its own dead leaves, folded down, wrapping it from crown to foot: the giant rosette's.)
  for (let i = 0; i < (o.robe ? (MID ? Math.ceil(o.robe.rings / 2) : o.robe.rings) : 0); i++) {
    const rings = MID ? Math.ceil(o.robe!.rings / 2) : o.robe!.rings, f = 1 - (i + 0.5) / rings;
    const at = pts[Math.round(f * 10)]!, R = o.r0 + (o.r1 - o.r0) * f;
    for (let k = 0; k < (MID ? Math.ceil(o.robe!.n / 2) : o.robe!.n); k++) {
      const a = k * 2.4 + i, out: V3 = [Math.cos(a), 0, Math.sin(a)];
      const from = add(at, add(mul(out, R * 1.1), [0, o.robe!.long * 0.2, 0]));
      const to = add(from, add(mul(out, R * 0.6), [0, -o.robe!.long, 0]));
      const mat = LOOSE ? MAT.strap + 0.449 * LOOSE() : MAT.strap;
      card(m, [from, to], () => o.robe!.long * 0.22, () => out, mix(o.robe!.cols[1], o.robe!.cols[0], r()), mat, () => out);
    }
  }
  rosette(m, r, top, o.crown, o.bark);
  // (An agave's mast, once in its life: a pole from its heart, short arms near its top, a cluster of buds at each end.)
  if (o.mast) {
    const head: V3 = add(top, [0, o.mast.high, 0]);
    limb(m, [top, add(top, [0.05, o.mast.high * 0.5, 0]), head], 0.07, 0.025, MID ? 4 : 5, o.bark, M.smoothBark);
    for (let i = 0; i < o.mast.arms; i++) {
      const a = i * 2.4, out: V3 = [Math.cos(a), 0, Math.sin(a)];
      const at = mix(top, head, 0.6 + (0.38 * i) / o.mast.arms);
      const end = add(at, add(mul(out, 0.38 * (1 - (0.5 * i) / o.mast.arms)), [0, 0.12, 0]));
      limb(m, [at, end], 0.018, 0.01, 3, o.bark, M.smoothBark);
      buds(m, r, end, [0, 1, 0], MID ? 2 : 4, 0.16);
    }
  }
  return m;
}

/**
 * A bamboo clump (the flora's): `culms` poles from a foot `foot` wide, each its own height, upright, arching out over their top third by `arch`, ringed;
 * from half way up, sprays of narrow leaves on short twigs, `sprays` a pole.
 */
export type Bamboo = { culms: number; foot: number; tall: number; arch: number; r: number; bark: V3; cols: [V3, V3]; sprays: number; leafLong: number; cards: number };
export function bamboo(seed: number, o: Bamboo): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  for (let i = 0; i < o.culms; i++) {
    const a = i * 2.4 + r() * 0.3, q = o.foot * Math.sqrt((i + 0.5) / o.culms), tall = o.tall * (0.7 + 0.35 * r());
    const out: V3 = [Math.cos(a), 0, Math.sin(a)];
    const pts: V3[] = [];
    for (let k = 0; k <= 8; k++) {
      const s = k / 8;
      pts.push([out[0] * (q + o.arch * s ** 2.6), tall * (s - 0.12 * s ** 4), out[2] * (q + o.arch * s ** 2.6)]);
    }
    limb(m, pts, o.r, o.r * 0.3, MID ? 3 : 5, o.bark, M.rings);
    for (let k = 0; k < (MID ? Math.ceil(o.sprays / 2) : o.sprays); k++) {
      const s = 0.45 + (0.55 * (k + 0.5)) / (MID ? Math.ceil(o.sprays / 2) : o.sprays);
      const f = s * 8, j = Math.min(7, Math.floor(f));
      const p = mix(pts[j]!, pts[j + 1]!, f - j);
      clump(m, r, { at: p, ax: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], size: [0.7, 0.45, 0.7], crown: [0, tall * 0.65, 0], cards: o.cards, long: o.leafLong, wide: 0.42, cols: o.cols, mat: M.lance, down: 0.6 });
    }
  }
  return m;
}

/** Buds (the flora's): `n` small cards round a point, leaning out from `up`, `long` each: flowers or fruit when the year says, else nothing. */
function buds(m: Mesh, r: () => number, at: V3, up: V3, n: number, long: number, mat: number = MAT.bud, wide = 0.45) {
  for (let i = 0; i < n; i++) {
    const a = i * 2.4 + r() * 0.5;
    const side = unit(cross(up, Math.abs(up[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
    const way = unit(add(up, mul(add(mul(side, Math.cos(a)), mul(cross(up, side), Math.sin(a))), 0.7)));
    const face = unit(cross(way, side));
    card(m, [at, add(at, mul(way, long))], () => long * wide, () => face, [1, 1, 1], LOOSE ? mat + 0.449 * LOOSE() : mat, () => way);
  }
}

/**
 * A shrub of forking twigs (the flora's thorn bush, grey shrub, wand shrub, saxaul): `stems` from one foot, or from the top of a short twisted trunk
 * (`trunk`, m, `trunkR` thick), leaning out `open` (radians from upright), each `long`, kinked once (unless `straight`), forking `depth` times in twos
 * and threes, `spread` apart, shorter and thinner each time; at the last forks `twigs` cards of fine twigs `twigLong`, a clump of `leaves` small
 * leaf cards, `tips` buds; `along`, clumps of leaves spaced along the last stems (the wand shrub's rods); `ball`: its stems every way from a middle
 * as high as they are long, no foot (the tumbleweed).
 */
export type Twiggy = { stems: number; open: number; long: number; thick: number; depth: number; spread: number; bark: V3; barkMat?: number; twigs: number; twigLong: number; twigCol: V3; leaves?: number; leafLong?: number; leafMat?: number; cols: [V3, V3]; trunk?: number; trunkR?: number; tips?: number; along?: number; straight?: boolean; droop?: number; ball?: boolean };
export function twiggy(seed: number, o: Twiggy): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  const barkMat = o.barkMat ?? M.smoothBark;
  let foot: V3 = [0, -0.05, 0];
  if (o.trunk) {
    const pts = path([0, -0.2, 0], [0, o.trunk, 0], 0, 5, r, 0.14);
    limb(m, pts, o.trunkR ?? 0.1, (o.trunkR ?? 0.1) * 0.7, MID ? 4 : 6, o.bark, barkMat);
    foot = pts[5]!;
  }
  const centre: V3 = [0, foot[1] + o.long * 0.7, 0];
  const leafy = (at: V3, size: number, n: number) =>
    clump(m, r, { at, ax: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], size: [size, size * 0.75, size], crown: centre, cards: n, long: o.leafLong ?? 0.1, wide: 0.5, cols: o.cols, mat: o.leafMat ?? M.birchLeaf, down: o.droop ?? 0.15 });
  const grow = (p: V3, way: V3, L: number, rad: number, d: number) => {
    const side = unit(cross(way, unit([r() - 0.5, r() - 0.5, r() - 0.5])));
    const e = add(p, mul(way, L));
    const kink = add(add(p, mul(way, L * 0.5)), mul(side, o.straight ? 0 : L * 0.14));
    limb(m, [p, kink, e], rad, rad * 0.62, d === o.depth && !MID ? 4 : 3, o.bark, barkMat);
    const along = MID ? Math.ceil((o.along ?? 0) / 2) : o.along ?? 0;
    for (let i = 1; i <= along; i++) leafy(mix(p, e, i / (along + 1)), 0.1, 4);
    if (d > 0) {
      const n = 2 + (r() < 0.4 ? 1 : 0);
      for (let i = 0; i < n; i++) grow(e, unit(add(way, [(r() - 0.5) * o.spread, (r() - 0.25) * o.spread * 0.6, (r() - 0.5) * o.spread])), L * (0.62 + 0.25 * r()), rad * 0.62, d - 1);
      return;
    }
    for (let i = 0; i < (MID ? Math.ceil(o.twigs / 2) : o.twigs); i++) {
      const w = unit(add(way, [(r() - 0.5) * 1.3, (r() - 0.4) * 0.9, (r() - 0.5) * 1.3]));
      const up = unit(cross(w, unit([r() - 0.5, r() - 0.5, r() - 0.5])));
      card(m, [e, add(e, mul(w, o.twigLong))], () => o.twigLong * (MID ? 0.42 : 0.34), () => up, o.twigCol, M.twig, () => unit(add(w, [0, 0.5, 0])));
    }
    if (o.leaves) leafy(add(e, mul(way, o.twigLong * 0.35)), o.twigLong * 0.7, o.leaves);
    if (o.tips) buds(m, r, e, way, MID ? Math.ceil(o.tips / 2) : o.tips, 0.08);
  };
  if (o.ball) foot = [0, o.long * 1.6 + o.twigLong * 0.7, 0];
  for (let i = 0; i < o.stems; i++) {
    const a = i * 2.4 + r() * 0.5, out: V3 = [Math.cos(a), 0, Math.sin(a)];
    const lean = o.ball ? Math.acos(1 - (2 * (i + 0.5)) / o.stems) : o.open * (0.7 + 0.6 * r());
    grow(foot, unit(add(mul(out, Math.sin(lean)), [0, Math.cos(lean), 0])), o.long * (0.8 + 0.4 * r()), o.thick, o.depth);
  }
  return m;
}

/**
 * A ribbed stem along points (the flora's cacti): `ribs` crests round it, the furrows between them `depth` of the radius deep, its radius `rad(t)`
 * (t 0..1 along), closed at its end by a dome `dome` radii high; u the rib (a crest at each whole number), v metres along. Each flank lit flat, the
 * ribs' light saying cactus.
 */
function ribbed(m: Mesh, pts: V3[], rad: (t: number) => number, ribs: number, depth: number, dome: number) {
  const sides = ribs * 2;
  const lens = [0];
  for (let i = 1; i < pts.length; i++) lens.push(lens[i - 1]! + Math.hypot(...sub(pts[i]!, pts[i - 1]!)));
  const total = lens[lens.length - 1]!;
  let T = unit(sub(pts[1]!, pts[0]!));
  let N = unit(cross(T, Math.abs(T[1]) < 0.9 ? [0, 1, 0] : [1, 0, 0]));
  const rings: { c: V3; at: V3[]; v: number }[] = [];
  const ring = (c: V3, T: V3, N: V3, R: number, v: number) => {
    const B = cross(T, N);
    const at: V3[] = [];
    for (let k = 0; k <= sides; k++) {
      const a = (k / sides) * 2 * Math.PI, rr = R * (k % 2 === 0 ? 1 : 1 - depth);
      at.push(add(c, add(mul(N, Math.cos(a) * rr), mul(B, Math.sin(a) * rr))));
    }
    rings.push({ c, at, v });
  };
  for (let i = 0; i < pts.length; i++) {
    const nextT = i < pts.length - 1 ? unit(sub(pts[i + 1]!, pts[i]!)) : T;
    const along = i === 0 ? nextT : unit(add(T, nextT));
    // (Carried along without a twist.)
    N = unit(sub(N, mul(along, dot(N, along))));
    ring(pts[i]!, along, N, rad(lens[i]! / total), lens[i]!);
    T = nextT;
  }
  const end = pts[pts.length - 1]!, R1 = rad(1);
  const steps = MID ? 2 : 3;
  for (let j = 1; j <= steps; j++) {
    const a = (j / steps) * (Math.PI / 2);
    ring(add(end, mul(T, Math.sin(a) * R1 * dome)), T, N, Math.max(0.03, Math.cos(a)) * R1, total + Math.sin(a) * R1 * dome);
  }
  for (let i = 0; i + 1 < rings.length; i++) {
    const [p, q] = [rings[i]!, rings[i + 1]!];
    for (let k = 0; k < sides; k++) {
      const [a, b, c, d] = [p.at[k]!, p.at[k + 1]!, q.at[k + 1]!, q.at[k]!];
      let n = unit(cross(sub(b, a), sub(d, a)));
      const out = unit(sub(mix(a, c, 0.5), mix(p.c, q.c, 0.5)));
      if (dot(n, out) < 0) n = mul(n, -1);
      // (Each flank its own light, a little rounded towards the stem's.)
      const nn = unit(add(mul(n, 0.75), mul(out, 0.25)));
      m.quad(a, b, c, d, [k / 2, p.v], [(k + 1) / 2, p.v], [(k + 1) / 2, q.v], [k / 2, q.v], wayOf(sub(q.c, p.c)), MAT.cactus, [nn, nn, nn, nn]);
    }
  }
}

/**
 * A cactus (the flora's column and barrel): a ribbed column `tall` and `r` thick, leaning so far at its top (`lean`), its top a dome; `arms` leaving
 * it between `armAt` of its height, out a hand's breadth, curving up, `armUp` high; `tips` buds on every top.
 */
export type Cactus = { tall: number; r: number; ribs: number; depth: number; skin: V3; arms?: number; armAt?: [number, number]; armR?: number; armUp?: number; lean?: number; dome?: number; tips?: number };
export function cactus(seed: number, o: Cactus): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.skin;
  const ribs = MID ? Math.max(6, Math.round(o.ribs * 0.6)) : o.ribs;
  const segs = MID ? 3 : 6, dome = o.dome ?? 0.8;
  const pts: V3[] = [];
  const high = o.tall - o.r * dome;
  for (let i = 0; i <= segs; i++) pts.push([(o.lean ?? 0) * (i / segs) ** 2, -0.1 + (high + 0.1) * (i / segs), 0]);
  ribbed(m, pts, (t) => o.r * (1 + 0.08 * Math.max(0, 1 - t * 6)), ribs, o.depth, dome);
  const tops: V3[] = [add(pts[segs]!, [0, o.r * dome, 0])];
  for (let i = 0; i < (o.arms ?? 0); i++) {
    const a = i * 2.4 + r() * 0.6, out: V3 = [Math.cos(a), 0, Math.sin(a)];
    const [lo, hi] = o.armAt ?? [0.4, 0.6];
    const y = o.tall * (lo + (hi - lo) * r());
    const R = (o.armR ?? o.r * 0.7) * (0.85 + 0.3 * r());
    const up = (o.armUp ?? 1) * (0.6 + 0.5 * r());
    const s: V3 = [out[0] * o.r * 0.4, y, out[2] * o.r * 0.4];
    const h = add(s, mul(out, o.r * 0.6 + R * 0.8));
    const bend = R * 1.6;
    const arc = (th: number): V3 => add(add(h, mul(out, bend * Math.sin(th))), [0, bend * (1 - Math.cos(th)), 0]);
    const armPts = [s, h, arc(Math.PI / 6), arc(Math.PI / 3), arc(Math.PI / 2)];
    const top = arc(Math.PI / 2);
    for (let k = 1; k <= (MID ? 1 : 2); k++) armPts.push(add(top, [0, (up * k) / (MID ? 1 : 2), 0]));
    ribbed(m, armPts, () => R, ribs, o.depth, dome);
    tops.push(add(armPts[armPts.length - 1]!, [0, R * dome, 0]));
  }
  if (o.tips) for (const at of tops) buds(m, r, at, [0, 1, 0], MID ? Math.ceil(o.tips / 2) : o.tips, Math.min(0.12, o.r * 0.35));
  return m;
}

/**
 * A prickly pear (the flora's): `pads` oval pads `long` by `wide`, the first from the ground, each next from an earlier one's upper rim, turned any
 * way (`spread`); each a lens of twelve triangles, both faces swelling from its rim; `tips` buds on the outermost rims.
 */
export type Pads = { pads: number; long: number; wide: number; skin: V3; spread: number; tips?: number };
export function pads(seed: number, o: Pads): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.skin;
  type Pad = { foot: V3; up: V3; side: V3; L: number; W: number; kids: number };
  const all: Pad[] = [];
  const target = MID ? Math.ceil(o.pads * 0.5) : o.pads;
  const make = (foot: V3, up: V3) => {
    const side = unit(cross(up, unit([r() - 0.5, r() - 0.5, r() - 0.5])));
    all.push({ foot, up, side, L: o.long * (0.8 + 0.4 * r()), W: o.wide * (0.8 + 0.4 * r()), kids: 0 });
  };
  for (let i = 0; i < 3; i++) {
    const a = i * 2.1 + r();
    make([Math.cos(a) * 0.06, -0.04, Math.sin(a) * 0.06], unit([Math.cos(a) * 0.5, 1, Math.sin(a) * 0.5]));
  }
  for (let i = 0; all.length < target && i < all.length; i++) {
    const q = all[i]!;
    const kids = 1 + (r() < 0.45 ? 1 : 0);
    for (let k = 0; k < kids && all.length < target; k++) {
      const a = (r() - 0.5) * 2.4;
      const rim = add(q.foot, add(mul(q.up, q.L * (0.5 + 0.5 * Math.cos(a))), mul(q.side, q.W * 0.5 * Math.sin(a))));
      const way = add(add(mul(q.up, Math.cos(a)), mul(q.side, Math.sin(a))), [(r() - 0.5) * o.spread, 0.3, (r() - 0.5) * o.spread]);
      make(rim, unit(way));
      q.kids++;
    }
  }
  // (Lit as one heap: each pad's light leaning to the way out from the plant's middle.)
  const middle: V3 = mul(all.reduce((s, p) => add(s, p.foot), [0, 0, 0] as V3), 1 / all.length);
  for (const p of all) {
    const face = unit(cross(p.up, p.side));
    const c = add(p.foot, mul(p.up, p.L * 0.5));
    const away = unit(add(sub(c, middle), [0, 0.15, 0]));
    const rim: V3[] = [];
    const uvs: UV[] = [];
    for (let i = 0; i < 6; i++) {
      const a = (i / 6) * 2 * Math.PI;
      rim.push(add(c, add(mul(p.up, -Math.cos(a) * p.L * 0.5), mul(p.side, Math.sin(a) * p.W * 0.5))));
      uvs.push([0.5 - 0.5 * Math.cos(a) * p.L, Math.sin(a) * p.W * 0.5]);
    }
    for (const s of [1, -1]) {
      const mid = add(c, mul(face, s * p.W * 0.09));
      const nm = unit(add(mul(face, s), mul(away, 0.8)));
      for (let i = 0; i < 6; i++) {
        const [a, b] = [rim[i]!, rim[(i + 1) % 6]!];
        const [na, nb] = [unit(add(nm, mul(unit(sub(a, c)), 0.8))), unit(add(nm, mul(unit(sub(b, c)), 0.8)))];
        if (s > 0) m.tri([mid, a, b], [[0.5 * p.L, 0], uvs[i]!, uvs[(i + 1) % 6]!], wayOf(p.up), MAT.pad, [nm, na, nb]);
        else m.tri([mid, b, a], [[0.5 * p.L, 0], uvs[(i + 1) % 6]!, uvs[i]!], wayOf(p.up), MAT.pad, [nm, nb, na]);
      }
    }
    if (o.tips && !p.kids) buds(m, r, add(p.foot, mul(p.up, p.L)), p.up, MID ? 1 : o.tips, 0.07);
  }
  return m;
}

/**
 * A tuft of grass (the flora's tussock), or a patch of it (`patch`, its radius, m: the savanna's tall grass): `blades` cards of three blades from
 * a foot `foot` wide, the middle's upright, the rim's leaning out `spread` and arching over `arch`; `dead` of them a skirt hanging round it in
 * `deadCol`; `stems` seed stems `stemHigh` high, a head of buds on each (`head`, their material, `headLong` long). `mat`: its cards' (grass
 * blades unless it says: a dwarf shrub's twigs of small leaves). `clumps`: a patch's blades in that many bunches `foot` wide, bare ground between.
 * `stemThick`, its stems' radius (0.004 unless it says); `nod`, how its heads hang (-0.3, drooping, unless it says; above 1, nearly upright).
 */
export type Tuft = { blades: number; high: number; foot: number; spread: number; arch: number; wide: number; cols: [V3, V3]; dead?: number; deadCol?: V3; stems?: number; stemHigh?: number; patch?: number; mat?: number; head?: number; headLong?: number; headWide?: number; clumps?: number; stemThick?: number; nod?: number };
export function tuft(seed: number, o: Tuft): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.deadCol ?? o.cols[1];
  const bunches = Array.from({ length: o.clumps ?? 0 }, (): V3 => {
    const a = r() * 2 * Math.PI, d = Math.sqrt(r()) * (o.patch ?? 0);
    return [Math.cos(a) * d, 0, Math.sin(a) * d];
  });
  const at = (): [V3, number, V3] => {
    if (bunches.length) {
      const c = bunches[Math.floor(r() * bunches.length)]!, a = r() * 2 * Math.PI, d = Math.sqrt(r());
      return [[c[0] + Math.cos(a) * d * o.foot, -0.02, c[2] + Math.sin(a) * d * o.foot], d, [Math.cos(a), 0, Math.sin(a)]];
    }
    const a = r() * 2 * Math.PI, d = Math.sqrt(r()), R = o.patch ?? o.foot;
    const out: V3 = o.patch ? [Math.cos(r() * 6.28), 0, 0] : [Math.cos(a), 0, Math.sin(a)];
    if (o.patch) out[2] = Math.sqrt(1 - out[0] * out[0]) * (r() < 0.5 ? -1 : 1);
    return [[Math.cos(a) * d * R, -0.02, Math.sin(a) * d * R], o.patch ? 0.3 + 0.5 * r() : d, out];
  };
  const n = MID ? Math.ceil(o.blades * 0.45) : o.blades;
  for (let i = 0; i < n; i++) {
    const [foot, rim, out] = at();
    const dead = r() < (o.dead ?? 0);
    const lean = dead ? 1.2 + 0.3 * r() : o.spread * (0.15 + 0.85 * rim) * (0.8 + 0.4 * r());
    const L = (o.high * (dead ? 0.55 : 0.8 + 0.35 * r())) / Math.max(0.5, Math.cos(lean * 0.6));
    const pts: V3[] = [foot];
    let e = Math.PI / 2 - lean * 0.55;
    for (let k = 0; k < 3; k++) {
      pts.push(add(pts[k]!, mul(add(mul(out, Math.cos(e)), [0, Math.sin(e), 0]), L / 3)));
      e -= ((o.arch * (0.4 + rim) * (dead ? 1.5 : 1)) / 3) * (0.7 + 0.6 * r());
    }
    const col = dead ? (o.deadCol ?? o.cols[1]) : mix(o.cols[1], o.cols[0], r());
    const face = unit(add(out, [0, 0.35, 0]));
    const mat = o.mat ?? MAT.blade;
    card(m, pts, (t) => o.wide * (1 - 0.55 * t), () => face, col, LOOSE ? mat + 0.449 * LOOSE() : mat, () => unit(add(mul(out, 0.6), [0, 1, 0])));
  }
  for (let i = 0; i < (MID ? Math.ceil((o.stems ?? 0) / 2) : o.stems ?? 0); i++) {
    const [foot, , out] = at();
    const H = (o.stemHigh ?? o.high * 1.4) * (0.85 + 0.15 * r());
    const top = add(foot, [out[0] * H * 0.15, H, out[2] * H * 0.15]);
    limb(m, [foot, mix(foot, top, 0.5), top], o.stemThick ?? 0.004, (o.stemThick ?? 0.004) * 0.75, 3, m.bark, M.smoothBark);
    buds(m, r, top, unit(add(out, [0, o.nod ?? -0.3, 0])), MID ? 1 : 2, o.headLong ?? 0.13, o.head, o.headWide);
  }
  return m;
}

/**
 * A termite mound (the flora's; not a plant): red earth `high` and `wide` at its foot, `lobes` buttresses jutting from its foot and fading up, its top
 * rounded; `spires` smaller ones leaning off its shoulders. Its earth painted (glTrees.ts FLORA_GLSL, `earth`).
 */
export type Mound = { high: number; wide: number; lobes: number; spires: number; earth: V3 };
export function mound(seed: number, o: Mound): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.earth;
  const cone = (base: V3, high: number, wide: number, lobes: number, lean: V3) => {
    const rings = MID ? 5 : 9, sides = MID ? 10 : 18, phase = r() * 6.28;
    const pos = (i: number, k: number): V3 => {
      const t = i / rings, a = (k / sides) * 2 * Math.PI;
      const lobe = 1 + 0.38 * Math.max(0, Math.cos(lobes * a + phase)) ** 3 * (1 - t) ** 1.5;
      const R = (wide / 2) * ((1 - t) ** 0.85 * (1 - 0.15 * t) + 0.05) * lobe * (0.94 + 0.12 * Math.sin(a * 3 + i));
      return add(add(base, mul(lean, high * t * t)), [Math.cos(a) * R, high * (t < 1 ? t : 1) - 0.15 * (1 - t) ** 8, Math.sin(a) * R]);
    };
    const top = add(add(base, mul(lean, high)), [0, high + wide * 0.04, 0]);
    // (Smooth: each corner's light from its neighbours round and up, not each face's own.)
    const nrm = (i: number, k: number): V3 => {
      if (i >= rings) return [0, 1, 0];
      let n = unit(cross(sub(pos(i + 1, k), pos(Math.max(0, i - 1), k)), sub(pos(i, k + 1), pos(i, k - 1))));
      if (dot(n, sub(pos(i, k), add(base, [0, (high * i) / rings, 0]))) < 0) n = mul(n, -1);
      return n;
    };
    for (let i = 0; i < rings; i++)
      for (let k = 0; k < sides; k++) {
        const [a, b, c, d] = [pos(i, k), pos(i, k + 1), pos(i + 1, k + 1), pos(i + 1, k)];
        const lastRing = i === rings - 1;
        m.tri([a, b, lastRing ? top : c], [[k / sides, a[1]], [(k + 1) / sides, b[1]], [(k + 1) / sides, c[1]]], [0, 1, 0], MAT.earth, [nrm(i, k), nrm(i, k + 1), nrm(i + 1, k + 1)]);
        if (!lastRing) m.tri([a, c, d], [[k / sides, a[1]], [(k + 1) / sides, c[1]], [k / sides, d[1]]], [0, 1, 0], MAT.earth, [nrm(i, k), nrm(i + 1, k + 1), nrm(i + 1, k)]);
      }
  };
  cone([0, 0, 0], o.high, o.wide, o.lobes, [0.04, 0, 0.02]);
  for (let i = 0; i < o.spires; i++) {
    const a = i * 2.6 + r(), out: V3 = [Math.cos(a), 0, Math.sin(a)];
    cone([out[0] * o.wide * 0.18, o.high * (0.3 + 0.15 * i), out[2] * o.wide * 0.18], o.high * (0.45 - 0.1 * i), o.wide * 0.3, 0, mul(out, 0.18));
  }
  return m;
}

/**
 * A leafy bush (the flora's): `stems` from one foot, arching out `open` (radians), `long`, `thick` at the foot; its leaves the trees' cards in
 * `heaps` clumps `heap` wide at different heights near their ends, gaps between, twigs under them for winter.
 */
export type Bush = { stems: number; open: number; long: number; thick: number; heaps: number; heap: number; cards: number; leafLong: number; leafMat: number; cols: [V3, V3]; bark: V3 };
export function bush(seed: number, o: Bush): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  const ends: V3[] = [];
  for (let i = 0; i < o.stems; i++) {
    const a = i * 2.4 + r() * 0.5, out: V3 = [Math.cos(a), 0, Math.sin(a)];
    const lean = o.open * (0.4 + 0.8 * r()), L = o.long * (0.75 + 0.4 * r());
    const mid = add(mul(out, Math.sin(lean) * L * 0.4), [0, Math.cos(lean * 0.6) * L * 0.55, 0]);
    const end = add(mul(out, Math.sin(lean) * L * 1.05), [0, Math.cos(lean) * L * 0.85, 0]);
    limb(m, [[0, -0.05, 0], mid, end], o.thick, o.thick * 0.45, MID ? 3 : 4, o.bark, M.smoothBark);
    ends.push(end);
  }
  const centre: V3 = [0, o.long * 0.5, 0];
  for (let i = 0; i < o.heaps; i++) {
    const e = ends[(i * 3) % ends.length]!;
    const at = mix([0, 0, 0], e, 0.55 + 0.45 * r());
    const s = o.heap * (0.75 + 0.5 * r());
    clump(m, r, { at, ax: [[1, 0, 0], [0, 1, 0], [0, 0, 1]], size: [s, s * 0.75, s], crown: centre, cards: o.cards, long: o.leafLong, wide: 0.42, cols: o.cols, mat: o.leafMat, down: 0.2, twigs: 4, twigCol: o.bark });
  }
  return m;
}

/**
 * Flowers (the flora's): `clumps` clumps over a drift `drift` m wide, each `stems` thin stems `high` from a low rosette of `leaves` leaves
 * `leafLong`; on each a head `head` m across of its form: a cup or an umbel turned to the sky, a spike along its stem's top, a globe all round. Its
 * heads are buds: flowers, then seed heads, when the year says, else nothing.
 */
export type Flower = { form: 'cup' | 'spike' | 'umbel' | 'globe'; clumps: number; drift: number; stems: number; high: number; head: number; leaves: number; leafLong: number; cols: [V3, V3]; upright?: number };
export function flower(seed: number, o: Flower): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = mix(o.cols[0], o.cols[1], 0.5);
  const mat = { cup: MAT.cup, spike: MAT.spike, umbel: MAT.umbel, globe: MAT.globe }[o.form];
  const flat = (at: V3, size: number, k: number) => {
    const a = r() * 6.28, side: V3 = [Math.cos(a), 0, Math.sin(a)];
    const tilt = unit([(r() - 0.5) * 0.5, 1, (r() - 0.5) * 0.5]);
    card(m, [add(at, mul(side, -size / 2)), add(at, mul(side, size / 2))], () => size / 2, () => tilt, [1, 1, 1], mat + k, () => tilt);
  };
  const upright = (from: V3, to: V3, half: number, k: number) => {
    for (let j = 0; j < 2; j++) {
      const a = (j * Math.PI) / 2 + r(), face: V3 = [Math.cos(a), 0, Math.sin(a)];
      card(m, [from, to], () => half, () => face, [1, 1, 1], mat + k, () => unit(add(face, [0, 0.6, 0])));
    }
  };
  for (let c = 0; c < o.clumps; c++) {
    const a = r() * 6.28, d = c === 0 ? 0 : (Math.sqrt(r()) * o.drift) / 2;
    const foot: V3 = [Math.cos(a) * d, -0.01, Math.sin(a) * d];
    for (let i = 0; i < (MID ? Math.ceil(o.leaves / 2) : o.leaves); i++) {
      const b = i * 2.4 + r(), out: V3 = [Math.cos(b), 0, Math.sin(b)];
      // (`upright`: its leaves rising as swords, an iris's.)
      const up = o.upright ?? 0, tip = add(foot, add(mul(out, o.leafLong * (0.9 - 0.7 * up)), [0, o.leafLong * (0.3 + 0.65 * up), 0]));
      const face = unit(add([0, 1 - 0.8 * up, 0], mul(out, -0.4 - 0.6 * up)));
      card(m, [foot, add(mix(foot, tip, 0.5), [0, o.leafLong * 0.1, 0]), tip], (t) => o.leafLong * 0.14 * Math.min(1, 0.4 + 2 * t), () => face, mix(o.cols[1], o.cols[0], r()), LOOSE ? MAT.strap + 0.449 * LOOSE() : MAT.strap, () => unit(add(out, [0, 1.5, 0])));
    }
    for (let i = 0; i < (MID ? Math.ceil(o.stems / 2) : o.stems); i++) {
      const b = r() * 6.28, lean = 0.14 * r(), H = o.high * (0.75 + 0.3 * r());
      const top = add(foot, [Math.cos(b) * Math.sin(lean) * H, H, Math.sin(b) * Math.sin(lean) * H]);
      limb(m, [foot, mix(foot, top, 0.5), top], 0.003 + o.high * 0.004, 0.0025, 3, m.bark, M.smoothBark);
      const size = o.head * (0.8 + 0.4 * r()), k = LOOSE ? 0.449 * LOOSE() : 0;
      if (o.form === 'cup' || o.form === 'umbel') flat(top, size, k);
      else if (o.form === 'spike') upright(add(top, [0, -size, 0]), add(top, [0, size * 0.05, 0]), size * 0.16, k);
      else {
        upright(add(top, [0, -size / 2, 0]), add(top, [0, size / 2, 0]), size / 2, k);
        flat(top, size, k);
      }
    }
  }
  return m;
}

/**
 * A shape turned round an upright axis through `at` (the flora's mushrooms, cushions, lichen puffs): `profile` [radius, height] from its foot to its
 * top, `sides` round; lumpy by `lump` (0: smooth); its normals from the profile; uv: u round it, v metres up.
 */
function turned(m: Mesh, at: V3, profile: [number, number][], sides: number, col: V3, mat: number, lump = 0, seed = 1) {
  const bump = (i: number, k: number) => 1 + lump * (Math.sin(k * 2.39 + seed * 1.7 + i * 1.31) * 0.6 + Math.sin(k * 5.1 + seed * 3.1 - i * 2.2) * 0.4);
  const ring = (i: number) => {
    const [R, y] = profile[i]!;
    const [pr, py] = profile[Math.max(0, i - 1)]!, [nr, ny] = profile[Math.min(profile.length - 1, i + 1)]!;
    const [tr, ty] = [nr - pr, ny - py];
    const len = Math.hypot(tr, ty) || 1;
    return Array.from({ length: sides + 1 }, (_, k) => {
      const a = (k / sides) * 2 * Math.PI, rr = R * bump(i, k % sides);
      const p: V3 = add(at, [Math.cos(a) * rr, y, Math.sin(a) * rr]);
      const n = unit([(Math.cos(a) * ty) / len, -tr / len, (Math.sin(a) * ty) / len]);
      return { p, n, uv: [k / sides, y] as UV };
    });
  };
  let prev = ring(0);
  for (let i = 1; i < profile.length; i++) {
    const next = ring(i);
    for (let k = 0; k < sides; k++) {
      const [a, b, c, d] = [prev[k]!, prev[k + 1]!, next[k + 1]!, next[k]!];
      m.quad(a.p, d.p, c.p, b.p, a.uv, d.uv, c.uv, b.uv, col, mat, [a.n, d.n, c.n, b.n]);
    }
    prev = next;
  }
}

/** Domes (the flora's cushion plant and lichen puffs): `domes` lumpy domes `wide` and `high`, the first in the middle, the rest within `spread`. */
export type Domes = { domes: number; wide: number; high: number; spread: number; lump: number; skin: V3; mat: number };
export function domes(seed: number, o: Domes): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.skin;
  const steps = MID ? 3 : 5, sides = MID ? 8 : 14;
  for (let i = 0; i < o.domes; i++) {
    const a = r() * 6.28, d = i ? Math.sqrt(r()) * o.spread : 0;
    const [W, H] = [(o.wide / 2) * (0.7 + 0.5 * r()), o.high * (0.7 + 0.5 * r())];
    const profile: [number, number][] = [];
    for (let s = 0; s <= steps; s++) {
      const th = (s / steps) * (Math.PI / 2);
      profile.push([Math.max(0.002, W * Math.cos(th)), -0.005 + H * Math.sin(th)]);
    }
    turned(m, [Math.cos(a) * d, 0, Math.sin(a) * d], profile, sides, o.skin, o.mat, o.lump, i + seed);
  }
  return m;
}

/**
 * Mushrooms (the flora's, a hand at most): `n` of them within `spread`, `size` high, their caps `cap`, their feet `foot`, of their form: a dome, a
 * plate, a funnel; each one number, the year's: there in autumn alone.
 */
export type Mushrooms = { n: number; size: number; spread: number; cap: V3; foot: V3; form: 'dome' | 'plate' | 'funnel' };
export function mushrooms(seed: number, o: Mushrooms): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.foot;
  const sides = MID ? 6 : 10;
  for (let i = 0; i < o.n; i++) {
    const a = r() * 6.28, d = i ? Math.sqrt(r()) * o.spread : 0;
    const at: V3 = [Math.cos(a) * d, -0.01, Math.sin(a) * d];
    const h = o.size * (0.6 + 0.6 * r()), R = h * (o.form === 'plate' ? 0.55 : 0.45);
    const mat = LOOSE ? MAT.fungus + 0.449 * LOOSE() : MAT.fungus;
    turned(m, at, [[R * 0.24, 0], [R * 0.2, h * 0.6], [R * 0.17, h]], MID ? 4 : 6, o.foot, mat);
    const cap: [number, number][] =
      o.form === 'dome' ? [[R * 0.2, h], [R, h + R * 0.05], [R * 0.85, h + R * 0.45], [R * 0.45, h + R * 0.75], [0.002, h + R * 0.82]]
      : o.form === 'plate' ? [[R * 0.2, h], [R, h + R * 0.08], [R * 0.75, h + R * 0.22], [0.002, h + R * 0.28]]
      : [[R * 0.2, h - R * 0.4], [R, h + R * 0.1], [R * 0.9, h + R * 0.14], [0.002, h - R * 0.15]];
    turned(m, at, cap, sides, o.cap, mat);
  }
  return m;
}

/**
 * A fallen trunk (the flora's log): `long`, `r` thick at its foot, sunk by a third, a few stubs of boughs, its root plate standing up at its foot
 * (`plate`, its radius; 0: none), its bark mossy on what faces the sky (`mossy`); driftwood: its bark `barkMat`, its roots `antlers` splayed at its
 * foot.
 */
export type Log = { long: number; r: number; bark: V3; stubs: number; plate: number; mossy: boolean; barkMat?: number; antlers?: number };
export function log(seed: number, o: Log): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  const mat = o.barkMat ?? (o.mossy ? MAT.log : M.oakBark);
  const a = r() * 6.28, way: V3 = [Math.cos(a), 0, Math.sin(a)], side: V3 = [-way[2], 0, way[0]];
  const pts: V3[] = [];
  for (let i = 0; i <= 6; i++) pts.push(add(mul(way, (i / 6 - 0.5) * o.long), add(mul(side, Math.sin(i * 0.9) * o.long * 0.015), [0, o.r * 0.55 * (1 - 0.3 * (i / 6)), 0])));
  limb(m, pts, o.r, o.r * 0.6, MID ? 6 : 9, o.bark, mat);
  for (let i = 0; i < o.stubs; i++) {
    const at = mix(pts[1]!, pts[6]!, r()), b = r() * 6.28;
    const out = unit(add(mul(side, Math.cos(b)), [0, Math.abs(Math.sin(b)) + 0.2, 0]));
    limb(m, [at, add(at, mul(out, o.r * (1.5 + 2 * r())))], o.r * 0.32, o.r * 0.2, 4, o.bark, mat);
  }
  for (let i = 0; i < (o.antlers ?? 0); i++) {
    const b = (i / (o.antlers ?? 1)) * 6.28 + r() * 0.5, out = unit(add(add(mul(side, Math.cos(b)), [0, Math.sin(b) * 0.8, 0]), mul(way, -0.6)));
    const tip = add(pts[0]!, mul(out, o.r * (3 + 3 * r())));
    limb(m, [pts[0]!, add(mix(pts[0]!, tip, 0.5), [0, o.r * 0.4, 0]), [tip[0], Math.max(0.02, tip[1]), tip[2]]], o.r * 0.4, o.r * 0.1, 4, o.bark, mat);
  }
  if (o.plate) {
    const c = add(pts[0]!, [0, o.plate * 0.55 - o.r * 0.5, 0]);
    const rim: V3[] = [];
    for (let k = 0; k < 12; k++) {
      const th = (k / 12) * 2 * Math.PI, R = o.plate * (0.75 + 0.35 * r());
      rim.push(add(c, add(mul(side, Math.cos(th) * R), [0, Math.sin(th) * R * 0.8, 0])));
    }
    for (const s of [1, -1]) {
      const mid = add(c, mul(way, s * o.plate * 0.12));
      for (let k = 0; k < 12; k++) m.tri(s > 0 ? [mid, rim[k]!, rim[(k + 1) % 12]!] : [mid, rim[(k + 1) % 12]!, rim[k]!], [[0.5, 0], [0, 1], [1, 1]], [0, 1, 0], MAT.earth, undefined, add(c, mul(way, -s)));
    }
  }
  return m;
}

/** A stump (the flora's): `high`, `r` thick, flaring into `roots` roots, its top broken in splinters; its bark mossy on what faces the sky. */
export type Stump = { high: number; r: number; roots: number; bark: V3 };
export function stump(seed: number, o: Stump): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  const sides = MID ? 6 : 10;
  limb(m, [[0, -0.15, 0], [0, o.high * 0.5, 0], [0, o.high, 0]], o.r, o.r * 0.92, sides, o.bark, MAT.log);
  for (let i = 0; i < o.roots; i++) {
    const a = (i / o.roots) * 6.28 + r() * 0.5, out: V3 = [Math.cos(a), 0, Math.sin(a)];
    limb(m, [add(mul(out, o.r * 0.5), [0, o.high * 0.35, 0]), add(mul(out, o.r * 1.5), [0, o.high * 0.05, 0]), add(mul(out, o.r * 2.4), [0, -0.08, 0])], o.r * 0.45, o.r * 0.12, 5, o.bark, MAT.log);
  }
  // (Its broken top: splinters of different heights round it, closed over.)
  const top: V3 = [0, o.high + o.r * 0.1, 0];
  const rim = Array.from({ length: sides }, (_, k) => {
    const a = (k / sides) * 2 * Math.PI;
    return [Math.cos(a) * o.r * 0.92, o.high + o.r * (r() < 0.3 ? 0.9 * r() : 0.15 * r()), Math.sin(a) * o.r * 0.92] as V3;
  });
  for (let k = 0; k < sides; k++) m.tri([top, rim[(k + 1) % sides]!, rim[k]!], [[0.5, 0], [1, 1], [0, 1]], [0, 1, 0], MAT.log, undefined, [0, 0, 0]);
  return m;
}

/**
 * Glasswort (the flora's): `candles` jointed candles of `joints` fat beads each, `high`, from a patch `patch` wide, some branching from a lower joint
 * like a candlestick; each candle one number, the year's: green, red to purple in autumn.
 */
export type Beads = { candles: number; joints: number; high: number; r: number; patch: number; cols: [V3, V3] };
export function beads(seed: number, o: Beads): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.cols[1];
  const sides = MID ? 3 : 4;
  const candle = (foot: V3, high: number, joints: number, R: number) => {
    const profile: [number, number][] = [];
    for (let j = 0; j < joints; j++) {
      const [y0, y1] = [(j / joints) * high, ((j + 1) / joints) * high];
      profile.push([R * 0.7, y0], [R * 1.15, mix([y0, 0, 0], [y1, 0, 0], 0.5)[0]]);
    }
    profile.push([R * 0.55, high], [0.001, high + R * 0.5]);
    const mat = LOOSE ? MAT.bead + 0.449 * LOOSE() : MAT.bead;
    turned(m, foot, profile, sides, mix(o.cols[1], o.cols[0], r()), mat);
  };
  for (let i = 0; i < o.candles; i++) {
    const a = r() * 6.28, d = Math.sqrt(r()) * (o.patch / 2);
    const foot: V3 = [Math.cos(a) * d, -0.01, Math.sin(a) * d];
    const H = o.high * (0.6 + 0.4 * r()), R = o.r * (0.85 + 0.3 * r());
    candle(foot, H, o.joints, R);
    // (A shorter one close beside it, from the same foot: a candlestick.)
    for (let b = 0; b < (r() < 0.6 ? 1 : 0) && !MID; b++) {
      const c = r() * 6.28;
      candle(add(foot, [Math.cos(c) * R * 2.2, 0, Math.sin(c) * R * 2.2]), H * (0.55 + 0.25 * r()), Math.max(2, o.joints - 1), R * 0.85);
    }
  }
  return m;
}

/**
 * A tree's parts (broadleaf `lianas`, `beards`, `perched`, `brackets`), on its own limbs (`forks`: each limb's foot, middle and end): lianas from high
 * on a limb to the ground in a slack curve; beards of moss hanging under its limbs; rosettes in its forks; half plates of shelf fungus up one side of
 * its trunk.
 */
function parts(m: Mesh, q: () => number, o: Broadleaf, forks: [V3, V3, V3][]) {
  if (!forks.length) return;
  const pick = () => forks[Math.floor(q() * forks.length) % forks.length]!;
  for (let i = 0; i < (o.lianas ?? 0); i++) {
    const [, mid, end] = pick();
    const a = mix(mid, end, 0.3 + 0.5 * q());
    const out = unit([a[0] + 0.01, 0, a[2]]);
    const ground: V3 = add(mul(out, o.r0 * 2 + q() * o.reach * 0.5), [(q() - 0.5) * 1.5, -0.05, (q() - 0.5) * 1.5]);
    const sag = (a[1] - ground[1]) * (0.06 + 0.08 * q()), pts: V3[] = [];
    for (let k = 0; k <= (MID ? 4 : 8); k++) {
      const t = k / (MID ? 4 : 8);
      pts.push(add(mix(a, ground, t), mul(out, Math.sin(Math.PI * t) * sag)));
    }
    limb(m, pts, 0.04 + 0.05 * q(), 0.035, MID ? 3 : 4, o.bark, M.smoothBark);
  }
  for (let i = 0; i < (MID ? Math.ceil((o.beards ?? 0) / 3) : o.beards ?? 0); i++) {
    const [from, mid, end] = pick();
    const t = q(), p = t < 0.5 ? mix(from, mid, t * 2) : mix(mid, end, (t - 0.5) * 2);
    const L = 0.3 + 1.2 * q(), w = 0.08 + 0.08 * q();
    const face: V3 = unit([q() - 0.5, 0.01, q() - 0.5]);
    card(m, [p, add(p, [0, -L * 0.5, 0]), add(p, [(q() - 0.5) * 0.12, -L, (q() - 0.5) * 0.12])], (u) => w * (1 - 0.5 * u), () => face, [0.45, 0.5, 0.32], LOOSE ? MAT.beard + 0.449 * LOOSE() : MAT.beard, () => face);
  }
  for (let i = 0; i < (o.perched ?? 0); i++) {
    const [, mid] = pick();
    rosette(m, q, add(mid, [0, 0.04, 0]), { n: MID ? 4 : 7, up: 1.1, low: 0.3, bend: 0.8, long: 0.45 + 0.35 * q(), wide: 0.1, segs: 3, mat: MAT.strap, cols: [[0.45, 0.62, 0.22], [0.36, 0.52, 0.18]] }, o.bark);
  }
  for (const [, , end] of o.strands ? forks : []) {
    for (let i = 0; i < (MID ? Math.ceil(o.strands! / 2) : o.strands!); i++) {
      let p = add(end, [(q() - 0.5) * o.clump * 1.6, (q() - 0.5) * o.clump * 0.6, (q() - 0.5) * o.clump * 1.6]);
      const L = 1 + 3 * q(), face: V3 = unit([q() - 0.5, 0.01, q() - 0.5]), col = mix(o.cols[1], o.cols[0], q());
      const out = unit([p[0] + 0.01, 0, p[2]]);
      for (let k = 0; k < Math.ceil(L / 0.45); k++) {
        const next = add(p, add([0, -0.45, 0], mul(out, 0.04)));
        card(m, [p, next], () => 0.12, () => face, col, LOOSE ? (o.leafMat ?? M.bigLeaf) + 0.449 * LOOSE() : o.leafMat ?? M.bigLeaf, () => unit(add(out, [0, 0.4, 0])));
        p = next;
      }
    }
  }
  for (let i = 0; i < (o.stilts?.n ?? 0); i++) {
    const a = (i / o.stilts!.n) * 6.28 + q() * 0.4, out: V3 = [Math.cos(a), 0, Math.sin(a)];
    const from: V3 = add(mul(out, o.r0 * 0.5), [0, o.stilts!.from * (0.6 + 0.4 * q()), 0]);
    const foot: V3 = add(mul(out, o.stilts!.out * (0.6 + 0.5 * q())), [0, -0.1, 0]);
    const knee: V3 = add(mix(from, foot, 0.45), [0, o.stilts!.from * 0.35, 0]);
    limb(m, [from, knee, add(mix(knee, foot, 0.6), [0, 0.1, 0]), foot], o.r0 * 0.38, o.r0 * 0.22, MID ? 3 : 5, o.bark, o.barkMat);
    const fork = unit(add(out, [-out[2] * (q() - 0.5) * 1.4, 0, out[0] * (q() - 0.5) * 1.4]));
    limb(m, [mix(knee, foot, 0.4), add(mul(fork, o.stilts!.out * 0.45), add(mix(knee, foot, 0.4), [0, -mix(knee, foot, 0.4)[1] - 0.1, 0]))], o.r0 * 0.2, o.r0 * 0.15, 4, o.bark, o.barkMat);
  }
  for (let i = 0; i < (o.brackets ?? 0); i++) {
    const a = (q() - 0.5) * 1.4, y = o.trunk * 0.08 + i * (0.18 + 0.12 * q());
    const out: V3 = [Math.cos(a), 0, Math.sin(a)], side: V3 = [-out[2], 0, out[0]];
    const c: V3 = add(mul(out, o.r0 * 0.8), [0, y, 0]), R = 0.06 + 0.14 * q();
    const k = LOOSE ? 0.449 * LOOSE() : 0;
    const rim = Array.from({ length: 7 }, (_, j) => add(c, add(mul(side, Math.cos((j / 6) * Math.PI) * R), mul(out, Math.sin((j / 6) * Math.PI) * R))));
    const under = (p: V3): V3 => add(p, [0, -0.025, 0]);
    for (let j = 0; j < 6; j++) {
      m.tri([c, rim[j + 1]!, rim[j]!], [[0.5, 0], [1, 1], [0, 1]], [0.45, 0.32, 0.2], MAT.fungus + k, [[0, 1, 0], [0, 1, 0], [0, 1, 0]]);
      m.tri([under(c), under(rim[j]!), under(rim[j + 1]!)], [[0.5, 0], [0, 1], [1, 1]], [0.85, 0.8, 0.68], MAT.fungus + k, [[0, -1, 0], [0, -1, 0], [0, -1, 0]]);
      m.quad(rim[j]!, rim[j + 1]!, under(rim[j + 1]!), under(rim[j]!), [0, 0], [1, 0], [1, 1], [0, 1], [0.6, 0.5, 0.36], MAT.fungus + k);
    }
  }
}

/**
 * A creeper on the sand (the flora's beach creeper): `runners` cords from one foot, `long` each, winding over the ground, rooting as they go; small
 * two-lobed leaves `leafLong` along them, lying nearly flat; `flowers` cups on them.
 */
export type Runners = { runners: number; long: number; leaves: number; leafLong: number; flowers: number; cols: [V3, V3] };
export function runners(seed: number, o: Runners): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.cols[1];
  for (let i = 0; i < o.runners; i++) {
    let a = r() * 6.28, p: V3 = [0, 0.01, 0];
    const L = o.long * (0.6 + 0.6 * r()), steps = MID ? 5 : 10, pts: V3[] = [p];
    for (let k = 0; k < steps; k++) {
      a += (r() - 0.5) * 0.6;
      p = add(p, [Math.cos(a) * (L / steps), 0, Math.sin(a) * (L / steps)]);
      pts.push(p);
    }
    limb(m, pts, 0.008, 0.006, 3, m.bark, M.smoothBark);
    const n = MID ? Math.ceil(o.leaves / 2) : o.leaves;
    for (let k = 0; k < n; k++) {
      const f = ((k + 0.5) / n) * steps, j = Math.min(steps - 1, Math.floor(f));
      const at = mix(pts[j]!, pts[j + 1]!, f - j);
      const b = r() * 6.28, way = unit([Math.cos(b), 0.35, Math.sin(b)]);
      const face = unit(add([0, 1, 0], mul(way, -0.3)));
      card(m, [at, add(at, mul(way, o.leafLong))], () => o.leafLong * 0.5, () => face, mix(o.cols[1], o.cols[0], r()), LOOSE ? MAT.heart + 0.449 * LOOSE() : MAT.heart, () => [0, 1, 0]);
    }
    for (let k = 0; k < (MID ? 0 : o.flowers); k++) {
      const at = add(pts[1 + Math.floor(r() * (steps - 1))]!, [0, o.leafLong * 0.8, 0]);
      const side: V3 = [Math.cos(r() * 6.28), 0, 0];
      side[2] = Math.sqrt(1 - side[0] * side[0]);
      card(m, [add(at, mul(side, -0.03)), add(at, mul(side, 0.03))], () => 0.03, () => [0, 1, 0], [1, 1, 1], LOOSE ? MAT.cup + 0.449 * LOOSE() : MAT.cup, () => [0, 1, 0]);
    }
  }
  return m;
}

/**
 * Cast-up weed (the flora's weed line): a wavy dark line `long` m along the shore, `wide`, of `cards` flat cards of forked straps with bladders,
 * black-brown, bits of red and green in it, heaped `pile` high.
 */
export type Wrack = { long: number; wide: number; cards: number; cols: V3[]; pile: number };
export function wrack(seed: number, o: Wrack): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.cols[0]!;
  const n = MID ? Math.ceil(o.cards / 2) : o.cards;
  for (let i = 0; i < n; i++) {
    const x = (r() - 0.5) * o.long, z = Math.sin(x * 0.7) * o.wide * 1.2 + (r() - 0.5) * o.wide;
    const a = r() * 6.28, L = 0.25 + 0.4 * r(), way: V3 = [Math.cos(a), 0.04, Math.sin(a)];
    const at: V3 = [x - way[0] * L * 0.5, 0.012 + r() * o.pile, z - way[2] * L * 0.5];
    const col = o.cols[r() < 0.82 ? 0 : 1 + Math.floor(r() * (o.cols.length - 1))]!;
    card(m, [at, add(at, mul(way, L))], () => L * 0.35, () => unit([(r() - 0.5) * 0.2, 1, (r() - 0.5) * 0.2]), col, MAT.wrack, () => [0, 1, 0]);
  }
  return m;
}

/**
 * Bracken (the flora's): `fronds` fronds over a patch `patch` wide, each by itself from the ground: a stalk `high`, then its blade bent level at
 * the top, `wings` pairs of feathered wings held level, each smaller than the last.
 */
export type Bracken = { fronds: number; high: number; wide: number; wings: number; patch: number; cols: [V3, V3] };
export function bracken(seed: number, o: Bracken): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.cols[1];
  for (let i = 0; i < (MID ? Math.ceil(o.fronds / 2) : o.fronds); i++) {
    const a = r() * 6.28, d = Math.sqrt(r()) * (o.patch / 2);
    const foot: V3 = [Math.cos(a) * d, -0.01, Math.sin(a) * d];
    const b = r() * 6.28, way: V3 = [Math.cos(b), 0, Math.sin(b)], side: V3 = [-way[2], 0, way[0]];
    const H = o.high * (0.75 + 0.35 * r()), W = o.wide * (0.75 + 0.35 * r());
    const top = add(foot, add(mul(way, H * 0.12), [0, H, 0]));
    limb(m, [foot, add(foot, [0, H * 0.6, 0]), top], 0.006, 0.004, 3, m.bark, M.smoothBark);
    const col = mix(o.cols[1], o.cols[0], r()), k = LOOSE ? 0.449 * LOOSE() : 0;
    const wings = MID ? Math.ceil(o.wings / 2) : o.wings;
    for (let j = 0; j < wings; j++) {
      const f = j / wings, at = add(top, add(mul(way, W * 0.55 * f), [0, -0.04 * f, 0]));
      for (const s of [-1, 1]) {
        const tip = add(at, add(mul(side, s * W * 0.5 * (1 - 0.8 * f)), mul(way, W * 0.12)));
        card(m, [at, tip], () => W * 0.09 * (1 - 0.6 * f), () => [0, 1, 0], col, MAT.fern + k, () => [0, 1, 0]);
      }
    }
  }
  return m;
}

/**
 * Lily pads (the flora's): `pads` round pads `size` wide, each notched, lying on the water within `spread`, overlapping; `flowers` cups among them.
 */
export type Lilies = { pads: number; size: number; spread: number; flowers: number; cols: [V3, V3] };
export function lilies(seed: number, o: Lilies): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.cols[1];
  for (let i = 0; i < (MID ? Math.ceil(o.pads / 2) : o.pads); i++) {
    const a = r() * 6.28, d = Math.sqrt(r()) * o.spread, b = r() * 6.28;
    const at: V3 = [Math.cos(a) * d, 0.01 + 0.004 * r(), Math.sin(a) * d], side: V3 = [Math.cos(b), 0, Math.sin(b)];
    const s = o.size * (0.6 + 0.6 * r());
    card(m, [add(at, mul(side, -s / 2)), add(at, mul(side, s / 2))], () => s / 2, () => [0, 1, 0], mix(o.cols[1], o.cols[0], r()), LOOSE ? MAT.lily + 0.449 * LOOSE() : MAT.lily, () => [0, 1, 0]);
  }
  for (let i = 0; i < o.flowers; i++) {
    const a = r() * 6.28, d = Math.sqrt(r()) * o.spread * 0.8, side: V3 = [Math.cos(a), 0, Math.sin(a)];
    const at: V3 = [Math.cos(a + 1) * d, 0.03 + o.size * 0.15, Math.sin(a + 1) * d];
    card(m, [add(at, mul(side, -0.07)), add(at, mul(side, 0.07))], () => 0.07, () => [0, 1, 0], [1, 1, 1], LOOSE ? MAT.cup + 0.449 * LOOSE() : MAT.cup, () => [0, 1, 0]);
  }
  return m;
}

/**
 * Stalks (the flora's reed, cattail, papyrus): `stalks` upright stems `high` over a patch `patch` wide, `leaves` blades up each on alternate sides
 * (`leafLong`), or `blades` long ones from the foot; on each `every`-th a head (`head`, `headLong`, `headWide`); `mop`, a papyrus's burst of threads
 * on each.
 */
export type Stalks = { stalks: number; high: number; patch: number; leaves: number; leafLong: number; blades?: number; every?: number; head?: number; headLong?: number; headWide?: number; club?: V3; mop?: number; cols: [V3, V3]; straw?: V3 };
export function stalks(seed: number, o: Stalks): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.straw ?? o.cols[1];
  const n = MID ? Math.ceil(o.stalks / 2) : o.stalks;
  for (let i = 0; i < n; i++) {
    const a = r() * 6.28, d = Math.sqrt(r()) * (o.patch / 2);
    const foot: V3 = [Math.cos(a) * d, -0.02, Math.sin(a) * d];
    const H = o.high * (0.75 + 0.3 * r()), lean = 0.08 * r(), b = r() * 6.28;
    const top = add(foot, [Math.cos(b) * lean * H, H, Math.sin(b) * lean * H]);
    limb(m, [foot, mix(foot, top, 0.5), top], 0.006 + o.high * 0.0015, 0.004, 3, m.bark, M.smoothBark);
    for (let k = 0; k < (MID ? Math.ceil(o.leaves / 2) : o.leaves); k++) {
      const at = mix(foot, top, 0.12 + (0.7 * k) / Math.max(1, o.leaves)), c = b + k * Math.PI + (r() - 0.5) * 0.5;
      const way = unit([Math.cos(c), 0.5, Math.sin(c)]);
      const tip = add(add(at, mul(way, o.leafLong * 0.6)), [0, -o.leafLong * 0.25, 0]);
      card(m, [at, add(mix(at, tip, 0.5), [0, o.leafLong * 0.08, 0]), tip], (u) => 0.025 * (1 - 0.5 * u), () => unit(add([0, 1, 0], mul(way, -0.5))), mix(o.cols[1], o.cols[0], r()), LOOSE ? MAT.blade + 0.449 * LOOSE() : MAT.blade, () => unit(add(way, [0, 1, 0])));
    }
    if (o.head && i % (o.every ?? 1) === 0) buds(m, r, top, [0, 1, 0], MID ? 1 : 2, o.headLong ?? 0.25, o.head, o.headWide);
    // (A cattail's club, turned round, a bare point over it.)
    if (o.club && i % (o.every ?? 1) === 0) {
      const L = o.headLong ?? 0.2;
      turned(m, top, [[0.004, 0], [0.015, L * 0.05], [0.016, L * 0.5], [0.015, L * 0.95], [0.003, L], [0.002, L * 1.4]], MID ? 4 : 6, o.club, M.smoothBark);
    }
    if (o.mop) rosette(m, r, top, { n: MID ? Math.ceil(o.mop / 2) : o.mop, up: 0.9, low: -0.4, bend: 0.5, long: 0.28, wide: 0.02, segs: 2, mat: MAT.blade, cols: o.cols }, m.bark);
  }
  for (let i = 0; i < (MID ? Math.ceil((o.blades ?? 0) / 2) : o.blades ?? 0); i++) {
    const a = r() * 6.28, d = Math.sqrt(r()) * (o.patch / 2), foot: V3 = [Math.cos(a) * d, -0.02, Math.sin(a) * d];
    const c = r() * 6.28, out: V3 = [Math.cos(c), 0, Math.sin(c)], L = o.high * (0.7 + 0.35 * r());
    const pts: V3[] = [foot, add(foot, add(mul(out, L * 0.08), [0, L * 0.5, 0])), add(foot, add(mul(out, L * 0.3), [0, L * 0.85, 0]))];
    card(m, pts, (u) => 0.03 * (1 - 0.5 * u), () => unit(add(out, [0, 0.3, 0])), mix(o.cols[1], o.cols[0], r()), LOOSE ? MAT.blade + 0.449 * LOOSE() : MAT.blade, () => unit(add(out, [0, 1, 0])));
  }
  return m;
}

/** Breathing roots (the flora's): `n` grey pencils `high` standing out of the mud in a ring from `inner` to `outer` m round a tree's foot, 3 triangles each. */
export type Pencils = { n: number; high: number; inner: number; outer: number; bark: V3 };
export function pencils(seed: number, o: Pencils): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.bark;
  for (let i = 0; i < (MID ? Math.ceil(o.n / 3) : o.n); i++) {
    const a = r() * 6.28, d = o.inner + (o.outer - o.inner) * Math.sqrt(r()), w = 0.008 + 0.006 * r();
    const c: V3 = [Math.cos(a) * d, -0.02, Math.sin(a) * d], tip = add(c, [(r() - 0.5) * 0.03, o.high * (0.6 + 0.6 * r()), (r() - 0.5) * 0.03]);
    const base = [0, 1, 2].map((k) => add(c, [Math.cos(k * 2.09) * w, 0, Math.sin(k * 2.09) * w]));
    for (let k = 0; k < 3; k++) m.tri([base[k]!, base[(k + 1) % 3]!, tip], [[0, 0], [1, 0], [0.5, 1]], [0, 1, 0], M.smoothBark, undefined, c);
  }
  return m;
}

/**
 * Stromatolites (the flora's; not plants: the microbial mats' own stone): `heads` of them within `spread`, `high`, pillows wider than high, domes, or
 * columns swelling a little towards their round tops, clustered; their stone `stone`, the living mat on their tops `film` (glTrees.ts, `matStone`).
 */
export type MatStone = { heads: number; high: number; wide: number; spread: number; form: 'pillow' | 'dome' | 'column'; stone: V3; film: V3 };
export function matStone(seed: number, o: MatStone): Mesh {
  const m = new Mesh(), r = rng(seed);
  m.bark = o.stone;
  for (let i = 0; i < o.heads; i++) {
    const a = r() * 6.28, d = i ? Math.sqrt(r()) * o.spread : 0;
    const [H, R] = [o.high * (0.6 + 0.5 * r()), (o.wide / 2) * (0.7 + 0.5 * r())];
    const profile: [number, number][] =
      o.form === 'column' ? [[R * 0.9, -0.05], [R, H * 0.3], [R * 1.12, H * 0.72], [R * 0.95, H * 0.9], [R * 0.5, H * 0.99], [0.002, H]]
      : o.form === 'dome' ? [[R, -0.05], [R * 0.95, H * 0.35], [R * 0.75, H * 0.7], [R * 0.4, H * 0.93], [0.002, H]]
      : [[R, -0.05], [R * 1.04, H * 0.3], [R * 0.88, H * 0.75], [R * 0.45, H * 0.97], [0.002, H]];
    turned(m, [Math.cos(a) * d, 0, Math.sin(a) * d], profile, MID ? 7 : 12, o.film, MAT.matStone, 0.06, i + seed);
  }
  return m;
}

/** Whether the middle level is being made; a leaf's material with its own number over it (treeOf `loose`): for the grown trees' mesh (grownMesh.ts). */
export const midNow = () => MID;
export const ownLeaf = (mat: number) => (LOOSE ? mat + 0.449 * LOOSE() : mat);
/** How far simplified wood may stray, as the flora's trees' (wood.ts). */
export const woodStray = (coarse: boolean) => ({ tol: coarse ? MID_DECIMATE : DECIMATE, grow: highUp });
export { witnessBroadleaf, Mesh, limb, card, simplify, LEAF, LEAF2, BARK, TUFT, M as MATS, type Seg };
