//! uses: bound, clusters, made/groundPaint

// Things laid on a ground one by one (rust-plan/20, part 10): each a piece of a sheet of sixteen, painted alone, at a place, a turn, a size and a depth of its
// own; it shows where it stands higher than the ground there, whatever ground that is. Its reader gives `onRead(uv, layer, dx, dy)` and `onAt(uv, layer, lod)`:
// tone, height (over a half: the piece's; under it, how far outside its outline), slopes; two sheets, the large ones' and the small ones'.

// Three grids, askew of each other so that their pieces lie over one another: how wide their cells are, m, and how each is turned. A cell has one piece or none,
// its middle anywhere in it (kept wholly inside, they stood in rows: the owner saw the grid, 2026-12-24), none wider than it: the four cells nearest a place
// have all that reach it.
const ON_CELL_: vec3f = vec3f(0.36, 0.17, 0.072);
const ON_TURN_: vec3f = vec3f(0.35, 1.31, 2.53);
// The highest any stands out of the ground, m: the ground's own relief is cut down from the surface feet stand on, and goes deeper by as much.
const ON_TOP_: f32 = 0.04;
// What the slopes of a sheet are of: its heights, so much of its side (a ground's: 0.012).
const ON_RELIEF_: f32 = 0.16;
// The way the wind blows, that of the sand's ripples.
const ON_WIND_: vec2f = vec2f(0.110, 0.994);
// By the ground they lie in (groundPaint's kinds): how far that ground rises against them, m (under 0: a ring of thaw); how dark it is at their foot; how high
// its own colour is washed over them, m; how much of it lies on their flat tops; how long a tail the wind leaves behind them. (Chosen, never a table: one of
// the viewer's own would move all of the game's in their block, ascended/src/textures/cut.rs.)
struct Lies_ {
  bank: f32,
  foot: f32,
  wash: f32,
  dust: f32,
  tail: f32,
}
fn onLies_(kind: i32) -> Lies_ {
  switch (kind) {
    case 0: { return Lies_(0.004, 0.5, 0.012, 0.1, 0.0); }
    case 1: { return Lies_(0.003, 0.5, 0.013, 0.3, 0.0); }
    case 2: { return Lies_(0.004, 0.45, 0.01, 0.2, 0.0); }
    case 3: { return Lies_(0.0, 0.35, 0.0, 0.0, 0.0); }
    case 4: { return Lies_(0.0, 0.45, 0.003, 0.05, 0.0); }
    case 5: { return Lies_(-0.005, 0.25, 0.01, 0.75, 0.5); }
    case 6: { return Lies_(0.0025, 0.3, 0.009, 0.3, 1.0); }
    case 7: { return Lies_(0.004, 0.45, 0.012, 0.2, 0.0); }
    case 8: { return Lies_(0.002, 0.45, 0.006, 0.1, 0.0); }
    case 9: { return Lies_(0.002, 0.4, 0.01, 0.25, 0.0); }
    default: { return Lies_(0.003, 0.5, 0.016, 0.2, 0.0); }
  }
}

