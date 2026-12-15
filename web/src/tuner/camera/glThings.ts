// What lies and grows among the trees round the eye (docs/land-up-close-plan/13-rocks-bushes-and-flowers.md): its rocks, bushes and logs, then its ferns, stones,
// tufts and flowers, every one where the planet's lattices have it (thingPlaces.ts), worked out by the graphics card and kept as the trees are (glLattice.ts),
// and drawn at every distance (thingsGlsl.ts): as its model while it is seen some 25 pixels across, then as one small picture of itself, one point of the card's,
// down to about a pixel: never elsewhere, never gone because one went farther. Its pictures painted once by the card, from its model.
import { rockOf, type Environment, type Rock } from '@stargate/shared';
import { FORMS, type Form, type Mesh as Cut, type RockShape } from '../rocks/make.ts';
import { grainTextures } from '../rocks/grain.ts';
import { BEDS, GRAINS } from '../rocks/paint.ts';
import { quarry, type Quarry } from '../rocks/quarry.ts';
import { drawnGround, type Terrain } from './glTerrain.ts';
import { atGateBy, COMES, EACH, GROWN_SIDE, Lattice, WHAT, type BlockAt, type Kept, type Made, type Run } from './glLattice.ts';
import { planetMade } from './globe.ts';
import { clearBy, points } from './land.ts';
import { BODY, ENV, SEED } from './planet.ts';
import { MAKER_VS } from './terrainGlsl.ts';
import { BLOCK, footOf, lieOn, RAW, ROUND, TILE, TILES, turnOf, type Trees } from './treePlaces.ts';
import { LIES_FS } from './treePlacesGlsl.ts';
import { BIG, bigOf, CLASSES, classOf, coverOf, FINE, gatheredThings, kindOf, LAIN, liesOf, ROOMS, SIZE_STEPS, SIZED, southOf, thingsIn, warmthOf, widestFirst, wideOf, type Which } from './thingPlaces.ts';
import { COVERS, season, southLater } from './cover.ts';
import { ballOf, farMesh, isPlant, isRock, KINDS, modelOf, plantOf, ROCK_TINT, scaleOf, type Kind, type Plant } from './things.ts';
import { moundOf, type Mound } from './mounds.ts';
import { LAG } from '@stargate/shared';
import { STRIDE } from '../trees/make.ts';
import { lookNow, type LookNow } from './treeYear.ts';
import { worldForms } from './worldBlock.ts';
import { meanLeafOf, pictureLook, plantLooks, speckLooks } from './plants.ts';
import { PLANT_PICTURE_FS, PLANT_PICTURE_VS, plantFs, plantVs } from './plantsGlsl.ts';
import { FEWER, FRAME_PX, FRAMES, laidOf, LEAST, MIPS, PAIRS, PICTURE_FS, PICTURE_VS, picturedOf } from './thingsGlsl.ts';
import type { RockHere } from './rockSolids.ts';

type V3 = readonly [number, number, number];
/** Its pictures' texture units, and (3D ones) its rocks' grain's: no other's. */
const UNITS = [30, 31] as const;
/** How far what is small is drawn, m: a flower is a faint speck there. */
export const SMALL_REACH = 250;
/** A thing near enough to be drawn as its model: its foot, how big; its turn, how light, how its ground climbs along x and z; its kind, its cover (32 more in the south, 64 times how snow lies there), its year's warmth and half its swing. */
const NEAR = 12;
/** The near ones are looked for again once the eye has gone so far, m, what is big and what is small: each list holds what it may need till then. */
const GONE = { big: 5, small: 2 } as const;
/** Of what is small, ferns alone throw a shadow, those within so far, m; into the sun's far map, only what is so wide (its texels some 0.4 m). */
const FERNS = 50;
const FAR_WIDE = 0.9;
/** What may hide the gate's lights: what stands so near the way to it, and from the eye, m. */
const HIDES = { aside: 12, far: 300 } as const;
/** One's own room at the gate: nothing small in its ring, at its DHD or where the kawoosh comes out. */
const SMALL_ROOM = 0.15;

/** A block of them kept, and how many of each of its tiles are so wide (thingPlaces.ts widestFirst). */
export type Lying = Kept & { upTo: Uint32Array };

