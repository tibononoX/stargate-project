// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lined, made/blocks, made/ground, made/inputs, steps, sums

// Four points' two rivers each as their slots are kept (slotPacked), told apart where one is read: unpacked all at once they were a hundred numbers held
// for each pixel of the land, near a river or not.
struct Four_ { a: vec4u, b: vec4u, rest: vec4u, at: vec2f }

struct River_ { r: vec4f, t: f32, known: f32 }

// How a pixel's rivers run, m a second, along its piece's two ways: along it, and the other one, which goes against its grid's (flow.wgsl `flow_`).
var<private> flowOn_: vec2f = vec2f(0.0);

fn bankOf(W: f32) -> f32 {
  return min(2.5, 0.5 * min(1.0, W / 1.5) + 0.008 * W);
}

fn deepOf(W: f32) -> f32 {
  return min(12.0, 0.5 * min(1.0, W / 1.5) + 0.035 * W);
}

fn bedOf(W: f32, threads: f32) -> f32 {
  return W * (1.0 + 1.5 * max(0.0, threads) + 1.3 * max(0.0, -threads));
}

fn ownOf(W: f32, threads: f32) -> f32 {
  return W * (1.0 - 0.58 * max(0.0, threads) - 0.6 * max(0.0, -threads));
}

fn barOf(off: f32, a: f32, wide: f32) -> f32 {
  return select(max(-0.7, -0.06 * max(0.0, min(off, a - wide))), 1.0 * (1.0 - (a / wide) * (a / wide)), a < wide);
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
    t1_ = bank + deepOf(own) * (1.0 - (a / own) * (a / own));
  } else {
    t1_ = max(0.0, bank * (1.0 - (a - own) / wide));
  }
  var z: f32 = t1_;
  if (braids > 0.0) {
    z = max(z, (bank + barOf(a - own, abs(off - (0.45 * braids * lies.x + 1.7 * lies.y) * W), 0.3 * W) * braids) * clamp(1.0 - (s - bedOf(W, braids)) / wide, 0.0, 1.0) * min(1.0, 2.0 * braids));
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
  let first: f32 = select(max(side * main_, side * (main_ + select(0.0, 1.7 * lies.y, braids > 0.0))), max(0.0, max(two.x, two.y)), branches > 0.0);
  return 1.0 - smoothstep(0.0, W * (1.0 - 0.58 * braids - 0.6 * branches) + foot, first * W - side * off);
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
  let g: vec2f = clamp(g_in, vec2f(0.0), vec2f(32.0));
  let i: vec2i = min(vec2i(g), vec2i(31));
  let p0: vec3u = riversAt(slot, i);
  let p1: vec3u = riversAt(slot, i + vec2i(1, 0));
  let p2: vec3u = riversAt(slot, i + vec2i(0, 1));
  let p3: vec3u = riversAt(slot, i + 1);
  return Four_(vec4u(p0.x, p1.x, p2.x, p3.x), vec4u(p0.y, p1.y, p2.y, p3.y), vec4u(p0.z, p1.z, p2.z, p3.z) >> vec4u(14u), g - vec2f(i));
}

// Whose they are: a point's first, its second.
fn idsOf(v: vec4u, rest: vec4u) -> vec4u {
  return ((v >> vec4u(17u)) & vec4u(7u)) | ((rest & vec4u(3u)) << vec4u(3u));
}

fn wideOf(v: vec4u) -> vec4f {
  return 0.25 * exp(vec4f((v >> vec4u(11u)) & vec4u(63u)) * 0.13808753568587606);
}

fn offsOf(v: vec4u, W: vec4f) -> vec4f {
  return sinh((vec4f(v & vec4u(2047u)) - 1024.0) * 0.008785138647396846) * W;
}

fn liesOf(q: Four_) -> vec2f {
  return vec2f(between_(vec4f((q.a >> vec4u(23u)) & vec4u(127u)), q.at), between_(vec4f((q.b >> vec4u(23u)) & vec4u(127u)), q.at)) / 63.0 - 1.0;
}

