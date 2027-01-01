// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, kit, lattice, lined, made/blocks, made/crowns, made/globe, made/groundPaint, made/pieces, made/rivers, made/turf, meres, soils, sums, world

// Its way from the planet's middle (the gate's land's frame): what its map and the gate's country are read by.
var<private> v_way: vec3f;

// From the eye's point to this one's, where the land's own relief is read (relief.ts; u_cell and u_in the eye's).
var<private> v_q: vec3f;

var<private> v_out: vec3f;

var<private> v_color: vec3f;

var<private> v_rel: vec3f;

// Its depth, less how far turned into its parent: the debug view's tint.
var<private> v_depth: f32;

var<private> v_abk: vec3f;

var<private> v_along: vec3f;

// Its climate (pass 0): its warmth at the sea's level, °C, its rain, m a year; where it lies (relief.ts shapeFrom): a valley's floor, a ridge, a
// closed hollow's depth, m (to 64).
var<private> v_climate: vec2f;

var<private> v_shape: vec3f;

var<private> v_north: vec3f;

// How mountainous, how cut into hills and valleys, how high over its sea its map has it.
var<private> v_lie: vec3f;

// Turned as little as takes the way a to the way b.
fn carried(v: vec3f, a: vec3f, b: vec3f) -> vec3f {
  return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v);
}

// Its water where its slopes were read last (terrain.ts WATER_KEPT_GLSL): how deep it is, m (under 0: how high the ground stands over it), what a river covers of it, its salt, its gravel.
var<private> pieceWater_: vec4f = vec4f(-60.0, 0.0, 0.0, 0.0);

// A dry world's craters where its slopes were read last (terrain.ts CRATERS_KEPT_GLSL): how high they lie, m, how fresh they are; 0 elsewhere.
var<private> pieceCraters_: vec2f = vec2f(0.0);
// How low, how high the land there lies by its own forms, 0 to 1 each (forms.wgsl).
var<private> pieceForm_: vec2f = vec2f(0.0);

// Whether a river is near enough there for each pixel to draw it (riverPixels.ts).
var<private> riversBy_: bool = false;

// A place's water between points some of which are a glacier's ice: `raw`, all of them mixed, the ice's own "how far across" left out of their salt; `told`, what
// its ice tells (how bare, how far across) by how much of it there is, and that. Mixed with the wet ground beside it, whose water is told a few metres under it
// where the ice's is 60 and more, the ice was bare no farther than a step from its own point: white teeth all along it. So it stays told by its own points, less
// and less bare over the last quarter of the way to where it has none: told to its very end (0.08, glaciers.wgsl iceTold_'s least) where it is as dry as that, for the
// cold its ice keeps goes as far: untold, a line of snow a pixel wide ran along it (ticket 287).
fn besideIce_(raw: vec4f, told: vec3f) -> vec4f {
  let bare: f32 = smoothstep(0.0, 0.25, told.z) * (-60.0 - told.x / max(told.z, 1e-6));
  if (told.z <= 0.0 || raw.x >= -0.5 || (bare < 0.08 && raw.x >= -5.0)) {
    return raw;
  }
  return vec4f(-60.0 - max(bare, 0.08), 0.0, told.y / told.z, raw.w);
}
fn ofIce_(a: vec4f, by: f32) -> vec3f { return select(vec3f(0.0), by * vec3f(a.x, a.z, 1.0), a.x < -60.02); }
fn noSalt_(a: vec4f) -> vec4f { return vec4f(a.xy, select(a.z, 0.0, a.x < -60.02), a.w); }
// Of two places' waters, `k` of the second: a piece's and its parent's.
fn waterBetween_(a: vec4f, b: vec4f, k: f32) -> vec4f {
  return besideIce_(mix(noSalt_(a), noSalt_(b), k), ofIce_(a, 1.0 - k) + ofIce_(b, k));
}
// Whether a crack in the ice is near, by the points its slopes were read from (pieces.wgsl cutPacked_).
var<private> cutNear_: bool = false;
// Of a cell's four points, `w` the way across it.
fn waterIn_(by_: vec4u, w: vec2f) -> vec4f {
  let a: vec4f = waterFrom(by_.x);
  let b: vec4f = waterFrom(by_.y);
  let c: vec4f = waterFrom(by_.z);
  let d: vec4f = waterFrom(by_.w);
  if (!any((by_ >> vec4u(19u)) <= vec4u(ICE_PACKED_))) {
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
  }
  if (any((by_ & vec4u(CUT_BITS_)) != vec4u(0u))) {
    cutNear_ = cutNear_ || max(max(cutOf_(by_.x), cutOf_(by_.y)), max(cutOf_(by_.z), cutOf_(by_.w))) >= 0.0;
  }
  let raw: vec4f = mix(mix(noSalt_(a), noSalt_(b), w.x), mix(noSalt_(c), noSalt_(d), w.x), w.y);
  let v: vec2f = 1.0 - w;
  return besideIce_(raw, ofIce_(a, v.x * v.y) + ofIce_(b, w.x * v.y) + ofIce_(c, v.x * w.y) + ofIce_(d, w.x * w.y));
}
// How much deeper its water is from one pixel to the next, m: how soft its edge is drawn. None where a glacier's ice ends, told 60 m under it: its flank was wet there.
fn waterStep_() -> f32 {
  // (Kept by a name first: the slope of two bare numbers' choice is a double's to the card's compiler, which it has none of.)
  let iced: f32 = select(0.0, 1.0, pieceWater_.x < -60.02);
  return select(fwidth(pieceWater_.x), 0.0, fwidth(iced) > 0.0);
}

