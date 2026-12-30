//! uses: forms, gullies, relief, sheet, sums, world

// Two more of the frozen lands' forms (rust-plan/20-the-ground, part 22): the peat's mounds, where the year is just under freezing and its summers mild, and the tongues of
// ground that creep down a cold hillside.

// How much of a mire of frozen mounds a place is, by its climate and its broad slope; how much of a creeping hillside.
fn mounded_(mean: f32, summer: f32, wets: f32, flat_: f32) -> f32 {
  return smoothstep(-6.5, -4.5, mean) * (1.0 - smoothstep(-1.0, 0.5, mean)) * smoothstep(4.0, 6.0, summer) * smoothstep(1.2, 1.8, wets) * (1.0 - smoothstep(0.0008, 0.003, flat_));
}
fn creeping_(mean: f32, summer: f32, wets: f32, steep: f32) -> f32 {
  return (1.0 - smoothstep(-2.0, 0.0, mean)) * smoothstep(-1.0, 2.0, summer) * smoothstep(0.7, 1.2, wets) * smoothstep(0.014, 0.034, steep) * (1.0 - smoothstep(0.16, 0.30, steep));
}

// The mounds: 12 to 70 m long, 1 to 4 m high, steep round sides, dry flat tops; a ring of bright sedge at each one's foot, wet moss between; mires of them some hundreds of metres across.
fn palsas_(p: vec2f, px: f32) -> vec3f {
  let mire: f32 = smoothstep(0.40, 0.56, sheetField_(p, 3, 7131));
  if (mire <= 0.0) {
    return vec3f(0.0);
  }
  let wob: f32 = 7.0 * (sheetSoft_(p, 85, 7132).x - 0.5) + 2.2 * (sheetSoft_(p, 284, 7133).x - 0.5);
  let n: i32 = 20;
  let wide: f32 = SHEET_ / f32(n);
  let g: vec2f = p / wide;
  let c0: vec2i = sheetCell_.xy * n + vec2i(floor(g));
  let f: vec2f = fract(g);
  let soft_: f32 = 1.2 * px;
  var high: f32 = 0.0;
  var off: f32 = 1e3;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let k: vec2i = vec2i(i % 3 - 1, i / 3 - 1);
    let r: vec4f = sheetFour_(c0 + k, 7134);
    let more: vec4f = sheetFour_(c0 + k, 7135);
    // (Whether it is there told at its own middle: one of its points must not say yes and the next no.)
    if (more.x > 0.95 || (more.x > 0.25 && more.x > 0.25 + 0.7 * smoothstep(0.40, 0.56, sheetField_((floor(g) + vec2f(k) + 0.5) * wide, 3, 7131)))) {
      continue;
    }
    let long_: f32 = mix(8.0, 36.0, r.z * r.z);
    let across: f32 = long_ / mix(1.3, 2.6, r.w);
    let o: vec2f = (vec2f(k) + 0.5 + 0.7 * (r.xy - 0.5) - f) * wide;
    let turned: vec2f = vec2f(0.45 * o.x + 0.893 * o.y, 0.893 * o.x - 0.45 * o.y);
    let e: vec2f = turned / vec2f(long_, across);
    let u: f32 = max(length(e), 1e-3);
    let d: f32 = (u - 1.0) * u / max(length(e / vec2f(long_, across)), 1e-6) + wob;
    let up: f32 = mix(1.2, 3.6, r.z);
    high = max(high, up * (1.0 - smoothstep(-1.6 - 1.15 * up - soft_, 0.6 + soft_, d)));
    off = min(off, d);
  }
  let foot: f32 = smoothstep(-0.5, 1.5, off);
  let ring: f32 = foot * (1.0 - smoothstep(4.0, 9.0, off));
  // (Their sides bare black peat in places, where they broke off: low and high at once, `formed_`.)
  let bare: f32 = smoothstep(-6.0, -3.4, off) * (1.0 - smoothstep(-0.6, 0.8, off)) * smoothstep(0.40, 0.54, sheetSoft_(p, 47, 7136).x);
  return mire * vec3f(high - 0.25 * foot, sidesTold_(foot * (0.45 + 0.5 * ring), 1.0 - smoothstep(-5.0, -2.0, off), bare));
}

// The tongues: each a tread flatter than its hill and a round front 0.9 to 2.6 m high, short and by itself, three in four of the places it could be; fields of them, larger towards the foot.
// The front green and shaded, its lip dry.
fn tongues_(p: vec2f, q: vec3f, d: vec3f, px: f32) -> vec3f {
  let field: f32 = smoothstep(0.38, 0.54, sheetField_(p, 5, 7141));
  if (field <= 0.0) {
    return vec3f(0.0);
  }
  let up: vec3f = along_(slopeWay_);
  let to_: vec2f = sheetAt_(q - 8.0 * up / max(length(up), 1e-4), d) - p;
  let down: vec2f = to_ / max(length(to_), 1e-3);
  let n: i32 = 34;
  let wide: f32 = SHEET_ / f32(n);
  let g: vec2f = p / wide;
  let c0: vec2i = sheetCell_.xy * n + vec2i(floor(g));
  let f: vec2f = fract(g);
  let wob: vec2f = vec2f(6.0, 1.8) * (vec2f(sheetSoft_(p, 93, 7142).x, sheetSoft_(p, 256, 7143).x) - 0.5);
  var high: f32 = 0.0;
  var front: f32 = 0.0;
  var lip: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let k: vec2i = vec2i(i % 3 - 1, i / 3 - 1);
    let r: vec4f = sheetFour_(c0 + k, 7144);
    if (r.z > 0.74) {
      continue;
    }
    let half_: f32 = mix(5.0, 15.0, r.w * r.w);
    let long_: f32 = mix(14.0, 24.0, fract(7.0 * r.w));
    let o: vec2f = (f - vec2f(k) - 0.5 - 0.6 * (r.xy - 0.5)) * wide;
    let x: f32 = (o.x * down.y - o.y * down.x) / half_;
    if (abs(x) >= 1.0) {
      continue;
    }
    let y: f32 = dot(o, down) + 0.7 * half_ * x * x * abs(x) - 0.3 * long_ + wob.x + wob.y;
    let its: f32 = mix(1.0, 2.8, r.w) * sqrt(1.0 - x * x);
    let h: f32 = its * clamp((y + long_) / long_, 0.0, 1.0) * (1.0 - smoothstep(-0.9 - 0.5 * its - 0.7 * px, 0.35 + 0.7 * px, y));
    if (h > high) {
      high = h;
      lip = smoothstep(-0.8 * long_, -0.3 * long_, y) * (1.0 - smoothstep(-2.2, -0.9, y));
    }
    front = max(front, smoothstep(-2.6 - 0.7 * px, -0.6, y) * (1.0 - smoothstep(0.8, 3.2 + 0.7 * px, y)) * smoothstep(0.2, 0.7, its));
  }
  return field * vec3f(0.85 * high, front, 0.8 * lip * (1.0 - front));
}
