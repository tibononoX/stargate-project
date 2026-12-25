//! uses: suns_told, kinds, bent

// A sun from close, out of any air (docs/rust-plan/19-the-suns/02-the-design.md, 4): its ground that boils, its thin pink edge and the arches that stand on it; and a black
// hole: its disc about one, its shadow, the stars it bends. What is told of it: `close` (suns_told.wgsl).

// Three numbers of a place, each 0 to 1.
fn sunThree_(at: vec3u) -> vec3f {
  var v = at * 1664525u + 1013904223u;
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
  return vec3f(v >> vec3u(8u)) / 16777215.0;
}

// The mean of `sunBoil_` over its ball.
const BOILS_AT: f32 = 0.391;
// Its boiling ground, so many cells a radius: 0 in the dark lanes between them, 1 in the middle of the palest; each waxes and wanes in its own time. The ball cut out of
// a room full of cells, so that no row of them shows; their edges a little rough, not straight.
fn sunBoil_(n: vec3f, many: f32, lives: f32, own: u32) -> f32 {
  let at = n * many;
  let a = sunSoft_(at * 2.0) - 0.5;
  let b = sunSoft_(at * 2.0 + 17.3) - 0.5;
  let p = at + 0.35 * vec3f(a, b, -0.7 * (a + b));
  let i = floor(p);
  var first = 9.0;
  var second = 9.0;
  var pale = 0.0;
  for (var c = 0; c < 27; c++) {
    let cell = i + vec3f(vec3i(c % 3, (c / 3) % 3, c / 9) - 1);
    let h = sunThree_(vec3u(vec3i(cell) + 4096) + vec3u(0u, 0u, own * 8192u));
    let old = 2.0 * fract(lives * (0.7 + 0.6 * h.x) + 7.3 * h.y + 3.1 * h.x) - 1.0;
    let far = length(p - cell - h) + 0.22 * old * old;
    if (far < first) { second = first; first = far; pale = fract(5.7 * h.z + h.y); } else if (far < second) { second = far; }
  }
  // (Paler toward its middle: no line is drawn round it, it goes dark into the lane.)
  let in_ = clamp(2.0 * (second - first), 0.0, 1.0);
  return in_ * (2.0 - in_) * mix(0.45, 1.0, pale);
}
// Cells of one size, by how strong they are: none once they are under a few pixels, and little of them once they are very wide.
fn sunCells_(n: vec3f, many: f32, strong: f32, lives: f32, own: u32, fine: f32) -> f32 {
  let shows = strong * (1.0 - smoothstep(0.15, 0.5, fine * many)) * mix(0.3, 1.0, smoothstep(0.01, 0.035, fine * many));
  if (shows <= 0.0) { return 0.0; }
  return shows * (sunBoil_(n, many, lives, own) - BOILS_AT);
}
// What that makes of its light there, beside its mean: `fine` a pixel's width on its ground, in its radii.
fn sunGround_(k: i32, n: vec3f, fine: f32) -> vec3f {
  let much = suns_.sun[k].close.z;
  if (much <= 0.0 || i32(suns_.sun[k].shape.w) != CELLS_) { return vec3f(1.0); }
  let lives = suns_.sun[k].close.x;
  let own = u32(suns_.sun[k].prime.w);
  // (Three sizes: the wide ones it is always mottled by; a grain; and from very near true cells, a seven-hundredth of it.)
  let g = sunCells_(n, 24.0, 0.09, 0.1 * lives, own, fine) + sunCells_(n, 170.0, 0.45, lives, own + 1u, fine) + sunCells_(n, 700.0, 0.5, 2.0 * lives, own + 2u, fine);
  // (Darker is redder.)
  return pow(vec3f(1.0 + much * g), vec3f(0.8, 1.0, 1.3));
}