// The slopes of the face drawn there, as `slopesAt` tells a point's finest (its first two). `ab`: how its place on its piece's grid changes from a pixel to the next, across
// then down; `high`: how its height does, m; `cell`: how wide its grid's cells are, m.
fn faceSlopes_(ab: vec4f, high: vec2f, cell: f32) -> vec2f {
  let det: f32 = ab.x * ab.w - ab.y * ab.z;
  if (abs(det) < 1e-14) {
    return vec2f(0.0);
  }
  let up: vec2f = vec2f(high.x * ab.w - high.y * ab.y, high.y * ab.x - high.x * ab.z) / (det * cell);
  return vec2f(-up.x, up.y) / sqrt(1.0 + dot(up, up));
}
// The finest slopes there, `s`, or its drawn face's where that stands far steeper, on a glacier's ice: a crack's wall is narrower than the grid's cells, so that the triangles
// that hang down it do so over ground which lies level by its own points, and snow hung down them in white teeth. And its face's wherever that is a wall by itself: one hung from its
// lip by two points and to its foot by one had most of its lip's own level, and was a white panel.
// How much that face looks up, 1 level (ice's alone).
var<private> faceUp_: f32 = 1.0;
fn iceFaced_(s: vec2f, ab: vec4f, high: vec2f, cell: f32) -> vec2f {
  if (pieceWater_.x >= -60.02) {
    return s;
  }
  let face: vec2f = faceSlopes_(ab, high, cell);
  let up: f32 = sqrt(max(0.0, 1.0 - dot(face, face)));
  faceUp_ = up;
  let steeper: f32 = sqrt(max(0.0, 1.0 - dot(s, s))) - up;
  return mix(s, face, max(smoothstep(0.2, 0.5, steeper), smoothstep(0.02, 0.1, steeper) * (1.0 - smoothstep(0.62, 0.74, up))));
}

// How much of the pixel lies by points that are themselves told a wall of rock or what fell from one (canyons.wgsl), 0 to 1. `formSettled_`.
var<private> pieceRock_: f32 = 0.0;
// How much of it is bare rock underfoot (slabs.wgsl).
var<private> pieceSlab_: f32 = 0.0;
// And how much of it lies on a side it broke off at.
var<private> pieceBroken_: f32 = 0.0;
// How much of it is a shore's bare sand (shores.wgsl).
var<private> pieceShore_: f32 = 0.0;
// Whether a wall of rock, what fell from one or a badland's bare side is near a pixel: a point of its cell told low and high at once, as only they are, out to where they fade out
// (`canyonTold_`: never under two fifths as high as low; `sidesTold_`: as much of each). Where a desert's old dark ground turns into a stream's bed the two shares cross as they do at a
// wall's foot, but between two points, each told one alone (washes.wgsl): taken for a wall's its paint was stripped, a pale line along both sides of every bed (ticket 267). Given to the
// paint with what a pixel is told: `formedClimate_`.
var<private> pieceBoth_: f32 = 0.0;
fn bothPoint_(told: vec2f) -> f32 {
  let most: f32 = max(told.x, told.y);
  // (Bare rock underfoot is told by a mark of its own, which is both too: no wall.)
  return step(0.1, most) * step(0.38 * most, min(told.x, told.y)) * step(slabPoint_(told) + shorePoint_(told), 0.0);
}
fn rockPoint_(told: vec2f) -> f32 {
  return step(1.08, told.x + told.y) * step(0.13, told.x - told.y);
}
// (Between a point told a cut's low floor and the next its bare side, both of clay or of peat, a pixel is told as a wall of rock is, which neither of them is: a badland's rims and its
// gullies were drawn as jagged trails and beads of rock, even over snow, the owner, 2026-12-29. Its low share is let go of there, as far as none of its points is a wall's.)
fn formSettled_() {
  // (Let go of, never given: a place told high alone was told as low too, and every dry top was bare clay, 2026-12-30.)
  let low: f32 = min(pieceForm_.x, max(pieceForm_.y, 0.83 - pieceForm_.y));
  pieceForm_.x = mix(low, pieceForm_.x, smoothstep(0.0, 0.1, pieceRock_));
  // (Rock from the one to the other: no turf between a slab and the wall it breaks off at.)
  if (pieceSlab_ > 0.0 && pieceRock_ > 0.0) {
    let all_: f32 = min(1.0, pieceSlab_ + pieceRock_);
    if (pieceRock_ > pieceSlab_) {
      pieceForm_ = all_ * vec2f(1.0, clamp(pieceForm_.y / max(pieceForm_.x, 0.01), WALL_TOLD_, FELL_TOLD_));
      pieceSlab_ = 0.0;
    } else {
      pieceSlab_ = all_;
    }
  }
  if (pieceSlab_ > 0.0) {
    pieceForm_ = vec2f(0.0);
  }
}
// What a pixel of a piece that turns into its parent is told, `by` of the way: `a` by its own points, `b` by its parent's; how much of each is a wall of rock or what fell from one.
// (A wall's rock as far as either has it, the whole way but its ends: its shape is half-way between two walls, the parent's the wider, and by halves of both shares the strip that is one's
// alone was sand down a steep face, in teeth, 2026-12-29.)
fn formBetween_(a: vec2f, b: vec2f, rockA: f32, rockB: f32, by: f32) -> vec2f {
  let even: vec2f = mix(a, b, by);
  let some: f32 = max(a.x * (1.0 - smoothstep(0.7, 1.0, by)), b.x * smoothstep(0.0, 0.3, by));
  return mix(even, some * vec2f(1.0, even.y / max(even.x, 0.01)), smoothstep(0.0, 0.1, max(rockA, rockB)));
}

