//! uses: apart, fromHigh, lattice, made/blocks, made/cover, shallows, world

// The sea's colour by its depth and what lies under it (9b, t; the owner, 2026-12-22, asked whether the near sea should show its bed through clear
// water: "Yes, make sea look realistic too (not full water work ye[t])"). Today's sea is a colour by its depth alone (seaAt: a pale sand at any depth
// fading into the water's own), and near, where a pixel holds no spread of depths, a bank 3 m deep and its shelf 15 m deep came out one flat green.
// Here the light goes down to its floor and back up through clear water, each colour taken by the water at its own rate (red first, then green; blue
// last), as the water of a clear tropical sea takes it (Jerlov's type I, its light's attenuation some 0.25, 0.07 and 0.03 a metre each way at 600, 550
// and 480 nm): what the floor reflects fades into the water's own colour (seaAt's at that depth) by some 10 to 20 m, two and a half times sooner in a
// cold sea (its plankton and silt). Mixed as light is, by what each reflects (`reflects`), not by their colours as shown. And its floor is what lies
// there: pale carbonate sand in a warm sea, grey-brown sand in a cold one, dark meadows of sea grass in patches down to where enough light reaches
// them, coral where the reefs grow (`shallows.wgsl`), rock and weed off mountainous coasts. Each patch as a pixel sees it, the far land's its share
// (`lost`), so that a bank looks the same coming down as from orbit. Not the water's whole work: no waves, foam, reflections or caustics. Behind the
// far land's switch (fr.u_globe.w): without it, today's (seaBy, shallowsFar).

// What each colour of light loses each metre down and back up in a clear warm sea: red, green, blue.
const SEA_TAKES_: vec3f = vec3f(0.55, 0.15, 0.065);
// How much sooner in a cold sea.
const SEA_COLD_TAKES_: f32 = 2.5;
// Its floors, as shown: sand in a warm sea, in a cold one; sea grass; coral; rock and weed.
const BED_SAND_WARM_: vec3f = vec3f(0.86, 0.84, 0.74);
const BED_SAND_COLD_: vec3f = vec3f(0.60, 0.57, 0.49);
const BED_GRASS_: vec3f = vec3f(0.17, 0.20, 0.11);
const BED_CORAL_: vec3f = vec3f(0.50, 0.42, 0.31);
const BED_ROCK_: vec3f = vec3f(0.36, 0.33, 0.27);

// The colour shown that reflects so much (reflects' own curve turned round: two of Newton's steps from a power's guess).
fn seaShown(l_in: vec3f) -> vec3f {
  let l: vec3f = clamp(l_in, vec3f(0.0), vec3f(1.0));
  var x: vec3f = pow(l, vec3f(1.0 / 2.2));
  for (var i: i32 = 0; i < 2; i++) {
    let f: vec3f = x * (x * (x * 0.305306011 + 0.682171111) + 0.012522878) - l;
    x -= f / (x * (x * 0.915918033 + 1.364342222) + 0.012522878);
  }
  return clamp(x, vec3f(0.0), vec3f(1.0));
}

// How much of its light reaches a floor so deep (m) and back, by colour, its water so warm (warm: shallowsWarm's, 0 to 1): what of it is not drawn apart (apart.wgsl).
fn seaThrough(down: f32, warm: f32) -> vec3f {
  return exp(-seaTakes_(warm) * ((1.0 - sunk_) * max(0.0, down) + 0.3));
}
fn seaTakes_(warm: f32) -> vec3f { return SEA_TAKES_ * mix(SEA_COLD_TAKES_, 1.0, warm); }

