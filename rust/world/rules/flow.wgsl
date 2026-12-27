//! uses: bound, made/blocks, made/ground, made/inputs, made/pieces, made/rivers, sea, sums, world

// How a river's water runs (docs/rust-plan/24, RW4): its speed, from its fall as its map's squares keep it to each pixel of it, and what slides downstream with it: its ripples, the lanes
// of rough and smooth water drawn out along it, its white water.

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

// How fast a piece's point has its two rivers run in their middle (landAt's last: `lastRuns_`), eight bits each, the finer the slower.
const FASTEST_: f32 = 12.0;
fn speedsPacked_() -> u32 {
  if ((lastRivers.z & 262144u) == 0u || read_ < 0) {
    return 0u;
  }
  // (Its world's pull, from how much taller than the Earth's its trees stand by it: own_forms.rs `tall_of`.)
  let pull: f32 = 1.0 / (world_.tall_ * world_.tall_ * world_.tall_);
  var kept: vec2u = vec2u(0u);
  for (var i: i32 = 0; i < 2 + fr.u_zero; i++) {
    let own: f32 = lastRuns_[i + 2];
    if (own <= 0.0) {
      continue;
    }
    let runs: vec2f = runsBy_(i32(lastRuns_[i] + 0.5));
    // (Held up level by the lake or the sea it ends in, it still moves on, as down a centimetre a kilometre.)
    let v: f32 = speedOf_(deepOf(own), max(runs.y, RUNS_LEAST), pull);
    let k: u32 = u32(sqrt(min(1.0, v / FASTEST_)) * 255.0 + 0.5);
    if (i == 0) {
      kept.x = k;
    } else {
      kept.y = k;
    }
  }
  return kept.x | (kept.y << 8u);
}

// The same with the way each runs there, eight bits more, by how far off it the points beside are (m, two halves each: `off`, by the slots of `one`, its number's last bits in `rest`: a
// point's four neighbours, `mine` its own): that grows to its left looking downstream, and a piece's second way goes against the land's.
fn offOf_(id: u32, one: vec3u, rest: u32, else_: f32) -> f32 {
  if (((((one.x >> 17u) & 7u) | (((rest >> 14u) & 3u) << 3u)) == id)) {
    return unpack2x16float(one.z).x;
  }
  if (((((one.y >> 17u) & 7u) | (((rest >> 16u) & 3u) << 3u)) == id)) {
    return unpack2x16float(one.z).y;
  }
  return else_;
}
fn runsPacked_(speeds: u32, mine: vec3u, rest: u32, near: array<vec3u, 4>, rests: vec4u) -> u32 {
  var out: u32 = 0u;
  let own: vec2f = unpack2x16float(mine.z);
  for (var i: i32 = 0; i < 2 + fr.u_zero; i++) {
    let fast: u32 = (speeds >> u32(8 * i)) & 255u;
    if (fast == 0u) {
      continue;
    }
    let id: u32 = select((mine.y >> 17u) & 7u, (mine.x >> 17u) & 7u, i == 0) | (((rest >> u32(14 + 2 * i)) & 3u) << 3u);
    let off: f32 = select(own.y, own.x, i == 0);
    let g: vec2f = vec2f(offOf_(id, near[1], rests.y, off) - offOf_(id, near[0], rests.x, off), offOf_(id, near[3], rests.w, off) - offOf_(id, near[2], rests.z, off));
    if (dot(g, g) <= 0.0) {
      continue;
    }
    let way: u32 = u32((atan2(-g.x, -g.y) / 6.2831853 + 1.0) * 256.0 + 0.5) & 255u;
    out |= ((fast << 8u) | way) << u32(16 * i);
  }
  return out;
}

// How a pixel's water moves, m a second, in the eye's level plane (`v_rel.xz`): none but on a river. Kept in twenty bits, eleven for its way, in the last ones of what its pixel keeps of
// how wide it is and of its climate, over the eight its land's form has there (`formedClimate_`): a five hundredth of it, on a river alone. No room was left.
// (Slower than the least of these, m a second, it lies as a lake does.)
const FLOWS_LEAST_: f32 = 0.02;
var<private> flow_: vec2f = vec2f(0.0);
fn flowKept_() -> u32 {
  let fast: u32 = u32(sqrt(min(1.0, length(flow_) / FASTEST_)) * 511.0 + 0.5);
  if (fast == 0u) {
    return 0u;
  }
  return (fast << 11u) | (u32((atan2(flow_.y, flow_.x) / 6.2831853 + 1.0) * 2048.0 + 0.5) & 2047u);
}
// Whether a pixel's water, as it is packed, is a river's.
fn flows_(water: u32) -> bool {
  return (water >> 19u) > ICE_PACKED_ && ((water >> 12u) & 127u) != 0u;
}
fn flowInto_(wide: u32, climate: vec2u) -> vec3u {
  let v: u32 = flowKept_();
  return vec3u((wide & ~255u) | (v & 255u), (climate & vec2u(~0x3f00u)) | (vec2u(v, v >> 6u) & vec2u(0x3f00u)));
}
fn flowRead_(wide: u32, water: u32, climate: vec2u) {
  flow_ = vec2f(0.0);
  if (!flows_(water)) {
    return;
  }
  let v: u32 = (wide & 255u) | (climate.x & 0x3f00u) | ((climate.y & 0x3f00u) << 6u);
  let fast: f32 = f32(v >> 11u) / 511.0;
  let way: f32 = f32(v & 2047u) * (6.2831853 / 2048.0);
  flow_ = FASTEST_ * fast * fast * vec2f(cos(way), sin(way));
}

