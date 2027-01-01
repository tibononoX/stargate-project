//! uses: badlands, creeps, gullies, dunes, lattice, meadows, meres, relief, savannas, sheet, slabs, sums, washes, woodland, world

// The land's own forms, 5 to 200 m across, by its climate, its slope and its water (rust-plan/20-the-ground, part 18; their figures: parts 19 to 23). They stand in the place of
// today's one net of frost and one of peat (made/relief.wgsl). Each tells how much higher it makes the land, and how low and wet, how high and dry a place lies by it: what its
// covers go by (made/cover.wgsl `formed_`), so its paint, its grass, its stones and its snow all follow. What is too fine for whoever asks gives its mean instead, by the
// climate and the slope alone (`formsMean_`): the far land has that, so nothing appears as one comes down.

// How low and wet, how high and dry the place read last lies by its forms, 0 to 1 each.
var<private> formLow_: f32 = 0.0;
var<private> formHigh_: f32 = 0.0;
// Whether the lake whose land it is has drained, 1 or 0 (thaw.wgsl).
var<private> formFloor_: f32 = 0.0;
// How much of a frozen plain the near ground's pixel is, for the share of its lakes its piece leaves out (meresPaint.wgsl).
var<private> plainHere_: f32 = 0.0;

// How much of each there is where its climate and its slope were told last (`formsTold_`): of a frozen plain, a moor, a mire of frozen mounds, a creeping hillside.
var<private> formsBy_: vec4f = vec4f(0.0);
// Of a stony desert (washes.wgsl), of a sand sea (dunes.wgsl).
var<private> desertBy_: f32 = 0.0;
var<private> sandSeaBy_: f32 = 0.0;
// Of a country that badlands eat (badlands.wgsl).
var<private> badBy_: f32 = 0.0;
// Of a savanna (savannas.wgsl).
var<private> savannaBy_: f32 = 0.0;
// Of a wood's floor (woodland.wgsl).
var<private> woodBy_: f32 = 0.0;
// Of a meadow or a steppe (meadows.wgsl).
var<private> meadowBy_: f32 = 0.0;
// Of a country the ice wore to its rock (slabs.wgsl).
var<private> slabBy_: f32 = 0.0;

// How much of a frozen plain a place is: its year's mean and its summer there, °C; its map's slope, squared (its hills it levels itself: `formsLevel_`).
fn frozenPlain_(mean: f32, summer: f32, flat_: f32) -> f32 {
  return world_.ownForms_ * (1.0 - smoothstep(-6.0, -3.0, mean)) * smoothstep(-2.0, 0.0, summer) * (1.0 - smoothstep(0.0012, 0.0064, flat_));
}

// How much of a moor of deep peat: where it is wet and cool all summer, never frozen through nor too cold for its moss, up to some 15 degrees steep. wets: how many times its dry edge it has of rain.
fn moor_(mean: f32, summer: f32, wets: f32, steep: f32) -> f32 {
  return smoothstep(1.5, 2.5, wets) * smoothstep(2.3, 3.3, summer) * (1.0 - smoothstep(9.0, 12.0, summer)) * smoothstep(-3.0, -1.0, mean) * (1.0 - smoothstep(0.04, 0.09, steep));
}

// All of them at a place. flat_: its map's slope, squared; steep: its hills' with it.
fn formsTold_(mean: f32, summer: f32, wets: f32, flat_: f32, steep: f32) {
  formsBy_ = vec4f(0.0);
  desertBy_ = 0.0;
  sandSeaBy_ = 0.0;
  badBy_ = 0.0;
  savannaBy_ = 0.0;
  woodBy_ = 0.0;
  meadowBy_ = 0.0;
  slabBy_ = 0.0;
  slabIs_ = 0.0;
  slabHigh_ = 0.0;
  if (world_.ownForms_ > 0.0) {
    desertBy_ = stonyDesert_(mean, wets, steep);
    sandSeaBy_ = sandSea_(wets, steep);
    badBy_ = badCountry_(mean, wets, steep);
    savannaBy_ = savannaLand_(mean, wets, flat_);
    woodBy_ = woodLand_(summer, wets, steep) * (1.0 - savannaBy_) * (1.0 - moor_(mean, summer, wets, steep));
    meadowBy_ = meadowLand_(summer, wets, steep) * (1.0 - savannaBy_) * (1.0 - woodBy_) * (1.0 - max(desertBy_, sandSeaBy_)) * (1.0 - moor_(mean, summer, wets, steep));
  }
  if (world_.ownForms_ > 0.0) {
    slabStands_ = slabStand_(steep);
    slabBy_ = slabLand_(mean, summer, wets, steep) * (1.0 - moor_(mean, summer, wets, steep)) * (1.0 - frozenPlain_(mean, summer, flat_)) * (1.0 - 0.8 * creeping_(mean, summer, wets, steep));
  }
  // (Where each of the four is none by its own rule, no sooner: cut off at a summer of 18 °C, a frozen plain with hot summers ended in a wall 11 m high along that line, ticket 203.)
  if (world_.ownForms_ <= 0.0 || summer < -2.0 || (mean > 0.5 && summer > 12.0)) {
    return;
  }
  let plain: f32 = frozenPlain_(mean, summer, flat_);
  formsBy_ = vec4f(plain, moor_(mean, summer, wets, steep), mounded_(mean, summer, wets, flat_), (1.0 - plain) * creeping_(mean, summer, wets, steep));
}

