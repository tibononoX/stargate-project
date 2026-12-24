//! uses: bound

// The scale of colours of a proposed ground (rust-plan/20, part 9, rule 6): what its tone `t` (1 its mean) makes of its colour `c`, in the place of one times the
// other: its hollows darker and warmer, its worn tops paler and drier, what is a stone the colour of its world's own stone. At 1 it is the colour itself: far off,
// where every tone is its mean, the ground is as it was.
fn scaled_(c: vec3f, stone: vec3f, t: f32, how: i32) -> vec3f {
  let plain: vec3f = c * t;
  if (how < 0) {
    return plain;
  }
  let light: vec3f = vec3f(0.3, 0.55, 0.15);
  let low: f32 = 1.0 - smoothstep(0.45, 1.0, t);
  let high: f32 = smoothstep(1.0, 1.45, t);
  let own: f32 = dot(c, light);
  // (As light as its tone says, whatever it is tinted by.)
  var warm: vec3f = vec3f(1.12, 0.98, 0.84);
  var pale: vec3f = mix(c, vec3f(own), 0.45);
  if (how == 1 || how == 7 || how == 10) {
    // (Dry soil is dusty and a little yellower; only what is much paler than any soil is a stone.)
    pale = mix(mix(c, vec3f(own), 0.12) * vec3f(1.03, 1.0, 0.93), stone * own / max(dot(stone, light), 1e-3), 0.75 * smoothstep(1.3, 1.8, t));
  }
  if (how == 6) {
    warm = vec3f(1.08, 0.97, 0.9);
    pale = mix(c, vec3f(own), 0.25);
  }
  let to: vec3f = mix(mix(c, c * warm, low), pale, high);
  return to * t * own / max(dot(to, light), 1e-4);
}
