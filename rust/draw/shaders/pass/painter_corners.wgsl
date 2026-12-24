//! uses: bound, things, painted, made/pass_painter_corners, stones/kinds

// A rock, a stone or the tuft seen flat from one of its pictures' ways.
@vertex
fn corners(@location(0) at: vec3f, @location(1) out: vec3f, @location(2) color: vec3f, @builtin(instance_index) side: u32) -> PaintedRock {
  a_at = at;
  a_out = out;
  a_color = vec3f(color.xy, stoneEdge_(color.z));
  pn = paintsOf[side];
  main_();
  return PaintedRock(laidFlat_(gl_Position), v_out, v_color, v_spot, side, color.z);
}
var<private> gl_Position: vec4f;