// How low and how high a place is told, so much of it bare peat: as both at once, their sum over one by as much as is bare (`formed_`, made/cover.wgsl), however little there is.
fn sidesTold_(low: f32, high: f32, bare: f32) -> vec2f {
  return mix(vec2f(low, high), vec2f(0.5 + 0.5 * bare), smoothstep(0.0, 0.1, bare));
}

// How much its hills are levelled there: a frozen plain's by its ice and its lakes, a mire's by its peat, a sand sea's by its sand; its small bumps, a moor's too.
fn formsLevel_() -> f32 {
  return max(max(0.85 * formsBy_.x, 0.8 * formsBy_.z), max(0.7 * sandSeaBy_, 0.6 * savannaBy_));
}

// The same at a place not told (`formsTold_`), on its level land: a small lake's middle, whose shore stands as high as the land round it (meres.wgsl).
fn levelsAt_(mean: f32, summer: f32, wets: f32, flat_: f32) -> f32 {
  return world_.ownForms_ * max(max(0.85 * frozenPlain_(mean, summer, flat_), 0.8 * mounded_(mean, summer, wets, flat_)), 0.6 * savannaLand_(mean, wets, flat_));
}

// How low and how high the ground lies by its forms on the mean.
fn formsMean_() -> vec2f {
  return formsBy_.x * vec2f(0.10, 0.13) + formsBy_.y * vec2f(0.04, 0.0) + formsBy_.z * vec2f(0.34, 0.16) + formsBy_.w * vec2f(0.05, 0.03) + desertBy_ * DESERT_MEAN_ + sandSeaBy_ * vec2f(SAND_FLOOR_, 0.0) + savannaBy_ * SAVANNA_MEAN_ + meadowBy_ * MEADOW_MEAN_ + woodBy_ * WOOD_MEAN_;
}

// Ground parted by frost into pieces of five or six sides, three cracks meeting: how far from the nearest crack, m; its own number, 0 to 1; its piece's; how far the next one is. Some cracks hardly
// opened (by their number). `n`: how many cells to the sheet's.
fn parted_(p: vec2f, n: i32, salt: i32) -> vec4f {
  let g: vec2f = p * (f32(n) / SHEET_);
  let o: vec2f = floor(g);
  let c0: vec2i = sheetCell_.xy * n + vec2i(o);
  let f: vec2f = g - o;
  var at: vec2f = vec2f(0.0);
  var own: vec2i = vec2i(0);
  var its: vec4f = vec4f(0.0);
  var best: f32 = 1e9;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let k: vec2i = vec2i(i % 3 - 1, i / 3 - 1);
    let r: vec4f = sheetFour_(c0 + k, salt);
    let m: vec2f = vec2f(k) + vec2f(0.25 + 0.5 * f32((c0.y + k.y) & 1), 0.5) + 0.52 * (r.xy - 0.5) - f;
    let d: f32 = dot(m, m);
    if (d < best) {
      best = d;
      at = m;
      own = k;
      its = r;
    }
  }
  var d1: f32 = 1e9;
  var d2: f32 = 1e9;
  var who: f32 = 0.0;
  var who2: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    if (i == 4) {
      continue;
    }
    let k: vec2i = own + vec2i(i % 3 - 1, i / 3 - 1);
    let r: vec4f = sheetFour_(c0 + k, salt);
    let m: vec2f = vec2f(k) + vec2f(0.25 + 0.5 * f32((c0.y + k.y) & 1), 0.5) + 0.52 * (r.xy - 0.5) - f;
    let a: f32 = fract(r.z + its.z);
    let across: vec2f = m - at;
    let d: f32 = 0.5 * dot(m + at, across) / length(across) * (SHEET_ / f32(n));
    if (d < d1) {
      d2 = d1;
      who2 = who;
      d1 = d;
      who = a;
    } else if (d < d2) {
      d2 = d;
      who2 = a;
    }
  }
  // (Where two are as near, the mean of both: no step from one to the other.)
  return vec4f(d1, mix(who, who2, 0.5 * (1.0 - smoothstep(0.0, 2.4, d2 - d1))), its.w, d2);
}

