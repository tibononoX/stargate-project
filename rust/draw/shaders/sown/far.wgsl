//! uses: bound, carries, falls/lamps, glowed, made/blocks, made/crowns, made/flora, made/sky, made/specked, made/strewn, sown/kinds, sown/opens, specks, stones/seated

// Upright turned to stand on a slope, `by` how much its ground rises along x and z.
fn onSlope_(by: vec2f) -> mat3x3f {
  let n: vec3f = normalize(vec3f(-by.x, 1.0, -by.y));
  let k: f32 = 1.0 / (1.0 + n.y);
  return mat3x3f(1.0 - k * n.x * n.x, -n.x, -k * n.x * n.z, n.x, n.y, n.z, -k * n.x * n.z, -n.z, 1.0 - k * n.z * n.z);
}

// What a plant's picture glows by night, in a stone's soil's place (made/pass_specks): nothing of what is left on the ground, whose soil is there.
fn glowsFar_(i: i32, south: i32, snow: f32, light: f32) {
  let glows_: vec3f = sownKinds.glows[i * 2 + south].xyz;
  if (!sownLeft(i) && glows_.y > 0.0) {
    v_soil = vec4f(glows_ * ((1.0 - 0.8 * snow) * glowNow_(glowChance_(light))), -1.0);
  }
}

// Its flowers' heads, where its pictures hold them: their colour, how many are open; told by -9 in a stone's skin's place.
fn headsFar_(i: i32, south: i32, light: f32) {
  let heads_: f32 = sownHeads_(i, south);
  if (heads_ >= 0.0) {
    v_tintB = sownHead_(i, south, light) * light;
    // (Less of them by night, where they close: `Own::steady`.)
    v_much = vec2f(heads_ * select(1.0, mix(0.5, 1.0, wakes_(light)), sownKinds.own[i].w < -0.5), -9.0);
  }
}

