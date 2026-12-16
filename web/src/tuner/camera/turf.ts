// What the trial's ground is at each place, for its pixels and its blades alike (GLSL), and its grass: near, a field of blades round the eye, patch by patch,
// fewer and wider the farther, bending in the wind and under whoever walks there; farther, cards of painted tufts (grassCards.ts). All in the colour of the
// ground it stands on, each tuft's numbers worked out once by the graphics card (TUFT_VS). As land.ts has its woods. In metres.
import { seededRandom } from '@stargate/shared';
import { BARE_UNDER } from './biomes.ts';
import { COVERS, GRASSY, N_COVERS, ofCoverGlsl, STANDS, TONES_EACH, WOODED, worldKit } from './cover.ts';
import { isSeen, type Plane } from './cull.ts';
import { HERE_GLSL } from './globeGlsl.ts';
import { BLADE_TONE, CARDS_FROM, COMES_GLSL, FarGrass, GOES, GRASSES, GRASSES_GLSL, GRASS_NAMES, HEAD_TONE, STRAW_TONE, TUFT, TUFT_FEEDBACK, tuftsFrom, tuftsOn, type Grass } from './grassCards.ts';
import { GROUND_GLSL, MATERIALS } from './groundPaint.ts';
import { LOOK_GLSL, look } from './look.ts';
import { coversAt, EDGE, GAPS, GROUND_BLOCK, groundAt, groundPatch, groundVersion, packCovers, SHIP_ROOM, WOODS, WOODS_COVER, type Covered } from './land.ts';

/**
 * The puddle jumper parked by the gate (land.ts `SHIP_SPOT`; the same by every gate), in its own frame from its middle (its nose +z; half a turn on the
 * chart, so its own x and z are the chart's from it to its middle): its hull's half width, its nose, its belly's back (its ramp's hinge, ramp.ts `RAMP`),
 * where its ramp's end lies once down (solid.ts `sweptBy`); how low the blades under it are pressed, m: under its belly (its floor 0.58 m over the
 * ground, its belly 0.37), under its ramp no higher than its underside there, which slopes from its hinge to its tip on the ground: bent at its tip alone
 * (the owner, 2026-12-14: "Make the grass bend under the lowered ramp, on its tip only").
 */
export const SHIP_GRASS = { half: SHIP_ROOM.half, nose: SHIP_ROOM.nose, back: -2.62, end: -5.08, under: 0.3, ramp: { tip: 0.03, hinge: 0.43 } } as const;

