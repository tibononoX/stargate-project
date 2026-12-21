//! uses: bound

// A point over the sun's disc (draw/src/sunseen.rs), at the depth nothing drawn has: whatever stands before it hides it, there.
@vertex
fn corners(@location(0) way: vec4f) -> @builtin(position) vec4f {
  let c: vec4f = dr.u_see * vec4f(way.xyz, 0.0);
  return vec4f(c.x, -c.y, 0.0, c.w);
}