// A point's low and high, how much of a wall it is, how much of bare rock: one alone of the three.
fn slabApart_(told: vec2f) -> vec4f {
  let slab: f32 = slabPoint_(told);
  return vec4f(select(told, vec2f(0.0), slab + shorePoint_(told) > 0.0), rockPoint_(told), slab);
}
fn slopesAt(slot: i32, t: vec2f) -> vec4f {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let f: vec2f = clamp(t, vec2f(0.0), vec2f(64.0));
  let i: vec2i = min(vec2i(f), vec2i(63));
  let w: vec2f = f - vec2f(i);
  let a_: vec4u = fetch_u_slopes(base + i, 0);
  let b_: vec4u = fetch_u_slopes(base + i + vec2i(1, 0), 0);
  let c_: vec4u = fetch_u_slopes(base + i + vec2i(0, 1), 0);
  let e_: vec4u = fetch_u_slopes(base + i + vec2i(1, 1), 0);
  if (waterKept()) {
    var by_: vec4u = vec4u(a_.z, b_.z, c_.z, e_.z);
    if (any((by_ & vec4u(RIVER_NEAR_)) != vec4u(0u))) {
      riversBy_ = true;
    }
    by_ = vec4u(waterOfPoint_(by_.x), waterOfPoint_(by_.y), waterOfPoint_(by_.z), waterOfPoint_(by_.w));
    pieceWater_ = waterIn_(by_, w);
  } else if (cratersKept()) {
    pieceCraters_ = mix(mix(cratersFrom(a_.z), cratersFrom(b_.z), w.x), mix(cratersFrom(c_.z), cratersFrom(e_.z), w.x), w.y);
  }
  pieceForm_ = mix(mix(formFrom_(a_.y), formFrom_(b_.y), w.x), mix(formFrom_(c_.y), formFrom_(e_.y), w.x), w.y);
  pieceBoth_ = max(pieceBoth_, max(max(bothPoint_(formFrom_(a_.y)), bothPoint_(formFrom_(b_.y))), max(bothPoint_(formFrom_(c_.y)), bothPoint_(formFrom_(e_.y)))));
  // (A wall of rock and what fell from it, canyons.wgsl: by its triangles' own corners, every other point. By a point between, a heap was told half-way up a triangle that hangs down its
  // wall, and its top was a row of spikes.)
  pieceRock_ = 0.0;
  pieceSlab_ = 0.0;
  pieceShore_ = 0.0;
  if (pieceForm_.y > 0.05 && pieceForm_.x > 0.03 && pieceForm_.x < 1.9 * pieceForm_.y) {
    let s0: vec4f = slabApart_(formFrom_(a_.y));
    let s1: vec4f = slabApart_(formFrom_(b_.y));
    let s2: vec4f = slabApart_(formFrom_(c_.y));
    let s3: vec4f = slabApart_(formFrom_(e_.y));
    let shore: vec4f = vec4f(shorePoint_(formFrom_(a_.y)), shorePoint_(formFrom_(b_.y)), shorePoint_(formFrom_(c_.y)), shorePoint_(formFrom_(e_.y)));
    pieceShore_ = mix(mix(shore.x, shore.y, w.x), mix(shore.z, shore.w, w.x), w.y);
    if (s0.w + s1.w + s2.w + s3.w + pieceShore_ > 0.0) {
      let all: vec4f = mix(mix(s0, s1, w.x), mix(s2, s3, w.x), w.y);
      pieceForm_ = all.xy;
      pieceRock_ = all.z;
      pieceSlab_ = all.w;
    }
  }
  if (pieceSlab_ <= 0.0 && pieceShore_ <= 0.0 && pieceForm_.x - pieceForm_.y > 0.12 && pieceForm_.x + pieceForm_.y > 0.9) {
    let i2: vec2i = i / 2 * 2;
    let w2: vec2f = 0.5 * (f - vec2f(i2));
    let o: vec2i = base + i2;
    let p0: vec2f = formFrom_(fetch_u_slopes(o, 0).y);
    let p1: vec2f = formFrom_(fetch_u_slopes(o + vec2i(2, 0), 0).y);
    let p2: vec2f = formFrom_(fetch_u_slopes(o + vec2i(0, 2), 0).y);
    let p3: vec2f = formFrom_(fetch_u_slopes(o + vec2i(2, 2), 0).y);
    pieceForm_ = mix(mix(p0, p1, w2.x), mix(p2, p3, w2.x), w2.y);
    pieceRock_ = mix(mix(rockPoint_(p0), rockPoint_(p1), w2.x), mix(rockPoint_(p2), rockPoint_(p3), w2.x), w2.y);
  }
  let a: vec2u = a_.xy;
  let b: vec2u = b_.xy;
  let c: vec2u = c_.xy;
  let e: vec2u = e_.xy;
  return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));
}

