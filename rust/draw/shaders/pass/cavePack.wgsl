//! uses: cave, packed, packs, packs_paged

// The land again, where what was the nearest of it was taken away over a cave's mouth: what of it stands behind that, a hill past a hump or over the edge one looks up to.
// None of it within the opening itself, nor so near its edge, m.
const BY_: f32 = 0.4;

@fragment
fn pixels(in: Packed) -> Buffer {
  let p: vec2f = in.at_k.xz;
  for (var k: i32 = 0; k < 8; k++) {
    if (opens_(k >> 1u, k & 1, p)) { discard; }
  }
  return paged_(in);
}
// Whether a place of the chart is over one of a cave's two openings (`Gap_`).
fn opens_(which: i32, n: i32, p: vec2f) -> bool {
  let g = &cavesOf[which].gaps[n];
  if ((*g).at.w <= 0.0) { return false; }
  let rel: vec2f = p - (*g).at.xy;
  let along: f32 = (dot(rel, (*g).way.zw) - (*g).at.z) / (*g).at.w;
  if (along < 0.0 || along > 31.0) { return false; }
  let i: i32 = min(i32(along), 30);
  let a: vec4f = (*g).sides[i >> 1u];
  let b: vec4f = (*g).sides[(i + 1) >> 1u];
  let sides: vec2f = mix(select(a.xy, a.zw, (i & 1) == 1), select(b.xy, b.zw, (i & 1) == 0), along - f32(i));
  let x: f32 = dot(rel, (*g).way.xy);
  return x > sides.x - BY_ && x < sides.y + BY_;
}