/** The rocks, bushes and logs round the eye, or the ferns, stones and flowers, kept. */
export class Strewn extends Lattice<Lying> {
  private trees: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  private may: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  private lain: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  constructor(gl: WebGL2RenderingContext, readonly which: Which, grows: Made, private readonly lies: Made | null) {
    super(gl, grows, which === 'big' ? { fine: 1, words: LAIN, tall: 4, wide: 4, near: 420 } : { fine: FINE, words: LAIN, tall: 1, wide: 1, near: 60 });
  }
  protected get ready() {
    return !!this.grows.p && (!this.lies || !!this.lies.p);
  }
  protected work(b: BlockAt, setLand: (made: Made) => void): readonly [number, number] {
    const gl = this.gl;
    this.may ??= this.target(GROWN_SIDE);
    if (!this.lies) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.may.fbo);
      this.grow(b, WHAT.small, setLand);
      return [ROUND, ROUND];
    }
    // (The trees that may grow there first: what is big keeps clear of them, thingPlaces.ts.)
    this.trees ??= this.target(GROWN_SIDE);
    this.lain ??= this.target(BLOCK);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.trees.fbo);
    this.grow(b, WHAT.trees, setLand);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.may.fbo);
    const metrics = this.grow(b, WHAT.big, setLand);
    gl.useProgram(this.lies.p);
    const u = this.lies.u;
    gl.uniform1i(u.u_face!, b.face);
    gl.uniform2i(u.u_first!, b.i * BLOCK - ROUND, b.j * BLOCK - ROUND);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.lain.fbo);
    const was = [0, 1].map((k) => {
      gl.activeTexture(gl.TEXTURE0 + k);
      const bound = gl.getParameter(gl.TEXTURE_BINDING_2D) as WebGLTexture | null;
      gl.bindTexture(gl.TEXTURE_2D, (k ? this.trees! : this.may!).tex);
      return bound;
    });
    gl.uniform1i(u.u_grown!, 0);
    gl.uniform1i(u.u_trees!, 1);
    this.each(b, (_, __, a, c) => {
      gl.viewport(a * TILE, c * TILE, TILE, TILE);
      gl.uniform3f(u.u_metric!, ...metrics[c * (BLOCK / TILE) + a]!);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
    });
    was.forEach((bound, k) => {
      gl.activeTexture(gl.TEXTURE0 + k);
      gl.bindTexture(gl.TEXTURE_2D, bound);
    });
    gl.activeTexture(gl.TEXTURE0);
    return [0, 0];
  }
  protected gather(b: BlockAt, raw: Uint32Array): Trees {
    return gatheredThings(raw, thingsAtGate(b, this.which));
  }
  protected held(b: Kept): Lying {
    return { ...b, upTo: new Uint32Array(0) };
  }
  protected override sent(b: Lying): Uint32Array {
    const { words, upTo } = widestFirst(b.trees);
    b.upTo = upTo;
    return words;
  }
  /**
   * Its tiles in the view (`isSeen`: a ball in it) from `beyond` to `within` m of the eye, those side by side in a block together; of each what is wide enough to be
   * seen from there alone (`least`: how wide that is, m, a metre away).
   */
  seen(eye: { x: number; y: number; z: number }, isSeen: (x: number, y: number, z: number, r: number) => boolean, within: number, beyond: number, least: number): Run<Lying>[] {
    const out: Run<Lying>[] = [];
    for (const b of this.blocks.values()) {
      if (!b.many) continue;
      const far = Math.hypot(b.ball[0] - eye.x, b.ball[1] - eye.y, b.ball[2] - eye.z);
      if (far - b.ball[3] >= within || far + b.ball[3] <= beyond || !isSeen(...b.ball)) continue;
      let last: Run<Lying> | null = null;
      for (let t = 0; t < TILES; t++) {
        const [first, end] = [b.trees.ends[t * EACH]!, b.trees.ends[(t + 1) * EACH]!];
        if (end === first) continue;
        const [x, y, z, r] = [b.balls[4 * t]!, b.balls[4 * t + 1]!, b.balls[4 * t + 2]!, b.balls[4 * t + 3]!];
        const off = Math.hypot(x - eye.x, y - eye.y, z - eye.z);
        if (off - r >= within || off + r <= beyond || !isSeen(x, y, z, r)) continue;
        const many = b.upTo[t * CLASSES + classOf(Math.max(0.01, least * (off - r)))]!;
        if (!many) continue;
        if (last && last.first + last.count === first) Object.assign(last, { count: first + many - last.first, from: Math.min(last.from, off - r), to: Math.max(last.to, off + r) });
        else out.push((last = { block: b, first, count: many, from: off - r, to: off + r }));
      }
    }
    return out;
  }
  override dispose() {
    super.dispose();
    for (const t of [this.trees, this.may, this.lain]) if (t) [this.gl.deleteTexture(t.tex), this.gl.deleteFramebuffer(t.fbo)];
  }
}

/** (`flora`: a plant's, the flora's layout, drawn by plantsGlsl.ts; `index`: its numbers' type.) */
type Mesh = { corners: WebGLBuffer; triangles: WebGLBuffer; count: number; flora: boolean; index: number };
/** Those of a kind among some (Near), the nearest first, by how far in BINS steps: their places (NEAR), how many there are, how many up to each step's end; how far any reaches past its own, m. */
/** Each kind's near ones: as sent to the card (`places`), a copy kept here (`data`), those of them in the view this draw (`shown`); its ball, its middle's height and its reach round its foot, times its size. */
type List = { vao: WebGLVertexArrayObject; places: WebGLBuffer; data: Float32Array; shown: WebGLBuffer; ball: readonly [number, number]; mesh: Mesh; many: number; ends: Uint32Array; spare: number };
/** Whether a ball, its middle and how far round it, m, is to be drawn. */
type Shows = (x: number, y: number, z: number, r: number) => boolean;
/** Some of what is round a place: of which lattice, as which models; round where and for what they were looked for; a list a kind; how long each step is, m. */
type Near = { of: Which; as: 'full' | 'rough'; key: number[]; lists: Partial<Record<Kind, List>>; step: number };
const BINS = 16;
const some = (of: Which, as: Near['as'] = 'full'): Near => ({ of, as, key: [], lists: {}, step: 1 });

/** How far from one a rock's middle may be and it be in their way, m (the biggest's ball some 3.2 m); how wide a stump is to bump into, times its size. */
const NEAR_ROCKS = 5;
const STUMP = 0.4;
/** From how much its planet can bear to how much (shared habitability), moss and lichens come to grow on its rocks. */
export const LIVES = 0.1;

export class Things {
  readonly big: Strewn;
  readonly small: Strewn;
  private readonly full: Partial<Record<Kind, Mesh>> = {};
  private readonly rough: Partial<Record<Kind, Mesh>> = {};
  /** What is near enough to be drawn as its model; what throws a shadow near, then far; what may hide the gate's lights. */
  private readonly sets = { big: some('big'), small: some('small'), cast: some('big'), ferns: some('small'), far: some('big', 'rough'), hide: some('big') };
  /** What is being looked for, as it comes, then in its order: NEAR numbers a thing; which kind and step each is of. */
  private found = new Float32Array(NEAR * 2048);
  private laid = new Float32Array(NEAR * 2048);
  private bins = new Uint16Array(2048);
  private readonly inBin = new Uint32Array(KINDS.length * BINS);
  /** A block's numbers as its points are told them (treePlacesGlsl.ts TREE_OF_GLSL; drawnLand.ts). */
  private readonly block = new Float32Array(16);
  private readonly on = new Float32Array(8);
  private readonly points: WebGLVertexArrayObject;
  private readonly painter: Made;
  /** What draws the plants (plantsGlsl.ts): their models, their models' depth alone, their pictures. */
  private readonly plants: { main: Made; depth: Made; picture: Made };
  /** The plants' year now (plants.ts), each half of the planet's, and their pictures' looks. */
  private year: { at: number; of: typeof ENV; north: Record<Plant, LookNow>; south: Record<Plant, LookNow>; specks: Float32Array } | null = null;
  private pictures: { colours: WebGLTexture; ways: WebGLTexture } | null = null;
  /** Its world's rocks (rocks/quarry.ts): asked for once its planet is made, by its bedrock (which goes by where its gate stands); come, and not yet told the card; their grain, there once they are. */
  private env: Environment | null = null;
  private bedrock: Rock | null = null;
  private come: Quarry | null = null;
  private grain: readonly WebGLTexture[] | null = null;
  /** Their shapes as whoever walks meets them (rocks/make.ts RockShape). */
  private shapes: Partial<Record<Form, RockShape>> = {};
  private readonly smooth: boolean;
  /** How far what is big is drawn this beat, m (0: none), and what is small; how many pixels a metre is, a metre away. */
  private reach = 0;
  private smallReach = 0;
  private focal = 900;
  private eye: V3 = [0, 0, 0];
  private seenBy: { eye: { x: number; y: number; z: number }; isSeen: Shows; hidden: Shows } | null = null;
  /** The near ones in the view this draw (`models`). */
  private shownNow = new Float32Array(0);
  /** What was drawn last (the debug view's); `culled`: the near ones left out, out of the view or hidden, since whoever reads it set it to 0. */
  counts = { models: 0, specks: 0, waiting: 0, culled: 0 };
  /** The one made last (compareThings). */
  static last: Things | null = null;

