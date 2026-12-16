// The land's pieces into the buffer: what its colour needs at each pixel (glLandOnce.ts FS_PACK).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: land.wgsl.

var<private> gl_FragCoord: vec4f;

struct Four_ { u: array<vec4f, 2>, W: array<vec4f, 2>, t: array<vec4f, 2>, id: array<vec4u, 2>, runs: array<vec4u, 2>, lies: vec2f, at: vec2f }

struct River_ { r: vec4f, t: f32, known: f32 }

var<private> v_at: vec3f;

var<private> v_out: vec3f;

var<private> v_way: vec3f;

var<private> v_q: vec3f;

var<private> v_depth: f32;

var<private> v_slots: vec4i;

var<private> v_abk: vec3f;

var<private> v_along: vec3f;

var<private> v_climate: vec2f;

var<private> v_shape: vec3f;

var<private> v_k: vec3f;

var<private> v_lie: vec3f;

var<private> v_north: vec3f;

// Its water where its slopes were read last (terrain.ts WATER_KEPT_GLSL): how deep it is, m (under 0: how high the ground stands over it), what a river covers of it, its salt, its gravel.
var<private> pieceWater_: vec4f = vec4f(-60.0, 0.0, 0.0, 0.0);

// A dry world's craters where its slopes were read last (terrain.ts CRATERS_KEPT_GLSL): how high they lie, m, how fresh they are; 0 elsewhere.
var<private> pieceCraters_: vec2f = vec2f(0.0);

// Whether a river is near enough there for each pixel to draw it (riverPixels.ts).
var<private> riversBy_: bool = false;

var<private> g0: vec4u;

var<private> g1: vec4u;

var<private> g2: vec4u;

var<private> g3: vec4u;

var<private> gw: u32;

fn slopesRaw(v: vec2u) -> vec4f {
  return vec4f(f32(v.x & 65535u), f32(v.x >> 16u), f32(v.y & 65535u), f32(v.y >> 16u));
}

fn slopesFrom(raw: vec4f) -> vec4f {
  return raw * 0.00003051850947599719 - 1.000030518509476;
}

fn cratersKept() -> bool {
  return world_.kit_.x > 0.5 && world_.craterRule_.x > 0.0;
}

fn cratersFrom(v: u32) -> vec2f {
  return vec2f(((f32(v >> 8u) - 8388608.0)) / 256.0, f32(v & 255u) / 255.0);
}

fn waterKept() -> bool {
  return world_.kit_.x < 0.5;
}

fn waterPacked(deep: f32, river: f32, salt: f32, gravel: f32) -> u32 {
  let root: f32 = sign(deep) * sqrt(abs(deep));
  let d: u32 = u32(clamp(((root - -8.0)) / 24.0, 0.0, 1.0) * 8191.0 + 0.5);
  return (((((d << 19u)) | ((u32(clamp(river, 0.0, 1.0) * 127.0 + 0.5) << 12u))) | ((u32(clamp(salt, -1.0, 1.0) * 63.0 + 63.5) << 5u))) | select(0u, 16u, gravel < -0.5)) | u32(clamp(select(gravel, -1.0 - gravel, gravel < -0.5), 0.0, 1.0) * 15.0 + 0.5);
}

fn waterFrom(v: u32) -> vec4f {
  let root: f32 = f32(v >> 19u) * 0.002930045171529728 + -8.0;
  return vec4f(root * abs(root), f32(((v >> 12u)) & 127u) / 127.0, ((f32(((v >> 5u)) & 127u) - 63.0)) / 63.0, select(f32(v & 15u) / 15.0, -1.0 - f32(v & 15u) / 15.0, ((v & 16u)) != 0u));
}

