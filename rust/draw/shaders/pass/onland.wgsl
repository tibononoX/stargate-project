//! uses: bound, onland

// Over the view as it is seen, by the depth it was drawn with: what lies on the land is on the very ground each pixel shows, over its bumps, hidden by
// whatever stands before it. Laid as the HUD's own light is (pass/hud.wgsl).

// How near a pixel is, 0.05 m over how far ahead of the eye (piece.wgsl `placed`); 0, the sky. As far off as one likes, a plane's goes evenly over the window.
fn near_(p: vec2i) -> f32 {
  return textureLoad(u_onceDepth, clamp(p, vec2i(0), vec2i(onland.window) - 1), 0);
}

// How far inside (under 0) or outside the outline of its feet a place is (m: right of its middle, ahead of it): straight sides, its nose pointed
// (desk/src/displays/clear.rs `PRINT`).
fn printed_(q: vec2f) -> f32 {
  let a = vec2f(abs(q.x), q.y);
  return max(max(a.x - 1.9, -4.7 - a.y), dot(a - vec2f(1.9, 2.8), vec2f(0.7071)));
}
// An outline on the ground there: its line, the light round it, a little of it inside; where the ground refuses it, bars across. `fine`: how wide a pixel is there, m.
fn outline_(k: u32, at: vec3f, fine: f32) -> vec4f {
  let m = onland.prints[4u * k];
  if (m.w <= 0.0) {
    return vec4f(0.0);
  }
  let right = onland.prints[4u * k + 1u];
  let ahead = onland.prints[4u * k + 2u];
  let look = onland.prints[4u * k + 3u];
  let d = at - m.xyz;
  let q = vec2f(dot(d, right.xyz), dot(d, ahead.xyz));
  if (dot(q, q) > 49.0) {
    return vec4f(0.0);
  }
  // (On the ground alone, not on what stands there: so near the plane it lies in.)
  let off = abs(dot(d, onland.up.xyz) - q.x * right.w - q.y * ahead.w);
  let ground = 1.0 - smoothstep(0.7, 1.4, off);
  let out = printed_(q);
  let half = max(0.045, 0.8 * fine);
  let line = 1.0 - smoothstep(half, half + max(0.03, fine), abs(out));
  let round = 0.35 * pow(clamp(1.0 - abs(out) / 0.55, 0.0, 1.0), 2.0);
  let bars = smoothstep(0.0, 0.08, abs(fract((q.x + q.y) / 0.9) - 0.5) - 0.32);
  let inside = select(0.0, mix(0.13, 0.10 + 0.32 * bars, look.w), out < 0.0);
  let lit = max(max(line, round), inside) * ground * m.w;
  return vec4f(look.rgb * lit, 0.8 * lit);
}

// How much nearer a pixel is than what is beside it, so many pixels either way along a line of the window: 0 along a plane, however it leans; up to 1 at the
// edge of what stands before something farther. Counted by how much farther that is, m too: a crown before the next one is no ridge, a hill before a valley is.
fn stands_(p: vec2i, by: vec2i, d: f32) -> f32 {
  let a = near_(p + by);
  let b = near_(p - by);
  let gap = 0.05 / max(min(a, b), 1e-7) - 0.05 / d;
  return (2.0 * d - a - b) / d * smoothstep(NEXT_.x, NEXT_.y, gap);
}
// The ridges in the dark: a line on the edge of land before land farther off, or before the sky.
fn ridge_(p: vec2i, d: f32) -> f32 {
  var most = 0.0;
  for (var k = 1; k <= 2; k++) {
    let far = max(stands_(p, vec2i(0, k), d), max(stands_(p, vec2i(k, k), d), stands_(p, vec2i(k, -k), d)));
    most = max(most, smoothstep(0.10, 0.34, max(far, 0.8 * stands_(p, vec2i(k, 0), d))) * select(0.55, 1.0, k == 1));
  }
  return most;
}
// How the ground a pixel shows is turned: its way out of it, toward the eye.
fn turned_(p: vec2i, ray: vec2f, d: f32) -> vec3f {
  let x = (near_(p + vec2i(2, 0)) - near_(p - vec2i(2, 0))) / (4.0 * onland.per_px);
  let y = (near_(p + vec2i(0, 2)) - near_(p - vec2i(0, 2))) / (4.0 * onland.per_px);
  return -normalize(vec3f(x, y, d - dot(ray, vec2f(x, y))));
}

// How much of a pixel's place is the land's own or water, no leaf or rock before others: 1 on what lies flat or leans evenly for some pixels about.
fn even_(p: vec2i, d: f32) -> f32 {
  let k = 7;
  let x = abs(near_(p + vec2i(k, 0)) + near_(p - vec2i(k, 0)) - 2.0 * d);
  let y = abs(near_(p + vec2i(0, k)) + near_(p - vec2i(0, k)) - 2.0 * d);
  return 1.0 - smoothstep(0.10, 0.35, max(x, y) / (d * f32(k) * onland.per_px));
}

