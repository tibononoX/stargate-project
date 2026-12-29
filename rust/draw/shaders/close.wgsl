//! uses: suns_told, kinds, bent, life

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

// Where a look meets its ground, from the point under the eye, in the star's own ways: exact however low one is (told by its place on the ball, the ground stood still under 40 m).
// Then so turned askew; how far off it is, in its radii (less than none: not told).
// (`u`, `v`: the point under the eye, straight and askew; `most`: the finest cells its place is good for, as a power of two.)
struct SunAt_ { off: vec3f, askew: vec3f, far_: f32, look: vec3f, u: vec3i, v: vec3i, most: i32 }
fn sunOwn_(k: i32, v: vec3f) -> vec3f {
  let north = suns_.sun[k].north.xyz;
  let prime = suns_.sun[k].prime.xyz;
  return vec3f(dot(v, prime), dot(v, cross(north, prime)), dot(v, north));
}
fn sunAt_(k: i32, t: vec3f, way: vec3f, n: vec3f) -> SunAt_ {
  let look = sunOwn_(k, t);
  if (suns_.sun[k].askew.w == 0) {
    let at = sunOwn_(k, n);
    return SunAt_(at, ASKEW_ * at, -1.0, look, vec3i(0), vec3i(0), 18);
  }
  let high = bitcast<f32>(suns_.sun[k].under.w);
  let c = dot(t, way);
  let more = high * (2.0 + high);
  let far_ = more / ((1.0 + high) * c + sqrt(max(0.0, (1.0 + high) * (1.0 + high) * c * c - more)));
  let off = vec3f(suns_.sun[k].under.xyz) * (high / 1073741824.0) + look * far_;
  return SunAt_(off + suns_.sun[k].rest.xyz, ASKEW_ * off + suns_.sun[k].askew_rest.xyz, far_, look, suns_.sun[k].under.xyz, suns_.sun[k].askew.xyz, 27);
}
// A place in a room of cells 2^`many` to a radius: which one, and where in it. (`u`: the point under the eye; `off`: from there.)
struct SunCell_ { i: vec3i, f: vec3f }
fn sunCell_(u: vec3i, off: vec3f, many: u32, shift: vec3f) -> SunCell_ {
  let under = 30u - many;
  let at = vec3f(u & vec3i((1i << under) - 1i)) / f32(1u << under) + off * f32(1u << many) + shift;
  let whole = floor(at);
  return SunCell_((u >> vec3u(under)) + vec3i(whole), at - whole);
}
fn sunStirred_(u: vec3i, off: vec3f, many: u32, shift: vec3f) -> f32 {
  let at = sunCell_(u, off, many, shift);
  return sunStirsAt_(at.i, at.f);
}

