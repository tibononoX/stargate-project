//! uses: bound, piece, tufts, made/pass_cards_corners

// A card's corner: its tuft's numbers one an instance, as the card worked them out once; its ring's own by the ring it is of.
@vertex
fn corners(c: CardIn) -> Carded {
  a_corner = c.a_corner;
  // (Kept on the grass's own chart: moved onto the chart now, pass/tufts.wgsl `far`.)
  a_tuftRoot = vec4f(c.a_tuftRoot.x - fr.u_unrolled.x, c.a_tuftRoot.y, c.a_tuftRoot.z - fr.u_unrolled.y, c.a_tuftRoot.w);
  a_form = c.a_form;
  a_tone = c.a_tone;
  a_lie = c.a_lie;
  let ring: u32 = ringOf_(c.a_tuftRoot.w);
  crd = cardingOf_(ring);
  main_();
  // (One left out is put off the picture. The others: seen from the eye, as the land is.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    gl_Position = dr.u_see * vec4f(v_at - fr.u_eyeAt, 1.0);
  }
  return Carded(placed(gl_Position), v_at, v_out, vec4f(v_color, v_fade), v_card, vec3f(v_seen, v_grain), v_ground_cards, v_air_cards, v_shine_cards, v_blue, v_orange, ring);
}
var<private> gl_Position: vec4f;
