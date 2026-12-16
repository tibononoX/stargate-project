// Play in 3D's far grass as pictures (the owner's idea, 2026-12-12: one picture for dozens of blades): past the near blades (turf.ts), tufts painted in code as
// the page loads, each on a card that faces the eye. There a blade is a pixel wide and a few high: its three corners and the graphics card's work on its
// edges cost ten times what a card does. A tuft looks the same from every side, so one picture of each does (no set of them from every way round). In rings
// round the eye, each twice as far out as the last, its cards twice as wide; each card's numbers worked out once (turf.ts TUFT_VS), kept till its cell is made
// again or what they were worked out from changes (the season). In metres.
import { seededRandom } from '@stargate/shared';
import { isSeen, type Plane } from './cull.ts';
import { bigHeight, coversAt, groundSquare, groundVersion, packCovers, type Covered } from './land.ts';

/** Where the near blades end and the cards begin, m (turf.ts REACH). */
export const CARDS_FROM = 32;
/**
 * The pictures, their blades by the near ones' own rules (turf.ts bladeVs), so that nothing shows where the cards take over (the owner, 2026-12-12: the first
 * ones, lower and more contrasted, had drawn a line round whoever walks): so many of each kind, a kind for each ring, the last for all past it. Each a
 * patch of meadow seen from the side: how wide it is, m (its card's, scale 1 in the first ring, twice as much a ring farther), so many rows of tufts one
 * behind the other (`rows`) with so many tufts a row (`tufts`), a blade as high as that share of the picture (`blade`), how much wider its blades are than
 * at one's feet (`wider`), how much one tuft's brightness is another's (`apart`: more the smaller they are to the eye), how deep the patch is, m (`deep`).
 * Their size (texels); blades a tuft; how much higher than a tuft's mean blade its highest is; a blade's usual height, m.
 */
export const CARDS = {
  each: 8,
  kinds: [
    { across: 1, rows: 1, tufts: 4, blade: 1, wider: 2, apart: 0.16, deep: 0 },
    { across: 2, rows: 2, tufts: 8, blade: 0.8, wider: 3, apart: 0.24, deep: 1 },
    { across: 4, rows: 4, tufts: 11, blade: 0.55, wider: 4.5, apart: 0.32, deep: 3 },
    { across: 8, rows: 8, tufts: 15, blade: 0.35, wider: 6.75, apart: 0.4, deep: 7 },
  ],
  wide: 128,
  high: 64,
  blades: 6,
  over: 1.35,
  tall: 0.24,
} as const;
/** Each grass type its own pictures (terrain rule 9, decision 12: the same grass at every distance): GRASSES' order, each its kinds, each kind its CARDS.each. */
const LAYERS = (): number => GRASS_NAMES.length * CARDS.each * CARDS.kinds.length;
const kindOf = (r: number) => CARDS.kinds[Math.min(r, CARDS.kinds.length - 1)]!;
/** Their texture unit (after the sky's, glSky360.ts MANY_UNIT). */
export const CARD_UNIT = 22;
/**
 * A blade's brightness at its foot and at its tip (turf.ts bladeVs): its ground's on the whole, as a field of them is seen, mostly their tips (measured on
 * the gate's meadow from a walker's eye, 2026-12-12: some 10 % brighter than their ground with their mean over a whole blade the ground's). And the most a
 * picture's texel holds of it.
 */
export const BLADE_TONE = [0.74, 1.22] as const;
export const TONE_MOST = 2;
/** A picture's brightness on the whole: its ground's once seen among the others, its darker foot behind those before it (measured as the blades'). */
export const CARD_TONE = 0.94;

/** A blade in a picture: where it stands, how tall, how wide half of it is, how far its tip leans (shares of the picture), its brightness; a seed stem's, a dead one's. */
type Stem = { at: number; foot: number; tall: number; half: number; lean: number; shade: number; stem: boolean; dead: boolean };
/**
 * A picture's blades, those behind first: its rows from the farthest, the highest in it, to the nearest, along its foot; by its grass's numbers (GRASSES, as the
 * near blades have them: turf.ts bladeVs): so many tufts as it grows thick, in its bunches, its blades as wide and leaning, so many seed stems, taller and thin,
 * so many dead.
 */
