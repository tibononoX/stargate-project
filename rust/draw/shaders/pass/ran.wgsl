//! uses: beds, bound, ran, seaWaves

// The water worked out as it runs, near the eye (docs/rust-plan/28-water/07, WA12; draw/src/ran.rs): the shallow water equations over the land's own bed, a step or a few a frame
// (Stelling and Duinmeijer 2003: speeds between the points, what flows taken from where it comes, so that no water is made or lost, a dry point stays one, and a front that breaks
// runs as fast as a real one).
// What it holds is only what the ruled waves do not have. Where the sea is deep that is a wake, or what a beach threw back; where it is shallow, all of the water. From the one to the
// other the ruled waves are handed over: as less of them is kept (`ranKeep_`), just what they lose comes in here, with the speed they have, and nothing is sent back.
// Each point: how much water, m; how fast it runs to the next one along x, and along z; how white. Twice over: as it is, and half a step on.
@group(3) @binding(174) var<storage, read_write> ranWater_: array<vec4f>;
// How deep its bed lies under the still level, m, under 0 where dry; that level over the sea's, m.
@group(3) @binding(175) var<storage, read_write> ranBed_: array<vec2f>;
@group(3) @binding(176) var<storage, read_write> ranMade_: array<vec2u>;

const RAN_ALL_: u32 = 262144u;
// Nothing is known of its bed there, or it may be ice, or a river's: a wall.
const RAN_NONE_: f32 = -1e6;
// Less water than this stands, m.
const RAN_THIN_: f32 = 0.002;
// How rough a bed of sand is (Manning's number, squared).
const RAN_ROUGH_: f32 = 0.0006;

fn ranIndex_(c: vec2i) -> u32 {
  let p: vec2u = vec2u(c & vec2i(RAN_SIDE_ - 1));
  return p.y * u32(RAN_SIDE_) + p.x;
}
fn ranIn_(c: vec2i, first: vec2i) -> bool { return all(c >= first) && all(c < first + RAN_SIDE_); }
fn ranBedOf_(c: vec2i) -> vec2f {
  if (!ranIn_(c, ranAsk_.first.xy)) { return vec2f(RAN_NONE_, 0.0); }
  return ranBed_[ranIndex_(c)];
}
fn ranKnown_(bed: vec2f) -> bool { return bed.x > 0.5 * RAN_NONE_; }
// How deep it is held, m: past that a wave would run too fast for its step.
fn ranHeld_(bed: vec2f) -> f32 { return min(bed.x, ranAsk_.step.z); }
// How near its rim a point is, 0 to 1 at the rim.
fn ranRim_(c: vec2i) -> f32 {
  let off: vec2i = abs(c - ranAsk_.first.xy - RAN_SIDE_ / 2);
  return smoothstep(100.0, RAN_REACH_, RAN_APART_ * f32(max(off.x, off.y)));
}
// How deep a point beside it lies; as deep as itself where nothing is known of it.
fn ranDeepBy_(c: vec2i, deep: f32) -> f32 {
  let bed: vec2f = ranBedOf_(c);
  return select(deep, bed.x, ranKnown_(bed));
}
fn ranKeep_(c: vec2i, bed: vec2f) -> f32 {
  if (!ranKnown_(bed)) { return 1.0; }
  let middle: f32 = 0.5 * (ranAsk_.comes.z + ranAsk_.comes.w);
  var half_: f32 = 0.5 * (ranAsk_.comes.w - ranAsk_.comes.z);
  // (Never over less than a few of its points, however steeply its bed falls: a reef's edge was all teeth.)
  if (ranAsk_.loses.z > 0.0 && abs(bed.x - middle) < half_ + 4.0) {
    let falls: vec2f = vec2f(ranDeepBy_(c + vec2i(2, 0), bed.x) - ranDeepBy_(c - vec2i(2, 0), bed.x), ranDeepBy_(c + vec2i(0, 2), bed.x) - ranDeepBy_(c - vec2i(0, 2), bed.x));
    half_ = max(half_, min(length(falls) / (4.0 * RAN_APART_), 2.0) * ranAsk_.loses.z);
  }
  return 1.0 - (1.0 - smoothstep(middle - half_, middle + half_, bed.x)) * (1.0 - ranRim_(c));
}
// How high the ruled waves long enough for its points stand there, m: those of their first two pictures.
fn ranRuled_(c: vec2i, bed: vec2f) -> f32 {
  if (bed.x <= 0.0) { return 0.0; }
  let rel: vec2f = (vec2f(c) + 0.5) * RAN_APART_ - ranAsk_.eye.xy;
  return waveMovedOf_(rel, RAN_APART_, select(0.0, 1.0, abs(bed.y) > 0.5), bed.x, vec2i(0, 2)).y;
}

