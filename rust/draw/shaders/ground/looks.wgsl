//! uses: bound, ice, lattice, made/blocks, made/inputs

// The looks of a kind of ground (rust-plan/20, part 16; the owner, 2026-12-24: "we'll need all those anyway, for variety"): each a ground of its own, painted in two
// layers of its own, so much of its kind being laid in it by the place. The first look of a kind keeps its kind's number; the others come after the ices.
// 14, 15: earth packed, earth stony; 16, 17: sand smooth, sand pebbly; 18, 19: rock worn, rock in its own beds; 20: scree, fine; 21: gravel, broken; 22: crust, a pan
// of salt or lime; 23: mud, drying; 24: snow, old; 25: grass, thin; 26: litter, needles; 27: humus, peat.
const LOOKS_: i32 = 28;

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
// How much of its humus is peat's: a bog's, a moor's, some of a marsh's, of a swamp's and of a tundra's.
fn peatHere_() -> f32 { return clamp(cw26_ + 0.9 * cw19_ + 0.8 * cw22_ + 0.6 * (cw24_ + cw25_) + 0.5 * cw2_, 0.0, 1.0); }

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
  snowOld2_ = secondOf_(vec4f(0.55 * l.old - 0.28 + b)).x;
  // Grass: thick; thin, half soil, under trees, on slopes and thin soils, in a few patches elsewhere. Litter: leaves or needles, by the trees. Humus: a wood's mould; peat.
  grown2_ = secondOf_(vec4f(0.3 * l.wood + 0.45 * smoothstep(0.015, 0.12, l.steep) + 0.35 * l.stony - 0.3 * l.damp - 0.16 + b, 1.1 * needlesHere_(l.summer) - 0.55 + b, peatHere_() - 0.45 + a, -1.0)).xyz;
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
    case 4: { return 1.0 - seconds_.x; }
    case 20: { return seconds_.x; }
    case 8: { return 1.0 - seconds_.y; }
    case 21: { return seconds_.y; }
    case 9: { return 1.0 - seconds_.z; }
    case 22: { return seconds_.z; }
    case 10: { return 1.0 - seconds_.w; }
    case 23: { return seconds_.w; }
    case 5: { return 1.0 - snowOld2_; }
    case 24: { return snowOld2_; }
    case 0: { return 1.0 - grown2_.x; }
    case 25: { return grown2_.x; }
    case 2: { return 1.0 - grown2_.y; }
    case 26: { return grown2_.y; }
    case 7: { return 1.0 - grown2_.z; }
    case 27: { return grown2_.z; }
    default: { return 1.0; }
  }
}
