//! uses: bound, carries, falls/lamps, made/blocks, made/crowns, made/flora, made/sky, made/specked, made/strewn, specks, stones/grown, stones/kinds, stones/seated

// A world's own stone lying far, seen by its kind's pictures (their layer its kind), as today's rocks were (made/pass_specks_corners): its ball, how it
// lies, its colour, its lichens and its dark skin on the whole, its kind's.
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
  let kind: i32 = stoneKind_(a_own.x);
  let size: f32 = a_place.w;
  let ball: vec4f = stoneTold_(kind, 0);
  let r: f32 = ball.w * size;
  // (First roughly, its foot where it is kept: most are too small there or out of the view, whatever the land drawn there does to it.)
  let foot: vec3f = a_place.xyz;
  let far: f32 = length(fr.u_eyeAt - foot);
  let spare: f32 = 2.0 * r + 0.02 * far;
  let there: vec4f = dr.u_see * vec4f(foot - fr.u_eyeAt, 1.0);
  if (r <= 0.0 || 2.0 * r * fr.u_focal < 0.9 * (far - spare) || abs(there.x) > there.w + (1.0 + 2.0 * fr.u_focal / sp.u_window.x) * spare || abs(there.y) > there.w + (1.0 + 2.0 * fr.u_focal / sp.u_window.y) * spare) {
    return;
  }
  let to: mat3x3f = stoneLaid_(kind, a_how.x, normalize(vec3f(-a_how.z, 1.0, -a_how.w)));
  let centre: vec3f = foot + to * ball.xyz * size;
  var toward: vec3f = fr.u_eyeAt - centre;
  let off: f32 = length(toward);
  toward /= off;
  let px: f32 = 2.0 * r * fr.u_focal / max(off, 0.01);
  // Its share of the dither: from where its model gives way; gone as it is too small to be seen, and by how far they are drawn, each a little its own.
  let gone: f32 = clamp((px - 0.9) / 0.5, 0.0, 1.0) * (1.0 - clamp((off / a_more.z - 0.8 - 0.14 * a_more.x) / 0.06, 0.0, 1.0));
  let shown: f32 = min(stoneGone_(px), gone);
  let clip: vec4f = dr.u_see * vec4f(centre - fr.u_eyeAt, 1.0);
  let edge: vec2f = clip.w + 2.0 * px / sp.u_window * clip.w;
  if (shown <= 0.0 || clip.w <= 0.0 || any((abs(clip.xy) > edge))) {
    return;
  }
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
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
  let grows: vec3f = growsOn(cover);
  let skin: vec4f = stoneTold_(kind, 3);
  let worn: vec4f = stoneTold_(kind, 4);
  let stone: vec3f = stoneColour_(kind) * a_how.y;
  // (Its lichens on the whole, as its model has them one by one; how much moss and dark skin it has.)
  v_tintA = mix(stone, mix(stoneTold_(kind, 5).xyz, stoneTold_(kind, 6).xyz, 0.15) * (0.45 + 0.6 * dot(stone, vec3f(0.34))), 0.12 * grows.y * worn.z);
  // (Its moss its world's own, as near.)
  v_tintB = mossFar_(kind) * a_how.y;
  v_much = vec2f(grows.x * worn.w, skin.x);
  // (Its ground over its foot, as near: its colour; how far its foot is under its ball's middle, of its radius, out from that ground, and what that ground is made of.)
  let soil_: vec4f = groundAt_(cover, south, snowOn(cover, warmNow(a_own.z, a_own.w, south), where_ >> 6u), foot.xz);
  if (isIced_(kind)) {
    // (Ice: as near on the whole, what fell of its ground's colour, what stands with the light that comes through it.)
    v_tintA = select(mix(stone, soil_.xyz, icedGround_(r)), stone + vec3f(0.02, 0.06, 0.07), icedStands_(kind));
  }
  v_soil = vec4f(soil_.xyz, 4.0 * soil_.w + 2.0 + clamp(dot(foot - centre, to[1]) / r, -1.9, 1.9));
  v_snow = snowOn(cover, warmNow(a_own.z, a_own.w, south), where_ >> 6u);
  v_shown = vec2f(0.0, shown);
  let with_: Carries_ = carries_(centre, hillOff_());
  v_air_specks = with_.air;
  v_shine_specks = with_.shine;
  var blue: vec3f;
  var orange: vec3f;
  gateOn(centre, normalize(toward + vec3f(0.0, 1.0, 0.0)), &blue, &orange);
  v_blue = blue;
  v_orange = orange;
}

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_own: vec4f;

var<private> a_more: vec4f;
