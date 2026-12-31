//! uses: falls, iceWalls, kit, lattice, made/blocks, made/inputs, made/look, made/pieces, made/turf

// How ice looks, from the air to one's feet (rust-plan/20, part 15; the owner, 2026-12-24: "Ice can get some improvements"): it was one flat white. A glacier's
// tongue is bare in summer under its snow line: blue-grey, dust in long streaks down it, bands of stones along it that follow its bends, stones down its two
// sides and over its snout; its crevasses, in sets where it falls steeply, lie across the way it falls. Over the snow line, snow in soft drifts, some of those
// crevasses showing through. Each part goes to its own mean as it gets smaller than a pixel.

// How bare the ice is there, 0 at its snow line to 1 at its snout; how far across its tongue it is, from -1 at one side to 1 at the other (2: not told).
var<private> bareIce_: f32 = 0.0;
var<private> acrossIce_: f32 = 2.0;
// How dry it is there, 0 to 1: a cold desert's ice is swept by its wind, packed snow and grit over it (none where no water is).
var<private> iceDry_: f32 = 0.0;
// What lies on the ice there, left by iceSeen_: how much is weathered, clear, dusty ice (the ground's kinds 11, 12, 13: draw/shaders/ground); the rest is snow.
var<private> iceGrounds_: vec3f = vec3f(0.0);
// Clear ice's own colour, its thin frost with it: deep blue from the air, where nothing is seen into it.
const ICE_CLEAR_: vec3f = vec3f(0.16, 0.42, 0.52);
// How bare its ice is where clear ice begins.
const ICE_CLEARS_: f32 = 0.12;

// How much of the pixel is a wall of ice, left by iceWall_: no snow of its season lies on one.
var<private> iceWalled_: f32 = 0.0;
// How steep the ground itself is there, a slope: its finest known, not its big forms alone.
var<private> iceFalls_: f32 = 0.0;
// How high it lies, m, as its wall's beds are told (the near land's: far, no wall is painted).
var<private> iceHigh_: f32 = 0.0;
// Broken ice, as made/pass_pack keeps a pixel of it: how much of the sun comes to it (under 0: it is none); how deep in a crack it is, m; on a wall how far its block stands back,
// under 0; which way it faces.
var<private> iceCut_: f32 = -1.0;
var<private> iceDown_: f32 = 0.0;
// How much of it no hill keeps from it.
var<private> iceHills_: f32 = 1.0;
var<private> iceOut_: vec3f = vec3f(0.0, 1.0, 0.0);
fn cutRead_(v: u32, down: f32) {
  if ((v >> 19u) <= ICE_PACKED_ && (v & CUT_BITS_) != 0u) {
    iceCut_ = f32((v & CUT_BITS_) - 1u) / 14.0;
    iceDown_ = down;
  }
}
fn iceSteep_(n: vec3f) -> f32 { return length(n.xz) / max(n.y, 0.05); }
// Read from what a point of the land tells of its water (glaciers.wgsl iceTold_); `rain`: its climate's, m a year; `n`: its way up, its finest.
fn iceRead(rain: f32, n: vec3f) {
  iceOut_ = n;
  iceFalls_ = iceSteep_(n);
  iceWalled_ = 0.0;
  iceDry_ = 1.0 - smoothstep(0.2, 0.45, rain);
  let on: bool = pieceWater_.x < -60.02;
  bareIce_ = select(0.0, clamp(0.25 * (-60.0 - pieceWater_.x), 0.0, 1.0), on);
  acrossIce_ = select(2.0, pieceWater_.z, on);
  if (on) {
    pieceWater_.z = 0.0;
  }
}
// How much warmer the place of a bared ice is than the ice keeps it (glaciers.wgsl: -8 °C of summer; from -1 at its snow line to some 4 more at its snout), °C:
// what its season's snow goes by, or it would lie there all summer.
// `iced`: how much of it ice covers. (Beside its cover too, all along it: the cold goes on some metres past that, and snow lay there in a row of white teeth along both sides of a
// tongue of ice, ticket 287. A third of it there, as little of the cold as is left: more would bare a rim round ice that lies in snow.)
fn iceWarms_(iced: f32) -> f32 { return smoothstep(0.0, mix(0.025, 0.1, iced), bareIce_) * mix(0.35, 1.0, iced) * (7.0 + 5.0 * bareIce_ + 6.0 * iceFoot_()); }
// Its very end, 0 to 1: the last metres of its valley's fall, or what lies before the wall it ends in: rubble. (Its snow, its clear ice and its dirt met there in hard
// patches, by the lumps its edge is broken with: iceEdge_, 5 °C either way, which `iceWarms_` is over there.)
fn iceFoot_() -> f32 { return max(smoothstep(0.93, 0.985, bareIce_), iceBorder_); }
// How near its border it is, 0 to 1 (iceEdge_).
var<private> iceBorder_: f32 = 0.0;
// The way up its ground's paint is laid by, seen from above or from its sides: its big forms' (`mesh`), but its own face's (`n`) where that is steep, which those are too wide
// to have. By the big forms alone the wall of a gully had its grass and stones pulled long down it (ticket 124); a wall of ice its paint, kept as seen from straight above, hung
// down it in hairs, and in white panels where it leans back, snow lying before it. Softly, the small bumps' leans (under some 25 degrees) let be.
fn paintFacing_(mesh: vec3f, n: vec3f) -> vec3f {
  if (bareIce_ > 0.004 && n.y < 0.7 * mesh.y) {
    return n;
  }
  return normalize(mix(mesh, n, 1.0 - smoothstep(0.78, 0.90, n.y)));
}

