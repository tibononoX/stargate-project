//! uses: made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/groundPaint, made/inputs, made/light, made/strewn, relief, stones/dressed, stones/faced, stones/kinds, stones/paint, stones/seated

// A world's own stone lit, a pixel: as today's rocks are (made/pass_things), in the trees' light as their wood; painted by its kind, in its rock's pictures
// (stones/dressed), or without them where it has none yet (stones/paint); then its polish and its sheen, where its star shines off it.
var<private> v_at: vec3f;
var<private> v_itsSide: f32;

fn main_() {
  if (!shownBy(v_shown)) {
    discard;
  }
  let kind: i32 = i32(v_thin_things + 0.5);
  var n: vec3f = normalize(v_out);
  let spotPx_: f32 = length(fwidth(v_spot)) * 0.7;
  let cut_: f32 = rockCut(v_rocky.x, v_spot);
  let left_: f32 = v_rocky.y;
  var bent_: vec3f = n * v_to;
  let on_: On_ = On_(v_spot, dpdx(v_spot), dpdy(v_spot), vec3f(v_rocky.x, dpdx(v_rocky.x), dpdy(v_rocky.x)), vec2f(dpdx(v_rocky.z), dpdy(v_rocky.z)), stoneSide_(v_itsSide));
  let wears_: i32 = faceOf_(kind, v_grows.w);
  var c: vec3f;
  if (wears_ < 0) {
    c = stonePaint_(kind, v_spot, &bent_, v_rocky.x, v_color, v_moss.xyz, v_grows.xy, v_rocky.z, left_, v_grows.w, spotPx_, n.y, dot(n, fr.u_shady), v_spot.y / v_moss.w, cut_);
  } else {
    c = stoneDressed_(kind, wears_, on_, &bent_, v_color, v_grows.xy, v_rocky.z, left_, v_grows.w, spotPx_, n.y, dot(n, fr.u_shady), v_spot.y / v_moss.w);
  }
  n = normalize(v_to * bent_);
  let ragged_: f32 = 0.5 * (rockRelief(v_spot, 6.0).x - 0.5);
  // (Seated in its ground, stones/seated: its dust on what faces up and just over the bank at its foot, darker there, shut in.)
  let out_: vec3f = normalize(v_out);
  let loose_: vec2f = LOOSE_[clamp(i32(v_ground.w + 0.5), 0, 10)];
  let bank_: vec2f = banked_(v_at, out_, v_over.x, v_over.y, loose_.x, spotPx_);
  let dust_: f32 = loose_.y * (0.34 * smoothstep(0.25, 0.95, n.y + ragged_) + 0.4 * bank_.y * bank_.y);
  c = mix(c, v_ground.xyz, dust_) * (1.0 - 0.42 * bank_.y);
  // (The season's snow on it, as on the ground round it.)
  let snowed_: f32 = v_snow * smoothstep(0.2, 0.65, n.y + ragged_);
  c = mix(c, fr.u_snow, snowed_);
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let facing: f32 = dot(n, fr.u_sunTo);
  let open_: f32 = openAt(v_at, n) * v_shine_things.w;
  // (The bank itself: its ground, a little darker for being shut in, its grain finer than its ripples.)
  let sand_: vec3f = v_ground.xyz * (1.0 + 0.16 * (rockRelief(v_at, 9.0).x - 0.5)) * 0.82;
  let own_: vec3f = mix(c, sand_, bank_.x);
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  c = litBy_things(reflects(c), facing, n.y, 0.0, left_, max(dot(way, fr.u_sunTo), 0.0), open_);
  let how_: vec4f = stoneTold_(kind, 4);
  if (how_.z + how_.w > 0.01) {
    let back_: f32 = max(0.0, dot(reflect(way, normalize(mix(normalize(v_out), n, 0.5))), fr.u_sunTo));
    let shine_: f32 = 0.05 * how_.z * smoothstep(0.55, 1.0, back_) + 0.09 * how_.w * smoothstep(0.9, 0.985, back_);
    c += fr.u_direct * open_ * shine_ * smoothstep(0.0, 0.1, facing) * (1.0 - snowed_);
  }
  if (bank_.x > 0.0) {
    c = mix(c, bankLit_(sand_, bankWay_(out_, v_to[1], v_over.x, v_over.y), open_), bank_.x);
  }
  c += reflects(min(own_, vec3f(1.0))) * lampsOn_1_things(v_at - fr.u_eyeAt, n, 0.0, gateLight_1(v_at, v_blue, v_orange));
  c = asSeen(c * v_shine_things.xyz + v_air_things.xyz);
  o = vec4f(dithered(c), 1.0);
}

var<private> o: vec4f;

var<private> mapped_: f32 = 0.0;
