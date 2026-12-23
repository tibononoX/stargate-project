//! uses: bound, afar, holo

// A tree of the hologram by its pictures, as the trees past their middle level are (`afar`): a square as wide as its ball, turned as the picture of it
// nearest the eye's way was taken, its middle the ball's; its foot where the hologram puts it (points, in the block's frame), as many points a metre as
// the block, its height eased (`a_how.y`); whether it stands in the jumper's room (`a_how.z`), how much of it is seen (`a_how.w`). One of the pool with no pictures yet is not drawn.
struct CardIn {
  @location(4) a_place: vec4f,
  @location(5) a_how: vec4f,
  @location(6) a_how2: vec4f,
  @location(7) which: u32,
  @builtin(vertex_index) corner: u32,
}
@vertex
fn corners(c: CardIn) -> HoloCard {
  let layer = i32(fa.u_pool[c.which].x);
  let sphere = fa.u_spheres[c.which];
  let size = c.a_place.w;
  let turn = c.a_how.x;
  let lift = max(c.a_how.y, 0.05);
  let centre = c.a_place.xyz + holo.ways.z * holoTurned_(holoSpin_(sphere.xyz * size, turn), lift);
  // (The eye's way from its middle, back on the chart, then in its own frame: the picture taken nearest it.)
  let toward = holoTurned_(holo.eye.xyz - centre, 1.0);
  let local = holoSpin_(normalize(vec3f(toward.x, toward.y / lift, toward.z)), -turn);
  let cell = floor((holoOctOf_(local) * 0.5 + 0.5) * 11.0 + 0.5);
  let d = holoWayOf_(-1.0 + 2.0 * cell / 11.0);
  let right = holoRightOf_(d);
  let up = cross(d, right);
  // (Its two triangles' corners, of the square's four: 0 1 2, 0 2 3.)
  var q = c.corner;
  if (q == 3u) {
    q = 0u;
  } else if (q > 3u) {
    q -= 2u;
  }
  let f = vec2f(select(-1.0, 1.0, q == 1u || q == 2u), select(-1.0, 1.0, q >= 2u));
  let r_b = holoTurned_(holoSpin_(right, turn), lift);
  let u_b = holoTurned_(holoSpin_(up, turn), lift);
  let place = centre + holo.ways.z * sphere.w * size * (f.x * r_b + f.y * u_b);
  var at = holo.see * vec4f(place, 1.0);
  if (layer < 0) {
    at = vec4f(2.0, 2.0, 2.0, 1.0);
  }
  let r_n = normalize(holoTurned_(holoSpin_(right, turn), 1.0));
  let u_n = normalize(holoTurned_(holoSpin_(up, turn), 1.0));
  return HoloCard(at, f, cell, layer, place, c.a_how.zw, r_n, u_n, normalize(holoTurned_(holoSpin_(d, turn), 1.0)));
}
