// Play in 3D's forest (the owner's request, 2026-12-10): the trees of ../trees/ standing where land.ts and far.ts put the trial's firs and leafy
// trees, in the trial's own light (its sun and sky, its shadow maps, its clouds, its air), each at the level its distance asks for: in full near,
// its middle level further, its impostor beyond, faded into each other by a dither (glTrees.ts `levelsAt`), and the far woods' trees as impostors.
// The impostors' pictures baked once the trees are grown, one layer each of two texture arrays. Until then the old trees stand.
import { growTree } from '../trees/grow.ts';
import { FADE_OVER, FRAMES, LEVEL_AT, SHOWN_GLSL, TREE_GLSL, TREE_SOURCES, bakeImpostor, impostorGlsl, levelsAt } from '../trees/glTrees.ts';
import { STRIDE, TREE_NAMES, VARIANTS, type Tree, type TreeName } from '../trees/make.ts';
import { CORNER_GLSL, OPEN_GLSL, ROUND_GLSL } from './glsl.ts';
import { THING, clear, inKawoosh } from './land.ts';
import type { Kind } from './things.ts';
import { TURF_GLSL } from './turf.ts';

type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation> };
type V3 = readonly [number, number, number];

/** The trial's kinds the forest's trees stand for. */
export const TREE_KINDS: readonly Kind[] = ['fir', 'fir2', 'tree', 'tree2'];
/** Every tree the forest has: each of TREE_NAMES in its shapes (make.ts VARIANTS), in this order (their impostors' layers). */
export const POOL: readonly { name: TreeName; variant: number }[] = TREE_NAMES.flatMap((name) => Array.from({ length: VARIANTS }, (_, variant) => ({ name, variant })));
/** Which tree of the pool a number is. */
export const nameOf = (tree: number): TreeName => POOL[tree]!.name;
/** The impostors' pictures, px square: smaller than the model viewer's, for twelve trees' room on the card. */
const FRAME_PX = 96;
/** Each placed tree: where its foot is, how big (times its own size), its turn, how light (as land.ts THING), which tree (of POOL), spare. */
export const PLANT = 8;
/** How wide each tree's trunk is at its foot, m (times its size): what whoever walks bumps into. */
export const TRUNK: Record<TreeName, number> = { spruce: 0.31, oak: 0.5, beech: 0.4, birch: 0.22 };
/** How far each tree's crown reaches round its trunk, m (times its size; make.ts's trees, test/forest.test.ts). */
export const CROWN: Record<TreeName, number> = { spruce: 4.2, oak: 6.5, beech: 5.5, birch: 3.8 };
/** Two trees' crowns may overlap by so much of their reach, no more: the trial's woods are laid for slim trees, the forest's are broad. */
const APART = 0.7;
/** Where the far woods' trees come in, m from whoever walks: before it the pieces' own stand (as the old far trees did). */
const FAR_IN = [225, 262] as const;

const hash = (x: number, z: number) => {
  let h = Math.imul(Math.round(x * 16), 374761393) ^ Math.imul(Math.round(z * 16), 668265263);
  h = Math.imul(h ^ (h >>> 13), 1103515245);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967296;
};
/** Which tree stands for a thing of the trial's at a place: the firs spruces; the leafy ones oaks and beeches, or beeches and birches. */
export function speciesFor(kind: Kind | 'broadleaf', x: number, z: number): TreeName {
  if (kind === 'fir' || kind === 'fir2') return 'spruce';
  const k = hash(x, z);
  if (kind === 'tree') return k < 0.55 ? 'oak' : 'beech';
  if (kind === 'tree2') return k < 0.5 ? 'birch' : 'beech';
  return k < 0.36 ? 'oak' : k < 0.7 ? 'beech' : 'birch';
}
/** The same, and which of its shapes: its number in POOL. */
export function treeFor(kind: Kind | 'broadleaf', x: number, z: number): number {
  const variant = Math.min(VARIANTS - 1, Math.floor(hash(z + 0.37, x - 1.9) * VARIANTS));
  return TREE_NAMES.indexOf(speciesFor(kind, x, z)) * VARIANTS + variant;
}
/** How big, times its own size, from the trial's size for it (its kind's height times 0.55 to 1.35): 0.75 to 1.2. */
export function scaleFor(size: number, base: number): number {
  const k = Math.min(1, Math.max(0, (size / base - 0.55) / 0.8));
  return 0.75 + 0.45 * k;
}
const BASE: Partial<Record<Kind, number>> = { fir: 8, fir2: 8, tree: 6.5, tree2: 6.5 };

