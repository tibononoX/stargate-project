// Made from the game's shaders by tools/today/modules.mjs.
//! uses: apart, bound, flow, iceWalls, made/blocks, made/crowns, made/inputs, made/pieces, made/rivers, rockWalls, slabsSeen, soils, world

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
  flowOn_ = vec2f(0.0);
  flow_ = vec2f(0.0);
  let ab_: vec4f = vec4f(dpdx(v_abk.xy), dpdy(v_abk.xy));
  let high_: vec2f = vec2f(dpdx(v_at.y), dpdy(v_at.y));
  if (v_slots.x >= 0) {
    var s: vec4f = slopesAt(v_slots.x, 2.0 * v_abk.xy);
    if (v_slots.y >= 0 && v_abk.z > 0.0) {
      let craters: vec2f = pieceCraters_;
      let form: vec2f = pieceForm_;
      let rock: f32 = pieceRock_;
      let slab: f32 = pieceSlab_;
      let shore: f32 = pieceShore_;
      let water: vec4f = pieceWater_;
      s = mix(s, slopesAt(v_slots.y, vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z);
      pieceCraters_ = mix(craters, pieceCraters_, v_abk.z);
      pieceForm_ = formBetween_(form, pieceForm_, rock, pieceRock_, v_abk.z);
      pieceRock_ = mix(rock, pieceRock_, v_abk.z);
      pieceSlab_ = mix(slab, pieceSlab_, v_abk.z);
      pieceShore_ = mix(shore, pieceShore_, v_abk.z);
      pieceWater_ = waterBetween_(water, pieceWater_, v_abk.z);
    }
    formSettled_();
    if (riversBy_) {
      riversOver(v_slots.x, v_abk.xy, select(-1, v_slots.y, v_abk.z > 0.0), 0.5 * (vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z, ab_.xy, ab_.zw, world_.spacing_ / exp2(v_depth));
    }
    let d: vec3f = normalize(v_way);
    let e1: vec3f = normalize(v_along - d * dot(d, v_along));
    let e2: vec3f = cross(d, e1);
    // (Its bed's own slopes, the eye under water or its water drawn apart from it: that water's level surface less how its depth changes. A piece's second way goes against e2.)
    let bared: f32 = select(sunk_, 1.0, drowned());
    // (Its big slope so by its sea's edge wherever it is seen from, a step out of the water too: half level by the water beside it, the last metres of every warm shore were a mangrove's
    // black mud, ticket 307.)
    let edge_: f32 = select(0.0, 1.0 - smoothstep(0.8, 1.5, abs(pieceWater_.x)), waterKept() && abs(v_at.y - fr.u_land.x) < 2.0);
    if ((bared > 0.0 && pieceWater_.x > 0.0) || edge_ > 0.0) {
      let t: vec2f = 2.0 * v_abk.xy;
      let lo: vec2f = max(t - 1.0, vec2f(0.0));
      let hi: vec2f = min(t + 1.0, vec2f(64.0));
      let apart: vec2f = (hi - lo) * 0.5 * world_.spacing_ / exp2(v_depth + v_abk.z);
      let falls: vec2f = vec2f(deepOn(v_slots.x, vec2f(hi.x, t.y)) - deepOn(v_slots.x, vec2f(lo.x, t.y)), deepOn(v_slots.x, vec2f(t.x, lo.y)) - deepOn(v_slots.x, vec2f(t.x, hi.y))) / apart;
      let flat_: vec2f = s.xy / sqrt(max(1e-4, 1.0 - dot(s.xy, s.xy)));
      s = vec4f(normalize(vec3f(flat_ + bared * falls, 1.0)).xy, normalize(vec3f(flat_ + max(bared, edge_) * falls, 1.0)).xy);
    }
    s = vec4f(iceFaced_(s.xy, ab_, high_, world_.spacing_ / exp2(v_depth)), s.zw);
    let back_: mat3x3f = transpose(fr.u_origin);
    flow_ = (back_ * carried(flowOn_.x * e1 + flowOn_.y * e2, d, fr.u_origin[1])).xz;
    n = normalize(back_ * carried(s.x * e1 + s.y * e2 + sqrt(max(0.0, 1.0 - dot(s.xy, s.xy))) * d, d, fr.u_origin[1]));
    mesh = normalize(back_ * carried(s.z * e1 + s.w * e2 + sqrt(max(0.0, 1.0 - dot(s.zw, s.zw))) * d, d, fr.u_origin[1]));
  }
  // (Broken ice: followed on by the pixel's own way, iceWalls.wgsl. Its way changes from a pixel to the next, taken before any branch.)
  var wide_: f32 = length(fwidth(v_at.xz));
  let rel_: vec3f = relHere_();
  let step_: f32 = length(fwidth(normalize(rel_)));
  cutKept_ = 0u;
  if (waterKept() && pieceWater_.x < -60.02 && !drowned() && (cutNear_ || n.y < 0.62)) {
    iceMet_(&n, mesh, rel_, step_, &wide_);
  } else if ((n.y < 0.62 || pieceForm_.x - pieceForm_.y > 0.12) && !drowned()) {
    rockMet_(&n, rel_, step_, &wide_);
  }
  if (pieceSlab_ > 0.0 && !drowned()) {
    pieceBroken_ = slabSteep_(n.y);
    n = slabFaces_(n, v_q, normalize(v_way), fr.u_eyeFrame, wide_);
  }
  g0 = vec4u(bitcast<vec3u>(v_q), bitcast<u32>(max(wide_, 1e-30)));
  var t1_: u32;
  if (waterKept()) {
    // (How far across an ice is, to one step or the next by the pixel, as near as it is to each: all to the nearest, clear ice's edge was some eight thin lines beside each other,
    // a centimetre or two apart: ticket 280.)
    let parts_: f32 = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715)))) - 0.5;
    t1_ = waterPacked(pieceWater_.x, pieceWater_.y, pieceWater_.z + select(0.0, parts_ / 8191.5, pieceWater_.x < -60.02), pieceWater_.w) | cutKept_;
  } else {
    t1_ = 0u;
  }
  var climate_: vec2u = formedClimate_(v_climate);
  if (flows_(t1_)) {
    let told_: vec3u = flowInto_(g0.w, climate_);
    g0.w = told_.x;
    climate_ = told_.yz;
  } else if (waterKept()) {
    g0.w = sunkKept_(g0.w);
  }
  g1 = vec4u(bitcast<u32>(v_at.y), t1_, climate_);
  g2 = vec4u(pack2x16float(v_k.xy), pack2x16float(vec2f(v_k.z, v_lie.z)), pack2x16float(v_lie.xy), octOf(mesh));
  g3 = vec4u(ledgeIn_(octOf(n), ledge_), pack2x16float(v_north.xy), pack2x16float(vec2f(v_north.z, v_shape.z)), pack2x16float(vec2f(v_shape.x - v_shape.y, v_depth)));
}

