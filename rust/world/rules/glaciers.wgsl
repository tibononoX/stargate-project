//! uses: fromHigh, hash, iceYears, lattice, lined, made/blocks, made/pieces, made/relief, made/rivers, world

// Real glaciers (9b, o; the owner, 2026-12-22, asked whether the near tongues could be paint on the land alone, as the far land's were: "Real glaciers"):
// where its far land painted ice in tongues down its valleys, its land has them, the same near and far, and one walks on their ice. A glacier fills
// its river's valley from over its snow line (a summer of -1 °C) down as far as its climate feeds it: some 300 m either side of its river where it is
// fed, 25 times as wide as the river it gives (the far land's tongues' own share of a pixel) at its snout, at most 450 m either side, as far as its map
// knows of a river. Its ice lies over its valley's floor, thickest along its middle, flat across and falling to its edges: 100 m and three times its
// river's width (at most world_.glaciers_) where it is fed, no more than its valley is deep allows, thinner towards its snout as the square root of
// how far up it is, as its width (Nye's profile of a glacier's tongue). Its valley's floor worn under it into a trough, its finer crests taken off it,
// and some way past its snout, as the larger glaciers of its colder past left it. Its ice is its ground's cover: what reads the warmth there reads it
// as cold as ice keeps it. With world_.glaciers_ none, today's land, and its far land's tongues as 9b's A4 had them.

// How far up its tongue a valley's floor so warm in summer is, 0 at its snout, 1 at its snow line and over it; in mountains alone (as the far
// land's tongues).
fn glacierAlong(summer: f32, rain: f32, mountains: f32) -> f32 {
  let r: f32 = glacierReach(rain);
  return clamp((r - 1.0 - summer) / r, 0.0, 1.0) * smoothstep(0.15, 0.45, mountains);
}

// How wide a glacier is either side of its river so wide (W, m), so far up its tongue; how thick its ice stands over its valley's floor along its
// middle, m.
fn glacierWide(W: f32, along: f32) -> f32 {
  return min(450.0, 12.5 * W + 300.0 * sqrt(along));
}

fn glacierThick(W: f32, along: f32) -> f32 {
  return min(world_.glaciers_, 100.0 + 3.0 * W) * sqrt(along);
}

// The far land's, in the place of fromHigh.wgsl's iceTongues: so much of a pixel so wide (px, m) as its glaciers have of it, by the share of the map's
// cell its river covers there (25 times it, and the width it has where it is fed over the cell's, taken as no narrower than the finest level's 460 m).
fn glacierTongues(ice: f32, summer: f32, river: f32, mountains: f32, sea: f32, rain: f32, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || world_.glaciers_ <= 0.0) {
    return ice;
  }
  if (glacierRead_ >= 0.0) {
    return max(ice, glacierRead_ * (1.0 - sea));
  }
  let along: f32 = glacierAlong(summer, rain, mountains);
  glacierBare_ = select(0.0, 1.0 - along, along > 0.0);
  let share: f32 = 25.0 * river + step(0.001, river) * 600.0 * sqrt(along) / max(px, 460.0);
  return max(ice, clamp(share, 0.0, 1.0) * smoothstep(0.0, 0.15, along) * (1.0 - sea));
}

// What its land keeps of its glacier there for after its rivers' beds are cut in (glacierOn): its ice's top (less from_; far under where none), how
// much colder than the land there its ice keeps it, °C.
var<private> glacierTop_: f32 = -30000.0;
// Its ground there before what is cut after it (its river's valley, a canyon), and how much of its ice's top is told by that: none on its edge, all of it half-way in.
var<private> glacierBed_: f32 = 0.0;
var<private> glacierHolds_: f32 = 0.0;
var<private> glacierCold_: f32 = 0.0;
// How bare its ice is there in summer (0 at its snow line, 1 at its snout), how far across its tongue (-1 to 1): what its look goes by (ice.wgsl).
var<private> glacierBare_: f32 = 0.0;
var<private> glacierAcross_: f32 = 0.0;
// How far inside its edge it is (glacierIn), under -1 where there is none; and for the far land's pages, which read the land itself (pass/baked.wgsl), how much of a
// place is its ice, in the place of the far land's rule: under 0, the rule's own. (By the rule, whose river lies under that ice, none was painted there.)
var<private> glacierInside_: f32 = -2.0;
var<private> glacierRead_: f32 = -1.0;

