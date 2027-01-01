//! uses: fromHigh, glaciers, made/blocks, made/pieces, made/rivers, shores, sums, world

// Banks, reefs and tidal flats (9b, p; the owner, 2026-12-22: "Add banks, reefs, flats"): new sea floor in warm shallow seas, the land's own, near and
// far the same. World 3000's sea was under 25 m in a few shelves only (1.4 % of it), its turquoise only under some 20 to 25 m (phase 9's borders
// measured). Where its water stays warm all year (its coldest month over some 18 °C, as the Earth's reefs and carbonate banks need):
// - banks: wide flat shoals on its shelves under some 120 m, in fields of some 100 km, their tops 3 to 9 m under its surface, some half of such shelves (the
//   Great Bahama Bank's some 3 to 10 m over a shelf);
// - reefs: along the depth some 6 to 16 m off its coasts and round its islands (fringing reefs), and along its shelves' edges where its floor falls
//   away 150 m and more within 900 m (barrier reefs), their crests a metre under its surface, broken every few km by passes;
// - tidal flats: on low coasts gently sloping into a sea not frozen, its floor under some 6 m levelled to 0.4 m under its surface, and its land
//   just over it with it, less and less up to 1.5 m (the Wadden Sea's, some 10 km wide).
// Seen from afar as lighter shallows and turquoise, by the depths they give; the reefs, narrower than a far pixel, by their share of it
// (`shallowsFar`). With world_.shallows_ none, today's sea floor.

// How warm its sea stays at its coldest (cold, °C), as its corals need it: 0 under 16 °C, all of it from 20.
fn shallowsWarm(cold: f32) -> f32 {
  return smoothstep(16.0, 20.0, cold);
}

// Its reefs, broken into lengths of some few km by passes: how much of a reef there is there (d: the way there from the planet's middle).
fn shallowsPatchy(d: vec3f) -> f32 {
  return smoothstep(0.35, 0.55, farNoise(fr.u_toMap * d * (world_.R_ / 3000.0), 7211));
}

// The depth along which its fringing reefs grow there, m.
fn shallowsFringe(d: vec3f) -> f32 {
  return 6.0 + 10.0 * farNoise(fr.u_toMap * d * (world_.R_ / 30000.0), 7212);
}

// How much of its banks' field is there, by its noise of 100 km and 25 km.
fn shallowsBank(d: vec3f) -> f32 {
  let p: vec3f = fr.u_toMap * d * (world_.R_ / 100000.0);
  return smoothstep(0.45, 0.62, 0.7 * farNoise(p, 7213) + 0.3 * farNoise(4.0 * p + 0.5, 7214));
}

// How far its map's land 900 m round it falls under its own at the most (landAt's ring: `low`), m: a shelf's edge where it is much.
var<private> shallowsLow_: f32 = 0.0;

// How deep its sea is there (depth, m under its surface) with its banks and its reefs: deep how deep its map has it, cold how warm its sea stays at its
// coldest, edge how much of a shelf's edge it is (its reefs along it), d its way, off none round the gate.
fn shallowsLift(depth: f32, deep: f32, cold: f32, edge: f32, d: vec3f, off: f32) -> f32 {
  let warm: f32 = shallowsWarm(cold) * off * (1.0 - smoothstep(110.0, 130.0, deep)) * smoothstep(-2.0, 0.0, deep);
  if (warm <= 0.0) {
    return depth;
  }
  // (Its banks, their tops flat.)
  let bank: f32 = warm * shallowsBank(d) * (1.0 - smoothstep(60.0, 120.0, deep));
  let top: f32 = 3.0 + (world_.shallows_ - 3.0) * farNoise(fr.u_toMap * d * (world_.R_ / 8000.0), 7215);
  var out: f32 = min(depth, mix(depth, top, bank));
  // (Its reefs: round its coasts along their depth, along its shelves' edges.)
  let along: f32 = (deep - shallowsFringe(d)) / 3.0;
  out = min(out, mix(out, 1.0, warm * shallowsPatchy(d) * max(exp_(-along * along), edge)));
  return out;
}