fn slopesAt(slot: i32, t: vec2f) -> vec4f {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let f: vec2f = clamp(t, vec2f(0.0), vec2f(64.0));
  let i: vec2i = min(vec2i(f), vec2i(63));
  let w: vec2f = f - vec2f(i);
  let a_: vec4u = fetch_u_slopes(base + i, 0);
  let b_: vec4u = fetch_u_slopes(base + i + vec2i(1, 0), 0);
  let c_: vec4u = fetch_u_slopes(base + i + vec2i(0, 1), 0);
  let e_: vec4u = fetch_u_slopes(base + i + vec2i(1, 1), 0);
  if (waterKept()) {
    var by_: vec4u = vec4u(a_.z, b_.z, c_.z, e_.z);
    if (any((by_ & vec4u(262144u)) != vec4u(0u))) {
      riversBy_ = true;
    }
    by_ &= vec4u(~507904u);
    pieceWater_ = mix(mix(waterFrom(by_.x), waterFrom(by_.y), w.x), mix(waterFrom(by_.z), waterFrom(by_.w), w.x), w.y);
  } else if (cratersKept()) {
    pieceCraters_ = mix(mix(cratersFrom(a_.z), cratersFrom(b_.z), w.x), mix(cratersFrom(c_.z), cratersFrom(e_.z), w.x), w.y);
  }
  let a: vec2u = a_.xy;
  let b: vec2u = b_.xy;
  let c: vec2u = c_.xy;
  let e: vec2u = e_.xy;
  return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));
}

// A point's two rivers, the first at its place, the second beside it (riverPixels.ts secondAt), and its water's number, which has the rest of which they are.
fn riversAt(slot: i32, p: vec2i) -> vec3u {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let one: vec2u = fetch_u_slopes(base + 2 * p, 0).wz;
  return vec3u(one.x, fetch_u_slopes(base + select(vec2i(2 * ((p.y % 32)) + 1, select(3, 1, p.y < 32)), 2 * p + vec2i(1, 0), p.x < 32), 0).w, one.y);
}

fn bankOf(W: f32) -> f32 {
  return min(2.5, 0.5 * min(1.0, W / 1.5) + 0.008 * W);
}

fn deepOf(W: f32) -> f32 {
  return min(12.0, 0.5 * min(1.0, W / 1.5) + 0.035 * W);
}

fn bedOf(W: f32, threads: f32) -> f32 {
  return W * ((1.0 + 1.5 * max(0.0, threads) + 1.3 * max(0.0, -threads)));
}

fn ownOf(W: f32, threads: f32) -> f32 {
  return W * ((1.0 - 0.58 * max(0.0, threads) - 0.6 * max(0.0, -threads)));
}

fn barOf(off: f32, a: f32, wide: f32) -> f32 {
  return select(max(-0.7, -0.06 * max(0.0, min(off, a - wide))), 1.0 * ((1.0 - (a / wide) * ((a / wide)))), a < wide);
}

fn riverBed(off: f32, W: f32, threads: f32, lies: vec2f, bank: f32) -> f32 {
  let braids: f32 = max(0.0, threads);
  let branches: f32 = max(0.0, -threads);
  let s: f32 = abs(off);
  let own: f32 = ownOf(W, threads);
  let a: f32 = select(abs(off - 0.45 * braids * lies.x * W), min(s, min(abs(off - 1.3 * branches * lies.x * W), abs(off - 1.3 * branches * lies.y * W))), branches > 0.0);
  let wide: f32 = bank / 0.35;
  var t1_: f32;
  if (a < own) {
    t1_ = bank + deepOf(own) * ((1.0 - (a / own) * ((a / own))));
  } else {
    t1_ = max(0.0, bank * ((1.0 - ((a - own)) / wide)));
  }
  var z: f32 = t1_;
  if (braids > 0.0) {
    z = max(z, ((bank + barOf(a - own, abs(off - ((0.45 * braids * lies.x + 1.7 * lies.y)) * W), 0.3 * W) * braids)) * clamp(1.0 - ((s - bedOf(W, braids))) / wide, 0.0, 1.0) * min(1.0, 2.0 * braids));
  }
  return z;
}