// A soft noise of a place, 0 to 1, its cells 1 m.
fn onDrift_(p: vec2f, k: u32) -> f32 {
  let i: vec2f = floor(p);
  let t: vec2f = p - i;
  let u: vec2f = t * t * (3.0 - 2.0 * t);
  let c: vec2u = vec2u(vec2i(i) + 1048576);
  let q: vec4f = vec4f(
    f32(gMixed(vec3u(c, k)) & 0xffffu), f32(gMixed(vec3u(c + vec2u(1u, 0u), k)) & 0xffffu),
    f32(gMixed(vec3u(c + vec2u(0u, 1u), k)) & 0xffffu), f32(gMixed(vec3u(c + vec2u(1u, 1u), k)) & 0xffffu)) / 65535.0;
  return mix(mix(q.x, q.y, u.x), mix(q.z, q.w, u.x), u.y);
}
fn onTwo_(h: u32) -> vec2f { return vec2f(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0; }
fn onSpun_(a: f32) -> mat2x2f { return mat2x2f(cos(a), sin(a), -sin(a), cos(a)); }

// How much they gather where so many of the cells are full: whole on a soil, little where the ground is full and groups cannot fit (rust-plan/20, part 13).
fn onGathers_(some: f32) -> f32 { return min(1.0, 0.12 / max(some, 1e-3)); }
// The piece of a cell of grid `k`: whether there is one; its middle, in the grid's metres; how wide its square is, how tall it is, how high its top stands over
// the ground's mean, m; its turn; which of the sixteen; a shade of its own, 0 to 1. `much`: how many of the small ones, of the large, the share of the cells that have one; `deep`:
// how much deeper the ground lies over them, m.
struct Piece_ {
  there: bool,
  mid: vec2f,
  wide: f32,
  tall: f32,
  stand: f32,
  turn: f32,
  which: i32,
  shade: f32,
}
// `by`: the place it is read for, in the grid's metres; none where that is further from its middle than `reach` of its width.
fn pieceIn_(cell: vec2i, k: i32, much: vec2f, deep: f32, by: vec2f, reach: f32) -> Piece_ {
  var o: Piece_ = Piece_(false, vec2f(0.0), 1.0, 0.0, -1.0, 0.0, 0, 0.0);
  let some: f32 = select(select(much.x, 0.5 * (much.x + much.y), k == 1), much.y, k == 0);
  let c: vec2u = vec2u(cell + 1048576);
  let one: vec2f = onTwo_(gMixed(vec3u(c, u32(311 + k))));
  let most: f32 = select(GROUP_PEAK_.x, 0.5 * (GROUP_PEAK_.x + GROUP_PEAK_.y), k == 0);
  if (one.x >= some * mix(1.0, most, onGathers_(some))) {
    return o;
  }
  let size: f32 = ON_CELL_[k];
  let two: vec2f = onTwo_(gMixed(vec3u(c, u32(321 + k))));
  // (Few large, many small.)
  o.wide = size * mix(0.38, 1.0, pow(one.y, 1.6));
  o.mid = (vec2f(cell) + two) * size;
  if (length(by - o.mid) > reach * o.wide) {
    return o;
  }
  // (In groups, by the rule the solid stones go by, bare ground between. The viewer's ground is a plane through the globe's cells; the game's, its own: M4.)
  let there: vec2f = onSpun_(-ON_TURN_[k]) * o.mid;
  let many: vec2f = gathered_(vec3f(there.x, 0.0, there.y)).many;
  if (one.x >= some * mix(1.0, select(many.x, 0.5 * (many.x + many.y), k == 0), onGathers_(some))) {
    return o;
  }
  let own: u32 = gMixed(vec3u(c, u32(331 + k)));
  let more: vec2f = onTwo_(gMixed(vec3u(c, u32(341 + k))));
  o.there = true;
  o.turn = 6.28318530718 * f32(own & 0xfffu) / 4096.0;
  o.which = i32((own >> 12u) & 15u);
  o.shade = f32((own >> 16u) & 0xffu) / 255.0;
  o.tall = 0.68 * o.wide * mix(0.35, 0.65, more.x);
  // (Most stand out a little, a few clear of the ground; one in ten lies just under it, seen only where the ground is low, or through snow.)
  o.stand = min(ON_TOP_, 0.75 * o.tall) * mix(-0.12, 1.0, pow(more.y, 1.3)) - deep;
  return o;
}
// A piece as a place reads it, that of the `i`th of the four cells nearest: where on its sheet, whether it reaches there (its sheet's square is read in a
// round: however it is turned, it is no wider than its cell).
struct OnSheet_ {
  piece: Piece_,
  uv: vec2f,
  spun: mat2x2f,
  here: bool,
}
fn onSheet_(p: vec2f, k: i32, i: i32, much: vec2f, deep: f32) -> OnSheet_ {
  let g: vec2f = onSpun_(ON_TURN_[k]) * p;
  let q: Piece_ = pieceIn_(vec2i(floor(g / ON_CELL_[k] - 0.5)) + vec2i(i & 1, i >> 1u), k, much, deep, g, 0.49);
  let spun: mat2x2f = onSpun_(q.turn);
  let at: vec2f = spun * (g - q.mid) / q.wide;
  return OnSheet_(q, (vec2f(f32(q.which & 3), f32(q.which >> 2u)) + 0.5 + at) * 0.25, spun * onSpun_(ON_TURN_[k]), q.there);
}
fn onLayer_(k: i32) -> i32 { return select(1, 0, k == 0); }
// How high a piece stands there over the ground's mean, m, by its sheet's height; how near the place is to it, 1 at its foot, 0 some way off.
fn onHigh_(o: Piece_, h: f32) -> f32 { return o.stand - o.tall * (1.0 - 2.0 * max(h - 0.5, 0.0) + 4.0 * max(0.5 - h, 0.0)); }
// (Told from where it leaves the ground, not from its outline, which may lie deep under it; little of it round a low one, whose ground is washed over it: it
// would be a ring drawn round nothing. `level`: how high the ground is there, m.)
fn onNear_(o: Piece_, h: f32, level: f32) -> f32 {
  return (1.0 - smoothstep(0.0, 0.002 + 0.4 * o.tall, level - onHigh_(o, h))) * smoothstep(0.003, 0.018, o.stand - level);
}
// What the wind leaves behind the larger ones: a low tail, a hollow scooped before them; m.
fn onTails_(p: vec2f, kind: i32, much: vec2f, deep: f32) -> f32 {
  let tail: f32 = onLies_(kind).tail;
  if (tail <= 0.0) {
    return 0.0;
  }
  var high: f32 = 0.0;
  var low: f32 = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let g: vec2f = onSpun_(ON_TURN_[k]) * p;
    let wind: vec2f = onSpun_(ON_TURN_[k]) * ON_WIND_;
    let cell: vec2i = vec2i(floor(g / ON_CELL_[k]));
    for (var i: i32 = 0; i < 9; i++) {
      let q: Piece_ = pieceIn_(cell + vec2i(i % 3 - 1, i / 3 - 1), k, much, deep, g, 1.6);
      if (!q.there || q.stand <= 0.0) {
        continue;
      }
      let r: f32 = 0.3 * q.wide;
      let off: vec2f = (g - q.mid) / r;
      let along: f32 = dot(off, wind);
      let across: f32 = off.x * wind.y - off.y * wind.x;
      // (No longer than a cell: only those next to a place are read.)
      let s: f32 = clamp(along * r / min(1.35 * q.wide, ON_CELL_[k]), 0.0, 1.0);
      let w: f32 = across / (1.05 - 0.7 * s);
      high = max(high, 0.6 * q.stand * (1.0 - s) * (1.0 - s * s) * exp(-1.9 * w * w) * smoothstep(-0.8, 0.4, along));
      let before: vec2f = off + 1.35 * wind;
      low = max(low, 0.3 * q.stand * exp(-1.4 * dot(before, before)));
    }
  }
  return tail * (high - low);
}

