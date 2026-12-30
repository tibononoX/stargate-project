//! uses: bound, ground/drift

// What crossed the ground and left its mark on it (sim/src/tracks.rs), laid as the rings are painted: a boot's print, what a ship bears on and what its breath swept. Each kind of ground says how it takes one (docs/rust-plan/26-tracks.md,
// "What a print is"): deep and sharp in snow and mud, slumped in dry sand, a crust broken, grass and leaves pressed, none on rock, stones or ice. Its hollow is the ground's own relief
// from then on, seen in depth, shaded and wet as the rest.
//
// The list (draw/src/tracked.rs): its first four: whether its world has no air (1); then the chart in squares of 2 m, 128 each way, wrapped round, sixteen prints a square at the most, each by
// its number and one more; then the prints they name. One is two fours: its middle on the chart and the way its front points; what it is (sim/src/tracks.rs `What`), how hard pressed, how much is
// left of it (0 to 1), a number of its own from 0 to 1. A place a ship bears on (`Spec::marks`): its way as long as it goes along either way, m, and how far across in how hard's place.
@group(3) @binding(130) var<storage, read> tracks_: array<vec4u>;
const SQUARES_AT_: u32 = 1u;
const EACH_AT_: u32 = 65537u;

// By look (ground/looks.wgsl): how deep a man's print goes in it, m; how soft its edge is, m; how high the rim it throws up, of its depth; how much of his sole's tread it keeps.
// (Snow 3 cm at the most and mud 2, the owner's word of 2026-12-27: the boot sinks in nothing yet, and nobody is to stand over his own prints.)
const TAKES_: array<vec4f, 28> = array<vec4f, 28>(
  vec4f(0.006, 0.030, 0.00, 0.0), vec4f(0.010, 0.010, 0.12, 0.7), vec4f(0.008, 0.035, 0.00, 0.0), vec4f(0.0), vec4f(0.0), vec4f(0.030, 0.011, 0.08, 0.6), vec4f(0.022, 0.042, 0.25, 0.0),
  vec4f(0.013, 0.018, 0.10, 0.4), vec4f(0.0), vec4f(0.008, 0.005, 0.10, 0.2), vec4f(0.020, 0.011, 0.30, 0.8), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.005, 0.008, 0.08, 0.8), vec4f(0.005, 0.014, 0.05, 0.3),
  vec4f(0.015, 0.012, 0.18, 0.6), vec4f(0.012, 0.024, 0.20, 0.1), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.005, 0.004, 0.05, 0.5), vec4f(0.014, 0.007, 0.18, 1.0), vec4f(0.024, 0.010, 0.06, 0.6),
  vec4f(0.007, 0.016, 0.05, 0.4), vec4f(0.008, 0.032, 0.00, 0.0), vec4f(0.018, 0.018, 0.12, 0.4));
// How light it is where pressed, once its ground's; how wet its floor comes; how much of the ground's own bumps it presses flat.
const PRESSED_: array<vec3f, 28> = array<vec3f, 28>(
  vec3f(0.96, 0.0, 0.3), vec3f(0.90, 0.0, 0.7), vec3f(0.88, 0.0, 0.4), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(0.97, 0.0, 0.8), vec3f(0.95, 0.0, 0.8),
  vec3f(0.88, 0.1, 0.6), vec3f(1.0, 0.0, 0.0), vec3f(0.84, 0.0, 0.5), vec3f(0.86, 0.75, 0.9), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(0.92, 0.0, 0.7), vec3f(0.94, 0.0, 0.3),
  vec3f(0.92, 0.0, 0.9), vec3f(0.95, 0.0, 0.4), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(0.93, 0.0, 0.4), vec3f(0.86, 0.15, 0.8), vec3f(0.96, 0.0, 0.7),
  vec3f(0.95, 0.0, 0.5), vec3f(0.90, 0.0, 0.3), vec3f(0.86, 0.3, 0.6));

