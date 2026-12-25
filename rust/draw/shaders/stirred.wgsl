//! uses: bound, through

// The gate's water stirred by whatever is in it, for as long as it is (the owner, 2026-12-25: "a constant ripple effect ... shaping like what is getting
// inside"; "use the one that actually affects the event horizon, not fake ripples on top"; and, of waves all over it, "WAAAY too strong, refer to the
// video"): small waves close round the body's own cut in it (desk/src/stirring.rs), which tilt the water its glints and its blue are made by, as a touch's do
// (`touchedAt`). As in the owner's clip: a rim or two along the body's outline, a hand wide, nothing of it 0.3 m away; at 0.30 and 0.065 long it was "a tiny bit too
// discreet", and broke into small lines. Asked by its picture (`pass_horizon`).
const STIR_LONG: f32 = 0.08;
const STIR_FAST: f32 = 0.15;
const STIR_FAR: f32 = 0.085;
// Through one's own eyes, right at the water, one's own cut in it is under the view: its waves reach so far, or none would be seen.
const STIR_OWN: f32 = 0.24;
const STIR_MUCH: f32 = 0.42;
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
// At `p`, from its middle, in radii: how it is bent, its crest, how much it swells.
fn stirredAt_(p: vec2f) -> vec4f {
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
  if (near > 0.45) { return vec4f(0.0); }
  let soft = 0.035 + 0.30 * max(near, 0.0);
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
  let d = max(far, 0.0);
  // (Uneven: its fronts wobble, small eddies wrinkle them, and it is stirred now more, now less, here and there.)
  let wobble = stirNoise_(vec3f(at * 2.3 + 3.0, t * 0.7)) - 0.5;
  let eddy = stirNoise_(vec3f(at * 7.0 + 5.0, t * 1.3)) - 0.5;
  let gust = 0.6 + 0.7 * stirNoise_(vec3f(at * 3.0 + 20.0, t * 0.9));
  let x = (far + 0.045 * wobble + 0.022 * eddy - t * STIR_FAST) * 6.2832 / STIR_LONG;
  let fade = much * gust * exp(-d / mix(STIR_FAR, STIR_OWN, thr.stir.z)) * smoothstep(-0.04, 0.01, far) * smoothstep(0.45, 0.25, far) * (1.0 - smoothstep(0.86, 1.0, length(p)));
  let wave = STIR_MUCH * sin(x) * fade;
  return vec4f((dir + vec2f(-dir.y, dir.x) * wobble * 0.5) * wave * 0.05, wave, 0.5 * fade);
}
