//! uses: ground/clear, ground/cracked, ground/drift

// A frozen lake's ice, seen into (rust-plan/20, part 15; the owner's fourth picture, 2026-12-24): a slab half a metre thick, parted into plates that touch.
// Frost is heaped along each seam, which goes down as a wall, milky and scuffed, as deep as the slab is thick; under its foot, clear water and the lake's bed.
// A seam is open here and healed there, along the whole net. Found by the way one looks, as ground/clear's cracks: the wall
// one sees is that of the far side of the plate one looks into.
const SLAB_: f32 = 0.62;
const PLATE_: f32 = 2.7;

// A soft cloud, ragged: down to forms of some 2 cm, as many of them as can be seen.
fn fineIn_(p: vec2f, wide: f32, k: u32, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var by: f32 = 0.448;
  var left: f32 = 1.0;
  var size: f32 = wide;
  for (var i: u32 = 0u; i < 5u; i++) {
    if (px > 0.5 * size) {
      break;
    }
    sum += by * mix(onDrift_(onSpun_(0.4 + 2.2 * f32(i)) * p / size, k + i), 0.5, smoothstep(size / 6.0, size / 2.0, px));
    left -= by;
    by *= 0.56;
    size *= 0.46;
  }
  return sum + 0.5 * left;
}
// The middle of a plate, one to a cell; how much more room it takes than its neighbours.
fn plate_(c: vec2i) -> vec3f {
  let e: u32 = iceMixed_(c, 931u);
  return vec3f(vec2f(c) + 0.5 + 0.8 * (vec2f(highOf_(e, 1u), highOf_(e, 40503u)) - 0.5), 0.42 * pow(highOf_(e, 30011u), 2.0));
}
// The one that place is of.
fn plateAt_(g: vec2f) -> vec2i {
  let by: vec2i = vec2i(floor(g));
  var a: vec2i = by;
  var best: f32 = 1e9;
  for (var i: i32 = 0; i < 9; i++) {
    let k: vec2i = by + vec2i(i % 3 - 1, i / 3 - 1);
    let its: vec3f = plate_(k);
    let off: f32 = dot(its.xy - g, its.xy - g) - its.z;
    if (off < best) {
      best = off;
      a = k;
    }
  }
  return a;
}
// How open the seams are there.
fn partedAt_(p: vec2f, px: f32) -> f32 { return smoothstep(0.36, 0.5, cloudIn_(p, 3.1, 977u, px)); }
// A wall's face, `u` m along it and `d` m down, its foot at `foot`: its colour; how much of it is met. Milky clouds, scuffs straight down, the faint layers it
// froze in, an edge at its foot that catches the light. `lit`: how much the sun is on it.
fn wallIn_(u: f32, d: f32, foot: f32, lit: f32, k: u32, px: f32) -> vec4f {
  let milk: f32 = fineIn_(vec2f(u, 1.2 * d), 0.42, k, px);
  let scuff: f32 = alongIt_(u / 0.011, k + 7u) * alongIt_(u / 0.06, k + 8u) * smoothstep(0.0, 0.12, alongIt_(u / 0.21, k + 9u) - 0.35);
  let hangs: f32 = 1.0 - smoothstep(0.1, 1.0, d / (foot * (0.25 + 1.1 * alongIt_(u / 0.13, k + 10u))));
  let layers: f32 = 0.14 * (alongIt_(d / 0.05 + 0.4 * milk, k + 11u) - 0.5);
  let white: f32 = clamp(0.8 * smoothstep(0.44, 0.62, milk) + 0.35 * hangs * smoothstep(0.35, 0.6, milk + 0.1) + 0.5 * scuff + layers + 0.4 * exp(-d / 0.02), 0.0, 1.0);
  let edge: f32 = smoothstep(foot - 0.022, foot - 0.006, d) * (1.0 - smoothstep(foot - 0.002, foot + 0.008, d));
  let blue: vec3f = mix(vec3f(0.07, 0.42, 0.56), vec3f(0.38, 0.72, 0.84), lit);
  let pale: vec3f = mix(vec3f(0.50, 0.76, 0.89), vec3f(0.93, 0.97, 0.98), lit);
  let met: f32 = clamp((1.0 - smoothstep(foot - 0.008, foot + 0.008, d)) * (0.34 + 0.62 * white + 0.1 * edge), 0.0, 0.95);
  return vec4f(mix(mix(blue, pale, white), vec3f(0.93, 0.97, 0.98), 0.25 * edge * (0.4 + 0.6 * lit)), met);
}
// What the lake shows under its ice, through some two metres of water: dark where it is deep, blue and green where its bed comes near, in soft broad forms that slide under the ice as one
// goes; its mean the same as `lakeIceOf_` has it (lakeIce.wgsl).
fn underPlates_(bed: vec3f, p: vec2f, in_: vec3f, px: f32) -> vec3f {
  let at: vec2f = p + in_.xy / in_.z * 2.2;
  let deep: f32 = smoothstep(0.30, 0.68, 0.62 * cloudIn_(at, 3.6, 985u, px) + 0.38 * cloudIn_(at, 0.9, 986u, px));
  return bed * mix(vec3f(0.26, 0.40, 0.56), vec3f(1.02, 1.10, 1.02), deep);
}
// The gas its bed gave off, caught as it froze: flat white discs of 1 to 6 cm, one stack over another, some four depths of them, in patches. How much of them is met.
fn discsIn_(p: vec2f, in_: vec3f, px: f32) -> f32 {
  let near: f32 = 1.0 - smoothstep(0.004, 0.016, px);
  let some: f32 = smoothstep(0.56, 0.72, cloudIn_(p, 1.7, 987u, px));
  if (near * some <= 0.01) {
    return 0.0;
  }
  var met: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    // (The deeper the wider, a little aside of the one over it.)
    let q: vec2f = (p + in_.xy / in_.z * (0.05 + 0.11 * f32(i))) / 0.17;
    let c: vec2i = vec2i(floor(q));
    let e: u32 = iceMixed_(c, 988u);
    if (highOf_(e, 7919u) > 0.62) {
      continue;
    }
    let mid: vec2f = vec2f(c) + 0.5 + 0.36 * (vec2f(highOf_(e, 1u), highOf_(e, 40503u)) - 0.5) + 0.05 * vec2f(f32(i % 2), f32(i / 2));
    let r: f32 = mix(0.07, 0.30, pow(highOf_(e, 30011u), 2.0)) * (0.55 + 0.15 * f32(i));
    let off: f32 = length(q - mid);
    let soft_: f32 = 0.03 + px / 0.17;
    met = max(met, (1.0 - smoothstep(r - soft_, r + soft_, off)) * (0.35 + 0.4 * smoothstep(0.3 * r, r, off)) * (0.9 - 0.15 * f32(i)));
  }
  return near * some * met;
}
// `bed`: the lake's bed as its water shows it there; `rel`: from the eye to it; `to`: the way to the sun along the ground.
fn platesOver_(bed: vec3f, p: vec2f, rel: vec3f, to: vec2f, px: f32) -> vec3f {
  let in_: vec3f = wayIn_(rel);
  let h: vec2f = in_.xy;
  var c: vec3f = underPlates_(bed, p, in_, px);
  let near: f32 = 1.0 - smoothstep(0.02, 0.08, px);
  let white: vec3f = vec3f(0.93, 0.97, 0.98);
  if (near <= 0.0) {
    return mix(mix(c, vec3f(0.42, 0.70, 0.82), 0.08), vec3f(0.80, 0.90, 0.94), 0.18);
  }
  let q: vec2f = p + 0.09 * (vec2f(onDrift_(p / 0.8, 921u), onDrift_(p / 0.8, 922u)) - 0.5) + 0.014 * (vec2f(onDrift_(p / 0.09, 923u), onDrift_(p / 0.09, 924u)) - 0.5);
  let g: vec2f = q / PLATE_;
  var a: vec2i = plateAt_(g);
  let mist: f32 = 0.03 + 0.16 * pow(highOf_(iceMixed_(a, 932u), 50021u), 2.0);
  var walls: vec3f = vec3f(0.0);
  var left: f32 = 1.0;
  var from_: f32 = 0.0;
  var least: f32 = 1e9;
  var its_: u32 = 0u;
  var v: f32 = 0.0;
  var across: vec2f = vec2f(0.0);
  for (var step_: i32 = 0; step_ < 3; step_++) {
    let mine: vec3f = plate_(a);
    let own: u32 = iceMixed_(a, 932u);
    var s: f32 = 1e9;
    var on: vec2i = a;
    var e: u32 = 0u;
    var n: vec2f = vec2f(0.0);
    // (The plates round it: the twenty nearest cells.)
    for (var i: i32 = 0; i < 25; i++) {
      let k: vec2i = vec2i(i % 5 - 2, i / 5 - 2);
      if (abs(k.x * k.y) == 4 || i == 12) {
        continue;
      }
      let its: vec3f = plate_(a + k);
      let apart: f32 = length(its.xy - mine.xy);
      let m: vec2f = (its.xy - mine.xy) / apart;
      let off: f32 = 0.5 * (apart + (mine.z - its.z) / apart) - dot(g - mine.xy, m);
      if (step_ == 0 && PLATE_ * off < least) {
        least = PLATE_ * off;
        its_ = (own ^ iceMixed_(a + k, 932u)) % 9973u;
        v = PLATE_ * dot(g, vec2f(-m.y, m.x));
        across = m;
      }
      let meets: f32 = dot(h, m);
      if (meets > 1e-3 && off / meets < s) {
        s = off / meets;
        on = a + k;
        e = own ^ iceMixed_(a + k, 932u);
        n = m;
      }
    }
    s = max(s, from_);
    let d: f32 = s * PLATE_ / in_.z;
    let k2: u32 = e % 65521u;
    let at: vec2f = PLATE_ * (g + h * s);
    let u: f32 = dot(at, vec2f(-n.y, n.x));
    let foot: f32 = SLAB_ * (0.94 + 0.12 * alongIt_(u / 0.6, k2 + 5u));
    if (d > foot + 0.02 || all(on == a)) {
      break;
    }
    let face: vec4f = wallIn_(u, d, foot, 0.5 - 0.5 * dot(n, to), k2, px);
    let met: f32 = face.w * (0.06 + 0.94 * partedAt_(at, px));
    walls += left * met * face.xyz;
    left *= 1.0 - met;
    from_ = s;
    a = on;
  }
  c = mix(c, vec3f(0.80, 0.92, 0.95), 0.75 * discsIn_(p, in_, px));
  c = mix(c, c * left + walls, near);
  // (The light its walls hold lies in the ice beside them.)
  c += near * vec3f(0.02, 0.11, 0.13) * exp(-least / 0.16) * partedAt_(p, px);
  c = mix(c, vec3f(0.42, 0.70, 0.82), mist);
  c = mix(c, vec3f(0.80, 0.90, 0.94), 0.18 * (1.0 - near));
  // The frost heaped along its seams: wide here, thin there, ragged, with crumbs beside it; blue on the side away from the sun.
  let parted: f32 = partedAt_(p, px);
  let wide: f32 = (0.026 + 0.056 * pow(f32(its_) / 9973.0, 2.0)) * (0.35 + 1.2 * alongIt_(v / 0.5, its_ + 6u));
  let edge: f32 = wide * (1.0 + 2.6 * (fineIn_(vec2f(v, least), 0.09, its_ + 3u, px) - 0.5));
  let seam: f32 = (1.0 - smoothstep(0.6 * edge, edge + 0.7 * px, least)) * min(1.0, 1.6 * wide / max(px, 1e-4)) * (0.12 + 0.88 * parted);
  if (least < wide + 0.11) {
    let crumbs: f32 = parted * (1.0 - smoothstep(0.0, 0.11, least - wide)) * smoothstep(0.54, 0.68, fineIn_(p, 0.11, 961u, px));
    c = mix(c, white, 0.8 * near * crumbs);
  }
  let shade: f32 = clamp(0.55 - 0.5 * dot(across, to) * smoothstep(0.1, 0.9, least / max(edge, 1e-4)), 0.0, 1.0);
  return mix(c, mix(vec3f(0.60, 0.76, 0.87), vec3f(0.98, 0.99, 0.99), shade), 0.97 * near * seam);
}