// Its bed read off the water as it was last drawn from above, where any of it was in view; what came in since begins with the waves that are there.
@compute @workgroup_size(8, 8)
fn laid(@builtin(global_invocation_id) id: vec3u) {
  let c: vec2i = ranAsk_.first.xy + vec2i(id.xy);
  let i: u32 = ranIndex_(c);
  var bed: vec2f = ranBed_[i];
  var water: vec4f = ranWater_[i];
  if (!ranIn_(c, ranAsk_.first.zw)) {
    bed = vec2f(RAN_NONE_, 0.0);
    water = vec4f(0.0);
  }
  let rel: vec2f = (vec2f(c) + 0.5) * RAN_APART_ - ranAsk_.eye.zw;
  let seen: Bed_ = bedAt_(rel);
  // (None by a coarse piece of land, whose sea lay as high as its hills: as the finer came it ran down over all of it.)
  if (ranAsk_.stood.z > 0.0 && seen.is_ && seen.fine) {
    let now: vec2f = vec2f(seen.here, seen.top + ranAsk_.stood.x + dot(rel, rel) * ranAsk_.stood.y);
    if (seen.sunk < 0.5) {
      bed = vec2f(RAN_NONE_, 0.0);
      water = vec4f(0.0);
    } else if (!ranKnown_(bed)) {
      bed = now;
      let deep: f32 = ranHeld_(now);
      if (deep > 0.0) {
        let own: f32 = (1.0 - ranKeep_(c, now)) * ranRuled_(c, now);
        let runs: vec2f = own * sqrt(ranAsk_.step.y / max(deep, 0.1)) * ranAsk_.comes.xy;
        water = vec4f(max(deep + own, 0.0), runs, 0.0);
      }
    } else if (any(abs(now - bed) > vec2f(0.02))) {
      // (Its land told finer as one comes nearer: it stands as far over its still level as it did. Never as high as it was: a film on a hill that turns out to be sea was a heap as high.)
      let was: f32 = ranHeld_(bed);
      let is_: f32 = ranHeld_(now);
      if (was > 0.0) {
        water.x = max(is_ + water.x - was, 0.0);
      } else if (is_ > 0.0) {
        water.x = is_;
      }
      bed = now;
    }
  }
  ranBed_[i] = bed;
  ranWater_[i] = water;
}

