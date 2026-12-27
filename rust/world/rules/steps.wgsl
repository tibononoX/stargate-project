//! uses: hash, made/inputs, made/pieces, made/rivers, sums, world

// Rapids and falls (docs/rust-plan/24, RW5). A river's line falls evenly, as its map has it; the water of a steep one does not: it lies in pools, and falls from each to the next. Here its
// line is gathered into such steps, by how high it stands alone: whatever falls evenly falls by steps, never up again, and two rivers that meet, being as high there, have the same ones.

// (As tileRivers.wgsl packs them.)
const RUNS_ROUND: f32 = 262144.0;
const RUNS_LEAST: f32 = 1e-5;
const RUNS_STEP: f32 = 0.18274421;
// Which kind of a square's numbers they are.
const RUNS_KIND: i32 = 6;

// The river of that number where the map's squares were read last: how far its water has still to go, m, round and round (under 0: none there knows of it); its fall, m/m.
fn runsBy_(whose: i32) -> vec2f {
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
    return vec2f(-1.0, 0.0);
  }
  let goes: f32 = first + far / known;
  return vec2f(goes - RUNS_ROUND * floor(goes / RUNS_ROUND), RUNS_LEAST * (exp_(RUNS_STEP * fall / known) - 1.0));
}

// How much steeper the water of a place's rivers stands there than their lines do, of these lines' own fall (0: as they do); how much deeper it is, of its own depth (landAt's last).
var<private> stepRuns_: vec4f = vec4f(0.0);
var<private> stepPools_: vec4f = vec4f(0.0);

// The least of its steps, m, and how many times as high the next ones are: any river has its own from two of these, so that its steps are not all as high.
const STEP_LEAST_: f32 = 0.12;
const STEP_TIMES_: f32 = 3.0;

// So far off its bed's edge a river's steps are none of its land's, m: at the most.
const STEP_REACH_: f32 = 60.0;

// Of a river so steep (m/m), half as wide as `half_` (m): how high its steps are, m; how much of its fall is in them.
// (Montgomery and Buffington 1997, as told by docs/rust-plan/24, part 3: pools and fords under 15 m a km, some 6 widths apart; a plain bed to 30; steps and pools to 65, 1 to 4 widths; then
// cascades; and where it runs down a wall, falls.)
fn stepsOf_(fall: f32, half_: f32) -> vec2f {
  let apart: f32 = mix(mix(6.0, 2.5, smoothstep(0.012, 0.04, fall)), 6.0, smoothstep(0.15, 0.5, fall));
  let high: f32 = clamp(2.0 * half_ * apart * fall, STEP_LEAST_, 25.0);
  let much: f32 = smoothstep(0.002, 0.006, fall) * mix(0.5, 0.88, smoothstep(0.015, 0.045, fall));
  return vec2f(high, much);
}

// How steep the face of one of its steps is, so high (m): a brook's a little drop; a wider river's a long white chute, but one in five, a fall; and where it runs down a wall, all of them.
fn stepFace_(k: f32, size: i32, fall: f32, high: f32) -> f32 {
  let chute: f32 = mix(0.25, 0.8, smoothstep(0.01, 0.05, fall)) * min(1.0, 1.2 / high);
  let falls_: f32 = max(smoothstep(0.78, 0.84, one3(vec3i(i32(k), size, 0), 72)) * smoothstep(0.02, 0.05, fall), smoothstep(0.12, 0.35, fall));
  return mix(chute, 3.2, falls_);
}

// The k-th of a river's steps of one size, how high it stands, in that size.
fn stepAt_(k: f32, size: i32) -> f32 {
  return k + 0.55 * one3(vec3i(i32(k), size, 0), 71);
}

// How much of its bow a step's lip has: a true fall's all of it, a chute's hardly any. (The water of a chute with a bowed lip climbed its banks, as in half a pipe: the owner, 2026-12-27, "water
// rising on the side".)
fn stepBowed_(face: f32) -> f32 {
  return mix(0.06, 1.0, smoothstep(0.9, 3.0, face));
}

// Its water so high over its sea (at, in steps of that size), the lips of its true falls so much further up there (bow, in the same, under 0.4): how far under that it stands, over 0; how much
// steeper, of its fall; how much deeper, of its depth. `tall`: how high such a step is, m.
fn stepDown_(at: f32, bow: f32, fall: f32, tall: f32, size: i32) -> vec3f {
  // (The step whose lip is over it, or the next; each pool level from bank to bank, wherever its lips are.)
  var k: f32 = floor(at);
  var steep: f32 = stepFace_(k, size, fall, tall);
  var goes: f32 = bow * stepBowed_(steep);
  if (at >= stepAt_(k, size) + goes) {
    k += 1.0;
    steep = stepFace_(k, size, fall, tall);
    goes = bow * stepBowed_(steep);
  }
  let foot: f32 = stepAt_(k - 1.0, size);
  let high: f32 = stepAt_(k, size) - foot;
  let lip: f32 = foot + high + goes;
  let face: f32 = high * min(fall / steep, 0.6);
  // (Over its lip at once, and out level into its pool at its foot.)
  let t: f32 = clamp((at - lip + face) / face, 0.0, 1.0);
  let after: f32 = exp_(-4.0 * max(0.0, lip - face - at) / high) * (1.0 - t);
  return vec3f(at - foot - high * t * t, select(1.6 * after - 1.0, 2.0 * t * high / face - 1.0 + 1.6 * after, t > 0.0), after - 0.4 * t);
}