// How much of a river's water is there beside the one it runs into, that so far off, lies where its threads lie (known false: to its middle), foot how wide what looks is.
fn keepBy(side: f32, off: f32, W: f32, threads: f32, lies: vec2f, known: bool, foot: f32) -> f32 {
  if (W <= 0.0) {
    return 1.0;
  }
  let braids: f32 = select(0.0, max(0.0, threads), known);
  let branches: f32 = select(0.0, max(0.0, -threads), known);
  let main_: f32 = 0.45 * braids * lies.x;
  let two: vec2f = side * 1.3 * branches * lies;
  let first: f32 = select(max(side * main_, side * ((main_ + select(0.0, 1.7 * lies.y, braids > 0.0)))), max(0.0, max(two.x, two.y)), branches > 0.0);
  return 1.0 - smoothstep(0.0, W * ((1.0 - 0.58 * braids - 0.6 * branches)) + foot, first * W - side * off);
}

fn bankMet(own: f32, off: f32, W: f32, threads: f32) -> f32 {
  var t1_: f32;
  if (W <= 0.0) {
    t1_ = own;
  } else {
    t1_ = mix(own, bankOf(W), 1.0 - smoothstep(0.0, 220.0, abs(off) - bedOf(W, threads)));
  }
  return t1_;
}

fn between_(v: vec4f, at: vec2f) -> f32 {
  return mix(mix(v.x, v.y, at.x), mix(v.z, v.w, at.x), at.y);
}

fn fourAt(slot: i32, g_in: vec2f) -> Four_ {
  var g = g_in;
  var q: Four_;
  g = clamp(g, vec2f(0.0), vec2f(32.0));
  let i: vec2i = min(vec2i(g), vec2i(31));
  q.at = g - vec2f(i);
  let p0: vec3u = riversAt(slot, i);
  let p1: vec3u = riversAt(slot, i + vec2i(1, 0));
  let p2: vec3u = riversAt(slot, i + vec2i(0, 1));
  let p3: vec3u = riversAt(slot, i + 1);
  let a: vec4u = vec4u(p0.x, p1.x, p2.x, p3.x);
  let b: vec4u = vec4u(p0.y, p1.y, p2.y, p3.y);
  let rest: vec4u = vec4u(p0.z, p1.z, p2.z, p3.z) >> vec4u(14);
  for (var k: i32 = 0; k < 2; k++) {
    let v: vec4u = select(b, a, k == 0);
    q.W[k] = 0.25 * exp(vec4f(((v >> vec4u(11))) & vec4u(63u)) * 0.13808753568587606);
    q.u[k] = sinh(((vec4f(v & vec4u(2047u)) - 1024.0)) * 0.008785138647396846) * q.W[k];
    q.t[k] = ((vec4f(((v >> vec4u(20))) & vec4u(7u)) - 3.0)) / 3.0;
    q.id[k] = ((((v >> vec4u(17))) & vec4u(7u))) | (((select(rest >> vec4u(2), rest, k == 0) & vec4u(3u)) << vec4u(3)));
    q.runs[k] = v >> vec4u(30);
  }
  q.lies = vec2f(between_(vec4f(((a >> vec4u(23))) & vec4u(127u)), q.at), between_(vec4f(((b >> vec4u(23))) & vec4u(127u)), q.at)) / 63.0 - 1.0;
  return q;
}

