// The woods round the eye (docs/land-up-close-plan/12-the-trees.md): their trees, every one, worked out by the graphics card a
// block at a time (treePlacesGlsl.ts; treePlaces.ts tells the rule) and kept (glLattice.ts): on the card for what is
// drawn, here for what asks where they are (the near trees' models, the shadows, the trunks one bumps into).
import { COMES, EACH, atGateBy, fallen, Lattice, WHAT, type BlockAt, type Kept, type Made, type Run as RunOf } from './glLattice.ts';
import { Skyline } from './skyline.ts';
import { MAKER_VS } from './terrainGlsl.ts';
import { BLOCK, CLIMB, footOf, gateClear, gathered, PATCHES, RAW, SIZES, TILE, TILES, treeOf, treesIn, WORDS, type Trees } from './treePlaces.ts';
import { GROWN_FS, ROOF_FS, ROOF_SIDE, TREES_SIDE, UNDER_FS } from './treePlacesGlsl.ts';
import { BORDER, UNDER_ROUND } from './treeStands.ts';
import { worldTrees } from './worldBlock.ts';

export { COMES };
/**
 * A block of them kept (glLattice.ts Kept); how near its tiles' middles their sides come, how high over its lowest foot each tile hides what is behind it
 * (`solidOf`).
 */
export type Block = Kept & { half: number; solid: Float32Array };
export type Run = RunOf<Block>;

/**
 * How high over its lowest foot each tile of a block hides what is behind it, m: `wood` where it is a thick wood all over, its ground alone where trees stand all
 * over it (so many a patch, 108 in a full wood: its lowest foot is near its lowest ground), nothing else (-1).
 */
const SOLID = { wood: 8, thick: 70, some: 6 } as const;
function solidOf(trees: Trees): Float32Array {
  return Float32Array.from({ length: TILES }, (_, t) => {
    let least = Infinity;
    for (let k = t * EACH; k < (t + 1) * EACH; k++) least = Math.min(least, trees.ends[k + 1]! - trees.ends[k]!);
    return least >= SOLID.thick ? SOLID.wood : least >= SOLID.some ? 0 : -1;
  });
}
/** How much higher or lower than it is the land may be drawn, in shares of how far apart its points are there (glTerrain.ts `apart`): a crest between two of them. */
const LOOSE = 0.4;
/** Tiles nearer than this, m, hide what is behind them wherever the eye looks. */
const HIDES = 1500;
/** The tallest tree of its world, m, over its foot, at its biggest, and how far the widest crown goes round it: an ancient one's, a third higher than the grown, seven tenths wider (ageing.ts). */
const tallest = () => {
  const all = Object.values(worldTrees()?.species ?? {}).map((s) => s.genes), most = SIZES[0] + SIZES[1];
  return { tall: Math.max(16, ...all.map((g) => 1.35 * g.tall * most)), wide: Math.max(9, ...all.map((g) => 0.9 * g.wide * most)) };
};
/** Tiles farther than this, m, are drawn together where they lie side by side: past their impostors (forest.ts DOTS). */
const TOGETHER = 1200;
/** Trees farther than this from the eye throw no shadow there is a map of, m (glTrial.ts FAR_REACH and more). */
const SHADED = 700;
export class Woods extends Lattice<Block> {
  private readonly roof: Made;
  private readonly under: Made;
  private grown: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  private roofed: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  private stood: { tex: WebGLTexture; fbo: WebGLFramebuffer } | null = null;
  /** This beat's tiles round the eye (`look`), those seen among them, what hides what. */
  private readonly tiles: { block: Block; t: number; off: number; r: number; dx: number; dz: number; over: number; shown: boolean }[] = [];
  private readonly seen: (typeof this.tiles)[number][] = [];
  private readonly skyline = new Skyline();

