//! uses: bound, ground/drift, made/groundPaint

// What crossed the ground and left its mark on it (sim/src/marks.rs), laid as the rings are painted: a boot's print, where the jumper lay, where it slid, what
// burnt. Each kind of ground says how it takes one (rust-plan/20, part 8, "Prints, and what a crossing leaves"): deep and sharp in mud and snow, slumped in dry
// sand, a crust broken, grass and leaves pressed, none on rock, stones or ice. Its hollow is the ground's own relief from then on, seen in depth, shaded and wet as the rest.
//
// The list (draw/src/marked.rs): its first four: now, s (from the same moment as when each was left), how many broad ones; then the broad ones, wherever they are;
// then the chart in squares of 2 m, 128 each way, wrapped round, sixteen marks a square at the most, each by its number and one more; then the marks they name.
// A mark is two fours: its middle on the chart and the way its front points; what it is, how hard pressed, when, a number of its own from 0 to 1.
@group(3) @binding(130) var<storage, read> marks_: array<vec4u>;
const BROAD_: u32 = 24u;
const SQUARES_AT_: u32 = 49u;
const EACH_AT_: u32 = 65585u;

// By look (ground/looks.wgsl): how deep a man's print goes in it, m; how soft its edge is, m; how high the rim it throws up, of its depth; how much of his sole's tread it keeps.
const TAKES_: array<vec4f, 28> = array<vec4f, 28>(
  vec4f(0.006, 0.030, 0.00, 0.0), vec4f(0.010, 0.010, 0.12, 0.7), vec4f(0.008, 0.035, 0.00, 0.0), vec4f(0.0), vec4f(0.0), vec4f(0.085, 0.022, 0.10, 0.4), vec4f(0.018, 0.030, 0.30, 0.0),
  vec4f(0.013, 0.018, 0.10, 0.4), vec4f(0.0), vec4f(0.010, 0.006, 0.10, 0.3), vec4f(0.034, 0.012, 0.35, 0.8), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.006, 0.008, 0.08, 0.8), vec4f(0.005, 0.014, 0.05, 0.3),
  vec4f(0.013, 0.009, 0.16, 0.9), vec4f(0.010, 0.026, 0.20, 0.1), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.004, 0.005, 0.05, 0.5), vec4f(0.016, 0.008, 0.18, 1.0), vec4f(0.035, 0.014, 0.08, 0.5),
  vec4f(0.007, 0.016, 0.05, 0.4), vec4f(0.007, 0.032, 0.00, 0.0), vec4f(0.018, 0.018, 0.12, 0.4));
// How light it is where pressed, once a dry ground's; how long it stays, hours; how wet its floor comes; how much of the ground's own bumps it presses flat.
const KEEPS_: array<vec4f, 28> = array<vec4f, 28>(
  vec4f(1.05, 0.5, 0.0, 0.3), vec4f(0.90, 48.0, 0.0, 0.7), vec4f(0.88, 24.0, 0.0, 0.4), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(0.97, 8.0, 0.0, 0.8), vec4f(0.95, 4.0, 0.0, 0.8),
  vec4f(0.88, 36.0, 0.1, 0.6), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(0.84, 96.0, 0.0, 0.5), vec4f(0.86, 72.0, 0.75, 0.9), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(0.92, 48.0, 0.0, 0.7), vec4f(0.94, 36.0, 0.0, 0.3),
  vec4f(0.90, 6.0, 0.1, 0.9), vec4f(0.95, 6.0, 0.0, 0.4), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(1.0, 1.0, 0.0, 0.0), vec4f(0.93, 96.0, 0.0, 0.4), vec4f(0.86, 72.0, 0.15, 0.8), vec4f(0.96, 12.0, 0.0, 0.7),
  vec4f(0.97, 6.0, 0.0, 0.5), vec4f(0.90, 24.0, 0.0, 0.3), vec4f(0.86, 48.0, 0.3, 0.6));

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
// A box with round corners: how far out of it, m.
fn boxed_(u: vec2f, half_: vec2f, round_: f32) -> f32 {
  let q: vec2f = abs(u) - half_ + round_;
  return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - round_;
}