// The mean of `sunBoil_` over its ball.
const BOILS_AT: f32 = 0.391;
// The cells of `sunBoil_` looked at, one, two and four at a time: `was` and what comes back, how far the nearest is and the second, and how pale the nearest.
struct SunCells_ { i: vec3i, f: vec3f, lives: f32, own: u32 }
fn sunRoom_(got: vec3f) -> f32 { return min(got.y, got.x + 0.5); }
fn sunOne_(at: SunCells_, beside: vec3i, was: vec3f) -> vec3f {
  let h = sunThree_(vec3u(at.i + beside) + vec3u(0u, 0u, at.own * 8192u));
  let old = 2.0 * fract(at.lives * (0.7 + 0.6 * h.x) + 7.3 * h.y + 3.1 * h.x) - 1.0;
  let far = length(at.f - vec3f(beside) - h) + 0.22 * old * old;
  return select(vec3f(was.x, min(was.y, far), was.z), vec3f(far, was.x, fract(5.7 * h.z + h.y)), far < was.x);
}
fn sunTwo_(at: SunCells_, from_: vec3i, a: vec3i, was: vec3f) -> vec3f { return sunOne_(at, from_ + a, sunOne_(at, from_, was)); }
fn sunFour_(at: SunCells_, from_: vec3i, a: vec3i, b: vec3i, was: vec3f) -> vec3f { return sunTwo_(at, from_ + b, a, sunTwo_(at, from_, a, was)); }
// Its boiling ground, 2^`many` cells a radius: 0 in the dark lanes between them, 1 in the middle of the palest; each waxes and wanes in its own time. The ball cut out of
// a room full of cells, so that no row of them shows; their edges a little rough, not straight.
fn sunBoil_(u: vec3i, off: vec3f, many: u32, lives: f32, own: u32) -> f32 {
  let a = sunStirred_(u, off, many + 1u, vec3f(0.0));
  let b = sunStirred_(u, off, many + 1u, vec3f(17.3));
  let at = sunCell_(u, off, many, 0.35 * vec3f(a, b, -0.7 * (a + b)));
  // (The eight on the side it is nearer to, then the far side's four and two at a time, where one of them may matter: past the second nearest none does, nor half a cell past the
  // nearest, where all is as pale. Told so, with no loop, it is the same ground as from all 27, for under half the time.)
  let side = select(vec3i(1), vec3i(-1), at.f < vec3f(0.5));
  let x = vec3i(side.x, 0, 0);
  let y = vec3i(0, side.y, 0);
  let z = vec3i(0, 0, side.z);
  let past = max(at.f, 1.0 - at.f);
  let far_ = past * past;
  let its = SunCells_(at.i + 4096, at.f, lives, own);
  var got = sunFour_(its, z, x, y, sunFour_(its, vec3i(0), x, y, vec3f(9.0, 9.0, 0.0)));
  if (past.x < sunRoom_(got)) { got = sunFour_(its, -x, y, z, got); }
  if (past.y < sunRoom_(got)) { got = sunFour_(its, -y, x, z, got); }
  if (past.z < sunRoom_(got)) { got = sunFour_(its, -z, x, y, got); }
  let most = sunRoom_(got) * sunRoom_(got);
  if (far_.x + far_.y < most) { got = sunTwo_(its, -x - y, z, got); }
  if (far_.x + far_.z < most) { got = sunTwo_(its, -x - z, y, got); }
  if (far_.y + far_.z < most) { got = sunTwo_(its, -y - z, x, got); }
  if (far_.x + far_.y + far_.z < most) { got = sunOne_(its, -side, got); }
  // (Paler toward its middle: no line is drawn round it, it goes dark into the lane.)
  let in_ = clamp(2.0 * (got.y - got.x), 0.0, 1.0);
  return in_ * (2.0 - in_) * mix(0.45, 1.0, got.z);
}
// Hot patches of every size, 0 on the whole: they churn, each size by itself, in its own time (`sunLives_`), `quick` times as fast. At every height those from a few hundred
// pixels wide to two: the wide ones go as one comes down, the fine ones come.
fn sunMottled_(k: i32, at: SunAt_, quick: f32, fine: f32) -> f32 {
  let widest = min(700.0, 0.125 / fine);
  let from_ = max(3, i32(ceil(-log2(fine * 700.0))));
  let u = at.u;
  let v = at.v;
  let own = suns_.sun[k].prime.w;
  var sum = 0.0;
  for (var m = from_; m < min(from_ + 9, at.most); m++) {
    let wide = 1.0 / (fine * exp2(f32(m)));
    if (wide < 1.4) { break; }
    let shows = smoothstep(1.4, 4.0, wide) * (1.0 - smoothstep(300.0, 700.0, wide));
    // (Through the ball, not along it: so it changes where it is, and does not slide.)
    let odd = (m & 1) == 1;
    let shift = vec3f(0.62, -0.51, 0.6) * (1.3 * quick * sunLives_(k, m) * select(-1.0, 1.0, odd)) + own + f32(m) * 7.3;
    var its = 0.0;
    if (odd) { its = sunStirred_(v, at.askew, u32(m), shift); } else { its = sunStirred_(u, at.off, u32(m), shift); }
    sum += 0.31 * pow(0.87, log2(widest / wide)) * shows * its;
  }
  return sum;
}
// Its ground round its spots drawn toward them, in long threads: where the look meets it, moved so.
fn sunDrawn_(k: i32, at_: SunAt_, n: vec3f) -> SunAt_ {
  var at = at_;
  let under = vec3f(suns_.sun[k].under.xyz) / 1073741824.0;
  for (var i = 0; i < i32(suns_.sun[k].disc.w); i++) {
    let spot = suns_.sun[k].spots[i];
    let from_ = (under - sunOwn_(k, spot.xyz)) + at_.off;
    let x = length(from_) / (2.4 * spot.w);
    if (x >= 1.0) { continue; }
    let off = from_ * (pow(max(x, 0.15), -0.6) - 1.0);
    at.off += off;
    at.askew += ASKEW_ * off;
  }
  // (And round its other regions, less.)
  if (suns_.sun[k].pace.w > 0.0) {
    for (var i = i32(suns_.sun[k].disc.w); i < i32(suns_.sun[k].close.y); i++) {
      let from_n = n - suns_.sun[k].places[i].xyz;
      let reach = 3.2 * suns_.sun[k].places[i].w;
      if (dot(from_n, from_n) >= 1.05 * reach * reach) { continue; } // passed by
      let from_ = (under - sunOwn_(k, suns_.sun[k].places[i].xyz)) + at_.off;
      let x = min(length(from_) / reach, 1.0);
      let off = from_ * (pow(max(x, 0.2), -0.42) - 1.0);
      at.off += off;
      at.askew += ASKEW_ * off;
    }
  }
  return at;
}
// Its ground seen through its own heat, as over a road: where the look meets it, wavering, all the time, by a few pixels; not at its edge, which would part from its rim.
fn sunHaze_(k: i32, at: SunAt_, mu: f32, fine: f32) -> SunAt_ {
  let much = suns_.sun[k].close.z * smoothstep(0.05, 0.5, mu);
  if (much <= 0.0) { return at; }
  let goes = suns_.sun[k].close.x * vec3f(9.0, 13.0, -11.0);
  let u = at.u;
  // (Each size there is from some hundred and fifty pixels wide to four, coming and going: chosen by the nearest, it was cut where one gave way to the next.)
  var off = vec3f(0.0);
  let size = -log2(fine);
  let from_ = 2 * i32(ceil(0.5 * (size - 7.5)));
  for (var m = max(from_, 4); m < min(from_ + 6, at.most); m += 2) {
    let wide = size - f32(m);
    let shows = smoothstep(1.5, 3.5, wide) * (1.0 - smoothstep(5.0, 7.5, wide));
    if (shows <= 0.0) { continue; }
    off += shows * vec3f(sunStirred_(u, at.off, u32(m), goes), sunStirred_(u, at.off, u32(m), goes.yzx + 31.7), sunStirred_(u, at.off, u32(m), goes.zxy - 17.9)) * exp2(-f32(m));
  }
  // (In its own air, more and more: all of it swims.)
  off *= 0.24 * much * (1.0 + 0.8 * exp(-max(at.far_, 0.0) / 0.02) * step(0.0, at.far_));
  return SunAt_(at.off + off, at.askew + ASKEW_ * off, at.far_, at.look, at.u, at.v, at.most);
}
// Cells so wide in the view, the size under them coming as that one goes: 0 in their lanes to 1, `BOILS_AT` on the mean.
fn sunCells_(k: i32, at: SunAt_, quick: f32, own: u32, fine: f32, wide: f32) -> f32 {
  let size = clamp(-log2(fine * wide), 4.0, f32(at.most) - 1.0);
  let m = i32(floor(size));
  let part = smoothstep(0.0, 1.0, size - floor(size));
  var g = 0.0;
  if (part < 0.99) { g += (1.0 - part) * sunBoil_(at.u, at.off, u32(m), quick * sunLives_(k, m), own + u32(m)); }
  if (part > 0.01) { g += part * sunBoil_(at.u, at.off, u32(m + 1), quick * sunLives_(k, m + 1), own + u32(m + 1)); }
  return g;
}
// The ground of those that do not boil, each its own: a hot star's, in which hotter gas wells up in knots; a Wolf-Rayet's, no ground but gas that streams out past one; a white
// dwarf's, small tight cells, hard and even; a brown dwarf's, banks of cloud drawn out along its bands, its heat showing where they part; a dead one's, smooth, its poles white hot.
const STREAMS_: f32 = 1.0;
const TIGHT_: f32 = 2.0;
fn sunOther_(k: i32, at_: SunAt_, own: u32, fine: f32, much: f32) -> vec3f {
  var at = at_;
  let kind = i32(suns_.sun[k].shape.w);
  if (kind == DEAD_) {
    // (Smooth, and so hot that it glows by itself. By its poles, where what falls back along its field strikes it, white heat, in streaks that run in to the pole.)
    let pole = sunOwn_(k, suns_.sun[k].beam.xyz);
    let to = normalize(at.off);
    let high_ = dot(to, pole);
    let flat_ = to - pole * high_;
    let round_ = flat_ / max(length(flat_), 1e-4);
    let off = acos(min(abs(high_), 1.0));
    let runs = 20.0 * suns_.sun[k].close.x;
    // (Not at the pole itself, where they would meet in a star: it is white all over.)
    let runs_in = sunSoft_(5.0 * round_ + vec3f(0.0, 0.0, 3.0 * off + 0.9 * runs)) * 0.65 + 0.35 * sunSoft_(13.0 * round_ + vec3f(0.0, 5.0 * off + 1.7 * runs, 0.0));
    let streak = mix(0.62, runs_in, smoothstep(0.12, 0.34, off));
    let lies = off + 0.55 * (streak - 0.5) + 0.5 * sunMottled_(k, at, 1.5, fine);
    let cap = exp(-5.5 * lies * lies) * smoothstep(0.9, 0.3, lies);
    let soft = sunMottled_(k, at, 0.5, fine) + 0.1 * (sunCells_(k, at, 0.05, own, fine, 60.0) - BOILS_AT);
    let heat = 0.72 + 0.75 * soft + cap * (0.7 + 2.6 * streak * streak);
    return mix(vec3f(1.0), pow(vec3f(max(heat, 0.1)), vec3f(1.35, 1.0, 0.8)), much);
  }
  if (kind == BANDS_) {
    // (Four times as long as high: its place taken so along its waist.)
    at.u = vec3i(at.u.xy >> vec2u(2u), at.u.z);
    at.off = at.off * vec3f(0.25, 0.25, 1.0);
    at.v = at.u;
    at.askew = at.off;
    let banks = sunMottled_(k, at, 0.8, fine) + 0.25 * (sunCells_(k, at, 0.3, own, fine, 260.0) - BOILS_AT);
    let heat = 0.8 + 1.1 * banks + 1.3 * smoothstep(0.05, 0.5, banks);
    return mix(vec3f(1.0), pow(vec3f(max(heat, 0.1)), vec3f(0.95, 1.1, 1.3)), much);
  }
  if (kind == PLAIN_ && suns_.sun[k].low.w == STREAMS_) {
    // (Seen twice, each time growing from the point under the eye till it is half as wide again and gone, the one as the other begins: all of it comes past one, for ever.)
    var m = 0.0;
    for (var i = 0; i < 2; i++) {
      // (At a thousand km a second, as such a wind blows.)
      let part = 5.0 * suns_.sun[k].pace.x * suns_.sun[k].pace.z + 0.5 * f32(i);
      let goes = fract(part);
      let grows = exp2(-0.9 * goes);
      var its = at;
      its.off = at.off * grows;
      its.askew = at.askew * grows;
      let shift = 0.13 * floor(part);
      its.off += vec3f(shift, -shift, 0.7 * shift) + 0.31 * f32(i);
      its.askew += vec3f(-shift, 0.6 * shift, shift) + 0.57 * f32(i);
      m += (0.5 - 0.5 * cos(6.2831853 * goes)) * sunMottled_(k, its, 3.0, fine * grows);
    }
    return pow(vec3f(max(0.15, 1.0 + 1.9 * much * m)), vec3f(1.25, 1.0, 0.8));
  }
  if (kind == PLAIN_ && suns_.sun[k].low.w == TIGHT_) {
    let g = sunCells_(k, at, 0.4, own, fine, 45.0) - BOILS_AT;
    // (Its pull is a hundred thousand times the Earth's: low, crowded, sharp, and hotter where it wells up.)
    let fine_ = sunCells_(k, at, 0.7, own + 11u, fine, 16.0) - BOILS_AT;
    return pow(vec3f(max(0.2, 0.95 + much * (0.3 * g + 0.16 * fine_ + 1.7 * sunMottled_(k, at, 0.5, fine)))), vec3f(1.3, 1.0, 0.8));
  }
  let knots = sunCells_(k, at, 0.5, own, fine, 170.0);
  return pow(vec3f(max(0.2, 1.0 + much * (1.9 * sunMottled_(k, at, 1.0, fine) + 0.45 * (knots * knots * knots - 0.15)))), vec3f(1.2, 1.0, 0.8));
}
// What that makes of its light there, beside its mean: `fine` a pixel's width on its ground, in its radii.
fn sunGround_(k: i32, at_: SunAt_, n: vec3f, mu: f32, fine: f32) -> vec3f {
  let much = suns_.sun[k].close.z;
  if (much <= 0.0) { return vec3f(1.0); }
  let own = u32(suns_.sun[k].prime.w);
  var at = sunHaze_(k, at_, mu, fine);
  if (i32(suns_.sun[k].shape.w) != CELLS_) { return sunOther_(k, at, own, fine, much); }
  let mottled = sunMottled_(k, at, 1.0, fine);
  // (What lives on it: life.wgsl.)
  var alive = vec2f(0.0, 1.0);
  if (suns_.sun[k].pace.w > 0.0) { alive = sunAlive_(k, at, n, mu, fine, mottled); }
  // (Cells of two sizes at a time, or three, each eight times the last; the widest it is always mottled by. What is a wide one's height hides or shows the fine ones on it.)
  let along = at.look - sunOwn_(k, n) * dot(at.look, sunOwn_(k, n));
  let last = i32(floor((-log2(3.0 * fine) - 5.0) / 3.0));
  var g = 0.0;
  for (var j = max(0, last - 2); j <= min(last, 6); j++) {
    let m = 5 + 3 * j;
    let wide = 1.0 / (fine * exp2(f32(m)));
    let shows = select(0.47, 0.1, j == 0) * smoothstep(3.0, 9.0, wide) * mix(1.0, 0.3, smoothstep(60.0, 200.0, wide)) * (1.0 - smoothstep(200.0, 700.0, wide));
    if (shows < 0.004) { continue; }
    let its = sunBoil_(at.u, at.off, u32(m), sunLives_(k, m), own + u32(j)) - BOILS_AT;
    g += shows * its;
    // (Not aslant: its relief folded over itself there, in lines.)
    at.off -= along * (0.25 * its * exp2(-f32(m)) * smoothstep(0.3, 0.8, mu));
  }
  // (Darker is redder.) From close it is seen as fire, as all that stands on it: mottled at every size, ember in its dark places, its own tone in its bright ones.
  let fire = suns_.sun[k].high.w;
  if (fire <= 0.0) { return pow(vec3f(1.0 + much * g), vec3f(0.8, 1.0, 1.3)); }
  // (Its bright places flare up well over the rest, its dark ones are wide and deep.)
  // (Where it lives its ground is held down, wide places of it dark, so that what burns on it has where to rise to.)
  var heat = 1.0 + much * g * (1.0 - 0.3 * fire) + fire * 2.3 * mottled;
  if (suns_.sun[k].pace.w > 0.0) {
    let its = 1.0 + 0.8 * much * g + 6.0 * mottled;
    heat = mix(heat, 0.27 * 0.5 * (its + sqrt(its * its + 0.08)) * alive.y + 1.6 * alive.x, fire);
  }
  heat = max(0.03, heat);
  return pow(vec3f(heat), mix(vec3f(0.8, 1.0, 1.3), select(vec3f(1.0, 1.7, 2.6), vec3f(1.0, 1.35, 1.6), heat > 1.0), fire));
}
// Its edge from close, `mu` the cosine there: it goes to ember, as the loops that stand on it are at their coolest.
fn sunLimb_(k: i32, mu: f32) -> vec3f {
  let out_ = 1.0 - mu;
  return mix(vec3f(1.0), vec3f(0.75, 0.42, 0.25), suns_.sun[k].high.w * out_ * out_);
}
// What of its light its thin edge and the gas it throws give: the pink of hydrogen, and among the rest from close its ember.
fn sunPink_(k: i32) -> vec3f { return mix(vec3f(1.0, 0.36, 0.44), vec3f(1.0, 0.38, 0.22), suns_.sun[k].high.w); }