// The old dry plain: in patches of 100 to 600 m over a third of it, low domes with wide round troughs between; towards a patch's edge they narrow, lie shallower, and drop out one by one.
// A drained lake's floor (floor_, how much of one) parted all over, more finely, half as deep.
fn oldPlain_(p: vec2f, floor_: f32, px: f32) -> vec3f {
  let field: vec2f = sheetSoft_(p, 4, 7102);
  let patch_: f32 = smoothstep(0.52, 0.70, sheetField_(p, 4, 7101));
  let there: f32 = max(patch_, 0.6 * floor_);
  if (there <= 0.0) {
    return vec3f(0.0);
  }
  let q: vec2f = p + 7.0 * (sheetSoft_(p, 20, 7103) - 0.5) + 2.4 * (sheetSoft_(p, 73, 7104) - 0.5);
  let c: vec4f = parted_(q, 62, 7105);
  let open_: f32 = 1.0 - smoothstep(0.25, 0.75, c.y + 1.1 * (1.0 - there) - 0.25);
  // (No narrower than what draws it can hold, shallower for it by as much.)
  let own: f32 = mix(1.0, 3.6, open_ * there) * mix(0.8, 1.25, field.y);
  let wide: f32 = max(own, 1.5 * px);
  let x: f32 = clamp(c.x / wide, 0.0, 1.0);
  let cut: f32 = (1.0 - x * x) * (1.0 - x * x);
  let meets: f32 = 1.0 - smoothstep(2.5, 6.5, c.w);
  let deep: f32 = there * open_ * (0.62 + 0.4 * meets) * own / wide;
  let dome: f32 = there * (1.0 - exp2_(-c.x / 3.1)) * (0.4 + 1.1 * c.z);
  return vec3f(0.42 * dome - deep * cut, there * open_ * smoothstep(0.2, 0.75, cut) * own / wide, there * smoothstep(1.5, 5.5, c.x) * smoothstep(0.15, 0.8, c.z));
}

// A cut's section: how much of its depth it has so far from its middle, m; half as wide as that at its top and at its flat floor; its sides no narrower than what draws it can hold.
fn sided_(off: f32, top: f32, floor_: f32, px: f32) -> f32 {
  let side: f32 = max(top - floor_, 1.3 * px);
  return clamp((0.5 * (top + floor_ + side) - off) / side, 0.0, 1.0);
}

