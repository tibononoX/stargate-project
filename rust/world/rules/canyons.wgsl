//! uses: hash, made/blocks, made/inputs, made/pieces, made/rivers, overBeds, sheet, steps, sums, world

// A canyon's walls (rust-plan/20-the-ground, part 41, C3). A river that runs dry land deep cuts down through beds of rock laid one on another: a hard one stands as a wall, what
// falls from it lies on the softer one under it in a slope, and the next wall begins at that slope's foot. The map tells which river does and how deep (tile.wgsl), but its cells are
// half a km wide, four times a step: its canyons were smooth bowls. Here each of the land's own points finds its bed by how high it stands, so that a wall runs level on both sides of
// the river, turns with its bends, and goes back into each side stream's notch.

// How thick a pair of beds is, m; how much of that its slope of fallen stones takes of the land's own rise, and how much of it that slope rises; how high its wall stands to.
const CANYON_BED_: f32 = 96.0;
const CANYON_SLOPE_: vec2f = vec2f(0.62, 0.36);
const CANYON_WALL_: f32 = 0.92;
// How much of that rise the wall itself takes: what is left lies as a ledge on its top.
const CANYON_FACE_: f32 = 0.045;

// How much of a canyon a place lies in, 0 to 1, as the map's squares read last have it.
var<private> canyon_: f32 = 0.0;
// How fast its map climbs there, rise over run, by the four of its cells it is read between.
var<private> canyonClimbs_: f32 = 0.0;
fn canyonThere_() {
  canyon_ = 0.0;
  canyonClimbs_ = 0.0;
  if (read_ < 0) {
    return;
  }
  let z: i32 = read_ + RUNS_KIND * 128;
  let a: vec4f = vec4f(fetch_u_tiles(vec3i(readAt_, z), 0).w, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), z), 0).w, fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), z), 0).w, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), z), 0).w);
  let b: vec2f = mix(a.xz, a.yw, readIn_.x);
  canyon_ = smoothstep(0.1, 0.5, mix(b.x, b.y, readIn_.y));
  if (canyon_ > 0.0) {
    let h: vec4f = vec4f(fetch_u_tiles(vec3i(readAt_, read_), 0).x, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), read_), 0).x, fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), read_), 0).x, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), read_), 0).x);
    canyonClimbs_ = length(vec2f(mix(h.y - h.x, h.w - h.z, readIn_.y), mix(h.z - h.x, h.w - h.y, readIn_.x))) / readCell_;
  }
}

// How much of a canyon's side it is: none of the level land round it, however near its river.
fn canyonSide_() -> f32 {
  return canyon_ * smoothstep(0.04, 0.10, length(uphill_));
}

// How far the i-th river's banks bring a place's ground down, m (none: 0 or less), and how fast it climbs there by them (made/rivers.wgsl `banksAt`, which `high` and `from_` are as of).
fn canyonBank_(w: Water_, i: i32, high: f32, from_: f32) -> vec2f {
  let held: f32 = heldBy_(i);
  if (held <= 0.0) {
    return vec2f(0.0, canyonClimbs_);
  }
  let r: vec4f = w.r[i];
  let off: f32 = abs(r.x) - bedOf(r.y, w.threads[i]) - bankOf(r.y) / 0.35;
  let down: f32 = max(high + from_ - r.z, 0.0);
  let wide: f32 = max(max(450.0, 2.0 * r.y), min(min(1900.0, reaches_()), 1.3 * down));
  let t: f32 = clamp(off / wide, 0.0, 1.0);
  let still: f32 = t * t * (3.0 - 2.0 * t);
  return vec2f(held * (1.0 - still) * down, mix(canyonClimbs_, canyonClimbs_ * still + 6.0 * t * (1.0 - t) * down / wide, held));
}
// How fast its ground climbs there without its relief: its map's own, and how its rivers' banks bring that down to their lines.
// (By the banks that bring it lowest, whose it is, over into the next within some metres of height. By the steepest of them all, a river that shaped nothing there still counted, and where
// it came into reach a wall's line and its width leapt: a plumb step of sand in the middle of a cliff, 2026-12-30.)
fn canyonClimb_(w: Water_, high: f32, from_: f32) -> f32 {
  var most: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    most = max(most, canyonBank_(w, i, high, from_).x);
  }
  var by: f32 = 1.0 - smoothstep(0.0, 20.0, most);
  var climbs: f32 = by * canyonClimbs_;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let one: vec2f = canyonBank_(w, i, high, from_);
    let its: f32 = step(1e-3, one.x) * (1.0 - smoothstep(0.0, 20.0, most - one.x));
    climbs += its * one.y;
    by += its;
  }
  return climbs / max(by, 1e-3);
}

