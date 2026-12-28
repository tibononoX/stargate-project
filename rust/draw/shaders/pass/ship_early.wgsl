//! uses: bound, ship, through

// The first of a ship's two passes: its depth alone (gate_early.wgsl). What it leaves out, ship.wgsl leaves out.
@fragment
fn pixels(in: ShipSeen) {
  if (shp.u_holds[1].w > 0.5 && cutAway_(in.v_chart, thr.ring.w)) { discard; }
}
