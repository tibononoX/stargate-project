//! uses: bound, made/blocks, made/flora, stones/looked

// A tree's or a bush's bark near (docs/rust-plan/22-how-plants-look, PL5): one of five pictures painted as its world is made (stones/looks/bark), laid on it along the
// way its wood runs, by its species' own numbers: `u_barkA` how deep its furrows, how far apart, m, how many times longer than wide, how much has peeled; `u_barkB` what
// lies under, how many dashes lie across; `u_barkC` moss, lichen, a palm's rings. Until 2026-12-25 it was worked out at each point: a net of cells and ten noises.
const BARKS_: i32 = 4;

struct Barked_ {
  tone: f32,
  high: f32,
  climb: vec3f,
}
// The picture laid from one side of the stem, `u` round it, `a` along it.
fn barkSide_(at: vec3f, dx: vec3f, dy: vec3f, u: vec3f, a: vec3f, wide: vec2f, layer: i32) -> Barked_ {
  var t: vec4f = lookBy_u_looks(vec3f(vec2f(dot(at, u), dot(at, a)) / wide, f32(layer)), vec2f(dot(dx, u), dot(dx, a)) / wide, vec2f(dot(dy, u), dot(dy, a)) / wide);
  // (Not painted yet: plain.)
  t = select(t, vec4f(0.5, 0.75, 0.5, 0.5), t.z + t.w <= 0.0);
  return Barked_(t.x, t.y, 2.0 * (t.z - 0.5) * u + 2.0 * (t.w - 0.5) * wide.x / wide.y * a);
}
fn barkMixed_(a: Barked_, b: Barked_, k: f32) -> Barked_ {
  return Barked_(mix(a.tone, b.tone, k), mix(a.high, b.high, k), mix(a.climb, b.climb, k));
}
// From the side that faces there; from two where they meet.
fn barkRound_(at: vec3f, dx: vec3f, dy: vec3f, a: vec3f, n: vec3f, wide: vec2f, layer: i32) -> Barked_ {
  let s1: vec3f = normalize(cross(a, normalize(vec3f(0.31, 0.52, 0.79))));
  let s2: vec3f = cross(a, s1);
  let k: f32 = smoothstep(-0.14, 0.14, abs(dot(n, s1)) - abs(dot(n, s2)));
  if (k >= 0.999) {
    return barkSide_(at, dx, dy, s2, a, wide, layer);
  }
  let first: Barked_ = barkSide_(at, dx, dy, s1, a, wide, layer);
  if (k <= 0.001) {
    return first;
  }
  return barkMixed_(first, barkSide_(at, dx, dy, s2, a, wide, layer), k);
}
// Which of thirteen fixed ways (a cube's sides, edges and corners) its wood runs nearest to, and how much of the next one shows, where it is nearly as near. Laid along
// the very way it runs, a picture slid as that turned: at a bend its ridges swirled like a finger's print.
struct Ways_ {
  one: vec3f,
  two: vec3f,
  other: f32,
}
fn barkWays_(along: vec3f) -> Ways_ {
  let m: vec3f = abs(along);
  let least: f32 = min(m.x, min(m.y, m.z));
  let most: f32 = max(m.x, max(m.y, m.z));
  let s: vec3f = select(vec3f(-1.0), vec3f(1.0), along >= vec3f(0.0));
  let side: vec3f = s * vec3f(m == vec3f(most));
  let edge: vec3f = 0.70711 * s * vec3f(m > vec3f(least));
  let corner: vec3f = 0.57735 * s;
  let near: vec3f = vec3f(most, dot(along, edge), dot(along, corner));
  var w: Ways_;
  if (near.x >= max(near.y, near.z)) {
    w = Ways_(side, select(corner, edge, near.y >= near.z), near.x - max(near.y, near.z));
  } else if (near.y >= near.z) {
    w = Ways_(edge, select(corner, side, near.x >= near.z), near.y - max(near.x, near.z));
  } else {
    w = Ways_(corner, select(edge, side, near.x >= near.y), near.z - max(near.x, near.y));
  }
  w.other = 0.5 * smoothstep(0.03, 0.0, w.other);
  return w;
}
// The same with no way of its own, for what has no grain: from the side of the three it faces most, round it or above; from two where they meet.
fn barkAnyWay_(at: vec3f, dx: vec3f, dy: vec3f, n: vec3f, wide: vec2f, layer: i32) -> Barked_ {
  var s: array<vec3f, 3> = array<vec3f, 3>(vec3f(0.86, 0.0, 0.51), vec3f(-0.51, 0.0, 0.86), vec3f(0.0, 1.0, 0.0));
  let w: vec3f = abs(vec3f(dot(n, s[0]), dot(n, s[1]), n.y));
  let most: i32 = select(select(1, 0, w.x >= w.y), 2, w.z > max(w.x, w.y));
  let next: i32 = select(select(1, 0, w.x >= w.y), select(1, 2, w.z > w.y), most == 0);
  let then_: i32 = select(next, select(0, 2, w.z > w.x), most == 1);
  let k: f32 = 0.5 * smoothstep(0.16, 0.0, w[most] - w[then_]);
  let first: Barked_ = barkSide_(at, dx, dy, s[select(0, 1, most == 0)], s[select(2, 1, most == 2)], wide, layer);
  if (k <= 0.001) {
    return first;
  }
  return barkMixed_(first, barkSide_(at, dx, dy, s[select(0, 1, then_ == 0)], s[select(2, 1, then_ == 2)], wide, layer), k);
}
// Which picture its species wears, and how wide and how high that is laid, m.
fn barkWorn_() -> vec3f {
  let a: vec4f = tr.u_barkA;
  if (a.w > 0.01) {
    // (Paper comes off round the stem, plates of it up along it.)
    return select(vec3f(0.8, 1.7, 2.0), vec3f(0.9, 0.5, 2.0), tr.u_barkB.w > 0.3);
  }
  // (Matted with roots: a tree fern's.)
  if (a.x > 0.9 && a.y < 0.025) {
    return vec3f(13.0 * a.y, 13.0 * a.y * 5.0, 4.0);
  }
  if (a.x > 0.2) {
    return select(vec3f(0.05 + 8.0 * a.y, 1.25 * a.z * (0.05 + 8.0 * a.y), 1.0), vec3f(7.0 * a.y, 4.0 * a.y * a.z, 0.0), a.z > 2.4);
  }
  return vec3f(0.6, 0.9, 3.0);
}