export const TURF_GLSL = `
${LOOK_GLSL}
uint mix_(int x, int y, int n) { uint h = (uint(x) * 374761393u) ^ (uint(y) * 668265263u) ^ (uint(n) * 1274126177u); h = (h ^ (h >> 13)) * 1103515245u; return h ^ (h >> 16); }
float one(ivec2 i, int n) { return float(mix_(i.x, i.y, n)) / 4294967296.0; }
float same(vec2 p, int n) {
  // (One floor for the cell and the place in it: globeGlsl.ts same3.)
  vec2 cell = floor(p);
  ivec2 i = ivec2(cell);
  vec2 f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(one(i, n), one(i + ivec2(1, 0), n), f.x), mix(one(i + ivec2(0, 1), n), one(i + ivec2(1, 1), n), f.x), f.y);
}
// The woods, one pattern from space to the gate (the owner, 2026-12-10: the levels' seams; before, the near land's groves, the far land's broad woods
// and the planet's were three patterns, swapped one for the next as one came down): wooded country over some hundreds of metres (broadAt: woods
// where it is over 0.4, as the far land had them), groves and glades in it (38 and 15 m, as the near land had them), each lost, as it grows too small
// to see, into how much of the land it covers (WOODS_COVER, measured). px: a pixel's width there, m; soft: how gradual a wood's edge is. land.ts
// wood: the same, nothing lost. Where a cover's trees stand under one roof (biomeKit.ts stand, docs/biomes-plan/10), its gaps in place of all that:
// where their noise is over m.z (cover.ts standHere), of the groves' two noises or, m.y, the finer jungle's, lost into how much of the land they leave
// (GAPS, measured) as they grow too small to see. land.ts woodBy: the same.
float fades(float px, float size) { return smoothstep(0.22, 0.8, px / size); }
// (Of q, the planet's point there as a step from the eye's: look.ts, the same wherever the chart is centred.)
float broadAt(vec3 q, float px) { return mix(${look('broad', 'q')}, 0.5, fades(px, 420.0)) * 0.6 + mix(${look('broad2', 'q')}, 0.5, fades(px, 150.0)) * 0.4; }
float woodsBy(vec3 q, float px, float soft, vec3 m) {
  float groves = 0.0;
  if (m.x < 1.0) {
    float t = ${WOODS.at.toFixed(2)} - ${WOODS.steep.toFixed(1)} * (broadAt(q, px) - ${WOODS.over.toFixed(2)});
    float close = ${look('close', 'q')} * 0.75 + mix(${look('close2', 'q')}, 0.5, fades(px, 15.0)) * 0.25;
    float share = mix(smoothstep(t - soft, t + soft, close), 1.0 - smoothstep(${WOODS_COVER[0]}, ${WOODS_COVER[1]}, t), fades(px, 38.0));
    // (Its country lost too, from very high: the share of all of it.)
    groves = mix(share, ${WOODS.mean.toFixed(2)}, fades(px, 420.0));
  }
  float closed = 0.0;
  if (m.x > 0.0) {
    float g = mix(0.5 * ${look('close', 'q')} + 0.5 * ${look('close2', 'q')}, 0.6 * ${look('close2', 'q')} + 0.4 * ${look('tops', 'q')}, m.y);
    closed = mix(1.0 - smoothstep(m.z - ${GAPS.soft.toFixed(2)}, m.z + ${GAPS.soft.toFixed(2)}, g), smoothstep(${GAPS.cover[0]}, ${GAPS.cover[1]}, m.z), fades(px, 20.0));
  }
  return mix(groves, closed, m.x);
}
// How near a gap's or a wood's edge a place is where its trees stand so (land.ts edgeBy: the same): where its young grow.
float edgesBy(vec3 q, vec3 m) {
  float groves = 0.0;
  if (m.x < 1.0) {
    float t = ${WOODS.at.toFixed(2)} - ${WOODS.steep.toFixed(1)} * (broadAt(q, 0.0) - ${WOODS.over.toFixed(2)});
    groves = 1.0 - smoothstep(t, t + ${(WOODS.soft + EDGE).toFixed(2)}, ${look('close', 'q')} * 0.75 + ${look('close2', 'q')} * 0.25);
  }
  float closed = 0.0;
  if (m.x > 0.0) closed = smoothstep(m.z - ${EDGE.toFixed(2)}, m.z, mix(0.5 * ${look('close', 'q')} + 0.5 * ${look('close2', 'q')}, 0.6 * ${look('close2', 'q')} + 0.4 * ${look('tops', 'q')}, m.y));
  return mix(groves, closed, m.x);
}
// The woods' groves and glades of old (land.ts GROVES).
float woodsAt(vec3 q, float px, float soft) { return woodsBy(q, px, soft, vec3(0.0, 0.0, 1.0)); }
// How each cover's trees stand, alone (cover.ts STANDS; standHere has them by their shares, and where a place lies).
vec3 standOf_(int i) { return ${COVERS.map((c, i) => (STANDS[c].closed ? `i == ${i} ? vec3(${STANDS[c].closed.toFixed(2)}, ${STANDS[c].fine.toFixed(2)}, ${STANDS[c].over.toFixed(2)}) : ` : '')).join('')}vec3(0.0, 0.0, 1.0); }
// Where the gate is on the chart (globe.ts origin: its middle while the chart is the gate's; far off else).
uniform vec2 u_gateAt;
float woodAt(vec3 q, vec2 p, vec3 m) { return smoothstep(24.0, 62.0, length(p - u_gateAt - vec2(0.0, 4.0))) * woodsBy(q, 0.0, ${WOODS.soft}, m); }
float woodAt(vec3 q, vec2 p) { return woodAt(q, p, vec3(0.0, 0.0, 1.0)); }
// How much grass grows there, how much of it is a wood's floor, how tall the grass is, how dry (q the planet's point, p the chart's).
vec4 turfAt(vec3 q, vec2 p) {
  vec2 g = p - u_gateAt;
  float off = length(g - vec2(0.0, 4.0));
  float wood = woodAt(q, p);
  float ragged = ${look('ragged', 'q')};
  // (Worn by those who came through, out of the gate and to the DHD.)
  float way = length(vec2(g.x + 0.6 * sin(g.y * 0.35), g.y - clamp(g.y, 0.5, 15.0)));
  way = min(way, 0.6 + length(g - vec2(-3.6, 5.9)));
  float worn = 1.0 - smoothstep(0.5, 2.3, way + 1.5 * (ragged - 0.5));
  float bare = smoothstep(0.66, 0.84, ${look('bare', 'q')} * 0.62 + ragged * 0.38);
  float grass = (1.0 - max(worn * 0.85, bare * 0.8)) * (1.0 - 0.8 * wood);
  float tall = (0.45 + 0.55 * smoothstep(0.35, 0.7, ${look('tall', 'q')})) * mix(0.62, 1.0, smoothstep(6.0, 20.0, off)) * (0.55 + 0.45 * grass);
  return vec4(grass, wood, tall, ${look('dry', 'q')} * 0.7 + ${look('dry2', 'q')} * 0.3);
}
vec3 grassAt(vec3 grass, float dry) { return grass * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, dry)); }`;

const gi = (g: Grass) => GRASS_NAMES.indexOf(g);
/** A patch's side, m: two of the ground's triangles' (land.ts). */
export const PATCH = 4;
/** How far blades are drawn, patch by patch, m, at most: farther, cards (grassCards.ts). */
export const REACH = CARDS_FROM;
/**
 * How long its patches of ground may take to make a beat, ms, the nearest first: flying low and fast, a whole round of them was new each beat, the slower the
 * beat the more (the owner's video, 2026-12-15: 7 frames a second 400 m over a moon). Those not made yet are not drawn; all are there half a second after one
 * stops.
 */
export const PATCHES_MS = 3;
/** A patch's tufts, a tuft's blades. */
export const TUFTS = 32 * PATCH * PATCH;
export const BLADES = 6;
/** From how far its tufts thin out, m: as many fewer as it is farther, their blades wider by as much, so that as much grass stands on its ground at any
 * distance (the owner's request, 2026-12-12; before, a tenth of them past 28 m). */
export const THIN_FROM = 20;
/** How much of the grass is there so far off (as the shader has it). */
export const share = (off: number) => Math.max(0.1, Math.min(1, THIN_FROM / Math.max(off, 1e-6)));

/**
 * Every tuft's numbers (TUFT_FEEDBACK), kept by the graphics card (transform feedback) and read by its blades (`bladeVs`) or its card: before, every
 * corner of every blade worked them out again, some ten noises each (the owner's rework, 2026-12-12: grass in its ground's colour, much farther).
 * Near, worked out once a frame, a patch's tufts (a_tuft, one a vertex) on its ground (a_patch to a_g9, one a patch, land.ts groundPatch); far, once for
 * all, each its own (u_far, a_far0 and a_far1, grassCards.ts FarGrass). Its colour is its ground's there, as the planet terrain's ground has it
 * (glTrial.ts basesAt, nearGround): its covers' tone (land.ts packCovers, cover.ts tonesNow), its meadow's, its dry patches, its textures' tone under
 * its root (groundPaint.ts); it grows where its covers grow grass and its ground is neither bare rock, snow, a wood's floor nor under the sea.
 */