// Its thin pink edge, and its arches: beside its disc's mean light. An arch is a sheet of fine lines standing on its ground, so many of them by how stirred it is, where its
// spots are if it has any; a flare lights one of its own.
fn sunArches_(k: i32, t: vec3f, way: vec3f, off: f32, told_: f32, px: f32) -> vec3f {
  let much = suns_.sun[k].close.z;
  let many = i32(suns_.sun[k].close.y);
  let rs = min(told_ * suns_.sun[k].shape.y, 1.55);
  if (much <= 0.0 || many <= 0 || i32(suns_.sun[k].shape.w) >= HOLE_DISC_ || dot(t, way) <= 0.0) { return vec3f(0.0); }
  let far_ = 1.0 / sin(rs);
  let on = onSun_(k, t, way, rs);
  if (on.q > 1.4) { return vec3f(0.0); }
  let fine = px / tan(rs);
  let own = u32(suns_.sun[k].prime.w);
  let north = suns_.sun[k].north.xyz;
  let prime = suns_.sun[k].prime.xyz;
  let third = cross(prime, north);
  // (How far the eye's way goes before it meets its ground.)
  let hit = select(1e9, far_ * dot(t, way) - on.mu, on.q < 1.0);
  var sum = 0.0;
  if (on.q >= 1.0) {
    let high = max(0.0055, 1.5 * fine);
    sum += 0.5 * (0.0055 / high) * exp(-(on.q - 1.0) / high);
  }
  let flares = suns_.sun[k].burns.w > 0.5;
  // (Over its disc they are hardly seen: so much is behind them.)
  let over_ = select(1.0, 0.1, on.q < 1.0);
  for (var i = select(0, -1, flares); i < many; i++) {
    let a = sunThree_(vec3u(u32(i + 1), own, 5u));
    let b = sunThree_(vec3u(u32(i + 1), own, 6u));
    let z = (0.12 + 0.5 * a.x) * select(1.0, -1.0, a.y < 0.5);
    let round_ = 6.2831853 * a.z;
    var up = (prime * cos(round_) + third * sin(round_)) * sqrt(1.0 - z * z) + north * z;
    if (i >= 0 && i < i32(suns_.sun[k].disc.w)) { up = normalize(suns_.sun[k].spots[i].xyz); }
    if (i < 0) { up = normalize(suns_.sun[k].flare.xyz); }
    let e_ = normalize(cross(up, vec3f(0.31, 0.87, 0.38)));
    let lies = 3.1415927 * b.x;
    let along = e_ * cos(lies) + cross(up, e_) * sin(lies);
    let over = cross(up, along);
    let across = dot(t, over);
    if (abs(across) < 1e-3) { continue; }
    let s = far_ * dot(way, over) / across;
    if (s <= 0.0 || s >= hit) { continue; }
    let x = t * s - way * far_;
    if (dot(x, up) < 0.7) { continue; }
    let tall = mix(0.045, 0.15, b.y * b.y) * select(1.0, 1.3, i < 0);
    let half_ = tall * mix(0.45, 0.9, b.z);
    let at = vec2f(dot(x, along) / half_, max(0.0, length(x) - 1.0) / tall);
    let r = length(at);
    if (r > 1.5) { continue; }
    let w = 0.026 + 1.2 * fine / tall;
    let turn = atan2(at.y, at.x) / 6.2831853;
    var lines = 0.0;
    for (var j = 0; j < 5; j++) {
      // (Its strands, each a little out of round.)
      let own_ = r - 1.0 + 0.095 * f32(j) + 0.05 * (sunRound_(fract(turn + 1.0), 9u, own + u32(j + 40)) - 0.5);
      lines += (1.0 - 0.15 * f32(j)) * exp(-own_ * own_ / (w * w));
    }
    let clumps = 0.35 + 1.1 * sunRound_(fract(turn + 0.02 * suns_.sun[k].close.x), 48u, own + u32(i + 7));
    sum += lines * clumps * (0.026 / w) * min(1.0 / abs(across), 3.0) * select(0.5, 1.8, i < 0) * over_;
  }
  return much * sum * vec3f(1.0, 0.36, 0.44) * suns_.sun[k].disc.xyz;
}