// A point and those round it, four by four from the one before it each way: how much water; how high its ground stands; how fast it runs each way.
var<private> much_: array<f32, 16>;
var<private> ground_: array<f32, 16>;
var<private> runs_: array<vec2f, 16>;
var<private> wall_: array<bool, 16>;
fn ranGather_(c: vec2i, half_: u32) {
  for (var k: i32 = 0; k < 16; k++) {
    let at: vec2i = c + vec2i(k & 3, k >> 2u) - 1;
    let bed: vec2f = ranBedOf_(at);
    wall_[k] = !ranKnown_(bed);
    much_[k] = 0.0;
    ground_[k] = 0.0;
    runs_[k] = vec2f(0.0);
    if (!wall_[k]) {
      let w: vec4f = ranWater_[half_ + ranIndex_(at)];
      much_[k] = w.x;
      ground_[k] = bed.y - ranHeld_(bed);
      runs_[k] = w.yz;
    }
  }
}
// How much water runs from a point to the next (to: 1 along x, 4 along z), m² a second: as deep as it stands over the higher of their grounds on the side it comes from.
fn ranFlux_(k: i32, to: i32) -> f32 {
  let n: i32 = k + to;
  if (wall_[k] || wall_[n]) { return 0.0; }
  let speed: f32 = select(runs_[k].y, runs_[k].x, to == 1);
  let from_: i32 = select(n, k, speed > 0.0);
  return speed * max(ground_[from_] + much_[from_] - max(ground_[k], ground_[n]), 0.0);
}
fn ranSpeed_(k: i32, to: i32) -> f32 { return select(runs_[k].y, runs_[k].x, to == 1); }
// How fast it runs from the point to the next after a step.
fn ranRun_(to: i32) -> f32 {
  let k: i32 = 5;
  let n: i32 = k + to;
  if (wall_[k] || wall_[n]) { return 0.0; }
  let over: f32 = max(ground_[k], ground_[n]);
  let a: f32 = max(ground_[k] + much_[k], over);
  let b: f32 = max(ground_[n] + much_[n], over);
  let deep: f32 = max(a, b) - over;
  if (deep < RAN_THIN_) { return 0.0; }
  let u: f32 = ranSpeed_(k, to);
  let side: i32 = 5 - to;
  let ahead: f32 = 0.5 * (ranFlux_(k, to) + ranFlux_(n, to));
  let behind: f32 = 0.5 * (ranFlux_(k - to, to) + ranFlux_(k, to));
  let left: f32 = 0.5 * (ranFlux_(k, side) + ranFlux_(n, side));
  let right: f32 = 0.5 * (ranFlux_(k - side, side) + ranFlux_(n - side, side));
  let carried_: f32 = min(ahead, 0.0) * (ranSpeed_(n, to) - u) - max(behind, 0.0) * (ranSpeed_(k - to, to) - u)
    + min(left, 0.0) * (ranSpeed_(k + side, to) - u) - max(right, 0.0) * (ranSpeed_(k - side, to) - u);
  let step: f32 = ranAsk_.step.x;
  let mean: f32 = max(0.5 * (much_[k] + much_[n]), 0.01);
  let next: f32 = u - step / RAN_APART_ * (ranAsk_.step.y * (b - a) + carried_ / mean);
  return next / (1.0 + step * ranAsk_.step.y * RAN_ROUGH_ * length(runs_[k]) / pow(max(deep, 0.01), 1.3333));
}

@compute @workgroup_size(8, 8)
fn run(@builtin(global_invocation_id) id: vec3u) {
  let c: vec2i = ranAsk_.first.xy + vec2i(id.xy);
  let i: u32 = ranIndex_(c);
  let bed: vec2f = ranBed_[i];
  var water: vec4f = ranWater_[i];
  ranGather_(c, 0u);
  var runs: vec2f = vec2f(ranRun_(1), ranRun_(4));
  // (What the ruled waves press less on one side than on the other as they are handed over.)
  let keep: f32 = ranKeep_(c, bed);
  let beside: vec2f = vec2f(select(ranKeep_(c + vec2i(1, 0), ranBedOf_(c + vec2i(1, 0))), keep, wall_[6]), select(ranKeep_(c + vec2i(0, 1), ranBedOf_(c + vec2i(0, 1))), keep, wall_[9]));
  let step: f32 = ranAsk_.step.x;
  if (!wall_[5] && any(beside != vec2f(keep))) {
    let moved: vec2f = step / RAN_APART_ * ranAsk_.step.y * ranRuled_(c, bed) * (beside - keep);
    runs -= select(vec2f(0.0), moved, (runs != vec2f(0.0)) | (vec2f(bed.x) > vec2f(0.1)));
  }
  runs *= exp(-3.0 * step * ranRim_(c));
  // (No faster than what empties a point in a step.)
  let most: f32 = 0.24 * RAN_APART_ / max(step, 1e-4);
  water = vec4f(water.x, clamp(runs, vec2f(-most), vec2f(most)), water.w);
  ranWater_[RAN_ALL_ + i] = water;
}