export const TUFT_VS = `
layout(location = 0) in vec4 a_tuft;
layout(location = 2) in vec4 a_patch;
layout(location = 3) in vec4 a_toGrid;
${Array.from({ length: 10 }, (_, k) => `layout(location = ${4 + k}) in vec4 a_g${k};`).join('\n')}
layout(location = 14) in vec4 a_far0;
layout(location = 15) in vec4 a_far1;
// Whether they are far tufts, each its own.
uniform float u_far;
uniform vec3 u_grass;
uniform vec3 u_eyeAt;
uniform vec4 u_wind;
// How far blades are drawn, m (detail.ts grass).
uniform float u_grassReach;
${HERE_GLSL}
// How much colder than its summer it is now at the chart's origin, °C (glTrial.ts seasonDrop).
uniform float u_drop;
// The covers' tones now (cover.ts tonesNow): a cover's plants are its first.
uniform vec3 u_tones[${2 * N_COVERS * TONES_EACH}];
${TURF_GLSL}
${GROUND_GLSL}
out vec4 t_root;
out vec4 t_form;
out vec4 t_tone;
out vec4 t_lie;
${GRASSES_GLSL}
// Which grass a tuft is of its cover's (GRASSES): a meadow's alpine turf where its summer is cool, a wood's floor's under its trees, by its chance.
int grassOf_(int cover, float wood, float summer, float chance) {
  if (cover == ${COVERS.indexOf('meadows')}) return fract(chance * 31.7) < smoothstep(11.0, 8.0, summer) ? ${gi('alpine')} : ${gi('meadow')};
  if (cover == ${COVERS.indexOf('woods')}) return fract(chance * 23.3) < wood ? ${gi('floor')} : ${gi('woodland')};
  if (cover == ${COVERS.indexOf('evergreen forest')}) return fract(chance * 23.3) < wood ? ${gi('floor')} : ${gi('woodland')};
  if (cover == ${COVERS.indexOf('steppe')}) return ${gi('steppe')};
  if (cover == ${COVERS.indexOf('mediterranean')}) return ${gi('steppe')};
  if (cover == ${COVERS.indexOf('heath and moor')}) return ${gi('tundra')};
  if (cover == ${COVERS.indexOf('temperate rainforest')}) return ${gi('floor')};
  if (cover == ${COVERS.indexOf('marsh')}) return ${gi('wet')};
  if (cover == ${COVERS.indexOf('green ribbon')}) return ${gi('wet')};
  if (cover == ${COVERS.indexOf('salt marsh')}) return ${gi('salt')};
  if (cover == ${COVERS.indexOf('old lava')}) return ${gi('steppe')};
  if (cover == ${COVERS.indexOf('bog')}) return ${gi('tundra')};
  if (cover == ${COVERS.indexOf('savanna')}) return ${gi('savanna')};
  if (cover == ${COVERS.indexOf('tundra')}) return ${gi('tundra')};
  return ${gi('meadow')};
}
${COMES_GLSL}
${ofCoverGlsl('woodedOf', WOODED)}
${ofCoverGlsl('grassyOf', GRASSY)}
vec3 plantsOf(int cover, float north) { int i = cover * ${TONES_EACH}; return mix(u_tones[i + ${N_COVERS * TONES_EACH}], u_tones[i], north); }
void main() {
  vec2 p;
  float y;
  float wider;
  float turn;
  float order;
  float chance;
  vec3 n;
  vec2 cover;
  vec2 in_ = vec2(0.5);
  if (u_far > 0.5) {
    p = a_far0.xy;
    y = a_far0.z;
    wider = a_far0.w;
    n = normalize(vec3(-a_far1.x, 1.0, -a_far1.y));
    cover = a_far1.zw;
    // (By where it is, the chart moving or not: look.ts u_unrolled.)
    float h = one(ivec2(floor((p + u_unrolled) * 3.0)), 77);
    turn = 6.283 * h;
    order = 0.0;
    chance = fract(h * 43.7);
  } else {
    // (The ground under it, as its triangles lie: land.ts groundAt, each square of their grid cut along its main diagonal.)
    mat2 toGrid = mat2(a_toGrid);
    vec2 g = a_g0.xy + toGrid * a_tuft.xy;
    ivec2 c = clamp(ivec2(floor(g)), ivec2(0), ivec2(${GROUND_BLOCK - 2}));
    vec2 f = g - vec2(c);
    float h[38] = float[38](a_g0.z, a_g0.w, ${Array.from({ length: 9 }, (_, k) => ['x', 'y', 'z', 'w'].map((a) => `a_g${k + 1}.${a}`).join(', ')).join(', ')});
    int k = c.y * ${GROUND_BLOCK} + c.x;
    float h00 = h[k];
    float h10 = h[k + 1];
    float h01 = h[k + ${GROUND_BLOCK}];
    float h11 = h[k + ${GROUND_BLOCK + 1}];
    vec2 rise = f.x >= f.y ? vec2(h10 - h00, h11 - h10) : vec2(h11 - h01, h01 - h00);
    y = h00 + rise.x * f.x + rise.y * f.y;
    vec2 slope = transpose(toGrid) * rise;
    n = normalize(vec3(-slope.x, 1.0, -slope.y));
    p = a_patch.xy + a_tuft.xy;
    wider = a_patch.z;
    cover = a_g9.zw;
    in_ = a_tuft.xy / ${PATCH.toFixed(1)};
    // (Each patch's tufts its own: turned and chosen by where the patch is.)
    float h_ = one(ivec2(floor((a_patch.xy + u_unrolled) / ${PATCH.toFixed(1)} + 0.5)), 78);
    turn = a_tuft.z + 6.283 * h_;
    order = a_tuft.w;
    chance = fract(a_tuft.w * 97.3 + h_ * 11.3 + a_tuft.z);
  }
  vec3 q_ = qAt(p);
  vec4 turf = turfAt(q_, p);
  // (Its cover (land.ts packCovers): the first of its square's two where that one's share, read between its corners, is over a half, its border as the
  // ground has it, a tuft here and there over it.)
  vec3 tone_ = u_grass;
  int type_ = ${gi('meadow')};
  float grassy = grassyHere(y);
  {
    ivec2 c_ = ivec2(cover);
    vec4 of_ = vec4((c_.x >> 14) & 31, (c_.x >> 19) & 31, (c_.y >> 8) & 31, (c_.y >> 13) & 31) / 31.0;
    float first = mix(mix(of_.x, of_.y, in_.x), mix(of_.z, of_.w, in_.x), in_.y) + 0.2 * (fract(chance * 13.7) - 0.5);
    int is_ = first > 0.5 ? c_.x & 31 : (c_.x >> 5) & 31;
    tone_ = plantsOf(is_, float((c_.x >> 10) & 15) / 15.0);
    grassy = grassyOf(is_);
    // (Its woods where its cover is woods, standing as its trees do (biomeKit.ts stand), as nearGround has them: its grass grown back elsewhere.)
    float wild = turf.y;
    turf.y = woodAt(q_, p, standOf_(is_)) * woodedOf(is_) * float(c_.y & 255) / 255.0;
    turf.x *= (1.0 - 0.8 * turf.y) / max(1.0 - 0.8 * wild, 0.2);
    type_ = grassOf_(is_, turf.y, summerHere(y), chance);
  }
  // (As thick as its grass grows, in its bunches: GRASSES.)
  float shown = smoothstep(0.0, 0.25, turf.x * grassy * 1.2 * G_THICK[type_] - 0.12 - 0.85 * chance);
  shown *= mix(1.0, smoothstep(0.4, 0.6, same((p + u_unrolled) * 3.3, 79)), G_CLUMPS[type_]);
  float there = 1.0;
  float fade = 1.0;
  if (u_far < 0.5) {
    // (Near, how much of it is there so far off, this frame: fewer the farther (share()), giving way to the cards, or, none farther, gone by the end of
    // how far they are drawn. The cards: the same, as they are drawn, grassCards.ts cardVs.)
    float off = length(vec3(p.x, y, p.y) - u_eyeAt);
    there = clamp(${THIN_FROM.toFixed(1)} / off, 0.1, 1.0);
    fade = smoothstep(0.0, 0.12, there * 1.12 - order) * (1.0 - smoothstep(0.75 * u_grassReach, u_grassReach, off)) * (1.0 - comes(length(p - u_eyeAt.xz), ${(GOES * REACH).toFixed(2)}, ${REACH.toFixed(1)}, fract(chance * 7.7)));
  }
  // (None on bare rock or snow: the ground's own lines there, glTrial.ts linesAt; docs/LAND_UP_CLOSE_PLAN.md phase 1.)
  float rough_ = 260.0 * (${look('rough', 'q_')} - 0.5) + 120.0 * (${look('rough2', 'q_')} - 0.5);
  float bare_ = max(smoothstep(-12.0 * u_here.z, 12.0 * u_here.z, ${BARE_UNDER.toFixed(1)} - summerHere(y + rough_)), smoothstep(-0.01, 0.01, steepOver(n.y, y)));
  shown *= (1.0 - bare_) * (1.0 - smoothstep(-14.0 * u_here.z, 14.0 * u_here.z, -1.0 - summerHere(y + 0.7 * rough_ - 900.0 * max(0.0, 0.78 - n.y))));
  // (Nor under the season's snow: its summer less how much colder it is now, glTrial.ts seasonDrop, as the ground's, cover.ts.)
  shown *= 1.0 - smoothstep(-0.3, 0.3, -1.0 - (summerHere(y) - u_drop));
  // (Nor by the sea's edge. Well under its level, its squares are bare already where that stands, land.ts coversAt; else a hollow lower than it.)
  shown *= y < u_sea - 0.6 ? 1.0 : smoothstep(0.2, 1.0, y - u_sea);
  // (Its colour the ground's there: its meadow's, its dry patches' (nearGround), the tone of its textures under its root; each tuft a little its own.)
  vec3 own = mix(tone_ * vec3(0.8, 0.9, 0.78), grassAt(tone_, ${look('tint', 'q_')}), 0.5) * mix(vec3(0.78, 0.93, 0.8), vec3(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, turf.w)) / vec3(0.93, 0.985, 0.875);
  // (As wide as it stands for: a card's whole patch, metres of it farther off.)
  float size = u_far > 0.5 ? wider : 0.06;
  if (u_groundOn > 0.5) own *= groundOf(ivec2(${MATERIALS.indexOf('grass')}, 0), vec2(1.0, 0.0), 0.0, vec3(p.x, y, p.y), vec3(size, 0.0, 0.0), vec3(0.0, 0.0, size), groundPlanes(n), size).x;
  // (A card less so the more tufts it has, theirs in its picture: as much whatever their size, each had shown as a block from above.)
  own *= 1.0 + 0.16 * (u_far > 0.5 ? min(1.0, 1.5 / wider) : 1.0) * (fract(chance * 5.7) - 0.5);
  // (The gust crossing it: where its front is, in its own phase.)
  float gust = dot(p + u_unrolled, u_wind.xy) * 0.045 + 0.35 * ${look('gust', 'q_')};
  // (As dense to the eye the farther, their blades wider; a card's scale, its own.)
  t_root = vec4(p.x, y, p.y, wider / there);
  t_form = vec4((0.09 + 0.25 * turf.z) * G_TALL[type_] / ${GRASSES.meadow.tall.toFixed(2)} * shown, turn, chance, gust);
  t_tone = vec4(own, shown);
  t_lie = vec4(n.xz, fade, float(type_));
  gl_Position = vec4(0.0);
  gl_PointSize = 1.0;
}`;

