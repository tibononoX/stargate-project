//! uses: apart, beds, bound, falls, falls/shade, fromHigh, made/air, made/airNear, made/blocks, made/cover, made/globe, made/inputs, made/pieces, made/sky, piece, ranAt, sea, seaDepth, seaWaves, shallows, topped, world

// The water's own top, near the eye (docs/rust-plan/28-water, WA3), moved by its waves (WA6, pass/water_corners.wgsl), over all that stands or lies under it. What is behind it is read off the picture as it is so far, where the way there meets it, bent as it goes in; it loses its colours by how deep it lies, and the
// water's own light comes to it, by the very laws the sheet farther off is painted by (seaDepth.wgsl, nearWaterPaint.wgsl); then what the top gives back, `seaWaved`'s.
@group(3) @binding(30) var marks: texture_2d<u32>;
// The picture as it was before this pass.
@group(3) @binding(167) var u_behind: texture_2d<f32>;

var<private> gl_FragCoord: vec4f;
var<private> v_at: vec3f;

// Water thinner than this gives back less and less, m: no hard line where it ends.
const THIN_: f32 = 0.03;

// How far ahead what is drawn at a point of the window is, m; 0 where nothing is.
fn aheadAt_(p: vec2i) -> f32 {
  let near: f32 = textureLoad(u_onceDepth, p, 0);
  return select(0.0, NEAREST_ / near, near > 0.0);
}
// Whether the land is drawn at a point of the window; and how deep it says it lies there, m.
fn land_(p: vec2i) -> bool { return (textureLoad(marks, p, 0).x & 3u) == 1u; }
fn landDeep_(p: vec2i) -> f32 { return waterFrom(textureLoad(u_g, p, 1, 0).y).x; }
// How much of its water, m, is painted there already.
fn painted_(p: vec2i) -> f32 {
  if (!land_(p)) { return 0.0; }
  sunkRead_(textureLoad(u_g, p, 0, 0).w);
  return (1.0 - sunk_) * max(landDeep_(p), 0.0);
}
// What is under the top at a point of the window: whether it is; how deep it is drawn, m; and how deep it lies. past: how far under the top it is, by where it is drawn.
struct Under_ { is_: bool, deep: f32, whole: f32 }
fn under_(p: vec2i, past: f32) -> Under_ {
  if (land_(p)) {
    // (The land knows how deep it lies, and how much of its water is painted on it already. Where it stands out of the top by what its mesh is coarser than its shore, it is under
    // it all the same, by its own depth: so the water's edge is where that is nought, and stays there as one goes round it.)
    let told: u32 = textureLoad(u_g, p, 1, 0).y;
    let deep: f32 = waterFrom(told).x;
    sunkRead_(textureLoad(u_g, p, 0, 0).w);
    return Under_(!flows_(told) && deep > 0.0 && past > -0.6, sunk_ * min(deep, LOST_IN_), deep);
  }
  return Under_(past > 0.0, past, past);
}

// Where on the window the way into it meets what is drawn (its bed, a leg, a stone), looked for from how deep its bed is there (bed, m); seen: what is straight behind it, and then
// what is met. from_: its own place on the window; into: the way it goes on under the top, at v_rel.
// The bed is as deep as it is right under the top, whatever is met of it: as deep as it was found, the way went to and fro between a reef's edge and the deep behind it, and a strip of
// pale sand lay over 15 m of water. Where it meets a bed far deeper than its own, it went by over the reef's edge, and is looked for nearer.
fn bentTo_(from_: vec2f, into: vec3f, bed: f32, seen: ptr<function, Under_>) -> vec2f {
  let size: vec2f = vec2f(textureDimensions(u_behind));
  var at: vec2f = from_;
  var deep: f32 = clamp((*seen).deep, 0.0, LOST_IN_);
  var past: f32 = -1.0;
  for (var i: i32 = 0; i < 4; i++) {
    let to: vec3f = v_rel + into * (deep / -into.y);
    let on: vec4f = dr.u_see * vec4f(to, 1.0);
    let by: vec2f = (0.5 + 0.5 * on.xy / on.w) * size - from_;
    // (Less aside the nearer the window's edge, past which nothing is drawn.)
    let room: vec2f = select(from_, size - from_, by > vec2f(0.0));
    at = from_ + by * room / (room + abs(by) + 1e-3);
    let there: f32 = aheadAt_(vec2i(at));
    past = select(-1.0, v_rel.y - to.y * there / on.w, there > 0.0);
    if (past <= 0.0) { break; }
    if (!land_(vec2i(at))) {
      deep = min(past, LOST_IN_);
    } else if (landDeep_(vec2i(at)) > 2.0 * bed + 1.0) {
      deep = min(2.0 * deep + 0.5, LOST_IN_);
    } else {
      break;
    }
  }
  // (Not where that falls on what stands before it, or on the land beside it: straight through, there.)
  let found: Under_ = under_(vec2i(at), past);
  if (past <= 0.0 || !found.is_) { return from_; }
  if (!land_(vec2i(at))) { *seen = found; }
  return at;
}

