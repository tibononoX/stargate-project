//! uses: bound, ice, lattice, made/blocks

// The looks of a kind of ground (rust-plan/20, part 16; the owner, 2026-12-24: "we'll need all those anyway, for variety"): each a ground of its own, painted in two
// layers of its own, so much of its kind being laid in it by the place. The first look of a kind keeps its kind's number; the others come after the ices.
// 14, 15: earth packed, earth stony; 16, 17: sand smooth, sand pebbly; 18, 19: rock worn, rock in its own beds.
const LOOKS_: i32 = 20;

// The kind a look is of: what its colours, its wetness and its share of the ground go by.
fn kindOfLook_(k: i32) -> i32 {
  return select(select(select(k, 1, k == 14 || k == 15), 6, k == 16 || k == 17), 3, k == 18 || k == 19);
}

// What tells one from another at a place: how much of a wood stands over it, how damp it is, how stony its land already is there, each 0 to 1; how steep, 0 where it
// lies flat to 1 upright (its up's cosine less than 1).
struct PlaceOf_ {
  wood: f32,
  damp: f32,
  stony: f32,
  steep: f32,
}
// How much of its earth, its sand and its rock is laid in each of their three looks there, one in all: left by looksBy_.
var<private> earthLooks_: vec3f = vec3f(1.0, 0.0, 0.0);
var<private> sandLooks_: vec3f = vec3f(1.0, 0.0, 0.0);
var<private> rockLooks_: vec3f = vec3f(1.0, 0.0, 0.0);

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
  rockLooks_ = sharesOf_(0.16 - 0.55 * smoothstep(0.28, 0.6, l.steep) + 0.25 * l.damp + a, select(-1.0, 0.02 + 0.2 * smoothstep(0.28, 0.6, l.steep) + b, own));
}
// How much of its kind is laid in the look `k`: all of it, where it has but one.
fn lookShare_(k: i32) -> f32 {
  switch (k) {
    case 1: { return earthLooks_.x; }
    case 14: { return earthLooks_.y; }
    case 15: { return earthLooks_.z; }
    case 6: { return sandLooks_.x; }
    case 16: { return sandLooks_.y; }
    case 17: { return sandLooks_.z; }
    case 3: { return rockLooks_.x; }
    case 18: { return rockLooks_.y; }
    case 19: { return rockLooks_.z; }
    default: { return 1.0; }
  }
}
