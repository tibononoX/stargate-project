// The rocks of the 3D world, made by code as rocks are made (docs/land-up-close-plan/14-the-rocks.md): cracks cut a block out of its bedrock, flat sides nearly
// square to one another; its corners and its edges break off; then weather rounds it, its corners first, being worn from three sides, then its edges, from two.
// Each bedrock breaks its own way (STYLES: granite in chunky blocks that end as boulders, basalt in columns, sandstone and limestone in beds, slate in plates,
// quartz in sharp splinters), and each world has its own of them, by its seed: FORMS of them, half worn round, half as they broke. A rock is a solid of flat
// sides or a few (`solid`), meshed with a narrow soft rim along every edge (`skinOf`), worn (`weather`), how much light is left in its hollows and at its foot
// worked out (`leftAt`), and where each corner lies across its beds, along which it splits. Its corners as camera/things.ts has them. Pure; some milliseconds each.
import { seededRandom, type Rock } from '@stargate/shared';

type V3 = readonly [number, number, number];
const add = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const mul = (a: V3, k: number): V3 => [a[0] * k, a[1] * k, a[2] * k];
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a: V3, b: V3): V3 => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (a: V3): V3 => mul(a, 1 / (Math.hypot(...a) || 1));
const mix = (a: V3, b: V3, t: number): V3 => add(a, mul(sub(b, a), t));
const spun = (v: V3, axis: V3, a: number): V3 => {
  const [c, s] = [Math.cos(a), Math.sin(a)];
  return add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1 - c)));
};
const smooth = (a: number, b: number, v: number) => {
  const t = Math.min(1, Math.max(0, (v - a) / (b - a)));
  return t * t * (3 - 2 * t);
};

/** The forms each world has of its own: worn round by weather, then as they broke; the last of these its bedrock showing. And its stones, worn and broken. */
export const WORN = ['rock', 'rock2', 'rock3', 'rock4'] as const;
export const BROKEN = ['rock5', 'rock6', 'rock7', 'rock8'] as const;
export const STONES = ['stone', 'stone2'] as const;
export const FORMS = [...WORN, ...BROKEN, ...STONES] as const;
export type Form = (typeof FORMS)[number];
/**
 * The ball each form fills, over its ground, whatever its bedrock and its world: its middle's height, its radius (a model some metre big). The same for every
 * world, as the shaders that draw them are (camera/thingsGlsl.ts BALLS).
 */
export const BALLS: Record<Form, { high: number; radius: number }> = {
  rock: { high: 0.27, radius: 0.62 }, rock2: { high: 0.4, radius: 0.6 }, rock3: { high: 0.17, radius: 0.72 }, rock4: { high: 0.25, radius: 0.7 },
  rock5: { high: 0.27, radius: 0.6 }, rock6: { high: 0.2, radius: 0.68 }, rock7: { high: 0.26, radius: 0.72 }, rock8: { high: 0.34, radius: 0.74 },
  stone: { high: 0.1, radius: 0.62 }, stone2: { high: 0.1, radius: 0.62 },
};
/** How deep under its ground a rock goes on, of its model: what is lower is left out. */
const SUNK = 0.22;

/**
 * How a bedrock breaks and wears. `wide`, `thick`: its blocks' other two lengths for the longest (broken rock is 0.7 and 0.5 on the whole; basalt the chunkiest,
 * limestone flatter and bigger, slaty rock in plates: 1,120 fallen blocks measured, Wegner et al. 2021). `askew`: how far off square its cracks run, radians. `bed`:
 * how thick its beds are, of its blocks' length (0: none to see). `rim`: how wide the soft rim of its broken edges is; `chips`, `corners`: how many of its edges
 * and corners broke off. `wear`: how round weather makes it; `rough`: how uneven it then is.
 */
type Style = { wide: number; thick: number; askew: number; bed: number; rim: number; chips: number; corners: number; wear: number; rough: number };
export const STYLES: Record<Rock, Style> = {
  granite: { wide: 0.82, thick: 0.68, askew: 0.2, bed: 0, rim: 0.03, chips: 8, corners: 6, wear: 6, rough: 0.05 },
  basalt: { wide: 0.86, thick: 0.74, askew: 0.14, bed: 0, rim: 0.026, chips: 6, corners: 4, wear: 4, rough: 0.035 },
  sandstone: { wide: 0.76, thick: 0.44, askew: 0.14, bed: 0.14, rim: 0.034, chips: 5, corners: 4, wear: 5, rough: 0.04 },
  limestone: { wide: 0.74, thick: 0.52, askew: 0.17, bed: 0.24, rim: 0.036, chips: 8, corners: 5, wear: 5, rough: 0.07 },
  slate: { wide: 0.62, thick: 0.2, askew: 0.26, bed: 0.085, rim: 0.014, chips: 5, corners: 4, wear: 1, rough: 0.015 },
  quartz: { wide: 0.74, thick: 0.6, askew: 0.36, bed: 0, rim: 0.02, chips: 7, corners: 6, wear: 2, rough: 0.025 },
};

// ------------------------------------------------------------------------------------------------ solids of flat sides

/** A flat side: what is inside has dot(n, p) <= d. A side as all the others leave it: its corners in order, against the clock seen from outside. */
type Side = { n: V3; d: number };
/** A solid by its sides, and the way across its beds (or the cracks it splits along). */
type Solid = { sides: Side[]; up: V3 };
type Face = { n: V3; loop: V3[] };
const FAR = 6;
const CLOSE = 1e-7;