// What stands behind a ridge is so much farther than it, m: none of a line under the first, all of it past the second.
const NEXT_ = vec2f(40.0, 140.0);
const DARK_ = vec3f(0.26, 0.66, 1.0);
const SWEPT_ = vec3f(0.30, 0.86, 1.0);
const WATER_ = vec3f(0.16, 0.42, 1.0);
const GATE_ = vec3f(1.0, 0.745, 0.18);
// How far the sweep goes out, m, and so many times as high as the eye is over where it left from more; in how long, s: slowly first, or the land near by would not be seen lit. How long what it crossed stays lit, s.
const AS_FAR_: f32 = 3000.0;
const BY_HIGH_: f32 = 3.5;
const GOES_: f32 = 1.9;
const SLOW_: f32 = 0.55;
const STAYS_: f32 = 2.0;

// The sweep: a ring of light on the ground, and for a while after it what matters of what it crossed: water, what is steep, the gate.
fn swept_(at: vec3f, out: vec3f, fine: f32, even: f32) -> vec3f {
  let d = at - onland.sweep.xyz;
  let high = dot(d, onland.up.xyz);
  let r = length(d - high * onland.up.xyz);
  let most = AS_FAR_ - BY_HIGH_ * min(dot(onland.sweep.xyz, onland.up.xyz), 0.0);
  let along = max(r, 1.0) / most;
  let since = onland.sweep.w - GOES_ * pow(along, SLOW_);
  if (since < -0.02 || r > most) {
    return vec3f(0.0);
  }
  let left = 1.0 - smoothstep(0.55 * most, most, r);
  // (m: as fast as it goes there.)
  let behind = since * most / (GOES_ * SLOW_) * pow(along, 1.0 - SLOW_);
  // (Before it too, a little: `behind` goes under 0 there, no power is taken of it.)
  let edge = behind / (4.0 + 0.012 * r + fine);
  let ring = exp(-edge * edge) + 0.22 * step(0.0, behind) * exp(-max(behind, 0.0) / (12.0 + 0.12 * r));
  let stays = step(0.0, since) * pow(clamp(1.0 - since / STAYS_, 0.0, 1.0), 1.5);
  let level = dot(out, onland.up.xyz);
  let steep = smoothstep(0.80, 0.60, level);
  let water = smoothstep(0.99985, 0.99997, level);
  let gate = onland.gate.w > 0.0 && distance(at, onland.gate.xyz) < onland.gate.w;
  let what = select(even * (steep * 0.32 * SWEPT_ + water * 0.45 * WATER_), 0.9 * GATE_, gate);
  return (SWEPT_ * ring * 0.62 + what * stays) * left;
}

@fragment
fn pixels(@builtin(position) px: vec4f) -> @location(0) vec4f {
  let p = vec2i(px.xy);
  let d = near_(p);
  if (d <= 0.0) {
    discard;
  }
  let ray = (px.xy - 0.5 * onland.window) * onland.per_px;
  let far = 0.05 / d;
  let at = vec3f(ray, 1.0) * far;
  // (The jumper itself, its cabin round the eye; from its seat, what is seen ahead alone.)
  let q = at - onland.middle.xyz;
  let own = abs(vec3f(dot(q, onland.port.xyz), dot(q, onland.top.xyz), dot(q, onland.nose.xyz))) - vec3f(onland.port.w, onland.top.w, onland.nose.w);
  if (max(own.x, max(own.y, own.z)) < 0.0 || (onland.middle.w > 0.5 && dot(vec3f(ray, 1.0), onland.nose.xyz) < 0.1)) {
    discard;
  }
  let fine = far * onland.per_px;
  let a = outline_(0u, at, fine);
  let b = outline_(1u, at, fine);
  var lit = vec4f(max(a.rgb, b.rgb), max(a.a, b.a));
  let dark = onland.up.w;
  if (dark > 0.0 || onland.sweep.w >= 0.0) {
    let out = turned_(p, ray, d);
    if (dark > 0.0) {
      let line = ridge_(p, d);
      let steep = smoothstep(0.96, 0.45, dot(out, onland.up.xyz)) * (1.0 - line);
      // (None of it on what is right before the eye; the shade gone far off, where the land is drawn by pictures of itself.)
      let there = smoothstep(25.0, 120.0, far);
      lit += vec4f(DARK_ * (0.62 * line + 0.055 * steep * (1.0 - smoothstep(6000.0, 20000.0, far))), 0.0) * dark * there;
    }
    if (onland.sweep.w >= 0.0) {
      lit += vec4f(swept_(at, out, fine, even_(p, d)), 0.0);
    }
  }
  return lit * onland.bright;
}
