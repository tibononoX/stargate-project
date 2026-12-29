//! uses: falls/ship, jumper_nooks, made/flora, nooks, ship

// The light on the jumper's surfaces, its hull's and its rooms': what falls on them, the less of it the less of what is all round them they see (jumper_nooks.wgsl).

// Its paint_ship in the world's light: what it reflects of the sky_ship's, the ground's and the star's where it falls, a dull gloss of the star and of the sky_ship.
fn paint_ship(col: vec3f, n: vec3f, sheen: f32) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let nl: f32 = dot(n, fallsShip_().to);
  let c: vec3f = reflects(col);
  let open: vec3f = nookHue_(jumperNook_.x, c);
  // (All of it, not half as on the Tel'tak: so its paint had it on every light, and it is what makes its brow and its recesses stand out.)
  let star: f32 = jumperNook_.x;
  // (The sky's by how much of what is above it sees, the ground's of what is below; and under it the ground is as dark as little light gets there.)
  let ground: vec3f = fallsShip_().ground * (0.5 - 0.5 * n.y);
  let low: vec3f = nookHue_(jumperNook_.z, c) * jumperNook_.y;
  var lit: vec3f = c * ((open__ship(n) - ground + wideShip_(n) + besideShip_(n)) * open + ground * low + (fallsShip_().direct * max(nl, 0.0) * sunShip_ + lamps_(n)) * star);
  lit += sheen * (fallsShip_().direct * 0.07 * pow(max(dot(n, normalize(v + fallsShip_().to)), 0.0), 36.0) * step(0.0, nl) * sunShip_ * star + sky_ship(reflect(-v, n), 1.0) * open * 0.25 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0));
  return seen__ship(lit, 1.0);
}

// The cabin, and the ramp's inner side.
fn within_ship(col: vec3f, n: vec3f, ramp: bool, sheen: f32, near: vec2f) -> vec3f {
  let in_: ShutIn_ = shutIn_(n, ramp, near);
  // (The star's where it falls through the openings, as square as it falls.)
  let nl: f32 = dot(n, fallsShip_().to);
  var sun: f32 = 0.0;
  if (nl > 0.0) {
    sun = nl * sunny_ship(v_hull, n) * sunShip_;
  }
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let c: vec3f = reflects(col);
  let open: vec3f = nookHue_(jumperNook_.x, c);
  var lit: vec3f = c * ((open__ship(n) * in_.day + wideIn_(n, in_.day)) * open + fallsShip_().direct * sun + in_.lamp * mix(1.0, jumperNook_.x, NOOK_CABIN_) + lamps_(n));
  lit += sheen * (fallsShip_().direct * 0.07 * pow(max(dot(n, normalize(v + fallsShip_().to)), 0.0), 36.0) * sun + sky_ship(reflect(-v, n), 1.0) * open * 0.25 * in_.day * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0));
  return seen__ship(lit, 1.0);
}