// How much of a floor a kind covers at p (its cells so wide, m: cell, and finer ones a third and an eighth of it), a pixel so wide (px, m): where a field
// of three noises is over t, its edges as soft as a pixel; mean of it once the pixel is wider than they all are (each noise its mean then too).
// (Its noises' cells bent by some half a cell, so that no edge runs along them.)
fn bedShare(p_in: vec3f, n: i32, px: f32, cell: f32, t: f32, mean: f32) -> f32 {
  let gone: f32 = lost(px, 3.0 * cell);
  if (gone >= 1.0) {
    return mean;
  }
  let p: vec3f = p_in + 0.6 * (vec3f(farNoise(0.7 * p_in, n + 3), farNoise(0.7 * p_in + 0.43, n + 4), farNoise(0.7 * p_in + 0.71, n + 5)) - 0.5);
  let f: f32 = 0.55 * mix(farNoise(p, n), 0.5, lost(px, 2.0 * cell)) + 0.3 * mix(farNoise(2.9 * p + 0.31, n + 1), 0.5, lost(px, 0.7 * cell))
    + 0.15 * mix(farNoise(8.3 * p + 0.17, n + 2), 0.5, lost(px, 0.25 * cell));
  let s: f32 = 0.03 + 0.15 * lost(px, cell);
  return mix(smoothstep(t - s, t + s, f), mean, gone);
}

// What its floor reflects there (d: the way from the planet's middle), as a pixel so wide (px, m) sees it: down m under the surface, warm as
// shallowsWarm has it, reef how much of a reef grows there (shallowsFar's share, before a pixel), mountains how mountainous its coast.
fn seaBed(d: vec3f, px: f32, down: f32, warm: f32, reef: f32, mountains: f32) -> vec3f {
  let p: vec3f = fr.u_toMap * d * (world_.R_ / 300.0);
  // (Its sand, a little lighter and darker in drifts of some 300 m and 1.2 km.)
  let drift: f32 = 0.6 * (farNoise(p, 7310) - 0.5) * (1.0 - lost(px, 600.0)) + 0.4 * (farNoise(0.25 * p + 0.3, 7311) - 0.5) * (1.0 - lost(px, 2400.0));
  var bed: vec3f = reflects(mix(BED_SAND_COLD_, BED_SAND_WARM_, warm) * (1.0 + 0.25 * drift));
  // (Sea grass in meadows of some 200 m to 2 km, a third of the floor where light enough reaches it: some 15 m down in a clear sea, 6 in a cold one. Never where the waves
  // stir its sand, the first metres: from 0.3 m down, a sandy shore had a pale ribbon along its water and the dark meadow at once behind it.)
  let lit: f32 = (1.0 - smoothstep(mix(6.0, 15.0, warm), mix(9.0, 22.0, warm), down)) * smoothstep(1.2, 4.5, down);
  if (lit > 0.0) {
    bed = mix(bed, reflects(BED_GRASS_), bedShare(0.15 * p + 0.7, 7312, px, 2000.0, 0.56, 0.32) * lit);
  }
  // (Coral where its reefs grow, patch reefs of some 50 to 300 m in the sand, a quarter of it, as blobs (a field cut near its mean drew a lace),
  // their heads of some 40 m.)
  if (reef > 0.0) {
    let patches: f32 = bedShare(p + 0.2, 7320, px, 300.0, 0.6, 0.25);
    let heads: f32 = patches * mix(0.55 + 0.45 * smoothstep(0.3, 0.6, farNoise(7.0 * p + 0.4, 7326)), 0.8, lost(px, 80.0));
    bed = mix(bed, reflects(BED_CORAL_), clamp(reef, 0.0, 1.0) * heads);
  }
  // (Rock off mountainous coasts, under weed in a cold sea; its first metres are the shore's own sand, as for the grass.)
  let rock: f32 = smoothstep(0.25, 0.6, mountains) * smoothstep(1.2, 5.0, down) * (1.0 - smoothstep(0.0, 0.5, reef));
  return mix(bed, reflects(mix(BED_ROCK_ * 0.6, BED_ROCK_, warm)), rock);
}

// What the sea reflects over its floor so deep (down, m), its floor reflecting bed, its water so warm: the floor's light through its water, the
// water's own (seaAt's, darker from 40 to 260 m down).
fn seaOver(down: f32, bed: vec3f, warm: f32) -> vec3f {
  return mix(seaOwn_(down), bed, seaThrough(down, warm));
}
fn seaOwn_(down: f32) -> vec3f {
  return reflects(mix(vec3f(0.025, 0.085, 0.17), vec3f(0.05, 0.19, 0.28), 1.0 - smoothstep(40.0, 260.0, down)));
}

