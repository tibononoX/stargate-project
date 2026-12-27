//! uses: metal, noised, teltak

// The Tel'tak's inside (forms::teltak, docs/TELTAK_PLAN.md): what is cut on its gold walls, seen into; its floor; the light of its lamps, and its rooms as a polished face gives them
// back. All in metres of the ship's own frame.

// The writing on the gold inside: hieroglyphs in upright columns, a raised rule between two (forms::teltak::writing, the picture's second byte: how far in from the nearest edge of a
// sign or a rule a place is, half of it on that edge; sixteen columns 12 cm wide of fourteen signs), each column one of the picture's, begun at a sign of its own; how high it stands
// there, 0 to 1, its edges round.
fn script_(l: vec2f, px: f32) -> f32 {
  let own: vec2f = inlayHash_(vec2f(floor(l.x / 0.12), 3.0));
  let at: vec2f = vec2f((floor(16.0 * own.x) + fract(l.x / 0.12)) / 16.0, fract(l.y / 1.64625 + floor(14.0 * own.y) / 14.0));
  let soft: f32 = 0.17 + 40.0 * px;
  let high: f32 = smoothstep(0.55 - soft, 0.55 + soft, look_u_glyphs(at, log2(max(px * 1066.67, 1.0))).y);
  // (Too fine to tell apart from far: its mean.)
  return mix(0.42, high, smoothstep(0.05, 0.018, px));
}
// A border of pointed leaves between two rails, each a rim, a hollow, a blade with a rib down its middle; `l.x` in leaves, `size`: how wide one is, how high the border.
fn borderLeaves_(l: vec2f, size: vec2f, px: f32) -> f32 {
  let w: f32 = size.x;
  let x: f32 = abs(fract(l.x) - 0.5) * w;
  let half_: f32 = 0.43 * w;
  let tip: f32 = 0.90 * size.y;
  let from_: f32 = 0.50 * size.y;
  let r: f32 = (half_ * half_ + (tip - from_) * (tip - from_)) / (2.0 * half_);
  let d: f32 = max(length(vec2f(x + r - half_, max(l.y - from_, 0.0))) - r, 0.10 * size.y - l.y);
  let s: f32 = 0.0012 + 0.7 * px;
  let rim: f32 = smoothstep(0.075 * w + s, 0.075 * w - s, abs(d + 0.075 * w));
  let blade: f32 = smoothstep(-0.20 * w + s, -0.20 * w - 2.0 * s - 0.05 * w, d) * (0.62 + 0.38 * smoothstep(0.05 * w + s, 0.0, x));
  let rail: f32 = smoothstep(0.045 * size.y + s, 0.045 * size.y - s, min(l.y, size.y - l.y));
  return mix(0.5, max(max(rim, blade), rail), smoothstep(0.30 * w, 0.10 * w, px));
}
// The face of the console under its windshield: works of a machine, one side the other's mirror; three rows of plates, a narrow one by a wide one, each as high as it likes, a groove
// between two; on each upright ribs, level bars between two posts, a chevron in a chevron, a frame in a frame, or a block with a slot in it.
fn machine_(l: vec2f, size: vec2f, px: f32) -> f32 {
  let x: f32 = abs(l.x - 0.5 * size.x) + 0.055;
  let two: f32 = fract(x / 0.29) * 0.29;
  let wide: bool = two > 0.11;
  let cell: vec2f = vec2f(select(0.11, 0.18, wide), size.y / 3.0);
  // (The wide ones' rows half a row off the narrow ones'.)
  let row: f32 = l.y / cell.y + select(0.0, 0.5, wide);
  let own: vec2f = inlayHash_(vec2f(2.0 * floor(x / 0.29) + select(0.0, 1.0, wide), floor(row)) + vec2f(17.0, 5.0));
  let up: f32 = fract(row) * cell.y;
  let q: vec2f = abs(vec2f(select(two, two - 0.11, wide), up) - 0.5 * cell);
  let e: f32 = 0.0016 + 0.7 * px;
  let kind: i32 = i32(5.0 * own.x);
  var pitch: f32 = 0.036;
  var at: f32 = q.x;
  var solid: f32 = 0.0;
  if (kind == 1) {
    at = up;
    solid = smoothstep(0.34 * cell.x - e, 0.34 * cell.x + e, q.x);
  } else if (kind == 2) {
    at = up + 0.75 * max(q.x - 0.012, 0.0);
    pitch = 0.056;
  } else if (kind == 3) {
    at = max(q.x + 0.5 * (cell.y - cell.x), q.y) + 0.010;
    pitch = 0.043;
  } else if (kind == 4) {
    let b: f32 = max(q.x - 0.32 * cell.x, q.y - 0.26 * cell.y);
    solid = smoothstep(e, -e, b) * (1.0 - 0.8 * smoothstep(e, -e, max(q.x - 0.20 * cell.x, q.y - 0.05 * cell.y)));
  }
  let rib: f32 = smoothstep(0.27 * pitch + e, 0.27 * pitch - e, abs(fract(at / pitch) - 0.5) * pitch);
  let edge: f32 = min(0.5 * cell.x - q.x, 0.5 * cell.y - q.y);
  let high: f32 = (0.12 + 0.36 * own.y + 0.50 * max(select(rib, 0.0, kind == 4), solid)) * smoothstep(0.0035 - e, 0.0035 + e, edge);
  return mix(0.42, high, smoothstep(0.030, 0.011, px));
}
// Which is cut there: the walls' signs, a border of leaves (1), the console's works (2).
fn high_(cut_: i32, l: vec2f, size: vec2f, px: f32) -> f32 {
  if (cut_ == 1) {
    return borderLeaves_(l, size, px);
  }
  if (cut_ == 2) {
    return machine_(l, size, px);
  }
  return script_(l, px);
}
// What stands out of a gold wall as one sees it: where on it the look ends (it goes in under what is before it), how high that is, how it slopes there, for each metre along its two
// ways; how much of the strongest lamp's light comes to it past what stands by it, how much of the light all round.
struct Relief_ {
  high: f32,
  slope: vec2f,
  lit: f32,
  open: f32,
}
const DEEP_: f32 = 0.0075;
fn relief_(cut_: i32, l: vec2f, size: vec2f, px: f32, w: SkinWays_, n: vec3f, v: vec3f, lamp: vec3f) -> Relief_ {
  let near: f32 = smoothstep(0.0075, 0.0035, px);
  var at: vec2f = l;
  if (near > 0.0) {
    let way: vec2f = -shifts_(w, v, n) * DEEP_ * near;
    var gap: f32 = 1.0 - high_(cut_, l, size, px);
    var gone: f32 = 0.0;
    for (var k: i32 = 1; k <= 9; k++) {
      let t: f32 = f32(k) / 9.0;
      let next: f32 = 1.0 - t - high_(cut_, l + way * t, size, px);
      if (next <= 0.0) {
        gone += (t - gone) * gap / max(gap - next, 1e-4);
        break;
      }
      gap = next;
      gone = t;
    }
    at = l + way * gone;
  }
  let high: f32 = high_(cut_, at, size, px);
  let e: f32 = max(0.0011, 0.75 * px);
  let ex: vec2f = vec2f(e / max(length(w.along), 1e-5), 0.0);
  let ey: vec2f = vec2f(0.0, e / max(length(w.up), 1e-5));
  let slope: vec2f = vec2f(high_(cut_, at + ex, size, px) - high_(cut_, at - ex, size, px), high_(cut_, at + ey, size, px) - high_(cut_, at - ey, size, px)) * DEEP_ / (2.0 * e);
  var lit: f32 = 1.0;
  if (near > 0.0) {
    let up: vec2f = shifts_(w, lamp, n) * DEEP_ * (1.0 - high);
    for (var k: i32 = 1; k <= 5; k++) {
      let t: f32 = f32(k) / 5.0;
      lit = min(lit, 1.0 - smoothstep(0.02, 0.30, high_(cut_, at + up * t, size, px) - mix(high, 1.0, t)));
    }
    lit = mix(1.0, lit, near);
  }
  // (Low, and high things by it: little of the light all round gets there.)
  let by: f32 = high_(cut_, at, size, max(px, 0.0065));
  return Relief_(high, slope, lit, clamp(1.0 - 0.62 * (1.0 - high) * (0.45 + 0.9 * by), 0.25, 1.0));
}