// Where the k-th pair of beds begins, in their thickness.
fn canyonBed_(k: f32) -> f32 {
  return k + 0.5 * (one3(vec3i(i32(k), 41, 7), 7301) - 0.5);
}

// How much of a place is its wall or what fell from it, as canyonWalls_ last had it: x, both, 0 to 1; y, WALL_TOLD_ of x on the wall, FELL_TOLD_ of it on the fallen stones. Told so
// with its forms (made/pieces.wgsl), and read by rockWalls.wgsl `rockForm_`: by how steep each triangle of the land is alone, sand and grass ran up its walls in teeth.
var<private> canyonTold_: vec2f = vec2f(0.0);

// How far out of its wall's line the slab of rock a place is in stands, -0.5 to 0.5: cells some 16 m wide, each turned its own way.
fn canyonSlab_(p: vec2f) -> f32 {
  let g: vec2f = p * (64.0 / SHEET_) - 0.5;
  let o: vec2f = floor(g);
  let c: vec2i = sheetCell_.xy * 64 + vec2i(o);
  // (Each into the next over two of the land's points: an edge between them, up to 8 m deep, was a blade of rock one point wide.)
  var all: f32 = 0.0;
  var out_: f32 = 0.0;
  for (var k: i32 = 0; k < 4; k++) {
    let by: vec2i = vec2i(k & 1, k >> 1u);
    let one: vec4f = sheetFour_(c + by, 7307);
    let q: vec2f = g - o - vec2f(by) - 0.7 * (one.xy - 0.5);
    let t: f32 = 1.2 * (one.z - 0.5);
    let far: f32 = max(abs(q.x + t * q.y), abs(q.y - t * q.x)) + 0.2 * one.x;
    let own: f32 = exp2_(-7.0 * far);
    all += own;
    out_ += own * (one.w - 0.5 + 0.35 * dot(q, one.zy - 0.5));
  }
  return out_ / all;
}

// How its walls turn there, and 6 m on either way, by a noise of so many turns (`n`) a sheet.
// (On gentle ground by one of twice the size: so much turn cuts lone hills off it, and by the small one those were cones, too narrow for a top; by the large one they are mesas.)
fn canyonTurns_(p: vec2f, n: i32, some: bool) -> vec3f {
  if (!some) {
    return vec3f(0.5);
  }
  return vec3f(sheetSoft_(p, n, 7302).x, sheetSoft_(p + vec2f(6.0, 0.0), n, 7302).x, sheetSoft_(p + vec2f(0.0, 6.0), n, 7302).x);
}

// What a place's walls are worked out from, whatever its land's points are apart: how high it stands in its pair of beds (u, 0 to 1), how thick that is (m) and how hard its wall; a
// metre along the slope, in that height; how high it is over its river's line, m; how much of a canyon's side it is; its bays, its turns (there, and 6 m on either way), its slab, its lip.
struct CanyonAt_ { u: f32, tall: f32, one: f32, over: f32, side: f32, bay: f32, turns: vec3f, stands: f32, torn: f32 }

