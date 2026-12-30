//! uses: sway, bound, piece, plants, pressed, sown/near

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
  var swift: f32 = 0.0;
  let ball: vec4f = sownKinds.balls[sownOf(sownKind(s.a_own.x))];
  // (Twice as high as its middle, not by how wide it is: a low mound's ground was up to its top.)
  let tall: f32 = max(min(ball.y + ball.w, 2.0 * ball.y) * s.a_place.w, 0.01);
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    // (Where the wind has it now: lit, shaded and painted where it stands at rest.)
    let sways: vec4f = swayed_(v_at, s.a_place.xyz, (ball.y + ball.w) * s.a_place.w, suppleOf[which], s.a_how.x, leafs_(v_mat, v_uv.x, v_k_plant));
    swift = sways.w;
    // (As low as a ship over it leaves it, or one that lay there; what is left on the ground rises again at once: it does not grow.)
    let laid: vec4f = laidLow_(v_at, s.a_place.xyz, tall, !sownLeft(sownOf(sownKind(s.a_own.x))));
    gl_Position = dr.u_see * vec4f(v_at + sways.xyz * laid.w + laid.xyz - fr.u_eyeAt, 1.0);
  }
  // (Its foot: how high over its ground's slope, so that a log's lower end is soiled no higher than its upper one.)
  return Sprung(placed(gl_Position), v_local, v_normal, v_colour, v_mat, v_uv, v_how, v_at, v_k_plant, v_h, v_air_plant, v_shine_plant, v_leaf, which, swift, vec4f(v_at.y - s.a_place.y - dot(s.a_how.zw, v_at.xz - s.a_place.xz), clamp(select(0.14, 0.17, v_mat >= 72) * tall, 0.02, 0.35), v_lain, keptOf_(s.a_normal)));
}
var<private> gl_Position: vec4f;
