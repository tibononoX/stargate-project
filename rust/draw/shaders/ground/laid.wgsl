//! uses: bound, clusters, ground/drift, ground/laid_by, ground/stone, made/groundPaint

// Things laid on a ground one by one (rust-plan/20, part 10): each a piece of a sheet of sixteen, painted alone, at a place, a turn, a size and a depth of its
// own; it shows where it stands higher than the ground there, whatever ground that is. Its reader (ground/laid_by.wgsl) gives `onRead(uv, layer, dx, dy)` and
// `onAt(uv, layer, lod)`: tone, height (over a half: the piece's; under it, how far outside its outline), slopes; two sheets, broken ones and worn ones; and
// `onWhere_(p)`: where a place is on the globe.

// Three grids, askew of each other so that their pieces lie over one another: how wide their cells are, m, and how each is turned. A cell has one piece or none,
// its middle anywhere in it (kept wholly inside, they stood in rows: the owner saw the grid, 2026-12-24), none wider than it: the four cells nearest a place
// have all that reach it.
// (By a choice, never read by a number: a table in a program is slow to compile, and refused.)
const ON_CELL_: vec3f = vec3f(0.36, 0.17, 0.072);
fn onWide_(k: i32) -> f32 { return select(select(0.36, 0.17, k == 1), 0.072, k == 2); }
fn onTurned_(k: i32) -> f32 { return select(select(0.35, 1.31, k == 1), 2.53, k == 2); }
// The highest any stands out of the ground, m: the ground's own relief is cut down from the surface feet stand on, and goes deeper by as much.
const ON_TOP_: f32 = 0.04;
// What the slopes of a sheet are of: its heights, so much of its side (a ground's: 0.012).
const ON_RELIEF_: f32 = 0.16;
// The way the wind blows, that of the sand's ripples.
const ON_WIND_: vec2f = vec2f(0.110, 0.994);
// By the ground they lie in (groundPaint's kinds): how far that ground rises against them, m (under 0: a ring of thaw); how dark it is at their foot; how high
// its own colour is washed over them, m; how much of it lies on their flat tops; how long a tail the wind leaves behind them. (Chosen, never a
// table: one more would move all of the game's in their block, ascended/src/textures/cut.rs.)
struct Lies_ {
  bank: f32,
  foot: f32,
  wash: f32,
  dust: f32,
  tail: f32,
}
fn onLies_(kind: i32) -> Lies_ {
  switch (kind) {
    case 0: { return Lies_(0.004, 0.5, 0.006, 0.1, 0.0); }
    case 1: { return Lies_(0.003, 0.5, 0.013, 0.3, 0.0); }
    case 2: { return Lies_(0.004, 0.45, 0.01, 0.2, 0.0); }
    case 3: { return Lies_(0.0, 0.35, 0.0, 0.0, 0.0); }
    case 4: { return Lies_(0.0, 0.45, 0.003, 0.05, 0.0); }
    case 5: { return Lies_(-0.005, 0.25, 0.01, 0.75, 0.5); }
    case 6: { return Lies_(0.0025, 0.2, 0.009, 0.3, 1.0); }
    case 7: { return Lies_(0.004, 0.45, 0.012, 0.2, 0.0); }
    case 8: { return Lies_(0.002, 0.45, 0.006, 0.1, 0.0); }
    case 9: { return Lies_(0.002, 0.4, 0.01, 0.25, 0.0); }
    case 11, 12, 13: { return Lies_(0.0, 0.35, 0.0, 0.05, 0.0); }
    default: { return Lies_(0.003, 0.5, 0.016, 0.2, 0.0); }
  }
}

