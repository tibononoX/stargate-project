// A way of length one on level ground told by one number, not two: how far round a square it is, 0 along x, from -2 to 2. No sine in it; in 16 bits it
// is within a thousandth of the way.
fn northTo_(n: vec2f) -> f32 {
  let t: f32 = n.x / max(abs(n.x) + abs(n.y), 1e-6);
  return select(1.0 - t, t - 1.0, n.y < 0.0);
}

fn northFrom_(a: f32) -> vec2f {
  let t: f32 = 1.0 - abs(a);
  let w: vec2f = vec2f(t, select(1.0, -1.0, a < 0.0) * (1.0 - abs(t)));
  return w * (1.0 / sqrt(w.x * w.x + w.y * w.y));
}