function stemsOf(random: () => number, { across, rows, tufts, blade, wider, apart }: (typeof CARDS.kinds)[number], g: (typeof GRASSES)[Grass] = GRASSES.meadow, own: () => number = random): Stem[] {
  // (Its bunches: a few places a picture its tufts gather round, as many of them as it grows in bunches. Its grass's own draws from their own stream: `own`.)
  const bunches = [own(), own(), own()];
  const many = Math.max(1, Math.round(tufts * Math.min(1.3, Math.max(0.5, g.thick))));
  return Array.from({ length: rows }, (_, k) => {
    const row = rows - 1 - k;
    return Array.from({ length: many }, () => {
      // (Where it happens to be, each tuft its own brightness.)
      const loose = random();
      const [middle, shade] = [loose + (own() < g.clumps ? bunches[Math.floor(own() * 3)]! + (0.12 * (own() - 0.5)) / across - loose : 0), 1 + apart * (random() - 0.5)];
      const foot = rows > 1 ? ((1 - blade) * (row + (row ? 0.8 * (random() - 0.5) : 0.4 * random()))) / (rows - 1) : 0;
      return Array.from({ length: CARDS.blades }, (_, b): Stem => {
        // (A near blade: its place in its tuft, any way round, as wide as it then looks, leaning the way it faces, its height, its brightness.)
        const turn = 2 * Math.PI * random();
        const [stem, dead] = [own() < g.heads, own() < g.dead];
        const high = (0.65 + 0.7 * random()) * (stem ? 1.4 : 1);
        const bends = (0.25 + 0.5 * random()) * g.lean;
        const half = ((0.011 + 0.007 * random()) * 1.15 * wider * g.wide * Math.max(0.2, Math.abs(Math.sin(turn)))) / across;
        const lean = (Math.cos(turn) * Math.min(1, bends) * high * CARDS.tall) / across;
        // (Never over the picture's sides or top.)
        const at = Math.min(1 - half - Math.max(0, lean), Math.max(half - Math.min(0, lean), middle + (0.11 * Math.sqrt(wider) * (random() - 0.5)) / across));
        // (A seed stem's head never cut off at the picture's top.)
        const tall = Math.min(0.96, ((blade * high) / CARDS.over) * (1 - 0.22 * Math.min(1, bends) ** 2));
        return { at: Math.min(1, Math.max(0, at)), foot: Math.min(Math.max(0, foot), (stem ? 0.96 : 1) - tall), tall, half, lean, shade: shade * (0.94 + 0.12 * random()), stem, dead };
      });
    })
      .flat()
      .sort((a, b) => b.tall - a.tall);
  }).flat();
}
/**
 * How straw a pixel is, 0 to 1 (its pictures' third channel): a dead blade's, a seed stem's stalk going pale up its length, its head; its head brighter too
 * (HEAD_LIGHT: straw that much brighter is a head's colour, HEAD_TONE). The card mixes its grass's colour to STRAW_TONE by it (glTrial.ts), as the blades do.
 */
export const DRY = { dead: 0.7, stalk: 0.25, head: 0.95 } as const;
export const HEAD_LIGHT = 1.3;
/** Where up a seed stem its head begins (turf.ts bladeVs: its last triangle, from 0.7). */
const HEAD_FROM = 0.7;
/**
 * The pictures, one after another, each grass type's (GRASSES' order) kinds and their CARDS.each: rows from the ground up, four bytes a texel: its blades'
 * brightness (over TONE_MOST), how far up its blade it is, how straw (DRY), each times how much of the texel is covered, and that cover. Each blade's edges
 * worked out along each of four lines a texel high. Each as bright on the whole: CARD_TONE.
 */
export function cardPictures(first = 0, end = LAYERS()): Uint8Array<ArrayBuffer> {
  // (Painted once a page: a scene made again over another world paints none again, docs/ONE_SYSTEM_PLAN.md phase 3.)
  const key = `${first}:${end}`;
  const kept = paintedCards.get(key);
  if (kept) return kept;
  const made = paintCards(first, end);
  paintedCards.set(key, made);
  return made;
}
const paintedCards = new Map<string, Uint8Array<ArrayBuffer>>();
function paintCards(first: number, end: number): Uint8Array<ArrayBuffer> {
  const { each, kinds, wide, high } = CARDS;
  const out = new Uint8Array((end - first) * wide * high * 4);
  const LINES = 4;
  const lines = new Float32Array(wide * high * LINES * 4);
  for (let layer = first; layer < end; layer++) {
    lines.fill(0);
    const [grass, kind, variant] = [Math.floor(layer / (each * kinds.length)), Math.floor(layer / each) % kinds.length, layer % each];
    // (A meadow's pictures from the draws they had.)
    for (const s of stemsOf(seededRandom(5153, grass ? 1000 * grass + kind * each + variant : kind * each + variant), kinds[kind]!, GRASSES[GRASS_NAMES[grass]!], seededRandom(5154, layer)))
      for (let l = Math.ceil(s.foot * high * LINES - 0.5); l < high * LINES; l++) {
        const t = ((l + 0.5) / (high * LINES) - s.foot) / s.tall;
        if (t >= 1) break;
        const middle = (s.at + s.lean * t * t) * wide;
        // (A seed stem thin, its head a panicle widest at its foot, on its last 30 %.)
        const head = s.stem && t >= HEAD_FROM;
        const half = s.half * (s.stem ? (head ? 2.6 * (1 - (t - HEAD_FROM) / (1 - HEAD_FROM)) : 0.35) : 1 - t) * wide;
        const tone = (BLADE_TONE[0] + (BLADE_TONE[1] - BLADE_TONE[0]) * t) * s.shade * (head ? HEAD_LIGHT : 1);
        const dry = head ? DRY.head : s.dead ? DRY.dead : s.stem ? DRY.stalk * t : 0;
        for (let x = Math.max(0, Math.floor(middle - half)); x <= Math.min(wide - 1, Math.floor(middle + half)); x++) {
          const cover = Math.max(0, Math.min(x + 1, middle + half) - Math.max(x, middle - half));
          const at = (l * wide + x) * 4;
          lines[at] = lines[at]! * (1 - cover) + tone * cover;
          lines[at + 1] = lines[at + 1]! * (1 - cover) + t * cover;
          lines[at + 2] = lines[at + 2]! * (1 - cover) + dry * cover;
          lines[at + 3] = lines[at + 3]! * (1 - cover) + cover;
        }
      }
    let [tones, cover] = [0, 0];
    for (let k = 0; k < lines.length; k += 4) [tones, cover] = [tones + lines[k]!, cover + lines[k + 3]!];
    const scales = [(CARD_TONE * cover) / Math.max(1e-6, tones * TONE_MOST), 1, 1, 1];
    for (let row = 0; row < high; row++)
      for (let x = 0; x < wide; x++)
        for (let to = 0; to < 4; to++) {
          let sum = 0;
          for (let l = 0; l < LINES; l++) sum += lines[((row * LINES + l) * wide + x) * 4 + to]!;
          out[(((layer - first) * high + row) * wide + x) * 4 + to] = Math.round(255 * Math.min(1, (sum / LINES) * scales[to]!));
        }
  }
  return out;
}
/** A grass type's pictures, so many to paint: GRASS_NAMES' order. */
export const PER_GRASS = CARDS.each * CARDS.kinds.length;
/** A grass type's straw share on the whole, as its pictures (`pictures`: its PER_GRASS) have it by their cover: the flat colour its cards melt into far off (cardVs u_dryOf). */
export function dryMean(pictures: Uint8Array): number {
  let [dry, cover] = [0, 0];
  for (let k = 0; k < pictures.length; k += 4) [dry, cover] = [dry + pictures[k + 2]!, cover + pictures[k + 3]!];
  return cover ? dry / cover : 0;
}

