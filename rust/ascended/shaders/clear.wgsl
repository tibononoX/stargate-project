//! uses: made/groundPaint, textures/laid_on

// Clear ice, seen into (rust-plan/20, part 15; the owner's pictures, 2026-12-24): turquoise, darker where it is deep and nothing in it gives the light back,
// clouds of fine bubbles at two depths, and cracks that stand in it. A crack is a face going down from its line on top: one sees it through the ice, hanging
// like a curtain on one's own side of that line, moving under it as one walks. Where the way one looks meets each face is worked out, never marched.

// What is met on the way down: how white the lines on top are, the white met in the ice, the light left past it.
struct Into_ {
  line: f32,
  white: f32,
  left: f32,
}
fn highOf_(e: u32, by: u32) -> f32 { return f32((e * by) >> 16u) / 65536.0; }
fn iceMixed_(c: vec2i, k: u32) -> u32 { return gMixed(vec3u(vec2u(c + 1048576), k)); }
// The middle of a plate of ice, one to a cell.
fn plate_(c: vec2i, k: u32) -> vec2f { return vec2f(c) + 0.5 + 0.9 * (onTwo_(iceMixed_(c, k)) - 0.5); }
// A noise along a line, 0 to 1.
fn alongIt_(x: f32, k: u32) -> f32 {
  let i: f32 = floor(x);
  let t: f32 = x - i;
  return mix(highOf_(iceMixed_(vec2i(i32(i), 7), k), 1u), highOf_(iceMixed_(vec2i(i32(i) + 1, 7), k), 1u), t * t * (3.0 - 2.0 * t));
}
// Cracks between plates some `wide` m across, so many of them (`share`), down to some `deep` m; `h`: the way one looks along the ground, `slant`: how far
// along it the light goes for each metre down.
fn cracksIn_(p: vec2f, h: vec2f, slant: f32, wide: f32, k: u32, share: f32, deep: f32, px: f32, o: ptr<function, Into_>) {
  let g: vec2f = p / wide;
  let by: vec2i = vec2i(floor(g));
  var a: vec2i = by;
  var best: f32 = 1e9;
  for (var i: i32 = 0; i < 9; i++) {
    let c: vec2i = by + vec2i(i % 3 - 1, i / 3 - 1);
    let d: vec2f = plate_(c, k) - g;
    if (dot(d, d) < best) {
      best = dot(d, d);
      a = c;
    }
  }
  var from_: f32 = 0.0;
  for (var step_: i32 = 0; step_ < 3; step_++) {
    let mine: vec2f = plate_(a, k);
    let own: u32 = iceMixed_(a, k + 1u);
    var s: f32 = 1e9;
    var to: vec2i = a;
    var e: u32 = 0u;
    var u: f32 = 0.0;
    // (The plates round it: the twenty nearest cells.)
    for (var i: i32 = 0; i < 25; i++) {
      let c: vec2i = vec2i(i % 5 - 2, i / 5 - 2);
      if (abs(c.x * c.y) == 4 || i == 12) {
        continue;
      }
      let its: vec2f = plate_(a + c, k);
      let n: vec2f = normalize(its - mine);
      let off: f32 = dot(0.5 * (its + mine) - g, n);
      let other: u32 = iceMixed_(a + c, k + 1u);
      let both: u32 = own ^ other;
      let one: u32 = gMixed(vec3u(both, 3u, k + 2u));
      if (step_ == 0 && highOf_(one, 1u) < share) {
        let thin: f32 = 0.0014 + 0.0042 * pow(highOf_(one, 40503u), 3.0);
        let drawn: f32 = (0.35 + 0.65 * highOf_(one, 30011u)) * smoothstep(0.12, 0.5, alongIt_(wide * dot(g, vec2f(-n.y, n.x)) / 0.45, one % 65521u));
        (*o).line = max((*o).line, (1.0 - smoothstep(0.4 * thin, thin + px, wide * off)) * min(1.0, 2.2 * thin / max(px, 1e-4)) * drawn);
      }
      // (A face leans one way or the other: the same seen from both its sides.)
      let lean: f32 = 0.9 * (highOf_(both, 22483u) - 0.5) * select(-1.0, 1.0, own > other);
      let meets: f32 = dot(h, n) - lean / slant;
      if (meets > 1e-3 && off / meets < s) {
        s = off / meets;
        to = a + c;
        e = one;
        u = wide * dot(g + h * s, vec2f(-n.y, n.x));
      }
    }
    s = max(s, from_);
    let d: f32 = s * wide / slant;
    if (highOf_(e, 1u) < share && d < 1.5 * deep) {
      // (Where a face ends below is ragged, and what it is made of hangs in streaks.)
      let k1: u32 = e % 65521u;
      let end_: f32 = deep * (0.12 + 1.1 * pow(highOf_(e, 7919u), 1.5)) * (0.35 + 1.1 * pow(alongIt_(u / 0.07, k1), 2.0));
      let streaks: f32 = mix(0.25 + 0.75 * alongIt_(u / 0.016, k1 + 1u), 0.62, smoothstep(0.004, 0.012, px));
      let met: f32 = 0.8 * (1.0 - smoothstep(0.35 * end_, end_, d)) * streaks * (0.3 + 0.7 * alongIt_(u / 0.3, k1 + 2u));
      (*o).white += (*o).left * met * exp(-1.2 * d);
      (*o).left *= 1.0 - met;
    }
    if (d > deep || all(to == a)) {
      break;
    }
    from_ = s;
    a = to;
  }
}
// A soft cloud, 0 to 1, its largest forms `wide` m; its mean where they are too small to see.
fn cloudIn_(p: vec2f, wide: f32, k: u32, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var by: f32 = 0.5333;
  var size: f32 = wide;
  for (var i: u32 = 0u; i < 4u; i++) {
    sum += by * mix(onDrift_(onSpun_(0.7 + 1.9 * f32(i)) * p / size, k + i), 0.5, smoothstep(size / 6.0, size / 2.0, px));
    by *= 0.5;
    size *= 0.47;
  }
  return sum;
}
// `rel`: from the eye to it.
fn clearIce_(p: vec2f, rel: vec3f, px: f32) -> vec3f {
  let way: vec3f = normalize(rel);
  let side: f32 = max(length(way.xz), 1e-3);
  let h: vec2f = way.xz / side;
  let under: f32 = side / 1.31;
  let slant: f32 = max(under / sqrt(1.0 - under * under), 0.02);
  let murk: f32 = cloudIn_(p + h * slant * 0.45, 2.6, 815u, px);
  let cloud: f32 = cloudIn_(p + h * slant * 0.12, 0.8, 811u, px);
  let middle: vec3f = vec3f(0.04, 0.40, 0.52);
  let pale: vec3f = vec3f(0.33, 0.70, 0.78);
  let white: vec3f = vec3f(0.86, 0.95, 0.97);
  var c: vec3f = mix(vec3f(0.02, 0.18, 0.27), middle, smoothstep(0.28, 0.66, murk));
  c = mix(c, mix(middle, pale, 0.45), 0.8 * smoothstep(0.48, 0.72, cloud));
  // (Its cracks a little under, never along a grid; from far off, their mean.)
  let near: f32 = 1.0 - smoothstep(0.02, 0.06, px);
  if (near > 0.0) {
    let q: vec2f = p + 0.22 * (vec2f(onDrift_(p / 0.9, 821u), onDrift_(p / 0.9, 822u)) - 0.5) + 0.03 * (vec2f(onDrift_(p / 0.14, 823u), onDrift_(p / 0.14, 824u)) - 0.5);
    var o: Into_ = Into_(0.0, 0.0, 1.0);
    cracksIn_(q, h, slant, 1.9, 831u, 0.66, 0.8, px, &o);
    cracksIn_(q, h, slant, 0.62, 841u, 0.3, 0.22, px, &o);
    c = mix(c, mix(pale, white, 0.35 + 0.65 * min(o.white, 1.0)), 0.85 * near * clamp(o.white, 0.0, 1.0));
    c = mix(c, white, 0.8 * near * o.line);
  }
  return mix(c, pale, 0.16 * (1.0 - near));
}
