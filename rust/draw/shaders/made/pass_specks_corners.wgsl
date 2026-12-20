// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/blocks, made/crowns, made/flora, made/lamps, made/sky, made/specked, made/strewn, made/thingsGlsl, specks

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
  v_shown = vec2f(0.0);
  v_shine_specks = vec4f(0.0);
  v_air_specks = v_shine_specks;
  v_orange = vec3f(0.0);
  v_blue = v_orange;
  let kind: i32 = i32(a_own.x + 0.5);
  let sized: vec2f = SIZED[kind];
  let size: f32 = a_place.w;
  let ball: vec4f = BALLS[kind];
  let r: f32 = ball.w * size;
  // (First roughly, its foot where it is kept: most are too small there or out of the view, whatever the land drawn there does to it.)
  let about: vec3f = a_place.xyz;
  let far: f32 = length(fr.u_eyeAt - about);
  let spare: f32 = 2.0 * r + 0.02 * far;
  let there: vec4f = dr.u_see * vec4f(about - fr.u_eyeAt, 1.0);
  if (2.0 * r * fr.u_focal < 0.9 * (far - spare) || abs(there.x) > there.w + (1.0 + 2.0 * fr.u_focal / sp.u_window.x) * spare || abs(there.y) > there.w + (1.0 + 2.0 * fr.u_focal / sp.u_window.y) * spare) {
    return;
  }
  let own: vec3f = vec3f(a_how.x, a_how.y, a_more.x);
  let foot: vec3f = a_place.xyz;
  let to: mat3x3f = laid_specks(kind, own.x, normalize(vec3f(-a_how.z, 1.0, -a_how.w)));
  let centre: vec3f = foot + to * ball.xyz * size;
  var toward: vec3f = fr.u_eyeAt - centre;
  let off: f32 = length(toward);
  toward /= off;
  let px: f32 = 2.0 * r * fr.u_focal / max(off, 0.01);
  // Its share of the dither: from where its model gives way; as its block came; gone as it is too small to be seen, and by how far they are drawn, each a little its own.
  let gone: f32 = clamp((px - 0.9) / 0.5, 0.0, 1.0) * (1.0 - clamp((off / a_more.z - 0.8 - 0.14 * own.z) / 0.06, 0.0, 1.0));
  let shown: f32 = min(givenWay(kind, px), 1.0 * gone);
  let clip: vec4f = dr.u_see * vec4f(centre - fr.u_eyeAt, 1.0);
  let edge: vec2f = clip.w + 2.0 * px / sp.u_window * clip.w;
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  let snow: f32 = snowOn(cover, now, (where_ >> 6u));
  let plant: bool = PAIRS[kind].x == 6;
  let look_: vec4f = select(vec4f(1.0), sp.u_plantLooks[kind * 2 + i32(south)], plant);
  let chance_: f32 = clamp((own.y - 0.82) / 0.34, 0.0, 0.999);
  if (shown <= 0.0 || clip.w <= 0.0 || any((abs(clip.xy) > edge)) || !thereNow(kind, snow, now, chance_) || chance_ >= look_.w) {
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
  // (Its radius; how soft its light's edges are, the smaller the softer, but a flower's, flat; how much of a pixel it fills where it is less than one; how thick its wood is there.)
  v_ball = vec4f(r, select(mix(0.34, 0.03, clamp((px - 4.0) / 20.0, 0.0, 1.0)), 0.03, kind == 14 || kind == 15 || kind == 16 || kind == 21), min(1.0, px * px), a_more.y);
  var t1_: vec3f;
  if (plant) {
    t1_ = look_.xyz * fr.u_leaves[12];
  } else {
    t1_ = tintOf(PAIRS[kind].x, cover, south, foot.xz);
  }
  v_tintA = t1_ * own.y;
  var t2_: vec3f;
  if (plant) {
    t2_ = vec3f(0.0);
  } else {
    t2_ = tintOf(PAIRS[kind].y, cover, south, foot.xz) * own.y;
  }
  v_tintB = t2_;
  if (rocky(kind)) {
    // (A rock: its lichens on the whole, as its model has them one by one; how much moss and dark skin its cover has.)
    let grows: vec3f = growsOn(cover);
    v_tintA = mix(v_tintA, vec3f(0.63, 0.63, 0.5) * (0.45 + 0.6 * dot(v_tintA, vec3f(0.34))), 0.12 * grows.y);
    v_much = grows.xz;
  }
  // (A plant's model wears no snow, as the trees' don't.)
  v_snow = select(snow, 0.0, plant);
  v_shown = vec2f(0.0, shown);
  round__specks(centre);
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