// The same, kept in the last eight bits of its climate's two numbers, a millionth of them (made/pass_pack.wgsl): laid there, then read.
fn formedClimate_(climate: vec2f) -> vec2u {
  // (To a 127th each: the first's last bit says whether a wall is near, `pieceBoth_`; the second's, whether they tell how broken and how bare its rock is, slabs.wgsl, in place of how low and
  // how high it lies; as broken as can be, that it is a shore's sand, and how much of it.)
  let sand: bool = pieceShore_ > max(pieceSlab_, 0.004);
  let slab: bool = pieceSlab_ > 0.0 || sand;
  let told: vec2u = vec2u(clamp(select(select(pieceForm_, vec2f(min(pieceBroken_, 0.99), pieceSlab_), slab), vec2f(1.0, pieceShore_), sand), vec2f(0.0), vec2f(1.0)) * 127.0 + 0.5);
  return (bitcast<vec2u>(climate) & vec2u(0xffffff00u)) | (2u * told + vec2u(select(0u, 1u, pieceBoth_ > 0.5), select(0u, 1u, slab)));
}
fn formOf_(kept: vec2u) -> vec2f {
  pieceBoth_ = f32(kept.x & 1u);
  let told: vec2f = vec2f((kept >> vec2u(1u)) & vec2u(127u)) / 127.0;
  let slab: bool = (kept.y & 1u) == 1u;
  let sand: bool = slab && told.x > 0.996;
  pieceShore_ = select(0.0, told.y, sand);
  pieceSlab_ = select(0.0, told.y, slab && !sand);
  pieceBroken_ = select(0.0, told.x, slab && !sand);
  return select(told, vec2f(0.0), slab);
}

// How much lower than its ground a crack makes a piece's triangles there, m, by their corners (given.rs `triangles`); how deep it is so far along it, by the points between them.
fn cutOn_(slot: i32, ab: vec2f) -> vec3f {
  let f: vec2f = clamp(ab, vec2f(0.0), vec2f(32.0));
  let i: vec2i = min(vec2i(f), vec2i(31));
  let w: vec2f = f - vec2f(i);
  let at: vec2i = vec2i(slot % 32, slot / 32) * 65 + 2 * i;
  let one: vec2i = select(vec2i(0, 1), vec2i(1, 0), w.x > w.y);
  let a: f32 = max(0.0, cutOf_(fetch_u_slopes(at, 0).z));
  let b: f32 = max(0.0, cutOf_(fetch_u_slopes(at + 2 * one, 0).z));
  let c: f32 = max(0.0, cutOf_(fetch_u_slopes(at + 2, 0).z));
  let deep: f32 = max(cutOf_(fetch_u_slopes(at + 1, 0).z), max(cutOf_(fetch_u_slopes(at + one, 0).z), cutOf_(fetch_u_slopes(at + one + 1, 0).z)));
  return vec3f(a + max(w.x, w.y) * (b - a) + min(w.x, w.y) * (c - b), deep, max(a, max(b, c)));
}
// The same on a piece as it is drawn, as far as it has turned into its parent its parent's (slots, abk: v_slots, v_abk).
fn cutUnder_(slots: vec4i, abk: vec3f) -> vec3f {
  let own: vec3f = cutOn_(slots.x, abk.xy);
  if (slots.y < 0 || abk.z <= 0.0) {
    return own;
  }
  let of_: vec3f = cutOn_(slots.y, 0.5 * (vec2f(slots.zw) * 32.0 + abk.xy));
  return vec3f(mix(own.x, of_.x, abk.z), max(own.y, of_.y), max(own.z, of_.z));
}

// How deep the water is over a place of a piece (its points twice as fine as its mesh's), m, none under 0.
fn deepOn(slot: i32, t: vec2f) -> f32 { return max(waterOn_(slot, t), 0.0); }
fn waterOn_(slot: i32, t: vec2f) -> f32 {
  let kept: vec4f = pieceWater_;
  _ = slopesAt(slot, t);
  let deep: f32 = min(pieceWater_.x, DEEPEST_);
  pieceWater_ = kept;
  return deep;
}