// How a place is marked: how deep it is pressed and how high it is thrown up, m; how much of it was pressed, how near it is to what was; how much was swept off it, how much burnt, how much scraped.
struct Marked_ {
  down: f32,
  up: f32,
  on: f32,
  near: f32,
  swept: f32,
  burnt: f32,
  scraped: f32,
}
struct Takes_ {
  deep: f32,
  soft: f32,
  rim: f32,
  tread: f32,
  tone: f32,
  lasts: f32,
  wet: f32,
  flat_: f32,
}
fn oneMark_(k: u32, p: vec2f, g: Takes_, px: f32, all: ptr<function, Marked_>) {
  let at: vec4f = bitcast<vec4f>(marks_[k]);
  let off: vec2f = p - at.xy;
  let what: vec4f = bitcast<vec4f>(marks_[k + 1u]);
  let kind: i32 = i32(what.x + 0.5);
  let far: f32 = dot(off, off);
  if (far > select(select(64.0, 0.10, kind <= 1), 6.0, kind == 3)) { return; }
  let age: f32 = max(0.0, bitcast<f32>(marks_[0].x) - what.z) / 3600.0;
  // (Its front points along `at.zw`; its right lies a quarter round.)
  let u: vec2f = vec2f(dot(off, vec2f(-at.w, at.z)), dot(off, at.zw));
  if (kind == 4) {
    let d: f32 = length(off) - 2.6 * what.y + 0.9 * patches_(p, 1.3, what.w * 7.0, 211u, px) + 0.35 * patches_(p, 0.31, what.w * 3.0, 212u, px);
    (*all).burnt = max((*all).burnt, (1.0 - smoothstep(-1.4, 0.5, d)) * (1.0 - smoothstep(0.4, 1.0, age / 720.0)));
    return;
  }
  // (What lay heavy lasts longer than a boot's.)
  let old: f32 = age / (g.lasts * select(4.0, 1.0, kind <= 1));
  let left: f32 = 1.0 - smoothstep(0.2, 1.0, old);
  if (left <= 0.0) { return; }
  let press: f32 = what.y * left;
  if (kind <= 1) {
    let side: vec2f = vec2f(select(u.x, -u.x, kind == 0), u.y);
    let d: f32 = sole_(side) + 0.35 * g.soft * patches_(p, 0.05, what.w * 5.0, 213u, px);
    let e: f32 = max(g.soft * (1.0 + 1.5 * old), 1.2 * px);
    let in_: f32 = 1.0 - smoothstep(-0.6 * e, 0.5 * e, d);
    let keeps: f32 = g.tread * left * (1.0 - smoothstep(0.004, 0.009, px)) * (1.0 - smoothstep(0.1, 0.6, old));
    let bears: f32 = mix(1.0, lugs_(side, d), 0.45 * keeps) * in_;
    let high: f32 = (d - 0.5 * e - 0.004) / (0.6 * e + 0.005);
    (*all).down = max((*all).down, g.deep * press * bears);
    (*all).up = max((*all).up, g.deep * g.rim * press * exp(-high * high));
    (*all).on = max((*all).on, min(1.0, press) * bears);
    (*all).near = max((*all).near, min(1.0, 1.4 * press) * (1.0 - smoothstep(0.0, 0.10, d)));
    return;
  }
  let hull: bool = kind == 2;
  let rag: f32 = patches_(p, 0.6, what.w * 5.0, 214u, px);
  let d: f32 = boxed_(u, select(vec2f(1.15, 1.1), vec2f(1.25, 3.7), hull), select(0.25, 0.6, hull)) + (0.03 + g.soft) * rag;
  let e: f32 = max(0.10 + 2.0 * g.soft, 1.2 * px);
  let in_: f32 = 1.0 - smoothstep(-0.6 * e, 0.4 * e, d);
  // (Scraped along, in furrows; laid down, flat.)
  let furrows: f32 = select(0.55 + 0.45 * sin(24.0 * u.x + 9.0 * patches_(vec2f(u.x * 4.0, 0.5), 1.0, 0.3, 215u, px)), 1.0, hull);
  let high: f32 = (d - 0.5 * e) / (0.5 * e + 0.02);
  let deep: f32 = min(1.6 * g.deep, 0.11);
  (*all).down = max((*all).down, deep * press * in_ * furrows);
  (*all).up = max((*all).up, deep * max(g.rim, 0.12) * press * exp(-high * high) * (0.8 + 0.8 * rag));
  (*all).on = max((*all).on, min(1.0, press) * in_ * mix(0.6, 1.0, furrows));
  (*all).near = max((*all).near, min(1.0, press) * (1.0 - smoothstep(0.0, 0.5, d)));
  if (hull) {
    // (Loose stuff blown out from under it, in streaks away from it.)
    let away: vec2f = normalize(off + vec2f(1e-4, 0.0));
    let streak: f32 = patches_(vec2f(9.0 * atan2(away.y, away.x), 0.35 * d), 1.0, what.w, 216u, px / max(length(off), 0.5));
    (*all).swept = max((*all).swept, min(1.0, press) * (1.0 - smoothstep(0.0, 3.2, d)) * (1.0 - in_) * clamp(0.6 + 1.2 * streak, 0.0, 1.0));
  } else {
    (*all).scraped = max((*all).scraped, min(1.0, press) * in_ * furrows);
  }
}
// All that marked a place.
fn markedAt_(p: vec2f, g: Takes_, px: f32) -> Marked_ {
  var all: Marked_ = Marked_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  let broad: u32 = min(marks_[0].y, BROAD_);
  let square: vec2u = vec2u(vec2i(floor(p / 2.0))) & vec2u(127u);
  let from_: u32 = SQUARES_AT_ + 4u * (square.y * 128u + square.x);
  for (var k: u32 = 0u; k < broad + 16u; k++) {
    if (k < broad) {
      oneMark_(1u + 2u * k, p, g, px, &all);
      continue;
    }
    let i: u32 = k - broad;
    let name: u32 = marks_[from_ + i / 4u][i % 4u];
    if (name == 0u) { break; }
    oneMark_(EACH_AT_ + 2u * (name - 1u), p, g, px, &all);
  }
  return all;
}