fn into_(a: f32, b: f32, k: f32) -> f32 {
  let h: f32 = max(k - abs(a - b), 0.0) / k;
  return min(a, b) - 0.25 * h * h * k;
}
// How far out of a boot's sole a place of it is, m (under 0 in it): across to its outer side, along to its toes, from its middle. 0.29 m long, 0.095 wide.
fn sole_(u: vec2f) -> f32 {
  let heel: vec2f = vec2f(0.0, -0.106);
  let ball: vec2f = vec2f(0.005, 0.052);
  let along: vec2f = ball - heel;
  let waist: f32 = length(u - heel - along * clamp(dot(u - heel, along) / dot(along, along), 0.0, 1.0)) - 0.029;
  let back: f32 = into_(length(u - heel) - 0.037, waist, 0.02);
  return into_(back, into_(length(u - ball) - 0.047, length(u - vec2f(-0.005, 0.100)) - 0.040, 0.03), 0.02);
}
// How much of it bears there, 0 to 1: its lugs' bars, bent to its middle, a rim all round, its arch lighter.
fn lugs_(u: vec2f, d: f32) -> f32 {
  let bar: f32 = abs(fract((u.y + 0.55 * abs(u.x)) / 0.024) - 0.5);
  let lug: f32 = max(smoothstep(0.10, 0.24, bar), smoothstep(-0.012, -0.007, d));
  let arch: f32 = smoothstep(-0.078, -0.062, u.y) * (1.0 - smoothstep(-0.024, -0.004, u.y));
  return lug * (1.0 - 0.7 * arch);
}

// How a place is marked: how deep it is pressed and how high it is thrown up, m; how much of it was pressed, how near it is to what was.
struct Tracked_ {
  down: f32,
  up: f32,
  on: f32,
  near: f32,
  // How much of its colour it takes: all where a boot pressed; a belly, wide and light on it, some.
  tint: f32,
  // How much of it lay under the belly: its bumps pressed level, their hollows filled.
  level: f32,
}
struct Takes_ {
  deep: f32,
  soft: f32,
  rim: f32,
  tread: f32,
  // The jumper's belly: how deep it lies, m; how loose the ground is, 0 to 1, for its breath to sweep.
  hull: f32,
  loose: f32,
}
// Where a ship was set down: a smooth flat box, `half` of it across and along (the jumper's 1.25 by 3.7 m), its edge soft; round it what is loose swept away from it, in streaks, to some 2 m. u: across it and along it; left: how much
// of it is left; own: its own number.
fn oneHull_(u: vec2f, half: vec2f, left: f32, own: f32, g: Takes_, px: f32, all: ptr<function, Tracked_>) {
  let round_: f32 = min(0.45, 0.9 * min(half.x, half.y));
  let core_: vec2f = half - round_;
  let from_: vec2f = clamp(u, -core_, core_);
  let q: vec2f = abs(u) - core_;
  let d: f32 = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - round_ + 0.05 * patches_(u, 1.1, own * 5.0, 215u, px) + 0.06 * patches_(u, 0.13, own * 6.0, 219u, px);
  let e: f32 = max(0.13 * (2.0 - left), 1.2 * px);
  let in_: f32 = 1.0 - smoothstep(-0.6 * e, 0.5 * e, d);
  let high: f32 = (d - 0.5 * e - 0.03) / (0.6 * e + 0.03);
  (*all).down = max((*all).down, g.hull * left * in_);
  (*all).up = max((*all).up, 0.4 * g.hull * g.rim * left * exp(-high * high));
  (*all).on = max((*all).on, left * in_);
  (*all).tint = max((*all).tint, 0.30 * left * in_);
  (*all).level = max((*all).level, left * in_);
  (*all).near = max((*all).near, 1.0 - smoothstep(0.4, 1.0, d / 0.27));
  if (g.loose <= 0.0 || d <= 0.0 || d > 3.0) { return; }
  // (Each streak straight out from the belly: its number by where it began, hardly by how far it has gone.)
  let out_: vec2f = (u - from_) / max(length(u - from_), 1e-4);
  let began: vec2f = from_ + 0.9 * out_;
  let some: f32 = clamp(0.5 + 1.1 * patches_(began + 0.15 * d * out_, 0.24, own * 7.0, 216u, px) + 0.6 * patches_(began + 0.3 * d * out_, 0.10, own * 9.0, 217u, px), 0.0, 1.0);
  let far: f32 = 2.1 + 1.6 * patches_(began, 0.7, own * 3.0, 218u, px);
  let swept: f32 = g.loose * left * smoothstep(0.0, 0.15, d) * (1.0 - smoothstep(0.35, 1.0, d / far)) * mix(0.25, 1.0, some);
  (*all).down = max((*all).down, 0.5 * g.deep * swept);
  (*all).on = max((*all).on, 0.7 * swept);
  (*all).tint = max((*all).tint, 0.45 * swept);
  (*all).near = max((*all).near, min(1.0, 4.0 * swept));
}
fn oneTrack_(k: u32, p: vec2f, g: Takes_, px: f32, all: ptr<function, Tracked_>) {
  let at: vec4f = bitcast<vec4f>(tracks_[k]);
  let off: vec2f = p - at.xy;
  let far: f32 = dot(off, off);
  let what: vec4f = bitcast<vec4f>(tracks_[k + 1u]);
  let hull: bool = what.x > 1.5;
  // (As far as `What::swept`, sim/src/tracks.rs.)
  let along: f32 = length(at.zw);
  let reach: f32 = length(vec2f(what.y, along)) + 3.0;
  if (far > select(0.19, reach * reach, hull)) { return; }
  let left: f32 = what.z;
  if (left <= 0.0) { return; }
  let press: f32 = what.y * left;
  // (Its front points along `at.zw`; its right lies a quarter round; its outer side is the left boot's left.)
  let u: vec2f = vec2f(dot(off, vec2f(-at.w, at.z)), dot(off, at.zw));
  if (hull) {
    oneHull_(u / along, vec2f(what.y, along), left, what.w, g, px, all);
    return;
  }
  let side: vec2f = vec2f(select(u.x, -u.x, what.x < 0.5), u.y);
  let d: f32 = sole_(side) + 0.35 * g.soft * patches_(p, 0.05, what.w * 5.0, 213u, px);
  // (Softer as it goes, its tread gone first.)
  let e: f32 = max(g.soft * (2.5 - 1.5 * left), 1.2 * px);
  let in_: f32 = 1.0 - smoothstep(-0.6 * e, 0.5 * e, d);
  let keeps: f32 = g.tread * (1.0 - smoothstep(0.004, 0.009, px)) * smoothstep(0.75, 0.95, left);
  // (Its lugs stand a few millimetres out of the sole, however deep it goes.)
  let lugs: f32 = (1.0 - lugs_(side, d)) * keeps * min(0.45, 0.004 / max(g.deep, 1e-4));
  let bears: f32 = (1.0 - lugs) * in_;
  let high: f32 = (d - 0.5 * e - 0.004) / (0.6 * e + 0.005);
  (*all).down = max((*all).down, g.deep * press * bears);
  (*all).up = max((*all).up, g.deep * g.rim * press * exp(-high * high));
  (*all).on = max((*all).on, min(1.0, press) * bears);
  (*all).tint = max((*all).tint, min(1.0, press) * bears);
  // (As far round it as a look goes along while it sinks that deep, or the ground there would end the look short of the print's floor.)
  (*all).near = max((*all).near, 1.0 - smoothstep(0.4, 1.0, d / min(0.02 + 3.0 * g.deep, 0.27)));
}
// Whether a look is of fine stuff where there is no air: all but rock, coarse scree, ice and snow. (Its gravel lies in dust.)
fn dusty_(k: i32) -> f32 { return select(1.0, 0.0, k == 3 || k == 4 || k == 5 || k == 24 || k == 18 || k == 19 || (k >= 11 && k <= 13)); }
fn trackedAt_(p: vec2f, g: Takes_, px: f32) -> Tracked_ {
  var all: Tracked_ = Tracked_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  let square: vec2u = vec2u(vec2i(floor(p / 2.0))) & vec2u(127u);
  let from_: u32 = SQUARES_AT_ + 4u * (square.y * 128u + square.x);
  for (var i: u32 = 0u; i < 16u; i++) {
    let name: u32 = tracks_[from_ + i / 4u][i % 4u];
    if (name == 0u) { break; }
    oneTrack_(EACH_AT_ + 2u * (name - 1u), p, g, px, &all);
  }
  return all;
}

