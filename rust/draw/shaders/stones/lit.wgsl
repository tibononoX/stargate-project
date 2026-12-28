//! uses: falls, falls/lamps, falls/leaves, falls/shade, falls/suns, foot, made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/groundPaint, made/inputs, made/strewn, relief, stones/dressed, stones/faced, stones/ice, stones/kinds, stones/seated

// A world's own stone lit, a pixel: as today's rocks are (made/pass_things), in the trees' light as their wood; painted by its kind, in its rock's pictures
// (stones/dressed), or plain where they are still to be painted; then its polish and its sheen, where its star shines off it.
var<private> v_at: vec3f;
var<private> v_itsSide: f32;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  if (!shownNow(v_shown)) {
    discard;
  }
  let kind: i32 = i32(v_thin_things + 0.5);
  var n: vec3f = normalize(v_out);
  let spotPx_: f32 = length(fwidth(v_spot)) * 0.7;
  let left_: f32 = v_rocky.y;
  var bent_: vec3f = n * v_to;
  let on_: On_ = On_(v_spot, dpdx(v_spot), dpdy(v_spot), vec3f(v_rocky.x, dpdx(v_rocky.x), dpdy(v_rocky.x)), vec2f(dpdx(v_rocky.z), dpdy(v_rocky.z)), stoneSide_(v_itsSide));
  let wears_: i32 = faceOf_(kind, v_grows.w);
  // (How high it is there, for a stone 1 m across: `v_over.y` its ball's half width, m.)
  let height_: f32 = v_spot.y * stoneTold_(kind, 0).w / v_over.y;
  var c: vec3f = v_color;
  rockPx_ = spotPx_;
  var clear_: f32 = 0.0;
  if (isIced_(kind)) {
    let ice_: vec4f = icedStone_(kind, on_, &bent_, v_ground.xyz, v_over.y, max(v_over.x, 0.0), v_rocky.z, v_grows.w, spotPx_, n.y);
    // (Each its own shade, as near.wgsl gives it.)
    c = ice_.xyz * (0.82 + 0.34 * v_grows.w);
    clear_ = ice_.w;
  } else if (wears_ >= 0) {
    c = stoneDressed_(kind, wears_, on_, &bent_, v_color, v_grows.xy, v_rocky.z, left_, v_grows.w, spotPx_, n.y, dot(n, fr.u_shady), height_);
  }
  n = normalize(v_to * bent_);
  let ragged_: f32 = 0.5 * (rockRelief(v_spot, 6.0).x - 0.5);
  // (Seated in its ground, stones/seated: a line of it here and there at its foot, darker just over that, shut in; over it, in its low places, its soil: foot.)
  let out_: vec3f = normalize(v_out);
  let loose_: vec2f = LOOSE_[clamp(i32(v_ground.w + 0.5), 0, 10)];
  let bank_: vec2f = banked_(v_at, out_, v_over.x, v_over.y, loose_.x, spotPx_);
  let low_: f32 = clamp(0.5 + 2.0 * (0.5 - facedHigh_) + 0.6 * (1.0 - left_) + 0.15 * out_.y, 0.0, 1.0);
  let foot_: vec4f = footed_(c, v_ground.xyz, v_at, v_over.x, low_, n.y + ragged_, stoneFoot_(v_over.y, loose_, spotPx_));
  // (Hardly shut in where its soil lies on it: that is its ground, come up to it.)
  c = foot_.xyz * (1.0 - 0.42 * bank_.y * (1.0 - 0.8 * foot_.w));
  // (What fills its low places has none of them any more.)
  n = normalize(mix(n, out_, 0.6 * foot_.w));
  // (And near its foot it faces as the ground does there, not as the stone turning in under itself: a dark rim round its foot, it stood on the sand as a lens laid
  // on it, 2026-12-26.)
  n = normalize(mix(n, bankWay_(out_, v_to[1], v_over.x, v_over.y), 0.9 * foot_.w * (1.0 - smoothstep(0.0, 0.5, v_over.x / v_over.y))));
  // (The season's snow on it, as on the ground round it.)
  // (What broke off ice did so lately: two in three have hardly any yet.)
  let lately_: f32 = select(1.0, mix(0.2, 1.0, smoothstep(0.6, 0.85, fract(7.3 * v_grows.w))), isIced_(kind) && !icedStands_(kind));
  let snowed_: f32 = v_snow * lately_ * smoothstep(0.2, 0.65, n.y + ragged_);
  c = mix(c, fr.u_snow, snowed_);
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let falls_: Falls_ = fallsHere_();
  let facing: f32 = dot(n, falls_.to);
  let open_: f32 = openAt(v_at, n) * v_shine_things.w;
  // (The bank itself: its ground, its grain finer than its ripples; as dark as the ground is where it meets the stone (made/near_kept, `stonesBy`), as its far
  // pictures have it: lighter, it was a pale rim round the foot of a big stone.)
  let sand_: vec3f = v_ground.xyz * (1.0 + 0.16 * (rockRelief(v_at, 9.0).x - 0.5)) * 0.74;
  let own_: vec3f = mix(c, sand_, bank_.x);
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  c = litTree(falls_, reflects(c), n, 0.0, left_, vec4f(0.0), way, open_);
  c += icedLight_(falls_, clear_ * (1.0 - foot_.w) * (1.0 - snowed_), v_at, n, out_, way, v_over.y, v_rocky.z, left_, open_);
  let how_: vec4f = stoneTold_(kind, 2);
  if (how_.z + how_.w > 0.01) {
    let back_: f32 = max(0.0, dot(reflect(way, normalize(mix(normalize(v_out), n, 0.5))), falls_.to));
    let shine_: f32 = 0.05 * how_.z * smoothstep(0.55, 1.0, back_) + 0.09 * how_.w * smoothstep(0.9, 0.985, back_);
    c += falls_.direct * open_ * shine_ * smoothstep(0.0, 0.1, facing) * (1.0 - snowed_);
  }
  if (bank_.x > 0.0) {
    c = mix(c, bankLit_(sand_, bankWay_(out_, v_to[1], v_over.x, v_over.y), open_), bank_.x);
  }
  c += reflects(min(own_, vec3f(1.0))) * (lampsFall_(v_at - fr.u_eyeAt, n, 0.0, gateWaved_(v_at, v_blue, v_orange)) + besideFalls_(v_at, n) * mix(0.5, 1.0, left_));
  c = asSeen(c * v_shine_things.xyz + v_air_things.xyz);
  o = vec4f(dithered(c), 1.0);
}

var<private> o: vec4f;