/**
 * The pictures' texture on their unit (CARD_UNIT), none of them painted yet (FarGrass paints them, a grass type a beat: 66 ms each, 460 all at once).
 * Read with their smaller copies.
 */
function cardTexture(gl: WebGL2RenderingContext): WebGLTexture {
  const { wide, high } = CARDS;
  const unit = gl.getParameter(gl.ACTIVE_TEXTURE) as number;
  gl.activeTexture(gl.TEXTURE0 + CARD_UNIT);
  const texture = gl.createTexture()!;
  gl.bindTexture(gl.TEXTURE_2D_ARRAY, texture);
  gl.texStorage3D(gl.TEXTURE_2D_ARRAY, Math.floor(Math.log2(Math.max(wide, high))) + 1, gl.RGBA8, wide, high, LAYERS());
  for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]] as const) gl.texParameteri(gl.TEXTURE_2D_ARRAY, k, v);
  // (Far off a card is many pixels wide and hardly one high: its blades kept apart across it, where the card filters that way.)
  const aniso = gl.getExtension('EXT_texture_filter_anisotropic');
  if (aniso) gl.texParameterf(gl.TEXTURE_2D_ARRAY, aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(8, gl.getParameter(aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT) as number));
  gl.activeTexture(unit);
  return texture;
}

/**
 * What a tuft's numbers are, in their order (turf.ts TUFT_VS): where its root stands (x, y, z) and how much wider its blades are (a card: its scale); how
 * tall it is (none where it doesn't grow), its turn, its chance, its gust's phase; its colour, and how much of it grows; its ground's lie there (x, z), and
 * how much of it is there so far from the eye (a near tuft's: a card's is worked out as it is drawn).
 */
export const TUFT_FEEDBACK = ['t_root', 't_form', 't_tone', 't_lie'] as const;
/** Each one's floats, and all of a tuft's. */
export const TUFT_SIZES = [4, 4, 4, 4] as const;
export const TUFT = TUFT_SIZES.reduce((a, b) => a + b, 0);
/** A tuft's numbers as the attributes of what is drawn of it, one an instance, from its first: locations 2 on (`bladeVs`, `cardVs`). */
export function tuftsFrom(gl: WebGL2RenderingContext, first: number) {
  let at = first * TUFT;
  for (const [k, size] of TUFT_SIZES.entries()) {
    gl.vertexAttribPointer(2 + k, size, gl.FLOAT, false, TUFT * 4, at * 4);
    at += size;
  }
}
export function tuftsOn(gl: WebGL2RenderingContext) {
  for (const k of TUFT_SIZES.keys()) {
    gl.enableVertexAttribArray(2 + k);
    gl.vertexAttribDivisor(2 + k, 1);
  }
}

/**
 * Where one kind of grass gives way to the next, the near blades or a ring to the ring past it, in shares of where the first ends: the next ones come from
 * so far to so far, the first go from so far on: both are there between. Each fades at its own distance, a part of each pixel at a time (FADED_GLSL), its size
 * never changed (the owner, 2026-12-12: growing and shrinking, as they first did, showed at each step one took).
 */
export const COMES = [0.5, 0.8] as const;
export const GOES = 0.7;
/** GLSL: how much of what stands so far off has come, from `a` to `b`, m: each over half of that, from its own distance by its chance. */
export const COMES_GLSL = `float comes(float off, float a, float b, float chance) { return smoothstep(0.0, 1.0, (off - mix(a, b, 0.5 * chance)) / max(0.5 * (b - a), 0.001)); }`;
/**
 * GLSL, a pixel's: how much of it what is drawn covers (`cover`), faded as far as it is there (v_fade): so many of its samples (alpha to coverage, drawn so:
 * Turf.draw, FarGrass.draw), what falls between two of them scattered from one pixel to the next.
 */
export const FADED_GLSL = `in float v_fade;
float faded(float cover) {
  return v_fade >= 1.0 ? cover : cover * v_fade * 1.25 - 0.25 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
}`;