fn onTwo_(h: u32) -> vec2f { return vec2f(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0; }

// How many there are of each size, large, middle and small, of the cells of its grid: so many anywhere, and so many as they gather (of the mean of
// `gathered_`, clusters.wgsl).
struct Much_ {
  even: vec3f,
  gathers: vec3f,
  // How many of them are worn round, 0 to 1 (under 0: the middle and small ones).
  worn: f32,
  // How high the tops of its sheets' pieces come, of the tallest a sheet can hold: a slab's a third of the way.
  rise: f32,
  // How many of the last of them, as they thin out, sink into the ground on the way: where their number changes across a piece, it goes under there, never cut.
  soft: f32,
}
// Of its world's stone, or the one asked for: measured on the sheets of the six (2026-12-24: 0.38 for slate to 0.80 for quartz, a fifth more or less from piece to
// piece). Taken as 1, slabs lay whole under the soil they were to stand out of.
fn onRise_() -> f32 { return 0.22 + 0.75 * itsStone_().tall; }
// How far each size is lost in a pixel so wide, 0 to 1.
fn onLost_(px: f32) -> vec3f { return smoothstep(0.07 * ON_CELL_, 0.3 * ON_CELL_, vec3f(px)); }
// The piece of a cell of grid `k`: whether there is one; its middle, in the grid's metres; how wide its square is, how tall it is, how high its top stands over
// the ground's mean, m; its turn; which of the sixteen, on which sheet; a shade of its own, 0 to 1. `deep`: how much deeper the ground lies over them, m.
struct Piece_ {
  there: bool,
  mid: vec2f,
  wide: f32,
  tall: f32,
  stand: f32,
  turn: f32,
  which: i32,
  sheet: i32,
  shade: f32,
  // Its cell's chance, 0 to 1: there where fewer than the cells' share have a lower one; how high its top comes over its foot, m. (`settled_`.)
  luck: f32,
  its: f32,
}
// `by`: the place it is read for, in the grid's metres; none where that is further from its middle than `reach` of its width. As it stands in the thick of a group: whether
// it is there, and how far it sinks, is `settled_`'s to say. (Apart, for the groups are the dearest thing asked of a stone, and most are not seen where they are read.)
fn pieceIn_(cell: vec2i, k: i32, much: Much_, deep: f32, by: vec2f, reach: f32) -> Piece_ {
  var o: Piece_ = Piece_(false, vec2f(0.0), 1.0, 0.0, -1.0, 0.0, 0, 0, 0.0, 0.0, 0.0);
  let even: f32 = much.even[k];
  let gathers: f32 = much.gathers[k];
  let c: vec2u = vec2u(cell + 1048576);
  let one: vec2f = onTwo_(gMixed(vec3u(c, u32(311 + k))));
  let most: f32 = select(GROUP_PEAK_.x, 0.5 * (GROUP_PEAK_.x + GROUP_PEAK_.y), k == 0);
  if (one.x >= even + gathers * most) {
    return o;
  }
  let size: f32 = onWide_(k);
  let two: vec2f = onTwo_(gMixed(vec3u(c, u32(321 + k))));
  // (Few large, many small.)
  o.wide = size * mix(0.38, 1.0, pow(one.y, 1.6));
  o.mid = (vec2f(cell) + two) * size;
  if (length(by - o.mid) > reach * o.wide) {
    return o;
  }
  let own: u32 = gMixed(vec3u(c, u32(331 + k)));
  let more: vec2f = onTwo_(gMixed(vec3u(c, u32(341 + k))));
  o.there = true;
  o.luck = one.x;
  o.turn = 6.28318530718 * f32(own & 0xfffu) / 4096.0;
  o.which = i32((own >> 12u) & 15u);
  // (How worn it is changes from place to place: where it would change sheet it is sunk away, or it was cut across, half of each.)
  let own_: f32 = 0.04 + 0.92 * f32(own >> 24u) / 255.0;
  o.sheet = select(select(0, 1, own_ < much.worn), select(1, 0, k == 0), much.worn < 0.0);
  o.shade = f32((own >> 16u) & 0xffu) / 255.0;
  o.tall = 0.68 * o.wide * mix(0.35, 0.65, more.x);
  // (Most sit on it, some sunk to their shoulders, one in twenty all but under. By a spread that left most of them low, a fifth of their outlines was seen,
  // measured on six stones and four soils: a stony field had next to none.)
  let its: f32 = o.tall * much.rise;
  o.its = its;
  o.stand = min(ON_TOP_ - 0.12 * o.tall, 0.9 * its) * mix(-0.05, 1.0, pow(more.y, 0.45)) - deep
    - 1.2 * its * (1.0 - smoothstep(0.0, 0.03, abs(own_ - much.worn)));
  return o;
}
// The same as its place has it: in groups, by the rule the solid stones go by, bare ground between; sunk where it is one of the last there.
fn settled_(o_in: Piece_, k: i32, much: Much_) -> Piece_ {
  var o: Piece_ = o_in;
  if (!o.there) {
    return o;
  }
  var chance: f32 = much.even[k];
  if (much.gathers[k] > 0.0) {
    let many: vec2f = gathered_(onWhere_(onSpun_(-onTurned_(k)) * o.mid)).many;
    chance += much.gathers[k] * select(many.x, 0.5 * (many.x + many.y), k == 0);
  }
  o.there = o.luck < chance;
  o.stand -= o.its * (1.0 - smoothstep(0.0, 1.0, (chance - o.luck) / max(much.soft * chance, 1e-6)));
  return o;
}
// A piece as a place reads it, that of the `i`th of the four cells nearest: where on its sheet, whether it reaches there (its sheet's square is read in a
// round: however it is turned, it is no wider than its cell). Not settled yet.
struct OnSheet_ {
  piece: Piece_,
  uv: vec2f,
  spun: mat2x2f,
  here: bool,
}
fn onSheet_(p: vec2f, k: i32, i: i32, much: Much_, deep: f32) -> OnSheet_ {
  let g: vec2f = onSpun_(onTurned_(k)) * p;
  let q: Piece_ = pieceIn_(vec2i(floor(g / onWide_(k) - 0.5)) + vec2i(i & 1, i >> 1u), k, much, deep, g, 0.49);
  let spun: mat2x2f = onSpun_(q.turn);
  let at: vec2f = spun * (g - q.mid) / q.wide;
  return OnSheet_(q, (vec2f(f32(q.which & 3), f32(q.which >> 2u)) + 0.5 + at) * 0.25, spun * onSpun_(onTurned_(k)), q.there);
}
// How high a piece stands there over the ground's mean, m, by its sheet's height (`rise`: how high its tops come there); how near the place is to it, 1 at its foot, 0 some way off.
fn onHigh_(o: Piece_, h: f32, rise: f32) -> f32 { return o.stand - o.tall * (rise - 2.0 * max(h - 0.5, 0.0) + 4.0 * max(0.5 - h, 0.0)); }
// (Told from where it leaves the ground, not from its outline, which may lie deep under it; little of it round a low one, whose ground is washed over it: it
// would be a ring drawn round nothing. `level`: how high the ground is there, m.)
fn onNear_(o: Piece_, h: f32, rise: f32, level: f32) -> f32 {
  return (1.0 - smoothstep(0.0, 0.002 + 0.4 * o.tall, level - onHigh_(o, h, rise))) * smoothstep(0.003, 0.018, o.stand - level);
}
// What the wind leaves behind the larger ones: a low tail, m. (No longer than a cell, so that the four cells nearest half its length upwind have all that reach a
// place: asked of nine, with a hollow scooped before them, it cost two to three times the stones.)
fn onTails_(p: vec2f, kind: i32, much: Much_, deep: f32) -> f32 {
  let tail: f32 = onLies_(kind).tail;
  if (tail <= 0.0) {
    return 0.0;
  }
  var high: f32 = 0.0;
  for (var n: i32 = 0; n < 8; n++) {
    let k: i32 = n / 4;
    let g: vec2f = onSpun_(onTurned_(k)) * p;
    let wind: vec2f = onSpun_(onTurned_(k)) * ON_WIND_;
    let cell: vec2i = vec2i(floor(g / onWide_(k) - 0.42 * wind - 0.5)) + vec2i(n & 1, (n >> 1u) & 1);
    var q: Piece_ = pieceIn_(cell, k, much, deep, g, 1.45);
    if (!q.there || q.stand <= 0.0) {
      continue;
    }
    q = settled_(q, k, much);
    if (!q.there || q.stand <= 0.0) {
      continue;
    }
    let r: f32 = 0.3 * q.wide;
    let off: vec2f = (g - q.mid) / r;
    let along: f32 = dot(off, wind);
    let across: f32 = off.x * wind.y - off.y * wind.x;
    let s: f32 = clamp(along * r / min(1.35 * q.wide, 0.9 * onWide_(k)), 0.0, 1.0);
    let w: f32 = across / (1.05 - 0.7 * s);
    high = max(high, 0.6 * q.stand * (1.0 - s) * (1.0 - s * s) * exp(-1.9 * w * w) * smoothstep(-0.8, 0.4, along));
  }
  return tail * high;
}

// The ground with what lies in it: how high, m, over the ground's mean; `own` the ground's own height there, 0 to 1, `sole` how deep it is, m.
fn onGround(p: vec2f, kind: i32, own: f32, sole: f32, much: Much_, deep: f32, px: f32) -> f32 {
  var bare: f32 = 0.0;
  var high: f32 = -1.0;
  for (var n: i32 = 0; n < 12; n++) {
    let k: i32 = n / 4;
    let o: OnSheet_ = onSheet_(p, k, n & 3, much, deep);
    if (!o.here) {
      continue;
    }
    let h: f32 = onAt(o.uv, o.piece.sheet, clamp(log2(px * 128.0 / o.piece.wide), 0.0, 4.0)).y;
    if (onHigh_(o.piece, h, much.rise) <= high && onNear_(o.piece, h, much.rise, sole * (own - 0.5)) <= bare) {
      continue;
    }
    let q: Piece_ = settled_(o.piece, k, much);
    if (!q.there) {
      continue;
    }
    high = max(high, onHigh_(q, h, much.rise));
    bare = max(bare, onNear_(q, h, much.rise, sole * (own - 0.5)));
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
  // How high the highest stands there over the ground's mean (under -0.5: none does), how far the ground rises against it; m.
  high: f32,
  bank: f32,
}
fn onSeen(p: vec2f, dx: vec2f, dy: vec2f, kind: i32, own: f32, sole: f32, much: Much_, deep: f32, px: f32) -> On_ {
  var seen: On_ = On_(0.0, 1.0, vec3f(1.0), vec2f(0.0), 0.0, 0.0, 0.0, -1.0, 0.0);
  // (Each size goes into its mean as it is lost, and under the ground: one half lost over a larger one was a hole in it.)
  let left: vec3f = 1.0 - onLost_(px);
  var there: f32 = 0.0;
  var near: f32 = 0.0;
  var high: f32 = -1.0;
  for (var n: i32 = 0; n < 12; n++) {
    let k: i32 = n / 4;
    if (left[k] <= 0.0) {
      continue;
    }
    let o: OnSheet_ = onSheet_(p, k, n & 3, much, deep);
    if (!o.here) {
      continue;
    }
    var q: Piece_ = o.piece;
    let by: f32 = 0.25 / q.wide;
    let t: vec4f = onRead(o.uv, q.sheet, o.spun * dx * by, o.spun * dy * by);
    // (Where it would show no more than those before it, even standing as high as it may, its group is not asked.)
    if (left[k] * onNear_(q, t.y, much.rise, sole * (own - 0.5)) <= near && (t.y <= 0.5 || onHigh_(q, t.y, much.rise) - (1.0 - left[k]) * q.tall <= high)) {
      continue;
    }
    q = settled_(q, k, much);
    if (!q.there) {
      continue;
    }
    near = max(near, left[k] * onNear_(q, t.y, much.rise, sole * (own - 0.5)));
    let h: f32 = onHigh_(q, t.y, much.rise) - (1.0 - left[k]) * q.tall;
    if (h > high && t.y > 0.5) {
      high = h;
      there = left[k];
      seen.lean = transpose(o.spun) * (2.0 * t.zw - 1.0) * (0.5 * q.tall / (ON_RELIEF_ * q.wide));
      // (Its own shade; one in ten or so of another stone.)
      seen.tone = (1.0 + 1.3 * (t.x - 0.5)) * (0.84 + 0.46 * q.shade);
      seen.tint = select(select(vec3f(1.0), vec3f(1.14, 0.98, 0.82), q.shade > 0.9), vec3f(0.92, 0.98, 1.08), q.shade < 0.12);
    }
  }
  let lies: Lies_ = onLies_(kind);
  seen.high = high;
  seen.bank = lies.bank * near;
  if (left.y > 0.0) {
    seen.bank += left.y * onTails_(p, kind, much, deep);
  }
  let bare: f32 = sole * (own - 0.5) + seen.bank;
  // (Soft over two pixels, and never harder than a thin edge of soil.)
  let over: f32 = high - bare;
  let soft: f32 = max(0.0016, 0.5 * px);
  seen.cover = there * smoothstep(-0.3 * soft, soft, over);
  seen.foot = lies.foot * near * near * (1.0 - smoothstep(0.004, 0.03, -over) * 0.4);
  // (None of any seen there: nothing more to tell but on snow, which they show through.)
  if (seen.cover <= 0.0 && kind != 5) {
    return seen;
  }
  let lie: f32 = 0.55 * onDrift_(p / 0.06, 93u) + 0.45 * onDrift_(p / 0.018, 94u) - 0.5;
  // (Through a few millimetres of snow; soil and sand hide all that is under them.)
  seen.through = select(0.0, 0.25 * smoothstep(-0.004, 0.0, over + 0.003 * lie), kind == 5);
  // (Darker towards its foot, where the ground and its neighbours stand round it: by its sun's side alone a low round one was a flat pale disc.)
  // (Less on what is pale, which lights them from below: a dark line was drawn round each on sand.)
  seen.tone *= mix(1.0 - 0.76 * lies.foot, 1.0, smoothstep(0.0, 0.022, over));
  // (The ground's own colour over its lower part, ragged; and on what is flat of its top. A ragged line, never a fade: over all of a low one's sides it was a
  // blur round a disc, 2026-12-24.)
  let wash: f32 = lies.wash;
  let torn: f32 = lie + 0.5 * (onDrift_(p / 0.007, 97u) - 0.5) * (1.0 - smoothstep(0.004, 0.01, px));
  let flat_: f32 = 1.0 - smoothstep(0.2, 0.9, length(seen.lean));
  // (Never whole on a top but snow: with its sides alone showing, a flat stone on sand was a dark ring, 2026-12-24.)
  let low: f32 = 0.85 * (1.0 - smoothstep(0.3 * wash, max(0.55 * wash, 1e-4), over + 0.7 * wash * torn)) * step(1e-5, wash);
  seen.dust = max(low, select(0.45, 1.0, kind == 5) * smoothstep(0.35, 0.6, lies.dust * flat_ + 0.7 * lie * step(0.01, lies.dust)));
  // (What snow covers is as high as the snow: told as it lies under it, its outline was a thin line that curled about on a white plain, 2026-12-24.)
  if (kind == 5) {
    seen.high = mix(high, min(high, bare), seen.dust);
  }
  return seen;
}