// What its walls add to a place's height, m: `high` over its sea without its relief (m) and how fast that climbs, `over` its river's line (m), on a piece with points so far apart (px, m);
// q: the place on the planet, d: the way up.
// (Its line and its width by its ground without its relief, which climbs evenly and as fast as is told: by the ground with every bump on it a wall came out two to three times thinner than
// it was asked and turned within a point, a saw from the air and in folds from its foot, 2026-12-29. Its relief lies over it as it is.)
fn canyonWalls_(q: vec3f, d: vec3f, high: f32, climbs: f32, over: f32, px: f32) -> f32 {
  let side: f32 = canyonSide_() * smoothstep(4.0, 34.0, over);
  canyonTold_ = vec2f(0.0);
  if (side * (1.0 - lost(px, 90.0)) <= 0.0) {
    return 0.0;
  }
  let p: vec2f = sheetAt_(q, d);
  let x: f32 = high / CANYON_BED_;
  var k: f32 = floor(x);
  if (x < canyonBed_(k)) {
    k -= 1.0;
  } else if (x >= canyonBed_(k + 1.0)) {
    k += 1.0;
  }
  let from_: f32 = canyonBed_(k);
  let thick: f32 = canyonBed_(k + 1.0) - from_;
  let hard: f32 = mix(0.72, 1.0, one3(vec3i(i32(k), 43, 7), 7304));
  let gentle: f32 = 1.0 - smoothstep(0.25, 0.5, 1.2 * climbs);
  let turns: vec3f = mix(canyonTurns_(p, 17, gentle < 1.0), canyonTurns_(p, 9, gentle > 0.0), gentle);
  // (Great slabs side by side, each its own way out: flat faces and sharp corners, where a soft noise alone made round towers.)
  let c: CanyonAt_ = CanyonAt_((x - from_) / thick, hard * thick * CANYON_BED_, max(1.2 * climbs, 0.15) / (thick * CANYON_BED_), over, side, smoothstep(0.36, 0.76, sheetSoft_(p, 27, 7306).x), turns, canyonSlab_(p), smoothstep(0.42, 0.85, sheetSoft_(p, 61, 7305).x));
  let high_: f32 = canyonShape_(c, px);
  // (What it is told as is kept at twice as many points as its land's triangles have, each made as for land half as far apart, pass_maker.wgsl: but it is those triangles it is laid on,
  // whose wall is the wider, its lip farther in. Told as for the finer land, the top of every wall seen from afar was sand, which ran down its face in teeth, 2026-12-29.)
  if (2.0 * px > apart_(0.0)) {
    canyonShape_(c, 2.0 * px);
  }
  return high_;
}