// Its lamps: where each is, how strong. The hold's two and the four on its end walls; the pod room's two and the one on its pods; the cockpit's two; the passage's to its hatch, the
// alcove's; the strip along its front console, lit from as near along it as one is.
const LAMPS_: array<vec4f, 14> = array<vec4f, 14>(vec4f(1.50, 4.75, -2.30, 7.20), vec4f(-1.50, 4.75, -2.30, 7.20), vec4f(0.98, 2.92, -0.05, 0.12), vec4f(-0.98, 2.92, -0.05, 0.12), vec4f(1.39, 2.92, -4.36, 0.12), vec4f(-1.39, 2.92, -4.36, 0.12), vec4f(0.0, 5.35, 1.10, 5.90), vec4f(0.0, 5.35, 3.30, 5.90), vec4f(0.0, 4.90, 1.70, 2.60), vec4f(0.0, 5.60, 7.10, 9.0), vec4f(0.0, 4.05, 8.95, 0.90), vec4f(-2.44, 3.95, 2.94, 1.0), vec4f(2.20, 3.95, 2.94, 0.80), vec4f(0.0, 4.50, 9.88, 0.30));
fn lampFrom_(k: i32, p: vec3f) -> vec3f {
  return vec3f(select(LAMPS_[k].x, clamp(p.x, -0.66, 0.66), k == 13), LAMPS_[k].yz);
}
// Those a place gets light from: a wall stands between the hold and the rest.
fn lampsBy_(p: vec3f) -> vec2i {
  return select(vec2i(6, 14), vec2i(0, 6), p.z < 0.198);
}
// What of one falls square on a face at a place. `power`: the hold's, the cockpit's.
fn lampAt_(k: i32, far: f32, power: vec2f) -> vec3f {
  let tint: vec3f = select(select(vec3f(1.0, 0.89, 0.74), vec3f(1.0, 0.62, 0.48), k == 10 || k == 13), vec3f(0.50, 0.62, 1.0), k == 8);
  return tint * select(power.x, power.y, k == 9 || k == 10 || k == 13) * LAMPS_[k].w / (select(0.5, 0.05, (k > 1 && k < 6) || k == 13) + far);
}
// The way most of their light comes from at a place.
fn lampMost_(p: vec3f) -> vec3f {
  var sum: vec3f = vec3f(0.0, 1e-4, 0.0);
  let by: vec2i = lampsBy_(p);
  for (var k: i32 = by.x; k < by.y; k++) {
    let d: vec3f = lampFrom_(k, p) - p;
    let far: f32 = dot(d, d);
    sum += d / sqrt(max(far, 1e-4)) * lampAt_(k, far, vec2f(1.0)).x;
  }
  return normalize(sum);
}
// Their light at a place, on a face turned `n`, so rough, seen from `v`: what falls there straight (1: a lit room's), what comes off the walls, what the face gives back of the lamps
// themselves.
struct RoomLit_ {
  falls: vec3f,
  round_: vec3f,
  shines: vec3f,
}
fn roomLit_(p: vec3f, n: vec3f, v: vec3f, rough: f32, power: vec2f) -> RoomLit_ {
  var all: RoomLit_ = RoomLit_(vec3f(0.0), vec3f(0.0), vec3f(0.0));
  // (None of them is a point: a hand or two wide.)
  let broad: f32 = sqrt(rough * rough + 0.03);
  let by: vec2i = lampsBy_(p);
  for (var k: i32 = by.x; k < by.y; k++) {
    let d: vec3f = lampFrom_(k, p) - p;
    let far: f32 = dot(d, d);
    let way: vec3f = d / sqrt(max(far, 1e-4));
    let lit: vec3f = lampAt_(k, far, power);
    all.round_ += 0.34 * lit;
    all.falls += 0.66 * lit * max(dot(n, way), 0.0);
    // (Close by one, it is no point at all: its shine is spread.)
    all.shines += lit * (0.5 + far) / (1.9 + far) * lobe_(n, v, way, broad);
  }
  return all;
}
// The red ball before each of its seats (forms::teltak::cockpit), the one on a place's own side: its middle; the way its arm goes from it.
fn ember_(p: vec3f) -> vec3f {
  return vec3f(select(-0.6204, 0.6204, p.x > 0.0), 4.224, 9.7548);
}
const EMBER_ARM_: vec3f = vec3f(0.0, -0.394, 0.919);
// Its light on a face at a place: none on what its cup hides from it.
fn emberFalls_(p: vec3f, n: vec3f) -> vec3f {
  let d: vec3f = ember_(p) - p;
  let far: f32 = dot(d, d);
  let way: vec3f = d / sqrt(max(far, 1e-4));
  let out: f32 = smoothstep(0.55, 0.05, dot(-way, EMBER_ARM_)) * smoothstep(8.0, 8.8, p.z);
  return vec3f(1.0, 0.13, 0.07) * 0.06 / (0.02 + far) * max(dot(n, way), 0.0) * out;
}
// What a polished face at a place gives back of the room along `r`, soft by how rough it is: the room as a box, its gold walls as high as they go, the pods, the dark over them, the floor;
// each as light as the room's two lamps make it there.
fn roomSeen_(p: vec3f, r: vec3f, rough: f32, power: vec2f) -> vec3f {
  let hold: bool = p.z < 0.198;
  let up: bool = !hold && p.y > 3.5 && p.z > 4.2;
  var lo: vec3f = vec3f(-2.64, 1.98, 0.30);
  var hi: vec3f = vec3f(2.64, 5.60, 4.37);
  var lamps: vec2i = vec2i(6, 7);
  if (hold) {
    lo = vec3f(-2.70, 1.98, -4.42);
    hi = vec3f(2.70, 5.55, 0.10);
    lamps = vec2i(0, 1);
  }
  if (up) {
    lo = vec3f(-1.95, 3.56, 4.37);
    hi = vec3f(1.95, 6.00, 9.95);
    lamps = vec2i(9, 9);
  }
  let d: vec3f = select(r, vec3f(1e-3), abs(r) < vec3f(1e-3));
  let to: vec3f = max((lo - p) / d, (hi - p) / d);
  let t: f32 = clamp(min(to.x, min(to.y, to.z)), 0.02, 9.0);
  let q: vec3f = p + r * t;
  let w: f32 = 0.05 + 1.5 * rough * rough * t;
  let gold: vec3f = vec3f(0.235, 0.130, 0.036);
  var wall: vec3f = vec3f(0.024, 0.020, 0.016);
  if (hold) {
    wall = mix(gold, vec3f(0.014, 0.019, 0.032), smoothstep(3.5 - w, 3.5 + w, q.y));
  } else if (!up) {
    wall = mix(gold, vec3f(0.012), smoothstep(4.95 - w, 4.95 + w, q.y));
    let x: f32 = abs(q.x);
    let pods: f32 = smoothstep(0.92 - w, 0.92 + w, x) * smoothstep(2.12 + w, 2.12 - w, x) * smoothstep(4.55 + w, 4.55 - w, q.y);
    wall = mix(wall, mix(vec3f(0.013), vec3f(0.085, 0.115, 0.175), pods), smoothstep(lo.z + 0.05 + w, lo.z + 0.02, q.z));
    wall = mix(wall, mix(gold, vec3f(0.012), smoothstep(3.56 - w, 3.56 + w, q.y)), smoothstep(hi.z - 0.05 - w, hi.z - 0.02, q.z));
  }
  wall = mix(wall, vec3f(0.009), smoothstep(lo.y + w, lo.y, q.y));
  wall = mix(wall, vec3f(0.016, 0.014, 0.012), smoothstep(hi.y - w, hi.y, q.y));
  var lit: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 2; k++) {
    let l: i32 = select(lamps.x, lamps.y, k == 1);
    let off: vec3f = LAMPS_[l].xyz - q;
    lit += lampAt_(l, dot(off, off), power) * select(0.62, 0.40, up);
  }
  return wall * lit;
}
// How open a place of its rooms is to the light all round: less by the foot of a wall, and on the floor by it.
fn roomOpen_(p: vec3f, n: vec3f) -> f32 {
  let up: bool = p.y > 3.5 && p.z > 4.2;
  let over: f32 = p.y - select(1.98, 3.564, up);
  let foot: f32 = exp(-max(over, 0.0) / 0.20) * (1.0 - abs(n.y));
  // (How far its wall is; the hatch's and the alcove's casings stand out of the pod room's.)
  let side: f32 = select(select(2.64, 1.93, p.z > 1.6), select(2.70, mix(2.4, 1.85, clamp((p.z - 4.4) / 2.4, 0.0, 1.0)), up), up || p.z < 0.198);
  let end: f32 = select(abs(p.z - 0.30), min(p.z + 4.42, 0.10 - p.z), p.z < 0.10);
  let by: f32 = max(min(side - abs(p.x), select(end, 9.0, up)), 0.0);
  return (1.0 - 0.45 * foot) * (1.0 - 0.45 * exp(-by / 0.22) * smoothstep(0.7, 0.95, n.y));
}
// How much of the open hatch a polished floor gives back at a place inside, looked at along `r` from it: its shape, soft at its edges.
fn hatchBack_(p: vec3f, r: vec3f) -> f32 {
  if (r.x > -0.02) {
    return 0.0;
  }
  let q: vec3f = p + r * ((-1.95 - p.x) / r.x);
  let d: vec2f = abs(q.zy - vec2f(2.94, 3.03)) / vec2f(0.90, 1.03);
  return smoothstep(1.12, 0.86, max(max(d.x, d.y), (d.x + d.y) / 1.56));
}
// How much of the day a place inside sees through an opening of so many m², its middle there.
fn dayIn_(p: vec3f, n: vec3f, middle: vec3f, wide: f32) -> f32 {
  let d: vec3f = middle - p;
  let far: f32 = max(dot(d, d), 1e-3);
  return min(wide * (0.15 + 0.85 * max(dot(n, d / sqrt(far)), 0.0)) / (3.14159 * far + wide), 1.0);
}
// Its floor: dark slabs a pace wide, polished, scuffed where one walks; a fine joint between two.
fn floored_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, px: f32) -> Skin_ {
  let q: vec2f = p.xz / 0.792 + vec2f(0.5, 0.1);
  let own: vec2f = inlayHash_(floor(q) + 11.0);
  let off: vec2f = (fract(q) - 0.5) * 0.792;
  let e: vec2f = 0.396 - abs(off);
  let far: f32 = min(e.x, e.y);
  let joint: f32 = grooved_(far, 0.0022, px);
  let near: f32 = smoothstep(0.006, 0.002, px);
  let lean: vec2f = select(vec2f(0.0, sign(off.y)), vec2f(sign(off.x), 0.0), e.x < e.y) * 0.35 * smoothstep(0.007, 0.002, far) * near;
  let a: vec3f = skinSlant_(p);
  let scuffs: f32 = smoothstep(0.42, 0.74, 0.5 * metalNoise_(a * 1.7 + 8.0).w + 0.3 * metalNoise_(a * 6.1 + 3.0).w + 0.2 * m.rubs_ + 0.1);
  let tone: vec3f = col * (1.0 + 0.16 * (own.x - 0.5)) * (1.0 + 0.4 * (m.tones_ - 1.0)) * (1.0 + 0.25 * scuffs) * (1.0 - 0.75 * joint);
  return Skin_(tone, normalize(metalOut_(n, 0.12 * m.slope) + vec3f(lean.x, 0.0, lean.y)), clamp(0.17 + 0.05 * (own.y - 0.5) + 0.17 * scuffs + 0.4 * joint, 0.12, 0.8), 0.0, 1.0 - 0.6 * joint, 1.0);
}
// Plain grey stone, its stair's: matt, grained, a little pitted.
fn hewn_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, rim: SkinRim_, w: SkinWays_, px: f32) -> Skin_ {
  let a: vec3f = skinSlant_(p);
  let cloud: f32 = 0.6 * metalNoise_(a * 2.3 + 6.0).w + 0.4 * metalNoise_(a * 9.1 + 1.0).w;
  let grit_: vec4f = metalNoise_(a * 71.0 + 5.0);
  let near: f32 = smoothstep(0.008, 0.003, px);
  let pit: f32 = smoothstep(0.72, 0.90, grit_.w) * near;
  let tone: vec3f = col * (0.86 + 0.28 * cloud) * (1.0 + 0.5 * (m.tones_ - 1.0)) * (1.0 - 0.14 * pit) * (1.0 - 0.25 * rim.dirt) * (1.0 + 0.22 * rim.bare);
  let out: vec3f = normalize(metalOut_(n, 1.2 * m.slope + 0.06 * near * grit_.xyz) + w.along * rim.lean.x + w.up * rim.lean.y);
  return Skin_(tone, out, 0.78, 0.0, 1.0 - 0.3 * pit, 1.0);
}