// How much deeper the ground goes there for its marks, and how far its surface lies under where it lay, m: told by `marksLaid_`.
var<private> markedRoom_: f32 = 0.0;
var<private> markedDown_: f32 = 0.0;
// Laid on a ground's colour, its slopes and its wet: `a` and `b` its two looks, so much of the first; `soil` what lies under what grows on it; `deep`: how deep its own
// relief goes, m; `dry`: 1 on land, 0 under water, where none is kept.
fn marksLaid_(c: ptr<function, vec3f>, tilt: ptr<function, vec4f>, wet: ptr<function, f32>, p: vec2f, a: i32, b: i32, by: f32, soil: vec3f, deep: f32, dry: f32, px: f32) {
  markedRoom_ = 0.0;
  markedDown_ = 0.0;
  if (dry <= 0.0 || px > 1.2) { return; }
  let t: vec4f = mix(TAKES_[b], TAKES_[a], by);
  let s: vec4f = mix(KEEPS_[b], KEEPS_[a], by);
  // (Damp ground takes one deeper.)
  let g: Takes_ = Takes_(t.x * dry * (1.0 + 0.6 * *wet), max(t.y, 0.004), t.z, t.w, s.x, s.y, s.z, s.w);
  let here: Marked_ = markedAt_(p, g, px);
  if (here.near + here.swept + here.burnt <= 0.0) { return; }
  let snow: f32 = by * f32(a == 5 || a == 24) + (1.0 - by) * f32(b == 5 || b == 24);
  if (g.deep > 0.0 && here.near > 0.0) {
    let high: f32 = here.up * (1.0 - here.on) - here.down;
    let step_: f32 = max(0.6 * px, 0.002);
    let x: Marked_ = markedAt_(p + vec2f(step_, 0.0), g, px);
    let z: Marked_ = markedAt_(p + vec2f(0.0, step_), g, px);
    let lean: vec2f = (vec2f(x.up * (1.0 - x.on) - x.down, z.up * (1.0 - z.on) - z.down) - high) / step_;
    *tilt = vec4f((*tilt).x, (*tilt).yzw * (1.0 - g.flat_ * here.on) + vec3f(lean.x, 0.0, lean.y));
    markedRoom_ = min(max(0.0, 0.245 - deep), max(here.down, here.near * min(1.6 * g.deep, 0.11)));
    markedDown_ = min(-high, markedRoom_);
  }
  // (Pressed: a little darker, for its bumps are; snow bluer, for less light comes out of it. Grass and leaves pressed show a little of their soil, scraped away all of it.)
  let grown: f32 = by * f32(a == 0 || a == 2 || a == 25 || a == 26) + (1.0 - by) * f32(b == 0 || b == 2 || b == 25 || b == 26);
  *c *= mix(vec3f(1.0), mix(vec3f(g.tone), vec3f(0.84, 0.92, 1.0) * g.tone, snow), here.on);
  *c = mix(*c, soil * 0.85, grown * min(0.8, 0.18 * here.on + 0.7 * here.scraped));
  // (Swept: what is loose gone from it. Dust off a crust or sand shows it darker, snow thinner and duller.)
  *c *= 1.0 - here.swept * dry * 0.09 * f32(t.x > 0.0);
  *c = mix(*c, *c * vec3f(0.20, 0.19, 0.19) + vec3f(0.006), here.burnt * dry * mix(1.0, 0.6, snow));
  *wet = clamp(max(*wet * (1.0 - 0.6 * here.burnt), g.wet * here.on), 0.0, 1.0);
}
// The ground's height (0 to 1 of `deep` m) with its marks in it, of as much more as they go.
fn markedOver_(h: f32, deep: f32) -> f32 {
  return clamp(1.0 - ((1.0 - h) * deep + markedDown_) / max(deep + markedRoom_, 1e-5), 0.0, 1.0);
}
