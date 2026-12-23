//! uses: bound, made/blocks, made/flora, sown/kinds

// A thing of a world's own kind as a sun's map sees it, by its model's corners, as today's plants are (made/pass_plantshade_corners): its depth
// alone; its scale and how it is turned its kind's (`sownKinds`).
var<private> v_at: vec3f;

fn main_() {
  let kind: i32 = sownKind(a_own.x);
  let i: i32 = sownOf(kind);
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  let snow: f32 = snowOn(cover, now, where_ >> 6u);
  let to: mat3x3f = sownLaid(i, a_how.x, sownBlown(a_own.x));
  let at: vec3f = to * a_at * (a_place.w * sownKinds.own[i].x) + a_place.xyz;
  v_mat = i32(a_mat.x + 0.5);
  v_uv = a_mat.yz;
  // (Each leaf's own number, as the forest's: forest.ts meshVs.)
  v_k_plantshade = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_h = i32(south);
  v_at = at;
  // (Its chance its light's: each its own, 0.82 to 1.16. None of a kind its world has not.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(at, 1.0), sownKinds.balls[i].w > 0.0 && thereNow(sownAs(i), snow, now, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)) && sownNow(i, south, a_own.w, now, snow, clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999)));
}

var<private> a_at: vec3f;

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_own: vec4f;

var<private> a_normal: vec3f;

var<private> a_colour: vec3f;

var<private> a_mat: vec3f;