// Its arches: each a bundle of fine threads standing on its ground, met once by the look. How far that goes before it meets the ground, a pixel's width there, whether it is before its disc.
fn sunBows_(k: i32, t: vec3f, way: vec3f, far_: f32, hit: f32, fine: f32, before: bool) -> vec3f {
  let many = i32(suns_.sun[k].close.y);
  let own = u32(suns_.sun[k].prime.w);
  var threads = vec3f(0.0);
  // (A great one's loops are `sunRain_`'s.)
  let flares = suns_.sun[k].burns.w > 0.5 && suns_.sun[k].loops.w <= 0.0;
  // (Over its disc they are hardly seen: so much is behind them.)
  // (But on one that lives, whose ground is darker: three a region there, each lower than the last and turned its own way.)
  let lives = suns_.sun[k].pace.w > 0.0;
  let over_ = select(1.0, select(0.1, 0.8, lives), before);
  let rows = select(1, 3, lives);
  for (var c = select(0, -1, flares); c < many * rows; c++) {
    let i = select(c / rows, -1, c < 0);
    let j = select(c % rows, 0, c < 0);
    if (j == 0 && i >= 0) {
      let from_ = suns_.sun[k].places[i].xyz + way * far_;
      let nearest = max(dot(from_, t), 0.0);
      // (All three of it are passed by.)
      if (dot(from_, from_) - nearest * nearest > 0.13) { c += rows - 1; continue; } // passed by
      if (nearest - 0.36 > hit) { c += rows - 1; continue; } // passed by
    }
    var foot = suns_.sun[k].flares[0];
    var lies = suns_.sun[k].flares[1];
    if (i >= 0) {
      foot = suns_.sun[k].bows[6 * i + 2 * j];
      lies = suns_.sun[k].bows[6 * i + 2 * j + 1];
    }
    let up = foot.xyz;
    let along_ = lies.xyz;
    let over = cross(up, along_);
    let across = dot(t, over);
    if (abs(across) < 1e-3) { continue; }
    let s = far_ * dot(way, over) / across;
    if (s <= 0.0 || s >= hit) { continue; }
    let x = t * s - way * far_;
    if (dot(x, up) < 0.7) { continue; }
    let tall = foot.w;
    let half_ = lies.w;
    let at = vec2f(dot(x, along_) / half_, max(0.0, length(x) - 1.0) / tall);
    let r = length(at);
    if (r > 1.5) { continue; }
    // (A bundle of fine threads, as its rains': wider at its top, gas always coming down it; two layers, that cross.)
    let turn = abs(atan2(at.x, at.y)) / 1.5707963;
    let a = sunThree_(vec3u(u32(i + 1), own, 5u));
    let b = sunThree_(vec3u(u32(i + 1), own, 6u));
    let spread = mix(0.3, 0.13, smoothstep(0.0, 1.0, turn)) * mix(0.6, 1.3, b.x);
    let across_ = (r - 0.95 + 0.04 * (sunRound_(fract(0.25 * at.x / max(r, 0.1) + 0.5), 5u, own + u32(i + 40)) - 0.5)) / spread;
    if (abs(across_) > 1.7 || turn > 1.0) { continue; }
    let leg = select(-1.0, 1.0, at.x > 0.0);
    let hours = suns_.sun[k].pace.x / 60.0;
    let hot = select(0.12 + 0.2 * a.x, 0.6, i < 0);
    let thin = fine / (tall * spread);
    let whose = own + u32(i + 1) * 16u + 20000u + u32(j) * 701u;
    let its = sunThreads_(across_ + 0.5 * (turn - 0.4), turn, hours, thin, hot, 0.55, leg, 1.0, whose) + sunThreads_(across_ - 0.45 * (turn - 0.4), turn, hours + 0.37, thin, hot, 0.55, leg, 1.0, whose + 4098u);
    // (Of the tone of the hot ground they stand on.)
    let shines = max(its.x, max(its.y, its.z));
    let gas = select(its, 1.5 * shines * sunFanned_(0.35 + 0.6 * shines), lives && i >= 0);
    threads += 1.5 * gas * exp(-1.4 * across_ * across_) * min(1.0 / abs(across), 2.5) * select(0.6 + 0.5 * b.y, 1.8, i < 0) * over_;
  }
  return threads;
}
// The wind of a star so bright that its own light blows its gas away (`low.w`, how strong beside a Wolf-Rayet's: looks.rs), a thousand kilometres a second and more: torn streams
// and knots that go straight out, dark lanes between, thinner as they spread. A look is followed by its angle about the star, along which such gas lies evenly.
const WINDS_: i32 = 14;
fn sunWind_(k: i32, t: vec3f, way: vec3f, rs: f32, on: OnSun_, px: f32) -> vec3f {
  let strong = suns_.sun[k].low.w;
  if (strong <= 0.0 || strong > STREAMS_) { return vec3f(0.0); }
  let far_ = 1.0 / sin(rs);
  let nearest = far_ * dot(t, way);
  let from_ = t * nearest - way * far_;
  let beside = max(length(from_), 0.02);
  if (beside > 9.0) { return vec3f(0.0); }
  let first = atan(-nearest / beside);
  // (Its ball ends it; one that is all wind has no edge where it would.)
  var last = 1.5;
  if (on.q < 1.0 && nearest > 0.0) { last = mix(atan(-on.mu / beside), last, smoothstep(0.55, 1.0, on.q) * smoothstep(0.05, 0.15, suns_.sun[k].edge.w)); }
  if (last <= first) { return vec3f(0.0); }
  let north = suns_.sun[k].north.xyz;
  let own = suns_.sun[k].prime.w;
  let runs = suns_.sun[k].pace.x;
  let each_ = (last - first) / f32(WINDS_);
  var sum = vec3f(0.0);
  for (var i = 0; i < WINDS_; i++) {
    let x = from_ + t * (beside * tan(first + (f32(i) + 0.5) * each_));
    let r = length(x);
    if (r > 9.0 || r < 0.9) { continue; }
    let n = x / r;
    let a = log2(max(r, 0.5));
    // (Each thing in it keeps to its own way out: the farther, the longer it is drawn.)
    let goes = a - 0.9 * runs;
    let lane = sunSoft_(n * 4.3 + own + goes * vec3f(0.5, 0.35, -0.4));
    let oval = suns_.sun[k].shape.x > 1.02;
    if (lane < 0.3 && !oval) { continue; }
    let stream = 0.5 + 1.1 * sunStirs_(ASKEW_ * n * 11.0 + own + goes * vec3f(-0.9, 1.0, 0.8));
    let knot = 0.5 + 1.1 * sunStirs_(ASKEW_ * n * 25.0 - own + (goes - 0.2 * runs) * vec3f(1.7, -1.4, 1.6));
    var full = smoothstep(0.3, 0.75, lane) * smoothstep(0.35, 0.8, 0.6 * stream + 0.4 * knot) + 0.8 * smoothstep(0.68, 0.9, knot) * smoothstep(0.35, 0.6, lane);
    // (One that spins so fast that it is oval sheds the most at its waist.)
    if (oval) { let z = dot(n, north); full = full * 0.45 + 2.4 * exp(-z * z / 0.006) * smoothstep(0.25, 0.8, stream); }
    // (Not in the eye's own face.)
    let shows = smoothstep(0.1, 1.2, length(x + way * far_)) * smoothstep(9.0, 2.0, r) * smoothstep(0.95, 1.1 + 2.0 * suns_.sun[k].edge.w, r);
    sum += mix(vec3f(0.95, 1.0, 1.05), vec3f(0.95, 0.55, 1.15), smoothstep(0.3, 2.4, a)) * (full * sqrt(full) * shows * pow(r, -0.35));
  }
  return sum * (1.8 * strong * each_ / beside * smoothstep(0.0, 0.5, beside));
}
// Its thin pink edge, and its arches: beside its disc's mean light. An arch is a bundle of fine threads standing on its ground, so many of them by how stirred it is, where its
// spots are if it has any; a flare lights one of its own.
fn sunArches_(k: i32, t: vec3f, way: vec3f, off: f32, told_: f32, px: f32) -> vec3f {
  let much = suns_.sun[k].close.z;
  let many = i32(suns_.sun[k].close.y);
  let rs = min(told_ * suns_.sun[k].shape.y, 1.5707);
  if (much <= 0.0 || i32(suns_.sun[k].shape.w) >= DEAD_) { return vec3f(0.0); }
  let far_ = 1.0 / sin(rs);
  let on = onSun_(k, t, way, rs);
  var wind = vec3f(0.0);
  if (i32(suns_.sun[k].shape.w) != CELLS_ && i32(suns_.sun[k].shape.w) != BANDS_) { wind = much * sunWind_(k, t, way, rs, on, px) * suns_.sun[k].disc.xyz; }
  // (Nothing else over one that is all wind.)
  if (on.q > 1.4 || suns_.sun[k].edge.w > 0.15) { return wind; }
  let fine = px / tan(rs);
  let own = u32(suns_.sun[k].prime.w);
  // (How far the eye's way goes before it meets its ground.)
  let hit = select(1e9, far_ * dot(t, way) - on.mu, on.q < 1.0);
  var sum = 0.0;
  var threads = vec3f(0.0);
  // (Over its ground too, thinner and thinner under one: a haze one sinks into.)
  {
    // (It licks up and down, as flame does.)
    let runs = suns_.sun[k].pace.x * suns_.sun[k].pace.z;
    let lick = runs * vec3f(14.0, -21.0, 16.0);
    // (So much of it as the look goes through: from low over it, not all lies before one; looking up, the less the higher. What it meets is ahead, or it is all about the eye, and even.)
    let ahead = far_ * dot(t, way);
    // (Over its horizon, by the place on that it stands over: by where the look passes nearest, which comes nearer as one looks up, its flames were specks.)
    let aside_ = t - way * dot(t, way);
    let stands = select(aside_ / max(length(aside_), 1e-9) * sqrt(max(0.0, 1.0 - 1.0 / (far_ * far_))) - way / far_, on.n, on.q < 1.0);
    let there = smoothstep(0.0, 0.12, ahead);
    let high = max(0.0055 * (0.45 + mix(0.8, 1.1 * sunSoft_(stands * 34.0 + lick) + 0.5 * sunSoft_(stands * 95.0 - 1.7 * lick), there)), 1.5 * fine);
    let through = select(1.0 / (1.0 - ahead * sqrt(1.5708 / high)), 1.0 + tanh(1.2 * ahead / sqrt(2.0 * on.q * high)), ahead > 0.0);
    let up_ = max(0.0, on.q - 1.0);
    let down_ = 1.0 / (1.0 + on.mu * sqrt(1.5708 / high));
    let within = 1.0 + 1.6 * exp(-(far_ - 1.0) / 0.004);
    sum += 0.25 * through * within * (0.0055 / high) * exp(-up_ / high) * down_;
    // (Its thin outer gas, that shines on past its edge: life.wgsl.)
    if (suns_.sun[k].pace.w > 0.0) {
      threads += sunAura_(k, t, way, stands, ahead, on.q, on.mu, fine);
    }
    // (A skin of small flames, of three sizes, each as tall as it is stirred, leaning, never still.)
    // (A quiet one has a thin air and no flames.)
    if (many <= 0) { sum *= 0.5; }
    if (many > 0 && on.q > 0.99 && up_ < 0.08) {
      for (var i = 0; i < 3; i++) {
        let many_ = 300.0 * pow(2.9, f32(i));
        let shows = 1.0 - smoothstep(0.25, 0.7, fine * many_);
        if (shows <= 0.0) { break; }
        let tall = 0.0095 * pow(0.6, f32(i));
        let at = stands * many_ + runs * vec3f(0.3, -0.35, 0.4) / tall + vec3f(0.3, 0.24, -0.28) * (up_ / tall) + f32(i) * 19.7;
        let jet = smoothstep(-0.12, 0.5, sunStirs_(at));
        let its = tall * (0.12 + 1.5 * jet * jet);
        sum += 0.45 * tanh(max(ahead, 0.0) * 6.0) * shows * jet * exp(-pow(up_ / its, 1.5)) * smoothstep(0.99, 1.0, on.q);
      }
    }
  }
  threads += sunBows_(k, t, way, far_, hit, fine, on.q < 1.0);
  if (suns_.sun[k].pace.w > 0.0) { threads += sunFans_(k, t, way, far_, hit, fine); }
  let air = select(sunPink_(k), vec3f(0.62, 0.8, 1.0), many <= 0 && suns_.sun[k].high.w <= 0.0);
  return wind + much * (sum * air + threads) * suns_.sun[k].disc.xyz;
}
// How gas shines as it cools, `heat` 1 to 0: white, gold, orange, a deep red.
fn sunEmber_(heat: f32) -> vec3f {
  let h = clamp(heat, 0.0, 1.0);
  return vec3f(0.3 + 0.7 * smoothstep(0.0, 0.4, h), 0.19 + 0.78 * h * sqrt(h), 0.13 + 0.8 * h * h);
}
// Soft noise on a plane, 0 to 1.
fn sunLumps_(p: vec2f, own: u32) -> f32 {
  let i = floor(p);
  let f = smoothstep(vec2f(0.0), vec2f(1.0), p - i);
  let x = u32(i32(i.x) + 32768);
  let y = u32(i32(i.y) + 32768);
  return mix(mix(sunThree_(vec3u(x, y, own)).x, sunThree_(vec3u(x + 1u, y, own)).x, f.x),
    mix(sunThree_(vec3u(x, y + 1u, own)).x, sunThree_(vec3u(x + 1u, y + 1u, own)).x, f.x), f.y);
}
// What of it falls gathered, down one leg: lumps of three sizes, few of the greatest, which are wider than the whole bundle; torn at their edges, knotted within, bright before and
// trailing shreds. `off` from the loop's own line and `fine`, a pixel's width, beside its size.
fn sunClots_(off: f32, down: f32, hours: f32, fine: f32, longer: f32, own: u32) -> vec3f {
  var light = vec3f(0.0);
  for (var n = 0u; n < 3u; n++) {
    let r = sunThree_(vec3u(own, n, 41u));
    let apart = select(select(1.3, 2.2, n == 1u), 3.6, n == 0u) * sqrt(longer);
    let gone = hours * apart * (3.0 + 1.2 * r.y) / sqrt(longer) - 13.0 * r.x;
    let which = floor(sqrt(down) * apart - gone);
    let c = sunThree_(vec3u(u32(i32(which) + 65536), own + n, 42u));
    let d = sunThree_(vec3u(u32(i32(which) + 65536), own + n, 43u));
    if (c.x > 0.55) { continue; }
    let head = (which + 0.8 + gone) / apart;
    if (head <= 0.0) { continue; }
    let size = select(select(0.1, 0.036, n == 1u), 0.016, n == 0u) * (0.55 + 1.1 * c.y * c.y) * smoothstep(0.0, 0.3, down);
    let wide = size + 0.7 * fine;
    let long = wide * (3.5 + 6.0 * c.z) * (0.4 + 0.8 * down);
    let a = off - 0.07 * (d.x - 0.5);
    let s = (head * head - down) * 2.06 * longer;
    if (abs(a) > 1.8 * wide || s < -1.8 * wide || s > 1.7 * long || size <= 0.0) { continue; }
    let back = clamp(s / long, 0.0, 1.0);
    let e = select(length(vec2f(a / (wide * (1.0 - 0.6 * back)), s / long)), length(vec2f(a, s)) / wide, s < 0.0);
    let which_ = own + n * 7u + u32(i32(which) + 65536) * 16u;
    // (Its shape torn; what it is made of: strands along its fall, grains of them.)
    let torn = 0.6 * sunLumps_(vec2f(a, 0.5 * s) / wide * 1.5 + 40.0 * d.yz, which_) + 0.4 * sunLumps_(vec2f(a, 0.4 * s) / wide * 3.7 + 40.0 * d.zy, which_);
    let strands = sunLumps_(vec2f(a / wide * 6.5 + 1.2 * torn, s / wide * 0.55) + 30.0 * d.xy, which_ + 3u);
    let grains = sunLumps_(vec2f(a / wide * 9.0, s / wide * 2.1) + 30.0 * d.yx, which_ + 5u);
    let far = e + 1.3 * (torn - 0.42);
    let body = exp(-2.6 * max(far, 0.0) * max(far, 0.0)) * smoothstep(1.7, 1.1, e);
    let made = body * (0.26 + 1.25 * strands * strands + 0.9 * smoothstep(0.5, 0.9, grains) * body);
    let front = smoothstep(1.6, -0.6, s / wide);
    let core = made * (0.45 + 0.75 * front) * mix(1.0, 0.35 + strands, back);
    let much = size / wide;
    light += much * (0.55 + 0.45 * down) * (4.2 * core * sunEmber_(0.16 + 0.85 * core) + 0.13 * exp(-1.6 * e * e) * vec3f(1.0, 0.52, 0.36));
  }
  return light;
}
// The threads of one loop there, a layer of them: `across` the bundle -1 to 1, `down` from 0 at its top to 1 at its foot, `thin` a pixel's width beside the bundle's. Each thread has its
// own drops, in swarms, a leg's its own (`leg` -1 or 1): a hot bright head, narrow before and behind, a tail that cools and thins, faster and faster; most are small, a few great.
fn sunThreads_(across: f32, down: f32, hours: f32, thin: f32, hot: f32, rains: f32, leg: f32, longer: f32, own: u32) -> vec3f {
  let many = 3.0;
  let x = across * many + 32.0;
  let lane = floor(x);
  let a = sunThree_(vec3u(u32(lane), own, 31u));
  let b = sunThree_(vec3u(u32(lane), own, 32u));
  let off = x - lane - 0.5 - 0.35 * (a.x - 0.5);
  let px = 0.7 * thin * many;
  let wide = 0.045 + 0.13 * a.y * a.y * a.y;
  // (The thread itself, broken and uneven.)
  let w = wide + px;
  let line = exp(-off * off / (w * w)) * wide / w;
  let some = sunRound_(fract(1.5 + 0.49 * leg * down + 0.04 * hours), 26u, own + u32(lane) * 3u);
  var light = sunEmber_(0.2 + 0.25 * some + 0.75 * hot) * line * (0.12 + 1.6 * some * some * some) * (0.5 + 2.2 * hot) * (0.15 + 1.1 * b.x * b.x);
  // (Its drops.)
  let side = select(0u, 512u, leg > 0.0);
  let e = sunThree_(vec3u(u32(lane) + side, own, 34u));
  let fall = sqrt(clamp(down, 0.0, 1.0)) * (2.6 + 3.4 * b.y) * sqrt(longer) - hours * (9.0 + 8.0 * b.z) + 13.0 * e.x;
  let which = floor(fall);
  let c = sunThree_(vec3u(u32(i32(which) + 65536), own + u32(lane) + side, 33u));
  let behind = 1.0 - (fall - which);
  let great = smoothstep(0.8, 1.0, c.x);
  let swarm = smoothstep(0.35, 0.7, sunLumps_(vec2f(sqrt(clamp(down, 0.0, 1.0)) * 5.0 - hours * 21.0 + 900.0, 0.8 * across + 9.0), own + side));
  let size = (0.12 + 0.9 * c.y * c.y + 1.7 * great) * smoothstep(0.3, 0.7, c.z) * (0.12 + 1.1 * swarm);
  let head = smoothstep(0.0, 0.05, behind) * exp(-14.0 * max(behind - 0.05, 0.0));
  let tail = smoothstep(0.02, 0.12, behind) * exp(-3.2 * behind);
  let wh = wide * (0.7 + 0.6 * c.y + 1.5 * great) * (0.35 + 0.65 * smoothstep(0.0, 0.09, behind)) + px;
  let wt = wide * (1.0 - 0.6 * behind) + px;
  // (None is seen to begin: at its top it is nothing yet.)
  let speeds = (0.35 + 0.65 * down) * smoothstep(0.0, 0.12, down);
  light += rains * size * speeds * (
    exp(-off * off / (wh * wh)) * (wide / wh) * head * 12.0 * sunEmber_(0.6 + 0.32 * great)
    + exp(-off * off / (wt * wt)) * (wide / wt) * tail * 2.2 * sunEmber_(0.6 * exp(-2.5 * behind))
    + exp(-off * off * 5.0) * (head + 0.3 * tail) * 0.16 * vec3f(1.0, 0.6, 0.42));
  return light;
}
// A row of loops on their two feet, `many`, one behind another, each a little askew, their gas raining down them: where they stand and how high (`at_`), the way they lie and for how
// many hours of life (`lies`); `shape`, how wide they are beside their height, how long the row is, beside it too, how many there are, how thick each; `made`, how bright, how much of each is
// lit, from its feet up, how askew they stand to one another, how much falls gathered. A great flare's (`calm` 0) are white hot and full at first, then cooler and emptier; the small ones no flare begins (1) are cool from the first.
fn sunLoops_(k: i32, t: vec3f, way: vec3f, told_: f32, px: f32, at_: vec4f, lies: vec4f, shape: vec4f, made: vec4f, calm: f32, own: u32) -> vec3f {
  let high = at_.w;
  if (high <= 0.0) { return vec3f(0.0); }
  let many = i32(shape.z);
  let rs = min(told_ * suns_.sun[k].shape.y, 1.5707);
  let far_ = 1.0 / sin(rs);
  let up = at_.xyz;
  let to = up * (1.0 + 0.45 * high) + way * far_;
  let nearest = dot(to, t);
  // (Too small to be made out, a few pixels: by degrees none.)
  let fine = px / tan(rs);
  let made_out = smoothstep(4.0, 14.0, high / fine);
  let aside = (dot(to, to) - max(nearest, 0.0) * nearest) / (high * high * (1.0 + 0.25 * shape.x * shape.x + 0.12 * shape.y * shape.y));
  if (aside > 2.2 || made_out <= 0.0) { return vec3f(0.0); }
  let on = onSun_(k, t, way, rs);
  let hit = select(1e9, far_ * dot(t, way) - on.mu, on.q < 1.0);
  let hours = lies.w;
  let along = lies.xyz;
  let over = cross(up, along);
  let hot = exp(-1.6 * hours) * (1.0 - calm);
  let lasts = mix(1.0 - smoothstep(6.0, 10.0, hours), smoothstep(0.0, 1.2, hours) * (1.0 - smoothstep(4.4, 6.0, hours)), calm);
  let rains = lasts * mix(smoothstep(0.1, 1.2, hours), 1.0, calm);
  // (The thin gas all about them, that they light.)
  var light = vec3f(1.0, 0.55, 0.4) * lasts * (mix(0.02, 0.01, calm) + 0.12 * hot) * pow(max(0.0, 1.0 - aside / 2.2), 4.0) * made.x / (0.6 + 0.25 * shape.x + 0.15 * shape.y);
  for (var i = 0; i < many; i++) {
    let a = sunThree_(vec3u(u32(i), own, 21u));
    let b = sunThree_(vec3u(u32(i), own, 22u));
    // (Its plane: turned and leaning a little, so many steps along the row.)
    let c = sunThree_(vec3u(u32(i), own, 24u));
    let turned = made.z * (a.x - 0.5);
    let its = along * cos(turned) + over * sin(turned);
    let side = normalize(over * cos(turned) - along * sin(turned) + up * 0.35 * (a.y - 0.5));
    let foot = normalize(up + over * high * shape.y * ((f32(i) + 1.8 * c.x - 0.4) / f32(many) - 0.5) + along * high * (0.12 + 0.1 * shape.x) * (a.z - 0.5));
    let dip = dot(t, side);
    if (abs(dip) < 1e-3) { continue; }
    let l = dot(foot + way * far_, side) / dip;
    if (l <= 0.0 || l >= hit) { continue; }
    let p = t * l - way * far_ - foot;
    let tall = high * mix(1.0, 0.45, b.x * b.x);
    // (Its height is over the ball's ground, so that a wide one goes round with it.)
    let at = vec2f(dot(p, its), length(foot + p) - 1.0) / tall;
    if (at.y < -0.12) { continue; }
    // (A loop: an open gate, its feet drawn in a little.)
    let half_ = shape.x * mix(0.42, 0.56, b.y);
    let q = vec2f((at.x + 0.5 * (b.z - 0.5) * at.y * max(1.0, 0.7 * shape.x)) / half_, (at.y - 0.32) / 0.68);
    let r = length(q);
    if (r > 1.6 || r < 0.6) { continue; }
    let turn = abs(atan2(q.x, q.y)) / 2.06;
    let leg = select(-1.0, 1.0, q.x > 0.0);
    let whose = own + u32(i) * 4u;
    // (A bundle of threads, spread at its top, drawn together at its feet, a little restless.)
    // (Some are thicker by far than others.)
    let spread = shape.w * mix(0.55, 1.9, c.y * c.y) * mix(0.085, 0.035, smoothstep(0.0, 1.0, turn));
    let sways = 0.05 * (sunRound_(clamp(0.5 + 0.45 * leg * turn, 0.0, 0.999), 12u, own + u32(i)) - 0.5);
    // (How far off its line, as it is there: an oval's sides are nearer than its top.)
    let off = (r - 1.02 - sways) / (0.6 * length(vec2f(q.x / half_, q.y / 0.68)) / r);
    let across = off / spread;
    if (abs(across) > 1.8 && abs(off) > 0.25) { continue; }
    let longer = max(1.0, (half_ + 0.68) / 1.17);
    let edge = exp(-1.4 * across * across);
    let thin = fine / (tall * spread);
    let glare = min(1.0 / abs(dip), 2.5);
    // (Two layers of them, that cross as they go round one another. Some loops are brighter by far.)
    var its_ = sunThreads_(across + 0.5 * (turn - 0.4), turn, hours, thin, hot, rains, leg, longer, whose)
      + sunThreads_(across - 0.45 * (turn - 0.4), turn, hours + 0.37, thin, hot, rains, leg, longer, whose + 4098u);
    its_ *= edge * (0.35 + 1.5 * a.z * a.z);
    its_ += made.w * rains * (0.5 + 0.8 * a.z) * sunClots_(off, turn, hours, fine / (0.6 * tall), longer, whose + select(0u, 1u, leg > 0.0) + 8192u);
    // (Hot gas fills it all; it drains from its top.)
    its_ += (1.1 * hot * hot * vec3f(1.0, 0.95, 0.85) + 0.022 * lasts * vec3f(1.0, 0.5, 0.34)) * edge;
    // (Where it lands it flares, now here, now there.)
    let lands = (turn - 0.97) / 0.07;
    let beats = sunRound_(fract(hours * 1.7 + a.x), 31u, whose + select(9u, 11u, leg > 0.0));
    its_ += edge * exp(-lands * lands) * (1.1 * rains * beats * beats * beats + 1.0 * hot) * vec3f(1.0, 0.75, 0.5) * smoothstep(-0.1, 0.02, at.y);
    // (Not all of it is lit: the one leg more than the other, some only near their feet, some by their tops.)
    let from_ = 1.0 - made.y * mix(0.55, 1.5, c.z);
    let lit = mix(smoothstep(from_ - 0.3, from_ + 0.25, turn), 1.0, hot) * (1.0 + 0.75 * (a.y - 0.5) * leg * smoothstep(0.0, 0.5, turn));
    light += glare * its_ * lit * mix(0.45, 1.5, c.x * c.x);
  }
  return 1.5 * made.x * made_out * light * select(1.0, 0.45, on.q < 1.0);
}
// All that rains on it, beside its disc's mean light: the loops its last great flare left, and the small ones that come and go.
fn sunRain_(k: i32, t: vec3f, way: vec3f, told_: f32, px: f32) -> vec3f {
  let shown = suns_.sun[k].close.z;
  if (shown <= 0.0) { return vec3f(0.0); }
  let own = u32(suns_.sun[k].prime.w) * 64u;
  var light = sunLoops_(k, t, way, told_, px, suns_.sun[k].loops, suns_.sun[k].rain, vec4f(1.0, 0.8, 24.0, 1.0), vec4f(1.0, 1.0, 0.9, 1.0), 0.0, own);
  for (var n = 0; n < 10; n++) {
    let at_ = suns_.sun[k].showers[4 * n];
    if (at_.w <= 0.0) { break; }
    light += sunLoops_(k, t, way, told_, px, at_, suns_.sun[k].showers[4 * n + 1], suns_.sun[k].showers[4 * n + 2], suns_.sun[k].showers[4 * n + 3], 1.0, own + u32(n + 1) * 1021u);
  }
  return shown * light * suns_.sun[k].disc.xyz;
}