/**
 * A piece's trees, from its things (land.ts): PLANT numbers each. Thinned: a tree whose crown would grow too far into one already kept, or over
 * the gate's clearing or in front of it (where the kawoosh comes out, and 2 m more), is left out (the biggest kept first).
 */
export function plantedOf(things: Record<Kind, Float32Array>): Float32Array {
  const all: { x: number; y: number; z: number; scale: number; turn: number; light: number; tree: number }[] = [];
  for (const kind of TREE_KINDS) {
    const l = things[kind];
    for (let i = 0; i < l.length; i += THING) all.push({ x: l[i]!, y: l[i + 1]!, z: l[i + 2]!, scale: scaleFor(l[i + 3]!, BASE[kind]!), turn: l[i + 4]!, light: l[i + 5]!, tree: treeFor(kind, l[i + 4]! * 1000, l[i + 5]! * 1000) });
  }
  const reach = (t: (typeof all)[number]) => CROWN[nameOf(t.tree)] * t.scale;
  all.sort((a, b) => reach(b) - reach(a) || a.x - b.x || a.z - b.z);
  const kept: typeof all = [];
  for (const t of all)
    if (clear(t.x, t.z, reach(t) * 0.5) && !inKawoosh(t.x, t.z, reach(t)) && kept.every((k) => Math.hypot(k.x - t.x, k.z - t.z) > APART * (reach(k) + reach(t)))) kept.push(t);
  return new Float32Array(kept.flatMap((t) => [t.x, t.y, t.z, t.scale, t.turn, t.light, t.tree, 0]));
}
/** A far tile's trees (far.ts treesOf: a fir's turn is 100 more). */
export function farPlantedOf(trees: Float32Array): Float32Array {
  const out = new Float32Array((trees.length / THING) * PLANT);
  for (let i = 0, o = 0; i < trees.length; i += THING, o += PLANT) {
    const fir = trees[i + 4]! >= 50;
    out.set([trees[i]!, trees[i + 1]!, trees[i + 2]!, scaleFor(trees[i + 3]!, fir ? 8.5 : 7), trees[i + 4]! - (fir ? 100 : 0), trees[i + 5]!, treeFor(fir ? 'fir' : 'broadleaf', trees[i + 4]! * 1000, trees[i + 5]! * 1000), 0], o);
  }
  return out;
}

const HEAD = `#version 300 es
precision highp float;
precision highp int;
uniform mat4 u_see;`;
/** Turned round the up way as the trial's things are, radians. */
const SPIN = `vec3 spin(vec3 v, float a) { float c = cos(a), s = sin(a); return vec3(v.x * c - v.z * s, v.y, v.x * s + v.z * c); }`;
/** The forest's light, after the trial's things' (glTrial.ts): the sky's in the shade, darker inside the crown; the sun's where it reaches, wrapped
 * softly round the crowns and the trunks; sunlit leaves warmer and yellower, the sun through them from behind; the sunlit ground under them. */
