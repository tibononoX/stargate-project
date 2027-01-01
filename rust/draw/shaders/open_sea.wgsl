//! uses: apart, bound, falls/shade, farPages, fromHigh, made/air, made/airFar, made/airNear, made/blocks, made/globe, made/inputs, made/pieces, made/sky, openSea, world

// In the place of the land's colour, where a tile holds nothing but open sea (pass/sort.wgsl): the sea's own rules (`openSea`), lit as the planet's ground is
// (`litBy`), through the same air as the land's (made/pass_colour.wgsl's end, as it is there). Before, each of its pixels worked out all of its near land, then
// all of the planet's, and the sea was laid over both: 24 ms a frame over open sea, 2560 by 1440, for twice a view of hills (the speed pass, 2026-12-23).
// Or nothing but what the pages baked for afar hold whole: from orbit their pixels worked out the same near land, all of it hidden under them.
var<private> v_at: vec3f;

var<private> o: vec4f;


// What stands in the way of the light: near, the sun's maps; the land's own shadow.
fn openTo_(h: f32, n: vec3f, d: vec3f, off: f32) -> f32 {
  let near_: f32 = 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off);
  var open_: f32 = 1.0;
  if (near_ > 0.0) {
    open_ = mix(1.0, openAt(v_at, n), near_);
  }
  // (Its land, which the pages hold, by its own slopes: held to level ground, a steep wall turned from a low sun lay in its own shade, in stripes, ticket 299.)
  if (waterKept() && h < fr.u_land.x + 0.5) {
    open_ *= seaOpen(v_rel, normalize(d * fr.u_eyeFrame));
  } else {
    open_ *= landFaced_(v_rel, n, d);
  }
  return open_;
}

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  let p: vec2i = vec2i(gl_FragCoord.xy);
  let a: vec4u = fetch_u_g(vec3i(p, 0), 0);
  let h: f32 = bitcast<f32>(fetch_u_g(vec3i(p, 1), 0).x);
  let last: vec4u = fetch_u_g(vec3i(p, 3), 0);
  let once: u32 = fetch_u_onceN(p, 0).x;
  v_q = bitcast<vec3f>(a.xyz);
  let px: f32 = max(bitcast<f32>(a.w) * 0.7, 0.0005);
  sunkRead_(a.w);
  let n: vec3f = octTo(select(last.x, once, once != 0u));
  v_way = fr.u_up + v_q / world_.R_;
  let d: vec3f = normalize(v_way);
  // (Where it is and how the eye sees it: `fromG`, for a place whose surface is the sea's.)
  let o_: vec3f = transpose(fr.u_origin) * v_way;
  let r_: f32 = length(o_.xz);
  let chart_: vec2f = select(o_.xz / max(r_, 1e-9) * angleOf(r_, o_.y) * world_.R_, vec2f(0.0), r_ < 1e-9);
  let p_: vec2f = mix(fr.u_eyeAt.xz + (v_q * fr.u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  v_at = vec3f(p_.x, h, p_.y);
  let bent: f32 = (2.0 * dot(fr.u_up, v_q) + dot(v_q, v_q) / world_.R_) / world_.R_;
  let long_: f32 = sqrt(1.0 + bent);
  let apart_: f32 = world_.spacing_ / exp2(unpack2x16float(last.w).y);
  let dips_: f32 = 0.01 * max(0.0, 2.0 * apart_ - 20.0);
  v_rel = (v_q - fr.u_lift + (select(max(h, fr.u_land.x), h, h < fr.u_land.x - dips_ - 0.01) - world_.R_ * bent / (long_ * (1.0 + long_))) * v_way) * fr.u_eyeFrame;
  let off: f32 = length(v_rel);
  let way: vec3f = normalize(v_rel);
  let open_: f32 = openTo_(h, n, d, off);
  mapWide_ = px;
  gullyUp_ = d;
  var w: vec4f;
  let m: vec4f = mapAt(d, &w);
  let look: vec3f = carried(fr.u_eyeTurn * -way, d, fr.u_chart[1]) * fr.u_chart;
  // (What the pages baked for afar hold of it, `farGround`'s own way: all of it from far enough, and then no sea either is worked out here.)
  var page: Page_;
  let k: f32 = bakedGround(d, &page);
  if (k > 0.0) { page_ = page; }
  let held: bool = k >= 0.9 || (k > 0.0 && h >= fr.u_land.x + 0.5);
  // (Its floor's relief, its dearest number, only where it is not told without: a held pixel's, water surely under the sea's level, is of no use to its light.)
  var first: Sea_;
  if (!held || page_.lies.w > 0.0) {
    first = seaFirst(d, v_q, px, n.y, m, w);
  }
  let under: bool = page_.lies.w > 0.0 && max(20.0, first.stands.y) < -m.x && fr.u_mist.x + fr.u_mist.z <= 0.0;
  var floor_: f32 = fr.u_land.x;
  if (!select(first.told, under, held)) {
    let deep_: f32 = waterFrom(fetch_u_g(vec3i(p, 1), 0).y).x;
    if (!floorWhole_(h, deep_, off)) {
      floor_ = craterFloor_(reliefAt(v_q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px) + overAt(d, v_at.xz, m, px), h, deep_, apart_, m);
    }
    floor_ = floorHere_(floor_, h, deep_, off);
  }
  var g: vec4f;
  var high: f32 = fr.u_land.x;
  crownUp_ = clamp(look.y, 0.0, 1.0);
  if (held) {
    pageShare_ = 1.0;
    high = floor_;
    g = vec4f(unreflected(page_.lies.xyz + page_.stands.xyz), page_.lies.w);
  } else {
    pageShare_ = k;
    g = openSea(first, floor_, d, v_q, px, m, w);
    g.w = mix(g.w, page_.lies.w, k);
  }
  var c: vec3f = litBy(g, d, high, n, px, look, m, open_);
  // The air between: made/pass_colour.wgsl.
  let middle_: vec3f = fr.u_origin[1];
  let home: f32 = 1.0 - smoothstep(210000.0, 400000.0, world_.R_ * angleOf(length(cross(d, middle_)), dot(d, middle_)));
  var through_: vec3f;
  // (The near land's only where any of it is seen: past some height it is the far land's alone.)
  var air: vec4f;
  if (fr.u_globe.x < 1.0) {
    air = airAt(v_at, way, off, home, &through_);
  }
  let lin_: vec3f = c;
  c = asSeen(c * through_ + air.xyz);
  if (fr.u_globe.x > 0.0) {
    var through: vec3f;
    var inAir: vec3f;
    if (fr.u_farAir.w > 0.5) {
      airToSeen(way, off, h, &through, &inAir);
    } else {
      let to: vec3f = fr.u_frame * way;
      let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
      let lean_: f32 = 1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y);
      airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, select(-1.0, 1.0, lean_ >= 0.0) * mix(1.0, 1.7, abs(lean_)), &through, &inAir);
    }
    c = mix(c, asSeen(lin_ * through + fr.u_globe.z * inAir), fr.u_globe.x);
  }
  o = vec4f(dithered(c), 1.0);
}
