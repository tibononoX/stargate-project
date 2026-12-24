//! uses: falls, ship

// The light that falls on the jumper: where it flies, in the air or out of it, as it is told (desk/src/jumpered.rs: the land's under it, or `space_lit`,
// sim/src/aboard/lamps.rs: the sun's own there, no sky's, the planet's by how much of the view it fills).
fn fallsShip_() -> Falls_ {
  return Falls_(shp.u_sun, shp.u_direct, shp.u_ambient, shp.u_groundLight);
}