const LIT = `
uniform vec3 u_direct;
uniform vec3 u_ambient;
uniform vec3 u_grass;
uniform vec4 u_wash;
vec3 litTree(vec3 col, vec3 n, float foliage, float ao, vec3 way, float open_) {
  float facing = dot(n, u_sunTo);
  float d = foliage > 0.5 ? smoothstep(-0.25, 0.75, facing) : smoothstep(-0.05, 0.6, facing);
  float boost = min(1.5, 0.8 / max(u_sunTo.y, 0.4));
  vec3 light = u_ambient * (0.9 + 0.16 * n.y) * mix(0.5, 1.0, ao) + u_direct * d * open_ * boost * mix(0.75, 1.0, ao);
  vec3 c = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3(1.12, 1.14, 0.7) + col * u_direct * vec3(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  float through = max(dot(way, u_sunTo), 0.0);
  c += col * u_direct * open_ * foliage * 0.45 * through * through * through * vec3(1.05, 1.1, 0.6);
  c += col * u_direct * u_grass * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  float lum = dot(c, vec3(0.3, 0.59, 0.11));
  return max(mix(vec3(lum), c, 1.1), 0.0);
}
vec3 aired(vec3 c, vec4 air, vec4 shine) {
  c = mix(c, u_wash.rgb, u_wash.a * 0.6);
  c = mix(c, air.rgb, air.a);
  return 1.0 - (1.0 - min(c, vec3(1.0))) * (1.0 - shine.rgb);
}`;

/** A tree in full or at its middle level, many at once: its corners (glTrees.ts's layout), then each one's place, how big, turn, light and share of the dither. */
const meshVs = (depth: boolean) => `${HEAD}
layout(location = 0) in vec3 a_at;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec3 a_colour;
layout(location = 3) in vec3 a_mat;
layout(location = 4) in vec4 a_place;
layout(location = 5) in vec4 a_how;
uniform vec3 u_eyeAt;
uniform float u_tall;
out vec3 v_local; out vec3 v_normal; out vec3 v_colour; flat out int v_mat; out vec2 v_uv; flat out vec4 v_how; out vec3 v_at;
${depth ? '' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
${SPIN}
void main() {
  v_local = a_at; v_normal = a_normal; v_colour = a_colour; v_mat = int(a_mat.x + 0.5); v_uv = a_mat.yz; v_how = a_how;
  vec3 at = spin(a_at, a_how.x) * a_place.w * u_tall + a_place.xyz;
  v_at = at;
${depth ? '' : '  round_(at);'}
  gl_Position = u_see * vec4(at, 1.0);
}`;
const meshFs = (depth: boolean) => `${HEAD}
in vec3 v_local; in vec3 v_normal; in vec3 v_colour; flat in int v_mat; in vec2 v_uv; flat in vec4 v_how; in vec3 v_at;
${depth ? '' : 'in vec4 v_air;\nin vec4 v_shine;\nuniform vec3 u_sunTo;\nuniform vec3 u_eyeAt;'}
${depth ? '' : OPEN_GLSL}
${SHOWN_GLSL}
${TREE_GLSL}
${SPIN}
${depth ? '' : LIT}
out vec4 o;
void main() {
  if (cut(v_mat, v_uv)) discard;
${
  depth
    ? '  o = vec4(0.0);\n}'
    : `  if (!shownBy(v_how.zw)) discard;
  vec3 n = normalize(v_normal);
  float foliage;
  vec3 col = painted(v_mat, v_uv, v_local, v_colour, spin(u_sunTo, -v_how.x), n, foliage) * v_how.y;
  float ao = crownShade(v_local, foliage);
  vec3 world = normalize(spin(n, v_how.x));
  vec3 way = normalize(v_at - u_eyeAt);
  float open_ = openAt(v_at, world) * v_shine.w;
  o = vec4(aired(litTree(col, world, foliage, ao, way, open_), v_air, v_shine), 1.0);
}`
}`;