// A moor's gullies in its peat, in worn fields over a third of it: each runs down into the next, a net of some 27 m that gathers as a stream's does; a head half a metre deep and 2 m wide, where
// three have met some 2 m deep and 7 wide. Points strewn on the sheet, each running to whichever of its eight neighbours it falls to fastest, by the land's own slope and a broad swell of its own
// (a moor lies all but level); where two are as steep, both, each less, so that nothing jumps as the slope turns. Flat floors, most of them grown over; black sides. .x how high, m;
// .y how much of a floor; .z how much of a bare side: told as both low and high (made/cover.wgsl `formed_`).
const HAGS_: i32 = 32;
// Seven by seven of its points round a place, or nine by nine for ways whose sides reach over a whole cell (badlands.wgsl, washes.wgsl): told each function as its `net`, never kept in
// a variable of the module, which the processor holds eight of, one a place, and then looks up each point of the net eight times.
var<private> hagAt_: array<vec4f, 81>;
// How much the point i runs to its neighbour n, the steepest of its falls told.
fn hagRuns_(i: i32, n: i32, most: f32) -> f32 {
  let fall: f32 = hagFall_(i, n);
  return smoothstep(most - 0.012, most - 0.002, fall) * smoothstep(0.0, 0.006, fall);
}
fn hagFall_(i: i32, n: i32) -> f32 {
  return (hagAt_[i].z - hagAt_[n].z) / max(length(hagAt_[i].xy - hagAt_[n].xy), 0.05);
}
fn hagSteepest_(i: i32, net: i32) -> f32 {
  var most: f32 = 0.0;
  for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
    if (j != 4) {
      most = max(most, hagFall_(i, i + (j / 3 - 1) * net + j % 3 - 1));
    }
  }
  return most;
}
// The steepest fall of each point of the net but its border's, worked out once; and how many run into one of them, of those that begin (their number over `least`): asked for the few ways
// near enough alone, as the land's pieces are made by the processor, and all of them were five times as long to make by a wash's wider net.
var<private> hagSteep_: array<f32, 81>;
fn hagSteeps_(net: i32) {
  for (var i: i32 = 0; i < net * net + lattices.zero; i++) {
    let x: i32 = i % net;
    let y: i32 = i / net;
    hagSteep_[i] = 1e9;
    if (x > 0 && y > 0 && x < net - 1 && y < net - 1) {
      hagSteep_[i] = hagSteepest_(i, net);
    }
  }
}
fn hagInto_(i: i32, least: f32, net: i32) -> f32 {
  var into: f32 = 0.0;
  for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
    if (j != 4) {
      let from_: i32 = i + (j / 3 - 1) * net + j % 3 - 1;
      into += step(least, hagAt_[from_].w) * hagRuns_(from_, i, hagSteep_[from_]);
    }
  }
  return into;
}
// The points round a place on the sheet's net, each its place in cells from the place's own cell, how high it lies (cells) and its number. up: how the land rises there, on the sheet.
fn hagsRound_(c0: vec2i, up: vec2f, salt: i32, net: i32) {
  for (var i: i32 = 0; i < net * net + lattices.zero; i++) {
    let k: vec2i = vec2i(i % net, i / net) - net / 2;
    let r: vec4f = sheetFour_(c0 + k, salt);
    let at: vec2f = vec2f(k) + 0.5 + 0.62 * (r.xy - 0.5);
    hagAt_[i] = vec4f(at, dot(up, at) + 0.035 * r.z, r.w);
  }
}

fn hags_(q: vec3f, d: vec3f, p: vec2f, px: f32) -> vec3f {
  let some: f32 = smoothstep(0.46, 0.62, sheetField_(p, 2, 7111)) * (1.0 - lost(px, 9.0));
  if (some <= 0.0) {
    return vec3f(0.0);
  }
  let rises: vec3f = along_(slopeWay_);
  let steep: f32 = length(rises);
  let swell: vec3f = vec3f(sheetSoft_(p, 3, 7117).x, sheetSoft_(p + vec2f(12.0, 0.0), 3, 7117).x, sheetSoft_(p + vec2f(0.0, 12.0), 3, 7117).x);
  let bent: vec2f = p + 7.0 * (sheetSoft_(p, 70, 7115) - 0.5) + 1.6 * (sheetSoft_(p, 330, 7116) - 0.5);
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(steep, 1e-4), d) - p) * (steep / 8.0) + (9.0 / 12.0) * (swell.yz - swell.x);
  let wide: f32 = SHEET_ / f32(HAGS_);
  let g: vec2f = bent / wide;
  let o: vec2f = floor(g);
  let f: vec2f = g - o;
  hagsRound_(sheetCell_.xy * HAGS_ + vec2i(o), up, 7113, 7);
  // (How many run into each: one in four begins none of its own, but goes on with what comes to it, whoever sent it, so that none stops short.)
  var into: array<f32, 49>;
  for (var i: i32 = 0; i < 25 + lattices.zero; i++) {
    let me: i32 = (i / 5 + 1) * 7 + i % 5 + 1;
    let most: f32 = hagSteepest_(me, 7);
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      let n: i32 = me + (j / 3 - 1) * 7 + j % 3 - 1;
      if (j != 4) {
        into[n] += hagRuns_(me, n, most);
      }
    }
  }
  var deep: f32 = 0.0;
  var floor_: f32 = 0.0;
  var side: f32 = 0.0;
  var near: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let me: i32 = (i / 3 + 2) * 7 + i % 3 + 2;
    let most: f32 = hagSteepest_(me, 7);
    let own: f32 = max(step(0.25, hagAt_[me].w), min(1.0, into[me]));
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      let n: i32 = me + (j / 3 - 1) * 7 + j % 3 - 1;
      if (j == 4) {
        continue;
      }
      let runs: f32 = some * own * hagRuns_(me, n, most);
      let a: vec2f = hagAt_[me].xy;
      let way: vec2f = hagAt_[n].xy - a;
      let t: f32 = clamp(dot(f - a, way) / dot(way, way), 0.0, 1.0);
      let off: f32 = length(f - a - t * way) * wide;
      let met: f32 = smoothstep(0.0, 3.0, mix(into[me], max(into[n], 1.0), t));
      // (No narrower than what draws it can hold, shallower for it by as much: a row of beads else.)
      let wants_: f32 = mix(1.0, 3.4, met) * (0.4 + 0.6 * runs);
      let half_: f32 = max(wants_, 1.4 * px);
      let keeps_: f32 = wants_ / half_;
      let cut: f32 = sided_(off, half_ + 0.5, 0.5 * half_, px);
      deep = max(deep, runs * keeps_ * mix(0.6, 1.9, met) * cut);
      floor_ = max(floor_, runs * keeps_ * smoothstep(0.75, 1.0, cut));
      side = max(side, runs * keeps_ * (1.0 - abs(2.0 * cut - 1.0)));
      near = max(near, runs * exp2_(-(off / 9.0) * (off / 9.0)));
    }
  }
  // (Black peat on its floor too, over two thirds of it, moss and sedge on the rest: as drawn; all of it grown over, they were green strips.)
  let bare: f32 = 0.95 * (1.0 - smoothstep(0.55, 0.68, 0.7 * sheetSoft_(p, 41, 7118).x + 0.3 * sheetSoft_(p, 170, 7119).x));
  return vec3f(-deep - 0.3 * near, sidesTold_(floor_, 0.0, max(side * (1.0 - floor_), floor_ * bare)));
}

