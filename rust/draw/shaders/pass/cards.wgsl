//! uses: bound, tufts, grass/card_pixels

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Carded) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_color = in.v_color.xyz;
  v_fade = in.v_color.w;
  v_card = in.v_card;
  v_seen = in.v_seen.xy;
  v_grain = in.v_seen.z;
  v_ground_cards = in.v_ground;
  v_air_cards = in.v_air;
  v_shine_cards = in.v_shine;
  v_blue = in.v_blue;
  v_orange = in.v_orange;
  crd = cardingOf_(in.ring);
  main_();
  return vec4f(o.rgb, 1.0);
}