  /** The one made last (compareTrees). */
  static last: Woods | null = null;
  /** (`grows`: what works out what may stand in a lattice's cells, glThings.ts's too: `maker`.) */
  constructor(gl: WebGL2RenderingContext, compile: (vs: string, fs: string) => Made, grows: Made) {
    super(gl, grows, { fine: 1, words: WORDS, ...tallest(), near: SHADED });
    Woods.last = this;
    this.roof = compile(MAKER_VS, ROOF_FS);
    this.under = compile(MAKER_VS, UNDER_FS);
  }
  static maker = (compile: (vs: string, fs: string) => Made): Made => compile(MAKER_VS, GROWN_FS);

  protected get ready() {
    return !!this.grows.p && !!this.roof.p && !!this.under.p;
  }
  protected work(b: BlockAt, setLand: (made: Made) => void): readonly [number, number] {
    const gl = this.gl;
    this.grown ??= this.target(TREES_SIDE);
    this.roofed ??= this.target(ROOF_SIDE);
    this.stood ??= this.target(BLOCK);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.grown.fbo);
    const metrics = this.grow(b, WHAT.trees, setLand, BORDER);
    const bound = gl.getParameter(gl.TEXTURE_BINDING_2D) as WebGLTexture | null, last = BLOCK / TILE - 1;
    // The roof's, with some round the block; then, by those, the lower storey's (treeStands.ts).
    for (const [made, from, into, round] of [[this.roof, this.grown, this.roofed, UNDER_ROUND], [this.under, this.roofed, this.stood, 0]] as const) {
      const s = made.u;
      gl.useProgram(made.p);
      gl.uniform1i(s.u_face!, b.face);
      gl.uniform2i(s.u_first!, b.i * BLOCK - round, b.j * BLOCK - round);
      gl.uniform1i(s.u_grown!, 0);
      gl.bindFramebuffer(gl.FRAMEBUFFER, into.fbo);
      gl.bindTexture(gl.TEXTURE_2D, from.tex);
      this.each(b, (_, __, a, c) => {
        gl.viewport(a ? round + a * TILE : 0, c ? round + c * TILE : 0, TILE + (a ? 0 : round) + (a === last ? round : 0), TILE + (c ? 0 : round) + (c === last ? round : 0));
        gl.uniform3f(s.u_metric!, ...metrics[c * (BLOCK / TILE) + a]!);
        gl.drawArrays(gl.TRIANGLES, 0, 3);
      });
    }
    gl.bindTexture(gl.TEXTURE_2D, bound);
    return [0, 0];
  }
  protected gather(b: BlockAt, raw: Uint32Array): Trees {
    return gathered(raw, atGate(b));
  }
  protected held(b: Kept): Block {
    return { ...b, half: 0, solid: solidOf(b.trees) };
  }
  protected override place(b: Block) {
    super.place(b);
    const [sx, sz, tx, tz] = [b.fit[2]!, b.fit[3]!, b.fit[4]!, b.fit[5]!];
    b.half = Math.abs(sx * tz - sz * tx) / Math.max(Math.hypot(sx, sz), Math.hypot(tx, tz)) / (BLOCK / TILE);
  }

  /**
   * This beat: which of their tiles the eye sees, the nearest first (`isSeen`: a ball in the view), but those wholly behind nearer hills and woods (skyline.ts).
   * Their balls fall away with the planet's round, as their trees do (treePlacesGlsl.ts treeAt). `apart`: how far apart the points of the land drawn may be, a
   * metre off the eye (glTerrain.ts).
   */
  look(eye: { x: number; y: number; z: number }, isSeen: (x: number, y: number, z: number, r: number) => boolean, apart: number) {
    const { tiles, seen, skyline } = this;
    let n = 0;
    for (const b of this.blocks.values()) {
      if (!b.many) continue;
      const far = Math.hypot(b.ball[0] - eye.x, b.ball[2] - eye.z);
      if (far - b.ball[3] > HIDES && !isSeen(b.ball[0], b.ball[1] - fallen(far), b.ball[2], b.ball[3])) continue;
      for (let t = 0; t < TILES; t++) {
        const [x, y, z, r] = [b.balls[4 * t]!, b.balls[4 * t + 1]!, b.balls[4 * t + 2]!, b.balls[4 * t + 3]!];
        if (r < 0) continue;
        const [dx, dz] = [x - eye.x, z - eye.z];
        const along = Math.hypot(dx, dz);
        const fall = fallen(along);
        const shown = isSeen(x, y - fall, z, r);
        // (Those near but out of the view, under its edge, hide what is behind them too.)
        if (!shown && along > HIDES) continue;
        const s = (tiles[n++] ??= { block: b, t: 0, off: 0, r: 0, dx: 0, dz: 0, over: 0, shown: false });
        s.block = b;
        s.t = t;
        s.off = Math.hypot(dx, y - fall - eye.y, dz);
        s.r = r;
        s.dx = dx;
        s.dz = dz;
        s.over = -fall - eye.y;
        s.shown = shown;
      }
    }
    tiles.length = n;
    tiles.sort((a, b) => a.off - b.off);
    skyline.clear();
    seen.length = 0;
    let inView = 0;
    for (const s of tiles) {
      const { block: b, t } = s;
      if (s.shown) inView++;
      // (The land drawn far off is not as high nor as low as it is: drawnLand.ts.)
      const loose = LOOSE * apart * s.off;
      if (s.shown && !skyline.hides(s.dx, s.dz, s.r, b.trees.tiles[2 * t + 1]! + this.own.tall + s.over + loose)) seen.push(s);
      if (b.solid[t]! >= 0) skyline.stands(s.dx, s.dz, b.half, b.trees.tiles[2 * t]! + b.solid[t]! + s.over - loose);
    }
    this.counts.inView = inView;
    this.counts.hidden = inView - seen.length;
    this.lookedFrom = { ...eye, apart };
  }
  /** Where the eye was as they last looked (`look`), and how far apart the points of the land drawn were; null: they have not this beat (`blind`). */
  private lookedFrom: { x: number; y: number; z: number; apart: number } | null = null;
  /** They have not looked this beat: nothing is hidden by them (`hides`). */
  blind() {
    this.lookedFrom = null;
  }
  /**
   * Whether a ball, its middle and how far round it, m, is wholly behind their thick woods as they were seen this beat (`look`): rocks, plants and grass are not
   * drawn there (the owner's request, 2026-12-13). On the safe side: it is taken as high as the land drawn may make it, and as not falling away with the round.
   */
  hides(x: number, y: number, z: number, r: number): boolean {
    const e = this.lookedFrom;
    if (!e) return false;
    const [dx, dz] = [x - e.x, z - e.z];
    return this.skyline.behind(dx, dz, r, y + r - e.y + LOOSE * e.apart * Math.hypot(dx, y - e.y, dz));
  }
  /** What is drawn of those seen (`look`) from `beyond` to `within` m of the eye, the nearest first: far off, where their order hardly matters, those side by side in a block together. */
  inView(within: number, beyond: number): Run[] {
    const out: Run[] = [];
    const last = new Map<Block, Run>();
    for (const { block, t, off, r } of this.seen) {
      if (off - r >= within || off + r <= beyond) continue;
      const [first, end] = [block.trees.ends[t * EACH]!, block.trees.ends[(t + 1) * EACH]!];
      if (end === first) continue;
      const was = off > TOGETHER ? last.get(block) : undefined;
      if (was && was.first + was.count === first) Object.assign(was, { count: end - was.first, from: Math.min(was.from, off - r), to: Math.max(was.to, off + r) });
      else if (was && end === was.first) Object.assign(was, { first, count: was.count + end - first, from: Math.min(was.from, off - r), to: Math.max(was.to, off + r) });
      else {
        const run = { block, first, count: end - first, from: off - r, to: off + r };
        out.push(run);
        if (off > TOGETHER) last.set(block, run);
      }
    }
    return out;
  }
  /** Their patches whose ball is in (`isIn`: a shadow's map's), side by side together. */
  patches(isIn: (x: number, y: number, z: number, r: number) => boolean): Run[] {
    const out: Run[] = [];
    for (const b of this.blocks.values()) {
      if (!b.many || !isIn(...b.ball)) continue;
      for (let t = 0; t < TILES; t++) {
        const [x, y, z, r] = [b.balls[4 * t]!, b.balls[4 * t + 1]!, b.balls[4 * t + 2]!, b.balls[4 * t + 3]!];
        if (r < 0 || !isIn(x, y, z, r)) continue;
        for (let k = t * EACH; k < (t + 1) * EACH; k++) {
          const [first, end] = [b.trees.ends[k]!, b.trees.ends[k + 1]!];
          if (end === first || !isIn(b.middles[2 * k]!, y, b.middles[2 * k + 1]!, Math.hypot(b.patch, (b.trees.tiles[2 * t + 1]! - b.trees.tiles[2 * t]! + this.own.tall) / 2) + this.own.wide)) continue;
          const was = out[out.length - 1];
          if (was && was.block === b && was.first + was.count === first) was.count = end - was.first;
          else out.push({ block: b, first, count: end - first, from: 0, to: Infinity });
        }
      }
    }
    return out;
  }

  override dispose() {
    super.dispose();
    for (const t of [this.grown, this.roofed, this.stood]) if (t) [this.gl.deleteTexture(t.tex), this.gl.deleteFramebuffer(t.fbo)];
  }
}