// How far inside a glacier's edge it is, in cells of what draws it: 3 inside by three cells or more, 0 on the edge, -3 outside by as much. across: how far
// inside its side, m; under_: how much colder than its snout's end, °C (its floor taken as falling 1 in 5); thick: its ice along its middle, m.
fn glacierIn(across: f32, under_: f32, thick: f32, px: f32) -> f32 {
  let cell: f32 = max(px, 0.5);
  return clamp(min(min(across / cell, under_ / max(0.2 * cell * fr.u_land.z, 1e-4)), thick - 1.0), -3.0, 3.0);
}

// How much colder than its land's summer a glacier keeps it so far inside its edge, °C: the snow line's (-1 °C) on the edge itself, from there as much colder a
// cell inside as warmer a cell outside, 6 °C at most, up to its land's own; -8 °C two cells and more inside. Its cover, worked out between the points of what draws it,
// turns to ice on that edge: with ice or none at each point, all at once, it followed the mesh, in teeth as long as a cell (ticket 121); with one slope inside and
// another outside, in teeth of a fifth to two fifths of one.
fn glacierKeeps(summer: f32, inside: f32) -> f32 {
  let falls: f32 = clamp(summer + 1.0, 1.0, 7.0);
  let k: f32 = inside / 1.2;
  return max(0.0, summer - mix(-1.0 - falls * min(k, 1.0), -8.0, clamp(k - 1.0, 0.0, 1.0)));
}
// How a tongue ends there (rust-plan/20, part 15, I6): .x how high a wall of its ice it ends in, m, none where it thins out to nothing, by a wide noise of the place, so that
// one tongue in two has some and none has it alike all along; .y how much of that height its block has, .z how far that block stands out or back, m of its valley's fall. (Blocks
// some 18 m wide, cut straight from one another; gone past the finest land, whose points alone are near enough together to follow them.)
fn glacierEnds_(q: vec3f, px: f32) -> vec3f {
  let some: f32 = smoothstep(0.44, 0.6, lattice_(4, R4_, q, 6071));
  if (some <= 0.0) {
    return vec3f(0.0);
  }
  let c: vec3i = lattices.cell[14].xyz + vec3i(floor(lattices.within[14].xyz + R14_ * q));
  let whole_: f32 = 1.0 - lost(apart_(px), 8.0);
  return vec3f(some * mix(13.0, 48.0, lattice_(5, R5_, q, 6072)), 1.0 - 0.34 * whole_ * one3(c, 6073), 1.8 * whole_ * (one3(c, 6074) - 0.5));
}
// How far over its tongue's end a valley's floor is where such a wall stands, m: before it, snow and its ice's own rubble on its floor, some fifteen metres of it on a hillside,
// more on a level floor (2 m of fall were a strip too thin to be seen, and 3 m one too narrow for its blocks).
// How bare that is told, by which it is known (stonePlaces.wgsl), nowhere across it: so much at its rim, so much more at the wall.
const APRON_BARE_: f32 = 0.12;
const APRON_NEARS_: f32 = 0.02;
const APRON_: f32 = 7.0;

// How deep its valley is there, m: how far its map's heights 900 m round it stand over its own on the mean (landAt's ring, shapeFrom); and its
// relief's, by its river: within some 800 m of a river its relief is held to `lowOf` its mean (rivers.wgsl hilly), 0.4 of that mean and 20 m under
// it, some 400 to 600 m where it is all mountains. Its ice fills it no higher than some two thirds of that and 20 m: a glacier lies in its trough,
// under its shoulders, not on a ridge of its own over a plain.
var<private> glacierDeep_: f32 = 0.0;
// How high its ground's small bumps stand there, m (landAt).
var<private> glacierBumps_: f32 = 0.0;
// How much a trough wears its valley's floor at most, m.
const TROUGH_: f32 = 80.0;

