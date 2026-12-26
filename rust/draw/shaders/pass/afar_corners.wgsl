//! uses: sway, bound, piece, afar, made/pass_afar_corners, snowed

const CORNERS_: array<vec2f, 6> = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(-1.0, 1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0));

@vertex
fn corners(f: Far) -> Sided {
  a_place = fallen_(bentFoot_(f.a_place, f.bend));
  a_how = f.a_how;
  a_ground = f.a_ground;
  a_which = f32(f.which);
  a_corner = CORNERS_[f.corner];
  gl_Position = vec4f(0.0);
  main_();
  // (One left out is put off the picture. The others: seen from the eye, as the land is.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    // (As far as the wind has its crown, till where that is less than a pixel: sway.wgsl; one that lies stays.)
    let own: vec4f = fa.u_pool[f.which];
    let sways: vec3f = swayedFar_(a_place.xyz, own.z * a_place.w, suppleOf[f.which] * (1.0 - own.w), a_how.x);
    gl_Position = dr.u_see * vec4f(v_centre + v_p + vec3f(0.0, v_low, 0.0) + sways - fr.u_eyeAt, 1.0);
  }
  return Sided(nearest(placed(gl_Position)), v_p, v_centre, v_low, v_how, v_radius, v_toward, v_gone, v_look_afar, v_year, v_squash, v_own, v_air_afar, v_shine_afar, snowOnTree_(a_how.x, (i32(a_ground.w + 0.5) & 1) == 1));
}
var<private> gl_Position: vec4f;

// Its square told at the depth of the nearest any pixel of it may be, the same all over it: each pixel's own depth, written, is never nearer (the pixels
// say so, `less_equal`), so that the card leaves out before painting them all those behind what is already drawn, the land first.
fn nearest(p: vec4f) -> vec4f {
  if (p.w <= 0.0) {
    return p;
  }
  let kind: i32 = i32(a_which + 0.5);
  // (How far a pixel's place may be from its middle: across its square, before or behind it by its depth (a fifth more where its pictures' few bits
  // round a faint pixel's depth up; its square an eighth wider by its shape), and down or up its slope at its foot.)
  let foot: f32 = length(fa.u_spheres[kind].xyz) * a_place.w + 1.5 * v_radius;
  let low: f32 = abs(fa.u_pool[kind].w) * length(a_ground.xz) / max(abs(a_ground.y), 0.01) * foot;
  let ahead: vec3f = vec3f(dr.u_see[0].w, dr.u_see[1].w, dr.u_see[2].w);
  let w: f32 = (dr.u_see * vec4f(v_centre - fr.u_eyeAt, 1.0)).w - (2.95 * v_radius + low + 0.5) * length(ahead);
  // (Never at the nearest depth itself, where the card would cut its square off: no pixel of a tree's pictures is so near.)
  return vec4f(p.xy, NEAREST_ * p.w / max(w, 1.01 * NEAREST_), p.w);
}
