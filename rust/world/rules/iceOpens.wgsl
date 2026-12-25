//! uses: glaciers, hash, lattice, made/blocks, made/pieces, made/relief, world

// Cracks open in its ice (rust-plan/20-the-ground, part 15, I7): 5 to 11 m wide, 10 to 32 m deep, cut in the land itself, so that one walks round them, sees down into them and
// may fall in; in sets where a glacier falls steeply, seldom on a sheet; on an icy world with no air long ones, a low ridge along either side. Straight runs with
// sudden kinks, no curve. Each a disc of its own stood on edge in the land: both its ends rise to the ground, one who fell in walks out by them. Their walls are painted as a glacier's end is (ice.wgsl iceWall_).

// How wide a cell with a crack or none is, m: the lattice's of that size.
const OPENS_: f32 = 130.0;

// How far a crack strays from straight so far along it, m: from one corner to the next, some 14 m apart, straight between them.
fn iceKinks_(along: f32, id: vec3i, n: i32) -> f32 {
  let x: f32 = along / 14.0;
  let i: i32 = i32(floor(x));
  let of_: vec3i = id * 7 + vec3i(i, 0, 0);
  return 5.0 * (mix(one3(of_, n), one3(of_ + vec3i(1, 0, 0), n), x - floor(x)) - 0.5);
}

// Whether a place is in one or at its lip: its walls are painted as ice from their very top (made/pieces.wgsl). Told as far past it as a triangle that hangs down it may reach,
// nine of its points' steps: a pixel's points are twice as close as its triangles' corners, and those twice as far apart again where one size of piece goes over to the next.
// (Told less far, the corner left out painted its whole triangle as snow: white panels down the walls. On the finest land `px` is none: its points' true step there.)
var<private> iceLip_: bool = false;
// How many of the finest land's points one of the coarsest's steps holds, twice over (nodes.rs LEAF): `spacing_` over it is half how far apart its triangles' corners stand.
const FINEST_: f32 = 131072.0;

// How much lower they make the land there, m (under 0: a ridge). q: the place, as its relief has it; up: its way up; thick: how thick its glacier's ice is there, m (none: 0);
// room: how deep they may go there for its water, m; summer: its land's own there, °C; steep: its big forms' slope, squared; px: the spacing what draws it has; gate: how far from the gate, m.
fn iceOpens_(q: vec3f, up: vec3f, thick: f32, room: f32, summer: f32, steep: f32, px: f32, gate: f32) -> f32 {
  iceLip_ = false;
  let left_: f32 = (1.0 - lost(px, 14.0)) * smoothstep(120.0, 220.0, gate);
  if (left_ <= 0.0 || (world_.glaciers_ <= 0.0 && world_.stoneIce_.z < 0.5)) {
    return 0.0;
  }
  let airless: bool = world_.stoneIce_.z > 0.5;
  // (Only as deep as its ice; a sheet's is deep enough, but over its waters; with no air, where its caps are (made/cover.wgsl); none on ground too steep to be one's.)
  let sheet: f32 = 40.0 * (1.0 - smoothstep(-6.0, -3.0, select(summer, summer - world_.kit_.z, airless)));
  let most: f32 = select(min(max(0.75 * thick, sheet), room), sheet, airless) * (1.0 - smoothstep(0.12, 0.3, steep));
  let deepest: f32 = most * smoothstep(4.0, 12.0, most);
  if (deepest <= 0.2) {
    return 0.0;
  }
  let share: f32 = max(0.9 * smoothstep(0.012, 0.04, steep) * f32(!airless), 0.66 * smoothstep(0.6, 0.72, lattice_(5, R5_, q, 6091)));
  if (share <= 0.0) {
    return 0.0;
  }
  let p: vec3f = lattices.within[0].xyz + R0_ * q;
  let u: vec3f = normalize(R0_ * up);
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[0].xyz + vec3i(cell);
  let f: vec3f = p - cell;
  var low: f32 = 0.0;
  for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
    let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
    let id: vec3i = c + o;
    // (Shallower and shallower where fewer may be: ended at once, one was shut by a sheer wall across it.)
    let is_: f32 = smoothstep(0.0, 0.1, share - one3(id, 6092));
    if (is_ <= 0.0) {
      continue;
    }
    let off: vec3f = (f - vec3f(o) - vec3f(one3(id, 6093), one3(id, 6094), one3(id, 6095))) * OPENS_;
    // (All those of some two kilometres lie nearly one way.)
    let near: vec3i = id >> vec3u(4u);
    let a: vec3f = vec3f(one3(near, 6096), one3(near, 6097), one3(near, 6098)) - 0.5 + 0.16 * (vec3f(one3(id, 6099), one3(id, 6100), one3(id, 6101)) - 0.5);
    let across: vec3f = normalize(a - u * dot(a, u) + vec3f(1e-4, 0.0, 0.0));
    let along: f32 = dot(off, cross(u, across));
    let long_: f32 = OPENS_ * mix(0.4, 0.95, one3(id, 6102));
    // (Its disc within what the 27 cells round a place hold: longer, it was cut off along the side of one.)
    let s: f32 = length(vec2f(along / long_, dot(off, u) / 122.0));
    if (s >= 1.0) {
      continue;
    }
    let broad: f32 = one3(id, 6103);
    let half_: f32 = mix(2.6, 5.5, broad * sqrt(broad)) * sqrt(1.0 - s * s);
    let x: f32 = dot(off, across) + iceKinks_(along, id, 6104);
    // (Each lip broken by itself.)
    let from_: f32 = abs(x) - half_ - 0.16 * iceKinks_(3.1 * along, id, select(6105, 6106, x > 0.0));
    let deep: f32 = is_ * min(deepest, mix(12.0, 32.0, one3(id, 6107))) * (1.0 - smoothstep(0.55, 1.0, s));
    iceLip_ = iceLip_ || (deep > 0.2 && from_ < 0.8 + 9.0 * max(px, world_.spacing_ / FINEST_));
    let in_: f32 = 1.0 - smoothstep(-0.42 * half_ - 0.3 * px, 0.3 * px, from_);
    var here: f32 = deep * in_;
    if (airless) {
      here -= 2.6 * is_ * min(1.0, 0.1 * deepest) * (1.0 - smoothstep(0.7, 1.0, s)) * smoothstep(-0.5, 2.0, from_) * (1.0 - smoothstep(2.0, 15.0, from_));
    }
    low = select(low, here, abs(here) > abs(low));
  }
  return low * left_;
}
