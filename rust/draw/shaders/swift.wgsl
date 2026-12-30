// How fast what a pixel shows goes along the wind, m/s, told in the picture's fourth channel, eight bits: what sways must say how it moved, or the
// smoothing over frames smears it (pass/smooth.wgsl). 0 and 1 are what stays still, all the rest of the frame; between them, from -1.5 to 1.5 m/s round a
// half, the finer the slower. 254 is what goes with the jumper: its hull, its cabin, who is aboard.
const SWIFT_ = 1.5;
// How far up what sways goes for each metre along the wind: its boughs and its leaves (sway.wgsl); its lean, slow and small, does not.
const SLANT_ = 0.45;
fn swiftTold_(v: f32) -> f32 {
  if (abs(v) < 1e-4) {
    return 1.0;
  }
  let x: f32 = sign(v) * sqrt(min(abs(v) / SWIFT_, 1.0));
  return (127.0 + 126.0 * x) / 255.0;
}
fn swiftOf_(a: f32) -> f32 {
  let k: f32 = round(a * 255.0);
  if (k < 0.5 || k > 253.5) {
    return 0.0;
  }
  let x: f32 = (k - 127.0) / 126.0;
  return SWIFT_ * x * abs(x);
}
const RIDES_ = 254.0 / 255.0;
// The same number in the sky, that rides with nothing: a star's point stands there, still in the window but for the eye's own turning (made/pass_sky.wgsl).
const STAR_IS_ = RIDES_;
fn ridesOf_(a: f32) -> bool { return round(a * 255.0) == 254.0; }
