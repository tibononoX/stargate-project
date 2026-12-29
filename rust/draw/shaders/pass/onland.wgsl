//! uses: bound, onland

// Over the view as it is seen, by the depth it was drawn with: what lies on the land is on the very ground each pixel shows, over its bumps, hidden by
// whatever stands before it. Laid as the HUD's own light is (pass/hud.wgsl).

// How near a pixel is, 0.05 m over how far ahead of the eye (piece.wgsl `placed`); 0, the sky. As far off as one likes, a plane's goes evenly over the window.
fn near_(p: vec2i) -> f32 {
  return textureLoad(u_onceDepth, clamp(p, vec2i(0), vec2i(onland.window) - 1), 0);
}

// How far outside its outline a place is, and what bears on the ground (m; under 0: within), right of its middle and ahead of it; evenly between the picture's places.
fn printed_(q: vec2f) -> vec2f {
  let on = (vec2f(-q.x, q.y) - onland.sole.xy) * onland.sole.z - 0.5;
  let most = vec2f(textureDimensions(u_outlines)) - 1.0;
  if (any(on < vec2f(0.0)) || any(on >= most)) {
    return vec2f(9.0);
  }
  let k = vec2i(on);
  let by = fract(on);
  let layer = i32(onland.sole.w);
  let low = mix(textureLoad(u_outlines, k, layer, 0).xy, textureLoad(u_outlines, k + vec2i(1, 0), layer, 0).xy, by.x);
  let high = mix(textureLoad(u_outlines, k + vec2i(0, 1), layer, 0).xy, textureLoad(u_outlines, k + vec2i(1, 1), layer, 0).xy, by.x);
  return (mix(low, high, by.y) * 255.0 - 128.0) * 0.012;
}
// How much its ground refuses it there.
fn ill_(q: vec2f) -> f32 {
  let on = clamp(vec2f(q.y / onland.how.z, q.x / onland.how.w) + 1.0, vec2f(0.0), vec2f(1.999));
  let k = vec2u(on);
  let by = fract(on);
  return mix(mix(onland.ill[k.y][k.x], onland.ill[k.y][k.x + 1u], by.x), mix(onland.ill[k.y + 1u][k.x], onland.ill[k.y + 1u][k.x + 1u], by.x), by.y);
}
// Where the ship may set down (docs/rust-plan/16-flying-better/11-the-landing-mark.md): its own outline seen from above; the first of the two also what will bear on the ground, an arrow head to its
// nose, a second line round it that closes on it as it comes down, and what refuses it, where that is. Broken where it is refused. `fine`: how wide a pixel is there, m.
fn outline_(k: u32, at: vec3f, fine: f32) -> vec4f {
  let m = onland.prints[4u * k];
  if (m.w <= 0.0 || onland.sole.z <= 0.0) {
    return vec4f(0.0);
  }
  let right = onland.prints[4u * k + 1u];
  let ahead = onland.prints[4u * k + 2u];
  let look = onland.prints[4u * k + 3u];
  let d = at - m.xyz;
  let q = vec2f(dot(d, right.xyz), dot(d, ahead.xyz));
  if (any(abs(q) > onland.how.wz + 2.0)) {
    return vec4f(0.0);
  }
  // (On the ground alone, not on what stands there: so near the plane it lies in.)
  let off = abs(dot(d, onland.up.xyz) - q.x * right.w - q.y * ahead.w);
  let ground = 1.0 - smoothstep(0.5 * onland.how.y, onland.how.y, off);
  let out = printed_(q);
  let half = max(0.05, 0.9 * fine);
  let soft = max(0.03, fine);
  // (Broken: so much of it, so much none.)
  let bars = smoothstep(0.0, 0.10, abs(fract((q.x + q.y) / 0.9) - 0.5) - 0.24);
  let refused = look.w > 0.5;
  var lit = (1.0 - smoothstep(half, half + soft, abs(out.x))) * select(1.0, bars, refused);
  lit = max(lit, 0.32 * pow(clamp(1.0 - abs(out.x) / 0.6, 0.0, 1.0), 2.0));
  if (k == 0u) {
    let inside = 1.0 - smoothstep(-soft, 0.0, out.x);
    lit = max(lit, 0.10 * inside);
    // (What bears on the ground: filled, its edge a little brighter.)
    lit = max(lit, (1.0 - smoothstep(0.0, soft, out.y)) * mix(0.34, 0.62, smoothstep(-0.22, 0.0, out.y)) * select(1.0, 0.45, refused));
    // (Its nose's way.)
    let size = 0.10 * onland.how.z;
    let head = abs(q.y - 0.62 * onland.how.z + 0.9 * abs(q.x)) * 0.74;
    lit = max(lit, 0.9 * (1.0 - smoothstep(1.4 * half, 1.4 * half + soft, head)) * (1.0 - smoothstep(size, size + soft, abs(q.x))));
    // (How high it is.)
    let gap = onland.how.x;
    lit = max(lit, 0.75 * smoothstep(0.0, 0.10, gap) * (1.0 - smoothstep(0.6 * half, 0.6 * half + soft, abs(out.x - gap))));
    if (refused) {
      lit = max(lit, 0.62 * bars * smoothstep(0.35, 0.65, ill_(q)) * inside);
      for (var j = 0u; j < 4u; j++) {
        let s = onland.against[j];
        if (s.w > 0.0) {
          let by = distance(q, s.xy) - s.z;
          lit = max(lit, max(1.0 - smoothstep(1.5 * half, 1.5 * half + soft, abs(by)), 0.42 * (1.0 - smoothstep(-soft, 0.0, by))) * s.w);
        }
      }
    }
  }
  lit *= ground * m.w;
  return vec4f(look.rgb * lit, 0.92 * lit);
}

