//! uses: bound, ship, made/pass_ship_corners

// The jumper as the sun sees it, into its own picture of depth (today's pass 3): kept as today's keeps it, from 0 to 1.
@vertex
fn corners(c: ShipCorner) -> @invariant @builtin(position) vec4f {
  shipCorner(c);
  return vec4f(gl_Position.xy, 0.5 * (gl_Position.z + gl_Position.w), gl_Position.w);
}
var<private> gl_Position: vec4f;