/** What is inside all the sides, as its faces. */
export function solid(sides: readonly Side[]): Face[] {
  let faces: Face[] = [];
  for (let k = 0; k < 3; k++)
    for (const s of [1, -1]) {
      const n = [0, 0, 0].map((_, i) => (i === k ? s : 0)) as unknown as V3;
      const u = [0, 0, 0].map((_, i) => (i === (k + 1) % 3 ? 1 : 0)) as unknown as V3;
      const v = cross(n, u);
      faces.push({ n, loop: ([[-1, -1], [1, -1], [1, 1], [-1, 1]] as const).map(([a, b]) => mul(add(n, add(mul(u, a), mul(v, b))), FAR)) });
    }
  for (const side of sides) faces = cut(faces, side);
  return faces;
}
function cut(faces: readonly Face[], { n, d }: Side): Face[] {
  const out: Face[] = [];
  const rim: V3[] = [];
  const met = (p: V3) => {
    if (!rim.some((q) => Math.hypot(...sub(p, q)) < 1e-6)) rim.push(p);
  };
  for (const f of faces) {
    const loop: V3[] = [];
    f.loop.forEach((a, i) => {
      const b = f.loop[(i + 1) % f.loop.length]!;
      const [da, db] = [dot(n, a) - d, dot(n, b) - d];
      if (da <= CLOSE) loop.push(a);
      if (Math.abs(da) <= CLOSE) met(a);
      if ((da < -CLOSE && db > CLOSE) || (da > CLOSE && db < -CLOSE)) {
        const p = mix(a, b, da / (da - db));
        loop.push(p);
        met(p);
      }
    });
    if (loop.length >= 3) out.push({ n: f.n, loop });
  }
  if (out.length === faces.length && rim.length < 3) return out;
  if (rim.length >= 3) {
    const middle = mul(rim.reduce(add, [0, 0, 0]), 1 / rim.length);
    const u = unit(cross(n, Math.abs(n[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]));
    const v = cross(n, u);
    const turn = (p: V3) => Math.atan2(dot(sub(p, middle), v), dot(sub(p, middle), u));
    out.push({ n, loop: [...rim].sort((a, b) => turn(a) - turn(b)) });
  }
  return out;
}
/** Corners closer than that are one: no splinter of a face left. */
function joined(faces: readonly Face[], least: number): Face[] {
  const kept: V3[] = [];
  const one = (p: V3) => kept.find((q) => Math.hypot(...sub(p, q)) < least) ?? (kept.push(p), p);
  return faces.map(({ n, loop }) => ({ n, loop: loop.map(one).filter((p, i, all) => p !== all[(i + 1) % all.length]) })).filter((f) => new Set(f.loop).size >= 3);
}

// ------------------------------------------------------------------------------------------------ its skin

/** A mesh: each corner's place, its way out, how much of an edge it is (1: on it; 0: within a side); its triangles. */
type Skin = { at: V3[]; out: V3[]; edge: number[]; triangles: [number, number, number][] };

/** A face's corners so far in from its edges; as far as it has room. */
function inset(loop: readonly V3[], n: V3, wide: number): V3[] {
  for (let w = wide; w > wide / 40; w *= 0.62) {
    const ways = loop.map((p, i) => unit(cross(n, sub(loop[(i + 1) % loop.length]!, p))));
    const moved = loop.map((p, i) => {
      const [a, b] = [ways[(i + loop.length - 1) % loop.length]!, ways[i]!];
      return add(p, mul(add(a, b), w / Math.max(0.15, 1 + dot(a, b))));
    });
    if (moved.every((p, i) => dot(sub(moved[(i + 1) % moved.length]!, p), sub(loop[(i + 1) % loop.length]!, loop[i]!)) > 0)) return moved;
  }
  const middle = mul(loop.reduce(add, [0, 0, 0]), 1 / loop.length);
  return loop.map((p) => mix(p, middle, 0.45));
}

/**
 * A solid's skin: each side flat but for a rim `rim` wide along its edges, where it turns softly into the next (none: 0, its edges as they are); no triangle's edge
 * longer than `fine`.
 */
function skinOf(faces: readonly Face[], rim: number, fine: number): Skin {
  const skin: Skin = { at: [], out: [], edge: [], triangles: [] };
  const corner = (at: V3, out: V3, edge: number) => (skin.edge.push(edge), skin.out.push(out), skin.at.push(at) - 1);
  // (Along an edge its way out is the mean of its two sides', but for the last of it before each end: or it would turn all the way from one corner's to the
  // other's, and a block's upright edges be dark at their foot.)
  const ids = new Map<V3 | string, number>();
  const shared = (key: V3 | string, p: V3, way: V3) => {
    let id = ids.get(key);
    if (id === undefined) ids.set(key, (id = corner(p, [0, 0, 0], 1)));
    skin.out[id] = add(skin.out[id]!, way);
    return id;
  };
  for (const { n, loop } of faces) {
    const all = loop.length;
    const outer = loop.map((p, i) => {
      const [a, b] = [unit(sub(loop[(i + all - 1) % all]!, p)), unit(sub(loop[(i + 1) % all]!, p))];
      return shared(p, p, mul(n, Math.acos(Math.max(-1, Math.min(1, dot(a, b))))));
    });
    const inside = rim > 0 ? inset(loop, n, rim) : loop;
    const inner = rim > 0 ? inside.map((p) => corner(p, n, 0)) : outer;
    const middle = corner(mul(inside.reduce(add, [0, 0, 0]), 1 / all), n, 0);
    for (let i = 0; i < all; i++) {
      const j = (i + 1) % all;
      if (rim > 0) {
        const [o, p] = [outer[i]!, outer[j]!];
        const near = Math.min(0.3, (1.2 * rim) / Math.hypot(...sub(loop[j]!, loop[i]!)));
        const [a, b] = ([[o, p], [p, o]] as const).map(([from, to]) => shared(`${from} ${to}`, mix(skin.at[from]!, skin.at[to]!, near), n)) as [number, number];
        skin.triangles.push([o, a, inner[i]!], [a, b, inner[j]!], [a, inner[j]!, inner[i]!], [b, p, inner[j]!]);
      }
      skin.triangles.push([middle, inner[i]!, inner[j]!]);
    }
  }
  for (const id of ids.values()) skin.out[id] = unit(skin.out[id]!);
  split(skin, (a, b) => Math.hypot(...sub(skin.at[a]!, skin.at[b]!)) > fine);
  return skin;
}
/** Every edge that is too long (`long`, its two corners') cut in two, over and over, the triangles either side of it alike. */
function split(skin: Skin, long: (a: number, b: number) => boolean) {
  for (let round = 0; round < 7; round++) {
    const halves = new Map<number, number>();
    const half = (a: number, b: number): number | undefined => {
      const key = Math.min(a, b) * 1e6 + Math.max(a, b);
      const had = halves.get(key);
      if (had !== undefined) return had;
      if (!long(a, b)) return undefined;
      skin.out.push(unit(add(skin.out[a]!, skin.out[b]!)));
      skin.edge.push((skin.edge[a]! + skin.edge[b]!) / 2);
      const id = skin.at.push(mix(skin.at[a]!, skin.at[b]!, 0.5)) - 1;
      halves.set(key, id);
      return id;
    };
    skin.triangles = skin.triangles.flatMap(([a, b, c]): [number, number, number][] => {
      const [x, y, z] = [half(a, b), half(b, c), half(c, a)];
      const turned = (p: number, q: number, r: number, pq: number | undefined, qr: number | undefined): [number, number, number][] =>
        pq === undefined ? [[p, q, r]] : qr === undefined ? [[p, pq, r], [pq, q, r]] : Math.hypot(...sub(skin.at[p]!, skin.at[qr]!)) < Math.hypot(...sub(skin.at[pq]!, skin.at[r]!)) ? [[pq, q, qr], [p, pq, qr], [p, qr, r]] : [[pq, q, qr], [p, pq, r], [pq, qr, r]];
      if (x !== undefined && y !== undefined && z !== undefined) return [[a, x, z], [b, y, x], [c, z, y], [x, y, z]];
      if (x !== undefined && z === undefined) return turned(a, b, c, x, y);
      if (y !== undefined) return turned(b, c, a, y, z);
      return z === undefined ? [[a, b, c]] : turned(c, a, b, z, x);
    });
    if (!halves.size) return;
  }
}

/** Soft noise in space, -1 to 1. */
function noise(p: V3, n: number): number {
  const cell = p.map(Math.floor) as unknown as V3;
  const ease = (t: number) => t * t * (3 - 2 * t);
  const [u, v, w] = p.map((x, i) => ease(x - cell[i]!)) as [number, number, number];
  let sum = 0;
  for (let c = 0; c < 8; c++) {
    let h = Math.imul(cell[0] + (c & 1), 374761393) ^ Math.imul(cell[1] + ((c >> 1) & 1), 668265263) ^ Math.imul(cell[2] + (c >> 2), 2246822519) ^ Math.imul(n, 1274126177);
    h = Math.imul(h ^ (h >>> 13), 1103515245);
    sum += (((h ^ (h >>> 16)) >>> 0) / 4294967296) * (c & 1 ? u : 1 - u) * (c & 2 ? v : 1 - v) * (c & 4 ? w : 1 - w);
  }
  return 2 * sum - 1;
}

/** Worn by weather: each corner drawn to the middle of those round it, `rounds` times (a corner of the block goes fastest, an edge next, a side hardly), then uneven. */
function weather(skin: Skin, rounds: number, rough: number, own: number) {
  // (As big as it was, after: what it stands on or against it still touches.)
  const boxOf = () => [0, 1, 2].map((k) => skin.at.reduce<[number, number]>(([a, b], p) => [Math.min(a, p[k]!), Math.max(b, p[k]!)], [Infinity, -Infinity]));
  const whole = boxOf();
  const round = skin.at.map(() => new Set<number>());
  for (const [a, b, c] of skin.triangles) round[a]!.add(b).add(c), round[b]!.add(c).add(a), round[c]!.add(a).add(b);
  for (let k = 0; k < rounds; k++) {
    const was = skin.at;
    skin.at = was.map((p, i) => {
      let sum: V3 = [0, 0, 0];
      for (const j of round[i]!) sum = add(sum, was[j]!);
      return round[i]!.size ? mix(p, mul(sum, 1 / round[i]!.size), 0.6) : p;
    });
  }
  const worn = boxOf();
  skin.at = skin.at.map((p) => p.map((v, k) => whole[k]![0] + ((v - worn[k]![0]) / (worn[k]![1] - worn[k]![0])) * (whole[k]![1] - whole[k]![0])) as unknown as V3);
  const ways = waysOf(skin);
  skin.at = skin.at.map((p, i) => add(p, mul(ways[i]!, rough * (noise(mul(p, 2.6), own) + 0.4 * noise(mul(p, 6.1), own + 1)))));
  skin.out = waysOf(skin);
}
/** Each corner's way out, from the triangles round it. */
function waysOf({ at, triangles }: Skin): V3[] {
  const ways = at.map((): V3 => [0, 0, 0]);
  for (const t of triangles) {
    const n = cross(sub(at[t[1]]!, at[t[0]]!), sub(at[t[2]]!, at[t[0]]!));
    for (const i of t) ways[i] = add(ways[i]!, n);
  }
  return ways.map(unit);
}

// ------------------------------------------------------------------------------------------------ how it breaks

type Random = () => number;
const between = (random: Random, a: number, b: number) => a + (b - a) * random();

/** One solid piece of a rock: its sides; how worn (0: as it broke, its edges' rims alone), how uneven then; its own tone. */
type Piece = Solid & { wear: number; rough: number; rim: number; tone: number };

/**
 * A block as cracks cut it: three pairs of sides, nearly square to one another (`askew`), `size` its halves along x, y and z; then some of its corners and edges
 * broken off, and its broad sides in two, one part at a slant to the other.
 */
function block(random: Random, size: V3, { askew, corners, chips }: Pick<Style, 'askew' | 'corners' | 'chips'>, deep = 1): Solid {
  const least = Math.min(...size);
  const sides: Side[] = [];
  const lean = () => (random() - 0.5) * 2 * askew;
  for (let k = 0; k < 3; k++)
    for (const s of [1, -1]) {
      const n = unit([0, 1, 2].map((i) => (i === k ? s : lean())) as unknown as V3);
      sides.push({ n, d: size[k]! * between(random, 0.9, 1.06) });
    }
  const off = (way: V3, at: V3, depth: number) => {
    const n = unit(way);
    sides.push({ n, d: dot(n, at) - depth });
  };
  const sign = () => (random() < 0.5 ? 1 : -1);
  for (let i = 0; i < corners; i++) {
    const s = [sign(), sign(), sign()];
    off(s.map((v, k) => (v * between(random, 0.55, 1.25) * least) / size[k]!) as unknown as V3, s.map((v, k) => v * size[k]!) as unknown as V3, least * between(random, 0.12, 0.62) * deep);
  }
  for (let i = 0; i < chips; i++) {
    const k = Math.floor(random() * 3);
    const s = [sign(), sign(), sign()];
    off(s.map((v, j) => (j === k ? (random() - 0.5) * 0.5 : v * between(random, 0.45, 1.2))) as unknown as V3, s.map((v, j) => (j === k ? 0 : v * size[j]!)) as unknown as V3, least * between(random, 0.04, 0.22) * deep);
  }
  for (let i = 0; i < 4; i++) {
    const k = Math.floor(random() * 3);
    const s = i ? sign() : 1;
    const tilt = [0, 1, 2].map((j) => (j === (i ? k : 1) ? s : (random() - 0.5) * 0.7)) as unknown as V3;
    off(tilt, [0, 1, 2].map((j) => (j === (i ? k : 1) ? s * size[j]! : 0)) as unknown as V3, least * between(random, 0, 0.1));
  }
  return { sides, up: [0, 1, 0] };
}
/** Sides turned round a way, then moved. */
const turned = <S extends Solid>(solid: S, axis: V3, a: number): S => ({ ...solid, sides: solid.sides.map(({ n, d }) => ({ n: spun(n, axis, a), d })), up: spun(solid.up, axis, a) });
const moved = <S extends Solid>(solid: S, to: V3): S => ({ ...solid, sides: solid.sides.map(({ n, d }) => ({ n, d: d + dot(n, to) })) });
/** A block laid: leaning a little any way, turned about the up way, its middle there. */
function laid(random: Random, sides: Solid, lean: number, at: V3): Solid {
  const way: V3 = [Math.cos(random() * 6.283), 0, Math.sin(random() * 6.283)];
  return moved(turned(turned(sides, [0, 1, 0], random() * 6.283), unit(way), lean * (random() - 0.5) * 2), at);
}

/** A block in its beds: piled on one another, each a little wider or narrower than the next, its own corners broken. */
function bedded(random: Random, size: V3, style: Style, wear: number, thick = style.bed): Piece[] {
  const whole = block(random, size, { ...style, chips: 1 });
  const out: Piece[] = [];
  let y = -size[1];
  while (y < size[1] - 0.02) {
    const top = Math.min(size[1], y + thick * between(random, 0.65, 1.45));
    const high = size[1] - top < 0.4 * thick ? size[1] : top;
    const [x, z] = [(random() - 0.5) * 0.06, (random() - 0.5) * 0.06];
    const k = between(random, 0.88, 1.04);
    const own = whole.sides.filter((s) => Math.abs(s.n[1]) < 0.8).map((s): Side => ({ n: s.n, d: s.d * k + s.n[0] * x + s.n[2] * z }));
    for (let i = 0; i < 4; i++) {
      const a = random() * 6.283;
      const n = unit([Math.cos(a), (random() - 0.5) * 0.7, Math.sin(a)]);
      own.push({ n, d: dot(n, [Math.sign(n[0]) * size[0], (y + high) / 2, Math.sign(n[2]) * size[2]]) - between(random, 0.05, 0.3) * size[2] });
    }
    own.push({ n: [0, 1, 0], d: high }, { n: [0, -1, 0], d: -y + 0.01 });
    out.push({ sides: own, up: [0, 1, 0], wear, rough: wear ? style.rough * 0.5 : 0, rim: Math.min(style.rim, 0.3 * (high - y)), tone: between(random, 0.95, 1.05) });
    y = high;
  }
  return out;
}
/** A basalt column: five or six sides, `long` its half length along y. */
function column(random: Random, r: number, long: number, at: V3 = [0, 0, 0]): Solid {
  const many = random() < 0.35 ? 5 : 6;
  const from = random();
  const sides = Array.from({ length: many }, (_, i): Side => {
    const a = ((i + from + (random() - 0.5) * 0.28) / many) * 2 * Math.PI;
    return { n: [Math.cos(a), 0, Math.sin(a)], d: r * between(random, 0.9, 1.08) };
  });
  for (const s of [1, -1]) sides.push({ n: unit([(random() - 0.5) * 0.3, s, (random() - 0.5) * 0.3]), d: long });
  for (let i = 0; i < 3; i++) {
    const a = random() * 6.283;
    const n = unit([Math.cos(a), between(random, 0.5, 1.6), Math.sin(a)]);
    sides.push({ n, d: dot(n, [Math.cos(a) * r, long, Math.sin(a) * r]) - r * between(random, 0.08, 0.4) });
  }
  return moved({ sides, up: [0, 1, 0] }, at);
}
const whole = (solid: Solid, style: Style, wear: number, tone = 1): Piece => ({ ...solid, wear, rough: wear ? style.rough : 0, rim: style.rim, tone });

/** A form's pieces, in a bedrock of that style. Longest along x, its middle near the ground's own level: how deep it lies is its own. */
function piecesOf(rock: Rock, form: Form, random: Random): Piece[] {
  const style = STYLES[rock];
  const { wide, thick, wear } = style;
  const long = 0.56;
  const [w, t] = [long * wide * between(random, 0.9, 1.1), long * thick * between(random, 0.9, 1.12)];
  // (In its beds where it has some, a ledge each; worn, one boulder: its beds are painted on it, paint.ts.)
  const bedsIn = (size: V3, lean: number, at: V3): Piece[] => {
    const way: V3 = unit([random() - 0.5, 0, random() - 0.5]);
    const [a, b] = [random() * 6.283, lean * (random() - 0.5) * 2];
    return (style.bed ? bedded(random, size, style, 0) : [whole(block(random, size, style), style, 0)]).map((p) => moved(turned(turned(p, [0, 1, 0], a), way, b), at));
  };
  const boulder = (size: V3, lean: number, at: V3, tone = 1) => whole(laid(random, block(random, size, style, 1.4), lean, at), style, wear, tone);
  switch (form) {
    // A boulder; one standing on its end; one lying long and low, most of it in the ground; a great one and a small one against it.
    case 'rock':
      return [boulder([long, rock === 'slate' ? 0.24 : Math.max(t, 0.3), w], 0.3, [0, 0.15, 0])];
    case 'rock2':
      // (On its end: its beds upright.)
      return [whole(moved(turned(turned(block(random, [0.54, rock === 'slate' ? 0.14 : rock === 'sandstone' ? 0.27 : 0.36, 0.4 * between(random, 0.9, 1.1)], style, 1.4), [0, 0, 1], between(random, 1.2, 1.5)), [0, 1, 0], random() * 6.283), [0, 0.28, 0]), style, wear)];
    case 'rock3':
      return [boulder([0.72, 0.25, 0.46], 0.16, [0, 0.07, 0])];
    case 'rock4':
      return [
        boulder([0.44, rock === 'slate' ? 0.22 : 0.34, 0.38], 0.35, [-0.16, 0.15, 0]),
        boulder([0.24, rock === 'slate' ? 0.1 : 0.17, 0.2], 0.6, [0.42, 0.08, 0.14 * (random() < 0.5 ? 1 : -1)], 0.96),
      ];
    // A block as it broke; a slab lying at a slant; a few tumbled together; the bedrock itself showing.
    case 'rock5':
      if (rock === 'basalt') return [whole(laid(random, turned(column(random, 0.32, 0.54), [0, 0, 1], 1.45), 0.2, [0, 0.2, 0]), style, 0)];
      return rock === 'quartz' ? [whole(laid(random, splinter(random, [0.5, 0.42, 0.4]), 0.5, [0, 0.16, 0]), style, 0)] : bedsIn([long, Math.max(t, 0.28), w], 0.3, [0, 0.17, 0]);
    case 'rock6':
      return rock === 'slate' ? bedsIn([0.62, 0.12, 0.42], 0.5, [0, 0.1, 0]) : [whole(laid(random, block(random, [0.62, 0.15, 0.44], style), 0.42, [0, 0.12, 0]), style, 0)];
    case 'rock7':
      return ([[0.36, 0.26, 0.28, -0.22, 0.14, 0.06], [0.24, 0.2, 0.2, 0.34, 0.1, 0.16], [0.2, 0.12, 0.16, 0.2, 0.07, -0.36]] as const).map(([a, b, c, x, y, z]) =>
        whole(laid(random, rock === 'quartz' ? splinter(random, [a, b, c]) : rock === 'basalt' ? turned(column(random, 0.85 * b, a), [0, 0, 1], between(random, 1.2, 1.7)) : block(random, [a, rock === 'slate' ? b * 0.45 : b, c], style), 0.7, [x, y, z]), style, 0, between(random, 0.93, 1.05)),
      );
    case 'rock8':
      return bedrock(rock, style, random);
    default: {
      // Stones: a few, the biggest first, worn or broken.
      const broken = form === 'stone2';
      return ([[0, 0, 0.3], [0.44, 0.2, 0.17], [-0.32, 0.38, 0.13], [0.1, -0.44, 0.1]] as const).map(([x, z, r]) =>
        whole(laid(random, block(random, [r, r * between(random, rock === 'slate' ? 0.25 : 0.5, rock === 'slate' ? 0.4 : 0.72), r * wide], { ...style, chips: 2, corners: 4 }, 1.3), 0.5, [x, r * 0.2, z]), { ...style, rough: style.rough * r * 2, rim: style.rim * 0.5 }, broken ? 0 : Math.min(4, wear), between(random, 0.88, 1.1)),
      );
    }
  }
}
/** Rock that splinters: no pair of sides alike, a dozen flat ones any way. */
function splinter(random: Random, size: V3): Solid {
  const sides = Array.from({ length: 13 }, (_, i): Side => {
    const up = 1 - (2 * (i + 0.5)) / 13;
    const a = i * 2.4 + (random() - 0.5) * 0.9;
    const flat = Math.sqrt(1 - up * up);
    const n = unit([Math.cos(a) * flat + (random() - 0.5) * 0.3, up, Math.sin(a) * flat + (random() - 0.5) * 0.3]);
    return { n, d: Math.hypot(n[0] * size[0], n[1] * size[1], n[2] * size[2]) * between(random, 0.72, 1) };
  });
  return { sides, up: unit([random() - 0.5, random(), random() - 0.5]) };
}
/** The bedrock where it shows: granite in round heaped blocks, basalt in columns, sandstone in ledges, limestone in blocks with gaps between, slate on its edge, quartz in spires. */
function bedrock(rock: Rock, style: Style, random: Random): Piece[] {
  if (rock === 'granite') {
    // (A tor: blocks still in their places, their cracks opened by weather, one gone from the top.)
    const [turn, lean] = [random() * 6.283, between(random, 0.02, 0.09)];
    const [split, high] = [between(random, -0.12, 0.12), between(random, 0.24, 0.32)];
    return ([[split - 0.36, 0, 0.35, 0.4, high], [split + 0.33, 0.03, 0.32, 0.36, high - 0.05], [split - 0.16, high + 0.09, 0.38, 0.34, 0.2]] as const).map(([x, y, a, c, b], i) =>
      whole(turned(turned(moved(block(random, [a, b, c], { ...style, askew: 0.07 }, 0.8), [x, y, i === 2 ? 0.03 : 0]), [0, 0, 1], lean), [0, 1, 0], turn), style, 3, between(random, 0.96, 1.05)),
    );
  }
  if (rock === 'basalt') {
    const [a, lean] = [random() * 6.283, between(random, 0.05, 0.22)];
    return ([[0, 0], [1, 0], [-1, 0], [0.5, 0.87], [-0.5, 0.87], [0.5, -0.87], [-0.5, -0.87], [1.5, 0.87]] as const).map(([x, z]) =>
      whole(turned(column(random, 0.172, between(random, 0.3, 0.86), [x * 0.35, -0.05, z * 0.35]), [Math.cos(a), 0, Math.sin(a)], lean), style, 0, between(random, 0.94, 1.05)),
    );
  }
  if (rock === 'slate') {
    const [lean, turn] = [between(random, 0.25, 0.5), random() * 6.283];
    return Array.from({ length: 9 }, (_, i) => {
      const x = (i - 4) * 0.115 + (random() - 0.5) * 0.02;
      const plate: Solid = { ...block(random, [0.055 + 0.015 * random(), between(random, 0.34, 0.7) * (1 - 0.05 * Math.abs(i - 4)), between(random, 0.26, 0.44)], { ...style, askew: 0.05, chips: 2 }, 1.5), up: [1, 0, 0] };
      return whole(turned(moved(turned(plate, [0, 0, 1], lean), [x, 0.02, (random() - 0.5) * 0.1]), [0, 1, 0], turn), style, 0, between(random, 0.9, 1.08));
    });
  }
  if (rock === 'quartz')
    return ([[0, 0, 0.62, 0.22], [0.26, 0.12, 0.42, 0.18], [-0.26, 0.08, 0.48, 0.2], [0.06, -0.26, 0.34, 0.2], [-0.2, -0.22, 0.24, 0.16]] as const).map(([x, z, tall, r]) =>
      whole(moved(turned(splinter(random, [r, tall, r]), unit([z + 0.01, 0, -x]), between(random, 0.1, 0.45)), [x, 0.02, z]), style, 0, between(random, 0.94, 1.06)),
    );
  if (rock === 'limestone')
    return ([[-0.36, -0.2, 0.3, 0.2], [0.3, -0.26, 0.32, 0.24], [-0.3, 0.3, 0.34, 0.22], [0.36, 0.26, 0.26, 0.2]] as const).map(([x, z, a, b]) =>
      whole(moved(turned(block(random, [a, between(random, 0.16, 0.3), b], { ...style, askew: 0.08 }, 0.9), [0, 1, 0], (random() - 0.5) * 0.25), [x, 0.03, z]), style, 4, between(random, 0.95, 1.05)),
    );
  // Sandstone: ledges, each bed set back from the one under it or jutting over it.
  const lean = between(random, 0.04, 0.14);
  return bedded(random, [0.62, 0.36, 0.46], style, 0, 0.15).map((p) => moved(turned(p, [0, 0, 1], lean), [0, 0.2, 0]));
}

// ------------------------------------------------------------------------------------------------ the light left in it

/** Ways over half a sphere, as many as light comes from (the more the nearer its middle: a face's own share of each). */
const RAYS: readonly V3[] = Array.from({ length: 40 }, (_, i) => {
  const r = Math.sqrt((i + 0.5) / 40);
  const a = i * 2.399963;
  return [r * Math.cos(a), Math.sqrt(1 - r * r), r * Math.sin(a)];
});
/** How much light is left at a place of a rock, its way out n: what its ground and its other pieces near by hide of it, 0 to 1. */
function leftAt(p: V3, n: V3, others: readonly (readonly Side[])[]): number {
  const u = unit(cross(n, Math.abs(n[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]));
  const v = cross(n, u);
  let sum = 0;
  for (const [x, y, z] of RAYS) {
    const way = add(add(mul(u, x), mul(n, y)), mul(v, z));
    let far = way[1] < -1e-3 ? Math.max(0, p[1] / -way[1]) : Infinity;
    for (const sides of others) {
      let [into, out] = [0, Infinity];
      for (const s of sides) {
        const [k, over] = [dot(s.n, way), s.d - dot(s.n, p)];
        if (Math.abs(k) < 1e-9) {
          if (over < 0) out = -1;
        } else if (k > 0) out = Math.min(out, over / k);
        else into = Math.max(into, over / k);
      }
      if (out > into + 1e-4) far = Math.min(far, into);
    }
    sum += far === Infinity ? 1 : 1 - Math.exp(-far / 0.3);
  }
  return sum / RAYS.length;
}

// ------------------------------------------------------------------------------------------------ the whole of it

/** Numbers a corner: its place, its way out, then three of its own (below). */
export const CORNER = 9;
/** A mesh: its corners, CORNER numbers each; its triangles, three corners' each; a rock's shape as whoever walks meets it. */
export type Mesh = { corners: Float32Array; triangles: Uint16Array; shape?: RockShape };
/**
 * What whoever walks meets of a rock (camera/rockSolids.ts), in its own frame: each of its pieces' outline seen from above, the points of it with their heights,
 * and its highest point; how high its top is over each place of a grid SHAPE_SIDE square, over its ball's width (`half` either way; under 0: none of it there).
 */
export type RockShape = { pieces: { outline: Float32Array; peak: Float32Array }[]; heights: Float32Array; half: number };
export const SHAPE_SIDE = 32;
/** How much of its tint's fraction says where a corner lies across its rock's beds: from -1 to 1 of the model's size. */
export const BED = 0.4;
/**
 * A world's rock of a form, in its bedrock. Its corners' numbers: place, way out; `tint` (the whole number things.ts knows a rock by) and, in
 * its fraction, where the corner lies across its beds (`bedOf`); how light it is there (what is left of the light in its hollows and at its foot, its piece's own
 * tone); how much of an edge it is. Its foot at y 0, what is deeper than
 * SUNK left out; over its ground it fills its form's ball (BALLS) whatever its bedrock.
 */
export function rockMesh(rock: Rock, form: Form, seed: number, tint: number): Mesh {
  const k = FORMS.indexOf(form);
  const random = seededRandom(seed, 2300 + k);
  const pieces = piecesOf(rock, form, random);
  const stones = k >= FORMS.length - STONES.length;
  const skins = pieces.map((p, i) => {
    const faces = joined(solid([...p.sides, { n: [0, -1, 0], d: SUNK + 0.12 }]), 0.35 * p.rim + 0.008);
    const skin = skinOf(faces, p.wear ? 0 : p.rim, p.wear ? (stones ? 0.15 : 0.165) : 0.5);
    if (p.wear) weather(skin, p.wear, p.rough, 31 * k + i);
    else
      // (Its edges drawn in a little, unevenly, and its sides never quite flat: as broken rock is.)
      skin.at = skin.at.map((q, j) => {
        const e = skin.edge[j]!;
        const own = noise(mul(q, 4.3), 31 * k + i);
        skin.out[j] = unit(add(skin.out[j]!, mul([noise(mul(q, 2.3), 7), noise(mul(q, 2.3), 8), noise(mul(q, 2.3), 9)], 0.1)));
        return sub(q, mul(skin.out[j]!, p.rim * e * e * (0.36 + 0.26 * own)));
      });
    return skin;
  });
  const { scale, from } = fitted(skins, BALLS[form]);
  const solids = pieces.map((p) => p.sides.map(({ n, d }): Side => ({ n, d: (d - dot(n, from)) * scale * (p.wear ? 0.97 : 1) })));
  const [corners, triangles]: [number[], number[]] = [[], []];
  const starts: number[] = [];
  skins.forEach((skin, i) => {
    starts.push(corners.length / CORNER);
    const others = solids.filter((_, j) => j !== i);
    skin.at = skin.at.map((p) => mul(sub(p, from), scale));
    const light: number[] = [];
    const lit = (j: number) => {
      const [p, n] = [skin.at[j]!, skin.out[j]!];
      return (light[j] ??= (p[1] < -SUNK ? 0.5 : 0.56 + 0.46 * smooth(0.25, 0.95, leftAt(add(p, mul(n, 0.012)), n, others))) * pieces[i]!.tone);
    };
    // (Finer where the light goes quickly, under a ledge or against another block: or its shade would run along whole triangles.)
    split(skin, (a, b) => Math.abs(lit(a) - lit(b)) > 0.15 && Math.hypot(...sub(skin.at[a]!, skin.at[b]!)) > (pieces.length > 6 ? 0.3 : pieces.length > 3 ? 0.2 : 0.1));
    const at = skin.at;
    const told = new Map<number, number>();
    for (const t of skin.triangles) {
      if (t.every((j) => at[j]![1] < -SUNK)) continue;
      for (const j of t) {
        let k = told.get(j);
        if (k === undefined) {
          told.set(j, (k = corners.length / CORNER));
          corners.push(...at[j]!, ...skin.out[j]!, tint + BED * Math.max(-1, Math.min(1, dot(pieces[i]!.up, at[j]!))), lit(j), skin.edge[j]! * (pieces[i]!.wear ? 0.35 : 1));
        }
        triangles.push(k);
      }
    }
  });
  // (Corners made after it was fitted, between one over its ground and one under it, may stand out of its ball by a little, near the ground: it is made as much
  // narrower as they need, its heights as they are.)
  const { high, radius } = BALLS[form];
  let narrow = 1;
  for (let i = 0; i < corners.length; i += CORNER) {
    const [x, y, z] = [corners[i]!, Math.max(0, corners[i + 1]!), corners[i + 2]!];
    if (corners[i + 1]! > -0.01 && Math.hypot(x, y - high, z) > radius) narrow = Math.min(narrow, Math.sqrt(Math.max(0, radius * radius - (y - high) ** 2)) / Math.hypot(x, z));
  }
  if (narrow < 1)
    for (let i = 0; i < corners.length; i += CORNER) {
      corners[i] = corners[i]! * narrow;
      corners[i + 2] = corners[i + 2]! * narrow;
    }
  return { corners: new Float32Array(corners), triangles: new Uint16Array(triangles), shape: shapeOf(corners, triangles, starts, radius) };
}
/** A rock's shape as whoever walks meets it (RockShape), from its corners, its triangles and where each piece's corners begin. */
function shapeOf(corners: readonly number[], triangles: readonly number[], starts: readonly number[], half: number): RockShape {
  const n = corners.length / CORNER;
  const at = (i: number): V3 => [corners[i * CORNER]!, corners[i * CORNER + 1]!, corners[i * CORNER + 2]!];
  const pieces = starts.map((first, k) => {
    const all = Array.from({ length: (starts[k + 1] ?? n) - first }, (_, j) => first + j).filter((i) => at(i)[1] > -0.005);
    // (Its hull seen from above: Andrew's monotone chain.)
    const sorted = [...all].sort((a, b) => at(a)[0] - at(b)[0] || at(a)[2] - at(b)[2]);
    const turn = (o: number, a: number, b: number) => (at(a)[0] - at(o)[0]) * (at(b)[2] - at(o)[2]) - (at(a)[2] - at(o)[2]) * (at(b)[0] - at(o)[0]);
    const chain = (list: number[]) => {
      const out: number[] = [];
      for (const p of list) {
        while (out.length >= 2 && turn(out[out.length - 2]!, out[out.length - 1]!, p) <= 0) out.pop();
        out.push(p);
      }
      return out.slice(0, -1);
    };
    const hull = [...chain(sorted), ...chain([...sorted].reverse())];
    const peak = all.reduce((best, i) => (at(i)[1] > at(best)[1] ? i : best), all[0]!);
    return { outline: Float32Array.from(hull.flatMap(at)), peak: Float32Array.from(at(peak)) };
  });
  // (How high its top is over each place: each triangle laid on the grid seen from above, the highest kept; each corner too, for those that cover no cell's middle.)
  const heights = new Float32Array(SHAPE_SIDE * SHAPE_SIDE).fill(-1);
  const cell = (2 * half) / SHAPE_SIDE;
  const of = (v: number) => (v + half) / cell - 0.5;
  const keep = (i: number, j: number, y: number) => {
    if (i >= 0 && j >= 0 && i < SHAPE_SIDE && j < SHAPE_SIDE && y > heights[j * SHAPE_SIDE + i]!) heights[j * SHAPE_SIDE + i] = y;
  };
  for (let i = 0; i < n; i++) if (at(i)[1] > 0) keep(Math.round(of(at(i)[0])), Math.round(of(at(i)[2])), at(i)[1]);
  for (let t = 0; t < triangles.length; t += 3) {
    const [a, b, c] = [at(triangles[t]!), at(triangles[t + 1]!), at(triangles[t + 2]!)];
    if (Math.max(a[1], b[1], c[1]) <= 0) continue;
    const [ax, az, bx, bz, cx, cz] = [of(a[0]), of(a[2]), of(b[0]), of(b[2]), of(c[0]), of(c[2])];
    const det = (bz - cz) * (ax - cx) + (cx - bx) * (az - cz);
    if (Math.abs(det) < 1e-9) continue;
    for (let j = Math.ceil(Math.min(az, bz, cz)); j <= Math.floor(Math.max(az, bz, cz)); j++)
      for (let i = Math.ceil(Math.min(ax, bx, cx)); i <= Math.floor(Math.max(ax, bx, cx)); i++) {
        const u = ((bz - cz) * (i - cx) + (cx - bx) * (j - cz)) / det;
        const v = ((cz - az) * (i - cx) + (ax - cx) * (j - cz)) / det;
        if (u >= -1e-6 && v >= -1e-6 && u + v <= 1 + 1e-6) keep(i, j, u * a[1] + v * b[1] + (1 - u - v) * c[1]);
      }
  }
  return { pieces, heights, half };
}
/** How much bigger and from where a rock is to be taken so that what of it is over its ground just fills its ball, its middle over its foot (what is under it is never seen). */
function fitted(skins: readonly Skin[], { high, radius }: { high: number; radius: number }): { scale: number; from: V3 } {
  const all = skins.flatMap((s) => s.at).filter((p) => p[1] > -0.005).map((p): V3 => [p[0], Math.max(0, p[1]), p[2]]);
  const [x, z] = [0, 2].map((k) => (Math.min(...all.map((p) => p[k]!)) + Math.max(...all.map((p) => p[k]!))) / 2) as [number, number];
  const from: V3 = [x, 0, z];
  const most = (s: number) => Math.max(...all.map((p) => Math.hypot((p[0] - x) * s, p[1] * s - high, (p[2] - z) * s)));
  let [low, top] = [0.05, 8];
  for (let i = 0; i < 50; i++) {
    const s = (low + top) / 2;
    if (most(s) > radius) top = s;
    else low = s;
  }
  return { scale: low, from };
}

/** A rock in as few faces as its outline takes, for the sun's far shadows: the flat sides that just hold it, from some ways round it. */
export function roughMesh({ corners: full }: Mesh): Mesh {
  const ways = Array.from({ length: 16 }, (_, i): V3 => {
    const up = 1 - (2 * (i + 0.5)) / 16;
    const a = i * 2.399963;
    const flat = Math.sqrt(1 - up * up);
    return [Math.cos(a) * flat, up, Math.sin(a) * flat];
  });
  const most = ways.map((n) => {
    let d = -Infinity;
    for (let i = 0; i < full.length; i += CORNER) d = Math.max(d, n[0] * full[i]! + n[1] * full[i + 1]! + n[2] * full[i + 2]!);
    return { n, d: 0.97 * d };
  });
  const out: number[] = [];
  for (const { n, loop } of joined(solid(most), 0.05)) for (let i = 1; i + 1 < loop.length; i++) for (const p of [loop[0]!, loop[i]!, loop[i + 1]!]) out.push(...p, ...n, full[6]!, 1, 0);
  return { corners: new Float32Array(out), triangles: Uint16Array.from({ length: out.length / CORNER }, (_, i) => i) };
}

/** All a world's rocks: each of its forms, and those that throw far shadows in few faces. */
export type Quarried = { full: Record<Form, Mesh>; rough: Partial<Record<Form, Mesh>> };
export function rocksOf(rock: Rock, seed: number, tint: number): Quarried {
  const full = Object.fromEntries(FORMS.map((form) => [form, rockMesh(rock, form, seed, tint)])) as Quarried['full'];
  return { full, rough: Object.fromEntries([...WORN, ...BROKEN].map((form) => [form, roughMesh(full[form])])) };
}
