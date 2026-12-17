fn near_(x: f32) -> f32 { return floor(x + 0.5); }

fn exp_(x: f32) -> f32 {
  let k = near_(clamp(x, -87.0, 88.0) * 1.44269504);
  let r = (x - k * 0.693359375) + k * 2.12194440e-4;
  let p = ((((1.9875691500e-4 * r + 1.3981999507e-3) * r + 8.3334519073e-3) * r + 4.1665795894e-2) * r + 1.6666665459e-1) * r + 5.0000001201e-1;
  let v = (p * r * r + r) + 1.0;
  return select(v * bitcast<f32>((i32(k) + 127) << 23u), 0.0, x < -87.0);
}

fn exp2_(x: f32) -> f32 { return exp_(x * 0.693147181); }

// 0 or less has none: -87.
fn log_(x: f32) -> f32 {
  let b = bitcast<i32>(x);
  let big = i32(((b & 8388607) > 3474675));
  let e = f32(((b >> 23u) - 127) + big);
  let m = bitcast<f32>((b & 8388607) | ((127 - big) << 23u)) - 1.0;
  let z = m * m;
  var p = 7.0376836292e-2;
  p = p * m - 1.1514610310e-1;
  p = p * m + 1.1676998740e-1;
  p = p * m - 1.2420140846e-1;
  p = p * m + 1.4249322787e-1;
  p = p * m - 1.6668057665e-1;
  p = p * m + 2.0000714765e-1;
  p = p * m - 2.4999993993e-1;
  p = p * m + 3.3333331174e-1;
  let v = ((m * z * p - e * 2.12194440e-4) - 0.5 * z) + m + e * 0.693359375;
  return select(v, -87.0, x <= 0.0);
}

fn pow_(x: f32, y: f32) -> f32 { return select(exp_(y * log_(x)), 0.0, x <= 0.0); }

fn sinCos_(x: f32) -> vec2f {
  let k = near_(x * 0.636619772);
  let r = ((x - k * 1.5703125) - k * 4.837512969970703125e-4) - k * 7.549789948768648e-8;
  let z = r * r;
  let s = ((-1.9515295891e-4 * z + 8.3321608736e-3) * z - 1.6666654611e-1) * z * r + r;
  let c = ((2.443315711809948e-5 * z - 1.388731625493765e-3) * z + 4.166664568298827e-2) * z * z - 0.5 * z + 1.0;
  let q = i32(k) & 3;
  let odd = (q & 1) == 1;
  let a = select(s, c, odd);
  let b = select(c, s, odd);
  return vec2f(select(a, -a, q >= 2), select(b, -b, q == 1 || q == 2));
}
fn sin_(x: f32) -> f32 { return sinCos_(x).x; }
fn cos_(x: f32) -> f32 { return sinCos_(x).y; }

fn atan2_(y: f32, x: f32) -> f32 {
  let a = abs(x);
  let b = abs(y);
  let hi = max(a, b);
  let t = select(min(a, b) / hi, 0.0, hi == 0.0);
  let far = t > 0.4142135623;
  let u = select(t, (t - 1.0) / (t + 1.0), far);
  let z = u * u;
  let p = (((8.05374449538e-2 * z - 1.38776856032e-1) * z + 1.99777106478e-1) * z - 3.33329491539e-1) * z * u + u;
  let r = select(p, p + 0.785398163, far);
  let s = select(r, 1.570796327 - r, b > a);
  let w = select(s, 3.141592654 - s, x < 0.0);
  return select(w, -w, y < 0.0);
}

fn acos_(x: f32) -> f32 { return atan2_(sqrt(max(0.0, (1.0 - x) * (1.0 + x))), x); }
fn asin_(x: f32) -> f32 { return atan2_(x, sqrt(max(0.0, (1.0 - x) * (1.0 + x)))); }

fn sinh_(x: f32) -> f32 { return 0.5 * (exp_(x) - exp_(-x)); }
fn asinh_(x: f32) -> f32 {
  let a = abs(x);
  let v = log_(a + sqrt(a * a + 1.0));
  return select(v, -v, x < 0.0);
}
fn tanh_(x: f32) -> f32 {
  let a = exp_(2.0 * clamp(x, -9.0, 9.0));
  return (a - 1.0) / (a + 1.0);
}
