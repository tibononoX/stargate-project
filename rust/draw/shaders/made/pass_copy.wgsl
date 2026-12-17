// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/crowns, made/inputs

fn main_() {
  p_ = vec2i(gl_FragCoord.xy);
  top_ = size_u_onceDepth() - 1;
  z_ = gl_FragCoord.z;
  dz_ = vec2f(dpdx(z_), dpdy(z_));
  let tol: f32 = 0.5 * (abs(dz_.x) + abs(dz_.y)) + 1e-6 * z_;
  at_ = p_;
  // (Land only: at the horizon its depth changes so much from one pixel to the next that the empty depth, 1, is on its plane too.)
  let own_: f32 = fetch_u_onceDepth(p_, 0).x;
  best_ = select(1e9, 0.0, own_ > 0.0 && abs(own_ - z_) <= tol);
  if (best_ > 0.0) {
    for (var k: i32 = 0; k < 8; k++) {
      tryAt(RING1[k]);
    }
  }
  if (best_ > 1e8) {
    for (var k: i32 = 0; k < 16; k++) {
      tryAt(RING2[k]);
    }
  }
  o = vec4f(fetch_u_onceColor(at_, 0).xyz, 1.0);
}

var<private> o: vec4f;