// How a black hole's disc shines there, `p` from its middle, the light leaving it that way back (`v`: the way the look goes there): beside the disc's mean light; how much it
// hides. All in the hole's own radii; `wide` a pixel's width at the hole. The side that comes towards the eye is brighter and bluer, the other dimmer and redder, and all of it
// the redder the nearer the hole, out of whose pull it climbs; fine streaks all but round it, as its turning, the faster the nearer, draws them out.
fn holeGlow_(k: i32, p: vec3f, v: vec3f, wide: f32) -> vec4f {
  let outer = suns_.sun[k].close.y;
  let r = length(p);
  let shown = i32(suns_.sun[k].shape.w) == HOLE_;
  if (r < 3.0 || r > outer + wide) { return vec4f(0.0); }
  let north = suns_.sun[k].north.xyz;
  let prime = suns_.sun[k].prime.xyz;
  let own = u32(suns_.sun[k].prime.w);
  let round_ = atan2(dot(p, cross(prime, north)), dot(p, prime)) / 6.2831853;
  let l = log(r);
  let coming = -dot(cross(north, p / r), v);
  if (shown) {
    // (P3W-451's, as the show has it: violet-white, two broad arms, its rim lost in the dark.)
    let inner = suns_.sun[k].low.w;
    let on = smoothstep(inner - wide, inner + wide + 0.4, r) * (1.0 - smoothstep(0.45 * outer, outer, r));
    let t = clamp(log(r / inner) / log(outer / inner), 0.0, 1.0);
    let wound = round_ - 0.85 * l;
    let arms = 0.5 + 0.5 * cos(6.2831853 * 2.0 * wound);
    let streaks = 0.6 * sunRound_(fract(wound + 0.13 * l), 23u, 41u) + 0.4 * sunRound_(fract(wound - 0.21 * l), 71u, 42u);
    let toward = clamp(1.0 + 0.5 * coming * inverseSqrt(max(r, inner) / inner), 0.5, 1.5);
    let light = mix(suns_.sun[k].high.xyz, suns_.sun[k].low.xyz, smoothstep(0.05, 0.5, t)) * mix(1.0, 0.12, smoothstep(0.35, 1.0, t));
    return vec4f(light * suns_.sun[k].close.z * (0.35 + 0.65 * arms) * (0.55 + 0.9 * streaks) * toward, on);
  }
  let near = suns_.sun[k].close.z;
  let across = wide / (r * max(abs(dot(v, north)), 0.03));
  let streaks = 0.5 + 0.5 * (sunRound_(fract(round_ + 2.3 * l), 9u, own) - 0.5) * (1.0 - smoothstep(0.2, 0.5, 21.0 * across))
    + 0.5 * (sunRound_(fract(round_ + 3.7 * l), 17u, own + 1u) - 0.5) * (1.0 - smoothstep(0.2, 0.5, 63.0 * across));
  let fast = sqrt(0.5 / max(r - 1.0, 1.0));
  let shift = mix(1.0, sqrt((1.0 - 1.0 / r) * (1.0 - fast * fast)) / (1.0 - coming * fast), near);
  // (By its power two and a half, not the fourth that is true, or one side alone would be seen.)
  let boost = clamp(pow(shift, 2.5), 0.12, 5.0);
  // (Within where it is told of one light from its world: brighter inwards, held to what is as far from the hole as the eye is.)
  let in_ = suns_.sun[k].low.w * outer;
  let by = min(max(suns_.sun[k].close.w, 8.0), in_);
  let glass = mix(1.0, clamp(pow(min(r, in_) / by, -0.6), 0.1, 2.5), 1.0 - smoothstep(0.1, 1.0, suns_.sun[k].close.w / in_));
  let edge = mix(1.0, sqrt(max(0.0, 1.0 - sqrt(3.0 / r))), near);
  let c = holeWarm_(k, r / outer, shift) * mix(1.0, 0.45 + 1.1 * streaks, near) * boost * edge * glass;
  return vec4f(c, smoothstep(0.0, 0.25, edge) * (1.0 - smoothstep(outer - 0.5 * wide, outer + 0.5 * wide, r)));
}
// Where the eye's look ends past a black hole, bent by its pull; the light of its disc on the way; how much of what is behind is hidden; whether it is bent at all there: under a
// fifth of a pixel it is not, and nothing is summed for it.
struct Bent_ { way: vec3f, light: vec3f, hides: f32, met: bool }
fn holeNear_(k: i32, d: vec3f, way: vec3f, px: f32) -> Bent_ {
  var out_ = Bent_(d, vec3f(0.0), 0.0, false);
  let far_ = suns_.sun[k].close.w;
  let along = dot(way, d);
  let toward = d - way * along;
  let beside = max(length(toward), 1e-6);
  if (far_ <= 0.0 || 1.0 + along < 0.2 * px * beside * far_) { return out_; }
  out_.met = true;
  // (Its plane: from the hole to the eye, and the side the look passes.)
  let side = toward / beside;
  let north = suns_.sun[k].north.xyz;
  let up = dot(north, way);
  var cut = 90.0;
  if (suns_.sun[k].close.y > 3.0) {
    cut = atan2(up, dot(north, side));
    if (cut < 0.0) { cut += 3.1415927; }
  }
  let went = holePath_(1.0 / far_, along / (beside * far_), cut);
  let wide = px * far_;
  if (cut < 4.0) {
    let to_ = side * sin(cut) - way * cos(cut);
    let on_ = way * sin(cut) + side * cos(cut);
    // (The second time on the hole's other side: the disc's far part, over it and under it.)
    if (went.first.x > 0.0) {
      let c = holeGlow_(k, to_ * went.first.x, normalize(on_ - to_ * (went.first.y * went.first.x)), wide);
      out_.light = c.xyz * c.w;
      out_.hides = c.w;
    }
    if (went.second.x > 0.0 && out_.hides < 0.99) {
      let c = holeGlow_(k, -to_ * went.second.x, normalize(to_ * (went.second.y * went.second.x) - on_), wide);
      out_.light += (1.0 - out_.hides) * c.xyz * c.w;
      out_.hides = 1.0 - (1.0 - out_.hides) * (1.0 - c.w);
    }
    let ring = holeRing_(1.0 / sqrt(1.0 / (beside * beside * far_ * far_) - 1.0 / (far_ * far_ * far_)), wide, cut, suns_.sun[k].close.y);
    if (ring.x > 0.0 && out_.hides < 0.99) {
      let c = holeGlow_(k, to_ * ring.y, on_, 0.1);
      out_.light += (1.0 - out_.hides) * ring.x * c.xyz * c.w;
      out_.hides = 1.0 - (1.0 - out_.hides) * (1.0 - ring.x * c.w);
    }
  }
  if (went.end < 0.0) { out_.hides = 1.0; } else { out_.way = side * sin(went.end) - way * cos(went.end); }
  return out_;
}