/**
 * Each grassy cover's grass (docs/flora/02, the flora's "Grass, place by place", as it stands most of the year: kinds.ts): how tall its blades stand,
 * m (a meadow's as they were; to the thigh at most, its heads with them: LOOK_RULES); how thick it grows, a meadow's 1; how much of it stands in bunches
 * with bare ground between, 0 to 1; its blades' width and how far they lean, a meadow's 1; a share of its blades seed stems, taller and thin, a head at
 * their tip; a share dead, straw. A meadow's where its summer is cool its alpine turf; a wood's under its trees its floor's thin grass, in its glades
 * the open woodland's (`grassOf_`).
 */
export const GRASSES = {
  meadow: { tall: 0.32, thick: 1, clumps: 0, wide: 1, lean: 1, heads: 0.08, dead: 0 },
  alpine: { tall: 0.09, thick: 1.5, clumps: 0, wide: 0.6, lean: 0.7, heads: 0.05, dead: 0 },
  floor: { tall: 0.22, thick: 0.3, clumps: 0.5, wide: 0.9, lean: 1.8, heads: 0, dead: 0 },
  woodland: { tall: 0.4, thick: 0.85, clumps: 0, wide: 1.4, lean: 1.2, heads: 0.12, dead: 0.06 },
  steppe: { tall: 0.3, thick: 0.55, clumps: 0.8, wide: 1.1, lean: 1.2, heads: 0.15, dead: 0.15 },
  savanna: { tall: 0.42, thick: 0.9, clumps: 0.2, wide: 2, lean: 1.1, heads: 0.12, dead: 0.1 },
  tundra: { tall: 0.12, thick: 0.6, clumps: 0.4, wide: 0.7, lean: 0.7, heads: 0.04, dead: 0.2 },
  // (A wet meadow's, tall and rich; a salt marsh's cordgrass, stiff, its top level: phase 8, docs/flora/02.)
  wet: { tall: 0.42, thick: 1.1, clumps: 0.2, wide: 1.4, lean: 0.9, heads: 0.03, dead: 0.04 },
  salt: { tall: 0.36, thick: 1.3, clumps: 0.1, wide: 1.1, lean: 0.45, heads: 0.05, dead: 0.06 },
} as const;
export type Grass = keyof typeof GRASSES;
export const GRASS_NAMES = Object.keys(GRASSES) as Grass[];
/** Straw, and a seed head (the flora's STRAW and its heads, kinds.ts). */
export const STRAW_TONE = [0.6, 0.55, 0.38] as const;
export const HEAD_TONE = [0.78, 0.74, 0.6] as const;
const column = (name: string, of: (g: (typeof GRASSES)[Grass]) => number) => `const float ${name}[${GRASS_NAMES.length}] = float[${GRASS_NAMES.length}](${GRASS_NAMES.map((g) => of(GRASSES[g]).toFixed(3)).join(', ')});`;
/** GLSL: the grasses' numbers, by their place in GRASSES. */
export const GRASSES_GLSL = [column('G_TALL', (g) => g.tall), column('G_THICK', (g) => g.thick), column('G_CLUMPS', (g) => g.clumps), column('G_WIDE', (g) => g.wide), column('G_LEAN', (g) => g.lean), column('G_HEADS', (g) => g.heads), column('G_DEAD', (g) => g.dead)].join('\n');