// Its ground h (less from_, as landAt has it before its rivers' beds are cut in) worn into its glaciers' troughs: within a third of its glacier's
// half width the crests finer than its ranges (fineRise_, what `floored` keeps off a valley's floor) taken off it, TROUGH_ at most, less towards its
// edge; past its snout, as far again as half its tongue's reach. Its ice lies over it, along its middle as thick as glacierThick, flat across and
// falling to its edges. All by the warmth of its own ground there: the map's river's own level (r.z) is its course's from the map's coarsest cells,
// some 1,500 m and more over its valley's floor in the wet range at -7.96, 47.69, and would have it 10 to 20 °C too cold.
// map: its map there (lastMap: its height and its year's warmth there, its rain, how mountainous); half_: half its year's swing; px: the spacing
// what draws it has (a glacier narrower than some two of it left out, as the rivers' beds); gate: how far from the gate, m (none round it); q: the place, as its
// relief has it.
fn glacierTrough(w: Water_, h: f32, map: vec4f, half_: f32, px: f32, gate: f32, from_: f32, q: vec3f) -> f32 {
  glacierTop_ = -30000.0;
  glacierHolds_ = 0.0;
  glacierCold_ = 0.0;
  glacierBare_ = 0.0;
  glacierInside_ = -2.0;
  if (world_.glaciers_ <= 0.0) {
    return h;
  }
  let mountains: f32 = map.w * fr.u_land.y;
  let reach: f32 = glacierReach(map.z);
  let summer: f32 = map.y + half_ - fr.u_land.z * (h + from_ - map.x);
  let along: f32 = glacierAlong(summer, map.z, mountains);
  // (Its trough as wide as its glacier where it is fed.)
  let worn0: f32 = smoothstep(0.0, 0.3, (1.5 * reach - 1.0 - summer) / (1.5 * reach)) * smoothstep(0.15, 0.45, mountains);
  if (along <= 0.0 && worn0 <= 0.0) {
    return h;
  }
  var worn: f32 = 0.0;
  var inside: f32 = -3.0;
  // (Its end: a wall, or thin; its front, over some half a metre of its valley's fall, a cell of what draws it at least.)
  let over: f32 = (reach - 1.0 - summer) / max(fr.u_land.z, 1e-4);
  var ends: vec3f = vec3f(0.0);
  if (over > -3.0 * max(px, 0.5) && over < 400.0) {
    // (Only where the land before it is icy too: one that has run down into a green valley thins out there.)
    ends = glacierEnds_(q, px);
    ends.x *= smoothstep(0.0, 0.35, iceYears_(reach - 1.0));
  }
  // (By its ground without its small bumps: by them its line went out and back by metres from a point to the next. So wide, in its valley's fall there, as the land's points can follow:
  // lattice.wgsl `WALL_POINTS_`; half a metre of fall was one point where the valley is steep, and the wall a saw.)
  let apart: f32 = apart_(px);
  let front: f32 = over - glacierBumps_ - APRON_ - ends.z;
  let ramp: f32 = max(0.5, WALL_POINTS_ * apart * clamp(length(uphill_ + slopeWay_), 0.03, 0.9));
  // (Its lower blocks a step before the rest, each its own way before it: over some metres of fall it was a smooth ramp above the wall, as if snow had been blown on it.)
  let step_: f32 = 1.6 + 3.2 * fract(61.0 * ends.y);
  let wall: f32 = ends.x * mix(ends.y, 1.0, smoothstep(step_, step_ + ramp, front)) * smoothstep(0.0, ramp, front) * (1.0 - smoothstep(150.0, 400.0, over));
  // (All its ice begins at that wall, what lies before it snow on its floor: thinned out over that fall it was a ramp of ice as steep as the wall, half as high.)
  let foot: f32 = mix(1.0, smoothstep(0.0, ramp, front), smoothstep(0.0, 6.0, ends.x));
  // (Along its sides the same: so far out from such a wall, m, uneven, snow and what broke off it. Straight on its valley's gravel its foot was a row of teeth.)
  let shed: f32 = (11.0 + 8.0 * ends.z) * smoothstep(2.0, 12.0, ends.x) * (1.0 - smoothstep(150.0, 400.0, over));
  var before: f32 = 0.0;
  // (How far in that snow from its rim, m of its way to the wall; that, 0 to 1 at the wall.)
  var rim: f32 = 9.0;
  var nears: f32 = 0.0;
  var most: f32 = -30000.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    let W: f32 = r.y;
    if (W <= 0.0) {
      continue;
    }
    let wide: f32 = glacierWide(W, max(along, worn0));
    let x: f32 = abs(r.x) / wide;
    // (As far as three cells outside, its cold falling as evenly there: the corner of a cell across its edge, left out, was as warm as its land, and its edge in teeth.)
    if (abs(r.x) >= wide + shed + 3.0 * px) {
      continue;
    }
    let held: f32 = r.w * smoothstep(1.0, 3.0, W) * smoothstep(3.0, 8.0, 2.0 * wide / max(px, 1e-3)) * smoothstep(500.0, 1500.0, gate);
    worn = max(worn, held * worn0 * (1.0 - smoothstep(0.35, 1.0, x)));
    let most_: f32 = 20.0 + 0.65 * max(0.0, glacierDeep_ + 0.4 * mean_ + 20.0);
    let whole_: f32 = min(length(vec2f(foot * glacierThick(W, along), wall)), most_) * held;
    // (Closed to a point as it thins out under its last metres. As wide to its very end, a tongue up a river that is hardly one was a film a metre thick for kilometres, now ice and now
    // not, in blocks, its ground raised between them: ticket 300.)
    let closes: f32 = smoothstep(1.0, 4.0, max(whole_, ends.x * held));
    let thick: f32 = whole_ * closes;
    let iced: f32 = glacierWide(W, along) * closes;
    // (Ice from some 0.3 m of it on: from a metre, its ground was raised bare before it.)
    // (And none about its river's line once it has closed: a ribbon of it two cells wide went on up the stream.)
    let past: f32 = 3.0 * max(px, 0.5) * (1.0 - min(1.0, 4.0 * closes));
    let within: f32 = glacierIn(iced + shed - past - abs(r.x), reach - 1.0 - summer, max(thick + 0.7 * min(1.0, thick / 0.3), ends.x * held), px);
    inside = max(inside, within);
    // (Flat across, falling to its edges, there level with its ground: with a fold as sharp as its sides are steep, no mesh followed it, and its outline rose and
    // fell by half a metre from a point to the next, in teeth; over its ground as worn, below.)
    let in_: f32 = max(iced - abs(r.x), 0.0);
    let ice: f32 = 1.0 - in_ * in_ / max((in_ + max(0.08 * iced, 1.5 * apart)) * iced, 1e-3);
    let stands: f32 = thick * (1.0 - ice * ice * ice * ice);
    // (How far across the one whose ice stands highest there, outside them all the nearest: by which it is the furthest inside, told no further than some cells, it hung on
    // which came first.)
    let own: f32 = stands + min(0.0, iced - abs(r.x));
    if (own > most) {
      most = own;
      // (By how high the wall is, never yes or no: its snow ended along a line on brown rubble.)
      let aside: bool = shed > 0.5 && abs(r.x) > iced;
      before = select(select(0.0, smoothstep(4.0, 9.0, ends.x), front <= 0.0), 1.0, aside);
      rim = select(over / 0.6, iced + shed - abs(r.x), aside);
      nears = select(clamp(1.0 + front / APRON_, 0.0, 1.0), clamp((iced + shed - abs(r.x)) / max(shed, 0.5), 0.0, 1.0), aside);
      glacierAcross_ = clamp(r.x / max(iced, 1.0), -1.0, 1.0) * (1.0 - before);
    }
    glacierTop_ = max(glacierTop_, stands);
    glacierHolds_ = max(glacierHolds_, held * smoothstep(0.0, 0.5, in_ / max(iced, 1.0)));
  }
  // (Not down to its river's line, which rules its valley's floor: lined.wgsl.)
  let deep: f32 = min(TROUGH_, 0.85 * worn * max(0.0, fineRise_));
  let out: f32 = h - deep * letBe_(-deep, overLine_);
  glacierBed_ = out;
  glacierTop_ = select(-30000.0, glacierTop_ + out, glacierTop_ > 0.0);
  // (That snow's rim over some metres, not a cell: it ended in a row of teeth.)
  glacierCold_ = glacierKeeps(summer, min(inside, mix(3.0, rim, before)));
  glacierInside_ = inside;
  // (Told as far as a cell and a half outside too: worked out between the points of what draws it, the ice had a white rim there.)
  // (One that ends in a wall sheds what it carried there: less of it on its ice, all of it at the wall's foot, where its blocks lie: iceStands.wgsl iceBreaks_.)
  let clean: f32 = 0.3 * smoothstep(0.0, 12.0, ends.x) * smoothstep(-1.0, 1.0, front);
  glacierBare_ = select(0.0, mix(min(1.0 - along, 1.0 - clean), APRON_BARE_ + APRON_NEARS_ * nears, before), inside > -1.5);
  return out;
}