// The same on a piece as it is drawn, as far as it has turned into its parent its parent's (slots, abk: v_slots, v_abk).
fn bedUnder(slot: i32, slots: vec4i, abk: vec3f) -> f32 {
  return max(waterUnder_(slot, slots, abk), 0.0);
}
// The same, under 0 where it is dry: how far under it its water's top would be.
fn waterUnder_(slot: i32, slots: vec4i, abk: vec3f) -> f32 {
  let own: f32 = waterOn_(slot, 2.0 * abk.xy);
  if (slots.y < 0 || abk.z <= 0.0) {
    return own;
  }
  return mix(own, waterOn_(slots.y, vec2f(slots.zw) * 32.0 + abk.xy), abk.z);
}

// A point's two rivers, the first at its place, the second beside it (riverPixels.ts secondAt), and its water's number, which has the rest of which they are.
fn riversAt(slot: i32, p: vec2i) -> vec3u {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let one: vec2u = fetch_u_slopes(base + 2 * p, 0).wz;
  return vec3u(one.x, fetch_u_slopes(base + select(vec2i(2 * (p.y % 32) + 1, select(3, 1, p.y < 32)), 2 * p + vec2i(1, 0), p.x < 32), 0).w, riverOfPoint_(one.y));
}

// How its two rivers run (flow.wgsl `runsPacked_`), beside them.
fn runsAt_(slot: i32, p: vec2i) -> u32 {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  return fetch_u_slopes(base + select(select(vec2i(2 * p.x + 1, 5), vec2i(1, 7), p.x == 32), 2 * p + vec2i(0, 1), p.y < 32), 0).w;
}

fn octOf(n_in: vec3f) -> u32 {
  var n = n_in;
  n /= abs(n.x) + abs(n.y) + abs(n.z);
  let e: vec2f = select((1.0 - abs(n.yx)) * vec2f(select(-1.0, 1.0, n.x >= 0.0), select(-1.0, 1.0, n.y >= 0.0)), n.xy, n.z >= 0.0);
  return pack2x16snorm(e);
}

// So packed, and in its last bit whether it is a ledge of a wall of rock (made/pass_pack.wgsl).
fn ledgeIn_(way: u32, is: bool) -> u32 { return (way & ~1u) | select(0u, 1u, is); }

// (Its footprint and its slopes' normal, G's.)
var<private> g_L: f32;

var<private> g_n: vec3f;

// (How its map has it: how mountainous, how cut, how high over its sea.)
var<private> g_lie: vec3f;

fn octTo(u: u32) -> vec3f {
  let e: vec2f = unpack2x16snorm(u);
  var n: vec3f = vec3f(e, 1.0 - abs(e.x) - abs(e.y));
  if (n.z < 0.0) {
    let t1_: vec2f = (1.0 - abs(e.yx)) * vec2f(select(-1.0, 1.0, e.x >= 0.0), select(-1.0, 1.0, e.y >= 0.0));
    n.x = t1_.x;
    n.y = t1_.y;
  }
  return normalize(n);
}

// Each cover's share of the spot, one float each (the card keeps them as it keeps any other, not as an array): cw0_ ice to cw9_ desert, COVERS' order.
var<private> cw0_: f32;

var<private> cw1_: f32;

var<private> cw2_: f32;

var<private> cw3_: f32;

var<private> cw4_: f32;

var<private> cw5_: f32;

var<private> cw6_: f32;

var<private> cw7_: f32;

var<private> cw8_: f32;

var<private> cw9_: f32;

var<private> cw10_: f32;

var<private> cw11_: f32;

var<private> cw12_: f32;

var<private> cw13_: f32;

var<private> cw14_: f32;

var<private> cw15_: f32;

var<private> cw16_: f32;

var<private> cw17_: f32;

var<private> cw18_: f32;

var<private> cw19_: f32;

var<private> cw20_: f32;

var<private> cw21_: f32;

var<private> cw22_: f32;

var<private> cw23_: f32;

var<private> cw24_: f32;

var<private> cw25_: f32;

var<private> cw26_: f32;

var<private> cw27_: f32;

var<private> cw28_: f32;

var<private> cw29_: f32;

var<private> cw30_: f32;

var<private> cw31_: f32;

// Its rolling uplands and lowlands over some tens of km, m (globe.ts midAt); over: how high over the sea the map has it there; px: a pixel there, m.
fn midAt(d: vec3f, px: f32, over: f32) -> f32 {
  var sum: f32 = 0.0;
  var k: f32 = world_.midK_;
  var a: f32 = 700.0;
  // (Its loops to so many + u_zero: kept loops, their bodies compiled once, lib/glProgram.ts ZERO_GLSL; copied out, the land's shader took a minute.)
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let gone: f32 = lost(px, world_.R_ / k);
    if (gone >= 1.0) {
      break;
    }
    sum += a * (same3(d * k + world_.midAt_, 60 + i) - 0.5) * (1.0 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}

fn shadowAt_sunMap2(q: vec3f, which: i32, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap2(vec3f(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) * texel, q.z - bias), which);
  }
  return sum;
}

fn shadowAt_sunMap3(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap3(vec3f(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) * texel, q.z - bias));
  }
  return sum;
}

fn one(i: vec2i, n: i32) -> f32 {
  return f32(mix_(i.x, i.y, n)) / 4294967296.0;
}

