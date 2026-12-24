//! uses: solids

// A world in small: a square round its ball, a third wider than it. Its own numbers (draw/src/solids.rs `Ball`): its middle and how wide and high its ball's
// half is, in its corner of the picture (-1 to 1 each way).
@vertex
fn corners(@builtin(vertex_index) v: u32, @location(0) which: u32) -> SolidWorld {
  let box = solidOf[which].own[0];
  let q = (vec2f(f32(v & 1u), f32(v >> 1u)) * 2.0 - 1.0) * 1.3;
  let at = box.xy + q * box.zw;
  return SolidWorld(vec4f(at, 0.0, 1.0), q, at * 0.5 + 0.5, which);
}