// What badlands make of it, so high by the rest: how high it is then, m; how low and how high it lies by them (`formLow_`, `formHigh_`).
fn badsOver_(high: f32, q: vec3f, d: vec3f, p: vec2f, edge_: f32, px: f32) -> f32 {
  // (Badlands are told from as far as their fields can be: past where a point can hold a rib, by their shares; past that by the mean of those.)
  let fields: f32 = badBy_ * edge_;
  let blurs_: f32 = lost(px, 1400.0);
  let inside: f32 = select(-1.0, badIn_(p, px), fields > 0.0);
  if (inside > -0.2 || (blurs_ > 0.0 && fields > 0.0)) {
    // (Gone before the land's points, or those its big forms are read by, stand too far apart to follow a crest.)
    let ribs: f32 = 1.0 - lost(px, 22.0);
    let much: f32 = mix(smoothstep(-0.2, 0.1, inside), BAD_SHARE_, blurs_);
    var its: vec3f = much * vec3f(-14.0, BAD_FLOOR_, BAD_SIDES_);
    if (ribs > 0.0) {
      its = mix(its, badlands_(q, d, p, inside, px), ribs);
    }
    // (None of them where the plain's own valleys lie lower already: laid over one, their crests stood at its rim's height again in a plumb wall of spikes, 18 m high.)
    let under_: f32 = high * (1.0 - fields) + fields * its.x;
    its = vec3f(its.x, its.yz * smoothstep(-0.2, 0.6, high - under_));
    // (Bare sides told as both, their sum over one by as much: `sidesTold_`.)
    let left_: f32 = 1.0 - fields * clamp(its.y + its.z, 0.0, 1.0);
    let bare: f32 = fields * its.z * (1.0 - its.y);
    let told: vec2f = vec2f(formLow_, formHigh_) * left_ + vec2f(fields * its.y, 0.0);
    let both: vec2f = mix(told, vec2f(0.5 + 0.5 * bare), smoothstep(0.0, 0.1, bare));
    formLow_ = both.x;
    formHigh_ = both.y;
    return min(high, under_);
  }
  return high;
}