fn riverIn(q: Four_, id: u32, off: f32, j: i32, apart: f32) -> River_ {
  let a: vec4f = vec4f((q.id[0] == vec4u(id)));
  let b: vec4f = vec4f((q.id[1] == vec4u(id))) * ((1.0 - a));
  var u: vec4f = a * q.u[0] + b * q.u[1];
  var W: vec4f = a * q.W[0] + b * q.W[1];
  var t: vec4f = a * q.t[0] + b * q.t[1];
  let from_: vec4f = apart * select(select(select(select(vec4f(1.4143, 1.0, 1.0, 0.0), vec4f(1.0, 1.4143, 0.0, 1.0), j == 2), vec4f(1.0, 0.0, 1.4143, 1.0), j == 1), vec4f(0.0, 1.0, 1.0, 1.4143), j == 0), vec4f(1.4143), j < 0);
  let k: vec4f = ((a + b)) * step(abs(u - off), 1.1 * from_ + min(0.5 * from_, vec4f(250.0)) + 0.03 * abs(off) + 0.1 * W + 0.1);
  let n: f32 = dot(k, vec4f(1.0));
  if (id == 0u || n < 0.5) {
    return River_(vec4f(1e7, 0.0, 0.0, 0.0), 0.0, 0.0);
  }
  // (A point that does not keep it, by the three that do; by fewer, farther off it than they are: two others are nearer there.)
  let m: f32 = dot(k, u) / n;
  u = mix(select(vec4f(m + select(1.0, -1.0, m < 0.0) * apart), vec4f(u.y + u.z - u.w, u.x + u.w - u.z, u.x + u.w - u.y, u.y + u.z - u.x), n > 2.5), u, k);
  W = mix(vec4f(dot(k, W) / n), W, k);
  t = mix(vec4f(dot(k, t) / n), t, k);
  var t1_: f32;
  if (n > 2.5) {
    t1_ = 1.0;
  } else {
    t1_ = smoothstep(0.0, 0.5, between_(k, q.at));
  }
  let known: f32 = t1_;
  return River_(vec4f(between_(u, q.at), mix(u.y - u.x, u.w - u.z, q.at.y), mix(u.z - u.x, u.w - u.y, q.at.x), between_(W, q.at)), between_(t, q.at), known);
}

fn hides_(deep: f32) -> f32 {
  let d: f32 = 1.6 * deep;
  return 1.0 - 1.0 / ((1.0 + 0.67 * d + 0.14 * d * d));
}

fn over_(x: f32, w: f32, c: f32, h: f32) -> f32 {
  return clamp(((min(x + 0.5 * w, c + h) - max(x - 0.5 * w, c - h))) / w, 0.0, 1.0);
}

fn thread_(x: f32, w: f32, c: f32, h: f32, deep: f32) -> f32 {
  let share: f32 = over_(x, w, c, h);
  if (share <= 0.0) {
    return 0.0;
  }
  let t: f32 = ((0.5 * ((max(x - 0.5 * w, c - h) + min(x + 0.5 * w, c + h))) - c)) / h;
  return share * mix(1.0 - exp(-1.6 * deep * max(0.0, 1.0 - t * t)), hides_(deep), smoothstep(0.3, 1.5, w / h));
}

