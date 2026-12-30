// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, world

const DHD_FEET: array<vec2f, 12> = array<vec2f, 12>(vec2f(-3.979986, 4.92878), vec2f(-4.226211, 4.968742), vec2f(-4.438618, 4.9099), vec2f(-4.560293, 4.76802), vec2f(-4.560347, 4.576422), vec2f(-4.437051, 4.391143), vec2f(-4.223443, 4.261826), vec2f(-3.976759, 4.223123), vec2f(-3.763096, 4.285403), vec2f(-3.639707, 4.43198), vec2f(-3.641368, 4.618881), vec2f(-3.765918, 4.800722));

fn bulgeOne(i: i32, j: i32) -> f32 {
  var h: u32 = ((u32(i) * 374761393u) ^ (u32(j) * 668265263u)) ^ 0x2545f491u;
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32(h ^ (h >> 16u)) / 4294967296.0;
}

fn bulgeSmooth(p: vec2f, size: f32) -> f32 {
  let u: vec2f = p / size + world_.bulgeShift_;
  let i: vec2f = floor(u);
  var fr: vec2f = u - i;
  fr = fr * fr * (3.0 - 2.0 * fr);
  let k: vec2i = vec2i(i);
  let a: f32 = mix(bulgeOne(k.x, k.y), bulgeOne(k.x + 1, k.y), fr.x);
  let b: f32 = mix(bulgeOne(k.x, k.y + 1), bulgeOne(k.x + 1, k.y + 1), fr.x);
  return mix(a, b, fr.y);
}

fn bulgeBump(d: f32, wide: f32) -> f32 {
  return select(exp(-(d / wide) * (d / wide)), 0.0, d > 3.0 * wide);
}

fn offFeet(p: vec2f) -> f32 {
  var d: f32 = 1e9;
  var inside: bool = true;
  for (var i: i32 = 0; i < 12; i++) {
    let a: vec2f = DHD_FEET[i];
    let e: vec2f = DHD_FEET[(i + 1) % 12] - a;
    let w: vec2f = p - a;
    let t: f32 = clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    d = min(d, length(w - e * t));
    if ((e.x * w.y - e.y * w.x) * 1.0 < 0.0) {
      inside = false;
    }
  }
  return select(d, 0.0, inside);
}

// Where the gate's legs come out of the ground, m from its middle along it, from the ring's inner edge to its outer one; how high its middle stands over that ground.
// Then how thick half of the ring is, m (y), so far out from its middle (x): five times thinner at its inner edge than at its outer one. As
// forms/src/gate/layout.rs has it, held to it by desk/src/lips.rs. (Taken as thick all along as at its outer edge, each leg had a black square on the ground at its
// thin end: ticket 155.)
const LEG_: vec3f = vec3f(1.4315, 2.5161, 2.1351);
const LEG_THICK_: array<vec2f, 5> = array<vec2f, 5>(vec2f(2.571, 0.046), vec2f(2.706, 0.11), vec2f(3.0, 0.135), vec2f(3.06, 0.183), vec2f(3.3, 0.236));
// The DHD's foot, as wide as a stone so many m from its middle to its side.
const FEET_WIDE_: f32 = 0.25;
// Its middle; how far from it its foot's outline goes, m.
const FEET_AT_: vec2f = vec2f(-4.1, 4.6);
const FEET_ROUND_: f32 = 0.4901;

// How far from the gate's nearer leg a place is, m, by that leg's own outline at the ground, 0 within it; how thick half of the leg is there, m.
fn offLegs_(p: vec2f) -> vec2f {
  let x: f32 = clamp(abs(p.x), LEG_.x, LEG_.y);
  let r: f32 = length(vec2f(x, LEG_.z));
  var thick: f32 = LEG_THICK_[0].y;
  for (var i: i32 = 1; i < 5; i++) {
    let a: vec2f = LEG_THICK_[i - 1];
    let b: vec2f = LEG_THICK_[i];
    thick = select(thick, mix(a.y, b.y, min((r - a.x) / (b.x - a.x), 1.0)), r > a.x);
  }
  return vec2f(length(vec2f(abs(p.x) - x, max(abs(p.y) - thick, 0.0))), thick);
}

// Whether a place is too far from both for any of it.
fn offGate_(p: vec2f) -> bool {
  return length(p) > 3.006072 && length(p - vec2f(-4.1, 4.6)) > 0.89;
}

// What the ground does round the gate's legs and the DHD's feet, as round a stone as wide as they are there (`stoneBy`): how shut in it is against them (x), how
// far its wind's ripples have died down (y), 0 to 1.
fn gateBy_(p: vec2f) -> vec2f {
  if (offGate_(p)) {
    return vec2f(0.0);
  }
  let leg: vec2f = offLegs_(p);
  let legs: vec2f = vec2f(leg.x) / (vec2f(0.34, 0.55) * leg.y + vec2f(0.01, 0.02));
  let feet: vec2f = vec2f(offFeet(p)) / (vec2f(0.34, 0.55) * FEET_WIDE_ + vec2f(0.01, 0.02));
  return max(exp(-legs * legs), exp(-feet * feet));
}