/**
 * A blade's corner, its tuft's numbers one an instance (TUFT_VS). `round`: GLSL that has `round_` (glTrial.ts); null: only where it is (the
 * shadows').
 */
export const bladeVs = (round: string | null) => `
// A corner: where its blade stands round its tuft (x, z), its own turn; its side, how far up it, which blade, its chance.
layout(location = 0) in vec3 a_root;
layout(location = 1) in vec4 a_blade;
// Its tuft (TUFT_FEEDBACK).
layout(location = 2) in vec4 a_tuftRoot;
layout(location = 3) in vec4 a_form;
layout(location = 4) in vec4 a_tone;
layout(location = 5) in vec4 a_lie;
uniform vec3 u_eyeAt;
uniform vec3 u_whoAt;
// The puddle jumper parked by the gate: its middle on the chart, how far its ramp is down (0 shut, 1 down); far off where it is not (glTrial.ts).
uniform vec3 u_shipAt;
uniform vec2 u_shipYaw;
${GRASSES_GLSL}
uniform vec4 u_wind;
out vec3 v_at;
out vec3 v_out;
out vec3 v_color;
out float v_thin;
// The ground's lie under it (what it is lit by, as its ground); how much of it is there so far from the eye.
out vec3 v_ground;
out float v_fade;
${round ?? ''}
void main() {
  float w_ = fract(a_form.z + a_blade.z * 0.618 + a_blade.w);
  float c_ = cos(a_form.y);
  float s_ = sin(a_form.y);
  vec2 p = a_tuftRoot.xz + vec2(a_root.x * c_ - a_root.y * s_, a_root.x * s_ + a_root.y * c_);
  float y = a_tuftRoot.y;
  float turn = a_form.y + a_root.z;
  vec2 to = vec2(cos(turn), sin(turn));
  // (Its grass's (GRASSES): so many of its blades seed stems, taller and thin, so many dead.)
  int type_ = int(a_lie.w + 0.5);
  bool stem = fract(w_ * 13.37) < G_HEADS[type_];
  bool dead = fract(w_ * 17.71) < G_DEAD[type_];
  // (A bent blade's last triangle, its foot marked by its up + 1 (blades): a seed stem's head, a panicle widest at its foot on its last 30 %,
  // over a thin stalk.)
  bool head = a_blade.y > 1.01;
  float up = a_blade.y - (head ? 1.0 : 0.0);
  if (stem && up > 0.5 && up < 0.6) up = 0.7;
  // (A plain blade's (its corners' feet at 1.15 each side) seed stem its head alone, as high and as wide as a bent one's: its stalk under a pixel there.
  // Drawn whole as a plain blade, its tip alone pale, its heads were lost between the near blades and the cards: the owner saw a green band, 2026-12-14.)
  bool plain = abs(a_blade.x) > 1.1;
  if (stem && plain) { up = 0.7; head = true; }
  float tall = a_form.x * (0.65 + 0.7 * fract(w_ * 7.3)) * (stem ? 1.4 : 1.0);
  float wide = (0.011 + 0.007 * fract(w_ * 3.1)) * min(1.0, a_tone.w * 2.0) * a_tuftRoot.w * G_WIDE[type_];
  // (Gusts cross it: quick to bend, slow to let go.)
  float front = fract(a_form.w - u_wind.w * 0.16);
  float gust = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  vec2 lean = to * (0.25 + 0.5 * fract(w_ * 11.7)) * G_LEAN[type_] + u_wind.xy * u_wind.z * (0.25 + gust + 0.08 * sin(u_wind.w * 5.0 + w_ * 40.0));
  // (Trodden down where someone stands.)
  vec2 from = p - u_whoAt.xz;
  float near = (1.0 - smoothstep(0.12, 0.5, length(from))) * step(abs(y - u_whoAt.y), 0.4);
  lean += normalize(from + 1e-3) * near * 1.6;
  // (Pressed down under the puddle jumper parked by the gate, as where one stands, out from under its middle: under its belly no higher than it, under its
  // ramp once down flat on the ground; never into its cabin. Turned half a turn, its nose along -z: SHIP_GRASS.)
  // (Into its own frame, turned as it stands, u_shipYaw its yaw's cosine and sine: glShip.ts intoShip.)
  vec2 d = p - u_shipAt.xy;
  vec2 s = vec2(u_shipYaw.x * d.x - u_shipYaw.y * d.y, u_shipYaw.y * d.x + u_shipYaw.x * d.y);
  float aside = 1.0 - smoothstep(${SHIP_GRASS.half.toFixed(2)} - 0.1, ${SHIP_GRASS.half.toFixed(2)} + 0.15, abs(s.x));
  float hull = aside * smoothstep(${SHIP_GRASS.back.toFixed(2)} - 0.15, ${SHIP_GRASS.back.toFixed(2)} + 0.1, s.y) * (1.0 - smoothstep(${SHIP_GRASS.nose.toFixed(2)} - 0.1, ${SHIP_GRASS.nose.toFixed(2)} + 0.15, s.y));
  float ramp = aside * u_shipAt.z * smoothstep(${SHIP_GRASS.end.toFixed(2)} - 0.15, ${SHIP_GRASS.end.toFixed(2)}, s.y) * (1.0 - smoothstep(${SHIP_GRASS.back.toFixed(2)}, ${SHIP_GRASS.back.toFixed(2)} + 0.2, s.y));
  float pressed = max(hull, ramp);
  float cap = ramp > hull ? mix(${SHIP_GRASS.ramp.tip.toFixed(2)}, ${SHIP_GRASS.ramp.hinge.toFixed(2)}, clamp((s.y - ${SHIP_GRASS.end.toFixed(2)}) / ${(SHIP_GRASS.back - SHIP_GRASS.end).toFixed(2)}, 0.0, 1.0)) : ${SHIP_GRASS.under.toFixed(2)};
  // (Only what is taller than what is over it is bent: as much as it is.)
  pressed *= clamp(1.0 - cap / max(tall, 1e-3), 0.0, 1.0) * 2.0;
  pressed = min(pressed, 1.0);
  lean += vec2(sign(-s.x + 1e-3), 0.0) * pressed * 1.6;
  tall = mix(tall, min(tall, cap), min(1.0, max(hull, ramp)));
  float bend = up * up * tall;
  // (A stem's stalk thin, its head wide: a plain blade's corners 1.15 out, its head as wide as a bent one's.)
  float shape = stem ? (head ? (plain ? ${(2.6 / 1.15).toFixed(3)} : 2.6) : 0.35) : 1.0;
  v_at = vec3(p.x, y - 0.01, p.y) + vec3(-to.y, 0.0, to.x) * a_blade.x * wide * shape * (1.0 - up * 0.45) + vec3(lean.x * bend, up * tall * (1.0 - 0.22 * min(1.6, dot(lean, lean)) * up) * (1.0 - 0.5 * near), lean.y * bend);
  v_ground = normalize(vec3(a_lie.x, sqrt(max(0.0, 1.0 - dot(a_lie.xy, a_lie.xy))), a_lie.y));
  v_fade = a_lie.z;
  v_out = normalize(v_ground + 0.25 * vec3(to.x, 0.0, to.y));
  // (Darker at its foot, lighter at its tip, a field of them its ground's colour.)
  v_color = a_tone.rgb * mix(${BLADE_TONE[0].toFixed(2)}, ${BLADE_TONE[1].toFixed(2)}, up) * (0.94 + 0.12 * fract(w_ * 5.7));
  // (Straw where it is dead; a stem's head at its tip.)
  if (dead) v_color = mix(v_color, vec3(${STRAW_TONE.join(', ')}) * mix(0.85, 1.1, up), 0.7);
  if (stem) v_color = mix(v_color, vec3(${HEAD_TONE.join(', ')}) * (0.92 + 0.16 * fract(w_ * 9.1)), head || up > 0.99 ? 0.9 : 0.25 * up);
  v_thin = up;
${round === null ? '' : `  round_(v_at);
  // (Blades stand: they turn a side to the gate.)
  gateOn(v_at, normalize(v_out - 0.5 * vec3(v_at.x, 0.0, v_at.z) / max(length(v_at.xz), 0.5)), v_blue, v_orange);`}
  // (None of it there: left out.)
  gl_Position = v_fade > 0.0 ? u_see * vec4(v_at, 1.0) : vec4(2.0, 2.0, 2.0, 1.0);
}`;