/** A tree's impostor, many at once, any of the four: a square turned to the eye (to the sun, for the shadows), its pictures read from the arrays. */
const impostorVs = (depth: boolean) => `${HEAD}
layout(location = 0) in vec2 a_corner;
layout(location = 4) in vec4 a_place;
layout(location = 5) in vec4 a_how;
// Each tree's sphere in its own frame: its middle, its radius, m.
uniform vec4 u_spheres[${POOL.length}];
uniform vec3 u_eyeAt;
uniform vec3 u_whoAt;
uniform float u_tall;
// 1: the far woods' trees (coming in past ${FAR_IN[0]} m from whoever walks); 0: the pieces' (past their middle level).
uniform float u_far;
uniform float u_toSun;
out vec3 v_p; out vec3 v_centre; flat out vec4 v_how; flat out float v_radius; flat out vec3 v_toward;
${depth ? 'uniform vec3 u_sunTo;' : TURF_GLSL + ROUND_GLSL + CORNER_GLSL}
${SPIN}
void main() {
  vec4 sphere = u_spheres[int(a_how.z + 0.5)];
  float s = a_place.w * u_tall;
  vec3 centre = a_place.xyz + spin(sphere.xyz, a_how.x) * s;
  float r = sphere.w * s;
  vec3 toward = u_toSun > 0.5 ? u_sunTo : normalize(u_eyeAt - centre);
  vec3 side = cross(vec3(0.0, 1.0, 0.0), toward);
  vec3 right = length(side) < 1e-4 ? vec3(1.0, 0.0, 0.0) : normalize(side);
  vec3 up = cross(toward, right);
  float off = length(u_eyeAt - centre);
  // Its share of the dither: the far woods' growing as they come in, the pieces' as their middle level gives way.
  float k = u_far > 0.5 ? clamp((length(centre.xz - u_whoAt.xz) - ${FAR_IN[0]}.0) / ${FAR_IN[1] - FAR_IN[0]}.0, 0.0, 1.0) : clamp((off - ${LEVEL_AT.mid - FADE_OVER.mid / 2}.0) / ${FADE_OVER.mid}.0, 0.0, 1.0);
  if (u_toSun > 0.5) k = 1.0;
  if (k <= 0.0) { gl_Position = vec4(2.0, 2.0, 2.0, 1.0); return; }
  v_how = vec4(a_how.x, a_how.y, a_how.z, k);
  v_p = (right * a_corner.x + up * a_corner.y) * r;
  v_centre = centre;
  v_radius = r;
  v_toward = toward;
  vec3 at = centre + v_p;
${depth ? '' : '  round_(at);'}
  gl_Position = u_see * vec4(at, 1.0);
}`;
const impostorFs = (depth: boolean) => `${HEAD}
in vec3 v_p; in vec3 v_centre; flat in vec4 v_how; flat in float v_radius; flat in vec3 v_toward;
${depth ? '' : 'in vec4 v_air;\nin vec4 v_shine;\nuniform vec3 u_sunTo;\nuniform vec3 u_eyeAt;'}
precision highp sampler2DArray;
uniform sampler2DArray u_colours;
uniform sampler2DArray u_surfaces;
${depth ? '' : OPEN_GLSL}
${SHOWN_GLSL}
${impostorGlsl(true)}
${SPIN}
${depth ? '' : LIT}
out vec4 o;
void main() {
  if (!shownBy(vec2(0.0, v_how.w))) discard;
  vec3 col, n; float depth, foliage, ao;
  // (Its pictures are of the tree as it stands in its own frame: so is the eye's way, and what it shows.)
  if (!impostorAt(u_colours, u_surfaces, v_how.z, v_radius, spin(v_p, -v_how.x), spin(v_toward, -v_how.x), col, n, depth, foliage, ao)) discard;
  vec3 at = v_centre + v_p + v_toward * depth * v_radius;
  vec4 clip = u_see * vec4(at, 1.0);
  gl_FragDepth = clamp(gl_DepthRange.near + gl_DepthRange.diff * (clip.z / clip.w * 0.5 + 0.5), 0.0, 1.0);
${
  depth
    ? '  o = vec4(0.0);\n}'
    : `  vec3 world = normalize(spin(n, v_how.x));
  float open_ = openAt(at, world) * v_shine.w;
  o = vec4(aired(litTree(col * v_how.y, world, foliage, ao, normalize(at - u_eyeAt), open_), v_air, v_shine), 1.0);
}`
}`;

type Part = { vao: WebGLVertexArrayObject; buffers: WebGLBuffer[]; count: number };
type Levels = { full: Part; mid: Part };