// A noise of the globe's, about 0, by the number of its size (lattice.wgsl SIZE_ALL_).
fn iceNoise_(i: i32, q: vec3f, n: i32, px: f32) -> f32 {
  return softFrom_(latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], q, n, px, 0), SIZE_ALL_[i], px).x - 0.5;
}
// How much warmer or colder than told a place by its edge is, °C: some 6 °C are lost across one cell of what draws the land there, and ice begins within a tenth of
// one, so that its edge ran straight from side to side of each triangle, in a row of teeth on a rock's foot. Ragged by lumps of 13 m, of 3 and under a metre, it goes
// further than a cell to either side and follows none of them (by the two smaller alone, a third of a cell: its teeth were seen still); none far inside it or out of it are cold or warm enough to change.
// `summer`: as cold as it is kept there, °C: none of it where that is by two cells inside (glaciers.wgsl glacierKeeps, -8 there), where a wall of it stands too: its land's gravel
// showed through in patches all over it, and in teeth down its cliffs.
fn iceEdge_(q: vec3f, p: vec2f, px: f32, summer: f32) -> f32 {
  iceBorder_ = 0.0;
  // (A wall of it is ice to its foot: its triangles hang from ice down to the ground before it, and the warmth told between the two had half of each clear ice, snow or gravel laid
  // as on level ground, hung down it in flat panels.)
  if (iceCut_ >= 0.0 && iceFalls_ > 0.9) {
    return min(0.0, -9.0 - summer);
  }
  if (bareIce_ < 0.004) {
    return 0.0;
  }
  let fine: f32 = mix(same(p / 0.9, 4709), 0.5, lost(px, 0.9)) - 0.5;
  let broken: f32 = clamp(18.0 * iceNoise_(2, q, 4711, px) + 14.0 * iceNoise_(3, q, 4710, px) + 3.5 * fine, -5.0, 5.0);
  iceBorder_ = smoothstep(-6.5, -3.5, summer + 0.4 * broken) * smoothstep(0.3, 0.6, bareIce_);
  return smoothstep(0.0, 0.1, bareIce_) * smoothstep(-7.8, -5.0, summer) * broken;
}
// A place by the `k`th of sixteen ways round: m along it, m to its left.
fn iceWay_(p: vec2f, k: i32) -> vec2f {
  let a: f32 = 0.39269908 * f32(k);
  return vec2f(cos(a) * p.x + sin(a) * p.y, cos(a) * p.y - sin(a) * p.x);
}
// Crevasses across that way: one a cell of 34 by 110 m at most, whole within the four cells nearest, drawn out to nothing at both ends, bowed a little, their lips
// broken; .x how much of a pixel one is, .y how deep its blue is there, 0 at its lips to 1. `by`: how wide they open there, 0 to 1 (they close: never seen half through).
fn crevasses_(p: vec2f, k: i32, by: f32, px: f32) -> vec2f {
  var most: vec2f = vec2f(0.0);
  if (by <= 0.02) {
    return most;
  }
  let g: vec2f = vec2f(34.0, 110.0);
  let r: vec2f = iceWay_(p, k);
  let at: vec2i = vec2i(floor(r / g - 0.5));
  let near: f32 = 1.0 - lost(px, 1.6);
  for (var i: i32 = 0; i < 4; i++) {
    let c: vec3i = vec3i(at + vec2i(i & 1, i >> 1u), k);
    if (lookHash_(c, 4731) > 0.8) {
      continue;
    }
    let off: vec2f = r - (vec2f(c.xy) + vec2f(lookHash_(c, 4732), lookHash_(c, 4733))) * g;
    let far: f32 = off.y / (g.y * (0.18 + 0.32 * lookHash_(c, 4734)));
    var w: f32 = by * (0.5 + 1.6 * pow(lookHash_(c, 4735), 2.0)) * (1.0 - far * far);
    if (w <= 0.03) {
      continue;
    }
    let side: f32 = off.x + (6.0 * lookHash_(c, 4736) - 3.0) * far * far + 1.5 * (same(vec2f(off.y / 9.0, f32(c.x)), 4737) - 0.5);
    let from_: f32 = abs(side);
    if (near > 0.0) {
      // (Each lip by itself: pieces of a stride broken off it, and of a hand.)
      let lip: f32 = 2.0 * f32(c.x) + step(0.0, side);
      w *= 1.0 + near * (1.1 * (same(vec2f(off.y / 1.6, lip), 4738) - 0.5) + 0.45 * (same(vec2f(off.y / 0.37, lip), 4739) - 0.5));
    }
    let e: f32 = 0.5 * px + 0.02 + 0.03 * w;
    let cover: f32 = (1.0 - smoothstep(w - e, w + e, from_)) * min(1.0, 2.0 * w / max(px, 1e-3));
    if (cover > most.x) {
      // (Less in a narrow one; seen whole in a pixel or two, its mean.)
      let down: f32 = smoothstep(0.0, 0.75, 1.0 - from_ / max(w, 1e-3)) * smoothstep(0.05, 0.9, w);
      most = vec2f(cover, mix(down, 0.45, smoothstep(0.3, 1.0, px / w)));
    }
  }
  return most;
}
// Dust drawn out down that way, 0 to 1, its mean a half.
fn iceDust_(p: vec2f, k: i32, px: f32) -> f32 {
  let r: vec2f = iceWay_(p, k);
  return mix(0.65 * same(r / vec2f(170.0, 11.0), 4741) + 0.35 * same(r / vec2f(60.0, 3.6), 4742), 0.5, lost(px, 9.0));
}

