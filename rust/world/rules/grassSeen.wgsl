//! uses: made/inputs

// The grass far off (the plant maker's slice 1 makes it anew): its colour where its blades and cards are no longer drawn, over the far land and the
// ground past the cards. Today's game's as it was made into world/rules/made/turf.wgsl, ours since 2026-12-22, a rule of world/rules so that
// tools/today/modules.mjs leaves the made one out.

// What grass makes of the open ground's colour own there, its covers' shares being what they are, seen so steeply (up, the sine), so much of it under its trees (wood): grassSeen.ts.
fn grassed(own: vec3f, up: f32, summer: f32, wood: f32) -> vec3f {
  let a: f32 = clamp((up - 0.19) / 0.41, 0.0, 1.0);
  let b: f32 = clamp((up - 0.6) / 0.4, 0.0, 1.0);
  let cool_: f32 = 1.0 - smoothstep(8.0, 11.0, summer);
  var s: vec2f = vec2f(1.0, 0.0);
  s += (cw2_ + cw22_ + cw26_) * (vec2f(-0.112, 0.1) + a * vec2f(-0.011, 0.013) + b * vec2f(0.021, -0.017));
  s += ((1.0 - wood) * cw4_ + (1.0 - wood) * cw20_) * (vec2f(-0.485, 0.504) + a * vec2f(-0.004, 0.002) + b * vec2f(0.049, -0.039));
  s += ((1.0 - cool_) * cw5_) * (vec2f(-0.364, 0.384) + a * vec2f(-0.008, 0.007) + b * vec2f(0.047, -0.036));
  s += (cool_ * cw5_) * (vec2f(-0.191, 0.184) + a * vec2f(-0.017, 0.023) + b * vec2f(0.036, -0.02));
  s += (cw6_ + cw21_ + cw31_) * (vec2f(-0.158, 0.15) + a * vec2f(-0.01, 0.011) + b * vec2f(0.012, -0.007));
  s += cw7_ * (vec2f(-0.537, 0.549) + a * vec2f(-0.004, 0.005) + b * vec2f(0.044, -0.029));
  s += (cw24_ + cw29_) * (vec2f(-0.262, 0.266) + a * vec2f(0.0, -0.001) + b * vec2f(0.053, -0.048));
  s += cw28_ * (vec2f(-0.33, 0.342) + a * vec2f(-0.01, 0.013) + b * vec2f(0.058, -0.047));
  return own * s.x + vec3f(0.6, 0.55, 0.38) * s.y;
}