@fragment
fn pixels(in: Topped) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  grainAt_ = in.at.xy;
  v_rel = in.rel;
  seaShift_ = v_rel.xz - in.laid.xy;
  let off: f32 = length(v_rel);
  let way: vec3f = v_rel / off;
  // (How much of the view a pixel is, over the level water under it: by its own slopes it changed from one of its triangles to the next.)
  let steep: f32 = max(-(v_rel.y - in.laid.z) / off, 0.002);
  let turns_: f32 = length(fwidth(way));
  let px: f32 = max(0.7 * off * turns_ * sqrt(1.0 + 1.0 / (steep * steep)), 0.0005);
  let bed_: Bed_ = bedAt_(v_rel.xz);
  let ran: Ran_ = ranAt_(in.laid.xy);
  if (!bed_.is_ || bed_.sunk * 255.0 < 0.5 || (bed_.here < -1.0 && ran.keep >= 1.0)) { discard; }
  // (Under a crest it is as much deeper. Where it is simulated, as deep as that says, on ground that is dry at rest too: its edge runs up the sand and back.)
  let lift: f32 = in.laid.z;
  let here: f32 = mix(ran.deep, bed_.here + lift, ran.keep);
  if (ran.keep < 1.0 && here < 0.004) { discard; }
  seaKeeps_ = ran.keep;
  seaBroken_ = ran.white;
  sunk_ = bed_.sunk;
  // Where that is on the planet and on its chart.
  let dips_: f32 = 0.5 * dot(v_rel.xz, v_rel.xz) / world_.R_;
  v_q = fr.u_eyeFrame * vec3f(v_rel.x, -dips_, v_rel.z);
  v_way = fr.u_up + v_q / world_.R_;
  v_at = vec3f(fr.u_eyeAt.x + v_rel.x, fr.u_eyeAt.y + v_rel.y + dips_, fr.u_eyeAt.z + v_rel.z);
  let top: f32 = 1.0 / in.at.w;
  let falls: f32 = -v_rel.y / top;
  let p: vec2i = vec2i(in.at.xy);
  let ahead: f32 = aheadAt_(p);
  let own_: f32 = sunk_;
  // (Nothing drawn behind it: as deep as its own bed there.)
  var seen: Under_ = Under_(true, sunk_ * min(here, LOST_IN_), here);
  if (ahead > 0.0) { seen = under_(p, (ahead - top) * falls); }
  // (As deep as its bed is where one sees it, and by what stands over its still level there. In the last metre where it is simulated, by that alone: its edge is that's. From one to the
  // other little by little, or a line stood where the simulated water ends.)
  if (land_(p) && seen.is_) {
    let more: f32 = here - bed_.here;
    let by: f32 = max(ran.keep, smoothstep(0.3, 1.0, min(here, bed_.here)));
    seen = Under_(true, mix(sunk_ * min(here, LOST_IN_), max(seen.deep + more, 0.0), by), mix(here, max(seen.whole + more, 0.0), by));
  } else if (land_(p) && ran.keep < 1.0) { seen = Under_((ahead - top) * falls > -0.6, sunk_ * min(here, LOST_IN_), here); }
  if (!seen.is_) { discard; }
  // (No deeper than its own bed right under it: past the edge of a reef the way there runs on over the drop to a bed far off, and the slope between showed as deep sea.
  // Within 0.3 m what is seen there says it alone, or the water's edge moved with how fine its mesh is.)
  let bed: f32 = max(here, 0.0) + 0.3;
  if (seen.whole > bed) { seen = Under_(true, own_ * bed, bed); }

  // Which water it is: the sea's, or one inland; how it lies to the eye and to its light.
  let d: vec3f = normalize(v_way);
  let look: vec3f = carried(fr.u_eyeTurn * -way, d, fr.u_chart[1]) * fr.u_chart;
  let ofSea: bool = v_at.y - lift < fr.u_land.x + 0.5;
  let lake: f32 = select(1.0, 0.0, ofSea);
  var met: SeaMet_ = seaMet_(d, look, px, lake);
  if (ran.is_) { met.waves += vec3f(ranLeans_(in.laid.xy, max(2.0 * RAN_APART_, px)), 0.0); }

  // What is under it, seen as the way there is bent as it goes in by how the top leans.
  let into: vec3f = refract(way, normalize(vec3f(-met.waves.x, 1.0, -met.waves.y)), 1.0 / BENDS_);
  let at: vec2f = bentTo_(in.at.xy, into, bed, &seen);
  let behind: vec3f = textureSampleLevel(u_behind, held, at / vec2f(textureDimensions(u_behind)), 0.0).xyz;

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
  let takes: vec3f = select(INLAND_TAKES_, seaTakes_(shallowsWarm(bed_.cold)), ofSea);
  // (Inland as it is painted farther off, green by what lives in it, where no floor shows through any more.)
  var own: vec3f = seaOwn_(seen.whole);
  if (!ofSea) { own = reflects(seaAt(-max(seen.whole, 4.0))); }
  if (salt > 0.0) {
    own = reflects(mix(seaShown(own), vec3f(0.2, 0.46, 0.48), 0.7 * salt));
  }
  own *= falls_.ambient + falls_.direct * lit * open_;
  // (All of its water, but what is painted already on what is seen: that lies farther off, or nearer, and has more or less of it.)
  let through: vec3f = exp(-takes * max(seen.whole - painted_(vec2i(at)), 0.0));

  // The air before it (made/pass_colour.wgsl): off what is behind, and over all of it again.
  let middle_: vec3f = fr.u_origin[1];
  let home: f32 = 1.0 - smoothstep(210000.0, 400000.0, world_.R_ * angleOf(length(cross(d, middle_)), dot(d, middle_)));
  var clear: vec3f;
  let air: vec4f = airAt(v_at, way, off, home, &clear);
  var c: vec3f = mix(own, max(behind - air.xyz, vec3f(0.0)) / max(clear, vec3f(1e-4)), through);
  c = seaBack_(c, smoothstep(0.0, THIN_, seen.whole), met, look, from_, px, falls_.ambient, falls_.direct * open_);
  return vec4f(dithered(asSeen(c * clear + air.xyz)), 1.0);
}