// How much higher they make the land there, m, as `formsTold_` has them. q: its step from its frame's middle; d: its way out; px: how far apart what draws it has its points, m.
fn formsOf_(q: vec3f, d: vec3f, px: f32) -> f32 {
  let high: f32 = slabsOn_(openForms_(q, d, px), q, d, px);
  if (woodBy_ <= 0.0) {
    return high;
  }
  // (Over what else is there: woods give way to moors, savannas and creeping hillsides by degrees.)
  let left_: f32 = 1.0 - lost(px, 45.0);
  if (left_ <= 0.0) {
    return high + woodBy_ * WOOD_LIES_;
  }
  let p: vec2f = sheetAt_(q, d);
  let there: f32 = left_ * smoothstep(100.0, 400.0, sheetEdge_);
  let its: vec3f = woodland_(q, d, p, px);
  formLow_ = clamp(formLow_ + there * woodBy_ * (its.y - WOOD_MEAN_.x), 0.0, 1.0);
  formHigh_ = clamp(formHigh_ + there * woodBy_ * (its.z - WOOD_MEAN_.y), 0.0, 1.0);
  return high + woodBy_ * mix(WOOD_LIES_, its.x, there);
}

// Bare rock, laid on what else is there (slabs.wgsl); its marks later, `slabMarks_`.
fn slabsOn_(high: f32, q: vec3f, d: vec3f, px: f32) -> f32 {
  if (slabBy_ <= 0.0) {
    return high;
  }
  // (Its fields told from as far as they can be seen, its humps to some 25 km up; past each, its mean.)
  let p: vec2f = sheetAt_(q, d);
  // (Whole wherever its climate is a third its own: humps half as high had no broken side at all.)
  let there: f32 = smoothstep(0.08, 0.35, slabBy_) * mix(slabFields_(p), SLAB_SHARE_, lost(px, 1400.0));
  if (there <= 0.0) {
    return high;
  }
  let left_: f32 = smoothstep(100.0, 400.0, sheetEdge_) * (1.0 - lost(px, 60.0));
  var its: vec2f = vec2f(SLAB_LIES_, SLAB_BARE_ * there);
  if (left_ > 0.0) {
    its = mix(its, slabsLie_(p, there, px), left_);
  }
  // (Little of the others' low and high where it is: what lies between its humps is its own turf.)
  let less: f32 = 1.0 - smoothstep(0.0, 0.3, there);
  formLow_ *= less;
  formHigh_ *= less;
  slabIs_ = its.y;
  return high * (1.0 - 0.7 * there) + there * its.x;
}

// A meadow's valleys, laid on what else is there (meadows.wgsl), under the badlands that eat it.
fn meadowsOn_(high: f32, q: vec3f, d: vec3f, px: f32) -> f32 {
  if (meadowBy_ <= 0.0) {
    return high;
  }
  // (Where it lies on its sheet asked first: its edge is told by that alone, and was the place's before it.)
  let p: vec2f = sheetAt_(q, d);
  // (Wide enough to be told from some 40 km up; beyond, its mean.)
  let left_: f32 = (1.0 - lost(px, 110.0)) * smoothstep(100.0, 400.0, sheetEdge_);
  var its: vec3f = vec3f(MEADOW_LIES_, MEADOW_MEAN_);
  if (left_ > 0.0) {
    its = mix(its, meadows_(q, d, p, px), left_);
    formLow_ = clamp(formLow_ + meadowBy_ * (its.y - MEADOW_MEAN_.x), 0.0, 1.0);
    formHigh_ = clamp(formHigh_ + meadowBy_ * (its.z - MEADOW_MEAN_.y), 0.0, 1.0);
  }
  return high + meadowBy_ * its.x;
}

