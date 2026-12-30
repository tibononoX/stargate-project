//! uses: bound, flow, made/blocks, made/inputs, made/pieces, made/riverBends, made/rivers, steps, sums, treePlaces, world

// How a river runs by a place (docs/rust-plan/24, RW3): what its map's squares keep of it (tileRivers.wgsl runsKept), read as its water is (waterThere). Asked by the processor alone.

// How far off its middle, over 0 on its left looking downstream; half as wide as it runs; how deep in its middle; how much of a braided one it is, under 0 of a delta's; its fall, m/m; how
// fast its middle runs, m a second; how far its water has still to go, m, round and round; its number (nothing there: half as wide as nought).
struct River_there_ { off: f32, half: f32, deep: f32, threads: f32, fall: f32, speed: f32, far: f32, which: i32 }
var<private> river_: River_there_;

// The river nearest a place, `e` cells of the trees' lattice from its tile's middle, or the one so numbered (`which`; 0: any), as it is drawn there, its bends too. Left in `river_`.
fn riverRuns(e: vec2f, pull: f32, which: i32) {
  river_ = River_there_(1e7, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0);
  let own: vec3f = stepTo(stepIn(e));
  if (fr.u_exact.x == 1) {
    axis_ = fr.u_exact.y;
    local_ = localAt(16.0 + e * 0.38095238095238093);
    way_ = fr.u_aside + fr.u_toMap * (own / world_.R_);
  } else {
    placeBy(own);
  }
  local_ += bendsAt(own);
  let map: vec4f = mapThere(fr.u_level);
  let w: Water_ = waterThere(true);
  if (!met_ || read_ < 0) {
    return;
  }
  var n: i32 = -1;
  var least: f32 = 1e9;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let off: f32 = abs(w.r[i].x) - w.r[i].y;
    if (w.r[i].y >= 0.25 && (which == 0 || i32(w.whose[i] + 0.5) == which) && off < least) {
      least = off;
      n = i;
    }
  }
  if (n < 0) {
    return;
  }
  let whose: i32 = i32(w.whose[n] + 0.5);
  let runs: vec2f = runsBy_(whose);
  if (runs.x < 0.0) {
    return;
  }
  let deep: f32 = deepOf(ownOf(w.r[n].y, w.threads[n]));
  // (Held up level by the lake or the sea it ends in, it still moves on, as down a centimetre a kilometre.)
  river_ = River_there_(w.r[n].x, w.r[n].y, deep, w.threads[n], runs.y, speedOf_(deep, max(runs.y, RUNS_LEAST), pull), runs.x, whose);
}