fn riverIn(q: Four_, id: u32, off: f32, j: i32, apart: f32) -> River_ {
  if (id == 0u) {
    return River_(vec4f(1e7, 0.0, 0.0, 0.0), 0.0, 0.0);
  }
  let first: vec4<bool> = idsOf(q.a, q.rest) == vec4u(id);
  let has: vec4f = vec4f(first | (idsOf(q.b, q.rest >> vec4u(2u)) == vec4u(id)));
  let v: vec4u = select(q.b, q.a, first);
  let W0: vec4f = wideOf(v);
  var u: vec4f = has * offsOf(v, W0);
  var W: vec4f = has * W0;
  var t: vec4f = has * ((vec4f((v >> vec4u(20u)) & vec4u(7u)) - 3.0) / 3.0);
  let from_: vec4f = apart * select(select(select(select(vec4f(1.4143, 1.0, 1.0, 0.0), vec4f(1.0, 1.4143, 0.0, 1.0), j == 2), vec4f(1.0, 0.0, 1.4143, 1.0), j == 1), vec4f(0.0, 1.0, 1.0, 1.4143), j == 0), vec4f(1.4143), j < 0);
  let k: vec4f = has * step(abs(u - off), 1.1 * from_ + min(0.5 * from_, vec4f(250.0)) + 0.03 * abs(off) + 0.1 * W + 0.1);
  let n: f32 = dot(k, vec4f(1.0));
  if (n < 0.5) {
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

// How a river's middle runs at a place of a piece, m a second, along its piece's two ways. (Each point's own way, between them: by how its distance changes in a cell it turned at once from
// one to the next, and what rides on it was cut along their edges.)
fn runsIn_(slot: i32, g_in: vec2f, id: u32) -> vec2f {
  let q: Four_ = fourAt(slot, g_in);
  let i: vec2i = clamp(vec2i(floor(g_in)), vec2i(0), vec2i(31));
  let both: vec4u = vec4u(runsAt_(slot, i), runsAt_(slot, i + vec2i(1, 0)), runsAt_(slot, i + vec2i(0, 1)), runsAt_(slot, i + 1));
  let first: vec4<bool> = idsOf(q.a, q.rest) == vec4u(id);
  let told: vec4u = select(both >> vec4u(16u), both & vec4u(65535u), first);
  let k: vec4f = vec4f((first | (idsOf(q.b, q.rest >> vec4u(2u)) == vec4u(id))) & (told > vec4u(255u)));
  let n: f32 = max(dot(k, vec4f(1.0)), 1.0);
  let root: vec4f = vec4f(told >> vec4u(8u)) / 255.0;
  let fast: vec4f = k * 12.0 * root * root;
  let to: vec4f = vec4f(told & vec4u(255u)) * (6.2831853 / 256.0);
  let x: vec4f = fast * cos(to);
  let y: vec4f = fast * sin(to);
  return vec2f(between_(mix(vec4f(dot(k, x) / n), x, k), q.at), between_(mix(vec4f(dot(k, y) / n), y, k), q.at));
}

fn hides_(deep: f32) -> f32 {
  let d: f32 = 1.6 * deep;
  return 1.0 - 1.0 / (1.0 + 0.67 * d + 0.14 * d * d);
}

fn thread_(x: f32, w: f32, c: f32, h: f32, deep: f32) -> f32 {
  let share: f32 = over_(x, w, c, h);
  if (share <= 0.0) {
    return 0.0;
  }
  let t: f32 = (0.5 * (max(x - 0.5 * w, c - h) + min(x + 0.5 * w, c + h)) - c) / h;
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
  var depth: f32 = riverBed(off, W, threads, lies, bank) * keep - bank - 0.04 * max(0.0, far - bank / 0.35) - 60.0 * (1.0 - keep);
  let c: f32 = 0.45 * braids * lies.x * W;
  var share: vec2f = vec2f(thread_(off, w, c, own, deep), over_(off, w, c, own));
  let parted: f32 = braids * 1.0 - bank * (1.0 - braids);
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
    let lapped: f32 = select((1.0 + 2.0 * branches) * (1.0 - 0.2 * branches), 1.0 - 0.14 * braids, braids > 0.0);
    share = mix(share, vec2f(own * hides_(deep) + half_ * hides_(max(0.0, parted)), own + half_) * lapped / bed * over_(off, w, 0.0, bed), smoothstep(0.3, 1.0, w / W));
  }
  let bare: f32 = mix(1.0 - smoothstep(-0.1 * W, bank / 0.35, far), over_(off, w, 0.0, bed + 0.5 * (bank / 0.35 - 0.1 * W)), smoothstep(0.1, 0.4, w / bed));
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
  // (Under a glacier's ice, none seen.)
  if (pieceWater_.x < -60.02) {
    return;
  }
  let q: Four_ = fourAt(slot, ab);
  let j: i32 = select(0, 1, q.at.x > 0.5) + select(0, 2, q.at.y > 0.5);
  let mine: vec2u = vec2u(q.a[j], q.b[j]);
  let id0: u32 = idsOf(q.a, q.rest)[j];
  let id1: u32 = idsOf(q.b, q.rest >> vec4u(2u))[j];
  if (id0 + id1 == 0u) {
    return;
  }
  let offs: vec4f = offsOf(mine.xyxy, wideOf(mine.xyxy));
  var one: River_ = riverIn(q, id0, offs.x, j, apart);
  var two: River_ = riverIn(q, select(id1, 0u, id1 == id0), offs.y, j, apart);
  var lies: vec2f = liesOf(q);
  if (parent >= 0 && k > 0.0) {
    let p: Four_ = fourAt(parent, abp);
    let a: River_ = riverIn(p, id0, one.r.x, -1, 2.0 * apart);
    let b: River_ = riverIn(p, select(id1, 0u, id1 == id0), two.r.x, -1, 2.0 * apart);
    // (As far as its parent knows of it.)
    one = River_(vec4f(mix(one.r.x, a.r.x, k * a.known), one.r.yz, mix(one.r.w, a.r.w, k * a.known)), mix(one.t, a.t, k * a.known), one.known * mix(1.0, a.known, k));
    two = River_(vec4f(mix(two.r.x, b.r.x, k * b.known), two.r.yz, mix(two.r.w, b.r.w, k * b.known)), mix(two.t, b.t, k * b.known), two.known * mix(1.0, b.known, k));
    lies = mix(lies, liesOf(p), k);
  }
  let off: vec2f = vec2f(one.r.x, two.r.x);
  let foot: vec2f = vec2f(length(vec2f(dot(one.r.yz, dx), dot(one.r.yz, dy))), length(vec2f(dot(two.r.yz, dx), dot(two.r.yz, dy)))) + 1e-4;
  var depth: f32 = -60.0;
  var share: f32 = 0.0;
  var bare: f32 = 0.0;
  var held: f32 = 0.0;
  var wide: f32 = 1.0;
  var runsBy: f32 = 0.0;
  flowOn_ = vec2f(0.0);
  for (var i: i32 = 0; i < 2; i++) {
    let W: f32 = select(two.r.w, one.r.w, i == 0);
    let known: f32 = select(two.known, one.known, i == 0);
    if (known <= 0.0 || W <= 0.0) {
      continue;
    }
    let t: f32 = select(two.t, one.t, i == 0);
    let runs: u32 = select(mine.y, mine.x, i == 0) >> 30u;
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
    look.x -= 3.0 * (1.0 - known);
    let t1_: vec2f = vec2f(known);
    look.y *= t1_.x;
    look.z *= t1_.y;
    // (Slack by its banks, as the water there is shallow; where two meet, both's by how much of the pixel each takes.)
    if (look.y > 0.0 && look.x > 0.0) {
      let full: f32 = min(1.0, look.x / deepOf(ownOf(W, t)));
      var by: vec2f = runsIn_(slot, ab, select(id1, id0, i == 0));
      if (parent >= 0 && k > 0.0) {
        by = mix(by, runsIn_(parent, abp, select(id1, id0, i == 0)), k);
      }
      flowOn_ += look.y * full * (2.0 - full) * by;
      runsBy += look.y;
    }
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
  flowOn_ /= max(runsBy, 1e-3);
  let was: vec4f = pieceWater_;
  // (None of it in a lake's water, over it.)
  let lake: f32 = select(0.0, smoothstep(0.0, 0.3, was.x - max(depth, 0.0)), was.y <= 0.0);
  flowOn_ *= 1.0 - lake;
  pieceWater_.x = mix(max(was.x, depth), was.x, held);
  pieceWater_.y = 0.023622 * select(min(1.0, was.y / 0.023622), 1.0, depth >= was.x) + 0.976378 * share * (1.0 - held) * (1.0 - lake);
  // (Its bare bed as its gravel is painted, by how much of the pixel it takes: nearWaterPaint.ts gravelK_.)
  let stones: f32 = select(0.0, mix(bare, 0.2 + 0.3 * (0.5 - sin(asin(1.0 - 2.0 * min(1.0, bare)) / 3.0)), smoothstep(0.1, 0.4, wide)), bare > 0.0);
  let dry: bool = was.w < -0.5;
  let g: f32 = max(select(was.w, -1.0 - was.w, dry), stones);
  pieceWater_.w = select(g, -1.0 - g, dry);
}

struct Water_ { a: vec4f, calm: f32, r: array<vec4f, 4>, threads: array<f32, 4>, mate: array<f32, 4>, whose: vec4f }

fn overWater(high: f32, s: f32, calm: f32) -> f32 {
  let own: f32 = min(high - s, abs(high));
  // (Over a water far under it its own height alone: a lake's surface falls away under its land at its end, by some 90 m a metre, and told by both the land stood up
  // to 200 m higher over it than one step on, its hills with it, in walls and fins up to 20 m high.)
  // (Nor its own on land a few metres over a lake's: its bumps, by the height of the hill it is the foot of, went down under that water, in puddles past its shore.)
  let foot: f32 = smoothstep(2.0, 4.0, s) * (1.0 - smoothstep(4.0, 16.0, high - s));
  return mix(high - s, own, max(calm * (1.0 - foot), smoothstep(40.0, 160.0, high - s)));
}

// Its rivers under a lake's water, so high its land (m): narrower as the lake is deeper over them, to none. (One ran on along its bed to the lake's middle, a dark line on the water from high up.)
fn drowned_(w: Water_, high: f32) -> Water_ {
  let left: f32 = 1.0 - (1.0 - smoothstep(0.2, 0.6, w.calm)) * smoothstep(4.0, 12.0, w.a.x - high);
  var out: Water_ = w;
  if (left < 1.0) {
    out.r[0].y *= left;
    out.r[1].y *= left;
    out.r[2].y *= left;
    out.r[3].y *= left;
  }
  return out;
}

// Its map's height there (less from_) with its rivers' plains, their lines' own on their beds (lined.wgsl, which keeps how high it stands over them); how much of its relief is let be: its
// rolling land's, its hills', its finest bumps'. (Its relief rises again from its bank over 800 m: in a world's own mountains it is little there already, the land lying low over its bed.)
fn banksAt(w: Water_, base_in: f32, from_: f32) -> vec4f {
  var base = base_in;
  var rises: vec2f = vec2f(1.0);
  let high: f32 = base;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    let W: f32 = r.y;
    let held: f32 = heldBy_(i);
    if (held <= 0.0) {
      continue;
    }
    let bank: f32 = bankOf(W) / 0.35;
    let off: f32 = abs(r.x) - bedOf(W, w.threads[i]) - bank;
    base = min(base, high + held * (1.0 - smoothstep(0.0, max(max(450.0, 2.0 * W), min(min(1900.0, reaches_()), 1.3 * (high + from_ - r.z))), off)) * min(0.0, r.z - from_ - high));
    rises = min(rises, 1.0 - held * (1.0 - smoothstep(vec2f(0.0), vec2f(800.0, 120.0) + vec2f(2.0, 1.0) * W, vec2f(off))));
  }
  base = laidUp_(w, base, from_);
  let own: f32 = 1.0 - smoothstep(0.0, 0.1, w.a.z);
  return vec4f(base, w.calm, own * rises.x, w.calm * own * rises.y);
}

// Its relief as its water lets it be, and what it rises about (banks: banksAt's): on a salt flat as low as `low`, by a river nothing, and never down to its line (lined.wgsl).
fn hilly(relief: f32, about: f32, low: f32, salt: f32, banks: vec4f) -> vec2f {
  var own: f32 = (low * smoothstep(0.0, 0.1, salt) + relief * banks.z) * banks.y;
  own *= select(1.0, letBe_(own, overLine_), own < 0.0);
  return vec2f(own, own - (relief - about) * banks.z * banks.y);
}

// How much of a river's water is there beside the one it runs into (keepOf), lies where that one's threads lie (known false: to its middle).
fn keepOf(w: Water_, i: i32, lies: vec2f, known: bool) -> f32 {
  let mate: f32 = w.mate[i];
  if (mate == 0.0) {
    return 1.0;
  }
  let m: i32 = i32(abs(mate)) - 1;
  return 1.0 - w.r[m].w * (1.0 - keepBy(sign(mate), w.r[m].x, w.r[m].y, w.threads[m], lies, known, 0.0));
}

fn bankBy(w: Water_, i: i32, W: f32) -> f32 {
  let own: f32 = bankOf(W);
  if (w.mate[i] == 0.0) {
    return own;
  }
  let m: i32 = i32(abs(w.mate[i])) - 1;
  return mix(own, bankMet(own, w.r[m].x, w.r[m].y, w.threads[m]), w.r[m].w);
}

// How much of a place is a braided river's bare gravel (bedGravel).
fn bedGravel(w: Water_) -> f32 {
  var most: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let W: f32 = w.r[i].y;
    let braids: f32 = w.threads[i];
    if (W > 0.0 && braids > 0.0) {
      most = max(most, keepOf(w, i, vec2f(0.0), false) * smoothstep(0.3, 0.6, braids) * (1.0 - smoothstep(-0.1 * W, bankOf(W) / 0.35, abs(w.r[i].x) - bedOf(W, braids))));
    }
  }
  return most;
}

