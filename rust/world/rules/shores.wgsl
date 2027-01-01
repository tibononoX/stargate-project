//! uses: gullies, lattice, made/inputs, overBeds, relief, sheet, soils, sums, world

// The shore (rust-plan/20-the-ground, part 32). All of it lies in bands, by how far from the sea a place is: a face as steep as its sand is coarse, its flat top, first mounds, a dune along the
// shore with gaps the wind blew through it, a damp hollow, then the land as it was. No shoreline moves: each band begins where the land meets the sea. The waves, the foam and how far they
// run up are the water's (rust-plan/28-water).

// How high its flat top stands, m; how far behind it its dune's land goes back to its own, m.
const SHORE_TOP_: f32 = 2.1;
const SHORE_BACK_: vec2f = vec2f(70.0, 190.0);
// Higher than this it is none, m.
const SHORE_MOST_: f32 = 24.0;
// How much of a sand's shore a place is; how much of that is bare sand (`shoreMarks_`).
var<private> shoreBy_: f32 = 0.0;
var<private> shoreBare_: f32 = 0.0;
// How much of its land's own shapes it leaves there.
var<private> shoreLeft_: f32 = 1.0;

// Which shores are sand, in stretches of some km; not where its sea is frozen through the summer. summer: its warmest month, °C.
fn shoreLand_(p: vec2f, summer: f32) -> f32 {
  return smoothstep(0.40, 0.47, sheetBroad_(p, 2, 7411)) * smoothstep(2.0, 5.0, summer) * smoothstep(100.0, 400.0, sheetEdge_);
}

// Its land's height over the sea without the 0.8 m that `shored` heaps on it within a step of the water (made/relief.wgsl).
fn shoreOwn_(h: f32) -> f32 {
  return select((h - 0.8) / 0.98, 0.0697 * h, h < 0.86);
}

// The same land over the sea, those 0.8 m come by and by over some 8 m of its way: at once, they were a heap along every water's edge. own: as above; grade: how fast it climbs.
fn shoreUp_(own: f32, grade: f32) -> f32 {
  return own + 0.8 * (1.0 - exp_(-own / (8.0 * grade)));
}

// How steep its face is: fine sand 1 in 46 on the mean, coarser and steeper where the land behind climbs faster. climbs: how fast that is; some: its sand's own, 0 to 1.
fn shoreFace_(climbs: f32, some: f32) -> f32 {
  return clamp(1.15 * climbs, 0.045 / mix(0.72, 1.34, some), 0.15);
}
// How deep its sea is there, m, where its land has it so deep. `shored` lays up to 4 m more within a step of the water, a wall under it 170 m long (world 3000, 10.3207N 119.0068E): here the face goes
// on down, and those 4 m come by and by. climbs, some: as above.
fn shoreDown_(deep: f32, climbs: f32, some: f32) -> f32 {
  // (The land's own fall, from what `shored` made of it: s + 4 s / (1 + s).)
  let s: f32 = 0.5 * (deep - 5.0 + sqrt((deep - 5.0) * (deep - 5.0) + 4.0 * deep));
  let grade: f32 = max(climbs, 0.004);
  let long: f32 = 4.0 / max(shoreFace_(climbs, some) - grade, 0.02);
  // (On a steep coast too, and under a cliff over some 12 m of its way: at once, its water's edge ran in scallops from one of the land's points to the next, ticket 308.)
  return s + 4.0 * (1.0 - exp_(-s / (grade * mix(long, 12.0, smoothstep(0.35, 0.60, climbs)))));
}

// The gaps through its dune, a cell of 146 m each has one or none: .x how open, .y how much of the bare sand blown out behind it. up: the way inland; in_: how far past its top.
fn shoreGaps_(p: vec2f, up: vec2f, in_: f32) -> vec2f {
  const N: i32 = 7;
  let side: vec2f = vec2f(-up.y, up.x);
  let g: vec2f = p * (f32(N) / SHEET_);
  let o: vec2f = floor(g);
  let torn: vec2f = sheetSoft_(p, 49, 7401) - 0.5;
  var got: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let k: vec2i = vec2i(i % 3 - 1, i / 3 - 1);
    let r: vec4f = sheetFour_(sheetCell_.xy * N + vec2i(o) + k, 7402);
    if (r.z > 0.5) {
      continue;
    }
    let off: vec2f = p - (o + vec2f(k) + 0.2 + 0.6 * r.xy) * (SHEET_ / f32(N));
    let wide: f32 = 9.0 + 9.0 * r.w;
    let v: f32 = dot(off, side) + 9.0 * torn.x;
    let near: f32 = 1.0 - smoothstep(60.0, 85.0, abs(dot(off, up)));
    got.x = max(got.x, near * (1.0 - smoothstep(0.5, 1.3, abs(v) / (wide + 0.1 * max(in_, 0.0)))));
    let l: vec2f = vec2f((in_ - 52.0) / 26.0, v / (1.5 * wide));
    got.y = max(got.y, near * (1.0 - smoothstep(0.6, 1.0, length(l) + 0.5 * torn.y)));
  }
  return got;
}

// How much of it is a badland's bare side, told low and high at once (forms.wgsl `sidesTold_`): cut by itself, whatever its map's slope. Its map's told a level coast there, and a beach, a dune and
// 4 m more of sea were laid on a side of 40 degrees, each within a step: a waterline in scallops, its dark floor in teeth over it (ticket 308).
fn shoreSheer_() -> f32 {
  return smoothstep(0.1, 0.5, formLow_ + formHigh_ - 1.0) * step(0.4, min(formLow_, formHigh_));
}