// The way up by which its ground's cover is told: a glacier's own wall is no rock face, nor too steep for its ice; and it is as its land's big forms lie, not as it faces:
// far from the equator a wall that faced the sun was told too warm for ice, so that one panel in two of a crack was white with its season's snow.
fn iceLevel_(n: vec3f) -> vec3f {
  if (bareIce_ < 0.004 || n.y > 0.96) {
    return n;
  }
  let big: vec3f = normalize(v_out);
  let leans: vec3f = select(big, vec3f(big.xz * (0.391918 / max(length(big.xz), 1e-3)), 0.92), big.y < 0.92);
  return normalize(mix(leans, n, smoothstep(0.92, 0.96, n.y)));
}
// How much of the pixel is a wall of it, where a glacier ends or a crack is open (I6, I7). `falls`: how steep its land's big forms are.
fn iceWallThere_(px: f32, falls: f32) -> f32 {
  // (Followed on by the pixel's own way: all of it but what faces up, where snow lies.)
  if (iceCut_ >= 0.0) {
    // (Down in a crack all of it: the snow on each ledge was a white flake.)
    return max(smoothstep(0.7, 1.3, iceFalls_) * (1.0 - smoothstep(8.0, 14.0, px)), smoothstep(0.3, 1.0, iceDown_));
  }
  // (A glacier's or a crack's alone, which are told; on a world with no water nothing is, and any face so steep is its ice's. By how much steeper than its land's big forms;
  // a crack's, told as little bare as can be, from its very lip; and any so steep that nothing lies on it: a high one makes its big forms steep too.)
  let more: f32 = iceFalls_ - falls;
  let own_wall: f32 = mix(smoothstep(0.08, 0.32, more), smoothstep(0.4, 0.85, more), smoothstep(0.024, 0.05, bareIce_));
  // (And sooner from the snow before a wall up onto its face: so little bare there, the lower half of it hung in white panels.)
  let up_from: f32 = smoothstep(0.05, 0.1, bareIce_) * (1.0 - smoothstep(0.25, 0.5, bareIce_)) * smoothstep(0.15, 0.4, more);
  let told: f32 = max(smoothstep(0.004, 0.016, bareIce_) * max(own_wall, smoothstep(mix(1.0, 0.5, up_from), mix(1.5, 0.85, up_from), iceFalls_)), isDry() * smoothstep(1.0, 1.6, iceFalls_));
  // (Its border's own step, a metre or so high, is none: it was a row of blue teeth, one to each cell of its mesh.)
  return told * (1.0 - iceBorder_) * (1.0 - smoothstep(8.0, 14.0, px));
}
// Its own colour, by the blocks it is broken in (iceWalls.wgsl), each its own tone, its bed slid a little from the next's; the years' snows one bed on another, straight, the dust of
// a dry one a thin grey line, broken here and there; blue where it broke lately and where it stands back, white where the sun has eaten it. A crack's: snow at its lip, then blue.
fn iceWall_(q: vec3f, p: vec2f, px: f32) -> vec3f {
  let at: vec3f = vec3f(p.x, iceHigh_, p.y);
  let b: IceBlock_ = iceBig_(at - 0.08 * iceOut_);
  let chip: IceBlock_ = iceChip_(at + 0.4 * iceOut_);
  let blocks: f32 = 1.0 - lost(px, BLOCK_WIDE_);
  let chips: f32 = 1.0 - lost(px, CHIP_WIDE_);
  let own: f32 = fract(b.back * 41.0);
  let slid: f32 = blocks * (own - 0.5);
  let bed: f32 = (iceHigh_ + 0.045 * p.x + 0.03 * p.y + 1.1 * slid) / 1.35;
  let row: i32 = i32(floor(bed));
  let this_: f32 = lookHash_(vec3i(row, 0, 1), 6086);
  let layer: f32 = (mix(this_, lookHash_(vec3i(row + 1, 0, 1), 6086), smoothstep(0.82, 1.0, fract(bed))) - 0.5) * (1.0 - lost(px, 1.35));
  let lumps: f32 = iceNoise_(3, q, 6089, px);
  let crack: bool = iceDown_ > 0.0;
  // (How white: all of it at a crack's lip, none ten metres down.)
  let lip: f32 = exp(-max(iceDown_ - 0.6, 0.0) / 3.2);
  let mine: f32 = select(0.72, 1.15 * lip, crack);
  let eaten: f32 = clamp(mine + 0.32 * layer + 0.5 * slid + 0.3 * chips * (chip.back - 0.5) + 0.45 * iceNoise_(22, q, 6088, px) + 0.25 * lumps + select(0.14 * iceDown_, 0.0, crack), 0.0, 1.0);
  // (One bed in three or so has its line, 4 to 14 cm thick, each as dark as its year was dry; as wide as a pixel at least, as much paler; a stain in the ice beside it.)
  let dry_: f32 = smoothstep(0.62, 1.0, lookHash_(vec3i(row, 1, 1), 6086));
  let thin: f32 = mix(0.03, 0.08, lookHash_(vec3i(row, 2, 1), 6086));
  let seen: f32 = max(thin, 0.75 * px);
  let off: f32 = abs(fract(bed) - 0.5 - 0.10 * lumps);
  let dust: f32 = dry_ * (0.5 * smoothstep(-0.32, 0.02, lumps) * (thin / seen) * (1.0 - smoothstep(0.5 * seen, seen, off)) + 0.10 * (1.0 - smoothstep(0.04, 0.34, off))) * (1.0 - lost(px, 1.35));
  let ice: vec3f = mix(select(vec3f(0.31, 0.55, 0.65), vec3f(0.10, 0.36, 0.54), crack), vec3f(0.81, 0.88, 0.91), eaten);
  // (Dark in the gaps between them, some wide, most a line.)
  let wide: f32 = mix(0.05, 0.4, own * own);
  let shut: f32 = 0.6 * blocks * (1.0 - smoothstep(0.3 * wide, wide + px, b.gap)) * min(1.0, wide / max(px, 1e-3)) + 0.16 * chips * (1.0 - smoothstep(0.0, 0.07 + px, chip.gap));
  return mix(ice, vec3f(0.30, 0.33, 0.34), dust) * mix(vec3f(1.0), vec3f(0.30, 0.52, 0.62), min(shut, 0.75));
}
// Down in a crack: what light there is came through the ice, blue, then none.
fn iceDark_(c: vec3f) -> vec3f {
  if (iceCut_ < 0.0) {
    return c;
  }
  if (iceDown_ <= 0.0) {
    return c * (1.0 + 0.16 * iceDown_);
  }
  let blue: vec3f = mix(vec3f(0.10, 0.42, 0.62), vec3f(1.0), exp(-iceDown_ / 12.5));
  return c * mix(vec3f(1.0), blue, smoothstep(0.3, 3.0, iceDown_)) * mix(0.025, 1.0, exp(-max(iceDown_ - 2.0, 0.0) / 16.0));
}
// How far off its own place what stands in the sun's way is asked for, m, in the eye's axes: out over its lip, or before its wall; and how much of the sun comes to it there.
fn iceOver_(way: vec3f) -> vec3f {
  return select(vec3f(0.0), select(-3.0 * way, vec3f(0.0, 1.5 + 1.5 * iceDown_, 0.0), iceDown_ > 0.0), iceCut_ >= 0.0);
}
fn iceSunned_() -> f32 { return select(1.0, iceCut_, iceCut_ >= 0.0); }
// What comes out of its wall besides: lit from inside, by the sun after so much ice, blue the longer its way, and by the sky; the sky again off a face seen from low over it.
fn iceGlow_(l: Falls_, n: vec3f, look: vec3f) -> vec3f {
  if (iceCut_ < 0.0 || iceWalled_ <= 0.0) {
    return vec3f(0.0);
  }
  let deep: f32 = mix(0.4, 3.6, smoothstep(0.5, -0.6, dot(n, l.to)));
  let toward: f32 = max(-dot(look, l.to), 0.0);
  let dim: f32 = exp(-max(iceDown_, 0.0) / 9.0);
  let glow: vec3f = exp(-vec3f(1.15, 0.30, 0.22) * (deep + 0.35)) * (select(0.09, 0.13, iceDown_ > 0.0) + 0.4 * toward * toward) * smoothstep(-0.02, 0.06, l.to.y) * mix(0.45, 1.0, iceCut_);
  let low: f32 = pow(1.0 - clamp(dot(n, look), 0.0, 1.0), 5.0);
  return iceWalled_ * dim * (l.direct * iceHills_ * glow * vec3f(0.55, 0.95, 1.0) + l.ambient * (0.3 * vec3f(0.03, 0.40, 0.62) + 0.3 * low));
}

