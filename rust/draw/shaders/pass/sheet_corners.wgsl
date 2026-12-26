//! uses: bound, piece, horizon, made/pass_sheet_corners, through

// What of the water is just under the ground is drawn over it, so that it is seen to go into it (`waterFoot_`, pass/sheet.wgsl): as near as where the view goes
// through the ground's own level there, no nearer, so that whatever stands before it still hides it. How far under, m; how much over that level (at 2 cm it hid the end of the ring's lip).
const FOOT_UNDER: f32 = 0.2;
const FOOT_OVER: f32 = 0.005;

@vertex
fn corners(@location(0) st: vec2f) -> SheetSeen {
  a_st = st;
  main_();
  var at = placed(gl_Position);
  let level = groundBy_(v_world.x) + FOOT_OVER;
  let under = level - v_world.y;
  let eye = fr.u_eyeAt.y - level;
  if (thr.eye.x < 0.5 && under > 0.0 && under < FOOT_UNDER && eye > 0.05) {
    at.z *= (eye + under) / eye;
  }
  return SheetSeen(at, v_unit, v_st, v_lit, v_air_sheet, v_shine_sheet);
}
var<private> gl_Position: vec4f;
