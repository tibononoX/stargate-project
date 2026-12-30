// Made from the game's shaders by tools/today/modules.mjs.
//! uses: apart, apart_bed, bound, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pieces, world

var<private> a_grid: vec2f;

// Its patch: its middle on the cube (the gate's land's frame) and its depth; a quad's step along and which quarter; across and how far faded in;
// from the eye to its middle on the planet's sphere (m) and its square of the atlas.
var<private> a_middle: vec4f;

var<private> a_along: vec4f;

var<private> a_across: vec4f;

var<private> a_from: vec4f;

var<private> v_at: vec3f;

// Its slopes' places (terrain.ts SLOPES): its slot, its parent's (-1: none), where it lies in its parent; its grid point and how far it has turned
// into its parent; its grid's way along (the gate's land's frame: its slopes' frame, terrain.ts slopeFrame).
var<private> v_slots: vec4i;

fn main_() {
  // (terrainGlsl.ts quarterCode and slotCode.)
  let code: i32 = i32(a_along.w);
  let quarter: i32 = code & 3;
  var ab: vec2f = a_grid + vec2f(f32(quarter & 1), f32(quarter >> 1u)) * 16.0;
  let slots: i32 = i32(a_from.w);
  let slot: i32 = slots % 1024;
  v_slots = vec4i(slot, slots / 1024 - 1, (code >> 2u) & 1, (code >> 3u) & 1);
  v_along = a_along.xyz;
  let at: vec2i = vec2i(slot % 32, slot / 32) * 35 + 1 + vec2i(ab);
  var d: vec3f;
  var off: vec3f = offOf(ab, &d);
  // (How far it has turned into its parent, by its distance at the eye's ground; a patch new fades in from its parent's.)
  let depth: i32 = i32(a_middle.w) & 63;
  v_fires = i32(a_middle.w) >> 6u;
  var k: f32 = 0.0;
  if (depth > 0) {
    let r: f32 = fr.u_range[depth].x;
    let from_: f32 = fr.u_start[depth].x * r;
    k = clamp((length(a_from.xyz + world_.R_ * off + fr.u_terrain.x * d) - from_) / (r - from_), 0.0, 1.0);
  }
  k = max(k, 1.0 - a_across.w);
  v_depth = f32(depth) - k;
  var h: f32 = heightOf(at, k);
  let near: vec4f = vec4f(heightOf(at + vec2i(1, 0), k), heightOf(at - vec2i(1, 0), k), heightOf(at + vec2i(0, 1), k), heightOf(at - vec2i(0, 1), k));
  // (Its quarter's outermost points a hair past its edges, on the land beside it: terrain.ts overlapAt; its grid's step as at its face's middle. So near that
  // its way there is a straight step.)
  var past: vec2f = step(vec2f(15.5), a_grid) - step(a_grid, vec2f(0.5));
  let bend: vec2f = abs(vec2f(near.x + near.y, near.z + near.w) - 2.0 * h);
  past *= min(0.03125, world_.bentBy_ * exp2(-f32(depth)) / max(bend.x + bend.y, 1e-6));
  h += abs(past.x) * (select(near.y, near.x, past.x > 0.0) - h) + abs(past.y) * (select(near.w, near.z, past.y > 0.0) - h);
  ab += past;
  var by: vec3f = (past.x * a_along.xyz + past.y * a_across.xyz) / length(a_middle.xyz);
  by -= d * dot(d, by);
  off += by;
  d += by;
  v_abk = vec3f(ab, k);
  let kept_: vec4u = fetch_u_atlas(at, 0);
  v_climate = climateKept(kept_.zw);
  v_shape = shapeKept(kept_.zw);
  v_k = look_u_climate(asideOf(fr.u_toMap * d), 0.0).xyz;
  let pole_: vec3f = poleOf();
  let lat_: f32 = dot(pole_, d);
  let north_: vec3f = transpose(fr.u_origin) * carried(pole_ - d * lat_, d, fr.u_origin[1]);
  v_north = vec3f(north_.xz / max(length(north_.xz), 1e-6), northBy(lat_));
  var wet_: vec4f;
  let map_: vec4f = mapAt(d, &wet_);
  v_lie = vec3f(map_.w * fr.u_land.y, ruggedAt(d, map_), map_.x);
  v_q = a_from.xyz + world_.R_ * off + fr.u_lift;
  // (Where it is on the chart: near the eye from the eye, in small numbers, as exact as the land under it; far off, as the chart has its way.)
  let o_: vec3f = transpose(fr.u_origin) * d;
  let r_: f32 = length(o_.xz);
  var t1_: vec2f;
  if (r_ < 1e-9) {
    t1_ = vec2f(0.0);
  } else {
    t1_ = o_.xz / r_ * angleOf(r_, o_.y) * world_.R_;
  }
  let chart_: vec2f = t1_;
  let p: vec2f = mix(fr.u_eyeAt.xz + (v_q * fr.u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  // (Where it is drawn, its sea's surface: how far under it a coarse piece's points lie (DIPS) is for where its shores run alone, v_at's height. Drawn down
  // there, the deep sea had more air before it than its coasts, from space: paler, 2026-12-12.)
  // (A hollow lower than the sea, further under it than that, as it lies.)
  let dips: f32 = 0.01 * max(0.0, 2.0 * world_.R_ * length(a_along.xyz) / length(a_middle.xyz) - 20.0);
  sunk_ = 0.0;
  var under_: f32 = 0.0;
  if (drowned() && waterKept()) {
    h -= bedUnder(slot, v_slots, v_abk);
  } else if (waterKept() && waterApart_()) {
    // (Its water drawn apart from it near the eye: the land at its bed, or that water's top, apart.wgsl. None by a river, whose bed is narrower than these points stand apart.)
    let top: vec3f = a_from.xyz + world_.R_ * off + select(max(h, fr.u_terrain.y), h, h < fr.u_terrain.y - dips - 0.01) * d;
    sunk_ = sunkAt_(length(top), h);
    if (sunk_ > 0.0) {
      let deep: f32 = waterUnder_(slot, v_slots, v_abk);
      sunk_ = select(sunk_, 0.0, riversBy_);
      if (TOP_) {
        under_ = max(-deep, 0.0);
      } else if (deep > 0.0 && sunk_ > 0.0) {
        under_ = sunk_ * deep;
      }
    }
  }
  let rel: vec3f = a_from.xyz + world_.R_ * off + (select(max(h, fr.u_terrain.y), h, h < fr.u_terrain.y - dips - 0.01 || drowned()) - under_) * d;
  // (No slope of its own: each pixel has its patch's, at twice its grid's resolution, glLandOnce.ts SLOPES_NORMAL_GLSL.)
  v_out = vec3f(0.0, 1.0, 0.0);
  v_at = vec3f(p.x, h, p.y);
  v_way = d;
  v_color = vec3f(0.0);
  v_rel = rel * fr.u_eyeFrame;
  gl_Position = dr.u_see * vec4f(v_rel, 1.0);
}
