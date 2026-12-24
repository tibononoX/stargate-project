//! uses: bound, made/inputs, textures/clear, textures/laid_on, textures/plates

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
// A grass's ground (textures/sward), in the place of stained_ and scaled_: its tone `t` (1 its mean) says which of three a place is, `soil` in the gaps, the
// grass's own `c` on the blades, its `straw`, and how light it is among its like; mended to be, over a sheet, nearly as light as `c` at every half size. Every
// colour here is the world's own, its seed's, as its standing grass has it: a violet world's is violet to its last blade, and nothing is made greener or
// yellower but towards its own straw. Over it, patches of a step or two and of a hand: dead, brown with some straw, the palest blades first, so that a patch
// has no edge; younger or drier; lighter or darker. Far off, where no blade is seen, the grass's own colour in those patches.
fn sward_(c: vec3f, soil: vec3f, straw: vec3f, t: f32, p: vec2f, px: f32) -> vec3f {
  let near: f32 = 1.0 - smoothstep(0.003, 0.02, px);
  let inSoil: f32 = near * (1.0 - smoothstep(0.9, 1.0, t));
  let inStraw: f32 = near * smoothstep(1.56, 1.7, t);
  let g: f32 = clamp((t - 1.0) / 0.45, 0.0, 1.1);
  let old: f32 = patches_(p, 2.6, 0.4, 71u, px) + 0.8 * patches_(p, 0.7, 1.7, 72u, px) + 0.6 * patches_(p, 0.2, 2.9, 73u, px);
  let rich: f32 = patches_(p, 1.5, 1.1, 74u, px) + 0.6 * patches_(p, 0.4, 2.3, 75u, px);
  let wash: f32 = 1.0 + 0.36 * patches_(p, 1.9, 0.7, 76u, px) + 0.3 * patches_(p, 0.33, 2.0, 77u, px);
  let dead: f32 = mix(0.4, 1.0, near) * smoothstep(0.08, 0.6, old + 0.35 * (g - 0.6));
  let dry: vec3f = asLight_(straw);
  // (What rots between the blades: the soil's and the straw's, brown on an olive soil too.)
  let rot: vec3f = asLight_(richer_(mix(soil, straw, 0.45), 1.35));
  let green: vec3f = mix(asLight_(richer_(c, 1.3)), mix(asLight_(richer_(c, 1.15)), dry, 0.34), clamp(0.05 + 0.75 * g + 0.8 * rich, 0.0, 1.0));
  let blade: vec3f = mix(mix(asLight_(c), green, near), mix(rot, dry, 0.35 + 0.6 * g), 0.88 * dead);
  let to: vec3f = asLight_(mix(mix(blade, mix(asLight_(soil), rot, 0.6), inSoil), dry, inStraw));
  let lit: f32 = mix(mix(0.8 + 1.05 * g, 0.48 + 0.5 * clamp((t - 0.66) / 0.2, 0.0, 1.0), inSoil), 1.5 + 0.4 * clamp((t - 1.75) / 0.25, 0.0, 1.0), inStraw);
  return to * dot(c, LIGHT_) * wash * mix(t, lit, near);
}
// How much of clear ice's top is bare there, which shines as what is wet does: 0 where frost lies, or nothing of it is.
var<private> iceShine_: f32 = 0.0;
// A colour on the way from one to the next, by a tone from `a` to `b`.
fn towards_(c: vec3f, to: vec3f, a: f32, b: f32, t: f32) -> vec3f { return mix(c, to, smoothstep(a, b, t)); }
// Ice's colour by its tone `t`, 1 its mean, in the place of stained_ and scaled_ (rust-plan/20, part 15). `how`: 1, weathered: what melted in, blue where it is
// smooth, white where it is full of air; 2, clear: what is seen into it, frost over that; 3, dusty: grit, grey ice, packed white; 4, a frozen lake's: as clear. `c`: its snow's colour, as
// its world lights it. Over it, patches bluer or paler.
fn frozen_(c: vec3f, tone: f32, p: vec2f, px: f32, how: i32) -> vec3f {
  let wide: f32 = patches_(p, 5.3, 2.2, 82u, px);
  let less: f32 = patches_(p, 1.9, 0.9, 81u, px);
  let t: f32 = tone + 0.1 * less + 0.14 * wide;
  var to: vec3f;
  if (how == 2 || how == 4) {
    let frost: f32 = clamp(0.85 * smoothstep(1.12, 1.75, tone + 0.3 * wide + 0.2 * less), 0.0, 1.0);
    let sun_: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
    if (how == 2) {
      to = clearIce_(p, v_rel, sun_, px);
    } else {
      to = platedIce_(p, v_rel, sun_, px);
    }
    to *= mix(0.8, 1.0, smoothstep(0.7, 1.0, tone));
    to = mix(to, vec3f(0.80, 0.90, 0.93), frost);
    iceShine_ = 0.85 * (1.0 - frost);
  } else if (how == 3) {
    to = towards_(vec3f(0.23, 0.21, 0.19), vec3f(0.44, 0.41, 0.38), 0.3, 0.6, t);
    to = towards_(to, vec3f(0.62, 0.66, 0.68), 0.6, 0.84, t);
    to = towards_(to, vec3f(0.79, 0.84, 0.87), 0.84, 1.0, t);
    to = towards_(to, vec3f(0.93, 0.95, 0.97), 1.0, 1.2, t);
  } else {
    to = towards_(vec3f(0.24, 0.25, 0.25), vec3f(0.10, 0.34, 0.44), 0.2, 0.5, t);
    to = towards_(to, vec3f(0.34, 0.58, 0.68), 0.5, 0.8, t);
    to = towards_(to, vec3f(0.66, 0.78, 0.83), 0.8, 1.0, t);
    to = towards_(to, vec3f(0.80, 0.88, 0.91), 1.0, 1.15, t);
    to = towards_(to, vec3f(0.93, 0.96, 0.97), 1.15, 1.5, t);
  }
  // (Shown in grey: as light, no hue.)
  let hued: f32 = step(1e-3, max(abs(c.x - c.y), abs(c.y - c.z)));
  return c / 0.95 * mix(vec3f(dot(to, LIGHT_)), to, hued);
}
// A colour, its light made 1.
fn asLight_(c: vec3f) -> vec3f { return c / max(dot(c, LIGHT_), 1e-4); }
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