/** The tufts of a patch, those that stay the farthest first: each its place in it (x, z), its turn, its order. */
function tufts(): Float32Array {
  const random = seededRandom(5151, 3);
  return new Float32Array(Array.from({ length: TUFTS }, (_, t) => [random() * PATCH, random() * PATCH, random() * 6.283, t / TUFTS]).flat());
}
/**
 * A tuft's blades round it: bent ones (`fine`) or plain, each its corners (a_root, a_blade). A bent one's last triangle's foot marked, its up + 1:
 * a seed stem's head (bladeVs).
 */
function blades(fine: boolean): Float32Array {
  const random = seededRandom(5152, 3);
  const out: number[] = [];
  for (let b = 0; b < BLADES; b++) {
    const [bx, bz, turn, chance] = [0.11 * (random() - 0.5), 0.11 * (random() - 0.5), random() * 6.283, random()];
    const corner = (side: number, up: number) => out.push(bx, bz, turn, side, up, b / BLADES, chance);
    if (fine) for (const [s, u] of [[-1, 0], [1, 0], [-1, 0.55], [1, 0], [1, 0.55], [-1, 0.55], [-1, 1.55], [1, 1.55], [0, 1]] as const) corner(s, u);
    else for (const [s, u] of [[-1.15, 0], [1.15, 0], [0, 1]] as const) corner(s, u);
  }
  return new Float32Array(out);
}

