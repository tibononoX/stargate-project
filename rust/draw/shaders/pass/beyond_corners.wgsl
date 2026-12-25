// One triangle over all of the view, and where in the window each of its points is (its rows from the window's foot, as the view is kept).
struct BeyondSeen {
  @builtin(position) at: vec4f,
  @location(0) window: vec2f,
}
@vertex
fn corners(@builtin(vertex_index) i: u32) -> BeyondSeen {
  let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
  return BeyondSeen(vec4f(p, 0.0, 1.0), vec2f(p.x, -p.y));
}
