// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/blocks, made/flora, made/ground, made/inputs, made/lamps, made/strewn

var<private> v_at: vec3f;

fn main_() {
  let kind: i32 = i32(a_own.x + 0.5);
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  v_snow = snowOn(cover, now, where_ >> 6u);
  let to: mat3x3f = laid_things(kind, a_how.x, normalize(vec3f(-a_how.z, 1.0, -a_how.w)));
  var at: vec3f = to * a_at * a_place.w + a_place.xyz;
  // (Sunk in its ground, a rock, as long lain there: foot.ts SINK; its shadow the same.)
  at.y -= sunkOf(kind, a_place.xz) * a_place.w;
  let n: vec3f = to * a_out;
  let px: f32 = 2.0 * BALLS[kind].w * a_place.w * fr.u_focal / max(length(a_place.xyz + to * BALLS[kind].xyz * a_place.w - fr.u_eyeAt), 0.01);
  var t1_: f32;
  if (fr.u_focal > 0.0) {
    t1_ = givenWay(kind, px);
  } else {
    t1_ = 0.0;
  }
  v_shown = vec2f(t1_, 1.0);
  var c: vec3f = a_color;
  v_thin_things = 0.0;
  v_spot = a_at * a_place.w;
  v_to = to;
  v_rocky = vec3f(0.0);
  v_grows = vec4f(0.0);
  v_moss = vec4f(0.0, 0.0, 0.0, 1.0);
  // (Its ground at its foot, as the ground at one's feet has it there (glTrial.ts nearGround): its soil under its grass, its woods' floor, its soil, its stones,
  // its snow.)
  var t2_: i32;
  if (v_snow > 0.5) {
    t2_ = 5;
  } else {
    t2_ = footMaterial(cover);
  }
  let mat_: i32 = t2_;
  let soil_: vec3f = toneAt(cover, south, 2);
  var t3_: vec3f;
  if (mat_ == 0) {
    t3_ = mix(soil_, grassThere(cover, south, a_place.xz), 0.4);
  } else {
    t3_ = select(select(select(soil_, mix(soil_, fr.u_rock, 0.5), mat_ == 4), fr.u_snow, mat_ == 5), fr.u_floor, mat_ == 2);
  }
  let ground_: vec3f = t3_;
  v_ground = vec4f(ground_, f32(mat_));
  // (Its ground's plane through its foot, as laid_things() lays it.)
  v_over = vec2f(at.y - a_place.y - a_how.z * (at.x - a_place.x) - a_how.w * (at.z - a_place.z), BALLS[kind].w * a_place.w);
  if (rocky(kind)) {
    v_rocky = vec3f((a_color.x - -3.0) / 0.4 * a_place.w, a_color.yz);
    v_grows = vec4f(growsOn(cover), clamp((a_how.y - 0.82) / 0.34, 0.001, 0.999));
    v_moss = vec4f(tintOf(4, cover, south, a_place.xz), a_place.w);
    c = fr.u_rock * a_how.y;
  } else if (c.x < 0.0) {
    v_thin_things = select(select(0.0, 0.4, kind == 13), 0.6, kind == 0 || kind == 10 || kind == 18);
    c = tintOf(i32(-c.x - 0.5), cover, south, a_place.xz) * c.y * a_how.y * inBush(kind, a_at.y);
  }
  v_at = at;
  v_out = n;
  v_color = c;
  round__things(at);
  var t4_: vec3f;
  var t5_: vec3f;
  gateOn(at, n, &t4_, &t5_);
  v_blue = t4_;
  v_orange = t5_;
  // (Its chance its light's: each its own, 0.82 to 1.16.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(at, 1.0), v_shown.x < 1.0 && thereNow(kind, v_snow, now, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)));
}

var<private> a_at: vec3f;

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_out: vec3f;

var<private> a_color: vec3f;

var<private> a_own: vec4f;