// How dense its rings are rho of its radii from its middle, and how bright the ringlet there is.
fn ringsAt(rho: f32) -> vec2f {
  if (rho < fr.u_rings.x || rho > fr.u_rings.y) {
    return vec2f(0.0, 1.0);
  }
  let x: f32 = (rho - fr.u_rings.x) / max(fr.u_rings.y - fr.u_rings.x, 1e-6);
  var o_: vec2f = vec2f(0.0, 1.0);
  for (var i: i32 = 0; i < 10; i++) {
    if (f32(i) >= fr.u_rings.z) {
      break;
    }
    let l: vec4f = fr.u_ringlets[i];
    let inside: f32 = smoothstep(l.x - 0.003, l.x + 0.003, x) * (1.0 - smoothstep(l.y - 0.003, l.y + 0.003, x));
    if (inside * l.z > o_.x) {
      o_ = vec2f(inside * l.z, l.w);
    }
  }
  return o_;
}

fn midHere(x: vec3f, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var k: f32 = world_.midK_;
  var a: f32 = 700.0;
  // (Its loops to so many + u_zero: kept loops, their bodies compiled once, lib/glProgram.ts ZERO_GLSL; copied out, the land's shader took a minute.)
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let gone: f32 = lost(px, world_.R_ / k);
    if (gone >= 1.0) {
      break;
    }
    sum += a * (same3In(fr.u_wideCell[i], fr.u_wideIn[i] + x * (k / world_.R_), 60 + i) - 0.5) * (1.0 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}

// None: its sea's level alone where no finer tile is, and on a world without water: its land never drawn under that.
fn noWater() -> Water_ {
  var w: Water_;
  w.whose = vec4f(0.0);
  w.a = vec4f(0.0);
  w.calm = 1.0;
  for (var k: i32 = 0; k < 4; k++) {
    w.r[k] = vec4f(0.0);
    w.threads[k] = 0.0;
    w.mate[k] = 0.0;
  }
  return w;
}

// How much each of three cells in a row counts, `mid` the middle one, a place so far (`in_`) past the cell `at`: by a smooth curve; towards its square's edge, whose
// next cell but one it does not hold, by the straight line between two, as the square beside has them too. By the curve alone the two sides told a river up to
// 96 m apart, and its banks stood as a wall along the edge (ticket 116).
fn nineBy_(at: i32, mid: i32, in_: f32) -> vec3f {
  let t: f32 = f32(at - mid) + in_;
  let curve: vec3f = threeCells_(t);
  let from_edge: f32 = min(f32(at - 1), f32(64 - at)) + select(in_, 1.0 - in_, 2 * at > 64);
  return mix(vec3f(max(0.0, -t), 1.0 - abs(t), max(0.0, t)), curve, smoothstep(0.0, 1.0, from_edge));
}

// Its water there (lod.ts waterWhole, the same; globeMap.ts WET and NEAR): its surface, its salt and its gravel between the four cells round it; its rivers (none asked for: whether
// there are any) smoothed over nine (a quadratic B-spline: a straight line kept, no kink at a cell's edge), each by its number (nearWater.ts KNOWN).
fn waterThere(rivers: bool) -> Water_ {
  var w: Water_ = noWater();
  met_ = false;
  meresCleared(rivers);
  if (read_ < 0 || isDry() > 0.5) {
    return w;
  }
  let z: i32 = read_ + 128;
  w.a = mix(mix(fetch_u_tiles(vec3i(readAt_, z), 0), fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), z), 0), readIn_.x), mix(fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), z), 0), fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), z), 0), readIn_.x), readIn_.y);
  let mid: vec2i = clamp(readAt_ + vec2i(step(vec2f(0.5), readIn_)), vec2i(1), vec2i(64));
  let wx: vec3f = nineBy_(readAt_.x, mid.x, readIn_.x);
  let wy: vec3f = nineBy_(readAt_.y, mid.y, readIn_.y);
  // (Those near, each once, up to eight, four to a vector: no array written by a number worked out as it runs, which Windows' compiler takes minutes over, 2026-12-16. Each's number; by its
  // mouth, the one it runs into there, under 0 by its right; its sums over the cells that know of it: how many, its off, its width, its bed, how much of a river, its threads.)
  var calm: f32 = 0.0;
  var stem0: vec4i = vec4i(0);
  var stem1: vec4i = vec4i(0);
  var into0: vec4f = vec4f(0.0);
  var into1: vec4f = vec4f(0.0);
  var known0: vec4f = vec4f(0.0);
  var known1: vec4f = vec4f(0.0);
  var off0: vec4f = vec4f(0.0);
  var off1: vec4f = vec4f(0.0);
  var wide0: vec4f = vec4f(0.0);
  var wide1: vec4f = vec4f(0.0);
  var bed0: vec4f = vec4f(0.0);
  var bed1: vec4f = vec4f(0.0);
  var full0: vec4f = vec4f(0.0);
  var full1: vec4f = vec4f(0.0);
  var thread0: vec4f = vec4f(0.0);
  var thread1: vec4f = vec4f(0.0);
  for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
    var b: i32 = k % 3;
    let o: vec2i = vec2i((k / 3) % 3, k / 9);
    let v: vec4f = fetch_u_tiles(vec3i(mid + o - 1, z + (b + 1) * 128), 0);
    let by: f32 = wx[o.x] * wy[o.y];
    if (b == 0) {
      calm += by * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;
    }
    meresRead(rivers, b, o, by, v.z);
    let told: i32 = i32(v.w);
    let stem: i32 = told & 2047;
    if (stem == 0) {
      continue;
    }
    met_ = true;
    if (!rivers) {
      continue;
    }
    var m0: vec4f = vec4f((stem0 == vec4i(stem)));
    var m1: vec4f = vec4f((stem1 == vec4i(stem)));
    if (dot(m0 + m1, vec4f(1.0)) < 0.5) {
      if (stem0.x == 0) {
        stem0.x = stem;
        m0.x = 1.0;
      } else if (stem0.y == 0) {
        stem0.y = stem;
        m0.y = 1.0;
      } else if (stem0.z == 0) {
        stem0.z = stem;
        m0.z = 1.0;
      } else if (stem0.w == 0) {
        stem0.w = stem;
        m0.w = 1.0;
      } else if (stem1.x == 0) {
        stem1.x = stem;
        m1.x = 1.0;
      } else if (stem1.y == 0) {
        stem1.y = stem;
        m1.y = 1.0;
      } else if (stem1.z == 0) {
        stem1.z = stem;
        m1.z = 1.0;
      } else if (stem1.w == 0) {
        stem1.w = stem;
        m1.w = 1.0;
      }
    }
    let into: f32 = f32((told >> 11u) & 1023) * select(1.0, -1.0, ((told >> 21u) & 1) == 0);
    if (into != 0.0) {
      into0 = mix(into0, vec4f(into), m0);
      into1 = mix(into1, vec4f(into), m1);
    }
    let wide: f32 = floor(v.y / 128.0);
    m0 *= by;
    m1 *= by;
    known0 += m0;
    known1 += m1;
    off0 += m0 * v.x;
    off1 += m1 * v.x;
    wide0 += m0 * 0.1 * wide;
    wide1 += m1 * 0.1 * wide;
    bed0 += m0 * (floor(v.z / 64.0) / 8.0 + -12000.0);
    bed1 += m1 * (floor(v.z / 64.0) / 8.0 + -12000.0);
    full0 += m0 * ((v.y - 128.0 * wide) / 127.0);
    full1 += m1 * ((v.y - 128.0 * wide) / 127.0);
    thread0 += m0 * f32((told >> 22u) - 1);
    thread1 += m1 * f32((told >> 22u) - 1);
  }
  w.calm = calm;
  if (stem0.x == 0) {
    return w;
  }
  known0 = max(known0, vec4f(1e-9));
  off0 /= known0;
  wide0 /= known0;
  bed0 /= known0;
  full0 /= known0;
  thread0 /= known0;
  let there0: vec4f = min(vec4f(1.0), known0 / 0.5);
  full0 *= there0 * there0 * (3.0 - 2.0 * there0);
  var ends0: vec4f = vec4f(1.0);
  let short0: vec4f = vec4f(stem0 & vec4i(1023));
  known1 = max(known1, vec4f(1e-9));
  off1 /= known1;
  wide1 /= known1;
  bed1 /= known1;
  full1 /= known1;
  thread1 /= known1;
  let there1: vec4f = min(vec4f(1.0), known1 / 0.5);
  full1 *= there1 * there1 * (3.0 - 2.0 * there1);
  var ends1: vec4f = vec4f(1.0);
  let short1: vec4f = vec4f(stem1 & vec4i(1023));
  // (Each that runs into another here: past it, its valley no more; its water: keepOf.)
  if (into0.x != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.x)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.x)))) * vec4f((stem1 > vec4i(0)));
    ends0.x = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into0.x) * (dot(a, off0) + dot(b, off1)));
  }
  if (into0.y != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.y)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.y)))) * vec4f((stem1 > vec4i(0)));
    ends0.y = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into0.y) * (dot(a, off0) + dot(b, off1)));
  }
  if (into0.z != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.z)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.z)))) * vec4f((stem1 > vec4i(0)));
    ends0.z = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into0.z) * (dot(a, off0) + dot(b, off1)));
  }
  if (into0.w != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.w)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.w)))) * vec4f((stem1 > vec4i(0)));
    ends0.w = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into0.w) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.x != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.x)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.x)))) * vec4f((stem1 > vec4i(0)));
    ends1.x = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into1.x) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.y != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.y)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.y)))) * vec4f((stem1 > vec4i(0)));
    ends1.y = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into1.y) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.z != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.z)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.z)))) * vec4f((stem1 > vec4i(0)));
    ends1.z = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into1.z) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.w != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.w)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.w)))) * vec4f((stem1 > vec4i(0)));
    ends1.w = 1.0 - (dot(a, full0) + dot(b, full1)) * pastMouth_(450.0, -sign(into1.w) * (dot(a, off0) + dot(b, off1)));
  }
  full0 *= ends0;
  full1 *= ends1;
  // (The nearest alone, in their order; its width as much of it as it is yet. Never blended with 1e9 by mix: its 32 bits left their distances in steps of 64 m, and two as near came out as one.)
  // (A young one as near as it is from where its water shows: put 300 m off for each tenth it lacked, a fall's own river was told by no pixel, and lay there still.)
  let has0: vec4f = vec4f((stem0 > vec4i(0)));
  var far0: vec4f = has0 * (abs(off0) - wide0 + (1.0 - min(full0 / SHOWN_, vec4f(1.0))) * 3000.0) + (1.0 - has0) * 1e9;
  let has1: vec4f = vec4f((stem1 > vec4i(0)));
  var far1: vec4f = has1 * (abs(off1) - wide1 + (1.0 - min(full1 / SHOWN_, vec4f(1.0))) * 3000.0) + (1.0 - has1) * 1e9;
  var whose: vec4f = vec4f(-1.0);
  var runs: vec4f = vec4f(0.0);
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[0] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[0] = dot(a, thread0) + dot(b, thread1);
      whose[0] = dot(a, short0) + dot(b, short1);
      runs[0] = dot(a, into0) + dot(b, into1);
    }
  }
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[1] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[1] = dot(a, thread0) + dot(b, thread1);
      whose[1] = dot(a, short0) + dot(b, short1);
      runs[1] = dot(a, into0) + dot(b, into1);
    }
  }
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[2] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[2] = dot(a, thread0) + dot(b, thread1);
      whose[2] = dot(a, short0) + dot(b, short1);
      runs[2] = dot(a, into0) + dot(b, into1);
    }
  }
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[3] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[3] = dot(a, thread0) + dot(b, thread1);
      whose[3] = dot(a, short0) + dot(b, short1);
      runs[3] = dot(a, into0) + dot(b, into1);
    }
  }
  // (Which of these each runs into, by which side.)
  if (runs[0] != 0.0) {
    w.mate[0] = sign(runs[0]) * dot(vec4f((whose == vec4f(abs(runs[0])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  if (runs[1] != 0.0) {
    w.mate[1] = sign(runs[1]) * dot(vec4f((whose == vec4f(abs(runs[1])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  if (runs[2] != 0.0) {
    w.mate[2] = sign(runs[2]) * dot(vec4f((whose == vec4f(abs(runs[2])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  if (runs[3] != 0.0) {
    w.mate[3] = sign(runs[3]) * dot(vec4f((whose == vec4f(abs(runs[3])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  w.whose = max(whose, vec4f(0.0));
  return w;
}

fn rockyOf(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.5, i == 31), 0.15, i == 30), 0.3, i == 29), 0.02, i == 28), 0.02, i == 27), 0.1, i == 26), 0.05, i == 25), 0.05, i == 24), 1.0, i == 23), 1.4, i == 22), 1.3, i == 21), 1.0, i == 20), 0.8, i == 19), 0.8, i == 18), 1.8, i == 17), 0.1, i == 16), 0.05, i == 15), 0.3, i == 14), 1.8, i == 13), 1.0, i == 12), 1.4, i == 11), 1.0, i == 10), 1.0, i == 9), 1.0, i == 8), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 3), 1.5, i == 2), 1.5, i == 1), 0.12, i == 0);
}