// A river in a pixel (riverLook, shownDepth): how deep, how much of it its water hides, how much is its bare bed.
fn riverLook(off: f32, w: f32, W: f32, threads: f32, lies: vec2f, bank: f32, keep: f32) -> vec3f {
  let braids: f32 = max(0.0, threads);
  let branches: f32 = max(0.0, -threads);
  let own: f32 = ownOf(W, threads);
  let bed: f32 = bedOf(W, threads);
  let deep: f32 = deepOf(own);
  let far: f32 = abs(off) - bed;
  var depth: f32 = riverBed(off, W, threads, lies, bank) * keep - bank - 0.04 * max(0.0, far - bank / 0.35) - 60.0 * ((1.0 - keep));
  let c: f32 = 0.45 * braids * lies.x * W;
  var share: vec2f = vec2f(thread_(off, w, c, own, deep), over_(off, w, c, own));
  let parted: f32 = braids * 1.0 - bank * ((1.0 - braids));
  let half_: f32 = select(0.0, 0.3 * W * sqrt(parted / max(1e-3, braids * 1.0)), parted > 0.0);
  if (half_ > 0.0) {
    let at: f32 = c + 1.7 * lies.y * W;
    share = max(share, vec2f(thread_(off, w, at, half_, parted), over_(off, w, at, half_)));
  }
  if (branches > 0.0) {
    for (var k: i32 = 0; k < 2; k++) {
      let at: f32 = 1.3 * branches * select(lies.y, lies.x, k == 0) * W;
      share = max(share, vec2f(thread_(off, w, at, own, deep), over_(off, w, at, own)));
    }
  }
  if (threads != 0.0) {
    let lapped: f32 = select(((1.0 + 2.0 * branches)) * ((1.0 - 0.2 * branches)), 1.0 - 0.14 * braids, braids > 0.0);
    share = mix(share, vec2f(own * hides_(deep) + half_ * hides_(max(0.0, parted)), own + half_) * lapped / bed * over_(off, w, 0.0, bed), smoothstep(0.3, 1.0, w / W));
  }
  let bare: f32 = mix(1.0 - smoothstep(-0.1 * W, bank / 0.35, far), over_(off, w, 0.0, bed + 0.5 * ((bank / 0.35 - 0.1 * W))), smoothstep(0.1, 0.4, w / bed));
  share *= keep;
  if (share.y >= 0.85) {
    depth = -log(max(1e-4, 1.0 - share.x)) / 1.6;
  } else {
    depth = mix(depth, min(depth, select(-bank - 0.01 * w, -0.35, braids > 0.5)), smoothstep(0.3, 1.0, w / select(bank / 0.35, 5.0, braids > 0.5)));
  }
  return vec3f(depth, share.x, smoothstep(0.3, 0.6, braids) * bare * keep);
}