/** A card's corner, its tuft's numbers one an instance, as a tuft's blades read them. `round`: as turf.ts bladeVs's (null: only where it is). */
export const cardVs = (round: string | null) => `
// Its corner: its side (-1 to 1), how far up.
layout(location = 0) in vec2 a_corner;
// Its tuft (TUFT_FEEDBACK).
layout(location = 2) in vec4 a_tuftRoot;
layout(location = 3) in vec4 a_form;
layout(location = 4) in vec4 a_tone;
layout(location = 5) in vec4 a_lie;
uniform vec3 u_eyeAt;
uniform vec4 u_wind;
${GRASSES_GLSL}
// Each grass type's straw on the whole, as its pictures have it (dryMeans).
uniform float u_dryOf[${GRASS_NAMES.length}];
// Where its ring's cards come (x to y, m) and go, the next's there (z to w), and how far any is drawn.
uniform vec4 u_ring;
uniform float u_grassReach;
// The first of its ring's pictures; how deep a patch they stand for, m.
uniform float u_picture;
uniform float u_deep;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
// Its place in its picture, and which; how much of its picture's light and dark shows.
out vec3 v_card;
out float v_grain;
// Its grass's straw on the whole (meanDry): the flat colour it melts into far off.
out float v_dry;
// How much of it is there so far from the eye.
out float v_fade;
out vec3 v_ground;
${COMES_GLSL}
${round ?? ''}
void main() {
  vec3 to = u_eyeAt - a_tuftRoot.xyz;
  float off = length(to);
  float flat_ = length(to.xz);
  vec2 h_ = to.xz / max(flat_, 0.01);
  vec3 side = vec3(h_.y, 0.0, -h_.x);
  float own = fract(a_form.z * 7.7);
  v_fade = comes(flat_, u_ring.x, u_ring.y, own) * (1.0 - comes(flat_, u_ring.z, u_ring.w, own)) * (1.0 - smoothstep(0.75 * u_grassReach, u_grassReach, off));
  float tall = a_form.x * ${CARDS.over.toFixed(2)};
  float across = a_corner.x * 0.5 * a_tuftRoot.w * min(1.0, a_tone.w * 2.0);
  // (The patch it stands for: from its foot, in front, back over its ground to its tips as high as the grass. Twice as wide and as deep a ring farther:
  // as much of the ground under grass at any distance, on a slope that faces the eye too. Upright, as they first were, a hillside 200 m off showed
  // three quarters of its ground: the owner saw it thin out, 2026-12-12. And back from an eye above it, as blades lean: never seen from their edge.)
  float above = clamp(to.y / max(off, 0.01), 0.0, 1.0);
  float deep = u_deep * a_tone.w + 0.7 * above * a_form.x;
  v_ground = normalize(vec3(a_lie.x, sqrt(max(0.04, 1.0 - dot(a_lie.xy, a_lie.xy))), a_lie.y));
  vec2 flat2 = side.xz * across - h_ * deep * (a_corner.y - 0.5);
  vec3 foot = a_tuftRoot.xyz + vec3(flat2.x, -0.01 - dot(v_ground.xz, flat2) / v_ground.y, flat2.y);
  // (The gusts cross it as they cross the blades: its top leans.)
  float front = fract(a_form.w - u_wind.w * 0.16);
  float gust = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  vec2 lean = u_wind.xy * u_wind.z * (0.25 + gust + 0.08 * sin(u_wind.w * 5.0 + a_form.z * 40.0));
  v_at = foot + a_corner.y * tall * vec3(lean.x, 1.0 - 0.22 * min(1.6, dot(lean, lean)), lean.y);
  v_out = normalize(v_ground + 0.25 * vec3(cos(a_form.y), 0.0, sin(a_form.y)));
  // (Its grass's own pictures, their straw and seed heads in them, blade by blade (glTrial.ts); its straw on the whole for far off.)
  int type_ = int(a_lie.w + 0.5);
  v_color = a_tone.rgb;
  v_dry = u_dryOf[type_];
  // (Melting into its ground's own colour over the last half of how far they are drawn: no line where they end.)
  v_grain = 1.0 - smoothstep(0.5, 0.95, off / u_grassReach);
  v_card = vec3(0.5 + 0.5 * a_corner.x * (fract(a_form.z * 29.3) < 0.5 ? -1.0 : 1.0), a_corner.y, float(type_ * ${CARDS.each * CARDS.kinds.length}) + u_picture + floor(fract(a_form.z * 13.7) * ${CARDS.each.toFixed(1)}));
${round === null ? '' : `  round_(v_at);
  // (Blades stand: they turn a side to the gate.)
  gateOn(v_at, normalize(v_out - 0.5 * vec3(v_at.x, 0.0, v_at.z) / max(length(v_at.xz), 0.5)), v_blue, v_orange);`}
  // (None of it there: left out.)
  gl_Position = v_fade > 0.0 ? u_see * vec4(v_at, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;
/**
 * A pixel of a card's picture (`pic_`): its blades' brightness and how far up them it is, both times its cover, and its cover. Read half a level finer than its
 * size asks for, its grain kept; left out where hardly any blade is (u_cut: its samples are in or out by its cover where the picture has several a pixel).
 */
export const CARD_PIXEL_GLSL = `uniform mediump sampler2DArray u_cards;
uniform float u_cut;
in vec3 v_card;
in float v_grain;
in float v_dry;
${FADED_GLSL}`;
export const CARD_READ_GLSL = `  vec4 pic_ = texture(u_cards, v_card, -0.5);
  if (pic_.a * v_fade < u_cut) discard;`;
/** Its depth alone (the gate's lights hidden by what stands before them: glTrial.ts). */
export const CARD_DEPTH_FS = `#version 300 es
precision highp float;
${CARD_PIXEL_GLSL}
void main() {
${CARD_READ_GLSL}
}`;

/** A card's numbers to be worked out from (TUFT_VS a_far0, a_far1): where it stands and its scale; its ground's slope there, along x and z, its covers (land.ts packCovers). */
const FAR = 8;
/** Each ring: where it begins and ends, m; its cells' side; its cards' width, m. As many cells to each, the same cost, as much grass on its ground. */
export const ringOf = (r: number) => ({ inner: CARDS_FROM * 2 ** r, outer: CARDS_FROM * 2 ** (r + 1), cell: 8 * 2 ** r, across: 2 ** r });
/** Its cells across, at most. */
const ACROSS = 17;
/** A cell's cards, so many along x and along z, each anywhere in its share: in the first ring as much grass as the blades they follow, farther each of more tufts. */
const along = (r: number) => (r ? ([14, 12] as const) : ([16, 16] as const));
/** How many that is. */
export const cardsOf = (r: number) => along(r)[0] * along(r)[1];
/** A cell's ground is read at so many places each way: every 2, 4 and 8 m in the first rings, within some centimetres of the ground drawn (a pixel at most from there). */
const readsOf = (r: number) => (r < 3 ? 5 : 9);
/** A cell's covers are read at so many each way: every 4 m first, as the near blades' are, then finer than its ring needs. */
const coversOf = (r: number) => (r ? 4 : 2);
/** And its big forms' height (land.ts bigHeight), what its covers' slopes are read off: no more than 32 m apart. */
const formsOf = (r: number) => (r < 2 ? 2 : r < 4 ? 3 : 5);
/** Cells made a beat, at most, ms. */
const MAKING_MS = 3;

/** A program (glTrial.ts Made). */
type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation | null | undefined> };
/** A cell: its place in rows; its cards (FAR floats each), its ground's heights; its middle (x, y, z) and how far round it they reach, m; the version of the
 * map's levels it was read at before its finest came (land.ts groundSquare), else null; whether its cards' numbers are worked out, whether it is in view. */
type Cell = { i: number; j: number; cards: Float32Array; high: Float32Array; round: [number, number, number, number]; version: number | null; done: boolean; seen: boolean };
/** A ring: its cells, each kept in the buffers where its place in rows, round and round, puts it: one that comes takes the place of one left behind. */
type Ring = { vao: WebGLVertexArrayObject; places: WebGLBuffer; out: WebGLBuffer; feedback: WebGLTransformFeedback; cells: (Cell | null)[]; each: number };
const slotOf = (i: number, j: number) => (((i % ACROSS) + ACROSS) % ACROSS) * ACROSS + (((j % ACROSS) + ACROSS) % ACROSS);
/** The cells round the one the eye is in, the nearest first: their steps from it. */
const STEPS = Array.from({ length: ACROSS * ACROSS }, (_, k) => [Math.floor(k / ACROSS) - (ACROSS >> 1), (k % ACROSS) - (ACROSS >> 1)] as const).sort((a, b) => Math.hypot(...a) - Math.hypot(...b));

/** The far grass round the eye: its cells made a few a beat and kept, its cards' numbers worked out once, those in view drawn. */
export class FarGrass {
  private rings: Ring[] = [];
  private corners: WebGLVertexArrayObject;
  private cut: number;
  private reach = 0;
  private shown = 0;
  /** What the cards' numbers were last worked out from, beside where they stand. */
  private from: Float32Array | null = null;
  /** Each grass type's straw on the whole (dryMean); the pictures, and how many grass types' are painted. */
  private readonly dryOf = new Float32Array(GRASS_NAMES.length);
  private readonly cards: WebGLTexture;
  private painted = 0;
  /** The next grass type's pictures painted and given to the graphics card, their smaller copies made again. */
  private paint() {
    const gl = this.gl;
    const g = this.painted++;
    const pictures = cardPictures(g * PER_GRASS, (g + 1) * PER_GRASS);
    this.dryOf[g] = dryMean(pictures);
    const unit = gl.getParameter(gl.ACTIVE_TEXTURE) as number;
    gl.activeTexture(gl.TEXTURE0 + CARD_UNIT);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY, this.cards);
    gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, g * PER_GRASS, CARDS.wide, CARDS.high, PER_GRASS, gl.RGBA, gl.UNSIGNED_BYTE, pictures);
    gl.generateMipmap(gl.TEXTURE_2D_ARRAY);
    gl.activeTexture(unit);
  }

  constructor(private gl: WebGL2RenderingContext) {
    this.cards = cardTexture(gl);
    // (A meadow's at once, as all of them were: the rest a beat each, `paint`.)
    this.paint();
    this.cut = (gl.getParameter(gl.SAMPLES) as number) > 0 ? 0.1 : 0.45;
    this.corners = gl.createVertexArray()!;
    gl.bindVertexArray(this.corners);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer()!);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, 0, 1, 0, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 8, 0);
    tuftsOn(gl);
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  /** The chart moved (turf.ts Turf.moved): its cells moved with it, or, `fresh`, all of them made again. */
  moved(dx: number, dz: number, fresh: boolean) {
    for (const ring of this.rings) {
      if (fresh) ring.cells.fill(null);
      for (const [slot, c] of ring.cells.entries()) {
        if (!c) continue;
        for (let t = 0; t < c.cards.length; t += FAR) [c.cards[t], c.cards[t + 1]] = [c.cards[t]! + dx, c.cards[t + 1]! + dz];
        [c.round[0], c.round[2]] = [c.round[0] + dx, c.round[2] + dz];
        this.send(ring, slot, c);
      }
    }
  }
  /** A cell's cards sent to the graphics card: their numbers still to work out. */
  private send(ring: Ring, slot: number, c: Cell) {
    const gl = this.gl;
    gl.bindBuffer(gl.ARRAY_BUFFER, ring.places);
    gl.bufferSubData(gl.ARRAY_BUFFER, slot * ring.each * FAR * 4, c.cards);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    c.done = false;
  }

  /** A cell made: its cards, where they stand on its ground (TUFT_VS a_far0, a_far1), `unrolled` as Turf's. */
  private make(ring: Ring, r: number, i: number, j: number, unrolled: readonly [number, number]): Cell {
    const { cell, across } = ringOf(r);
    const [x0, z0] = [i * cell - unrolled[0], j * cell - unrolled[1]];
    const n = readsOf(r);
    const step = cell / (n - 1);
    // (Its edges as its neighbours have them, if they do; the rest read.)
    const high = new Float32Array(n * n).fill(NaN);
    for (const [di, dj] of [[-1, 0], [1, 0], [0, -1], [0, 1]] as const) {
      const by = ring.cells[slotOf(i + di, j + dj)];
      if (by?.i !== i + di || by.j !== j + dj || by.version !== null) continue;
      for (let k = 0; k < n; k++) {
        const [a, b] = di ? [di < 0 ? 0 : n - 1, k] : [k, dj < 0 ? 0 : n - 1];
        high[b * n + a] = by.high[(dj ? n - 1 - b : b) * n + (di ? n - 1 - a : a)]!;
      }
    }
    const version = groundSquare(x0, z0, step, n, high) ? null : groundVersion();
    /** The height of a square of n by n (its ground's, its big forms') at a place in it (shares of its side), and its slope there along x and z. */
    const heightIn = (of: Float32Array, n: number, u: number, v: number): [number, number, number] => {
      const step = cell / (n - 1);
      const [a, b] = [Math.min(n - 2, Math.floor(u * (n - 1))), Math.min(n - 2, Math.floor(v * (n - 1)))];
      const [s, t] = [u * (n - 1) - a, v * (n - 1) - b];
      const [h00, h10, h01, h11] = [of[b * n + a]!, of[b * n + a + 1]!, of[(b + 1) * n + a]!, of[(b + 1) * n + a + 1]!];
      return [(h00 * (1 - s) + h10 * s) * (1 - t) + (h01 * (1 - s) + h11 * s) * t, ((h10 - h00) * (1 - t) + (h11 - h01) * t) / step, ((h01 - h00) * (1 - s) + (h11 - h10) * s) / step];
    };
    const w = formsOf(r);
    const forms = Float32Array.from({ length: w * w }, (_, k) => bigHeight(x0 + ((k % w) * cell) / (w - 1), z0 + (Math.floor(k / w) * cell) / (w - 1)));
    const m = coversOf(r);
    // (Its covers at its squares' corners, each read as it is asked for: each card's own between them, its border as the ground has it. One alone, where
    // the cell's corners and its middle have no other: most cells, the rest of their places left unread.)
    const read: Covered[] = [];
    const covers = (a: number, b: number): Covered => {
      const k = b * (m + 1) + a;
      if (read[k]) return read[k];
      const [, dx, dz] = heightIn(forms, w, a / m, b / m);
      return (read[k] = coversAt(x0 + (a * cell) / m, z0 + (b * cell) / m, heightIn(high, n, a / m, b / m)[0], cell / m, [dx, dz]));
    };
    const ends = [covers(0, 0), covers(m, 0), covers(0, m), covers(m, m)] as const;
    const one = [...ends, covers(m / 2, m / 2)].every((c) => c.only >= 0 && c.only === ends[0].only) ? packCovers(ends, [0.5, 0.5]) : null;
    const random = seededRandom(Math.abs(Math.imul(i, 73856093) ^ Math.imul(j, 19349663) ^ Math.imul(r + 1, 83492791)) % 2147483647, 4);
    const [nx, nz] = along(r);
    const cards = new Float32Array(ring.each * FAR);
    for (let t = 0; t < ring.each; t++) {
      const [u, v] = [((t % nx) + random()) / nx, (Math.floor(t / nx) + random()) / nz];
      const [y, dx, dz] = heightIn(high, n, u, v);
      const [a, b] = [Math.floor(u * m), Math.floor(v * m)];
      const cover = one ?? packCovers([covers(a, b), covers(a + 1, b), covers(a, b + 1), covers(a + 1, b + 1)], [u * m - a, v * m - b]);
      cards.set([x0 + u * cell, z0 + v * cell, y, across * (0.8 + 0.4 * random()), dx, dz, cover[0], cover[1]], t * FAR);
    }
    const [low, top] = [Math.min(...high), Math.max(...high)];
    return { i, j, cards, high, round: [x0 + cell / 2, (low + top) / 2, z0 + cell / 2, Math.hypot(cell * Math.SQRT1_2, (top - low) / 2) + across], version, done: false, seen: false };
  }

  /**
   * The cells round the eye, as far as `reach`: a few made a beat, the rings taking turns, each one's nearest first. `on`: whether any is drawn. Those out of the
   * view or wholly behind thick woods (`hidden`, glWoods.ts `hides`: the owner's request, 2026-12-13) are not drawn.
   */
  prepare(eye: { x: number; z: number }, planes: readonly Plane[], reach: number, on: boolean, unrolled: readonly [number, number], hidden: (x: number, y: number, z: number, r: number) => boolean = () => false) {
    const shows = (round: readonly number[]) => isSeen(planes, round[0]!, round[1]!, round[2]!, round[3]!) && !hidden(round[0]!, round[1]!, round[2]!, round[3]!);
    // (The grass types' pictures still to paint: one a beat, in place of cells made.)
    if (this.painted < GRASS_NAMES.length) return this.paint();
    this.reach = reach;
    this.shown = 0;
    while (on && ringOf(this.shown).inner < reach) this.shown++;
    const version = groundVersion();
    const [x, z] = [eye.x + unrolled[0], eye.z + unrolled[1]];
    const missing: [number, number][][] = [];
    for (let r = 0; r < this.shown; r++) {
      const { inner, outer, cell } = ringOf(r);
      const ring = (this.rings[r] ??= this.ringMade(r));
      const [i0, j0] = [Math.floor(x / cell), Math.floor(z / cell)];
      const [from, to] = [inner * COMES[0], Math.min(outer, reach)];
      const wanted: [number, number][] = [];
      missing.push(wanted);
      for (const c of ring.cells) if (c) c.seen = false;
      for (const [di, dj] of STEPS) {
        const [i, j] = [i0 + di, j0 + dj];
        // (Its nearest and its farthest place from the eye: none of it in the ring, not wanted.)
        const [dx, dz] = [i * cell - x, j * cell - z];
        if (Math.hypot(Math.max(dx, 0, -dx - cell), Math.max(dz, 0, -dz - cell)) > to || Math.hypot(Math.max(Math.abs(dx), Math.abs(dx + cell)), Math.max(Math.abs(dz), Math.abs(dz + cell))) < from) continue;
        const c = ring.cells[slotOf(i, j)];
        const held = c?.i === i && c.j === j;
        if (held) c.seen = shows(c.round);
        if (!held || (c.version !== null && c.version !== version)) wanted.push([i, j]);
      }
    }
    const until = performance.now() + MAKING_MS;
    for (let k = 0; missing.some((w) => w.length > k); k++)
      for (const [r, w] of missing.entries()) {
        const at = w[k];
        if (!at) continue;
        if (performance.now() > until) return;
        const ring = this.rings[r]!;
        const c = this.make(ring, r, ...at, unrolled);
        c.seen = shows(c.round);
        ring.cells[slotOf(c.i, c.j)] = c;
        this.send(ring, slotOf(c.i, c.j), c);
      }
  }

  private ringMade(r: number): Ring {
    const gl = this.gl;
    const [vao, places, out] = [gl.createVertexArray()!, gl.createBuffer()!, gl.createBuffer()!];
    const each = cardsOf(r);
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, places);
    gl.bufferData(gl.ARRAY_BUFFER, ACROSS * ACROSS * each * FAR * 4, gl.DYNAMIC_DRAW);
    for (const [at, from] of [[14, 0], [15, 4]] as const) {
      gl.enableVertexAttribArray(at);
      gl.vertexAttribPointer(at, 4, gl.FLOAT, false, FAR * 4, from * 4);
    }
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, out);
    gl.bufferData(gl.ARRAY_BUFFER, ACROSS * ACROSS * each * TUFT * 4, gl.DYNAMIC_COPY);
    // (Never bound as it is written: WebGL refuses to write what is bound elsewhere.)
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    return { vao, places, out, feedback: gl.createTransformFeedback()!, cells: new Array<Cell | null>(ACROSS * ACROSS).fill(null), each };
  }

  /**
   * The numbers of the cards in view that aren't worked out yet (turf.ts TUFT_VS in use, set for far tufts), kept after. `from`: what else they are worked out
   * from (the season's tones, the wind's way): all of them again once it has changed by some thousandths.
   */
  work(from: Float32Array) {
    const gl = this.gl;
    if (this.from?.length !== from.length || from.some((v, k) => Math.abs(v - this.from![k]!) > 0.004)) {
      this.from = from.slice();
      for (const ring of this.rings) for (const c of ring.cells) if (c) c.done = false;
    }
    for (const ring of this.rings.slice(0, this.shown)) {
      for (const [first, count] of runsOf(ring.cells, (c) => c.seen && !c.done)) {
        gl.bindVertexArray(ring.vao);
        gl.bindTransformFeedback(gl.TRANSFORM_FEEDBACK, ring.feedback);
        gl.bindBufferRange(gl.TRANSFORM_FEEDBACK_BUFFER, 0, ring.out, first * ring.each * TUFT * 4, count * ring.each * TUFT * 4);
        gl.beginTransformFeedback(gl.POINTS);
        gl.drawArrays(gl.POINTS, first * ring.each, count * ring.each);
        gl.endTransformFeedback();
        gl.bindBufferBase(gl.TRANSFORM_FEEDBACK_BUFFER, 0, null);
      }
      for (const c of ring.cells) if (c?.seen) c.done = true;
    }
    gl.bindTransformFeedback(gl.TRANSFORM_FEEDBACK, null);
    gl.bindVertexArray(null);
  }

  /** The cards in view (`made`: their program, in use). `within`, `beyond`: only the rings that have some so near, or farther, m. */
  draw({ u }: Pick<Made, 'u'>, within = Infinity, beyond = 0) {
    const gl = this.gl;
    const smooth = this.cut < 0.45;
    if (u.u_cut) gl.uniform1f(u.u_cut, this.cut);
    gl.bindVertexArray(this.corners);
    // (Each of a pixel's samples in or out by how much of it the picture covers.)
    if (smooth) gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    for (const [r, ring] of this.rings.slice(0, this.shown).entries()) {
      const { inner, outer } = ringOf(r);
      if (inner * COMES[0] > within || Math.min(outer, this.reach) < beyond) continue;
      if (u.u_ring) gl.uniform4f(u.u_ring, inner * COMES[0], inner * COMES[1], ...(outer < this.reach ? ([outer * GOES, outer] as const) : ([1e6, 2e6] as const)));
      if (u.u_picture) gl.uniform1f(u.u_picture, CARDS.each * Math.min(r, CARDS.kinds.length - 1));
      if (u.u_dryOf) gl.uniform1fv(u.u_dryOf, this.dryOf);
      if (u.u_deep) gl.uniform1f(u.u_deep, kindOf(r).deep);
      gl.bindBuffer(gl.ARRAY_BUFFER, ring.out);
      for (const [first, count] of runsOf(ring.cells, (c) => c.seen && c.done)) {
        tuftsFrom(gl, first * ring.each);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, count * ring.each);
      }
    }
    if (smooth) gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    gl.bindVertexArray(null);
  }
}

/** Those cells, side by side ones together: the first's place and how many. */
function runsOf(cells: readonly (Cell | null)[], which: (c: Cell) => boolean): [number, number][] {
  const runs: [number, number][] = [];
  for (const [k, c] of cells.entries()) {
    if (!c || !which(c)) continue;
    const last = runs[runs.length - 1];
    if (last && last[0] + last[1] === k) last[1]++;
    else runs.push([k, 1]);
  }
  return runs;
}