// The ground with what lies in it: how high, m, over the ground's mean; `own` the ground's own height there, 0 to 1, `sole` how deep it is, m.
fn onGround(p: vec2f, kind: i32, own: f32, sole: f32, much: vec2f, deep: f32, px: f32) -> f32 {
  var bare: f32 = 0.0;
  var high: f32 = -1.0;
  for (var n: i32 = 0; n < 12; n++) {
    let k: i32 = n / 4;
    let o: OnSheet_ = onSheet_(p, k, n & 3, much, deep);
    if (!o.here) {
      continue;
    }
    let h: f32 = onAt(o.uv, onLayer_(k), clamp(log2(px * 128.0 / o.piece.wide), 0.0, 4.0)).y;
    high = max(high, onHigh_(o.piece, h));
    bare = max(bare, onNear_(o.piece, h, sole * (own - 0.5)));
  }
  return max(high, sole * (own - 0.5) + onLies_(kind).bank * bare + onTails_(p, kind, much, deep));
}

// A thing's own colour as it is lying in a ground: a little of that ground's, as light as it was.
fn onOwn(own: vec3f, ground: vec3f, kind: i32) -> vec3f {
  let light: vec3f = vec3f(0.3, 0.55, 0.15);
  return mix(own, ground * dot(own, light) / max(dot(ground, light), 1e-3), select(0.35, 0.0, kind == 5));
}

