//! uses: bound, plants, shades, sown/shade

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
  return Shady(mapped_(gl_Position), v_mat, v_uv, v_k_plantshade, v_h, which);
}
var<private> gl_Position: vec4f;
