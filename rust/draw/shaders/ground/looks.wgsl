//! uses: bound, ground/drift, ice, lattice, made/blocks, made/inputs

// The looks of a kind of ground (rust-plan/20, part 16; the owner, 2026-12-24: "we'll need all those anyway, for variety"): each a ground of its own, painted in two
// layers of its own, so much of its kind being laid in it by the place. The first look of a kind keeps its kind's number; the others come after the ices.
// 14, 15: earth packed, earth stony; 16, 17: sand smooth, sand pebbly; 18, 19: rock worn, rock in its own beds; 20: scree, fine; 21: gravel, broken; 22: crust, a pan
// of salt or lime; 23: mud, drying; 24: snow, old; 25: grass, thin; 26: litter, needles; 27: humus, peat.
const LOOKS_: i32 = 28;
// How many kinds: the game's eleven, then the three ices.
const KINDS_: i32 = 14;

// The kind a look is of: what its colours, its wetness and its share of the ground go by.
fn kindOfLook_(k: i32) -> i32 {
  switch (k) {
    case 14, 15: { return 1; }
    case 16, 17: { return 6; }
    case 18, 19: { return 3; }
    case 20: { return 4; }
    case 21: { return 8; }
    case 22: { return 9; }
    case 23: { return 10; }
    case 24: { return 5; }
    case 25: { return 0; }
    case 26: { return 2; }
    case 27: { return 7; }
    default: { return k; }
  }
}

// What tells one from another at a place: how much of a wood stands over it, how damp it is, how wet its climate, how stony the shores and the rivers' beds have it there, how much of a
// dried sea's salt, how much of its snow stays all year and is not this winter's, each 0 to 1; how steep, 0 where it lies flat to 1 upright (its up's cosine less than 1);
// how warm its summer is, degrees C.
struct PlaceOf_ {
  wood: f32,
  damp: f32,
  rain: f32,
  stony: f32,
  salt: f32,
  old: f32,
  steep: f32,
  summer: f32,
}
// How much of its earth, its sand and its rock is laid in each of their three looks there, one in all: left by looksBy_.
var<private> earthLooks_: vec3f = vec3f(1.0, 0.0, 0.0);
var<private> sandLooks_: vec3f = vec3f(1.0, 0.0, 0.0);
var<private> rockLooks_: vec3f = vec3f(1.0, 0.0, 0.0);
// How much is laid in the second look of those that have two: its scree, its gravel, its crust, its mud; its snow.
var<private> seconds_: vec4f = vec4f(0.0);
var<private> snowOld2_: f32 = 0.0;
// The same of its grass, its litter, its humus.
var<private> grown2_: vec3f = vec3f(0.0);
// How much of its wood's trees shed needles, by its covers (world/src/numbers/kinds.rs): a taiga's, a temperate rain forest's; a wood's the more the cooler it is, half where its summer is some
// 11 degrees; a few pines and cypresses in the others.
fn needlesHere_(summer: f32) -> f32 {
  let woods: vec2f = vec2f(0.9 * (cw3_ + cw23_) + clamp((17.0 - summer) / 12.0, 0.04, 0.96) * cw4_ + 0.4 * cw21_ + 0.3 * cw22_, cw3_ + cw4_ + cw8_ + cw20_ + cw21_ + cw22_ + cw23_);
  return woods.x / max(woods.y, 1e-3);
}
// How much of its humus is peat's: a bog's, a moor's, half of a tundra's (a marsh's and a swamp's ground is mud, no humus).
fn peatHere_() -> f32 { return clamp(cw26_ + 0.9 * cw19_ + 0.8 * cw22_ + 0.5 * cw2_, 0.0, 1.0); }