// What is seen there of them: how much of the place they cover; their tone, 1 its mean; a tint of their own; their slopes along x and z; how much of the
// ground's colour is washed over them; how dark the ground is beside them; how much of them shows through a thin cover.
struct On_ {
  cover: f32,
  tone: f32,
  tint: vec3f,
  lean: vec2f,
  dust: f32,
  foot: f32,
  through: f32,
}
fn onSeen(p: vec2f, dx: vec2f, dy: vec2f, kind: i32, own: f32, sole: f32, much: vec2f, deep: f32, px: f32) -> On_ {
  var seen: On_ = On_(0.0, 1.0, vec3f(1.0), vec2f(0.0), 0.0, 0.0, 0.0);
  var near: f32 = 0.0;
  var high: f32 = -1.0;
  for (var n: i32 = 0; n < 12; n++) {
    let k: i32 = n / 4;
    let o: OnSheet_ = onSheet_(p, k, n & 3, much, deep);
    if (!o.here) {
      continue;
    }
    let q: Piece_ = o.piece;
    let by: f32 = 0.25 / q.wide;
    let t: vec4f = onRead(o.uv, onLayer_(k), o.spun * dx * by, o.spun * dy * by);
    near = max(near, onNear_(q, t.y, sole * (own - 0.5)));
    let h: f32 = onHigh_(q, t.y);
    if (h > high && t.y > 0.5) {
      high = h;
      seen.lean = transpose(o.spun) * (2.0 * t.zw - 1.0) * (0.5 * q.tall / (ON_RELIEF_ * q.wide));
      // (Its own shade; one in ten or so of another stone.)
      seen.tone = (1.0 + 1.3 * (t.x - 0.5)) * (0.8 + 0.42 * q.shade);
      seen.tint = select(select(vec3f(1.0), vec3f(1.14, 0.98, 0.82), q.shade > 0.9), vec3f(0.92, 0.98, 1.08), q.shade < 0.12);
    }
  }
  let lies: Lies_ = onLies_(kind);
  let bare: f32 = sole * (own - 0.5) + lies.bank * near + onTails_(p, kind, much, deep);
  // (Soft over two pixels, and never harder than a thin edge of soil.)
  let over: f32 = high - bare;
  let soft: f32 = max(0.0016, 0.5 * px);
  seen.cover = smoothstep(-0.3 * soft, soft, over);
  let lie: f32 = 0.55 * onDrift_(p / 0.06, 93u) + 0.45 * onDrift_(p / 0.018, 94u) - 0.5;
  // (Through a few millimetres of snow; soil and sand hide all that is under them.)
  seen.through = select(0.0, 0.25 * smoothstep(-0.004, 0.0, over + 0.003 * lie), kind == 5);
  seen.foot = lies.foot * near * near * (1.0 - smoothstep(0.004, 0.03, -over) * 0.4);
  // (The ground's own colour over its lower part, ragged; and on what is flat of its top.)
  let wash: f32 = lies.wash;
  let flat_: f32 = 1.0 - smoothstep(0.2, 0.9, length(seen.lean));
  let low: f32 = 0.85 * (1.0 - smoothstep(0.15 * wash, max(wash, 1e-4), over + 0.9 * wash * lie)) * step(1e-5, wash);
  seen.dust = max(low, smoothstep(0.35, 0.6, lies.dust * flat_ + 0.7 * lie * step(0.01, lies.dust)));
  return seen;
}
