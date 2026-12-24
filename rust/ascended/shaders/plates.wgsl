//! uses: made/groundPaint, textures/clear, textures/laid_on

// A frozen lake's ice, seen into (rust-plan/20, part 15; the owner's fourth picture, 2026-12-24): a slab half a metre thick, parted into plates that touch.
// Each seam is white with frost on top and goes down as a wall, clouded and scuffed, as deep as the slab is thick; under its foot, clear dark water and what
// lies in it. Found by the way one looks, as textures/clear's cracks: the wall one sees is that of the far side of the plate one looks into.
const SLAB_: f32 = 0.5;
const PLATE_: f32 = 2.3;

// The middle of a plate, one to a cell.
fn plate_(c: vec2i) -> vec2f {
  let e: u32 = iceMixed_(c, 931u);
  return vec2f(c) + 0.5 + 0.86 * (vec2f(highOf_(e, 1u), highOf_(e, 40503u)) - 0.5);
}
// `rel`: from the eye to it.
fn platedIce_(p: vec2f, rel: vec3f, px: f32) -> vec3f {
  let way: vec3f = normalize(rel);
  let side: f32 = max(length(way.xz), 1e-3);
  let h: vec2f = way.xz / side;
  let under: f32 = side / 1.25;
  let slant: f32 = max(under / sqrt(1.0 - under * under), 0.02);
  let deep: vec3f = vec3f(0.01, 0.13, 0.22);
  let pale: vec3f = vec3f(0.22, 0.66, 0.72);
  let white: vec3f = vec3f(0.93, 0.97, 0.98);
  // The water, and what lies in it at two depths.
  let bed: f32 = cloudIn_(p + h * slant * 1.3, 1.6, 915u, px);
  var c: vec3f = mix(deep, vec3f(0.03, 0.40, 0.50), smoothstep(0.28, 0.66, cloudIn_(p + h * slant * 2.4, 3.4, 919u, px)));
  c = mix(c, pale, 0.55 * smoothstep(0.5, 0.76, bed));
  c = mix(c, deep, 0.55 * (1.0 - smoothstep(0.3, 0.5, bed)));
  let near: f32 = 1.0 - smoothstep(0.03, 0.1, px);
  let film: f32 = 0.75 * smoothstep(0.5, 0.72, cloudIn_(p, 2.6, 951u, px));
  if (near <= 0.0) {
    return mix(c, vec3f(0.60, 0.80, 0.88), 0.25 + 0.55 * film);
  }
  let q: vec2f = p + 0.10 * (vec2f(onDrift_(p / 0.8, 921u), onDrift_(p / 0.8, 922u)) - 0.5);
  let g: vec2f = q / PLATE_;
  var a: vec2i = vec2i(floor(g));
  let by: vec2i = a;
  var best: f32 = 1e9;
  for (var i: i32 = 0; i < 9; i++) {
    let k: vec2i = by + vec2i(i % 3 - 1, i / 3 - 1);
    let d: vec2f = plate_(k) - g;
    if (dot(d, d) < best) {
      best = dot(d, d);
      a = k;
    }
  }
  let mist: f32 = 0.05 + 0.25 * pow(highOf_(iceMixed_(a, 932u), 30011u), 2.0);
  var walls: vec3f = vec3f(0.0);
  var left: f32 = 1.0;
  var from_: f32 = 0.0;
  var seam: f32 = 0.0;
  var least: f32 = 1e9;
  for (var step_: i32 = 0; step_ < 3; step_++) {
    let mine: vec2f = plate_(a);
    let own: u32 = iceMixed_(a, 932u);
    var s: f32 = 1e9;
    var to: vec2i = a;
    var e: u32 = 0u;
    var u: f32 = 0.0;
    // (The plates round it: the twenty nearest cells.)
    for (var i: i32 = 0; i < 25; i++) {
      let k: vec2i = vec2i(i % 5 - 2, i / 5 - 2);
      if (abs(k.x * k.y) == 4 || i == 12) {
        continue;
      }
      let its: vec2f = plate_(a + k);
      let n: vec2f = normalize(its - mine);
      let off: f32 = dot(0.5 * (its + mine) - g, n);
      let both: u32 = own ^ iceMixed_(a + k, 932u);
      if (step_ == 0 && PLATE_ * off < least) {
        least = PLATE_ * off;
        let v: f32 = PLATE_ * dot(g, vec2f(-n.y, n.x));
        let k1: u32 = both % 9973u;
        let thin: f32 = (0.005 + 0.012 * highOf_(both, 40503u)) * (0.35 + 1.3 * alongIt_(v / 0.045, k1 + 3u) * (0.5 + alongIt_(v / 0.4, k1 + 6u)));
        // (One seam in six is healed: a faint line, no wall.)
        let drawn: f32 = select(0.75 + 0.25 * alongIt_(v / 0.3, k1 + 4u), 0.12, highOf_(both, 30011u) < 0.16);
        seam = (1.0 - smoothstep(0.55 * thin, thin + px, least)) * min(1.0, 2.0 * thin / max(px, 1e-4)) * drawn;
      }
      let meets: f32 = dot(h, n);
      if (meets > 1e-3 && off / meets < s) {
        s = off / meets;
        to = a + k;
        e = both;
        u = PLATE_ * dot(g + h * s, vec2f(-n.y, n.x));
      }
    }
    s = max(s, from_);
    let d: f32 = s * PLATE_ / slant;
    let k2: u32 = e % 65521u;
    let foot: f32 = SLAB_ * (0.92 + 0.16 * alongIt_(u / 0.5, k2 + 5u));
    if (d > foot + 0.03 || all(to == a)) {
      break;
    }
    let cloudy: f32 = 0.86 * cloudIn_(vec2f(u, 1.6 * d), 0.42, k2, px) + 0.14 * alongIt_(u / 0.03 + 3.0 * d, k2 + 7u);
    // (Its foot is an edge, which catches the light.)
    let edge: f32 = smoothstep(foot - 0.035, foot - 0.008, d) * (1.0 - smoothstep(foot, foot + 0.02, d));
    let much: f32 = 0.22 + 0.66 * smoothstep(0.33, 0.66, cloudy) + 0.35 * exp(-d / 0.03) + 0.12 * smoothstep(0.6 * foot, foot, d);
    let met: f32 = select(1.0, 0.12, highOf_(e, 30011u) < 0.16) * clamp((1.0 - smoothstep(foot - 0.012, foot + 0.012, d)) * much + 0.25 * edge, 0.0, 0.93);
    let face: vec3f = mix(mix(vec3f(0.30, 0.58, 0.70), vec3f(0.62, 0.80, 0.88), smoothstep(0.3, 0.7, cloudy)), white, clamp(0.55 * exp(-d / 0.04) + 0.35 * smoothstep(0.56, 0.7, cloudy), 0.0, 1.0));
    walls += left * met * face;
    left *= 1.0 - met;
    from_ = s;
    a = to;
  }
  c = mix(c, c * left + walls, near);
  c = mix(c, vec3f(0.60, 0.80, 0.88), 0.55 * (mix(0.3, mist, near) + film));
  return mix(c, white, 0.95 * near * seam);
}
