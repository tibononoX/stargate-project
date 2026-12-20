//! uses: bound, shades, made/pass_rockshade_corners

// A rock, a stone or the tuft as a sun's map sees it: its depth alone.
@vertex
fn corners(@location(0) at: vec3f, @location(1) out: vec3f, @location(2) color: vec3f, @location(3) place: vec4f, @location(4) how: vec4f, @location(5) own: vec4f) -> @invariant @builtin(position) vec4f {
  a_at = at;
  a_out = out;
  a_color = color;
  a_place = place;
  a_how = how;
  a_own = own;
  main_();
  return mapped_(gl_Position);
}
var<private> gl_Position: vec4f;
