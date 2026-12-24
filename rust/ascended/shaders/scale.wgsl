//! uses: bound, textures/laid_on

// The scale of colours of a proposed ground (rust-plan/20, part 9, rule 6): what its tone `t` (1 its mean) makes of its colour `c`, in the place of one times the
// other: its hollows darker and warmer, its worn tops paler and drier, what is a stone the colour of its world's own stone. At 1 it is the colour itself: far off,
// where every tone is its mean, the ground is as it was. No hue here but the ground's own, more or less of it: what is grey stays grey.
const LIGHT_: vec3f = vec3f(0.3, 0.55, 0.15);
// A colour with so much more of its own hue, as light as it was.
fn richer_(c: vec3f, by: f32) -> vec3f {
  let own: f32 = dot(c, LIGHT_);
  return max(vec3f(0.0), own + (c - own) * by);
}
// A soft noise of a place about 0, its cells `wide` m, turned so that none lies along another's; gone where a pixel is no longer small beside them.
fn patches_(p: vec2f, wide: f32, turn: f32, k: u32, px: f32) -> f32 {
  return (onDrift_(onSpun_(turn) * p / wide, k) - 0.5) * (1.0 - smoothstep(wide / 6.0, wide / 2.0, px));
}
// A ground's colour at a place, before its tone: patches a stride or two wide where its own hue is a little stronger, or greyer and nearer its world's stone,
// and damp ones, darker; a hint of each, seen beside the next one and not by itself; about its own on the whole.
fn stained_(c: vec3f, stone: vec3f, p: vec2f, px: f32, how: i32) -> vec3f {
  if (how < 0 || how == 5) {
    return c;
  }
  let rich: f32 = patches_(p, 2.7, 0.4, 61u, px) + 0.7 * patches_(p, 0.83, 1.7, 62u, px) + 0.35 * patches_(p, 0.21, 2.9, 63u, px);
  let damp: f32 = patches_(p, 1.9, 1.1, 64u, px) + 0.6 * patches_(p, 0.47, 2.3, 65u, px);
  let own: f32 = dot(c, LIGHT_);
  let plain: vec3f = mix(richer_(c, 0.86), stone * own / max(dot(stone, LIGHT_), 1e-3), 0.08);
  let to: vec3f = mix(mix(c, richer_(c, 1.16), smoothstep(0.0, 0.7, rich)), plain, smoothstep(0.0, 0.7, -rich));
  return to * own / max(dot(to, LIGHT_), 1e-4) * (1.0 + 0.24 * damp);
}
// Straw, wherever it grew: what is left of a blade once its own colour is gone (world/src/sky/seasons.rs STRAW).
const STRAW_: vec3f = vec3f(0.79, 0.70, 0.42);
// A grass's ground (textures/sward), in the place of stained_ and scaled_: its tone `t` (1 its mean) says what a place is, `soil` in the gaps, the grass's own `c`
// on the blades, straw on the palest. Patches of a step or two, and of a hand, where it is dead, brown with some straw: the palest blades first, so that a patch
// has no edge; and where it is younger or yellower. As light as its tone says; far off, where no blade is seen, the grass's own colour.
fn sward_(c: vec3f, soil: vec3f, tone: f32, p: vec2f, px: f32) -> vec3f {
  let own: f32 = dot(c, LIGHT_);
  let old: f32 = patches_(p, 2.6, 0.4, 71u, px) + 0.8 * patches_(p, 0.7, 1.7, 72u, px) + 0.6 * patches_(p, 0.2, 2.9, 73u, px);
  let near: f32 = 1.0 - smoothstep(0.02, 0.06, px);
  let dead: f32 = smoothstep(0.0, 0.6, old + 0.8 * (tone - 1.1));
  let rich: f32 = patches_(p, 1.5, 1.1, 74u, px) + 0.6 * patches_(p, 0.4, 2.3, 75u, px);
  let t: f32 = tone * (1.0 - 0.14 * dead);
  let green: vec3f = mix(c, mix(c * vec3f(0.88, 1.03, 0.98), c * vec3f(1.45, 1.12, 0.78), clamp(0.12 + 0.75 * smoothstep(0.85, 1.5, t) + 0.5 * rich, 0.0, 1.0)), near);
  let rust: vec3f = richer_(soil, 1.25);
  let blade: vec3f = mix(green, mix(rust / max(dot(rust, LIGHT_), 1e-4), STRAW_ / dot(STRAW_, LIGHT_), smoothstep(0.9, 1.45, t)) * own, 0.85 * dead);
  let low: vec3f = mix(soil, rust, 0.35);
  let gap: f32 = near * (1.0 - smoothstep(0.76, 0.9, t));
  let to: vec3f = mix(mix(blade, low, gap), STRAW_, near * smoothstep(1.5, 1.62, t));
  return to * own * t / max(dot(to, LIGHT_), 1e-4);
}
// How deep a proposed ground is seen, m, by its kind: its relief is that of its first face, laid 1.7 m wide, where its stones, its clods and its columns are
// (today's, all but sand's, is that of its second, 7.3 m wide); some twice and a half as deep as it is shaded, a boot's height over it.
fn closeDepth_(kind: i32) -> f32 {
  switch (kind) {
    case 0: { return 0.02; }
    case 1: { return 0.035; }
    case 2: { return 0.03; }
    case 3: { return 0.06; }
    case 4: { return 0.06; }
    case 5: { return 0.03; }
    case 6: { return 0.015; }
    case 7: { return 0.03; }
    case 8: { return 0.04; }
    case 9: { return 0.02; }
    default: { return 0.03; }
  }
}
fn scaled_(c: vec3f, stone: vec3f, tone: f32, how: i32) -> vec3f {
  if (how < 0) {
    return c * tone;
  }
  // (A pale ground lights its own hollows, light going from side to side of them, and nothing is paler than white: the paler, the less its tone changes it, about
  // the same mean. Snow is painted faint already.)
  let t: f32 = 1.0 + (tone - 1.0) * select(1.0 - 0.55 * smoothstep(0.16, 0.55, dot(c, LIGHT_)), 1.0, how == 5);
  let low: f32 = 1.0 - smoothstep(0.45, 1.0, t);
  let high: f32 = smoothstep(1.0, 1.45, t);
  let own: f32 = dot(c, LIGHT_);
  // (As light as its tone says, whatever it is tinted by.)
  var warm: f32 = 1.45;
  var pale: vec3f = richer_(c, 0.55);
  if (how == 0 || how == 2) {
    // (What grows, and what it sheds, pales to straw, never to grey.)
    pale = richer_(c, 0.85) * vec3f(1.1, 1.0, 0.78);
  }
  if (how == 1 || how == 7 || how == 10) {
    // (Dry soil is dusty and a little yellower; only what is much paler than any soil is a stone.)
    pale = mix(richer_(c, 0.92), stone * own / max(dot(stone, LIGHT_), 1e-3), 0.75 * smoothstep(1.3, 1.8, t));
  }
  if (how == 3 || how == 4 || how == 8) {
    // (A stone's own hue goes through it: hardly paler for its dust, nor richer in its shade.)
    warm = 1.2;
    pale = richer_(c, 0.82);
  }
  if (how == 6) {
    warm = 1.25;
    pale = richer_(c, 0.75);
  }
  let to: vec3f = mix(mix(c, richer_(c, warm), low), pale, high);
  return to * t * own / max(dot(to, LIGHT_), 1e-4);
}
