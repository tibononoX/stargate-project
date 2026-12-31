//! uses: glaciers, hash, iceCracks, iceYears, lattice, made/blocks, made/pieces, made/relief, world

// Cracks open in its ice (rust-plan/20-the-ground, part 15, I7): 5 to 11 m wide, 10 to 32 m deep, cut in the land itself, so that one walks round them, sees down into them and
// may fall in; in sets where a glacier falls steeply, seldom on a sheet; on an icy world with no air long ones, a low ridge along either side. Straight runs with
// sudden kinks, no curve (iceCracks.wgsl). Each a disc of its own stood on edge in the land: both its ends rise to the ground, one who fell in walks out by them. The land's own
// triangles are as wide as one is: each pixel sees it by its own outline (iceWalls.wgsl).

// Whether a place is in one or at its lip: its walls are painted as ice from their very top (made/pieces.wgsl). Told as far past it as a triangle that hangs down it may reach,
// nine of its points' steps: a pixel's points are twice as close as its triangles' corners, and those twice as far apart again where one size of piece goes over to the next.
// (Told less far, the corner left out painted its whole triangle as snow: white panels down the walls. On the finest land `px` is none: its points' true step there.)
var<private> iceLip_: bool = false;
// There, how much lower than its ground its triangles' corner is, m; how deep the nearest is so far along it (what a point of a piece keeps of them: pieces.wgsl cutPacked_).
var<private> iceCutBy_: f32 = 0.0;
var<private> iceCutTo_: f32 = 0.0;
// How many of the finest land's points one of the coarsest's steps holds, twice over (nodes.rs LEAF): `spacing_` over it is half how far apart its triangles' corners stand.
const FINEST_: f32 = 131072.0;

// How much lower they make the land there, m (under 0: a ridge). q: the place, as its relief has it; up: its way up; thick: how thick its glacier's ice is there, m (none: 0);
// room: how deep they may go there for its water, m; summer: its land's own there, °C; steep: its big forms' slope, squared; px: the spacing what draws it has; gate: how far from the gate, m.
fn iceOpens_(q: vec3f, up: vec3f, thick: f32, room: f32, summer: f32, steep: f32, px: f32, gate: f32) -> f32 {
  iceLip_ = false;
  iceCutBy_ = 0.0;
  iceCutTo_ = 0.0;
  let left_: f32 = (1.0 - lost(px, 14.0)) * smoothstep(120.0, 220.0, gate);
  if (left_ <= 0.0 || (world_.glaciers_ <= 0.0 && world_.stoneIce_.z < 0.5)) {
    return 0.0;
  }
  let airless: bool = world_.stoneIce_.z > 0.5;
  // (Only as deep as its ice; a sheet's is deep enough, but over its waters; with no air, where its caps are (made/cover.wgsl); none on ground too steep to be one's.)
  // (Nor a sheet on a mountain's side, by its whole slope, its map's with its relief's: by the relief's alone cracks opened across faces of bare rock some 50 degrees steep, ice painted
  // round each to its triangles' corners, in teeth: ticket 278. A glacier has none of it: its ice lies level over such sides.)
  let lies: vec3f = uphill_ + slopeWay_;
  let sheet: f32 = 40.0 * (1.0 - smoothstep(-6.0, -3.0, select(summer, summer - world_.kit_.z, airless))) * (1.0 - smoothstep(0.12, 0.3, dot(lies, lies)));
  let most: f32 = select(min(max(0.75 * thick, sheet), room), sheet, airless) * (1.0 - smoothstep(0.12, 0.3, steep));
  let deepest: f32 = most * smoothstep(4.0, 12.0, most) * select(iceYears_(summer), 1.0, airless);
  if (deepest <= 0.2) {
    return 0.0;
  }
  let share: f32 = riftShare_(q, steep);
  if (share <= 0.0) {
    return 0.0;
  }
  let p: vec3f = lattices.within[0].xyz + R0_ * q;
  let u: vec3f = normalize(R0_ * up);
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[0].xyz + vec3i(cell);
  let f: vec3f = p - cell;
  var low: f32 = 0.0;
  var meshed: f32 = 0.0;
  var nearest: f32 = 1e9;
  for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
    let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
    let a: Rift_ = riftOf_(c, o, f, u, share);
    if (a.is_ <= 0.0) {
      continue;
    }
    let along: f32 = dot(a.off, a.ahead);
    let s: f32 = riftEnds_(a, along);
    if (s >= 1.0) {
      continue;
    }
    let lip: vec4f = riftLip_(a, s, along, dot(a.off, a.across));
    let from_: f32 = lip.x;
    let half_: f32 = lip.w;
    let deep: f32 = a.is_ * min(deepest, a.tall) * (1.0 - smoothstep(0.55, 1.0, s));
    if (deep > 0.2 && from_ < 0.8 + 9.0 * max(px, world_.spacing_ / FINEST_)) {
      iceLip_ = true;
      iceCutTo_ = select(iceCutTo_, deep, from_ < nearest);
      nearest = min(nearest, from_);
    }
    // (But on the finest land its triangles keep level a step past its lip, most of them all the way over it, and each pixel goes down into it by itself: cut in them, its near lip
    // was the row of teeth of their corners, the ground there reckoned from the far wall, some 30 m on. With no air none is told to the pixel: cut in them all.)
    let level: f32 = select(1.2 * px, 0.0, airless);
    let in_: f32 = 1.0 - smoothstep(-0.42 * half_ - 0.3 * px, 0.3 * px, from_ + level);
    var here: f32 = deep * in_;
    meshed = max(meshed, deep * (1.0 - smoothstep(-0.42 * half_ - 0.6 * px, 0.6 * px, from_ + 2.0 * level)));
    if (airless) {
      here -= 2.6 * a.is_ * min(1.0, 0.1 * deepest) * (1.0 - smoothstep(0.7, 1.0, s)) * smoothstep(-0.5, 2.0, from_) * (1.0 - smoothstep(2.0, 15.0, from_));
    }
    low = select(low, here, abs(here) > abs(low));
  }
  // (As its triangles have it, whose corners stand twice as far apart as the points told by.)
  iceCutBy_ = meshed * (1.0 - lost(2.0 * px, 14.0)) * smoothstep(120.0, 220.0, gate);
  iceCutTo_ *= left_;
  return low * left_;
}
