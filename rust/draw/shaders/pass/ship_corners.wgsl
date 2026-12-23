//! uses: bound, piece, ship, made/pass_ship_corners

@vertex
fn corners(c: ShipCorner) -> ShipSeen {
  shipCorner(c);
  return ShipSeen(placed(gl_Position), v_normal, v_colour, v_at, v_hull, v_world, v_local_ship, v_how_ship, v_chart, v_air_ship, v_shine_ship);
}
var<private> gl_Position: vec4f;