fn ranWhite_(c: vec2i) -> f32 {
  if (!ranIn_(c, ranAsk_.first.xy)) { return 0.0; }
  return ranWater_[RAN_ALL_ + ranIndex_(c)].w;
}
@compute @workgroup_size(8, 8)
fn filled(@builtin(global_invocation_id) id: vec3u) {
  let c: vec2i = ranAsk_.first.xy + vec2i(id.xy);
  let i: u32 = ranIndex_(c);
  let bed: vec2f = ranBed_[i];
  var water: vec4f = ranWater_[RAN_ALL_ + i];
  if (!ranKnown_(bed)) {
    ranWater_[i] = vec4f(0.0);
    return;
  }
  ranGather_(c, RAN_ALL_);
  let step: f32 = ranAsk_.step.x;
  let pull: f32 = ranAsk_.step.y;
  let was: f32 = water.x;
  let held: f32 = ranHeld_(bed);
  var much: f32 = was - step / RAN_APART_ * (ranFlux_(5, 1) - ranFlux_(4, 1) + ranFlux_(5, 4) - ranFlux_(1, 4));
  // (It breaks where its top rises too fast for its depth: Kennedy and others 2000.)
  let rises: f32 = (much - was) / max(step, 1e-4) / sqrt(pull * max(was, 0.05));
  let breaks: f32 = smoothstep(0.25, 0.6, rises) * smoothstep(0.02, 0.08, much);
  // What comes in with the ruled waves that are handed over.
  let keep: f32 = ranKeep_(c, bed);
  if (held > 0.05) {
    let slopes: vec2f = 0.5 / RAN_APART_ * vec2f(
      ranKeep_(c + vec2i(1, 0), ranBedOf_(c + vec2i(1, 0))) - ranKeep_(c - vec2i(1, 0), ranBedOf_(c - vec2i(1, 0))),
      ranKeep_(c + vec2i(0, 1), ranBedOf_(c + vec2i(0, 1))) - ranKeep_(c - vec2i(0, 1), ranBedOf_(c - vec2i(0, 1))));
    if (any(slopes != vec2f(0.0)) && !(wall_[4] || wall_[6] || wall_[1] || wall_[9])) {
      much -= step * sqrt(pull * held) * ranRuled_(c, bed) * dot(ranAsk_.comes.xy, slopes);
    }
  }
  // (Back to its level, slowly; at once at its rim. On dry ground a thin sheet sinks in.)
  if (held > 0.0) {
    much += (held - much) * ranAsk_.loses.x;
  } else {
    much -= ranAsk_.loses.y;
  }
  much = max(mix(max(held, 0.0), much, exp(-3.0 * step * ranRim_(c))), 0.0);
  // (No higher over its still level than a wave could bring it, whatever was wrong: a flood cannot be.)
  if (ranAsk_.loses.w > 0.0) { much = min(much, max(held + ranAsk_.loses.w, 0.0)); }
  // Its white goes with it.
  let runs: vec2f = 0.5 * (runs_[5] + vec2f(runs_[4].x, runs_[1].y));
  let from_: vec2f = vec2f(c) - runs * step / RAN_APART_;
  let low: vec2i = vec2i(floor(from_));
  let f: vec2f = from_ - floor(from_);
  let white: f32 = mix(mix(ranWhite_(low), ranWhite_(low + vec2i(1, 0)), f.x), mix(ranWhite_(low + vec2i(0, 1)), ranWhite_(low + 1), f.x), f.y);
  // (Over deep water its bubbles rise and are gone sooner than off a sheet on the sand.)
  let stays: f32 = mix(ranAsk_.step.w, ranAsk_.step.w * ranAsk_.step.w, smoothstep(0.3, 1.5, much));
  ranWater_[i] = vec4f(much, water.yz, select(0.0, max(white * stays, breaks), much > RAN_THIN_));
}

// As it is read (ran.wgsl).
@compute @workgroup_size(8, 8)
fn told(@builtin(global_invocation_id) id: vec3u) {
  let c: vec2i = ranAsk_.first.xy + vec2i(id.xy);
  let i: u32 = ranIndex_(c);
  let bed: vec2f = ranBed_[i];
  var o: vec4f = vec4f(0.0, 0.0, 0.0, 1.0);
  if (ranKnown_(bed)) {
    let water: vec4f = ranWater_[i];
    let held: f32 = ranHeld_(bed);
    o = vec4f(clamp(water.x - held, -1000.0, 1000.0), water.x + bed.x - held, smoothstep(0.06, 0.9, water.w), ranKeep_(c, bed));
    // (The last of it is a film too thin to see, no flakes left lying about.)
  }
  ranMade_[i] = vec2u(pack2x16float(o.xy), pack2x16float(o.zw));
}
