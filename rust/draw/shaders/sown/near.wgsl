//! uses: bound, carries, made/blocks, made/flora, sown/kinds, stones/seated

// A thing of a world's own kind by its model's corners, as today's plants are (made/pass_plant_corners): its scale, its ball and how it is turned
// its kind's as its world made them (`sownKinds`), not a table's of today's kinds; painted and lit by today's plants' pixels (pass/plant).
var<private> v_at: vec3f;

// How much of the season's snow lies on it.
var<private> v_lain: f32;

fn main_() {
  let kind: i32 = sownKind(a_own.x);
  let i: i32 = sownOf(kind);
  let ball: vec4f = sownKinds.balls[i];
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  let snow: f32 = snowOn(cover, now, where_ >> 6u);
  let to: mat3x3f = sownLaid(i, a_how.x, sownBlown(a_own.x));
  let at: vec3f = to * a_at * (a_place.w * sownKinds.own[i].x) + a_place.xyz;
  let px: f32 = 2.0 * ball.w * a_place.w * fr.u_focal / max(length(a_place.xyz + to * ball.xyz * a_place.w - fr.u_eyeAt), 0.01);
  v_local = a_at;
  v_normal = a_normal;
  v_colour = a_colour;
  v_mat = i32(a_mat.x + 0.5);
  v_uv = a_mat.yz;
  // (Each leaf's own number, as the forest's: forest.ts meshVs.)
  v_k_plant = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_h = i32(south);
  var shown: vec2f = vec2f(0.0, 1.0);
  if (fr.u_focal > 0.0) {
    shown = sownShown(i, a_own.x, px);
  }
  // (Its spin, as its pixels light it: the turn it was laid by, not its own share.)
  v_how = vec4f(atan2(to[0].z, to[0].x), a_how.y, shown);
  v_at = at;
  let with_: Carries_ = carries_(at, 30.0);
  v_air_plant = with_.air;
  v_shine_plant = with_.shine;
  v_lain = select(0.0, snow, sownLeft(i));
  // (Its leaves in their own colours, made for its star already: not the world's tint over today's green ones, which would be twice.)
  v_leaf = vec3f(1.0);
  // (A mound's: its ground's colour in their place, for its earth, seen from farther than its ground is kept: made/pass_plant.)
  if (i == 23 || i == 32) {
    v_leaf = groundAt_(cover, south, snow, a_place.xz).xyz;
  }
  // (Its chance its light's: each its own, 0.82 to 1.16. None of a kind its world has not.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(at, 1.0), ball.w > 0.0 && shown.x < shown.y && thereNow(sownAs(i), snow, now, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)) && sownNow(i, south, a_own.w, now, snow, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)));
}

var<private> a_at: vec3f;

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_own: vec4f;

var<private> a_normal: vec3f;

var<private> a_colour: vec3f;

var<private> a_mat: vec3f;