// Its ground once its rivers' beds are cut into it; its water's surface (far under where none); how deep it is there (all less from_); 1 where that is a river's.
fn waterOn(w: Water_, h: f32, lies: vec2f, px: f32, from_: f32) -> vec4f {
  var cut: f32 = 0.0;
  var deep: f32 = -60.0;
  var surface: f32 = -30000.0;
  var river: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    let W: f32 = r.y;
    if (W <= 0.0) {
      continue;
    }
    let threads: f32 = w.threads[i];
    let held: f32 = smoothstep(1.1, 2.8, W / max(px, 1e-3));
    let s: f32 = abs(r.x);
    let bank: f32 = bankBy(w, i, W);
    let wide: f32 = bank / 0.35;
    var z: f32 = riverBed(r.x, W, threads, lies, bank);
    // (Its pools under its steps, its lips over them: steps.wgsl.)
    z += max(0.0, z - bank) * dot(stepPools_, vec4f(vec4i(i) == vec4i(0, 1, 2, 3)));
    let keep: f32 = keepOf(w, i, lies, true);
    z *= keep;
    let d: f32 = z - bank - 2.0 * (1.0 - clamp(2.0 * held - 1.0, 0.0, 1.0)) * (bank + deepOf(ownOf(W, threads)) + 0.5) - 0.04 * max(0.0, s - bedOf(W, threads) - wide) - 60.0 * (1.0 - keep);
    cut = max(cut, z * held);
    if (d > deep) {
      deep = d;
      surface = h - bank;
      river = 1.0;
    }
  }
  let ground: f32 = h - cut;
  let level: f32 = w.a.x - from_;
  if (level - ground >= deep) {
    deep = level - ground;
    surface = level;
    river = 0.0;
  }
  deep = max(-60.0, deep);
  return vec4f(ground, select(-30000.0, surface, deep > 0.0), deep, river);
}