fn soilOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.45, i == 31), 1.0, i == 29), 1.0, i == 28), 1.0, i == 27), 1.0, i == 26), 1.0, i == 25), 1.0, i == 24), 1.0, i == 23), 1.0, i == 22), 1.0, i == 21), 1.0, i == 20), 1.0, i == 19), 1.0, i == 18), 1.0, i == 9), 1.0, i == 8), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 3), 1.0, i == 2);
}

fn woodedOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.4, i == 31), 0.6, i == 29), 1.0, i == 27), 0.12, i == 26), 0.7, i == 25), 0.5, i == 24), 1.0, i == 23), 0.02, i == 22), 0.35, i == 21), 1.0, i == 20), 0.1, i == 16), 1.0, i == 8), 0.25, i == 7), 1.0, i == 4), 1.0, i == 3);
}

fn shrubsOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(0.0, 0.3, i == 31), 0.3, i == 26), 0.2, i == 19), 0.15, i == 4), 1.0, i == 3), 0.6, i == 2);
}

fn lichenOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(0.0, 0.35, i == 31), 0.2, i == 26), 0.3, i == 22), 0.1, i == 21), 0.1, i == 19), 0.1, i == 18), 0.6, i == 17), 1.0, i == 3), 0.5, i == 2), 0.3, i == 1);
}

fn stoneOf_(i: i32) -> f32 {
  return select(select(0.0, 0.3, i == 17), 0.1, i == 1);
}

fn apartOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(0.0, 1.0, i == 31), 1.0, i == 30), 1.0, i == 29), 1.0, i == 26), 1.0, i == 24), 1.0, i == 22), 1.0, i == 21), 1.0, i == 19), 1.0, i == 16), 1.0, i == 9), 1.0, i == 7);
}