// How much of a tongue is under stones there (x), and under what its valley's sides shed along its very edge, of their own colour (y): `lumps`, `fine`, `crumbs`, what breaks them.
fn iceStrewn_(q: vec3f, px: f32, lumps: f32, fine: f32, crumbs: f32) -> vec2f {
  let ragged: f32 = 0.05 * iceNoise_(1, q, 4705, px) + 0.04 * fine;
  let x: f32 = acrossIce_ + ragged;
  let e: f32 = max(0.012, px / 300.0);
  let one: f32 = abs(x + 0.3 - 0.6 * iceNoise_(7, q, 4706, px));
  let two: f32 = abs(x - 0.28 - 0.6 * iceNoise_(7, q, 4707, px));
  var stones: f32 = max(1.0 - smoothstep(0.06 - e, 0.06 + e, one), 0.8 * (1.0 - smoothstep(0.035 - e, 0.035 + e, two)));
  stones = max(stones, smoothstep(0.74, 0.94, abs(acrossIce_) + 2.0 * ragged)) * smoothstep(0.03, 0.3, bareIce_);
  // (Its snout under what it carried; all of it in heaps, ice between them.)
  stones = max(stones, 0.85 * smoothstep(0.72, 0.98, bareIce_ + lumps));
  stones *= mix(smoothstep(-0.34, 0.1, fine + 0.6 * crumbs), 0.75, lost(px, 6.0));
  // (At its foot nearly all, a little ice seen between.)
  stones = max(stones, iceFoot_() * (0.74 + 0.26 * smoothstep(-0.3, 0.2, fine + crumbs)));
  let edge: f32 = smoothstep(0.93, 1.0, abs(acrossIce_) + ragged) * smoothstep(0.03, 0.3, bareIce_);
  return vec2f(max(stones, edge), edge);
}

