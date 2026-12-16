// What fire made of the land, painted (the biomes plan's phase 9, docs/biomes-plan/14; fire.ts says where): bare lava black, cracked in plates; molten rock between cooled
// crust, as bright as it is hot; an old flow's black rock among its first plants; ash; hot springs' white sinter, their clear blue pools in their rings of microbes. GLSL alone,
// for the land's shader (glTrial.ts): `groundByFire` before its colours are mixed, `fireOver` once they are, its light of its own left in `fireGlow_`.
import { COVERS } from './cover.ts';
import { LAVA_CD, SUN_LUX } from './lamps.ts';

/** How bright molten rock is, cd/m²: its cooled crust's cracks, its open melt at its hottest (some 1,150 °C; as bright as a painter has it by day, over a black body's 3,000). */
export const MOLTEN = { crust: 1200, melt: 16_000, mean: LAVA_CD } as const;
/** Colours, as they reflect: fresh lava, weathered; ash; sinter; a pool's shallows and its depth; its rings outward, with life and by minerals alone. */
export const FIRE_PAINTS = {
  lava: [0.17, 0.165, 0.17], worn: [0.3, 0.285, 0.28], ash: [0.265, 0.262, 0.268], moss: [0.5, 0.53, 0.38], sinter: [0.87, 0.85, 0.79], shallow: [0.36, 0.68, 0.66], deep: [0.06, 0.34, 0.52],
  rings: [[0.82, 0.74, 0.26], [0.8, 0.47, 0.16], [0.5, 0.3, 0.18]], minerals: [[0.86, 0.82, 0.55], [0.76, 0.7, 0.55], [0.68, 0.64, 0.58]],
} as const;
/** How wide a pool's rings are, m, out from its edge: yellow to the first, orange to the second, rust to the third, gone by the last; those of minerals alone half as wide. */
export const RINGS = [0.7, 1.9, 3.8, 6] as const;
/** Hot springs' pools lie on ground no steeper than the first of these (the tangent of its big forms'), none over the second: no water stands on a slope. */
export const LEVEL = [0.1, 0.18] as const;
/** Its plates of crust, m across, near and from farther off; how wide the cracks between them, of that. */
const PLATES = [1.7, 9] as const;

