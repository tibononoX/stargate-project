//! uses: suns_told, kinds

// The gas a black hole draws off the sun beside it, the show's (docs/rust-plan/19-the-suns/04-the-steps.md, step 5b): from the sun a cone as wide as it, then a long thin
// stream, orange, pink, violet, in clumps that go toward the hole, to its disc's rim. A straight way in space, so it lies right from the ground and from anywhere out there.
// Its light in its sun's, how much of what is behind it hides. `k`: the hole; `sunway`, `way`: to the sun, to the hole; `rs`: the sun's radius there. All in how far the sun is.
fn holeStream_(k: i32, d: vec3f, sunway: vec3f, way: vec3f, rs: f32, px: f32) -> vec4f {
  let told_ = suns_.sun[k].close;
  let along = way * told_.x - sunway;
  let long2 = dot(along, along);
  let b = dot(d, along);
  // (Where along it the look passes nearest; past its ends, nothing: the sun there, the hole's disc here.)
  let end = 1.0 - 0.6 * told_.x * told_.y / (told_.w * sqrt(long2));
  let u = min((b * dot(d, sunway) - dot(along, sunway)) / max(long2 - b * b, 1e-9), end);
  if (u <= 0.0) { return vec4f(0.0); }
  let at = sunway + along * u;
  let deep = dot(at, d);
  if (deep <= 0.0) { return vec4f(0.0); }
  let off = at - d * deep;
  // (How far from the sun's middle, in its radii: the cone is within some five.)
  let out_ = u * sqrt(long2) / rs;
  let wide = rs * 0.85 * exp(-0.5 * out_) + mix(0.0016, 0.024, smoothstep(0.0, 0.75, u)) * (1.0 - 0.45 * smoothstep(0.75, 1.0, u / end));
  let far_ = length(off);
  if (far_ > 1.6 * wide + px * deep) { return vec4f(0.0); }
  let runs = suns_.sun[0].close.x * 0.125;
  // (Its clumps as long as it is wide there: four times as many by the sun.)
  let near_ = 1.0 - exp(-50.0 * u);
  let clump = sunSoft_(vec3f(u * 11.0 + near_ - runs, 3.3, 0.5));
  // (Never thinner than a pixel, and then as much dimmer.)
  let own = wide * (0.65 + 0.7 * clump);
  let shown = max(own, 0.8 * px * deep);
  let side = dot(off, normalize(cross(d, along))) / shown;
  let puffs = sunSoft_(vec3f(u * 62.0 + 5.0 * near_ - 6.0 * runs, side * 1.7, 7.5));
  let fine = sunSoft_(vec3f(u * 175.0 + 14.0 * near_ - 17.0 * runs, side * 4.0, 2.5));
  let dense = (1.0 - smoothstep(0.2, 1.0, abs(side) * (0.75 + 0.5 * puffs))) * (0.35 + 0.75 * puffs + 0.4 * (fine - 0.5)) * (0.5 + clump) * smoothstep(0.4, 1.3, out_) * own / shown;
  let tone = mix(mix(vec3f(2.0, 0.82, 0.2), vec3f(1.75, 0.76, 0.86), smoothstep(0.03, 0.4, u)), vec3f(1.2, 0.8, 2.3), smoothstep(0.4, 0.85, u));
  // (Its brightness to an eye used to that sun's day: as its sky's by the hole, more and more toward the sun; through the hole's own glass.)
  let bright = 0.09 * told_.z + 0.7 * exp(-7.0 * u);
  return vec4f(tone * bright * dense * suns_.sun[k].disc.xyz, 0.45 * clamp(dense, 0.0, 1.0));
}
