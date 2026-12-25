//! uses: bound, tufts, grass/blade_pixels, grass/heads

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: Bladed) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  // (A seed stem's head cut out of its triangle before anything is lit: heads.wgsl.)
  let its_: vec2f = fwidth(in.v_head);
  var head_: vec2f = vec2f(1.0);
  if (in.v_form.x > 0.5) {
    head_ = headCut_(vec4f(in.v_head, in.v_form), its_);
    if (head_.x < 0.5) { discard; }
  }
  v_at = in.v_at;
  v_out = in.v_out;
  v_color = in.v_color.xyz * head_.y;
  v_thin_blades = in.v_color.w;
  v_ground_blades = in.v_ground.xyz;
  v_fade = in.v_ground.w;
  v_air_blades = in.v_air;
  v_shine_blades = in.v_shine;
  v_blue = in.v_blue;
  v_orange = in.v_orange;
  main_();
  // (No samples here for a blade to cover some of: a pixel of it is there or not, as many of them as it is faded, scattered from one to the next,
  // others each frame: made/flora.wgsl `shownNow`.)
  let grain: f32 = fract(52.9829189 * fract(dot(in.at.xy, vec2f(0.06711056, 0.00583715))) + fr.u_light.y);
  if (v_fade < 1.0 && v_fade * 1.25 <= grain) { discard; }
  return vec4f(o.rgb, 1.0);
}