// (One of 31: which it is.)
fn whoseOf(W: f32, whose: f32) -> u32 {
  return select(1u + u32(whose + 0.5) % 31u, 0u, W < 0.25);
}

fn slotPacked(off: f32, W: f32, whose: f32, threads: f32, lie: f32, runs: u32) -> u32 {
  if (W < 0.25) {
    return 0u;
  }
  let wide: u32 = u32(clamp(log_(W / 0.25) / 0.13808753568587606, 0.0, 63.0) + 0.5);
  return ((((u32(clamp(asinh_(off / (0.25 * exp_(f32(wide) * 0.13808753568587606))) / 0.008785138647396846, -1023.0, 1023.0) + 1024.5) | (wide << 11u)) | ((whoseOf(W, whose) & 7u) << 17u)) | (u32(threads * 3.0 + 3.5) << 20u)) | (u32(clamp(lie, -1.0, 1.0) * 63.0 + 63.5) << 23u)) | (runs << 30u);
}

fn riversKept(w: Water_, lies: vec2f, apart: f32) -> vec3u {
  let one: u32 = slotPacked(w.r[0].x, w.r[0].y, w.whose.x, w.threads[0], lies.x, select(0u, select(2u, 1u, w.mate[0] > 0.0), abs(w.mate[0]) == 2.0));
  var two: u32 = slotPacked(w.r[1].x, w.r[1].y, w.whose.y, w.threads[1], lies.y, select(0u, select(2u, 1u, w.mate[1] > 0.0), abs(w.mate[1]) == 1.0));
  // (Where its threads lie goes with them both, whether there is a second.)
  if (one != 0u && two == 0u) {
    two = u32(clamp(lies.y, -1.0, 1.0) * 63.0 + 63.5) << 23u;
  }
  var t1_: f32;
  if (one == 0u) {
    t1_ = 1e9;
  } else {
    t1_ = abs(w.r[0].x) - bedOf(w.r[0].y, w.threads[0]);
  }
  var t2_: f32;
  if (w.r[1].y < 0.25) {
    t2_ = 1e9;
  } else {
    t2_ = abs(w.r[1].x) - bedOf(w.r[1].y, w.threads[1]);
  }
  let by: f32 = min(t1_, t2_);
  let whose: vec2u = vec2u(whoseOf(w.r[0].y, w.whose.x), whoseOf(w.r[1].y, w.whose.y)) >> vec2u(u32(3));
  return vec3u(one, two, (select(0u, 1u, by < 220.0 + 3.0 * apart) << 18u) | ((whose.x | (whose.y << 2u)) << 14u));
}
