// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/blocks, made/flora, made/inputs, made/strewn

var<private> v_at: vec3f;

fn main_() {
  let kind: i32 = i32(a_own.x + 0.5);
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  v_snow = snowOn(cover, now, where_ >> 6u);
  let to: mat3x3f = laid_rockshade(kind, a_how.x, normalize(vec3f(-a_how.z, 1.0, -a_how.w)));
  var at: vec3f = to * a_at * a_place.w + a_place.xyz;
  // (Sunk in its ground, a rock, as long lain there: foot.ts SINK; its shadow the same.)
  at.y -= sunkOf(kind, a_place.xz) * a_place.w;
  let n: vec3f = to * a_out;
  let px: f32 = 2.0 * BALLS[kind].w * a_place.w * 0.0 / max(length(a_place.xyz + to * BALLS[kind].xyz * a_place.w - fr.u_eyeAt), 0.01);
  var t1_: f32;
  if (0.0 > 0.0) {
    t1_ = givenWay(kind, px);
  } else {
    t1_ = 0.0;
  }
  v_shown = vec2f(t1_, 1.0);
  var c: vec3f = a_color;
  v_thin_rockshade = 0.0;
  if (rocky(kind)) {
    c = fr.u_rock * a_how.y;
  } else if (c.x < 0.0) {
    v_thin_rockshade = select(select(0.0, 0.4, kind == 13), 0.6, kind == 0 || kind == 10 || kind == 18);
    c = tintOf(i32(-c.x - 0.5), cover, south, a_place.xz) * c.y * a_how.y * inBush(kind, a_at.y);
  }
  v_at = at;
  v_out = n;
  v_color = c;
  // (Its chance its light's: each its own, 0.82 to 1.16.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(at, 1.0), v_shown.x < 1.0 && thereNow(kind, v_snow, now, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)));
}

var<private> a_at: vec3f;

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_out: vec3f;

var<private> a_color: vec3f;

var<private> a_own: vec4f;
