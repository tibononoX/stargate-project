//! uses: nooks, ship

// Where the Tel'tak's own grids are (forms::teltak::nooks `FIELDS`, held to them by `forms/tests/nooks.rs`): its hull with its bays shut; landed, its bays open, the ground under it; its rooms.
const NOOKS_FLYING_: Nook_ = Nook_(vec3f(0.0, 0.6, -11.3), 0.09, vec3f(78.0, 120.0, 262.0), vec2f(0.0, 0.0));
const NOOKS_LANDED_: Nook_ = Nook_(vec3f(0.0, 1.85, -11.3), 0.09, vec3f(78.0, 56.0, 262.0), vec2f(156.0, 64.0));
const NOOKS_ROOMS_: Nook_ = Nook_(vec3f(-3.58, 1.72, -4.5), 0.06, vec3f(108.0, 64.0, 251.0), vec2f(156.0, 0.0));

// Its hull's, its two sides alike, between the two as far as its landing gear is out; how much of the ground's light is left as far as it is by the ground.
fn hullNook_(p: vec3f, n: vec3f) -> vec2f {
  let side: vec3f = vec3f(select(-1.0, 1.0, p.x > 0.0), 1.0, 1.0);
  // (Landed it is another low down alone, up to over its bays.)
  let out: f32 = smoothstep(0.0, 1.0, shp.u_stood.x) * smoothstep(6.8, 6.2, p.y);
  var all: vec2f = vec2f(0.0);
  if (out < 1.0) {
    all += (1.0 - out) * nookIn_(NOOKS_FLYING_, p * side, n * side);
  }
  if (out > 0.0) {
    all += out * nookIn_(NOOKS_LANDED_, p * side, n * side);
  }
  return vec2f(all.x, mix(1.0, all.y, shp.u_stood.y));
}
fn roomNook_(p: vec3f, n: vec3f) -> f32 {
  return nookIn_(NOOKS_ROOMS_, p, n).x;
}