fn grownBark(at: vec3f, runs: vec3f, sun: vec3f, n: ptr<function, vec3f>) -> vec3f {
  let n0: vec3f = (*n);
  let dx: vec3f = dpdx(at);
  let dy: vec3f = dpdy(at);
  let step_: f32 = length(abs(dx) + abs(dy));
  let along: vec3f = normalize(runs);
  let near: f32 = smoothstep(0.9, 0.3, step_ / tr.u_barkA.y);
  let worn: vec3f = barkWorn_();
  let layer: i32 = BARKS_ + i32(worn.z);
  var b: Barked_;
  if (worn.z == 2.0 || worn.z == 3.0) {
    b = barkAnyWay_(at, dx, dy, n0, worn.xy, layer);
  } else {
    let ways: Ways_ = barkWays_(along);
    b = barkRound_(at, dx, dy, ways.one, n0, worn.xy, layer);
    if (ways.other > 0.001) {
      b = barkMixed_(b, barkRound_(at, dx, dy, ways.two, n0, worn.xy, layer), ways.other);
    }
  }
  // (Its own broad shade, an arm's length and more across.)
  var col: vec3f = tr.u_bark * (0.86 + 0.28 * vn3(at * 1.5)) * (0.72 + 0.56 * b.tone);
  let under: vec3f = tr.u_barkB.xyz;
  var steep: f32 = 0.7;
  if (tr.u_barkA.w > 0.01) {
    // Peeled where its picture stands over what its species' share leaves, what is left on it a little shaded under its edge; the farther, the softer. Fresh where it came off
    // last, the older the nearer its bark's own colour; hardly any at the foot of a trunk, its bark old and cracked there. (Two flat tones with a dark line between
    // them, they were an army's cloth on a big trunk: tool Merging, the owner's pictures, 2026-12-26.)
    let foot_: f32 = smoothstep(2.6, 0.7, at.y + 1.2 * (vn3(at * 1.3) - 0.5));
    let t: f32 = mix(0.74, 0.3, tr.u_barkA.w) + 0.3 * foot_;
    let soft: f32 = 0.025 + 0.3 * (1.0 - near);
    let fresh_: f32 = 0.28 + 0.36 * smoothstep(0.0, 0.3, b.high - t);
    let bare_: vec3f = mix(col, under * (0.72 + 0.56 * b.tone), fresh_);
    col = mix(col * (1.0 - 0.22 * near * smoothstep(0.16, 0.0, t - b.high)), bare_, smoothstep(t - 0.5 * (soft - 0.025), t + 0.5 * (soft + 0.025), b.high));
    if (foot_ > 0.01 && near > 0.0) {
      let ways: Ways_ = barkWays_(along);
      var old_: Barked_ = barkRound_(at, dx, dy, ways.one, n0, vec2f(0.34, 0.6), BARKS_ + 1);
      if (ways.other > 0.001) {
        old_ = barkMixed_(old_, barkRound_(at, dx, dy, ways.two, n0, vec2f(0.34, 0.6), BARKS_ + 1), ways.other);
      }
      col *= 1.0 - 0.5 * foot_ * near * (1.0 - old_.high);
      b.climb = mix(b.climb, 1.1 * old_.climb, foot_ * near);
    }
  } else {
    let deep: f32 = select(tr.u_barkA.x, 0.25, worn.z == 3.0);
    col = mix(col, under * 0.8, 0.95 * deep * (1.0 - b.high));
    steep = select(3.2 * deep, 0.8, worn.z == 3.0);
  }
  // (Rings where leaves have stood, all the way up: a palm's.)
  if (tr.u_barkC.z > 0.0) {
    let ring: f32 = abs(fract(dot(at, along) / tr.u_barkC.z + 0.22 * vn3(at * 2.2)) - 0.5) * 2.0;
    col *= 1.0 - 0.5 * smoothstep(0.72, 0.97, ring) * tr.u_barkC.w * smoothstep(0.9, 0.25, step_ / (0.4 * tr.u_barkC.z));
  }
  if (tr.u_barkB.w > 0.01 && near > 0.0) {
    let s1: vec3f = normalize(cross(along, normalize(vec3f(0.31, 0.52, 0.79))));
    let q: vec3f = vec3f(dot(at, s1), dot(at, cross(along, s1)), dot(at, along));
    col = mix(col, under * 0.6, 0.8 * near * smoothstep(1.0 - 0.3 * tr.u_barkB.w, 1.06 - 0.3 * tr.u_barkB.w, vn3(q * vec3f(9.0, 9.0, 34.0))));
  }
  *n = normalize(n0 - near * steep * (b.climb - n0 * dot(n0, b.climb)));
  if (tr.u_barkC.y > 0.02) {
    // (Lichen: small crusts a few centimetres wide, gathered here and there, on its ridges first, soft at their rims. As one flat tone in patches as wide as
    // a hand, sharp all round, it was an army's cloth on a dark trunk.)
    let crust: f32 = fbm3(at * 12.0 + 11.0) + 0.5 * (vn3(at * 2.4 + 5.0) - 0.5) + 0.22 * (b.high - 0.5);
    col = mix(col, vec3f(0.5, 0.53, 0.44) * (0.74 + 0.5 * b.tone), 0.42 * smoothstep(0.8 - 0.3 * tr.u_barkC.y, 1.0 - 0.3 * tr.u_barkC.y, crust));
  }
  let moss: f32 = tr.u_barkC.x * max(smoothstep(0.6 + 3.0 * tr.u_barkC.x, 0.05, at.y), 0.5 * smoothstep(0.25, -0.4, dot(n0, sun)));
  if (moss <= 0.01) {
    return col;
  }
  // (In its furrows first.)
  return mix(col, vec3f(0.28, 0.38, 0.15) * (0.76 + 0.48 * b.tone), 0.75 * moss * smoothstep(0.42, 0.6, fbm3(at * 3.6) + 0.3 * (0.62 - b.high) + 0.25 * (b.tone - 0.5)));
}