export class Forest {
  private readonly gl: WebGL2RenderingContext;
  private readonly make: (vs: string, fs: string) => Made;
  /** The programs: for the picture (each its uniforms set with the trial's: `all`), and for the shadows. */
  readonly main: { mesh: Made; impostor: Made };
  readonly depth: { mesh: Made; impostor: Made };
  /** What bakes the impostors: asked for with the rest, as the trial asks for its programs (compiled aside, ready later). */
  private readonly baker: Made;
  private trees: (Tree | undefined)[] = [];
  private parts: (Levels | undefined)[] = [];
  private atlas: { colours: WebGLTexture; surfaces: WebGLTexture } | null = null;
  private square: Part;
  /** Per tree and level: the places drawn this beat, and the buffer they are in. */
  private lists: Record<string, { buffer: WebGLBuffer; data: Float32Array; many: number }> = {};
  /** The pieces' and the far tiles' trees, handed to the card once. */
  private held = new Map<string, { buffer: WebGLBuffer; places: Float32Array; many: number; vao: WebGLVertexArrayObject }>();

  constructor(gl: WebGL2RenderingContext, make: (vs: string, fs: string) => Made) {
    this.gl = gl;
    this.make = make;
    this.main = { mesh: make(meshVs(false), meshFs(false)), impostor: make(impostorVs(false), impostorFs(false)) };
    this.depth = { mesh: make(meshVs(true), meshFs(true)), impostor: make(impostorVs(true), impostorFs(true)) };
    this.baker = make(...TREE_SOURCES());
    this.square = this.squareOf();
    POOL.forEach(({ name, variant }, i) => void growTree(name, variant).then((t) => (this.trees[i] = t)));
  }

  /** The programs whose uniforms the trial sets with its own. */
  get all(): Made[] {
    return [this.main.mesh, this.main.impostor, this.depth.mesh, this.depth.impostor];
  }

  /** All four trees grown, their impostors baked: the forest stands (else the old trees do). */
  get ready(): boolean {
    return !!this.atlas;
  }
  /** Bakes the impostors once the trees are grown (at the start of a beat: it takes the card's target for a moment). */
  prepare() {
    if (!this.atlas && this.baker.p && POOL.every((_, i) => this.trees[i])) this.bake();
  }