/** From near to far: how far each goes, m (the last as far as they are drawn: `reach`); whether its blades bend. */
const BANDS = [{ to: 11, fine: true }, { to: 20, fine: false }, { to: REACH, fine: false }] as const;
const bandTo = (i: number, reach: number) => (i === BANDS.length - 1 ? Math.max(BANDS[i - 1]!.to + PATCH, reach) : BANDS[i]!.to);
/** Each patch's numbers (TUFT_VS: a_patch to a_g9). */
const INSTANCE = 48;
/** Its attributes: location, size, where in it. */
const PLACES = [[2, 4, 0], [3, 4, 4], ...Array.from({ length: 10 }, (_, k) => [4 + k, 4, 8 + 4 * k] as const)] as const;
/** A program (glTrial.ts Made): what Turf runs its tufts with. */
type Made = { p: WebGLProgram; u: Record<string, WebGLUniformLocation | null | undefined> };

export class Turf {
  private gl: WebGL2RenderingContext;
  /** Near: each band's patches (its instances, its tufts a patch) and where its tufts' numbers are kept (`from`, tufts). */
  private bands: { vao: WebGLVertexArrayObject; places: WebGLBuffer; each: number; count: number; from: number }[];
  private patches = new Map<string, Float32Array>();
  /** Patches read before the map's finest tiles under them came, and the version of its levels then. */
  private coarse = new Map<string, number>();
  /** The covers at its patches' corners (`corner`), as read at this version of the map's levels. */
  private corners = new Map<string, Covered>();
  private cornersOf = NaN;
  private scratch = new Float32Array(INSTANCE * (2 * Math.ceil(REACH / PATCH) + 2) ** 2);
  /** How far they were drawn at the last `prepare`, m. */
  private reach = REACH;
  /** The grass past them (grassCards.ts). */
  readonly far: FarGrass;
  /** The blades of a tuft, bent or plain: their corners, read with their tuft's numbers beside (`draw`). */
  private meshes: { vao: WebGLVertexArrayObject; corners: number }[];
  /** Every tuft's numbers this frame (TUFT_VS), room for so many; what writes them; whether this frame's are worked out. */
  private out: WebGLBuffer;
  private room = 0;
  private feedback: WebGLTransformFeedback;
  private worked = false;
  /**
   * How far the chart has moved along its own axes since it was the gate's (globe.ts origin.unrolled), m: its patches and cells are keyed by the
   * chart's places plus this, so that, as it moves, the grass stays where it is (the same grass all along one's way; anonymous, not the same for
   * whoever comes another way, as what stands is: treePlaces.ts, thingPlaces.ts).
   */
  unrolled: readonly [number, number] = [0, 0];
  /** Another world placed in this one's stead (glTrial.ts worldPlaced): all it made of the land made again, its covers read anew. */
  forget() {
    this.moved(0, 0, true);
    this.corners.clear();
    this.cornersOf = NaN;
  }
  /** The chart moved (globe.ts recentre): what it holds moved as far (dx, dz, m), or, `fresh`, all of it made again (it went back to the gate's own). */
  moved(dx: number, dz: number, fresh: boolean) {
    if (fresh) [this.patches, this.coarse].forEach((m) => m.clear());
    else for (const p of this.patches.values()) [p[0], p[1]] = [p[0]! + dx, p[1]! + dz];
    this.far.moved(dx, dz, fresh);
  }

