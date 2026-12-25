//! uses: bound, through

// The gate's water stirred by whatever is in it, for as long as it is (the owner, 2026-12-25: "a constant ripple effect ... shaping like what is getting
// inside", and "use the one that actually affects the event horizon, not fake ripples on top"): the very waves a touch sends over it (`touchedAt`: how they
// bend it, how high they stand, by the same numbers), going out from the body's own cut in it (desk/src/stirring.rs) and without end. Asked by its picture
// (`pass_horizon`), whose glints and blue they tilt, and by its sheet (`waved`), which they lift.
fn stirHash_(i: vec3f) -> f32 {
  let q = fract(i * vec3f(0.1031, 0.1030, 0.0973));
  let r = q + dot(q, q.yzx + 33.33);
  return fract((r.x + r.y) * r.z);
}
// A soft noise, 0 to 1.
fn stirNoise_(x: vec3f) -> f32 {
  let i = floor(x);
  let f = fract(x);
  let u = f * f * (3.0 - 2.0 * f);
  let a = vec4f(stirHash_(i), stirHash_(i + vec3f(1.0, 0.0, 0.0)), stirHash_(i + vec3f(0.0, 1.0, 0.0)), stirHash_(i + vec3f(1.0, 1.0, 0.0)));
  let b = vec4f(stirHash_(i + vec3f(0.0, 0.0, 1.0)), stirHash_(i + vec3f(1.0, 0.0, 1.0)), stirHash_(i + vec3f(0.0, 1.0, 1.0)), stirHash_(i + vec3f(1.0, 1.0, 1.0)));
  let c = mix(a, b, u.z);
  return mix(mix(c.x, c.y, u.x), mix(c.z, c.w, u.x), u.y);
}
// At `p`, from its middle, in radii: how it is bent, its crest, how much it swells; `high`: how high it stands. `by`: a touch's waves' own numbers: how fast,
// how long, how strong, how uneven.
fn stirredAt_(p: vec2f, by: vec4f, high: ptr<function, f32>) -> vec4f {
  *high = 0.0;
  let much = thr.stir.x;
  if (much <= 0.0) { return vec4f(0.0); }
  // How far from the cuts, m, and the way from them: all its limbs' going into one another, the softer the farther out, so that by the body the waves have its
  // shape and go rounder as they spread.
  let at = p * thr.stir.w + vec2f(0.0, thr.ring.x);
  var offs: array<vec3f, 16>;
  var near = 99.0;
  for (var k = 0; k < 16; k++) {
    let limb = thr.across[k];
    let along = limb.zw - limb.xy;
    let off = at - limb.xy - along * clamp(dot(at - limb.xy, along) / max(dot(along, along), 1e-6), 0.0, 1.0);
    offs[k] = vec3f(off, length(off) - thr.wide[k / 4][k % 4]);
    near = min(near, select(99.0, offs[k].z, thr.strong[k / 4][k % 4] > 0.004));
  }
  if (near > 90.0) { return vec4f(0.0); }
  let soft = 0.06 + 0.30 * max(near, 0.0);
  var sum = 0.0;
  var way = vec2f(0.0);
  for (var k = 0; k < 16; k++) {
    let strong = thr.strong[k / 4][k % 4];
    if (strong > 0.004) {
      let one = strong * exp((near - offs[k].z) / soft);
      sum += one;
      way += one * offs[k].xy / max(length(offs[k].xy), 1e-4);
    }
  }
  let far = near - soft * log(max(sum, 1e-6));
  let dir = way / max(length(way), 1e-4);
  let t = thr.stir.y;
  let d = max(far, 0.0) / thr.stir.w;
  let age = d / by.x;
  // (Uneven as a touch's: its fronts wobble the more the farther out, small eddies wrinkle them; and it is stirred now more, now less, here and there.)
  let wobble = stirNoise_(vec3f(p * 2.6 + 3.0, t * 0.7)) - 0.5 + (stirNoise_(vec3f(p * 5.2 + 9.0, t * 1.1)) - 0.5) * 0.35;
  let eddy = stirNoise_(vec3f(p * 9.0 + 5.0, t * 1.5)) - 0.5;
  let gust = clamp(0.25 + 1.5 * stirNoise_(vec3f(p * 2.1 + 20.0, (t - age) * 1.7)), 0.0, 1.6);
  let x = (far / thr.stir.w - t * by.x + (wobble * (0.06 + 0.75 * d) + eddy * 0.09) * by.w) * 6.2832 / by.y;
  let fade = much * by.z * exp(-1.4 * age) * smoothstep(-0.02, 0.05, far) * smoothstep(thr.stir.z, thr.stir.z - 0.35, far) * gust * (1.0 - smoothstep(0.86, 1.0, length(p)));
  let wave = sin(x) * fade;
  // (It lies flat by an eye at it: it stood out past the water's own edge there, seen from its side.)
  *high = -3.5 * cos(x) * by.y / 6.2832 * fade * smoothstep(0.1, 0.8, abs(fr.u_eyeAt.z));
  return vec4f((dir + vec2f(-dir.y, dir.x) * wobble * by.w) * wave * 0.05, wave, fade);
}
