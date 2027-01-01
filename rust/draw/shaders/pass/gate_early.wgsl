//! uses: bound, gate

// The first of the gate's two passes: its depth alone, so that its stone is lit once a pixel, its hidden sides and its inside not at all. What it leaves out,
// pass_gate.wgsl leaves out.
@fragment
fn pixels(in: GateSeen) {
  gateTold(in.drawn);
  if (in.v_part.x == 9 && length(in.v_at.xy) < gt.u_hole) { discard; }
  if (in.v_part.x == 3 && in.v_part.y == 1 && in.v_at.z < gt.u_back) { discard; }
}
