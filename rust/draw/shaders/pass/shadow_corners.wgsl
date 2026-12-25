//! uses: bound, afar, shades, made/pass_shadow_corners

const TURNED_: array<vec2f, 6> = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));

@vertex
fn corners(f: Far, @location(8) moved: vec4f) -> Shadowed {
  a_place = movedOn_(bentFoot_(f.a_place, f.bend), moved);
  a_how = f.a_how;
  a_ground = turnedOn_(f.a_ground, moved);
  a_which = f32(f.which);
  a_corner = TURNED_[f.corner];
  gl_Position = vec4f(0.0);
  main_();
  return Shadowed(nearest(gl_Position), v_p, v_centre, v_low, v_how, v_radius, v_toward, v_gone, v_look_shadow, v_year, v_squash);
}
var<private> gl_Position: vec4f;

// Its square told, as the light sees it, at the depth of the nearest any pixel of it may be: its square faces the light, and a pixel is before or
// behind it by its picture's depth, its ball's radius at most, a fifth more where its pictures' few bits round a faint pixel's depth up, an eighth more by its shape; and a
// thousandth of the map's depth for its bias. Each pixel's own depth, written, is never nearer (the pixels say so, `greater_equal`), so that the card
// leaves out before painting them those behind what is already in the map. Where its square was cut off by the map's bounds it still is.
fn nearest(p: vec4f) -> vec4f {
  let m: vec4f = mapped_(p);
  let was: f32 = m.z / m.w;
  let near: f32 = was - 0.7 * abs((dr.u_see * vec4f(v_toward * v_radius, 0.0)).z) / p.w - 1e-3;
  return vec4f(m.xy, select(max(near, min(was, 0.0)), was, was > 1.0) * m.w, m.w);
}