  private squareOf(): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
    gl.bindVertexArray(null);
    return { vao, buffers: [buffer], count: 6 };
  }

  /** A tree's corners on the card, with room for the places of many. */
  private meshOf(data: Float32Array): Part {
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const buffer = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    for (let k = 0; k < 4; k++) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 3, gl.FLOAT, false, STRIDE * 4, k * 12);
    }
    gl.bindVertexArray(null);
    return { vao, buffers: [buffer], count: data.length / STRIDE };
  }

  /** Places (PLANT numbers each) as a mesh's instances, in its vertex array. */
  private placesIn(vao: WebGLVertexArrayObject, buffer: WebGLBuffer) {
    const gl = this.gl;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    for (const [at, from] of [[4, 0], [5, 4]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, 4, gl.FLOAT, false, PLANT * 4, from * 4);
      gl.vertexAttribDivisor(at, 1);
    }
  }

  /** The four impostors baked (glTrees.ts `bakeImpostor`), each copied into its layer of the two arrays. */
  private bake() {
    const gl = this.gl;
    const side = FRAMES * FRAME_PX;
    const array = () => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, 5, gl.RGBA8, side, side, POOL.length);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      return t;
    };
    const atlas = { colours: array(), surfaces: array() };
    const baker = this.baker;
    const read = gl.createFramebuffer()!;
    POOL.forEach((_, layer) => {
      const tree = this.trees[layer]!;
      const full = this.meshOf(tree.full);
      const mid = this.meshOf(tree.mid);
      this.parts[layer] = { full, mid };
      const baked = bakeImpostor(gl, baker.p, baker.u, tree, full, FRAME_PX);
      for (const [from, into] of [[baked.colour, atlas.colours], [baked.surface, atlas.surfaces]] as const) {
        gl.bindFramebuffer(gl.FRAMEBUFFER, read);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, from, 0);
        gl.bindTexture(gl.TEXTURE_2D_ARRAY, into);
        gl.copyTexSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, layer, 0, 0, side, side);
        gl.deleteTexture(from);
      }
    });
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.deleteFramebuffer(read);
    gl.deleteProgram(baker.p);
    for (const t of [atlas.colours, atlas.surfaces]) {
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
    }
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    this.atlas = atlas;
  }

  /** A piece's or a tile's trees on the card, kept until let go. */
  hold(key: string, places: Float32Array) {
    if (this.held.has(key)) return;
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.square.buffers[0]!);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
    const buffer = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, places, gl.STATIC_DRAW);
    this.placesIn(vao, buffer);
    gl.bindVertexArray(null);
    this.held.set(key, { buffer, places, many: places.length / PLANT, vao });
  }
  /** All it holds moved so far on the chart (the chart moved: globe.ts recentre), their places sent again. */
  shift(dx: number, dz: number) {
    const gl = this.gl;
    for (const h of this.held.values()) {
      for (let i = 0; i < h.places.length; i += PLANT) [h.places[i], h.places[i + 2]] = [h.places[i]! + dx, h.places[i + 2]! + dz];
      gl.bindBuffer(gl.ARRAY_BUFFER, h.buffer);
      gl.bufferData(gl.ARRAY_BUFFER, h.places, gl.STATIC_DRAW);
    }
  }
  /** Those not in `keep` let go. */
  letGo(keep: (key: string) => boolean) {
    for (const [key, h] of this.held) {
      if (keep(key)) continue;
      this.gl.deleteBuffer(h.buffer);
      this.gl.deleteVertexArray(h.vao);
      this.held.delete(key);
    }
  }
  /** The trees it holds of a piece (PLANT numbers each). */
  placesOf(key: string): Float32Array | undefined {
    return this.held.get(key)?.places;
  }

  /** Where a placed tree's middle is, and its tree. */
  private middleOf(p: Float32Array, i: number): { tree: number; x: number; y: number; z: number } {
    const tree = p[i + 6]!;
    const t = this.trees[tree]!;
    const [c, s] = [Math.cos(p[i + 4]!), Math.sin(p[i + 4]!)];
    const k = p[i + 3]!;
    return { tree, x: p[i]! + (t.centre[0] * c - t.centre[2] * s) * k, y: p[i + 1]! + t.centre[1] * k, z: p[i + 2]! + (t.centre[0] * s + t.centre[2] * c) * k };
  }

  /**
   * The trees near enough to be drawn as meshes this beat, from the pieces `keys`, sorted by tree and level, with each one's share of the dither
   * (`levelsAt`); `only`: their middle level alone, all of it, those within `reach` of `at` (for the shadows).
   */
  private gather(keys: readonly string[], eye: V3, only?: { at: V3; reach: number }) {
    const lists: Record<string, number[]> = {};
    for (const key of keys) {
      const h = this.held.get(key);
      if (!h) continue;
      const p = h.places;
      for (let i = 0; i < p.length; i += PLANT) {
        const m = this.middleOf(p, i);
        if (only) {
          if (Math.hypot(m.x - only.at[0], m.z - only.at[2]) > only.reach) continue;
          (lists[`${m.tree} mid`] ??= []).push(p[i]!, p[i + 1]!, p[i + 2]!, p[i + 3]!, p[i + 4]!, p[i + 5]!, 0, 1);
          continue;
        }
        const off = Math.hypot(m.x - eye[0], m.y - eye[1], m.z - eye[2]);
        if (off > LEVEL_AT.mid + FADE_OVER.mid / 2) continue;
        for (const { level, shown } of levelsAt(off)) if (level !== 'impostor') (lists[`${m.tree} ${level}`] ??= []).push(p[i]!, p[i + 1]!, p[i + 2]!, p[i + 3]!, p[i + 4]!, p[i + 5]!, shown[0], shown[1]);
      }
    }
    return lists;
  }

  /** Draws the meshes of the gathered trees with `made` (its uniforms set). */
  private drawMeshes(lists: Record<string, number[]>, made: Made, tag: string) {
    const gl = this.gl;
    for (const [key, list] of Object.entries(lists)) {
      const [which, level] = key.split(' ') as [string, 'full' | 'mid'];
      const tree = this.trees[Number(which)]!;
      const part = this.parts[Number(which)]![level];
      const slot = (this.lists[`${tag} ${key}`] ??= { buffer: gl.createBuffer()!, data: new Float32Array(0), many: 0 });
      const data = new Float32Array(list);
      gl.bindBuffer(gl.ARRAY_BUFFER, slot.buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      this.placesIn(part.vao, slot.buffer);
      gl.uniform3fv(made.u.u_bark!, tree.bark);
      gl.uniform3fv(made.u.u_crown!, tree.crown);
      gl.uniform3fv(made.u.u_crownSize!, tree.crownSize.map((v) => Math.max(0.3, v)));
      gl.drawArraysInstanced(gl.TRIANGLES, 0, part.count, data.length / PLANT);
    }
    gl.bindVertexArray(null);
  }

  private spheres(made: Made) {
    this.gl.uniform4fv(made.u.u_spheres!, this.trees.flatMap((t) => [...t!.centre, t!.radius]));
  }
  private bindAtlas(made: Made) {
    const gl = this.gl;
    gl.activeTexture(gl.TEXTURE6);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.atlas!.colours);
    gl.activeTexture(gl.TEXTURE7);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.atlas!.surfaces);
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(made.u.u_colours!, 6);
    gl.uniform1i(made.u.u_surfaces!, 7);
  }

  /** Draws the trees of the pieces `pieces` (their keys) and the far tiles `tiles`, seen with `see` from `eye`. */
  draw(see: readonly number[], eye: V3, pieces: readonly string[], tiles: readonly string[]) {
    const gl = this.gl;
    if (!this.ready) return;
    let made = this.main.mesh;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    this.drawMeshes(this.gather(pieces, eye), made, 'see');
    made = this.main.impostor;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    this.spheres(made);
    this.bindAtlas(made);
    gl.uniform1f(made.u.u_toSun!, 0);
    for (const [keys, far] of [[pieces, 0], [tiles, 1]] as const) {
      gl.uniform1f(made.u.u_far!, far);
      for (const key of keys) {
        const h = this.held.get(key);
        if (!h?.many) continue;
        gl.bindVertexArray(h.vao);
        gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, h.many);
      }
    }
    gl.bindVertexArray(null);
  }

  /** Their shadows into the near map (each at its middle level, within `reach` of `at`) or the far one (their impostors turned to the sun). */
  shade(see: readonly number[], pieces: readonly string[], near: { at: V3; reach: number } | null) {
    const gl = this.gl;
    if (!this.ready) return;
    if (near) {
      const made = this.depth.mesh;
      gl.useProgram(made.p);
      gl.uniformMatrix4fv(made.u.u_see!, false, see);
      this.drawMeshes(this.gather(pieces, [0, 0, 0], near), made, 'shade');
      return;
    }
    const made = this.depth.impostor;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    this.spheres(made);
    this.bindAtlas(made);
    gl.uniform1f(made.u.u_toSun!, 1);
    gl.uniform1f(made.u.u_far!, 0);
    for (const key of pieces) {
      const h = this.held.get(key);
      if (!h?.many) continue;
      gl.bindVertexArray(h.vao);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, h.many);
    }
    gl.bindVertexArray(null);
  }

  dispose() {
    const gl = this.gl;
    for (const p of this.parts) for (const part of p ? [p.full, p.mid] : []) {
      gl.deleteVertexArray(part.vao);
      part.buffers.forEach((b) => gl.deleteBuffer(b));
    }
    for (const l of Object.values(this.lists)) gl.deleteBuffer(l.buffer);
    this.letGo(() => false);
    if (this.atlas) for (const t of [this.atlas.colours, this.atlas.surfaces]) gl.deleteTexture(t);
  }
}