const f = (v: number) => (Number.isInteger(v) ? v.toFixed(1) : String(v));
const v3 = (c: readonly number[]) => `vec3(${c.map((v) => v.toFixed(3)).join(', ')})`;
const cw = (c: (typeof COVERS)[number]) => `cw${COVERS.indexOf(c)}_`;
export const FIRE_PAINT_GLSL = `
// How much of it is sinter, a pool; the light it gives of its own, lit by what is molten.
float sinterK_ = 0.0;
float springK_ = 0.0;
vec3 fireGlow_ = vec3(0.0);
float fireHash(vec2 c) { return float(fireMix(uint(int(c.x) * 73856093) ^ uint(int(c.y) * 19349663)) & 0xffffu) / 65535.0; }
// Plates of crust (cells round scattered middles): how near the crack between two (0 on it), its own number.
vec2 platesAt(vec2 p) {
  vec2 c = floor(p);
  float a = 9.0;
  float b = 9.0;
  float own = 0.0;
  for (int k = 0; k < 9 + u_zero; k++) {
    vec2 o = c + vec2(float(k % 3 - 1), float(k / 3 - 1));
    float h = fireHash(o);
    float d = length(o + vec2(h, fireHash(o + 57.0)) - p) * (0.75 + 0.5 * fireHash(o + 113.0));
    if (d < a) {
      b = a;
      a = d;
      own = h;
    } else if (d < b) b = d;
  }
  return vec2(b - a, own);
}
// Before its colours are mixed: its springs' ground, bare and white (no grass, no wood, its crust's texture).
void groundByFire(float px) {
  // (None under its sea nor in its lakes.)
  if (fireField_ < -20.0 || v_at.y - u_land.x < 0.3 && sealess_ < 0.5 || pieceWater_.x > 0.0 && waterKept()) return;
  sinterK_ = smoothstep(-5.0, 5.0, fireField_);
  // (Its pools shrink as its ground steepens, to nothing.)
  firePool_ -= 2.0 * firePoolWide_ * smoothstep(${f(LEVEL[0])}, ${f(LEVEL[1])}, wetTan_);
  springK_ = smoothstep(0.0, 0.15 + px, firePool_);
  soilC_ = mix(soilC_, ${v3(FIRE_PAINTS.sinter)}, sinterK_);
  saltK_ = max(saltK_, sinterK_);
  bared_ = max(bared_, sinterK_);
  filmK_ = max(filmK_, 0.75 * springK_);
  woodedC_ *= 1.0 - sinterK_;
}
// Its colour c once mixed, px the pixel, m.
// What fire laid there, as the covers' shares have it now: its fresh flows, its old ones, its ash; their colours over the ground c where a pixel is too wide for
// anything finer (fireOver's means).
vec3 fireLaid() { return vec3(max(0.0, ${cw('fresh lava')} - burntAsh_), ${cw('old lava')}, burntAsh_); }
vec3 fireFar(vec3 c, vec3 laid) {
  vec3 rock = mix(${v3(FIRE_PAINTS.lava)}, ${v3(FIRE_PAINTS.worn)}, smoothstep(10.0, 1200.0, fireYears_));
  c = mix(c, rock * mix(1.0, clamp(dot(c, vec3(0.3, 0.5, 0.2)) / 0.3, 0.6, 1.5), 0.35), laid.x);
  c = mix(c, mix(rock * 0.85, ${v3(FIRE_PAINTS.moss)}, 0.22), laid.y * 0.75 * 0.4);
  c = mix(c, ${v3(FIRE_PAINTS.ash)}, 0.85 * laid.z);
  return mix(c, ${v3(FIRE_PAINTS.ash)}, 0.45 * (1.0 - burnt_) * smoothstep(0.1, 0.5, fireAsh_) * (1.0 - smoothstep(15.0, 120.0, fireAshYears_)));
}
vec3 fireOver(vec3 c, float px) {
  vec2 p = firePlace_;
  if (sinterK_ > 0.0) {
    float life = 1.0 - kit_.y;
    float out_ = -firePool_ * mix(2.0, 1.0, life) * (1.0 + 0.45 * rag(p, 1.9, 3.0) + 0.3 * rag(p, 0.7, 5.0)) * 9.0 / (4.0 + firePoolWide_);
    float by = 0.35 + 0.5 * px;
    vec3 ring = mix(mix(${v3(FIRE_PAINTS.minerals[0])}, ${v3(FIRE_PAINTS.rings[0])}, life), mix(${v3(FIRE_PAINTS.minerals[1])}, ${v3(FIRE_PAINTS.rings[1])}, life), smoothstep(${f(RINGS[0])} - by, ${f(RINGS[0])} + by, out_));
    ring = mix(ring, mix(${v3(FIRE_PAINTS.minerals[2])}, ${v3(FIRE_PAINTS.rings[2])}, life), smoothstep(${f(RINGS[1])} - by, ${f(RINGS[1])} + by, out_));
    c = mix(c, ring * (0.96 + 0.08 * rag(p, 0.45, 2.0)), sinterK_ * 0.9 * (1.0 - smoothstep(${f(RINGS[2])}, ${f(RINGS[3])}, out_)));
    vec3 water = mix(${v3(FIRE_PAINTS.shallow)}, ${v3(FIRE_PAINTS.deep)}, smoothstep(0.15, 0.6, firePool_ / firePoolWide_));
    c = mix(c, water, springK_);
  }
  float fresh = max(0.0, ${cw('fresh lava')} - burntAsh_);
  float old = ${cw('old lava')};
  float ash = burntAsh_;
  if (fresh + old + ash > 0.001) {
    vec2 near = px < 0.9 && fresh + old > 0.0 ? platesAt(p / ${f(PLATES[0])} + 0.22 * vec2(rag(p, 0.6, 1.0), rag(p, 0.5, 4.0))) : vec2(1.0, 0.5);
    vec2 wide = px < 5.0 && fresh + old > 0.0 ? platesAt(p / ${f(PLATES[1])} + 0.2 * vec2(rag(p, 2.1, 1.0), rag(p, 1.7, 4.0))) : vec2(1.0, 0.5);
    float seenNear = 1.0 - smoothstep(0.3, 0.9, px);
    float seenWide = 1.0 - smoothstep(1.6, 5.0, px);
    float cracks = max(seenNear * (1.0 - smoothstep(0.02, 0.04 + 0.08 * near.y + 0.5 * px, near.x)), seenWide * (1.0 - smoothstep(0.01, 0.02 + 0.06 * wide.y + 0.1 * px, wide.x)));
    vec3 rock = mix(${v3(FIRE_PAINTS.lava)}, ${v3(FIRE_PAINTS.worn)}, smoothstep(10.0, 1200.0, fireYears_));
    rock *= (0.86 + 0.28 * mix(0.5, wide.y, seenWide)) * (0.9 + 0.2 * mix(0.5, near.y, seenNear)) * (1.0 - 0.42 * cracks);
    float own = dot(c, vec3(0.3, 0.5, 0.2));
    c = mix(c, rock * mix(1.0, clamp(own / 0.3, 0.6, 1.5), 0.35), fresh * (1.0 - snowNow_));
    // (An old flow's rock shows between its plants, grey with moss and lichen.)
    float shows = mix(0.4, smoothstep(0.1, 0.5, rag(p, 5.3, 2.0) * 0.6 + rag(p, 2.2, 6.0) * 0.4 + 0.15), 1.0 - smoothstep(1.0, 5.0, px));
    c = mix(c, mix(rock * 0.85, ${v3(FIRE_PAINTS.moss)}, 0.22), old * 0.75 * shows * (1.0 - snowNow_));
    c = mix(c, ${v3(FIRE_PAINTS.ash)}, 0.85 * ash * (1.0 - snowNow_));
    // Molten: its crust's plates black, its cracks glowing; open melt in pools among them.
    float melt = smoothstep(0.0, 4.0 + px, fireMolten_) * fresh;
    if (melt > 0.0) {
      float pools = 0.5 * rag(p, 23.0, 2.0) + 0.5 * rag(p, 8.0, 7.0);
      float open = smoothstep(0.2, 0.55, pools + 0.15 * wide.y);
      float hot = max(open, mix(0.12, cracks * (0.35 + 0.65 * smoothstep(-0.5, 0.3, pools)), seenWide));
      // (As bright as it is hot; at night, the eye wide open, never so far past what it bears that all of it goes one white: the hotter, the more it may.)
      float bright = mix(${f(MOLTEN.crust)}, ${f(MOLTEN.melt)}, hot * hot) * hot * lavaOn_.y / ${f(SUN_LUX)};
      float most = 0.05 + 1.9 * hot * hot;
      vec3 glow = mix(vec3(1.0, 0.09, 0.005), vec3(1.0, 0.4, 0.07), hot * (2.0 - hot)) * (bright * most / (bright + most));
      // (Too far to tell its pools from its crust: their mean.)
      float all = ${f(MOLTEN.mean)} * lavaOn_.y / ${f(SUN_LUX)};
      fireGlow_ += mix(glow, vec3(1.0, 0.3, 0.04) * (all * 0.6 / (all + 0.6)), smoothstep(4.0, 14.0, px)) * melt;
    }
  }
  // (A thin fall of ash dusts what still grows round it.)
  c = mix(c, ${v3(FIRE_PAINTS.ash)}, 0.45 * (1.0 - burnt_) * smoothstep(0.1, 0.5, fireAsh_) * (1.0 - smoothstep(15.0, 120.0, fireAshYears_)) * (1.0 - snowNow_));
  // What is molten lights the ground by it.
  if (fireMolten_ > -90.0) fireGlow_ += reflects(c) * vec3(1.0, 0.36, 0.08) * min(1.6, 0.28 * ${f(MOLTEN.mean)} * lavaOn_.y / ${f(SUN_LUX)}) * (1.0 - smoothstep(0.0, 5.0, fireMolten_)) * (1.0 - smoothstep(50.0, 90.0, -fireMolten_)) / (1.0 + pow(max(0.0, -fireMolten_) / 8.0, 2.0));
  return c;
}`;