// The gas a storm throws off it: an arch of twisted threads that swells on its two feet, breaks loose and goes, pink as its arches are, paler as it thins; before it a faint front of
// what stood in its way. Beside its disc's mean light; and what it leaves of the light behind it: over the disc it is a dark red shade.
struct SunGas_ { light: vec3f, leaves: vec3f }
fn sunThrown_(k: i32, t: vec3f, way: vec3f, told_: f32, px: f32) -> SunGas_ {
  var gas = SunGas_(vec3f(0.0), vec3f(1.0));
  let bright = suns_.sun[k].gas.w * suns_.sun[k].close.z;
  if (bright <= 0.0) { return gas; }
  // (All in its star's radii, from its middle: the ball the front fills, its foot in the star.)
  let gone = suns_.sun[k].thrown.w;
  let rs = min(told_ * suns_.sun[k].shape.y, 1.5707);
  let far_ = 1.0 / sin(rs);
  let up = suns_.sun[k].thrown.xyz;
  let ball = 0.62 * gone + 0.06;
  let to = up * (1.0 + 0.56 * gone) + way * far_;
  let nearest = dot(to, t);
  let off2 = dot(to, to) - nearest * nearest;
  if (off2 >= ball * ball || nearest + sqrt(max(0.0, ball * ball - off2)) <= 0.0) { return gas; }
  let on = onSun_(k, t, way, rs);
  let hit = select(1e9, far_ * dot(t, way) - on.mu, on.q < 1.0);
  let half_ = sqrt(ball * ball - off2);
  let own = vec3f(sunThree_(vec3u(u32(suns_.sun[k].prime.w), 11u, u32(64.0 + 32.0 * suns_.sun[k].shape.x)))) * 50.0;
  // (The front: a thin shell, seen by its rim, brightest at its top, thicker here and thinner there.)
  let thin = 0.8 * ball;
  let shell = max(0.0, (half_ - sqrt(max(0.0, thin * thin - off2))) / ball - 0.2) * (1.0 - smoothstep(0.85 * ball, ball, sqrt(off2)));
  var front = 0.0;
  for (var side = -1.0; side < 2.0; side += 2.0) {
    let l = nearest + side * half_;
    if (l > 0.0 && l < hit) {
      let n = (t * l - to) / ball;
      front += smoothstep(-0.1, 0.95, dot(n, up)) * mix(0.3, 1.0, smoothstep(0.25, 0.75, sunSoft_(2.6 * n + own.yzx)));
    }
  }
  // (The arch: only the slab it lies in is gone through.)
  let along = suns_.sun[k].gas.xyz;
  let over = cross(up, along);
  let rope = 0.03 + 0.085 * gone;
  let foot = 0.1 + 0.07 * min(gone, 1.0);
  let dip = dot(t, over);
  let across = select(dip, select(-1e-4, 1e-4, dip >= 0.0), abs(dip) < 1e-4);
  let a = (vec2f(-2.2, 2.2) * rope + far_ * dot(way, over)) / across;
  let from_ = max(max(min(a.x, a.y), nearest - half_), 0.0);
  let till = min(min(max(a.x, a.y), nearest + half_), hit);
  var sum = 0.0;
  let one = (till - from_) / 20.0;
  for (var i = 0; i < 20 && one > 0.0; i++) {
    let p = t * (from_ + (f32(i) + 0.5) * one) - way * far_;
    let high = (length(p) - 1.0) / gone;
    if (high < 0.0 || high > 1.6) { continue; }
    // (How far it is from the arch's own line, a loop on two feet, wide at its top; then round that line, and along it.)
    let wide = foot + 0.5 * gone * smoothstep(0.0, 0.7, high);
    let q = vec2f(dot(p, along) / wide, high);
    let r = max(length(q), 1e-3);
    let d = (r - 1.0) * r / max(length(q / vec2f(wide, gone)), 1e-3);
    // (Thin at its feet, and of no even thickness.)
    let turn = atan2(q.y, q.x);
    let thick = mix(0.45, 1.1, min(high, 1.0)) * mix(0.7, 1.35, sunSoft_(vec3f(1.9 * turn, 0.35 * clamp(d / rope, -2.0, 2.0), 0.0) + own.yxz));
    let at = vec2f(d, dot(p, over)) / (rope * thick);
    let much = dot(at, at);
    if (much > 5.0) { continue; }
    let twist = 2.4 * turn;
    let thread = vec2f(at.x * cos(twist) - at.y * sin(twist), at.x * sin(twist) + at.y * cos(twist));
    let strands = 0.6 * sunSoft_(vec3f(2.3 * thread, 2.6 * turn) + own) + 0.4 * sunSoft_(vec3f(6.1 * thread, 5.0 * turn) + own.zxy);
    sum += exp(-1.1 * much) * smoothstep(0.34, 0.74, strands) * mix(0.5, 1.15, min(high, 1.0));
  }
  sum *= max(one, 0.0) / rope;
  let thins = 1.0 / (1.0 + 0.5 * gone);
  let before = on.q < 1.0;
  let tone = mix(sunPink_(k), vec3f(1.0, 0.78, 0.7), smoothstep(1.0, 8.0, gone));
  gas.light = bright * (2.2 * thins * sum * tone + 0.3 * thins * shell * front) * select(1.0, 0.12, before) * suns_.sun[k].disc.xyz;
  if (before) { gas.leaves = exp(-bright * thins * sum * vec3f(0.35, 0.95, 1.05)); }
  return gas;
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
  // (It turns, the way it shines by: once in twenty seconds; its finer streaks faster. Whole turns in the six hours its clock goes for.)
  let turned = 0.05 * suns_.sun[k].pace.x;
  let coming = -dot(cross(north, p / r), v);
  if (shown) {
    // (P3W-451's, as the show has it: violet-white, two broad arms, its rim lost in the dark.)
    let inner = suns_.sun[k].low.w;
    let on = smoothstep(inner - wide, inner + wide + 0.4, r) * (1.0 - smoothstep(0.45 * outer, outer, r));
    let t = clamp(log(r / inner) / log(outer / inner), 0.0, 1.0);
    let wound = round_ + fract(turned) - 0.85 * l;
    let arms = 0.5 + 0.5 * cos(6.2831853 * 2.0 * wound);
    let streaks = 0.6 * sunRound_(fract(wound + 0.13 * l), 23u, 41u) + 0.4 * sunRound_(fract(wound - 0.21 * l), 71u, 42u);
    let toward = clamp(1.0 + 0.5 * coming * inverseSqrt(max(r, inner) / inner), 0.5, 1.5);
    let light = mix(suns_.sun[k].high.xyz, suns_.sun[k].low.xyz, smoothstep(0.05, 0.5, t)) * mix(1.0, 0.12, smoothstep(0.35, 1.0, t));
    return vec4f(light * suns_.sun[k].close.z * (0.35 + 0.65 * arms) * (0.55 + 0.9 * streaks) * toward, on);
  }
  let near = suns_.sun[k].close.z;
  let across = wide / (r * max(abs(dot(v, north)), 0.03));
  let streaks = 0.5 + 0.5 * (sunRound_(fract(round_ + fract(turned) + 2.3 * l), 9u, own) - 0.5) * (1.0 - smoothstep(0.2, 0.5, 21.0 * across))
    + 0.5 * (sunRound_(fract(round_ + fract(1.6 * turned) + 3.7 * l), 17u, own + 1u) - 0.5) * (1.0 - smoothstep(0.2, 0.5, 63.0 * across));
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