  constructor(gl: WebGL2RenderingContext) {
    this.gl = gl;
    this.far = new FarGrass(gl);
    this.out = gl.createBuffer()!;
    this.feedback = gl.createTransformFeedback()!;
    const table = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, table);
    gl.bufferData(gl.ARRAY_BUFFER, tufts(), gl.STATIC_DRAW);
    this.meshes = [blades(true), blades(false)].map((data) => {
      const vao = gl.createVertexArray()!;
      const buffer = gl.createBuffer()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
      for (const [at, n, from] of [[0, 3, 0], [1, 4, 3]] as const) {
        gl.enableVertexAttribArray(at);
        gl.vertexAttribPointer(at, n, gl.FLOAT, false, 28, from * 4);
      }
      // (Its tuft's numbers: pointed at each band's as it is drawn.)
      tuftsOn(gl);
      return { vao, corners: data.length / 7 };
    });
    this.bands = BANDS.map((_, i) => {
      const vao = gl.createVertexArray()!;
      const places = gl.createBuffer()!;
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, table);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 16, 0);
      gl.bindBuffer(gl.ARRAY_BUFFER, places);
      for (const [at, n, from] of PLACES) {
        gl.enableVertexAttribArray(at);
        gl.vertexAttribPointer(at, n, gl.FLOAT, false, INSTANCE * 4, from * 4);
        gl.vertexAttribDivisor(at, 1);
      }
      // (Those that have thinned out by where the band begins aren't worked out at all.)
      const begins = i ? Math.max(0, BANDS[i - 1]!.to - PATCH) : 0;
      return { vao, places, each: Math.min(TUFTS, Math.ceil(share(begins) * 1.12 * TUFTS)), count: 0, from: 0 };
    });
    gl.bindVertexArray(null);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  /** The covers at a patch's corner (its place in the grid of patches), its neighbours' too: read once, and again once the map's levels have changed. */
  private corner(i: number, j: number): Covered {
    if (this.cornersOf !== groundVersion()) [this.cornersOf, this.corners] = [groundVersion(), new Map()];
    const key = `${i},${j}`;
    let c = this.corners.get(key);
    if (!c) {
      const [x, z] = [i * PATCH - this.unrolled[0], j * PATCH - this.unrolled[1]];
      if (this.corners.size > 4000) this.corners.clear();
      this.corners.set(key, (c = coversAt(x, z, groundAt(x, z), PATCH)));
    }
    return c;
  }
  /** A patch held, and whether it is as it should be (one read before the map's finest tile there came is read again once its levels have changed). */
  private held(i: number, j: number): { p: Float32Array | undefined; stale: boolean } {
    const key = `${i},${j}`;
    const p = this.patches.get(key);
    const coarse = this.coarse.get(key);
    return { p, stale: !p || (coarse !== undefined && coarse !== groundVersion()) };
  }
  private make(i: number, j: number): Float32Array {
    const key = `${i},${j}`;
    if (this.patches.size > 4000) [this.patches.clear(), this.coarse.clear()];
    const [x, z] = [i * PATCH - this.unrolled[0], j * PATCH - this.unrolled[1]];
    const p = new Float32Array(INSTANCE);
    p.set([x, z, 1, groundAt(x + PATCH / 2, z + PATCH / 2)]);
    if (groundPatch(x, z, PATCH, p, 4)) this.coarse.delete(key);
    else this.coarse.set(key, groundVersion());
    // (Its covers at its corners, in its ground's two spare numbers: a_g9.zw.)
    p.set(packCovers([this.corner(i, j), this.corner(i + 1, j), this.corner(i, j + 1), this.corner(i + 1, j + 1)]), INSTANCE - 2);
    this.patches.set(key, p);
    return p;
  }

  /** The patches the eye sees, by band; `planes`: its sides. Their tufts' numbers are worked out after (`work`). None on a world where no plant grows. */
  prepare(eye: { x: number; y: number; z: number }, planes: readonly Plane[], reach = REACH, hidden?: (x: number, y: number, z: number, r: number) => boolean) {
    const gl = this.gl;
    this.reach = reach;
    this.worked = false;
    const lists: Float32Array[][] = BANDS.map(() => []);
    const high = worldKit.noPlants > 0.5 ? Infinity : eye.y - groundAt(eye.x, eye.z);
    const near = Math.min(reach, REACH);
    // (Its cards wholly behind thick woods not drawn: `hidden`; its blades, near, always.)
    this.far.prepare(eye, planes, reach, high < reach && reach > REACH, this.unrolled, hidden);
    const [ux, uz] = this.unrolled;
    const wanted: { i: number; j: number; off: number }[] = [];
    const show = (p: Float32Array, i: number, j: number, off: number) => {
      if (isSeen(planes, (i + 0.5) * PATCH - ux, p[3]!, (j + 0.5) * PATCH - uz, 4.2)) lists[BANDS.findIndex((_, b) => off - 0.7 * PATCH <= bandTo(b, near))]?.push(p);
    };
    if (high < reach)
      for (let i = Math.floor((eye.x + ux - near) / PATCH); i <= (eye.x + ux + near) / PATCH; i++)
        for (let j = Math.floor((eye.z + uz - near) / PATCH); j <= (eye.z + uz + near) / PATCH; j++) {
          const [dx, dz] = [(i + 0.5) * PATCH - ux - eye.x, (j + 0.5) * PATCH - uz - eye.z];
          const off = Math.hypot(dx, dz);
          if (off > near) continue;
          const { p, stale } = this.held(i, j);
          if (stale) wanted.push({ i, j, off });
          if (p) show(p, i, j, off);
        }
    if (wanted.length) {
      const until = performance.now() + PATCHES_MS;
      wanted.sort((a, b) => a.off - b.off);
      for (const { i, j, off } of wanted) {
        const { p } = this.held(i, j);
        const made = this.make(i, j);
        // (One read again: drawn as it was this beat.)
        if (!p) show(made, i, j, off);
        if (performance.now() > until) break;
      }
    }
    this.bands.forEach((b, k) => {
      b.count = lists[k]!.length;
      if (b.count === 0) return;
      const all = this.scratch.subarray(0, b.count * INSTANCE);
      lists[k]!.forEach((p, i) => all.set(p, i * INSTANCE));
      gl.bindBuffer(gl.ARRAY_BUFFER, b.places);
      gl.bufferData(gl.ARRAY_BUFFER, all, gl.DYNAMIC_DRAW);
    });
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
  }

  /**
   * Every near tuft's numbers worked out for this frame (TUFT_VS, `made`: its program, its uniforms set), each band's one after the other in `out`,
   * and those of the cards that aren't yet (`from`: FarGrass.work). Before anything draws them, what hides the gate's lights too.
   */
  work(made: Made, from: Float32Array) {
    const gl = this.gl;
    let at = 0;
    for (const b of this.bands) {
      b.from = at;
      at += b.count * b.each;
    }
    this.worked = at > 0;
    if (at > this.room) {
      this.room = Math.ceil(at * 1.25);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.out);
      gl.bufferData(gl.ARRAY_BUFFER, this.room * TUFT * 4, gl.DYNAMIC_COPY);
      // (Never bound as it is written: WebGL refuses to write what is bound elsewhere.)
      gl.bindBuffer(gl.ARRAY_BUFFER, null);
    }
    gl.useProgram(made.p);
    gl.bindTransformFeedback(gl.TRANSFORM_FEEDBACK, this.feedback);
    gl.enable(gl.RASTERIZER_DISCARD);
    gl.uniform1f(made.u.u_far!, 0);
    for (const b of this.bands) {
      if (!b.count) continue;
      gl.bindVertexArray(b.vao);
      gl.bindBufferRange(gl.TRANSFORM_FEEDBACK_BUFFER, 0, this.out, b.from * TUFT * 4, b.count * b.each * TUFT * 4);
      gl.beginTransformFeedback(gl.POINTS);
      gl.drawArraysInstanced(gl.POINTS, 0, b.each, b.count);
      gl.endTransformFeedback();
    }
    gl.bindBufferBase(gl.TRANSFORM_FEEDBACK_BUFFER, 0, null);
    gl.uniform1f(made.u.u_far!, 1);
    this.far.work(from);
    gl.disable(gl.RASTERIZER_DISCARD);
    gl.bindTransformFeedback(gl.TRANSFORM_FEEDBACK, null);
    gl.bindVertexArray(null);
  }

  /** Its blades near, this frame's tufts worked out (`work`). `within`, `beyond`: only the bands that have some so near, or farther, m. */
  draw(within = Infinity, beyond = 0) {
    if (!this.worked) return;
    const gl = this.gl;
    // (Those coming or going a part of each pixel at a time: grassCards.ts FADED_GLSL.)
    gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.out);
    this.bands.forEach((b, i) => {
      if (b.count === 0 || (i && BANDS[i - 1]!.to > within) || bandTo(i, Math.min(this.reach, REACH)) + PATCH < beyond) return;
      const { vao, corners } = this.meshes[BANDS[i]!.fine ? 0 : 1]!;
      gl.bindVertexArray(vao);
      tuftsFrom(gl, b.from);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, corners, b.count * b.each);
    });
    gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
    gl.bindBuffer(gl.ARRAY_BUFFER, null);
    gl.bindVertexArray(null);
  }
}