// A place's rivers with their lines so gathered, on a piece with points so far apart (px, m).
fn stepped_(w: Water_, px: f32) -> Water_ {
  stepRuns_ = vec4f(0.0);
  stepPools_ = vec4f(0.0);
  if (px > 12.0 || read_ < 0) {
    return w;
  }
  var near: bool = false;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    near = near || (r.y >= 0.25 && r.w > 0.0 && abs(r.x) - bedOf(r.y, w.threads[i]) < STEP_REACH_ + 8.0);
  }
  if (!near) {
    return w;
  }
  // (How each falls, by the whole of it, and how wide it is; near the one it runs into, that one's: there the two are one water.)
  var falls: vec4f = vec4f(0.0);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    if (w.r[i].y >= 0.25 && w.r[i].w > 0.0) {
      falls += max(runsBy_(i32(w.whose[i] + 0.5)).y, 0.0) * vec4f(vec4i(i) == vec4i(0, 1, 2, 3));
    }
  }
  var halves: vec4f = vec4f(ownOf(w.r[0].y, w.threads[0]), ownOf(w.r[1].y, w.threads[1]), ownOf(w.r[2].y, w.threads[2]), ownOf(w.r[3].y, w.threads[3]));
  for (var pass_: i32 = 0; pass_ < 2 + fr.u_zero; pass_++) {
    var fallsOn: vec4f = falls;
    var halvesOn: vec4f = halves;
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      if (w.mate[i] == 0.0 || w.r[i].y < 0.25) {
        continue;
      }
      let m: i32 = i32(abs(w.mate[i])) - 1;
      let by: vec4f = joins_(w.r[m], w.threads[m]) * vec4f(vec4i(i) == vec4i(0, 1, 2, 3));
      let its: vec4f = vec4f(vec4i(m) == vec4i(0, 1, 2, 3));
      fallsOn = mix(fallsOn, vec4f(dot(falls, its)), by);
      halvesOn = mix(halvesOn, vec4f(dot(halves, its)), by);
    }
    falls = fallsOn;
    halves = halvesOn;
  }
  var down: vec4f = vec4f(0.0);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    let mine: vec4f = vec4f(vec4i(i) == vec4i(0, 1, 2, 3));
    let fall: f32 = dot(falls, mine);
    let off: f32 = abs(r.x) - bedOf(r.y, w.threads[i]) - bankOf(r.y) / 0.35;
    if (r.y < 0.25 || r.w <= 0.0 || fall < 0.002 || off > STEP_REACH_) {
      continue;
    }
    let half_: f32 = max(dot(halves, mine), 0.25);
    let own: vec2f = stepsOf_(fall, half_);
    let size: f32 = log_(own.x / STEP_LEAST_) / log_(STEP_TIMES_);
    let first: f32 = floor(size);
    let next: f32 = smoothstep(0.15, 0.85, size - first);
    let across: f32 = min(1.0, r.x * r.x / (half_ * half_));
    // (Its lip is no straight line: broken by blocks a third as wide as itself and less, m across.)
    let blocks: f32 = r.x / (0.3 * half_ + 0.4);
    let block: f32 = floor(blocks);
    let in_: f32 = smoothstep(0.2, 0.8, blocks - block);
    let ragged: f32 = mix(one3(vec3i(i32(block), 0, 0), 73), one3(vec3i(i32(block) + 1, 0, 0), 73), in_);
    var got: vec3f = vec3f(0.0);
    for (var k: i32 = 0; k < 2 + fr.u_zero; k++) {
      let high: f32 = STEP_LEAST_ * exp_((first + f32(k)) * log_(STEP_TIMES_));
      // (None the piece cannot hold; and its gorge's walls come up beside it, the further off the deeper.)
      let much: f32 = select(1.0 - next, next, k == 1) * smoothstep(2.0, 5.0, high / (fall * px)) * (1.0 - smoothstep(1.0, min(STEP_REACH_, 7.0 + 2.5 * high), off));
      if (much > 0.0) {
        // (Neither its bow nor its breaks go further up it than some part of its own width: a brook's water leant from its banks to its middle, as in half a pipe.)
        let goes: f32 = half_ * fall / high;
        got += much * vec3f(high, 1.0, 1.0) * stepDown_(r.z / high, min(0.18, 0.5 * goes) * (1.0 - across) + min(0.16, 0.4 * goes) * ragged, fall, high, i32(first) + k);
      }
    }
    // (A braided one's water goes over its gravel by many ways at once.)
    got *= own.y * (1.0 - 0.7 * max(0.0, w.threads[i]));
    down += got.x * mine;
    stepRuns_ += got.y * mine;
    stepPools_ += got.z * mine;
  }
  var out: Water_ = w;
  out.r[0].z -= down.x;
  out.r[1].z -= down.y;
  out.r[2].z -= down.z;
  out.r[3].z -= down.w;
  return out;
}