// Its sea's floor h (less from_, as landAt has it before its water is laid on it) with its banks, its reefs and its tidal flats: w its water (its sea's
// surface a.x, 0 over the sea), map its map there (lastMap: its height, its year's warmth there, how mountainous), half_ half its year's swing, d its
// way, gate how far from the gate, m (none round it).
fn shallowsOver(w: Water_, h: f32, map: vec4f, half_: f32, d: vec3f, gate: f32, from_: f32) -> f32 {
  if (world_.shallows_ <= 0.0 || abs(w.a.x) > 0.5) {
    return h;
  }
  let level: f32 = w.a.x - from_;
  // (How deep its map has its sea, smooth; how warm its sea stays at its coldest.)
  let deep: f32 = w.a.x - map.x;
  if (deep < -2.0 || deep > 130.0) {
    return h;
  }
  let off: f32 = smoothstep(500.0, 1500.0, gate);
  let cold: f32 = map.y - half_;
  let edge: f32 = smoothstep(150.0, 400.0, -shallowsLow_) * smoothstep(5.0, 20.0, deep) * (1.0 - smoothstep(50.0, 100.0, deep));
  var out: f32 = level - shallowsLift(level - h, deep, cold, edge, d, off);
  // (Its tidal flats, on low coasts gently sloping, not frozen: its ring's land within 15 m of its own.)
  let gentle: f32 = (1.0 - smoothstep(5.0, 15.0, max(-shallowsLow_, abs(glacierDeep_)))) * (1.0 - smoothstep(0.1, 0.3, map.w * fr.u_land.y));
  // (None from 1.5 m over its sea, nor where its map has it 2 m over, coming in over 30 cm of the one and 20 of the other: ended at once there, they left
  // a wall of up to 1.9 m along the shore, which the land's triangles cut into teeth, ticket 104.)
  let flat: f32 = gentle * smoothstep(4.0, 10.0, cold) * (1.0 - smoothstep(3.0, 8.0, deep)) * smoothstep(-2.0, -1.8, deep) * off * (1.0 - shoreBy_);
  return mix(out, level - 0.4, flat * (1.0 - smoothstep(1.2, 1.5, out - level)));
}

// The far land's sea, under: how far under its surface its floor lies there as its map has it (lakes: how much a lake's), less where its banks and its
// reefs stand. m, k, w: its map, its climate and its water there; d its way.
fn shallowsUnder(under: f32, m: vec4f, k: vec4f, w: vec4f, d: vec3f, lakes: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || world_.shallows_ <= 0.0 || lakes >= 1.0) {
    return under;
  }
  return mix(-shallowsLift(-under, w.x - m.x, m.y - k.x, 0.0, d, 1.0), under, lakes);
}

// The far land's sea (water: seaBy's colour so deep as it is drawn, under): its reefs, narrower than a pixel so wide (px, m), lighter by their share
// of it, their crests' colour (a metre under its surface) over some 300 m of it where they grow. m, k, w: its map, its climate and its water there.
fn shallowsFar(water: vec3f, m: vec4f, k: vec4f, w: vec4f, d: vec3f, px: f32, lakes: f32) -> vec3f {
  if (fr.u_globe.w < 1.5 || world_.shallows_ <= 0.0 || px < 300.0) {
    return water;
  }
  let deep: f32 = w.x - m.x;
  let along: f32 = (deep - shallowsFringe(d)) / 3.0;
  let share: f32 = shallowsWarm(m.y - k.x) * shallowsPatchy(d) * (1.0 - lakes) * exp_(-along * along) * min(1.0, 300.0 / px) * smoothstep(300.0, 600.0, px);
  return mix(water, seaAt(-1.0), share);
}