// The same, m, on land with points so far apart; and how much of it is a wall or fallen stones (`canyonTold_`).
fn canyonShape_(c: CanyonAt_, px: f32) -> f32 {
  let u: f32 = c.u;
  let much: f32 = c.side * (1.0 - lost(px, 90.0));
  // (Bays and buttresses, a house's to a tower's size; none where one pair gives way to the next. A bay is a gully the falling stones have cut: what fell lies under it.)
  // (Each gone to its mean before the land's points are too far apart to follow it: past that each point stood out or back by chance, and the wall was a row of spikes and lone cones.)
  let mid: f32 = 4.0 * u * (1.0 - u);
  let apart: f32 = apart_(px);
  let turned: f32 = 1.0 - lost(apart, 30.0);
  let near_: f32 = 1.0 - lost(apart, 7.0);
  let bay: f32 = mix(0.35, c.bay, 1.0 - lost(apart, 18.0));
  let turn_: f32 = mix(0.5, c.turns.x, turned);
  let turns: f32 = 0.24 * (turn_ - 0.5);
  // (A metre out from its wall in that height too: more where it turns fast. By the slope alone a heap stood three times as steep as loose stones lie, and was taken for rock.)
  let by_: vec2f = 0.24 * mid * (mix(vec2f(0.5), c.turns.yz, turned) - turn_) / 6.0;
  let out_: f32 = length(vec3f(by_, c.one));
  let slab: f32 = 8.0 * c.stands * near_;
  let at: f32 = u + mid * turns + min(1.0, 1.5 * mid) * c.one * (slab - 6.0 * bay);
  // (Never too few of the land's points across: lattice.wgsl `WALL_POINTS_`. So wide from far off, it begins lower on its slope.)
  let face: f32 = min(max(CANYON_FACE_, WALL_POINTS_ * apart * out_), 0.8);
  // (Its lip in pieces, some sunk, some gone, and let down over a bay: never one height for long.)
  let broken: f32 = near_ * (0.08 * c.torn + 0.05 * bay);
  let foot: f32 = min(CANYON_SLOPE_.x, 0.96 - face);
  let low_: f32 = CANYON_SLOPE_.y * foot / CANYON_SLOPE_.x;
  let rise: f32 = smoothstep(0.0, 1.0, (at - foot) / face);
  let below: f32 = min(at / foot, 1.0);
  let above: f32 = clamp((at - foot - face) / (1.0 - foot - face), 0.0, 1.0);
  let lip: f32 = CANYON_WALL_ - broken;
  let tall: f32 = c.tall;
  let wall: f32 = (lip - low_) * rise;
  // (The heap under a bay: a third of the wall high against it, as steep as loose stones lie, thinning out down the slope.)
  // (And a low one all along its foot: bare, the grass met the rock in a row of teeth.)
  let most: f32 = max(0.32 * bay * (lip - low_) * tall, 3.4 + 3.0 * c.stands) * (1.0 - lost(px, 30.0));
  let run: f32 = (foot - at) / out_;
  let e: f32 = clamp(1.0 - 0.36 * max(run, 0.0) / max(most, 0.01), 0.0, 1.0);
  // (On up against the wall: with a level top it was a ledge of grass half-way up.)
  let heap: f32 = most * e * sqrt(sqrt(e)) + smoothstep(1.5, 4.0, most) * 0.5 * clamp(-run, 0.0, 6.0);
  // (The wall's share goes out over some of the land's points on either side, so that its edge lies on the level ground past its lip: on its face it was a row of notches. Which of the
  // two it is by how high the land stands over the heap, nought all over the heap: so its top keeps one height, where a line on the map ran up and down so steep a face in spikes.)
  let on_: f32 = (at - foot) / face;
  // (Both go out evenly over four of the land's points, and end where three quarters of them are left, rockWalls.wgsl `rockForm_`: a point past its lip.)
  let edge: f32 = 4.0 * apart * out_ / face;
  // (And all of it wherever the wall stands steeper than some 40 degrees as the finest land has it, none under some 28: by how much of a canyon it is alone, a lower wall was told three
  // quarters of it all along, the very line it ends at, and each point fell on one side or the other by chance: teeth again, and lone dark scraps past its end.)
  let held: f32 = smoothstep(0.55, 1.1, much * tall * (lip - low_) * out_ / max(CANYON_FACE_, WALL_POINTS_ * apart_(0.0) * out_));
  // (And over its top into the next pair of beds: on steep ground a wall fills the whole of its pair, with no room past its lip for its share to go out in, and the rock ended where the
  // next begins, at whichever point came first.)
  let past: f32 = held * clamp(0.95 - 0.25 * (u + max(1.0 - foot - face, 0.0)) / (apart * out_), 0.0, 1.0);
  let stone: f32 = max(held * clamp(0.95 + min(on_, 1.0 - on_) / edge, 0.0, 1.0), past);
  let heaped: f32 = held * smoothstep(0.8, 1.8, most) * clamp(0.7 + (most - 0.36 * max(run, 0.0)) / (1.44 * apart), 0.0, 1.0) * clamp(1.0 - on_, 0.0, 1.0);
  // (In fifteenths, as it is kept, made/pieces.wgsl `formKept_`: a heap never rounded down to a wall, nor the least of a wall up to a heap.)
  let some: f32 = floor(15.0 * max(stone, heaped) + 0.5);
  let over_: f32 = wall * tall - heap;
  let less: f32 = max(15.0 * (FELL_TOLD_ - WALL_TOLD_) * max(clamp(over_ / 40.0, 0.0, 1.0), step(heaped + 0.01, past)), clamp(2.0 * over_, 0.0, 1.0));
  canyonTold_ = vec2f(some, max(-floor(0.01 - FELL_TOLD_ * some) - less * some / 15.0, 0.0)) / 15.0;
  let to: f32 = low_ * below * mix(0.55, 1.0, below) + max(wall, heap / tall) + (1.0 - lip) * above;
  return max(much * tall * (to - u), -0.6 * c.over);
}
