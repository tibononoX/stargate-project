//! uses: bound, plants, pressed, shades, sown/shade

// A thing of a world's own kind as a sun's map sees it (sown/shade): its depth alone, its leaves' holes and those fallen letting the light through.
@vertex
fn corners(s: Sprig) -> Shady {
  a_at = s.a_at;
  a_normal = s.a_normal;
  a_colour = s.a_colour;
  a_mat = s.a_mat;
  a_place = s.a_place;
  a_how = s.a_how;
  a_own = s.a_own;
  let which = PLANTS_AT + (u32(s.a_own.x + 0.5) & 63u);
  tr = treesOf[which];
  main_();
  // (As it is seen: laid low where a ship is, or lay.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    let i: i32 = sownOf(sownKind(s.a_own.x));
    let ball: vec4f = sownKinds.balls[i];
    let laid: vec4f = laidLow_(v_at, s.a_place.xyz, min(ball.y + ball.w, 2.0 * ball.y) * s.a_place.w, !sownLeft(i));
    gl_Position = dr.u_see * vec4f(v_at + laid.xyz, 1.0);
  }
  return Shady(mapped_(gl_Position), v_mat, v_uv, v_k_plantshade, v_h, which);
}
var<private> gl_Position: vec4f;