// The same of all but its woods.
fn openForms_(q: vec3f, d: vec3f, px: f32) -> f32 {
  formLow_ = 0.0;
  formHigh_ = 0.0;
  let plain: f32 = formsBy_.x;
  let moor: f32 = formsBy_.y;
  let mound: f32 = formsBy_.z;
  let creep: f32 = formsBy_.w;
  if (plain + moor + mound + creep + desertBy_ + sandSeaBy_ + badBy_ + savannaBy_ + woodBy_ + meadowBy_ <= 0.0) {
    return 0.0;
  }
  let on_: vec2f = formsMean_();
  formLow_ = on_.x;
  formHigh_ = on_.y;
  let deserts: bool = desertBy_ + sandSeaBy_ + badBy_ + savannaBy_ > 0.0;
  // (Its valleys at one place, under the badlands: asked for by each way out of here, the compiler copied them in four times over, 2027-01-01.)
  var high: f32 = 0.0;
  var p: vec2f = vec2f(0.0);
  var edge_: f32 = 0.0;
  // (The deserts by themselves: what they are made of is wide enough to be seen from far higher. Little else is where one is.)
  if (deserts) {
    p = sheetAt_(q, d);
    high = sandSeaBy_ * SAND_LIES_ + savannaBy_ * SAVANNA_LIES_;
    // (Where there is much sand and where little, the old flats and the young: told from as far as such a country can be seen, its rows and its beds long lost.)
    edge_ = smoothstep(100.0, 400.0, sheetEdge_);
    let wide_: f32 = edge_ * (1.0 - lost(px, 3000.0));
    var floor_: f32 = SAND_FLOOR_;
    var old_: f32 = DESERT_MEAN_.y;
    if (wide_ > 0.0 && sandSeaBy_ > 0.0) {
      floor_ = mix(SAND_FLOOR_, sandLeaves_(sandThere_(p)), wide_);
      formLow_ += sandSeaBy_ * (floor_ - SAND_FLOOR_);
    }
    if (wide_ > 0.0 && desertBy_ > 0.0) {
      old_ = mix(DESERT_MEAN_.y, oldLies_(oldThere_(p)), wide_);
      formHigh_ += desertBy_ * (old_ - DESERT_MEAN_.y);
    }
    let shown_: f32 = 1.0 - lost(px, 100.0);
    if (shown_ > 0.0) {
      let there: f32 = shown_ * edge_;
      if (desertBy_ > 0.0) {
        let its: vec3f = washes_(q, d, p, px);
        formLow_ += there * desertBy_ * (its.y - DESERT_MEAN_.x);
        formHigh_ += there * desertBy_ * (its.z - old_);
        high += there * desertBy_ * its.x;
      }
      if (sandSeaBy_ > 0.0) {
        let its: vec3f = dunes_(p, px);
        formLow_ += there * sandSeaBy_ * (its.y - floor_);
        formHigh_ += there * sandSeaBy_ * its.z;
        high += there * sandSeaBy_ * (its.x - SAND_LIES_);
      }
      if (savannaBy_ > 0.0) {
        let its: vec3f = savannas_(q, d, p, px);
        formLow_ += there * savannaBy_ * (its.y - SAVANNA_MEAN_.x);
        formHigh_ += there * savannaBy_ * (its.z - SAVANNA_MEAN_.y);
        high += there * savannaBy_ * (its.x - SAVANNA_LIES_);
      }
    }
  } else if (plain + moor + mound + creep > 0.0 && lost(px, 16.5) < 1.0) {
    high = others_(q, d, px);
  }
  high = meadowsOn_(high, q, d, px);
  if (deserts) {
    high = badsOver_(high, q, d, p, edge_, px);
    formLow_ = clamp(formLow_, 0.0, 1.0);
    formHigh_ = clamp(formHigh_, 0.0, 1.0);
  }
  return high;
}
// Its plains, its moors, its mounds and its creeping slopes (formsBy_), where there is any of them and one is near enough.
fn others_(q: vec3f, d: vec3f, px: f32) -> f32 {
  let plain: f32 = formsBy_.x;
  let moor: f32 = formsBy_.y;
  let mound: f32 = formsBy_.z;
  let creep: f32 = formsBy_.w;
  let left_: f32 = 1.0 - lost(px, 16.5);
  let p: vec2f = sheetAt_(q, d);
  let edge: f32 = smoothstep(100.0, 400.0, sheetEdge_);
  var its: vec3f = vec3f(0.0);
  if (plain > 0.0) {
    let floor_: f32 = formFloor_ * mereHeld_ * smoothstep(0.0, 8.0, -mereOff_);
    its = plain * oldPlain_(p, floor_, px);
    its.y = max(its.y, 0.6 * floor_ * plain);
    its.z *= 1.0 - floor_;
  }
  if (moor > 0.0) {
    let cut: vec3f = moor * hags_(q, d, p, px);
    its += cut;
  }
  if (mound > 0.0) {
    its += mound * palsas_(p, px);
  }
  if (creep > 0.0) {
    its += creep * tongues_(p, q, d, px);
  }
  its *= edge;
  formLow_ = mix(formLow_, min(its.y, 1.0), left_);
  formHigh_ = mix(formHigh_, min(its.z, 1.0), left_);
  return left_ * its.x;
}
