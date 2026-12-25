//! uses: hash, lattice, made/blocks, made/relief, world

// The outline of an open crack in ice (rust-plan/20-the-ground, part 15, I7), told once for the land it is cut in (iceOpens.wgsl) and for each pixel that looks into it
// (iceWalls.wgsl): straight runs with sudden kinks, no curve; a disc of its own stood on edge in the land, both its ends rising to the ground.

// How wide a cell with a crack or none is, m: the lattice's of that size.
const OPENS_: f32 = 130.0;

struct Rift_ {
  id: vec3i,
  // The place from its middle, m, turned as its lattice is; the ways across it and along it, the same.
  off: vec3f,
  across: vec3f,
  ahead: vec3f,
  // How far it goes to either side of its middle, half how wide it is there, how deep it may be, m; how far over or under its disc's middle the place is, a share of its reach.
  long_: f32,
  wide: f32,
  tall: f32,
  high: f32,
  // How much of it there is: 0, none.
  is_: f32,
}

// How few of them may be there, 0 to 1: more where a glacier falls steeply (`steep`: its big forms' slope, squared), seldom on a sheet.
fn riftShare_(q: vec3f, steep: f32) -> f32 {
  return max(0.9 * smoothstep(0.012, 0.04, steep) * f32(world_.stoneIce_.z < 0.5), 0.66 * smoothstep(0.6, 0.72, lattice_(5, R5_, q, 6091)));
}
// How far a crack strays from straight so far along it, m: from one corner to the next, some 14 m apart, straight between them; .y how fast, a slope.
fn iceKinks_(along: f32, id: vec3i, n: i32) -> vec2f {
  let x: f32 = along / 14.0;
  let i: i32 = i32(floor(x));
  let of_: vec3i = id * 7 + vec3i(i, 0, 0);
  let a: f32 = one3(of_, n);
  let b: f32 = one3(of_ + vec3i(1, 0, 0), n);
  return vec2f(5.0 * (mix(a, b, x - floor(x)) - 0.5), 0.35714286 * (b - a));
}
// The one of the cell `o` from that a place is in, `f` where in it; none (`is_`: 0) by so few as may be there, `share`. `u`: its way up.
fn riftOf_(c: vec3i, o: vec3i, f: vec3f, u: vec3f, share: f32) -> Rift_ {
  let id: vec3i = c + o;
  // (Shallower and shallower where fewer may be: ended at once, one was shut by a sheer wall across it.)
  let is_: f32 = smoothstep(0.0, 0.1, share - one3(id, 6092));
  if (is_ <= 0.0) {
    return Rift_(id, vec3f(0.0), vec3f(0.0), vec3f(0.0), 1.0, 0.0, 0.0, 9.0, 0.0);
  }
  let off: vec3f = (f - vec3f(o) - vec3f(one3(id, 6093), one3(id, 6094), one3(id, 6095))) * OPENS_;
  // (All those of some two kilometres lie nearly one way.)
  let near: vec3i = id >> vec3u(4u);
  let a: vec3f = vec3f(one3(near, 6096), one3(near, 6097), one3(near, 6098)) - 0.5 + 0.16 * (vec3f(one3(id, 6099), one3(id, 6100), one3(id, 6101)) - 0.5);
  let across: vec3f = normalize(a - u * dot(a, u) + vec3f(1e-4, 0.0, 0.0));
  let broad: f32 = one3(id, 6103);
  // (Its disc within what the 27 cells round a place hold: longer, it was cut off along the side of one.)
  return Rift_(id, off, across, cross(u, across), OPENS_ * mix(0.4, 0.95, one3(id, 6102)), mix(2.6, 5.5, broad * sqrt(broad)), mix(12.0, 32.0, one3(id, 6107)), dot(off, u) / 122.0, is_);
}
// How far out along its disc a place so far along it is, 0 to 1 at its ends and past them.
fn riftEnds_(a: Rift_, along: f32) -> f32 { return length(vec2f(along / a.long_, a.high)); }
// How far a place is outside its lip, m (under 0: in it), `s` as riftEnds_ has it, `aside` its place across it; how fast that changes along it, a slope; which side, -1 or 1;
// half how wide it is there, m.
fn riftLip_(a: Rift_, s: f32, along: f32, aside: f32) -> vec4f {
  let half_: f32 = a.wide * sqrt(max(0.0, 1.0 - s * s));
  let bent: vec2f = iceKinks_(along, a.id, 6104);
  let x: f32 = aside + bent.x;
  // (Each lip broken by itself.)
  let own: vec2f = iceKinks_(3.1 * along, a.id, select(6105, 6106, x > 0.0));
  let side: f32 = select(-1.0, 1.0, x > 0.0);
  return vec4f(abs(x) - half_ - 0.16 * own.x, side * bent.y - 0.496 * own.y, side, half_);
}