// What its rivers make of a piece's water at a pixel (pieceWater_, as its points have it before). slot, ab: its piece and where on it (its points); parent, abp, k: its parent, the same there, how far it has turned into it;
// dx, dy: how far ab moves in a pixel; apart: how far apart its points are, m.
fn riversOver(slot: i32, ab: vec2f, parent: i32, abp: vec2f, k: f32, dx: vec2f, dy: vec2f, apart: f32) {
  let q: Four_ = fourAt(slot, ab);
  let j: i32 = select(0, 1, q.at.x > 0.5) + select(0, 2, q.at.y > 0.5);
  let id0: u32 = q.id[0][j];
  let id1: u32 = q.id[1][j];
  if (id0 + id1 == 0u) {
    return;
  }
  var one: River_ = riverIn(q, id0, q.u[0][j], j, apart);
  var two: River_ = riverIn(q, select(id1, 0u, id1 == id0), q.u[1][j], j, apart);
  var lies: vec2f = q.lies;
  if (parent >= 0 && k > 0.0) {
    let p: Four_ = fourAt(parent, abp);
    let a: River_ = riverIn(p, id0, one.r.x, -1, 2.0 * apart);
    let b: River_ = riverIn(p, select(id1, 0u, id1 == id0), two.r.x, -1, 2.0 * apart);
    // (As far as its parent knows of it.)
    one = River_(vec4f(mix(one.r.x, a.r.x, k * a.known), one.r.yz, mix(one.r.w, a.r.w, k * a.known)), mix(one.t, a.t, k * a.known), one.known * mix(1.0, a.known, k));
    two = River_(vec4f(mix(two.r.x, b.r.x, k * b.known), two.r.yz, mix(two.r.w, b.r.w, k * b.known)), mix(two.t, b.t, k * b.known), two.known * mix(1.0, b.known, k));
    lies = mix(lies, p.lies, k);
  }
  let off: vec2f = vec2f(one.r.x, two.r.x);
  let foot: vec2f = vec2f(length(vec2f(dot(one.r.yz, dx), dot(one.r.yz, dy))), length(vec2f(dot(two.r.yz, dx), dot(two.r.yz, dy)))) + 1e-4;
  var depth: f32 = -60.0;
  var share: f32 = 0.0;
  var bare: f32 = 0.0;
  var held: f32 = 0.0;
  var wide: f32 = 1.0;
  for (var i: i32 = 0; i < 2; i++) {
    let W: f32 = select(two.r.w, one.r.w, i == 0);
    let known: f32 = select(two.known, one.known, i == 0);
    if (known <= 0.0 || W <= 0.0) {
      continue;
    }
    let t: f32 = select(two.t, one.t, i == 0);
    let runs: u32 = q.runs[i][j];
    var bank: f32 = bankOf(W);
    var keep: f32 = 1.0;
    let other: f32 = select(one.known, two.known, i == 0);
    if (runs > 0u && other > 0.0) {
      let M: f32 = select(one.r.w, two.r.w, i == 0);
      let tm: f32 = select(one.t, two.t, i == 0);
      let om: f32 = select(off.x, off.y, i == 0);
      keep = mix(1.0, keepBy(select(-1.0, 1.0, runs == 1u), om, M, tm, lies, true, select(foot.x, foot.y, i == 0)), other);
      bank = mix(bank, bankMet(bank, om, M, tm), other);
    }
    let x: f32 = select(off.y, off.x, i == 0);
    let w: f32 = select(foot.y, foot.x, i == 0);
    var look: vec3f = riverLook(x, w, W, t, lies, bank, keep);
    look.x -= 3.0 * ((1.0 - known));
    let t1_: vec2f = vec2f(known);
    look.y *= t1_.x;
    look.z *= t1_.y;
    if (look.x > depth) {
      depth = look.x;
      held = smoothstep(2.8, 6.0, 2.0 * W / apart);
    }
    if (look.z > bare) {
      wide = w / bedOf(W, t);
    }
    share = max(share, look.y);
    bare = max(bare, look.z);
  }
  let was: vec4f = pieceWater_;
  // (None of it in a lake's water, over it.)
  let lake: f32 = select(0.0, smoothstep(0.0, 0.3, was.x - max(depth, 0.0)), was.y <= 0.0);
  pieceWater_.x = mix(max(was.x, depth), was.x, held);
  pieceWater_.y = 0.023622 * select(min(1.0, was.y / 0.023622), 1.0, depth >= was.x) + 0.976378 * share * ((1.0 - held)) * ((1.0 - lake));
  // (Its bare bed as its gravel is painted, by how much of the pixel it takes: nearWaterPaint.ts gravelK_.)
  let stones: f32 = select(0.0, mix(bare, 0.2 + 0.3 * ((0.5 - sin(asin(1.0 - 2.0 * min(1.0, bare)) / 3.0))), smoothstep(0.1, 0.4, wide)), bare > 0.0);
  let dry: bool = was.w < -0.5;
  let g: f32 = max(select(was.w, -1.0 - was.w, dry), stones);
  pieceWater_.w = select(g, -1.0 - g, dry);
}

fn carried(v: vec3f, a: vec3f, b: vec3f) -> vec3f {
  return v - ((a + b)) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v);
}

fn octOf(n_in: vec3f) -> u32 {
  var n = n_in;
  n /= abs(n.x) + abs(n.y) + abs(n.z);
  let e: vec2f = select(((1.0 - abs(n.yx))) * vec2f(select(-1.0, 1.0, n.x >= 0.0), select(-1.0, 1.0, n.y >= 0.0)), n.xy, n.z >= 0.0);
  return pack2x16snorm(e);
}