// What rides on it is carried along for a while, faded out and begun again elsewhere, two of them half a turn apart: carried on and on, water that runs faster in the middle than at its
// banks would draw it out for ever. Of each: how long it has been carried, s, from its middle; how much of it shows, the two at the strength of one alone (they know nothing of each other,
// and mixed would be flatter); which turn it is in. Worked out once a pixel.
const CARRIED_: f32 = 2.5;
var<private> carriedOn_: array<vec3f, 2>;
fn carriedBy_(p: vec2f) {
  // (Not all of it at once, or the whole river was seen to breathe: by two swells some 50 m long, whole in the square.)
  let t: f32 = fr.u_seaWaves.z / CARRIED_ + 0.25 * (sin(p.x * (41.0 * 6.2831853 / SEA_SIDE_)) + sin(p.y * (37.0 * 6.2831853 / SEA_SIDE_))) + 1.0;
  let one: f32 = fract(t);
  let two: f32 = fract(t + 0.5);
  let shown: vec2f = 1.0 - abs(2.0 * vec2f(one, two) - 1.0);
  let both: f32 = 1.0 / length(shown);
  carriedOn_[0] = vec3f(CARRIED_ * (one - 0.5), both * shown.x, floor(t));
  carriedOn_[1] = vec3f(CARRIED_ * (two - 0.5), both * shown.y, floor(t + 0.5) + 0.5);
}
// How swift it is: how fast by how fast its own waves could run at the most, so deep. Near 1 it breaks.
fn flowSwift_(fast: f32, deep: f32) -> f32 {
  return fast * sqrt(world_.tall_ * world_.tall_ * world_.tall_ / (9.81 * max(deep, 0.3)));
}

// A soft field over the sea's square, -1 to 1, a cell of it 1 / many of its side (a power of two), `n` its own number: `groupsAt`'s one field for a quarter of its price (each cost a frame
// over a river some 0.15 ms: eight of them were as dear as its waves).
fn flowField_(p: vec2f, many: i32, n: i32) -> f32 {
  let at: vec2f = p * (f32(many) / SEA_SIDE_);
  let low: vec2f = floor(at);
  let f: vec2f = at - low;
  let u: vec2f = f * f * (3.0 - 2.0 * f);
  let i: vec2i = vec2i(low);
  let x: vec4i = (i.x + vec4i(0, 1, 0, 1)) & vec4i(many - 1);
  let y: vec4i = (i.y + vec4i(0, 0, 1, 1)) & vec4i(many - 1);
  var h: vec4u = vec4u(x + y * 16411 + n * 7919) * 2654435769u;
  h = (h ^ (h >> vec4u(15u))) * 2246822519u;
  let c: vec4f = vec4f(h >> vec4u(8u)) * (2.0 / 16777216.0) - 1.0;
  return mix(mix(c.x, c.y, u.x), mix(c.z, c.w, u.x), u.y);
}