  /** `programs`: what draws them (glTrial.ts): their models, their pictures, their models' depth alone. `grows`: what works out what stands in a lattice's cells (glWoods.ts maker). */
  constructor(private readonly gl: WebGL2RenderingContext, compile: (vs: string, fs: string) => Made, private readonly programs: { thing: Made; speck: Made; depth: Made }, grows: Made) {
    Things.last = this;
    this.big = new Strewn(gl, 'big', grows, compile(MAKER_VS, LIES_FS));
    this.small = new Strewn(gl, 'small', grows, null);
    this.painter = compile(PICTURE_VS, PICTURE_FS);
    this.plants = { main: compile(plantVs(false), plantFs(false)), depth: compile(plantVs(true), plantFs(true)), picture: compile(PLANT_PICTURE_VS, PLANT_PICTURE_FS) };
    this.smooth = (gl.getParameter(gl.SAMPLES) as number) > 0;
    this.points = gl.createVertexArray()!;
    gl.bindVertexArray(this.points);
    gl.enableVertexAttribArray(4);
    gl.bindVertexArray(null);
    for (const kind of KINDS)
      if (!isRock(kind))
        // (The small plants, FEWER, in their fewer faces: the flora's middle level.)
        this.full[kind] = isPlant(kind) ? this.meshOf(shared(plantOf(kind)[FEWER.includes(kind) ? 'mid' : 'full'], STRIDE), true) : this.meshOf(shared(modelOf(kind).corners));
    this.rough.bush = this.meshOf(shared((farBush ??= farMesh())));
  }

  /** The programs it has made, for what the trial gives them all each beat. */
  get all(): Made[] {
    return [this.plants.main, this.plants.depth];
  }

