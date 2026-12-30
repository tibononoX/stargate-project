//! uses: apart, bound, falls, falls/shade, fromHigh, made/air, made/airNear, made/blocks, made/cover, made/globe, made/inputs, made/pieces, made/sky, packed, piece, sea, seaDepth, seaWaves, shallows, world

// The water's own top, near the eye (docs/rust-plan/28-water, WA3): the land's pieces once more at their water's height (`apart_top` in the place of `apart_bed`), over all that
// stands or lies under it. What is behind it is read off the picture as it is so far, where the way there meets it, bent as it goes in; it loses its colours by how deep it lies, and the
// water's own light comes to it, by the very laws the sheet farther off is painted by (seaDepth.wgsl, nearWaterPaint.wgsl); then what the top gives back, `seaWaved`'s.
@group(3) @binding(30) var marks: texture_2d<u32>;
// The picture as it was before this pass.
@group(3) @binding(167) var u_behind: texture_2d<f32>;

var<private> gl_FragCoord: vec4f;
var<private> v_at: vec3f;

// Water thinner than this gives back less and less, m: no hard line where it ends.
const THIN_: f32 = 0.03;
// Deeper than this nothing of its bed is looked for, m.
const LOST_IN_: f32 = 40.0;

// How far ahead what is drawn at a point of the window is, m; 0 where nothing is.
fn aheadAt_(p: vec2i) -> f32 {
  let near: f32 = textureLoad(u_onceDepth, p, 0);
  return select(0.0, NEAREST_ / near, near > 0.0);
}
// What is under the top at a point of the window: whether it is; how deep it lies, m, of what is not painted on it; and in all. past: how far under the top it is, by where it is drawn.
struct Under_ { is_: bool, deep: f32, whole: f32 }
fn under_(p: vec2i, past: f32) -> Under_ {
  if ((textureLoad(marks, p, 0).x & 3u) == 1u) {
    // (The land knows how deep it lies, and how much of its water is painted on it already. Where it stands out of the top by what its mesh is coarser than its shore, it is under
    // it all the same, by its own depth: so the water's edge is where that is nought, and stays there as one goes round it.)
    let told: u32 = textureLoad(u_g, p, 1, 0).y;
    let deep: f32 = waterFrom(told).x;
    sunkRead_(textureLoad(u_g, p, 0, 0).w);
    return Under_(!flows_(told) && sunk_ > 0.0 && deep > 0.0 && past > -0.6, sunk_ * deep, deep);
  }
  return Under_(past > 0.0, past, past);
}