// How much nearer a pixel is than what is beside it, so many pixels either way along a line of the window: 0 along a plane, however it leans; up to 1 at the
// edge of what stands before something farther. Counted by how much farther that is, m too: a crown before the next one is no ridge, a hill before a valley is.
fn stands_(p: vec2i, by: vec2i, d: f32) -> f32 {
  let a = near_(p + by);
  let b = near_(p - by);
  let far = 0.05 / d;
  let gap = 0.05 / max(min(a, b), 1e-7) - far;
  // (Near by, what has far land on both its sides is a leaf, a twig or a blade: no line, or each would have its own.)
  let thin = smoothstep(0.08, 0.25, min(d - a, d - b) / d) * (1.0 - smoothstep(25.0, 120.0, far));
  return (2.0 * d - a - b) / d * smoothstep(clamp(0.15 * far, 3.0, NEXT_.x), clamp(0.5 * far, 9.0, NEXT_.y), gap) * (1.0 - thin);
}
// Night vision: a line on the edge of land, or of what stands on it, before land farther off, or before the sky.
fn ridge_(p: vec2i, d: f32) -> f32 {
  var most = 0.0;
  for (var k = 1; k <= 2; k++) {
    let far = max(stands_(p, vec2i(0, k), d), max(stands_(p, vec2i(k, k), d), stands_(p, vec2i(k, -k), d)));
    most = max(most, smoothstep(0.10, 0.34, max(far, 0.8 * stands_(p, vec2i(k, 0), d))) * select(0.55, 1.0, k == 1));
  }
  return most;
}
// What night vision makes of a thing itself: a hologram of it, only faintly lit (the owner, 2026-12-29: "should really be only faintly lit, in a "holo" effect, just enough to distinguish the ground
// and what's on it"): in the ship's own colour, hardly any of its own. How much of the light there is each gives back counts for half, so that a dark tree is
// still told from the snow it stands on: the ground lowest, what stands on it over it; paler far off. Nothing of what the eye sees well by itself: a lamp's light, a fire.
const FAINT_: f32 = 0.14;
// Where what a pixel shows is, m from the eye.
fn placed_(p: vec2i) -> vec3f { return vec3f((vec2f(p) + 0.5 - 0.5 * onland.window) * onland.per_px, 1.0) * 0.05 / max(near_(p), 1e-7); }
// How steeply it goes from a place to another: 0 along the land, 1 up a trunk.
fn steep_(from_: vec3f, to: vec3f) -> f32 { return abs(dot(to - from_, onland.up.xyz)) / max(length(to - from_), 1e-4); }
// How much of a pixel's place stands up from the land: by what is over and under it in the window, the steeper of the two (over a tree's top there is land far behind it). Rough land seen from
// high up is still land so, where its evenness (`even_`) had it a wood.
fn upright_(p: vec2i) -> f32 {
  let at = placed_(p);
  let over = onland.up.xy / max(length(onland.up.xy), 1e-4);
  var sum = 0.0;
  for (var k = 4.0; k < 10.0; k += 5.0) {
    let by = vec2i(round(over * k));
    sum += max(steep_(at, placed_(p + by)), steep_(at, placed_(p - by)));
  }
  return smoothstep(0.30, 0.85, 0.5 * sum);
}
const OWN_: f32 = 0.12;
const SEES_ = vec2f(0.03, 0.25);
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;
fn thing_(p: vec2i, far: f32) -> vec3f {
  // (Kept as `evened` has it, smoothing.wgsl.)
  let v = textureLoad(u_smoothed, p, 0).rgb;
  let x = v * v / max(1.0 - v * v, vec3f(0.001));
  let light = dot(x, vec3f(0.2126, 0.7152, 0.0722));
  let gives = sqrt(1.0 - exp(-4.0 * light * onland.edge.w));
  let form = mix(0.60, 1.25, upright_(p));
  let tint = mix(vec3f(1.0), min(x / max(light, 1e-7), vec3f(2.0)), OWN_);
  let left = (1.0 - 0.5 * smoothstep(400.0, 8000.0, far)) * (1.0 - smoothstep(SEES_.x, SEES_.y, light));
  return onland.edge.rgb * tint * FAINT_ * (0.5 + 0.5 * gives) * form * left;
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

// What stands behind a ridge is so much farther than it, m: none of a line under the first, all of it past the second; less near by, by how far off it is (the owner, 2026-12-29: "Outline should work
// for close objects too").
const NEXT_ = vec2f(40.0, 140.0);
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
    if (dark > 0.0) {
      let line = ridge_(p, d);
      // (No line on what is right before the eye, the grass one stands in.)
      let there = 0.62 * line * smoothstep(4.0, 12.0, far);
      lit += vec4f(max(onland.edge.rgb * there, thing_(p, far)), 0.0) * dark;
    }
    if (onland.sweep.w >= 0.0) {
      lit += vec4f(swept_(at, turned_(p, ray, d), fine, even_(p, d)), 0.0);
    }
  }
  return lit * onland.bright;
}