// How a pixel of broken ice is kept: 1 more than how much of the sun comes to it, of fourteen (none: 0), where its ice keeps no gravel; and how deep it is, m, in its finer rise's place.
var<private> cutKept_: u32 = 0u;
// Whether a pixel is a ledge of a wall of rock: kept as the last bit of its way out's (`ledgeIn_`).
var<private> ledge_: bool = false;
var<private> cutDown_: f32 = 0.0;

// From the eye to it, m, in the eye's axes (as `fromG` has it).
fn relHere_() -> vec3f {
  let bent: f32 = (2.0 * dot(fr.u_up, v_q) + dot(v_q, v_q) / world_.R_) / world_.R_;
  let long_: f32 = sqrt(1.0 + bent);
  return (v_q - fr.u_lift + (v_at.y - world_.R_ * bent / (long_ * (1.0 + long_))) * v_way) * fr.u_eyeFrame;
}
// A pixel of a wall of rock: the same by its beds and its joints (rockWalls.wgsl).
fn rockMet_(n: ptr<function, vec3f>, rel: vec3f, step_: f32, wide: ptr<function, f32>) {
  let far: f32 = length(rel);
  let way: vec3f = rel / far;
  // (Which of the two it is as the land's points tell it: by how steep each triangle is alone, a heap's top was a row of spikes.)
  let told: vec2f = rockForm_(v_at.xz, 0.7 * far * step_);
  let fell: f32 = select(0.0, told.y, told.y > told.x);
  // (None by its steepness alone where the ground is told a badland's clay or a bog's peat, forms.wgsl `sidesTold_`: no rock shows through either, and a snowy ravine's sides were cut into
  // blocks all the same, as pale flat panels of the snow, the owner, 2026-12-29.)
  let soft: f32 = smoothstep(0.0, 0.08, pieceForm_.x + pieceForm_.y - 1.0) * (1.0 - smoothstep(0.05, 0.12, abs(pieceForm_.x - pieceForm_.y)));
  let steep: f32 = max(max(fell, 0.7 * told.x), (1.0 - soft) * steepShown_(0.7 * far * step_) * smoothstep(1.9, 2.5, length((*n).xz) / max((*n).y, 0.05)));
  let seen: f32 = 0.7 * far * step_ / max(-dot(*n, way), 0.3);
  // (Seen from straight above, for the ground's kept paint, none: iceMet_.)
  if (steep <= 0.0 || seen > 9.0 || (dr.u_see[0].w == 0.0 && dr.u_see[1].w == 0.0 && dr.u_see[2].w == 0.0)) {
    return;
  }
  var met: Broke_;
  if (fell > 0.02) {
    met = rubbleMet_(v_at, way, *n, smoothstep(0.0, 0.3, fell), seen);
  } else {
    met = rockWallMet_(v_at, way, *n, steep, seen);
    // (A ledge of a wall is rock: grass ran along it in threads.)
    // (Its paint is laid as seen from above all the same: laid as on the wall's own plane it was pulled long across it.)
    ledge_ = onLedge_;
    met.n = normalize(mix(met.n, *n, steep * smoothstep(0.36, 0.52, met.n.y)));
  }
  *n = met.n;
  v_at += met.by;
  v_q += fr.u_eyeFrame * vec3f(met.by.x, 0.0, met.by.z);
  *wide = far * step_ / max(-dot(met.n, way), 0.3);
}
// A pixel of the ice's wall, or of a crack in it: where its own way goes on to, what it meets there (`n`: its way out, bent so; `big`: its ground's, its big forms').
fn iceMet_(n: ptr<function, vec3f>, big: vec3f, rel: vec3f, step_: f32, wide: ptr<function, f32>) {
  let far: f32 = length(rel);
  let way: vec3f = rel / far;
  // (Seen from straight above, for the ground's kept paint: no way of the eye's there, all of it the level ground it is seen beside.)
  let above: bool = dr.u_see[0].w == 0.0 && dr.u_see[1].w == 0.0 && dr.u_see[2].w == 0.0;
  var met: Broke_;
  // (A crack's: but not a triangle none of whose corners it cuts, steep as it is, a glacier's wall with a crack near: it was taken for the level snow round that crack, in white
  // panels.)
  var cut: vec3f = vec3f(0.0);
  if (cutNear_) {
    cut = cutUnder_(v_slots, v_abk);
  }
  let rift: bool = cutNear_ && (cut.z > 0.02 || faceUp_ >= 0.62);
  if (rift) {
    if (above) {
      v_at.y += cut.x;
      *n = big;
      return;
    }
    let steep: f32 = dot(big.xz, big.xz) / max(big.y * big.y, 0.01);
    met = riftMet_(v_q, normalize(v_way), steep, vec3f(v_at.x, v_at.y, v_at.z), way, far, big, cut.x, cut.y, *n, fr.u_sunTo, step_);
  } else {
    // (Till its blocks are lost to a pixel, never at so many metres: they ended along a ring.)
    let seen: f32 = 0.7 * far * step_ / max(-dot(*n, way), 0.3);
    if (above || seen > 14.0) {
      return;
    }
    let steep: f32 = smoothstep(1.2, 2.2, length((*n).xz) / max((*n).y, 0.05));
    met = iceWallMet_(v_at, way, *n, 2.1 * steep, fr.u_sunTo, seen);
    met.n = normalize(mix(*n, met.n, smoothstep(0.0, 0.3, steep)));
  }
  *n = met.n;
  v_at += met.by;
  v_q += fr.u_eyeFrame * vec3f(met.by.x, 0.0, met.by.z);
  *wide = far * step_ / max(-dot(met.n, way), 0.3);
  if (met.ice) {
    cutKept_ = 1u + u32(clamp(met.sun, 0.0, 1.0) * 14.0 + 0.5);
    // (A wall's, how far its block stands back: under 0.)
    cutDown_ = select(-met.down - 0.01, max(met.down, 0.01), rift);
  }
}

var<private> g0: vec4u;

var<private> g1: vec4u;

var<private> g2: vec4u;

var<private> g3: vec4u;