fn main_() {
  var n: vec3f = normalize(v_out);
  var mesh: vec3f = n;
  // (Its patch's slopes, kept at twice its mesh's resolution, as far as it has turned into its parent its parent's: docs/PLANET_TERRAIN_PLAN.md
  // phase 7, terrain.ts patchSlopes and slopeOf.)
  // (How far along its piece a pixel goes: its rivers' width in it. Taken before any branch.)
  let ab_: vec4f = vec4f(dpdx(v_abk.xy), dpdy(v_abk.xy));
  if (v_slots.x >= 0) {
    var s: vec4f = slopesAt(v_slots.x, 2.0 * v_abk.xy);
    if (v_slots.y >= 0 && v_abk.z > 0.0) {
      let craters: vec2f = pieceCraters_;
      let water: vec4f = pieceWater_;
      s = mix(s, slopesAt(v_slots.y, vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z);
      pieceCraters_ = mix(craters, pieceCraters_, v_abk.z);
      pieceWater_ = mix(water, pieceWater_, v_abk.z);
    }
    if (riversBy_) {
      riversOver(v_slots.x, v_abk.xy, select(-1, v_slots.y, v_abk.z > 0.0), 0.5 * ((vec2f(v_slots.zw) * 32.0 + v_abk.xy)), v_abk.z, ab_.xy, ab_.zw, world_.spacing_ / exp2(v_depth));
    }
    let d: vec3f = normalize(v_way);
    let e1: vec3f = normalize(v_along - d * dot(d, v_along));
    let e2: vec3f = cross(d, e1);
    let back_: mat3x3f = transpose(fr.u_origin);
    n = normalize(back_ * carried(s.x * e1 + s.y * e2 + sqrt(max(0.0, 1.0 - dot(s.xy, s.xy))) * d, d, fr.u_origin[1]));
    mesh = normalize(back_ * carried(s.z * e1 + s.w * e2 + sqrt(max(0.0, 1.0 - dot(s.zw, s.zw))) * d, d, fr.u_origin[1]));
  }
  g0 = vec4u(bitcast<vec3u>(v_q), bitcast<u32>(max(length(fwidth(v_at.xz)), 1e-30)));
  var t1_: u32;
  if (waterKept()) {
    t1_ = waterPacked(pieceWater_.x, pieceWater_.y, pieceWater_.z, pieceWater_.w);
  } else {
    t1_ = 0u;
  }
  g1 = vec4u(bitcast<u32>(v_at.y), t1_, bitcast<vec2u>(v_climate));
  g2 = vec4u(pack2x16float(v_k.xy), pack2x16float(vec2f(v_k.z, v_lie.z)), pack2x16float(v_lie.xy), octOf(mesh));
  g3 = vec4u(octOf(n), pack2x16float(v_north.xy), pack2x16float(vec2f(v_north.z, v_shape.z)), pack2x16float(vec2f(v_shape.x - v_shape.y, v_depth)));
  gw = bitcast<u32>(gl_FragCoord.w);
}

struct In {
  @builtin(position) at: vec4f,
  @location(2) v_at: vec3f,
  @location(8) v_out: vec3f,
  @location(12) v_way: vec3f,
  @location(9) v_q: vec3f,
  @location(4) v_depth: f32,
  @location(11) @interpolate(flat) v_slots: vec4i,
  @location(0) v_abk: vec3f,
  @location(1) @interpolate(flat) v_along: vec3f,
  @location(3) v_climate: vec2f,
  @location(10) v_shape: vec3f,
  @location(5) v_k: vec3f,
  @location(6) v_lie: vec3f,
  @location(7) v_north: vec3f,
}

struct Out {
  @location(0) g0: vec4u,
  @location(1) g1: vec4u,
  @location(2) g2: vec4u,
  @location(3) g3: vec4u,
  @location(4) gw: u32,
}

@fragment
fn fs(in: In) -> Out {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_way = in.v_way;
  v_q = in.v_q;
  v_depth = in.v_depth;
  v_slots = in.v_slots;
  v_abk = in.v_abk;
  v_along = in.v_along;
  v_climate = in.v_climate;
  v_shape = in.v_shape;
  v_k = in.v_k;
  v_lie = in.v_lie;
  v_north = in.v_north;
  main_();
  return Out(g0, g1, g2, g3, gw);
}