// A thing of a world's own kind lying far, seen by its pictures (their layer its kind), as today's plants are (made/pass_specks_corners):
// its ball, how it is turned and its look now its kind's as its world made them (`sownKinds`); a plant's, or what is left on the ground, never a rock's.
fn main_() {
  gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
  v_px = 1.0;
  v_tintB = vec3f(0.0);
  v_tintA = v_tintB;
  v_up = v_tintA;
  v_right = v_up;
  v_centre = v_right;
  v_cell = vec4f(0.0);
  v_ball = v_cell;
  v_to = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
  v_lies = vec2f(0.0, 1.0);
  v_snow = 0.0;
  v_much = vec2f(0.0);
  v_soil = vec4f(0.0);
  v_shown = vec2f(0.0);
  v_shine_specks = vec4f(0.0);
  v_air_specks = v_shine_specks;
  v_orange = vec3f(0.0);
  v_blue = v_orange;
  let kind: i32 = i32(a_own.x + 0.5);
  let i: i32 = sownOf(kind);
  let size: f32 = a_place.w;
  let ball: vec4f = sownKinds.balls[i];
  let r: f32 = ball.w * size;
  // (First roughly, its foot where it is kept: most are too small there or out of the view, whatever the land drawn there does to it. None of a
  // kind its world has not.)
  let about: vec3f = a_place.xyz;
  let far: f32 = length(fr.u_eyeAt - about);
  let spare: f32 = 2.0 * r + 0.02 * far;
  let there: vec4f = dr.u_see * vec4f(about - fr.u_eyeAt, 1.0);
  if (r <= 0.0 || far > a_more.z || 2.0 * r * fr.u_focal < 0.9 * (far - spare) || abs(there.x) > there.w + (1.0 + 2.0 * fr.u_focal / sp.u_window.x) * spare || abs(there.y) > there.w + (1.0 + 2.0 * fr.u_focal / sp.u_window.y) * spare) {
    return;
  }
  let own: vec3f = vec3f(a_how.x, a_how.y, a_more.x);
  let foot: vec3f = a_place.xyz;
  var to: mat3x3f = sownLaid(i, own.x, false);
  if (sownCreeps(i)) {
    to = onSlope_(a_how.zw) * to;
  }
  let centre: vec3f = foot + to * ball.xyz * size;
  var toward: vec3f = fr.u_eyeAt - centre;
  let off: f32 = length(toward);
  toward /= off;
  let px: f32 = 2.0 * r * fr.u_focal / max(off, 0.01);
  // Its share of the dither: from where its model gives way; as its block came; gone as it is too small to be seen, and by how far they are drawn, each a little its own.
  let gone: f32 = clamp((px - 0.9) / 0.5, 0.0, 1.0) * (1.0 - clamp((off / a_more.z - 0.8 - 0.14 * own.z) / 0.06, 0.0, 1.0));
  let shown: f32 = min(sownGiven(i, px), 1.0 * gone);
  let clip: vec4f = dr.u_see * vec4f(centre - fr.u_eyeAt, 1.0);
  let edge: vec2f = clip.w + 2.0 * px / sp.u_window * clip.w;
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  let snow: f32 = snowOn(cover, now, (where_ >> 6u));
  let look_: vec4f = sownKinds.looks[i * 2 + i32(south)];
  let chance_: f32 = clamp((own.y - 0.82) / 0.34, 0.0, 0.999);
  if (shown <= 0.0 || clip.w <= 0.0 || any((abs(clip.xy) > edge)) || !thereNow(sownAs(i), snow, now, chance_) || !sownNow(i, south, a_own.w, now, snow, chance_)) {
    return;
  }
  // (As near as its ball's near side: its own ground never hides its foot.)
  let near: vec4f = dr.u_see * vec4f(centre + toward * r - fr.u_eyeAt, 1.0);
  gl_Position = vec4f(clip.xy, max(near.w, 0.01), clip.w);
  // (Half a pixel more round it: a pixel hardly covered shows in one of its samples alone, always the same; at the very edge, what was there was lost.)
  v_px = px + 1.0;
  // Where the eye is among its pictures; the square it is seen on, turned to the eye, in its own frame, and how that one lies on the screen.
  var right: vec3f;
  var up: vec3f;
  frameOf(toward, &right, &up);
  v_to = to;
  v_right = right * to;
  v_up = up * to;
  let tip: vec4f = dr.u_see * vec4f(centre + up * r - fr.u_eyeAt, 1.0);
  let lies: vec2f = (tip.xy / tip.w - clip.xy / clip.w) * sp.u_window;
  v_lies = select(normalize(lies), vec2f(0.0, 1.0), length(lies) < 1e-4) * (px + 1.0) / px;
  v_cell = vec4f((octOf_specks(toward * to) * 0.5 + 0.5) * 7.0, f32(kind), clamp(log2(32.0 / max(px, 1.0)) - 0.4, 0.0, 4.0));
  v_centre = centre;
  // (Its radius; how soft its light's edges are, the smaller the softer; how much of a pixel it fills where it is less than one; how thick its wood is there.)
  v_ball = vec4f(r, mix(0.34, 0.03, clamp((px - 4.0) / 20.0, 0.0, 1.0)), min(1.0, px * px), a_more.y);
  v_tintA = (look_.xyz + sownSort_(i, i32(south), own.y)) * own.y * select(sownHue_(own.y), vec3f(1.0), sownLeft(i));
  headsFar_(i, i32(south), own.y);
  // (What is left on the ground, a stump, driftwood, a mound: its ground on its foot, as near; told as a stone's far off: stones/far.)
  if (sownLeft(i)) {
    let soil_: vec4f = groundAt_(cover, south, snow, foot.xz);
    v_soil = vec4f(select(soil_.xyz, earthAt_(cover, south, foot.xz), sownEarth(i)), 4.0 * soil_.w + 2.0 + clamp(dot(foot - centre, to[1]) / r, -1.9, 1.9));
    // (Its ground's slope, in place of a stone's moss and skin.)
    v_much = a_how.zw;
  }
  glowsFar_(i, i32(south), snow, own.y);
  v_snow = snow;
  v_shown = vec2f(0.0, shown);
  let with_: Carries_ = carries_(centre);
  v_air_specks = with_.air;
  v_shine_specks = with_.shine;
  var t3_: vec3f;
  var t4_: vec3f;
  gateOn(centre, normalize(toward + vec3f(0.0, 1.0, 0.0)), &t3_, &t4_);
  v_blue = t3_;
  v_orange = t4_;
}

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_own: vec4f;

var<private> a_more: vec4f;