  /** Its world's rocks asked for, once for its bedrock; told the card once they are there, in place of any other world's. */
  private dig() {
    if (planetMade() && this.env !== ENV) {
      this.env = ENV;
      const rock = rockOf(ENV, SEED);
      if (rock !== this.bedrock) {
        this.bedrock = rock;
        void quarry(rock, SEED, ROCK_TINT).then((made) => {
          if (this.bedrock === rock) this.come = made;
        });
      }
    }
    if (!this.come) return;
    const { full, rough, grain } = this.come;
    this.come = null;
    const gl = this.gl;
    for (const set of Object.values(this.sets)) {
      set.key = [];
      for (const form of FORMS) {
        const list = set.lists[form];
        if (list) [gl.deleteVertexArray(list.vao), gl.deleteBuffer(list.places)];
        delete set.lists[form];
      }
    }
    for (const [to, made] of [[this.full, full], [this.rough, rough]] as const)
      for (const [form, mesh] of Object.entries(made) as [Form, Cut][]) {
        const was = to[form];
        if (was) [gl.deleteBuffer(was.corners), gl.deleteBuffer(was.triangles)];
        to[form] = this.meshOf(mesh);
      }
    this.shapes = Object.fromEntries(Object.entries(full).map(([form, mesh]) => [form, (mesh as Cut).shape])) as Partial<Record<Form, RockShape>>;
    this.grain?.forEach((t) => gl.deleteTexture(t));
    this.grain = grainTextures(gl, grain);
    this.unpaint();
  }
  private unpaint() {
    if (this.pictures) [this.gl.deleteTexture(this.pictures.colours), this.gl.deleteTexture(this.pictures.ways)];
    this.pictures = null;
  }
  /** What its rocks are painted by, told a program that paints them (in use): their grain's blocks, their bedrock's grain and beds, which side of them is shaded where the eye is. */
  private paintsRocks(u: Made['u']) {
    const gl = this.gl;
    this.grain?.forEach((t, k) => {
      gl.activeTexture(gl.TEXTURE0 + UNITS[k]!);
      gl.bindTexture(gl.TEXTURE_3D, t);
    });
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_relief!, UNITS[0]);
    gl.uniform1i(u.u_marks!, UNITS[1]);
    gl.uniform4fv(u.u_grain!, GRAINS[this.bedrock ?? 'granite']);
    gl.uniform3fv(u.u_beds!, BEDS[this.bedrock ?? 'granite']);
    const [north, lat] = points.north(this.eye[0], this.eye[2]);
    const much = Math.sign(lat) * Math.min(1, Math.max(0, (Math.abs(lat) - 0.05) / 0.25));
    gl.uniform3f(u.u_shady!, much * north[0], 0, much * north[1]);
  }

  /** A model told the card (`flora`: a plant's, its corners the flora's layout, drawn by plantsGlsl.ts). */
  private meshOf({ corners, triangles }: Shared, flora = false): Mesh {
    const gl = this.gl;
    const made = { corners: gl.createBuffer()!, triangles: gl.createBuffer()!, count: triangles.length, flora, index: triangles instanceof Uint32Array ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT };
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, made.corners);
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, made.triangles);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, null);
    return made;
  }
  private listOf(set: Near, kind: Kind): List | null {
    const mesh = this[set.as][kind];
    const had = set.lists[kind];
    if (had || !mesh) return had ?? null;
    const gl = this.gl;
    const vao = gl.createVertexArray()!;
    const places = gl.createBuffer()!;
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, mesh.corners);
    // (A plant's corners four threes, the flora's: its places after them.)
    const base = mesh.flora ? 4 : 3;
    for (let i = 0; i < base; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribPointer(i, 3, gl.FLOAT, false, mesh.flora ? STRIDE * 4 : 36, i * 12);
    }
    for (let i = base; i < base + 3; i++) {
      gl.enableVertexAttribArray(i);
      gl.vertexAttribDivisor(i, 1);
    }
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, mesh.triangles);
    gl.bindVertexArray(null);
    const { centre, radius } = ballOf(kind);
    const ball = [centre[1], radius + Math.hypot(centre[0], centre[2])] as const;
    return (set.lists[kind] = { vao, places, data: new Float32Array(0), shown: gl.createBuffer()!, ball, mesh, many: 0, ends: new Uint32Array(BINS), spare: wideOf(kind, SIZED[kind][0] + SIZED[kind][1]) + GONE[set.of] });
  }

  /**
   * Some of what is round a place looked for, the nearest first: of each kind, what is within `reach` (m; 0: none) and `wanted`, by its size, how far and where it is.
   * Again only where one has gone GONE m, or the land held or what it is for (`rest`) has changed.
   */
  private look(set: Near, at: V3, rest: readonly number[], reach: (kind: Kind) => number, wanted: ((kind: Kind, size: number, off: number, x: number, z: number) => boolean) | null = null) {
    const lattice = this[set.of];
    const { key } = set;
    const now = [...rest, lattice.changed];
    if (key.length && Math.hypot(at[0] - key[0]!, at[1] - key[1]!, at[2] - key[2]!) < GONE[set.of] && now.every((v, i) => v === key[i + 3])) return;
    set.key = [...at, ...now];
    this.nearVersion++;
    const reaches = KINDS.map((k) => (BIG as readonly Kind[]).includes(k) === (set.of === 'big') && this[set.as][k] ? reach(k) : 0);
    const most = Math.max(...reaches);
    const { inBin } = this;
    inBin.fill(0);
    set.step = Math.max(1e-3, most / BINS);
    let n = 0;
    if (most > 0)
      lattice.near(at[0], at[2], most, (x, z, k, block) => {
        const w = block.trees.words;
        const own = w[k + 1]!;
        const i = own >>> 24;
        const to = reaches[i]!;
        const y = footOf(block.trees, own);
        const off = Math.hypot(x - at[0], y - at[1], z - at[2]);
        if (off > to) return;
        const size = bigOf(own);
        if (wanted && !wanted(KINDS[i]!, size, off, x, z)) return;
        if (n === this.bins.length) this.roomier();
        const [turn, light] = turnOf(w[k]!);
        const lies = w[k + 2]!;
        const [lx, lz] = lieOn(block.fit, lies);
        const [mean, half] = warmthOf(w[k + 3]!);
        const f = this.found;
        const a = n * NEAR;
        f[a] = x;
        f[a + 1] = y;
        f[a + 2] = z;
        f[a + 3] = size;
        f[a + 4] = turn;
        f[a + 5] = light;
        f[a + 6] = lx;
        f[a + 7] = lz;
        f[a + 8] = i;
        f[a + 9] = COVERS.indexOf(coverOf(lies)) + 32 * southOf(lies) + 64 * liesOf(w[k + 3]!);
        f[a + 10] = mean;
        f[a + 11] = half;
        const bin = i * BINS + Math.min(BINS - 1, Math.floor(off / set.step));
        this.bins[n++] = bin;
        inBin[bin]!++;
      });
    // (Each kind's together, its nearest steps first.)
    let end = 0;
    for (let b = 0; b < inBin.length; b++) [inBin[b], end] = [end, end + inBin[b]!];
    for (let i = 0; i < n; i++) this.laid.set(this.found.subarray(i * NEAR, (i + 1) * NEAR), inBin[this.bins[i]!]!++ * NEAR);
    const gl = this.gl;
    let first = 0;
    for (const [i, kind] of KINDS.entries()) {
      const last = inBin[(i + 1) * BINS - 1]!;
      const list = last > first ? this.listOf(set, kind) : set.lists[kind];
      if (list) {
        list.many = last - first;
        for (let b = 0; b < BINS; b++) list.ends[b] = inBin[i * BINS + b]! - first;
        if (list.many) {
          gl.bindBuffer(gl.ARRAY_BUFFER, list.places);
          list.data = this.laid.slice(first * NEAR, last * NEAR);
          gl.bufferData(gl.ARRAY_BUFFER, list.data, gl.DYNAMIC_DRAW);
        }
      }
      first = last;
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }
  /** Room for twice as many found. */
  private roomier() {
    const [found, bins] = [this.found, this.bins];
    this.found = new Float32Array(2 * found.length);
    this.found.set(found);
    this.bins = new Uint16Array(2 * bins.length);
    this.bins.set(bins);
    this.laid = new Float32Array(2 * found.length);
  }
  /**
   * Some of them drawn (their program in use): those from `beyond` to `within` m of where they were looked for; the plants' (`flora`: plantsGlsl.ts's program,
   * `each` telling it each kind's look) or the rest; `shows`: those of them to be drawn alone (in the view and not hidden: the owner's request, 2026-12-13).
   */
  private models(set: Near, within = Infinity, beyond = -Infinity, flora = false, each: ((kind: Kind) => void) | null = null, shows: Shows | null = null): number {
    const gl = this.gl;
    let many = 0;
    for (const [kind, list] of Object.entries(set.lists) as [Kind, List][]) {
      if (!list.many || list.mesh.flora !== flora) continue;
      let [first, end] = [0, 0];
      for (let b = 0; b < BINS; b++) {
        if ((b + 1) * set.step + list.spare <= beyond) first = list.ends[b]!;
        if (b * set.step - list.spare < within) end = list.ends[b]!;
      }
      if (end <= first) continue;
      let [from, count, buffer] = [first, end - first, list.places];
      if (shows) {
        // (Each one's ball: over its foot, as big as it is.)
        const [high, reach] = list.ball;
        const { data } = list;
        if (this.shownNow.length < count * NEAR) this.shownNow = new Float32Array(2 * count * NEAR);
        let n = 0;
        for (let i = first; i < end; i++) {
          const a = i * NEAR;
          const size = data[a + 3]!;
          if (!shows(data[a]!, data[a + 1]! + high * size, data[a + 2]!, reach * size)) continue;
          this.shownNow.set(data.subarray(a, a + NEAR), n++ * NEAR);
        }
        this.counts.culled += count - n;
        if (!n) continue;
        [from, count, buffer] = [0, n, list.shown];
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        gl.bufferData(gl.ARRAY_BUFFER, this.shownNow.subarray(0, n * NEAR), gl.STREAM_DRAW);
      }
      each?.(kind);
      gl.bindVertexArray(list.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      const base = flora ? 4 : 3;
      for (let i = 0; i < 3; i++) gl.vertexAttribPointer(base + i, 4, gl.FLOAT, false, NEAR * 4, (from * NEAR + 4 * i) * 4);
      gl.drawElementsInstanced(gl.TRIANGLES, list.mesh.count, list.mesh.index, 0, count);
      many += count;
    }
    gl.bindVertexArray(null);
    return many;
  }

  /** How far off a thing so big of its kind is still drawn as its model, m. */
  private modelled = (kind: Kind, size: number) => (wideOf(kind, size) * this.focal) / picturedOf(kind).to;
  /**
   * This beat: what is round the eye asked of the card and kept (glLattice.ts), as far as `reach` (m) for what is big; its pictures painted once. `focal`: how many
   * pixels a metre is, a metre away. `high`: how high the eye is over the ground.
   */
  prepare(eye: { x: number; y: number; z: number }, { focal, reach, high, now, setLand }: { focal: number; reach: number; high: number; now: number; setLand: (made: Made) => void }) {
    this.eye = [eye.x, eye.y, eye.z];
    this.focal = focal;
    this.reach = high < reach ? reach : 0;
    this.smallReach = high < SMALL_REACH && reach > 0 ? SMALL_REACH : 0;
    this.dig();
    if (!this.pictures && this.grain && this.painter.p && this.plants.picture.p) this.paint();
    if (this.reach) this.big.prepare(eye.x, eye.z, Math.sqrt(reach ** 2 - high ** 2), now, setLand);
    if (this.smallReach) this.small.prepare(eye.x, eye.z, Math.sqrt(SMALL_REACH ** 2 - high ** 2), now, setLand);
    this.counts.waiting = (this.reach ? this.big.counts.waiting : 0) + (this.smallReach ? this.small.counts.waiting : 0);
    this.counts.models = this.counts.specks = 0;
    // (None from higher than any of its kind is drawn so.)
    for (const of of ['big', 'small'] as const) {
      const on = of === 'big' ? this.reach > 0 : this.smallReach > 0;
      const to = (kind: Kind, size: number) => this.modelled(kind, size) + GONE[of] + 1;
      this.look(this.sets[of], this.eye, [Math.round(focal), on ? 1 : 0], (kind) => ((far) => (on && far > high ? far : 0))(to(kind, SIZED[kind][0] + SIZED[kind][1])), (kind, size, off) => off < to(kind, size));
    }
  }
  /** What the eye sees of them this beat (`isSeen`: a ball in the view; `hidden`: a ball wholly behind thick woods, asked as they are drawn: glWoods.ts `hides`). */
  /** How many times the near things were looked for again (`look`): what the rocks' lips (mounds.ts) are gathered again by. */
  nearVersion = 0;
  /** The near rocks' lips, the big ones' and the stones' (mounds.ts moundOf). */
  moundsNear(): Mound[] {
    const out: Mound[] = [];
    for (const set of [this.sets.big, this.sets.small])
      for (const [kind, list] of Object.entries(set.lists) as [Kind, List][]) {
        if (!list.many || !isRock(kind)) continue;
        const { data } = list;
        for (let a = 0; a + NEAR <= data.length; a += NEAR) {
          const m = moundOf(kind, data[a + 3]!, data[a]!, data[a + 2]!);
          if (m) out.push(m);
        }
      }
    return out;
  }
  view(eye: { x: number; y: number; z: number }, isSeen: Shows, hidden: Shows = () => false) {
    this.seenBy = { eye, isSeen, hidden };
  }
  /** Draws them, seen with `see`, those from `beyond` to `within` m of the eye; far off, on the land as it is drawn (`land`; null: ?terrain=old). */
  draw(see: readonly number[], land: Terrain | null, { now, within, beyond }: { now: number; within: number; beyond: number }) {
    const gl = this.gl;
    if (!this.reach || !this.pictures || !this.seenBy || beyond >= this.reach) return;
    const { thing, speck } = this.programs;
    const lives = Math.min(1, BODY.habitability / LIVES);
    gl.useProgram(thing.p);
    gl.uniformMatrix4fv(thing.u.u_see!, false, see);
    gl.uniform1f(thing.u.u_focal!, this.focal);
    gl.uniform1f(thing.u.u_life!, lives);
    this.paintsRocks(thing.u);
    const { eye, isSeen, hidden } = this.seenBy;
    const shows: Shows = (x, y, z, r) => isSeen(x, y, z, r) && !hidden(x, y, z, r);
    this.counts.models += this.models(this.sets.big, within, beyond, false, null, shows) + this.models(this.sets.small, within, beyond, false, null, shows);
    const plant = this.plants.main;
    if (plant.p) {
      gl.useProgram(plant.p);
      gl.uniformMatrix4fv(plant.u.u_see!, false, see);
      gl.uniform1f(plant.u.u_focal!, this.focal);
      const each = (kind: Kind) => this.lookOf(plant, kind);
      this.counts.models += this.models(this.sets.big, within, beyond, true, each, shows) + this.models(this.sets.small, within, beyond, true, each, shows);
    }
    gl.useProgram(speck.p);
    const u = speck.u;
    gl.uniformMatrix4fv(u.u_see!, false, see);
    gl.uniform1f(u.u_focal!, this.focal);
    gl.uniform1f(u.u_life!, lives);
    gl.uniform2f(u.u_window!, gl.drawingBufferWidth, gl.drawingBufferHeight);
    gl.uniform1f(u.u_smooth!, this.smooth ? 1 : 0);
    [this.pictures.colours, this.pictures.ways].forEach((tex, k) => {
      gl.activeTexture(gl.TEXTURE0 + UNITS[k]!);
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, tex);
    });
    gl.activeTexture(gl.TEXTURE0);
    gl.uniform1i(u.u_pictures!, UNITS[0]);
    gl.uniform1i(u.u_pictureWays!, UNITS[1]);
    if (u.u_plantLooks) gl.uniform4fv(u.u_plantLooks, this.yearNow().specks);
    drawnGround(gl, u, land);
    gl.bindVertexArray(this.points);
    if (this.smooth) gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    const { block, on } = this;
    for (const [lattice, reach] of [[this.big, this.reach], [this.small, this.smallReach]] as const) {
      if (!reach || beyond >= reach) continue;
      gl.uniform1f(u.u_reach!, reach);
      let of: Lying | null = null;
      for (const r of lattice.seen(eye, shows, Math.min(within, reach), beyond, LEAST.to / this.focal)) {
        if (of !== r.block) {
          of = r.block;
          block.set(of.fit);
          block.set([of.trees.low, of.trees.range, Math.min(1, (now - of.since) / COMES), 0], 12);
          gl.uniform4fv(u.u_block!, block);
          // (What is small is drawn near alone, where the land drawn is the land as it is.)
          if (land && lattice === this.big) land.blockAt(of.face, of.i, of.j, on);
          else on.fill(-1);
          gl.uniform4fv(u.u_on!, on);
          gl.bindBuffer(gl.ARRAY_BUFFER, of.buffer);
        }
        gl.vertexAttribIPointer(4, LAIN, gl.UNSIGNED_INT, 4 * LAIN, r.first * 4 * LAIN);
        gl.drawArrays(gl.POINTS, 0, r.count);
        this.counts.specks += r.count;
      }
    }
    if (this.smooth) gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    gl.bindVertexArray(null);
  }

  /** Their shadows into one of the sun's maps, seen from it with `see`: what is within `reach` of a place, m; `far`: what is tall alone, roughly. */
  cast(see: readonly number[], at: V3, reach: number, far: boolean) {
    const { sets } = this;
    if (!this.reach) return;
    const set = far ? sets.far : sets.cast;
    this.look(set, at, [Math.round(reach)], () => reach, far ? (kind, size) => wideOf(kind, size) > FAR_WIDE : null);
    if (!far) this.look(sets.ferns, at, [Math.round(reach), this.smallReach], (kind) => (kind === 'fern' && this.smallReach ? Math.min(FERNS, reach) : 0));
    this.depths(see);
    this.models(set);
    if (!far) this.models(sets.ferns);
    this.plantDepths(see, far ? [set] : [set, sets.ferns]);
  }
  /** What of them may stand before the gate's lights (the chart's middle), its depth alone: what is big within `reach` m of the eye, by the way to it (HIDES). */
  hide(see: readonly number[], reach: number) {
    if (!this.reach) return;
    const far = Math.min(reach, HIDES.far);
    const [ex, , ez] = this.eye;
    const long = Math.max(1, ex * ex + ez * ez);
    this.look(this.sets.hide, this.eye, [Math.round(far)], () => far, (kind, size, _, x, z) => {
      const t = Math.min(1, Math.max(0, 1 - (x * ex + z * ez) / long));
      return Math.hypot(x - ex * (1 - t), z - ez * (1 - t)) < HIDES.aside + wideOf(kind, size);
    });
    this.depths(see);
    this.models(this.sets.hide);
    this.plantDepths(see, [this.sets.hide]);
  }
  /** The plants among some, their depth alone (their leaves' holes and those fallen let the light through). */
  private plantDepths(see: readonly number[], sets: readonly Near[]) {
    const made = this.plants.depth;
    if (!made.p) return;
    const gl = this.gl;
    gl.useProgram(made.p);
    gl.uniformMatrix4fv(made.u.u_see!, false, see);
    gl.uniform1f(made.u.u_focal!, 0);
    for (const set of sets) this.models(set, Infinity, -Infinity, true, (kind) => this.lookOf(made, kind));
  }
  /** The plants' year now: each kind's look in each half of the planet (plants.ts), their pictures' too. */
  private yearNow() {
    const at = season.phase - LAG;
    if (this.year?.at !== at || this.year.of !== ENV) {
      const blooms = worldForms().blooms;
      const [north, south] = [plantLooks(at, blooms), plantLooks(at + southLater(ENV, SEED), blooms)];
      this.year = { at, of: ENV, north, south, specks: speckLooks(north, south, this.year?.specks) };
    }
    return this.year;
  }
  /** A plant's look now, its bark and its crown, for its models' draw (`made`: their program, in use). */
  private lookOf(made: Made, kind: Kind) {
    if (!isPlant(kind)) return;
    const { gl } = this;
    const u = made.u;
    if (u.u_toneAs) {
      const { north, south } = this.yearNow();
      const [n, s] = [north[kind], south[kind]];
      gl.uniform3fv(u.u_toneAs, [...n.toneA, ...s.toneA]);
      gl.uniform3fv(u.u_toneBs!, [...n.toneB, ...s.toneB]);
      gl.uniform1fv(u.u_shares!, [n.leaves, s.leaves]);
      gl.uniform4fv(u.u_blooms!, [...n.bloom, ...s.bloom]);
      gl.uniform4fv(u.u_fruits!, [...n.fruit, ...s.fruit]);
      gl.uniform1fv(u.u_budsOf!, [n.buds, s.buds]);
    }
    this.barkOf(made, kind);
  }
  /**
   * (Its crown's size its own, however small: forest.ts holds a tree's to 0.3 m at least. One with no leaves, the lichen, has no crown: the whole of it its
   * crown, as broad as high, never darker inside.)
   */
  private barkOf(made: Made, kind: Plant) {
    const { gl } = this;
    const tree = plantOf(kind);
    const has = tree.crown.every(Number.isFinite) && tree.crownSize.every(Number.isFinite);
    if (made.u.u_bark) gl.uniform3fv(made.u.u_bark, tree.bark);
    if (made.u.u_crown) gl.uniform3fv(made.u.u_crown, has ? tree.crown : [0, 0, 0]);
    if (made.u.u_crownSize) gl.uniform3fv(made.u.u_crownSize, has ? tree.crownSize.map((v) => Math.max(0.03, v)) : [100, 100, 100]);
  }
  private depths(see: readonly number[]) {
    const { gl } = this;
    const { depth } = this.programs;
    gl.useProgram(depth.p);
    gl.uniformMatrix4fv(depth.u.u_see!, false, see);
    gl.uniform1f(depth.u.u_focal!, 0);
  }

  /** What whoever walks may meet near a place: its stumps, round posts; its rocks as they lie, their shapes with them (rockSolids.ts). */
  near(x: number, z: number): { posts: { x: number; z: number; r: number }[]; rocks: RockHere[] } {
    const [posts, rocks]: [{ x: number; z: number; r: number }[], RockHere[]] = [[], []];
    this.big.near(x, z, NEAR_ROCKS, (tx, tz, k, b) => {
      const w = b.trees.words;
      const word = w[k + 1]!;
      const [kind, size] = [kindOf(word), bigOf(word)];
      if (kind === 'stump') posts.push({ x: tx, z: tz, r: STUMP * size });
      const shape = isRock(kind) ? this.shapes[kind] : undefined;
      if (!shape) return;
      const [lx, lz] = lieOn(b.fit, w[k + 2]!);
      rocks.push({ x: tx, y: footOf(b.trees, word), z: tz, size, to: laidOf(kind, turnOf(w[k]!)[0], [-lx, 1, -lz]), shape });
    });
    return { posts, rocks };
  }
  /** Goes up as what is near enough to throw a shadow changes. */
  get changedNear() {
    return this.big.changedNear + this.small.changedNear;
  }
  /** Whether all that is drawn round a place is there. */
  thereRound(x: number, z: number, reach: number): boolean {
    return !this.reach || (!!this.pictures && this.big.thereRound(x, z, reach) && (!this.smallReach || this.small.thereRound(x, z, reach)));
  }
  moved() {
    this.big.moved();
    this.small.moved();
  }

  /** Their pictures (thingsGlsl.ts), each kind's a layer: its model seen flat from FRAMES by FRAMES ways over its ground, four times as fine as it is kept, then made smaller. */
  private paint() {
    const gl = this.gl;
    const side = FRAMES * FRAME_PX;
    const FINER = 4;
    const array = () => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.texStorage3D(gl.TEXTURE_2D_ARRAY, MIPS, gl.RGBA8, side, side, KINDS.length);
      for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
      return t;
    };
    const made = { colours: array(), ways: array() };
    const fine = [0, 1].map(() => {
      const t = gl.createTexture()!;
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texStorage2D(gl.TEXTURE_2D, 3, gl.RGBA8, side * FINER, side * FINER);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      return t;
    });
    const was = { fbo: gl.getParameter(gl.FRAMEBUFFER_BINDING) as WebGLFramebuffer | null, view: gl.getParameter(gl.VIEWPORT) as Int32Array };
    const [fbo, read, depth] = [gl.createFramebuffer()!, gl.createFramebuffer()!, gl.createRenderbuffer()!];
    gl.bindRenderbuffer(gl.RENDERBUFFER, depth);
    gl.renderbufferStorage(gl.RENDERBUFFER, gl.DEPTH_COMPONENT24, side * FINER, side * FINER);
    // (The rocks' grain and beds, told their program once: the plants' own draws no rock.)
    gl.useProgram(this.painter.p);
    this.paintsRocks(this.painter.u);
    for (const [layer, kind] of KINDS.entries()) {
      const plant = isPlant(kind);
      const { p, u } = plant ? this.plants.picture : this.painter;
      const { centre: c, radius: R } = ballOf(kind);
      gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
      fine.forEach((t, k) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + k, gl.TEXTURE_2D, t, 0));
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.RENDERBUFFER, depth);
      gl.drawBuffers([gl.COLOR_ATTACHMENT0, gl.COLOR_ATTACHMENT1]);
      gl.viewport(0, 0, side * FINER, side * FINER);
      for (const cap of [gl.BLEND, gl.CULL_FACE, gl.POLYGON_OFFSET_FILL]) gl.disable(cap);
      gl.enable(gl.DEPTH_TEST);
      gl.depthMask(true);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.useProgram(p);
      if (plant) {
        gl.uniform1f(u.u_scale!, scaleOf(kind));
        gl.uniform3fv(u.u_meanLeaf!, meanLeafOf(kind));
        const l = pictureLook(kind, worldForms().blooms);
        const look = lookNow([l, l, l, l], 0);
        gl.uniform3fv(u.u_toneA!, look.toneA);
        gl.uniform3fv(u.u_toneB!, look.toneB);
        gl.uniform1f(u.u_leaves!, look.leaves);
        gl.uniform4fv(u.u_bloom!, look.bloom);
        gl.uniform4fv(u.u_fruit!, look.fruit);
        gl.uniform1f(u.u_buds!, look.buds);
        this.barkOf(this.plants.picture, kind);
      } else {
        gl.uniform2i(u.u_pair!, ...(PAIRS[kind] as [number, number]));
        // (The bush is a plant, pictured by the plants' program: none here.)
        gl.uniform1f(u.u_bush!, 0);
        gl.uniform1f(u.u_rocky!, isRock(kind) ? 1 : 0);
        gl.uniform1f(u.u_wide!, (2 * R) / FRAME_PX);
      }
      const list = this.listOf(this.sets[(BIG as readonly Kind[]).includes(kind) ? 'big' : 'small'], kind)!;
      gl.bindVertexArray(list.vao);
      const base = list.mesh.flora ? 4 : 3;
      for (let i = base; i < base + 3; i++) gl.disableVertexAttribArray(i);
      for (let j = 0; j < FRAMES; j++)
        for (let i = 0; i < FRAMES; i++) {
          const { way, right, up } = frameAt(i, j);
          gl.viewport(i * FRAME_PX * FINER, j * FRAME_PX * FINER, FRAME_PX * FINER, FRAME_PX * FINER);
          const m = new Float32Array(16);
          for (let k = 0; k < 3; k++) [m[k * 4], m[k * 4 + 1], m[k * 4 + 2]] = [right[k]! / R, up[k]! / R, -way[k]! / (2 * R)];
          const dot = (a: V3) => a[0] * c[0] + a[1] * c[1] + a[2] * c[2];
          [m[12], m[13], m[14], m[15]] = [-dot(right) / R, -dot(up) / R, dot(way) / (2 * R), 1];
          gl.uniformMatrix4fv(u.u_view!, false, m);
          gl.uniform3f(u.u_right!, ...right);
          gl.uniform3f(u.u_up!, ...up);
          gl.drawElements(gl.TRIANGLES, list.mesh.count, list.mesh.index, 0);
        }
      for (let i = base; i < base + 3; i++) gl.enableVertexAttribArray(i);
      gl.bindVertexArray(null);
      gl.bindFramebuffer(gl.FRAMEBUFFER, read);
      gl.drawBuffers([gl.COLOR_ATTACHMENT0]);
      fine.forEach((t, k) => {
        gl.bindTexture(gl.TEXTURE_2D, t);
        gl.generateMipmap(gl.TEXTURE_2D);
        gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, Math.log2(FINER));
        gl.bindTexture(gl.TEXTURE_2D_ARRAY, k ? made.ways : made.colours);
        gl.copyTexSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, layer, 0, 0, side, side);
      });
    }
    for (const t of [made.colours, made.ways]) {
      gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
      gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
    }
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, null);
    gl.bindTexture(gl.TEXTURE_2D, null);
    fine.forEach((t) => gl.deleteTexture(t));
    [fbo, read].forEach((b) => gl.deleteFramebuffer(b));
    gl.deleteRenderbuffer(depth);
    gl.bindFramebuffer(gl.FRAMEBUFFER, was.fbo);
    gl.viewport(was.view[0]!, was.view[1]!, was.view[2]!, was.view[3]!);
    this.pictures = made;
  }

  dispose() {
    const gl = this.gl;
    this.big.dispose();
    this.small.dispose();
    for (const set of Object.values(this.sets)) for (const l of Object.values(set.lists)) [gl.deleteVertexArray(l.vao), gl.deleteBuffer(l.places)];
    for (const m of [...Object.values(this.full), ...Object.values(this.rough)]) [gl.deleteBuffer(m.corners), gl.deleteBuffer(m.triangles)];
    gl.deleteVertexArray(this.points);
    this.unpaint();
    this.bedrock = null;
    this.come = null;
    this.grain?.forEach((t) => gl.deleteTexture(t));
  }
}
/** A model told the card: its corners, its triangles (a plant's may need more than 16 bits). */
type Shared = { corners: Float32Array; triangles: Uint16Array | Uint32Array };
/** A model's corners told once each, however many faces share them (so many numbers each: 9 a thing's, STRIDE a plant's); once a page each (a scene made
 * again over another world: docs/ONE_SYSTEM_PLAN.md phase 3). */