// How rough or smooth its lane is, -1 to 1 (most within a half); how white it is, 0 to 1. Worked out once a pixel, before it is lit.
var<private> lane_: f32 = 0.0;
var<private> white_: f32 = 0.0;
fn flowSeen_(deep: f32, px: f32) {
  lane_ = 0.0;
  white_ = 0.0;
  let fast: f32 = length(flow_);
  if (fast < FLOWS_LEAST_) {
    return;
  }
  let p: vec2f = fr.u_seaWaves.xy + v_rel.xz;
  carriedBy_(p);
  let swift: f32 = flowSwift_(fast, deep);
  // (Seen from too far to tell its streaks, as white as they are on the whole.)
  let cover: f32 = 0.37 * smoothstep(0.6, 1.15, swift);
  let broad: f32 = 1.0 - smoothstep(1.2, 3.5, px);
  if (broad <= 0.0) {
    white_ = cover;
    return;
  }
  let way: vec2f = flow_ / fast;
  // (Lanes some 4 m wide, which its bed holds where they are, and streaks of half a metre that slide through them, each longer along its way: a soft field read at two places along it. The streaks
  // where it may be white alone, torn by what is finer at one's feet.)
  let breaks: bool = swift > 0.45;
  let slim: f32 = select(0.0, 1.0 - smoothstep(0.15, 0.5, px), breaks);
  let fine: f32 = select(0.0, 1.0 - smoothstep(0.04, 0.1, px), breaks);
  let lanes: f32 = 1.4 * (flowField_(p - 2.4 * way, 512, 1) + flowField_(p + 2.4 * way, 512, 1));
  lane_ = clamp(0.4 * broad * lanes, -1.0, 1.0);
  if (!breaks) {
    return;
  }
  // (Of both together, whose spread is 1, what stands over so much: a third of it as it breaks, a hundredth at half as swift as that.)
  let edge: f32 = 2.6 - 2.3 * smoothstep(0.4, 1.15, swift);
  // (By its streaks more than by its lanes from near, or a brook's foam lay on it in patches as wide as itself.)
  var white: f32 = mix(0.9, 0.6, slim) * lanes;
  // (Where no streak could bring it over, none is asked for.)
  if (slim <= 0.0 || white + 2.0 < edge - 0.8) {
    white_ = mix(cover, smoothstep(edge - 0.8, edge + 1.1, white), broad);
    return;
  }
  var streaks: f32 = 0.0;
  for (var k: i32 = 0; k < 2 + fr.u_zero; k++) {
    let by: vec3f = carriedOn_[k];
    let at: vec2f = p - by.x * flow_ + vec2f(37.0, 61.0) * by.z;
    streaks += by.y * (flowField_(at - 0.35 * way, 4096, 2) + flowField_(at + 0.35 * way, 4096, 2));
    // (By the stronger of the two alone, gone as they are equal.)
    let most: f32 = 1.0 - 4.0 * abs(by.x) / CARRIED_;
    if (fine > 0.0 && most > 0.0) {
      // (Bent by the streaks it lies in, or its cells showed as little squares.)
      streaks += 0.55 * fine * most * flowField_(at + 0.16 * vec2f(streaks, -streaks) + 0.3 * way.yx * streaks, 16384, 3);
    }
  }
  // (Thin at its edges and thick within: with a hard edge it was paper cut out and laid on it.)
  white += 1.4 * slim * streaks;
  white_ = mix(cover, smoothstep(edge - 0.8, edge + 1.1, white), broad);
}

// How a river's surface leans at p, m of the sea's square, along its two ways, and the spread of the slopes left to its roughness, as `wavesAt` has the sea's: ripples from some 3 m long
// to a hand's width, no longer than five times as deep as it is, their crests across its way more than along it, carried downstream. wind: the spread of what the wind gives it.
fn flowWaves_(p: vec2f, look: vec3f, px: f32, wind: f32, deep: f32) -> vec3f {
  let fast: f32 = length(flow_);
  let way: vec2f = flow_ / max(fast, 1e-4);
  let swift: f32 = flowSwift_(fast, deep);
  let spread: f32 = (0.4 * wind + 0.002 + 0.04 * swift * swift) * exp2(1.6 * lane_);
  let along: vec2f = look.xz / max(length(look.xz), 1e-4);
  let share: f32 = SEA_HELD_ * spread / 9.0;
  // (How wide a pixel lies on it across the view and along it, as `wavesAt` has it.)
  let lies: mat2x2f = px * mat2x2f(vec2f(along.y, along.x / max(look.y, 0.01)), vec2f(-along.x, along.y / max(look.y, 0.01)));
  let much: f32 = min(1.0, 4.0 * swift);
  var lean: vec2f = vec2f(0.0);
  var left: f32 = spread;
  for (var i: i32 = 0; i < 9 + fr.u_zero; i++) {
    // (The sea's own waves from 2.8 m long, then the same ones four times as short.)
    let n: i32 = select(i + 6, i + 10, i < 2);
    let times: f32 = select(4.0, 1.0, i < 2);
    let size: f32 = SEA_LONGEST_ * exp2(-0.5 * f32(n)) / times;
    // (Under three pixels long nothing of it is left: `keep`.)
    if (px > 0.32 * size) {
      break;
    }
    let risen: f32 = 1.0 - smoothstep(3.0, 6.0, size / max(deep, 0.1));
    if (risen <= 0.0) {
      continue;
    }
    // (One wave a size in each of the two turns: as strong as both in each, for half the sums.)
    for (var j: i32 = 0; j < 2; j++) {
      let turn: vec3f = select(carriedOn_[1], carriedOn_[0], j == 0);
      let told: vec3f = SEA_TOLD_[2 * n + j];
      let k: vec2f = times * told.xy * (6.2831853 / SEA_SIDE_);
      let wide: f32 = length(lies * k);
      let to: vec2f = k * (size / 6.2831853);
      let across: f32 = dot(to, way) * dot(to, way);
      let keep: f32 = risen * (1.0 - smoothstep(0.6, 2.0, wide)) * mix(1.0, 0.45 + 1.1 * across, much);
      if (keep <= 0.0) {
        continue;
      }
      let at: f32 = dot(k, p) - sqrt(times) * told.z * (6.2831853 / SEA_TIME_) * fr.u_seaWaves.z + 2.4 * f32((2 * i + j) * (2 * i + j));
      lean += keep * turn.y * sqrt(2.0 * share) * to * cos(at - dot(k, flow_) * turn.x + 1.7 * turn.z * f32(i + 1));
      left -= share * keep * keep * turn.y * turn.y;
    }
  }
  return vec3f(lean, max(left, 0.3 * spread));
}
