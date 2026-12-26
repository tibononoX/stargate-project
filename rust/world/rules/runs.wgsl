//! uses: bound, made/blocks, made/inputs, made/pieces, made/riverBends, made/rivers, sums, treePlaces, world

// How a river runs by a place (docs/rust-plan/24, RW3): what its map's squares keep of it (tileRivers.wgsl runsKept), read as its water is (waterThere). Asked by the processor alone.

// How far off its middle, over 0 on its left looking downstream; half as wide as it runs; how deep in its middle; how much of a braided one it is, under 0 of a delta's; its fall, m/m; how
// fast its middle runs, m a second; how far its water has still to go, m, round and round; its number (nothing there: half as wide as nought).
struct River_there_ { off: f32, half: f32, deep: f32, threads: f32, fall: f32, speed: f32, far: f32, which: i32 }
var<private> river_: River_there_;

// (As tileRivers.wgsl packs them.)
const RUNS_ROUND: f32 = 262144.0;
const RUNS_LEAST: f32 = 1e-5;
const RUNS_STEP: f32 = 0.18274421;
// Which kind of a square's numbers they are.
const RUNS_KIND: i32 = 6;

// How fast water so deep runs down such a fall, m a second (Manning: https://en.wikipedia.org/wiki/Manning_formula): the steeper the rougher its bed, from sand to stones; where the world
// pulls less (`pull`, the Earth's 1), the slower. No faster than its own waves: a steep one breaks into steps and pools, which hold it there.
fn speedOf_(deep: f32, fall: f32, pull: f32) -> f32 {
  if (deep <= 0.0 || fall <= 0.0) {
    return 0.0;
  }
  let rough: f32 = 0.035 + 0.015 * clamp(log_(fall / 0.001) / 3.4, 0.0, 1.0);
  return min(exp_(0.6666667 * log_(deep)) * sqrt(fall * pull) / rough, sqrt(9.81 * pull * deep));
}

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
  // (Over the same nine cells as the rest of it; how far it has to go from the first that knows, the others' less or more than that by half a round at the most.)
  let mid: vec2i = clamp(readAt_ + vec2i(step(vec2f(0.5), readIn_)), vec2i(1), vec2i(64));
  let wx: vec3f = nineBy_(readAt_.x, mid.x, readIn_.x);
  let wy: vec3f = nineBy_(readAt_.y, mid.y, readIn_.y);
  var known: f32 = 0.0;
  var first: f32 = 0.0;
  var far: f32 = 0.0;
  var fall: f32 = 0.0;
  for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
    let b: i32 = k % 3;
    let o: vec2i = vec2i((k / 3) % 3, k / 9);
    let at: vec2i = mid + o - 1;
    let told: i32 = i32(fetch_u_tiles(vec3i(at, read_ + (b + 2) * 128), 0).w);
    let by: f32 = wx[o.x] * wy[o.y];
    if ((told & 1023) != whose || by <= 0.0) {
      continue;
    }
    let runs: vec4f = fetch_u_tiles(vec3i(at, read_ + RUNS_KIND * 128), 0);
    let kept: f32 = select(select(runs.z, runs.y, b == 1), runs.x, b == 0);
    let metres: f32 = floor(kept / 64.0);
    if (known <= 0.0) {
      first = metres;
    }
    let more: f32 = metres - first;
    known += by;
    far += by * (more - RUNS_ROUND * floor(more / RUNS_ROUND + 0.5));
    fall += by * (kept - 64.0 * metres);
  }
  if (known <= 0.0) {
    return;
  }
  let goes: f32 = first + far / known;
  let steep: f32 = RUNS_LEAST * (exp_(RUNS_STEP * fall / known) - 1.0);
  let deep: f32 = deepOf(ownOf(w.r[n].y, w.threads[n]));
  // (Held up level by the lake or the sea it ends in, it still moves on, as down a centimetre a kilometre.)
  river_ = River_there_(w.r[n].x, w.r[n].y, deep, w.threads[n], steep, speedOf_(deep, max(steep, RUNS_LEAST), pull), goes - RUNS_ROUND * floor(goes / RUNS_ROUND), whose);
}
