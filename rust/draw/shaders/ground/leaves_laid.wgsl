//! uses: bound, ground/fallen, made/ground, made/inputs, shed

// The leaves and the needles its woods shed, laid on the game's ground (rust-plan/20, part 16, its fifth piece), over its stones: as many as the wood over the place and
// the time of year have it; none where nothing sheds them. `clear`: how much of the ground there takes them (no snow, no water), and is the near ground, not the far
// land's, whose floors have them in their colour.
fn leavesLaid_(c: ptr<function, vec3f>, tilt: ptr<function, vec4f>, p: vec2f, dx: vec2f, dy: vec2f, clear: f32, px: f32) {
  let under: f32 = smoothstep(0.02, 0.55, stoodHere_) * clamp(clear, 0.0, 1.0);
  if (under < 0.01 || fr.u_globe.w < 1.5) {
    return;
  }
  let s: Shed_ = shedBy_(firsC_, north_);
  if (s.much * under < 0.004) {
    return;
  }
  let fell: Fell_ = felled_(*c, vec2f((*tilt).y, (*tilt).w), p, dx, dy, px, vec4f(s.much * under, s.fresh, s.needles, 0.0), leafC_);
  *c = fell.c;
  *tilt = vec4f((*tilt).x, fell.tilt.x, (*tilt).z, fell.tilt.y);
}
