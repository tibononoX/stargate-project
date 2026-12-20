//! uses: bound, shades, ship, made/pass_ship_corners

// The jumper as the sun's near map sees it, its depth alone (today's pass 3, told the map's view).
@vertex
fn corners(c: ShipCorner) -> @invariant @builtin(position) vec4f {
  shipCorner(c);
  return mapped_(gl_Position);
}
var<private> gl_Position: vec4f;