const sharedOf = new Map<number, WeakMap<Float32Array, Shared>>();
let farBush: Float32Array | null = null;
function shared(mesh: Float32Array, stride = 9): Shared {
  const of = sharedOf.get(stride) ?? new WeakMap<Float32Array, Shared>();
  sharedOf.set(stride, of);
  const kept = of.get(mesh);
  if (kept) return kept;
  const made = shareCorners(mesh, stride);
  of.set(mesh, made);
  return made;
}
function shareCorners(mesh: Float32Array, stride: number): Shared {
  const seen = new Map<string, number>();
  const corners: number[] = [];
  const n = mesh.length / stride;
  const triangles = n > 65535 ? new Uint32Array(n) : new Uint16Array(n);
  for (let i = 0; i < n; i++) {
    const v = mesh.subarray(i * stride, i * stride + stride);
    const key = v.join();
    let at = seen.get(key);
    if (at === undefined) {
      seen.set(key, (at = corners.length / stride));
      corners.push(...v);
    }
    triangles[i] = at;
  }
  return { corners: new Float32Array(corners), triangles };
}

/** A picture's way over the ground (i, j of FRAMES each way) and its frame: thingsGlsl.ts wayOf, frameOf (glTrees.ts OCTAHEDRON). */
export function frameAt(i: number, j: number): { way: V3; right: V3; up: V3 } {
  const [u, v] = [i, j].map((k) => -1 + (2 * k) / (FRAMES - 1)) as [number, number];
  const [x, z] = [(u + v) / 2, (u - v) / 2];
  const y = 1 - Math.abs(x) - Math.abs(z);
  const n = Math.hypot(x, y, z);
  const way: V3 = [x / n, y / n, z / n];
  const flat = Math.hypot(way[0], way[2]);
  const right: V3 = flat < 1e-4 ? [1, 0, 0] : [way[2] / flat, 0, -way[0] / flat];
  return { way, right, up: [way[1] * right[2] - way[2] * right[1], way[2] * right[0] - way[0] * right[2], way[0] * right[1] - way[1] * right[0]] };
}