// What `tracksLaid_` leaves of the ground's relief there: its height (0 to 1 of its depth), its depth, m; how wet its floor is.
var<private> trackedOver_: f32 = 0.0;
var<private> trackedDeep_: f32 = 0.0;
var<private> trackedWet_: f32 = 0.0;
// Laid on a ground's colour and its slopes: `a` and `b` its two looks, so much of the first; `soil` what lies under what grows on it; `over`, `deep`: its height and its depth without
// them; `wet`, 0 to 1; `flat_`: how level it is, its up's part upwards.
fn tracksLaid_(c: ptr<function, vec3f>, tilt: ptr<function, vec4f>, p: vec2f, a: i32, b: i32, by: f32, soil: vec3f, over: f32, deep: f32, wet: f32, flat_: f32, px: f32) {
  trackedOver_ = over;
  trackedDeep_ = deep;
  trackedWet_ = wet;
  // (None in the wide rings, which keep no height, nor where it is steep: past 35 degrees.)
  if (px > 0.09 || flat_ < 0.80) { return; }
  let square: vec2u = vec2u(vec2i(floor(p / 2.0))) & vec2u(127u);
  if (tracks_[SQUARES_AT_ + 4u * (square.y * 128u + square.x)].x == 0u) { return; }
  var t: vec4f = mix(TAKES_[b], TAKES_[a], by);
  var s: vec3f = mix(PRESSED_[b], PRESSED_[a], by);
  // (Damp sand holds its edge and gives less; soaked mud and earth give more. Dust with no air over it: as the Moon's, 0.8 cm deep and the whole sole in it.)
  let sand: f32 = by * f32(a == 6 || a == 16) + (1.0 - by) * f32(b == 6 || b == 16);
  let damp: f32 = smoothstep(0.10, 0.45, wet);
  t = mix(mix(t, vec4f(min(t.x * (1.0 + 0.4 * damp), max(t.x, 0.02)), t.yzw), 1.0 - sand), vec4f(0.010, 0.008, 0.14, 0.9), sand * damp);
  // (The jumper weighs less on each hand's breadth of it than a man: 1 cm at the most, in snow 3. Its breath moves dry sand and fresh snow; none is felt with no air.)
  let snows: f32 = by * f32(a == 5 || a == 24) + (1.0 - by) * f32(b == 5 || b == 24);
  var loose: f32 = max(sand * (1.0 - damp), by * f32(a == 5) + (1.0 - by) * f32(b == 5));
  if (tracks_[0].x == 1u) {
    loose = 0.0;
    let dust: f32 = by * dusty_(a) + (1.0 - by) * dusty_(b);
    t = mix(t, vec4f(0.008, 0.004, 0.14, 1.0), dust);
    s = mix(s, vec3f(0.84, 0.0, 0.8), dust);
  }
  let level_: f32 = smoothstep(0.80, 0.86, flat_);
  let g: Takes_ = Takes_(t.x * level_, max(t.y, 0.004), t.z, t.w, mix(min(0.5 * t.x, 0.01), t.x, snows) * level_, loose);
  if (g.deep <= 0.0005) { return; }
  let here: Tracked_ = trackedAt_(p, g, px);
  if (here.near <= 0.0) { return; }
  let high: f32 = here.up * (1.0 - here.on) - here.down;
  let step_: f32 = max(0.6 * px, 0.002);
  let x: Tracked_ = trackedAt_(p + vec2f(step_, 0.0), g, px);
  let z: Tracked_ = trackedAt_(p + vec2f(0.0, step_), g, px);
  let lean: vec2f = (vec2f(x.up * (1.0 - x.on) - x.down, z.up * (1.0 - z.on) - z.down) - high) / step_;
  *tilt = vec4f((*tilt).x, (*tilt).yzw * (1.0 - max(s.z * here.on, 0.95 * here.level)) + vec3f(lean.x, 0.0, lean.y));
  // (Its bumps' own light and dark is in its colour already (`groundOf`: 1 on the mean): a belly evens that too, or ripples ran on through where it lay.)
  *c /= mix(1.0, clamp((*tilt).x, 0.5, 2.0), 0.85 * here.level);
  // (So much more depth for it there, its bumps pressed down to its middle: what the view reads as a share is told anew.)
  let lay_: f32 = (1.0 - over) * deep;
  let own: f32 = mix(mix(lay_, max(lay_, 0.5 * deep), s.z * here.on), 0.6 * deep, 0.9 * here.level);
  trackedDeep_ = min(deep + here.near * 1.35 * g.deep, 0.25);
  trackedOver_ = clamp(1.0 - (own - high) / max(trackedDeep_, 1e-5), 0.0, 1.0);
  // (The view darkens a hollow by its share of the depth (near_kept `gHollow`): the ground round a print is no lighter for lying in a deeper one.)
  *c *= (1.0 - 0.15 * (1.0 - over)) / (1.0 - 0.15 * min((1.0 - over) * deep / max(trackedDeep_, 1e-5), 1.0));
  // (Pressed: a little darker, for its bumps are; snow bluer, for less light comes out of it. Grass and leaves pressed show a little of their soil.)
  let grown: f32 = by * f32(a == 0 || a == 2 || a == 25 || a == 26) + (1.0 - by) * f32(b == 0 || b == 2 || b == 25 || b == 26);
  let tone: f32 = mix(s.x, 0.80, sand * damp);
  *c *= mix(vec3f(1.0), mix(vec3f(tone), vec3f(0.84, 0.92, 1.0) * tone, snows), here.tint);
  *c = mix(*c, soil * 0.85, grown * 0.18 * here.tint);
  trackedWet_ = max(wet, s.y * here.on);
}