// How much of how deep it lies there is its land's own points' (openSea.wgsl `floorHere_`), its banks, its reefs and its heights in it already: none are laid on it again.
var<private> floorTold_: f32 = 0.0;

// The far land's sea there, as seen (in the place of seaBy and shallowsFar): raw how far under its surface its floor lies as its map and relief have it
// (under 0), under the same with its banks and reefs (shallowsUnder: today's look's), px how wide a pixel is, m, k, w its map, climate and water there,
// d its way, lakes how much of it a lake's.
fn seaSeen(raw: f32, under: f32, px: f32, m: vec4f, k: vec4f, w: vec4f, d: vec3f, lakes: f32) -> vec3f {
  let mountains: f32 = m.w * fr.u_land.y;
  var today: vec3f;
  if (fr.u_globe.w < 1.5 || lakes > 0.0) {
    today = shallowsFar(seaBy(under, px, mountains, lakes, d), m, k, w, d, px, lakes);
    if (fr.u_globe.w < 1.5 || lakes >= 1.0) {
      return today;
    }
  }
  let cold: f32 = m.y - k.x;
  let warm: f32 = shallowsWarm(cold);
  // (Its floor's heights of 6 to 80 km, seaBy's, as a share of its depth, some two fifths up or down: a shelf 15 m deep from some 10 to 22 m, never out
  // of its water, which seaBy's laid on any depth alike made of a shallow shelf's half; its banks' and reefs' tops laid flat on them.)
  // (Neither asked where its land's own points tell its floor whole: both were worked out there and came to nothing, over a bank seen from the air.)
  var u: f32 = min(raw, 0.0);
  let deep: f32 = w.x - m.x;
  if (floorTold_ < 1.0) {
    u *= exp((1.0 - floorTold_) * farRough(d, px) / 400.0);
  }
  var down: f32 = -u;
  if (floorTold_ < 1.0 && world_.shallows_ > 0.0) {
    down = mix(shallowsLift(-u, deep, cold, 0.0, d, 1.0), -u, floorTold_);
  }
  // (Its reefs where they grow, as shallowsFar has them, before a pixel.)
  // (None 8 m down, where no coral is laid below, but for a pixel too wide to show one.)
  var reef: f32 = 0.0;
  if (world_.shallows_ > 0.0 && warm > 0.0 && (down < 8.0 || px >= 300.0)) {
    let along: f32 = (deep - shallowsFringe(d)) / 3.0;
    reef = warm * shallowsPatchy(d) * exp(-along * along);
  }
  // (The heights within a pixel too wide to show them, seaBy's.)
  let s: f32 = (15.0 + 150.0 * mountains) * hiddenForms(px);
  // (Its floor only where any of its light comes back: from 160 m down, e^-10 of the blue, the last to go.)
  var bed: vec3f;
  if (down - 1.27 * s < 160.0) {
    bed = seaBed(d, px, down, warm, reef * (1.0 - smoothstep(4.0, 8.0, down)), mountains);
  }
  var l: vec3f = seaOver(down, bed, warm);
  if (s > 0.0) {
    l = 0.25 * (seaOver(down + 1.27 * s, bed, warm) + seaOver(down + 0.32 * s, bed, warm) + seaOver(max(0.0, down - 0.32 * s), bed, warm)
      + seaOver(max(0.0, down - 1.27 * s), bed, warm));
  }
  // (Its reefs narrower than a pixel, their crests a metre under: shallowsFar's share.)
  if (px >= 300.0 && world_.shallows_ > 0.0) {
    let share: f32 = reef * (1.0 - lakes) * min(1.0, 300.0 / px) * smoothstep(300.0, 600.0, px);
    l = mix(l, seaOver(1.0, mix(bed, reflects(BED_CORAL_), 0.66), warm), share);
  }
  return mix(seaShown(l), today, lakes);
}
