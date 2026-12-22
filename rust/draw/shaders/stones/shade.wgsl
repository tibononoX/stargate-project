//! uses: bound, made/blocks, made/flora, stones/kinds

// A world's own stone as a sun's map sees it: its corners where it lies, its depth alone.
fn main_() {
  let kind: i32 = stoneKind_(a_own.x);
  let to: mat3x3f = stoneLaid_(kind, a_how.x, normalize(vec3f(-a_how.z, 1.0, -a_how.w)));
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(to * a_at * a_place.w + a_place.xyz, 1.0), stoneTold_(kind, 0).w > 0.0);
}

var<private> a_at: vec3f;

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_own: vec4f;
