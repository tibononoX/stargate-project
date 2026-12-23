//! uses: bound, piece, plants, sown/near

// A thing of a world's own kind by its corners (sown/near), its own numbers in the trees' list after today's plants' (`PLANTS_AT` + its kind).

@vertex
fn corners(s: Sprig) -> Sprung {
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
  // (One left out is put off the picture. The others: seen from the eye, as the land is.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    gl_Position = dr.u_see * vec4f(v_at - fr.u_eyeAt, 1.0);
  }
  return Sprung(placed(gl_Position), v_local, v_normal, v_colour, v_mat, v_uv, v_how, v_at, v_k_plant, v_h, v_air_plant, v_shine_plant, v_leaf, which);
}
var<private> gl_Position: vec4f;