/**
 * How far the card's trees are from the processor's (treePlaces.ts treesIn): of the `most` nearest blocks held with trees, how many trees each has, how many only
 * one of the two has, how many are another tree or of another size, how far their feet's heights are, m, how far apart at most their grounds' climbs are. From a script (`Woods.last`): some seconds a block. The
 * two never agree to the last bit (32 bits against 64): a tree in some thousands on its chance's very edge; a rule changed in one alone shows as hundreds.
 */
export function compareTrees(most = 1): { block: string; card: number; processor: number; cardAlone: number; processorAlone: number; other: number; worst: number; mean: number; climb: number }[] {
  const held = Woods.last?.nearest(most) ?? [];
  return held.map((b) => {
    const raw = new Uint32Array(BLOCK * BLOCK * RAW);
    const n = BLOCK / TILE;
    for (let t = 0; t < TILES; t++) treesIn(b.face, b.i * n + (t % n), b.j * n + Math.floor(t / n), raw);
    const own = gathered(raw, atGate(b));
    const read = (t: Trees) => new Map(Array.from({ length: t.words.length / WORDS }, (_, i) => [t.words[WORDS * i]!, [t.words[WORDS * i + 1]!, t.words[WORDS * i + 2]!]] as const));
    const [card, processor] = [read(b.trees), read(own)];
    let [cardAlone, other, worst, sum, both, steepest] = [0, 0, 0, 0, 0, 0];
    for (const [place, [kept, lies]] of card) {
      const [mine, myLies] = processor.get(place) ?? [];
      if (mine === undefined || myLies === undefined) cardAlone++;
      else {
        both++;
        // (A step of size either way: rounded; of how its ground lies, too: the processor has its slope over 10 m, the card over two cells.)
        if (treeOf(mine) !== treeOf(kept) || myLies >>> 24 !== lies >>> 24 || Math.abs(((mine >>> 16) & 127) - ((kept >>> 16) & 127)) > 1) other++;
        steepest = Math.max(steepest, Math.abs((lies & 255) - (myLies & 255)), Math.abs(((lies >>> 8) & 255) - ((myLies >>> 8) & 255)));
        const d = Math.abs(footOf(own, mine) - footOf(b.trees, kept));
        worst = Math.max(worst, d);
        sum += d;
      }
    }
    return { block: b.key, card: card.size, processor: processor.size, cardAlone, processorAlone: processor.size - both, other, worst, mean: sum / Math.max(1, both), climb: steepest / CLIMB.steps };
  });
}
(globalThis as { compareTrees?: typeof compareTrees }).compareTrees = compareTrees;
/** What says which of a block's trees the gate keeps off (treePlaces.ts gateClear), asked only of those near it; none where it is far. */
export function atGate(b: BlockAt): ((place: number, tree: number, size: number) => boolean) | null {
  const at = atGateBy(b, 1);
  return at && ((place, tree, size) => at(place, (d) => gateClear(d, tree, size)));
}