// Its shape there: how high over the sea, m, from what it was without it (h), by points px apart. q, d: its step from the frame's middle, its way out; plants: how much holds its sand.
fn shoreOn_(h: f32, q: vec3f, d: vec3f, px: f32, plants: f32) -> f32 {
  shoreBare_ = 0.0;
  shoreLeft_ = 1.0;
  if (h == 0.0 || h > SHORE_MOST_ || h < -40.0) {
    return h;
  }
  // (How fast its land climbs from the sea: its map's own with the twenty-fifth of its hills that is left there. The widest hills' alone, smooth: with its ledges and its gullies
  // (`slopeWay_`) how far from the sea a place is leapt from one point to the next, a dune 4 m high at once.)
  let rises: vec3f = along_(uphill_ + 0.04 * hillsWay_);
  let climbs: f32 = length(rises);
  let p: vec2f = sheetAt_(q, d);
  let broad: vec2f = sheetSoft_(p, 9, 7403);
  let left_: f32 = shoreBy_ * (1.0 - lost(px, 90.0)) * (1.0 - shoreSheer_());
  if (h < 0.0) {
    // (Its sand goes on under the sea.)
    shoreBare_ = left_ * (1.0 - smoothstep(6.0, 14.0, -h)) * (1.0 - smoothstep(0.07, 0.14, climbs));
    return mix(-shoreDown_(-h, climbs, broad.x), h, shoreSheer_());
  }
  let grade: f32 = max(climbs, 0.004);
  let there: f32 = left_ * (1.0 - smoothstep(0.07, 0.14, climbs));
  let own: f32 = shoreOwn_(h);
  let bare: f32 = mix(shoreUp_(own, grade), h, shoreSheer_());
  if (there <= 0.0) {
    return bare;
  }
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(climbs, 1e-4), d) - p) / 8.0;
  // (Its points and its bays, 25 m apart; none where the points that draw it are too few.)
  let points: f32 = 5.0 * (sheetSoft_(p, 41, 7404).x - 0.5) * (1.0 - lost(px, 12.0));
  let a0: f32 = own / grade;
  let face: f32 = SHORE_TOP_ / shoreFace_(climbs, broad.x);
  let a: f32 = max(0.0, a0 + points * smoothstep(0.1, 0.6, a0 / face));
  let top: f32 = face + mix(14.0, 38.0, broad.y) * (1.0 - smoothstep(0.03, 0.08, climbs));
  let t: f32 = min(a / face, 1.0);
  let beach: f32 = SHORE_TOP_ * t * (0.86 + 0.14 * t) + 0.006 * max(a - face, 0.0);
  let in_: f32 = a - top;
  var dune: f32 = 0.0;
  var green: f32 = 0.0;
  if (in_ > -18.0) {
    let gap: vec2f = shoreGaps_(p, up, in_);
    let fine: f32 = 1.0 - lost(px, 9.5);
    let some: vec2f = sheetSoft_(p, 73, 7405) - 0.5;
    // (Four of the land's points wide at the least: its front would run in teeth.)
    let front: f32 = smoothstep(0.0, max(13.0, 4.0 * px), in_ + 5.0 * some.x);
    let back: f32 = 1.0 - smoothstep(14.0, 62.0, in_ + 14.0 * some.y);
    let high: f32 = 2.4 + 4.4 * sheetSoft_(p, 14, 7406).x + 2.2 * (sheetSoft_(p, 38, 7407).x - 0.5);
    let rough: f32 = 1.5 * fine * (sheetSoft_(p, 108, 7408).x - 0.5);
    let shut: f32 = 1.0 - 0.94 * gap.x;
    let mound: f32 = fine * smoothstep(0.52, 0.80, sheetSoft_(p, 157, 7409).x) * smoothstep(-16.0, -5.0, in_) * (1.0 - smoothstep(4.0, 16.0, in_)) * shut;
    // (Without plants to hold it no dune stands along a shore: its sand blows inland.)
    dune = plants * (front * shut * (high * back + rough * (0.35 + 0.65 * back)) + 0.8 * mound + 1.6 * gap.y * smoothstep(20.0, 40.0, in_));
    dune -= 0.5 * smoothstep(52.0, 80.0, in_) * (1.0 - smoothstep(95.0, 135.0, in_)) * (1.0 - gap.y);
    green = max(0.75 * smoothstep(0.1, 0.5, mound), smoothstep(0.25, 0.6, front + 0.35 * (sheetSoft_(p, 205, 7410).x - 0.5) * fine));
    green = mix(smoothstep(30.0, 60.0, in_), green, plants) * (1.0 - smoothstep(0.25, 0.6, gap.x) * (1.0 - smoothstep(50.0, 70.0, in_))) * (1.0 - smoothstep(0.05, 0.4, gap.y));
  }
  let gone: f32 = smoothstep(SHORE_BACK_.x, SHORE_BACK_.y, in_);
  shoreBare_ = smoothstep(0.1, 0.5, there) * (1.0 - green) * (1.0 - gone);
  shoreLeft_ = 1.0 - there * (1.0 - gone);
  let its: f32 = max(beach, own) + dune;
  return mix(bare, its, there * (1.0 - gone));
}

// Its marks, laid on the land's points last, after bare rock's: what is told of other forms goes as far as it reaches.
fn shoreMarks_() {
  formLow_ *= shoreLeft_;
  formHigh_ *= shoreLeft_;
  if (shoreBare_ > 0.1) {
    formLow_ = SHORE_TOLD_;
    formHigh_ = SLAB_FROM_ + (1.0 - SLAB_FROM_) * shoreBare_;
  }
}