// How strong the two strongest are, the third being so strong: it is taken off both, their sum kept, so that the second has gone by where another takes its place.
// (Swapped at its full strength, a look ended at a line wherever a third kind was by.)
fn twoOf_(first: f32, second: f32, third: f32) -> vec2f {
  let all_: f32 = first + max(second, 0.0);
  let a: f32 = first - third;
  let b: f32 = max(second, 0.0) - third;
  return select(vec2f(first, max(second, 0.0)), all_ * vec2f(a, b) / max(a + b, 1e-6), third > 0.0 && a + b > 1e-6);
}
// Its shares of the first, the second and the third look. Each goes from none to all over a border a tenth of what its patches rise and fall by, for two paints are
// read there and laid by their heights; the third comes first where it
// is asked for, the first and the second share what it leaves.
fn sharesOf_(second: f32, third: f32) -> vec3f {
  let c: f32 = smoothstep(-0.05, 0.05, third);
  let b: f32 = (1.0 - c) * smoothstep(-0.05, 0.05, second);
  return vec3f(max(0.0, 1.0 - b - c), b, c);
}
fn secondOf_(second: vec4f) -> vec4f { return smoothstep(vec4f(-0.05), vec4f(0.05), second); }
// `q`: the planet's point (never the chart's, which is laid anew every 1,500 m: its patches would have moved); `px`: a pixel's width there, m.
fn looksBy_(q: vec3f, px: f32, l: PlaceOf_) {
  // (Patches some 5 to 40 m wide, ragged, about 0, two apart from one another; each size its mean once too small to see.)
  let wide: f32 = iceNoise_(1, q, 9101, px);
  let a: f32 = 1.16 * (0.5 * wide + 0.6 * iceNoise_(2, q, 9102, px) + 0.35 * iceNoise_(3, q, 9103, px));
  let b: f32 = 1.16 * (-0.5 * wide + 0.6 * iceNoise_(2, q, 9104, px) - 0.35 * iceNoise_(3, q, 9105, px));
  // Earth: crumbly under trees and in the damp; packed on open flats; stony on slopes, from some 10 degrees to 30, and on thin soils.
  earthLooks_ = sharesOf_(0.12 - 0.5 * l.wood - 0.45 * l.damp + a, 0.75 * smoothstep(0.015, 0.13, l.steep) + 0.6 * l.stony - 0.34 + b);
  // Sand: rippled in the open; smooth by the water and in what shelters it; pebbly where the wind has carried the fine away.
  sandLooks_ = sharesOf_(0.7 * l.damp + 0.3 * l.wood - 0.16 + a, 0.7 * l.stony - 0.3 + b);
  // Rock: broken where it is steepest; worn where it is less so; in beds, columns or leaves where its stone breaks so (basalt, sandstone, limestone, slate:
  // `fr.u_paint_rock` 1 to 4), and never where it has none.
  let own: bool = fr.u_paint_rock >= 1 && fr.u_paint_rock <= 4;
  // Scree: blocks at its foot, where it lies less steep, fine shards above. Gravel: washed round by the shores and the rivers, broken elsewhere. Crust: dry plates, and
  // a pan of salt where a sea has dried, of lime in a few patches elsewhere. Mud: drying at the edge of what soaks it, where it rains little. Snow: eaten by the sun where it stays all year,
  // settled where it is this winter's.
  seconds_ = secondOf_(vec4f(0.6 * smoothstep(0.06, 0.26, l.steep) - 0.3 + b, 0.34 - 0.8 * l.stony + a, l.salt - 0.34 + b, 0.5 - 0.6 * l.rain - 0.6 * l.damp + a));
  snowOld2_ = secondOf_(vec4f(0.55 * l.old - 0.28 + b * min(1.0, 2.0 * l.old))).x;
  // Grass: thick; thin, half soil, under trees, on slopes and thin soils, in a few patches elsewhere. Litter: leaves or needles, by the trees. Humus: a wood's mould; peat.
  grown2_ = secondOf_(vec4f(0.3 * l.wood + 0.45 * smoothstep(0.015, 0.12, l.steep) + 0.35 * l.stony - 0.3 * l.damp - 0.16 + b, 1.1 * needlesHere_(l.summer) - 0.55 + b, peatHere_() - 0.45 + a, -1.0)).xyz;
  rockLooks_ = sharesOf_(0.16 - 0.55 * smoothstep(0.28, 0.6, l.steep) + 0.25 * l.damp + a, select(-1.0, 0.02 + 0.2 * smoothstep(0.28, 0.6, l.steep) + b, own));
}
// How much of a kind is laid in each of its looks: all of it in the first, where it has but one; and which those are.
fn sharesOfKind_(k: i32) -> vec3f {
  switch (k) {
    case 1: { return earthLooks_; }
    case 6: { return sandLooks_; }
    case 3: { return rockLooks_; }
    case 4: { return vec3f(1.0 - seconds_.x, seconds_.x, 0.0); }
    case 8: { return vec3f(1.0 - seconds_.y, seconds_.y, 0.0); }
    case 9: { return vec3f(1.0 - seconds_.z, seconds_.z, 0.0); }
    case 10: { return vec3f(1.0 - seconds_.w, seconds_.w, 0.0); }
    case 5: { return vec3f(1.0 - snowOld2_, snowOld2_, 0.0); }
    case 0: { return vec3f(1.0 - grown2_.x, grown2_.x, 0.0); }
    case 2: { return vec3f(1.0 - grown2_.y, grown2_.y, 0.0); }
    case 7: { return vec3f(1.0 - grown2_.z, grown2_.z, 0.0); }
    default: { return vec3f(1.0, 0.0, 0.0); }
  }
}
fn lookOf_(k: i32, n: i32) -> i32 {
  if (n == 0) {
    return k;
  }
  switch (k) {
    case 1: { return 13 + n; }
    case 6: { return 15 + n; }
    case 3: { return 17 + n; }
    case 4: { return 20; }
    case 8: { return 21; }
    case 9: { return 22; }
    case 10: { return 23; }
    case 5: { return 24; }
    case 0: { return 25; }
    case 2: { return 26; }
    case 7: { return 27; }
    default: { return k; }
  }
}
fn mostOf_(c: vec3f) -> i32 { return select(select(2, 1, c.y >= c.z), 0, c.x >= max(c.y, c.z)); }
// A ground made of stones: scree and gravel, in each of their looks.
fn isStones_(look: i32) -> bool { return look == 4 || look == 8 || look == 20 || look == 21; }
// How high a ground stands beside another, `h` its own height there: under snow (`by`) a soil, its grass, its litter and its roots no higher than their mean, they lie
// buried in it: a wood's roots had stood through the snow, white as it, thin lines that curled about (2026-12-24). Stones, rock and ice stand through it as they are.
fn standsBy_(look: i32, by: i32, h: f32) -> f32 {
  let k: i32 = kindOfLook_(look);
  return select(h, min(h, 0.5), kindOfLook_(by) == 5 && (k < 3 || k == 6 || k == 7 || k == 9 || k == 10));
}
// Where two looks meet, the higher of them shows, by their heights there (`ha`, `hb`) and their shares (`lin`: the first's): how much of the first is seen; how light it is there, 1
// off their edge. Softly between soils; a stone by a hard edge, with its shade on the ground at its foot and darker sides (by a band as wide as its top is high, those that stood out of a
// meadow by a scree were pale blurred discs, 2026-12-24); softly again once a stone is a few pixels.
fn overBy_(a: i32, b: i32, ha: f32, hb: f32, lin: f32, px: f32) -> vec2f {
  let fine: f32 = select(0.0, 1.0 - smoothstep(0.012, 0.05, px), isStones_(a) || isStones_(b));
  let band: f32 = mix(0.20, 0.05, fine);
  let over: f32 = standsBy_(a, b, ha) + lin - (standsBy_(b, a, hb) + 1.0 - lin);
  let one: f32 = max(0.0, band - max(-over, 0.0));
  let two: f32 = max(0.0, band - max(over, 0.0));
  let out_: f32 = select(-over, over, isStones_(a));
  let foot: f32 = smoothstep(-0.24, -0.03, out_) * (1.0 - smoothstep(0.02, 0.22, out_));
  return vec2f(one / max(one + two, 1e-5), 1.0 - 0.34 * fine * foot);
}
// The two looks laid at a place, and how strong each: `ka` and `kb`, its two strongest kinds, `by` how strong; `p`: the place, for what crumbles their edges.
// Two paints are read at a place, no more. A kind by itself is laid in two of its looks where they meet. Beside another kind, its second look gives way to that one,
// and its looks change over along a ragged edge, a hand to a stride deep. (All looks ranked together, a kind split between two of its own was overtaken by the
// next: a ribbon of pure grass, or of none, ran along the edge of every patch of the earth in it.)
struct Pair_ {
  a: i32,
  b: i32,
  by: vec2f,
}
fn pairOf_(ka: i32, kb: i32, by: vec2f, p: vec2f, px: f32) -> Pair_ {
  let s: vec3f = sharesOfKind_(ka);
  let t: vec3f = sharesOfKind_(kb);
  let all_: f32 = by.x + by.y;
  let alone: f32 = 1.0 - smoothstep(0.02, 0.12, by.y / max(all_, 1e-6));
  var crumbs: vec3f = vec3f(1.0);
  if (min(max(s.x, max(s.y, s.z)), max(t.x, max(t.y, t.z))) < 0.999) {
    let n: f32 = 0.9 * patches_(p, 0.42, 0.9, 91u, px) + 0.5 * patches_(p, 0.11, 2.1, 92u, px);
    crumbs = vec3f(1.0 + n, 1.0 - n, 1.0);
  }
  let i: i32 = mostOf_(s * mix(crumbs, vec3f(1.0), alone));
  let its: vec3<bool> = vec3i(0, 1, 2) == vec3i(i);
  let rest: vec3f = select(s, vec3f(0.0), its);
  let next: f32 = max(rest.x, max(rest.y, rest.z));
  let two: vec2f = twoOf_(dot(select(vec3f(0.0), s, its), vec3f(1.0)), next, rest.x + rest.y + rest.z - next);
  let own: f32 = by.x * alone * clamp(two.y / max(two.x + two.y, 1e-6), 0.0, 1.0);
  let second: f32 = abs(own - by.y);
  return Pair_(lookOf_(ka, i), select(lookOf_(kb, mostOf_(t * crumbs)), lookOf_(ka, mostOf_(rest)), own > by.y), vec2f(all_ - second, second));
}