@fragment
fn pixels(in: Packed) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  grainAt_ = in.at.xy;
  taken_(in);
  v_at = in.at_k.xyz;
  let px: f32 = max(0.7 * length(fwidth(v_at.xz)), 0.0005);
  let slots: vec4i = slotsOf_(in);
  let here: f32 = waterUnder_(slots.x, slots, v_abk);
  if (sunk_ * 255.0 < 0.5 || here < -1.0) { discard; }
  // From the eye to it (as `fromG` has it, its top under the land beside it).
  let bent: f32 = (2.0 * dot(fr.u_up, v_q) + dot(v_q, v_q) / world_.R_) / world_.R_;
  let long_: f32 = sqrt(1.0 + bent);
  let dips_: f32 = 0.01 * max(0.0, 2.0 * world_.spacing_ / exp2(v_depth) - 20.0);
  let high: f32 = select(max(v_at.y, fr.u_land.x), v_at.y, v_at.y < fr.u_land.x - dips_ - 0.01) + min(here, 0.0);
  v_rel = (v_q - fr.u_lift + (high - world_.R_ * bent / (long_ * (1.0 + long_))) * v_way) * fr.u_eyeFrame;
  let top: f32 = 1.0 / in.at.w;
  let falls: f32 = -v_rel.y / top;
  let p: vec2i = vec2i(in.at.xy);
  let ahead: f32 = aheadAt_(p);
  // (Nothing drawn behind it: as deep as its own bed there.)
  var seen: Under_ = Under_(true, sunk_ * here, here);
  if (ahead > 0.0) { seen = under_(p, (ahead - top) * falls); }
  if (!seen.is_) { discard; }

  // Which water it is: the sea's, or one inland; how it lies to the eye and to its light.
  let d: vec3f = normalize(v_way);
  let off: f32 = length(v_rel);
  let way: vec3f = v_rel / off;
  let look: vec3f = carried(fr.u_eyeTurn * -way, d, fr.u_chart[1]) * fr.u_chart;
  let ofSea: bool = v_at.y < fr.u_land.x + 0.5;
  let lake: f32 = select(1.0, 0.0, ofSea);
  let met: SeaMet_ = seaMet_(d, look, px, lake);

  // What is under it: where the way there, bent as it goes in by how the top leans, meets what is drawn (its bed, a leg, a stone), looked for from how deep its bed is there.
  let size: vec2f = vec2f(textureDimensions(u_behind));
  var at: vec2f = in.at.xy;
  let into: vec3f = refract(way, normalize(vec3f(-met.waves.x, 1.0, -met.waves.y)), 1.0 / BENDS_);
  var deep: f32 = clamp(sunk_ * here, 0.0, LOST_IN_);
  var past: f32 = -1.0;
  for (var i: i32 = 0; i < 3; i++) {
    let to: vec3f = v_rel + into * (deep / -into.y);
    let on: vec4f = dr.u_see * vec4f(to, 1.0);
    let by: vec2f = (0.5 + 0.5 * on.xy / on.w) * size - in.at.xy;
    // (Less aside the nearer the window's edge, past which nothing is drawn.)
    let room: vec2f = select(in.at.xy, size - in.at.xy, by > vec2f(0.0));
    at = in.at.xy + by * room / (room + abs(by) + 1e-3);
    let there: f32 = aheadAt_(vec2i(at));
    past = select(-1.0, v_rel.y - to.y * there / on.w, there > 0.0);
    if (past <= 0.0) { break; }
    deep = min(past, LOST_IN_);
  }
  // (Not where that falls on what stands before it, or on the land beside it: straight through, there.)
  let found: Under_ = under_(vec2i(at), past);
  if (past > 0.0 && found.is_) {
    seen = found;
  } else {
    at = in.at.xy;
  }
  let behind: vec3f = textureSampleLevel(u_behind, held, at / size, 0.0).xyz;

  // Its light: as the level sheet's (`litBy`).
  let falls_: Falls_ = fallsAt_(d, v_at.y);
  let from_: vec3f = falls_.to;
  let near_: f32 = 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off);
  var open_: f32 = 1.0;
  if (near_ > 0.0) {
    open_ = mix(1.0, openAt(v_at, vec3f(0.0, 1.0, 0.0)), near_);
  }
  if (ofSea) {
    open_ *= seaOpen(v_rel, normalize(d * fr.u_eyeFrame));
  } else {
    open_ *= landOpen(v_rel, vec3f(0.0, 1.0, 0.0));
  }
  let lit: f32 = 0.75 * max(0.0, 0.5 * smoothstep(-0.1, 0.9, from_.y) + 0.3 * smoothstep(-0.05, 0.05, from_.y - 0.18) + 0.3 * smoothstep(-0.05, 0.05, from_.y - 0.5));

  // What each colour loses on its way through it, and the water's own.
  let salt: f32 = clamp(waterFrom(textureLoad(u_g, p, 1, 0).y).z, 0.0, 1.0);
  let takes: vec3f = select(INLAND_TAKES_, seaTakes_(shallowsWarm(v_climate.x - v_k.x)), ofSea);
  // (Inland as it is painted farther off, green by what lives in it, where no floor shows through any more.)
  var own: vec3f = seaOwn_(seen.whole);
  if (!ofSea) { own = reflects(seaAt(-max(seen.whole, 4.0))); }
  if (salt > 0.0) {
    own = reflects(mix(seaShown(own), vec3f(0.2, 0.46, 0.48), 0.7 * salt));
  }
  own *= falls_.ambient + falls_.direct * lit * open_;
  let through: vec3f = exp(-takes * max(seen.deep, 0.0));

  // The air before it (made/pass_colour.wgsl): off what is behind, and over all of it again.
  let middle_: vec3f = fr.u_origin[1];
  let home: f32 = 1.0 - smoothstep(210000.0, 400000.0, world_.R_ * angleOf(length(cross(d, middle_)), dot(d, middle_)));
  var clear: vec3f;
  let air: vec4f = airAt(v_at, way, off, home, &clear);
  var c: vec3f = mix(own, max(behind - air.xyz, vec3f(0.0)) / max(clear, vec3f(1e-4)), through);
  c = seaBack_(c, smoothstep(0.0, THIN_, seen.whole), met, look, from_, px, falls_.ambient, falls_.direct * open_);
  return vec4f(dithered(asSeen(c * clear + air.xyz)), 1.0);
}