// `q`: the planet's point; `p`: the chart's; `lean`: how its big forms lean there, along the chart's axes, a slope (none: not told); `snowed`: how much snow of
// its season lies on it, 0 to 1.
fn iceSeen_(q: vec3f, p: vec2f, lean: vec2f, px: f32, stone: vec3f, snowed: f32) -> vec3f {
  // (A wall first: where it is all of the pixel nothing else of the ice is worked out, or walls cost 3 ms of a frame.)
  let falls: f32 = length(lean);
  let wall: f32 = iceWallThere_(px, falls);
  iceWalled_ = wall;
  // (Asked for at one place: each is a whole copy of it in every program.)
  var walled: vec3f;
  if (wall > 0.0) { walled = iceWall_(q, p, px); }
  if (wall >= 1.0) {
    iceGrounds_ = vec3f(1.0, 0.0, 0.0);
    return walled;
  }
  let wide: f32 = iceNoise_(13, q, 4701, px);
  let mid: f32 = iceNoise_(21, q, 4702, px);
  let small: f32 = iceNoise_(22, q, 4703, px);
  // (Snow: soft drifts, a hint of blue in what lies low.)
  var c: vec3f = fr.u_snow * (1.0 + (0.09 * wide + 0.06 * mid + 0.04 * small) * vec3f(1.15, 1.0, 0.85));
  // (The two of sixteen ways nearest the one it falls: nothing turns with the ground's own slopes, which would bend it.)
  let turn: f32 = 2.5464791 * atan2(lean.y, lean.x) + 16.0;
  let k: i32 = i32(floor(turn));
  let between: f32 = fract(turn);
  let near: f32 = smoothstep(0.3, 0.7, between);
  let told: bool = falls > 1e-3;
  // (Where its wind scours it, long soft patches: grit and grey ice through the packed snow, a little darker.)
  let swept: f32 = iceDry_ * smoothstep(-0.05, 0.2, 0.7 * wide + 0.6 * mid + 0.2 * small) * (1.0 - snowed);
  c *= 1.0 - 0.1 * swept;
  // (With no air no snow falls: its ice is as old as its land, greyer, its world's own dust on it in wide soft reaches.)
  var aged: f32 = 0.0;
  if (isDry() > 0.5 && world_.craterRule_.x > 0.0 && world_.craterRule_.y < 1e-3) {
    aged = clamp(0.2 + 0.7 * wide + 0.5 * mid + 0.3 * small, 0.03, 0.55);
    c = mix(c * vec3f(0.80, 0.825, 0.86), mix(vec3f(0.40, 0.40, 0.40), stone, 0.5), aged);
  }
  // (Its edges and its streaks' are broken by crumbs of 3 m: by the noises of 13 and 25 m, whose cells are square, they were in squares and lozenges.)
  var crumbs: f32 = 0.0;
  if (bareIce_ >= 0.004) {
    crumbs = iceNoise_(3, q, 4708, px);
  }
  // (None by a crack in snow, told as bare as ice is at the least: iceOpens.wgsl.)
  // (Near its snow line snow lies on it in drifts along its wind, longer than wide: in patches as wide as long it looked like camouflage from the air.)
  var drifts: f32 = 0.0;
  if (bareIce_ >= 0.004 && px < 17.0) {
    let w: vec2f = vec2f(dot(p, vec2f(0.110, 0.994)), dot(p, vec2f(-0.994, 0.110)));
    drifts = 0.62 * mix(same(w / vec2f(88.0, 17.0), 4761), 0.5, lost(px, 17.0)) + 0.38 * mix(same(w / vec2f(29.0, 6.5), 4762), 0.5, lost(px, 6.5)) - 0.5;
  }
  let open_: f32 = smoothstep(0.04, 0.2, bareIce_ + 0.35 * wide + 0.45 * drifts + 0.05 * crumbs) * smoothstep(0.021, 0.045, bareIce_) * (1.0 - snowed);
  iceGrounds_ = vec3f(0.0, 0.0, max(swept, smoothstep(0.08, 0.3, aged)) * (1.0 - open_));
  if (open_ > 0.0) {
    let fine: f32 = iceNoise_(2, q, 4704, px);
    var dust: f32 = 0.5;
    if (told && px < 9.0 && acrossIce_ > 1.5) {
      dust = mix(iceDust_(p, k & 15, px), iceDust_(p, (k + 1) & 15, px), near);
    }
    // (Bluer and whiter in streaks the way it flows, not in spots: on a tongue by how far across it one is, which holds along its whole course.)
    var flows: f32 = 1.1 * (dust - 0.5);
    if (acrossIce_ < 1.5) {
      let x: f32 = acrossIce_ + 0.03 * mid + 0.012 * small;
      let slow: f32 = 1.2 * wide;
      flows = 1.5 * mix(0.6 * same(vec2f(9.0 * x, slow), 4743) + 0.4 * same(vec2f(26.0 * x, 1.7 * slow), 4744) - 0.5, 0.0, lost(px, 9.0));
      dust = mix(0.6 * same(vec2f(13.0 * x, 0.8 * slow), 4745) + 0.4 * same(vec2f(41.0 * x, 2.1 * slow), 4746), 0.5, lost(px, 9.0));
    }
    let streaked: f32 = flows + 0.12 * mid + 0.14 * small + 0.1 * fine + 0.12 * crumbs;
    var ice: vec3f = mix(vec3f(0.42, 0.61, 0.70), vec3f(0.85, 0.90, 0.92), smoothstep(-0.36, 0.26, streaked));
    // (Its dust is its land's own stone, ground small; the more the lower.)
    let ground: vec3f = mix(vec3f(0.42, 0.43, 0.43), stone * 0.8, 0.6);
    let dusted: f32 = 0.6 * smoothstep(0.35, 0.85, dust + 0.5 * wide) * (0.4 + 0.6 * bareIce_);
    // (Clear in the bluest of those streaks, short of its sides: what the wind and the water have swept.)
    var clear: f32 = (1.0 - smoothstep(-0.24, 0.1, streaked)) * smoothstep(ICE_CLEARS_, 0.25, bareIce_) * (1.0 - smoothstep(0.15, 0.45, dusted));
    // (From afar, how far across not being told, as much as over the whole of its width.)
    clear *= select(0.68, 1.0 - smoothstep(0.6, 0.76, abs(acrossIce_)), acrossIce_ < 1.5);
    ice = mix(mix(ice, ICE_CLEAR_, clear), ground, dusted * (1.0 - clear));
    var strewn_: vec2f = vec2f(0.08, 0.0);
    if (acrossIce_ < 1.5) { strewn_ = iceStrewn_(q, px, 0.5 * mid + 0.3 * small, fine, crumbs); }
    let stones: f32 = strewn_.x;
    let edge: f32 = strewn_.y;
    ice = mix(ice, mix(ground, stone, edge) * (0.92 + 0.35 * fine), mix(0.85, 1.0, edge) * stones);
    let gritty: f32 = max(smoothstep(0.1, 0.5, dusted), stones);
    clear *= 1.0 - stones;
    iceGrounds_ += open_ * vec3f((1.0 - clear) * (1.0 - gritty), clear, (1.0 - clear) * gritty);
    c = mix(c, ice, open_);
  }
  // (Where it falls steeply, in sets; along a tongue's sides sooner; under snow, half filled.)
  let sides: f32 = select(0.0, smoothstep(0.45, 0.8, abs(acrossIce_)), acrossIce_ < 1.5);
  let sets: f32 = smoothstep(0.05, 0.17, falls + 0.05 * sides) * smoothstep(-0.1, 0.1, iceNoise_(6, q, 4709, px) + 0.5 * wide);
  // (None in ice that flows nowhere, with no air: they were hatched patches in its craters.)
  if (told && sets > 0.0 && px < 12.0 && aged <= 0.0) {
    // (Between two ways, none: two sets would cross.)
    let one: vec2f = crevasses_(p, k & 15, sets * (1.0 - smoothstep(0.35, 0.5, between)), px);
    let other: vec2f = crevasses_(p, (k + 1) & 15, sets * smoothstep(0.5, 0.65, between), px);
    let split: vec2f = select(one, other, other.x > one.x);
    let into: f32 = split.x * mix(0.4 * (1.0 - 0.6 * snowed), 0.92, open_) * (1.0 - smoothstep(6.0, 12.0, px));
    // (Healed, flush with the ice: paler at its lips, deeper blue between them, never a dark hole, which would be seen for paint; weathered ice, nothing seen into it.)
    c = mix(c, mix(vec3f(0.26, 0.55, 0.64), vec3f(0.06, 0.28, 0.39), split.y), into);
    iceGrounds_ = mix(iceGrounds_, vec3f(1.0, 0.0, 0.0), into);
  }
  iceGrounds_ = mix(iceGrounds_, vec3f(1.0, 0.0, 0.0), wall);
  return mix(c, walled, wall);
}
// The same as the globe is painted, from its map: how bare and how dry alone are told.
fn iceFar_(q: vec3f, bare: f32, rain: f32, px: f32, stone: vec3f) -> vec3f {
  let was: vec3f = vec3f(bareIce_, acrossIce_, iceFalls_);
  bareIce_ = bare;
  acrossIce_ = 2.0;
  iceFalls_ = 0.0;
  iceDry_ = (1.0 - smoothstep(0.2, 0.45, rain)) * (1.0 - isDry());
  let c: vec3f = iceSeen_(q, vec2f(0.0), vec2f(0.0), px, stone, 0.0);
  bareIce_ = was.x;
  acrossIce_ = was.y;
  iceFalls_ = was.z;
  return c;
}