/** What says which of a block's things the gate keeps off (land.ts clearBy): none in its ring, at its DHD or where the kawoosh comes out; none where it is far. */
export function thingsAtGate(b: BlockAt, which: Which): ((place: number, kind: Kind, size: number) => boolean) | null {
  const at = atGateBy(b, which === 'small' ? FINE : 1);
  return at && ((place, kind, size) => at(place, (d) => d[1] <= 0 || clearBy(d[0] * points.radius, d[2] * points.radius, which === 'small' ? SMALL_ROOM : ROOMS[kind as (typeof BIG)[number]] * size)));
}

/**
 * How far the card's things are from the processor's (thingPlaces.ts thingsIn), as glWoods.ts compareTrees: of the `most` nearest blocks held with some, how many each
 * has, how many only one of the two has, how many are another kind or of another size, how far apart their feet's heights are, m.
 */
export function compareThings(which: Which, most = 1): { block: string; card: number; processor: number; cardAlone: number; processorAlone: number; other: number; worst: number; mean: number }[] {
  const held = Things.last?.[which].nearest(most) ?? [];
  return held.map((b) => {
    const raw = new Uint32Array(BLOCK * BLOCK * RAW);
    const n = BLOCK / TILE;
    for (let t = 0; t < TILES; t++) thingsIn(which, b.face, b.i * n + (t % n), b.j * n + Math.floor(t / n), raw);
    const own = gatheredThings(raw, thingsAtGate(b, which));
    const read = (t: Trees) => new Map(Array.from({ length: t.words.length / LAIN }, (_, i) => [t.words[LAIN * i]!, [t.words[LAIN * i + 1]!, t.words[LAIN * i + 2]!, t.words[LAIN * i + 3]!]] as const));
    const [card, processor] = [read(b.trees), read(own)];
    let [cardAlone, other, worst, sum, both] = [0, 0, 0, 0, 0];
    for (const [place, [kept, lies, snow]] of card) {
      const mine = processor.get(place);
      if (!mine) cardAlone++;
      else {
        both++;
        if (mine[0]! >>> 24 !== kept >>> 24 || Math.abs(((mine[0]! >>> 16) & 255) - ((kept >>> 16) & 255)) > 255 / SIZE_STEPS + 0.5 || mine[1]! >>> 24 !== lies >>> 24 || mine[2]! >>> 18 !== snow >>> 18) other++;
        const d = Math.abs(footOf(own, mine[0]!) - footOf(b.trees, kept));
        worst = Math.max(worst, d);
        sum += d;
      }
    }
    return { block: b.key, card: card.size, processor: processor.size, cardAlone, processorAlone: processor.size - both, other, worst, mean: sum / Math.max(1, both) };
  });
}
/** How small one is drawn at the least, px (thingsGlsl.ts): for the "?" of how far they are. */
export const LEAST_PX = LEAST.to;