// The ground settled against them, m: a low lip, as round a stone; each world its own, how high, how wide and how ragged, a little higher on one face, and of
// the leg's thin end so many times less (world/src/numbers `bulges_of`). The highest it is on this world; then how high there.
fn bermTop_() -> f32 {
  return 0.6 * max(world_.bulge_.x * (1.0 + abs(world_.bulgeLook_.w)), world_.bulge_.z) * (1.0 + 0.5 * world_.bulgeLook_.x);
}
fn bulgeAt(p: vec2f) -> f32 {
  if (offGate_(p)) {
    return 0.0;
  }
  let leg: vec2f = offLegs_(p);
  let whole: f32 = leg.y / LEG_THICK_[4].y;
  let wide: f32 = 1.5 * world_.bulge_.y * mix(0.4, 1.0, whole);
  // (Past the reach of both, most of the ground between them, nothing more is asked: it is asked some twenty times a pixel.)
  let byFeet: bool = length(p - FEET_AT_) < FEET_ROUND_ + 4.5 * world_.bulge_.w;
  if (leg.x > 3.0 * wide && !byFeet) {
    return 0.0;
  }
  let ragged: f32 = 1.0 + world_.bulgeLook_.x * (bulgeSmooth(p, world_.bulgeLook_.y) - 0.5);
  let lean: f32 = 1.0 + world_.bulgeLook_.w * clamp(p.y / 0.1, -1.0, 1.0);
  let legs: f32 = world_.bulge_.x * lean * mix(1.0 / world_.bulgeLook_.z, 1.0, whole) * bulgeBump(leg.x, wide);
  var feet: f32 = 0.0;
  if (byFeet) {
    feet = world_.bulge_.z * bulgeBump(offFeet(p), 1.5 * world_.bulge_.w);
  }
  return 0.6 * max(legs, feet) * ragged;
}

fn moundsNear(p: vec2f) -> vec4i {
  let g: vec2f = (p - mounds_.moundsAt_.xy) / mounds_.moundsAt_.z;
  if (mounds_.moundsAt_.w < 0.5 || g.x < 0.0 || g.y < 0.0 || g.x >= 32.0 || g.y >= 32.0) {
    return vec4i(0);
  }
  // (Four cells in each, their four lips' numbers in eight bits apiece: desk/src/lips.rs `Cells`.)
  let c: vec2i = vec2i(g);
  let four: vec4i = mounds_.moundCell_[c.y * 8 + (c.x >> 2u)];
  let own: i32 = four[c.x & 3];
  return vec4i(own & 255, (own >> 8u) & 255, (own >> 16u) & 255, (own >> 24u) & 255);
}

// How high a lip is, m: one on sand is told a metre higher.
fn lipHigh_(m: vec4f) -> f32 { return fract(m.w); }

fn moundOne(k: i32, p: vec2f) -> f32 {
  if (k == 0) {
    return 0.0;
  }
  let m: vec4f = mounds_.mound_[k - 1];
  let w: f32 = 0.5625 * m.z + 0.03;
  let d: f32 = max(0.0, length(p - m.xy) - m.z);
  return select(lipHigh_(m) * exp(-(d / w) * (d / w)), 0.0, d > 3.0 * w);
}

// What the ground does round a stone near (docs/plant-maker-plan/23, T5): how shut in it is against it (x), how far its wind's ripples have died down
// there (y), 0 to 1. From where its lip starts, under it (desk/src/lips.rs INSET): none is as round as this, and from its side it stood out as a dark crescent.
fn stoneBy(k: i32, p: vec2f) -> vec2f {
  if (k == 0) {
    return vec2f(0.0);
  }
  let m: vec4f = mounds_.mound_[k - 1];
  let d: f32 = max(0.0, length(p - m.xy) - m.z);
  let w: vec2f = vec2f(d) / vec2f(0.34 * m.z + 0.01, 0.55 * m.z + 0.02);
  return exp(-w * w);
}

// How far from the eye that goes, m: to where the ground's relief ends, or nearer where there are more lips than the block holds; and how much of it is left.
fn stonesEnd_() -> f32 {
  return clamp(mounds_.moundsAt_.w, 1.0, max(fr.u_parallax, 1.0));
}
fn stonesNear(off: f32) -> f32 {
  let far: f32 = stonesEnd_();
  return 1.0 - smoothstep(0.6 * far, far, off);
}

// How far from where it starts a stone shows on its ground, m: its lip over 1.5 mm, its ripples dying down (desk/src/lips.rs `reach`).
fn lipReach_(m: vec4f) -> f32 {
  return max((0.5625 * m.z + 0.03) * sqrt(log(max(lipHigh_(m) / 0.0015, 1.0))), 1.9 * (0.55 * m.z + 0.02));
}

// The highest of a square's lips, m.
fn lipTop_(near: vec4i) -> f32 {
  var top: f32 = 0.0;
  for (var i = 0; i < 4; i++) {
    if (near[i] > 0) { top = max(top, lipHigh_(mounds_.mound_[near[i] - 1])); }
  }
  return top;
}

fn stonesBy(p: vec2f) -> vec2f {
  let near: vec4i = moundsNear(p);
  return max(max(stoneBy(near.x, p), stoneBy(near.y, p)), max(stoneBy(near.z, p), stoneBy(near.w, p)));
}

// How far the wind's ripples have died down there, by the stones on sand alone, 0 to 1.
fn sandBy_(p: vec2f, near: vec4i) -> f32 {
  var by: f32 = 0.0;
  for (var i = 0; i < 4; i++) {
    if (near[i] > 0 && mounds_.mound_[near[i] - 1].w >= 1.0) { by = max(by, stoneBy(near[i], p).y); }
  }
  return by;
}

fn moundAt(p: vec2f, near: vec4i) -> f32 {
  return max(max(moundOne(near.x, p), moundOne(near.y, p)), max(moundOne(near.z, p), moundOne(near.w, p)));
}