// A place of the land read for the far land's pages (its water `w`): how much of it is its ice, kept for glacierTongues; its salt: none on that ice, which tells how
// far across it is there (half of each was painted a salt lake's white).
fn glacierSalt_(w: vec4f) -> f32 {
  glacierRead_ = clamp(0.5 + glacierInside_, 0.0, 1.0);
  return select(w.z, 0.0, w.x < -60.0);
}

// How bare its ice is and how far across, told with a point of the land in the place of the water that is not there: how deep, 60 m under it (none, as anywhere dry) to 64; its salt (made/pieces
// waterPacked keeps both; ice.wgsl iceRead reads them). A place that has none of it is told as it was.
fn iceTold_(bare: f32, across: f32, salt: f32) -> vec4f {
  // (Never so little bare that it would be kept as dry land: how far across it was read as its salt there.)
  return vec4f(-60.0 - 4.0 * select(0.0, max(bare, 0.02), bare > 0.0), 0.0, select(salt, across, bare > 0.0), 0.0);
}

// Its ground once its rivers' beds are cut in (h), its glacier's ice over it where that stands higher: its water and its rivers under the ice, none
// seen; the warmth its map gives there as cold as the ice keeps it (some -8 °C of summer), so that its cover is ice near as far and nothing grows on it.
// still: whether the water there is a sea's or a lake's.
fn glacierOn(h: f32, still: bool) -> f32 {
  let told: vec4f = iceTold_(glacierBare_, glacierAcross_, lastWater.z);
  // (Down to its ground as it is cut at its edge: where a valley was cut beside it its ice ended in a plumb step, up to 77 m high.)
  var top: f32 = glacierTop_ - (1.0 - glacierHolds_) * max(0.0, glacierBed_ - h);
  // (Ice lies on the floor of a sea or a lake only where it is too heavy to float, 1.12 times as thick as that water is deep: it breaks off there. Told over any depth, a glacier went on
  // along the floor of a fjord, 425 m down, as dry ice level with the sea, its edges and its open cracks seen on the water: ticket 300.)
  if (still && lastWater.x > 0.0) {
    let thick: f32 = max(0.0, top - h);
    let lies: f32 = thick * smoothstep(0.0, 0.1 * (thick + lastWater.x), thick - 1.12 * lastWater.x);
    if (lies <= lastWater.x) {
      // (No colder for it there, but at its very edge.)
      lastMap.y -= glacierCold_ * (1.0 - smoothstep(0.0, 10.0, lastWater.x));
      lastWater.x -= lies;
      return h + lies;
    }
    top = h + lies;
  }
  if (top <= h) {
    // (Beside a river that runs bare there its ground is not told as its ice: nor as cold, or its banks were white as snow, in a string past a tongue's end.)
    lastMap.y -= glacierCold_ * (1.0 - smoothstep(-8.0, -5.0, lastWater.x));
    if (glacierBare_ > 0.0 && lastWater.x < -5.0) {
      lastWater = vec4f(told.x, lastWater.y, told.z, lastWater.w);
    }
    return h;
  }
  lastMap.y -= glacierCold_;
  lastWater = told;
  lastRivers = vec3u(0u);
  return top;
}
