// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/crowns, made/inputs, made/pieces, made/rivers, world

var<private> v_at: vec3f;

// Its slopes' places (terrain.ts SLOPES): its slot, its parent's (-1: none), where it lies in its parent; its grid point and how far it has turned
// into its parent; its grid's way along (the gate's land's frame: its slopes' frame, terrain.ts slopeFrame).
var<private> v_slots: vec4i;

fn main_() {
  var n: vec3f = normalize(v_out);
  var mesh: vec3f = n;
  // (Its patch's slopes, kept at twice its mesh's resolution, as far as it has turned into its parent its parent's: docs/PLANET_TERRAIN_PLAN.md
  // phase 7, terrain.ts patchSlopes and slopeOf.)
  // (How far along its piece a pixel goes: its rivers' width in it. Taken before any branch.)
  let ab_: vec4f = vec4f(dpdx(v_abk.xy), dpdy(v_abk.xy));
  if (v_slots.x >= 0) {
    var s: vec4f = slopesAt(v_slots.x, 2.0 * v_abk.xy);
    if (v_slots.y >= 0 && v_abk.z > 0.0) {
      let craters: vec2f = pieceCraters_;
      let water: vec4f = pieceWater_;
      s = mix(s, slopesAt(v_slots.y, vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z);
      pieceCraters_ = mix(craters, pieceCraters_, v_abk.z);
      pieceWater_ = mix(water, pieceWater_, v_abk.z);
    }
    if (riversBy_) {
      riversOver(v_slots.x, v_abk.xy, select(-1, v_slots.y, v_abk.z > 0.0), 0.5 * (vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z, ab_.xy, ab_.zw, world_.spacing_ / exp2(v_depth));
    }
    let d: vec3f = normalize(v_way);
    let e1: vec3f = normalize(v_along - d * dot(d, v_along));
    let e2: vec3f = cross(d, e1);
    let back_: mat3x3f = transpose(fr.u_origin);
    n = normalize(back_ * carried(s.x * e1 + s.y * e2 + sqrt(max(0.0, 1.0 - dot(s.xy, s.xy))) * d, d, fr.u_origin[1]));
    mesh = normalize(back_ * carried(s.z * e1 + s.w * e2 + sqrt(max(0.0, 1.0 - dot(s.zw, s.zw))) * d, d, fr.u_origin[1]));
  }
  g0 = vec4u(bitcast<vec3u>(v_q), bitcast<u32>(max(length(fwidth(v_at.xz)), 1e-30)));
  var t1_: u32;
  if (waterKept()) {
    t1_ = waterPacked(pieceWater_.x, pieceWater_.y, pieceWater_.z, pieceWater_.w);
  } else {
    t1_ = 0u;
  }
  g1 = vec4u(bitcast<u32>(v_at.y), t1_, bitcast<vec2u>(v_climate));
  g2 = vec4u(pack2x16float(v_k.xy), pack2x16float(vec2f(v_k.z, v_lie.z)), pack2x16float(v_lie.xy), octOf(mesh));
  g3 = vec4u(octOf(n), pack2x16float(v_north.xy), pack2x16float(vec2f(v_north.z, v_shape.z)), pack2x16float(vec2f(v_shape.x - v_shape.y, v_depth)));
  gw = bitcast<u32>(gl_FragCoord.w);
}

var<private> g0: vec4u;

var<private> g1: vec4u;

var<private> g2: vec4u;

var<private> g3: vec4u;

var<private> gw: u32;
