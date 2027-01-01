//! uses: bound, cloud_field, cloud_met, clouded, made/blocks, smoothing

// The clouds near put together at half the window's size: of each four points one was marched this frame (pass/cloudMarch.wgsl); the others are where they were a frame ago, moved by
// how far off those clouds are, and never let to show what none of the rays round them does.
@group(3) @binding(175) var u_cloudMarched: texture_2d<f32>;
@group(3) @binding(176) var u_cloudMarchedFar: texture_2d<f32>;
@group(3) @binding(177) var u_cloudsWere: texture_2d<f32>;
struct Kept_ { @location(0) light: vec4f, @location(1) far: vec4f }

// Where a thing so far off that way, km, was in the picture before; its third 1 where that is known.
fn cloudWas_(window: vec2f, km: f32) -> vec3f {
  // (Put together over the frames however edges are smoothed: a ray for sixteen pixels can't show an edge alone.)
  if (smoothing.was.x <= 0.0) { return vec3f(0.0); }
  let way: vec3f = vec3f(window * smoothing.wide, -1.0);
  let then: vec3f = smoothing.turn * (way * (km * 1000.0 / length(way))) + smoothing.went;
  if (then.z >= 0.0) { return vec3f(0.0); }
  let uv: vec2f = 0.5 * then.xy / (smoothing.was * -then.z) + 0.5;
  return vec3f(uv, select(0.0, 1.0, all(uv > vec2f(0.0)) && all(uv < vec2f(1.0))));
}

// What was there, by the nearest sixteen in five reads: by the nearest four alone it blurs a little more each frame one moves.
fn wasAt_(uv: vec2f) -> vec4f {
  let size: vec2f = vec2f(textureDimensions(u_cloudsWere));
  let at: vec2f = uv * size;
  let mid: vec2f = floor(at - 0.5) + 0.5;
  let f: vec2f = at - mid;
  let a: vec2f = f * (-0.5 + f * (1.0 - 0.5 * f));
  let b: vec2f = 1.0 + f * f * (-2.5 + 1.5 * f);
  let c: vec2f = f * (0.5 + f * (2.0 - 1.5 * f));
  let d: vec2f = f * f * (-0.5 + 0.5 * f);
  let e: vec2f = b + c;
  let m: vec2f = (mid + c / e) / size;
  let l: vec2f = (mid - 1.0) / size;
  let r: vec2f = (mid + 2.0) / size;
  var sum: vec4f = textureSampleLevel(u_cloudsWere, held, m, 0.0) * (e.x * e.y);
  sum += textureSampleLevel(u_cloudsWere, held, vec2f(m.x, l.y), 0.0) * (e.x * a.y);
  sum += textureSampleLevel(u_cloudsWere, held, vec2f(l.x, m.y), 0.0) * (a.x * e.y);
  sum += textureSampleLevel(u_cloudsWere, held, vec2f(r.x, m.y), 0.0) * (d.x * e.y);
  sum += textureSampleLevel(u_cloudsWere, held, vec2f(m.x, r.y), 0.0) * (e.x * d.y);
  return sum / (e.x * e.y + e.x * a.y + a.x * e.y + d.x * e.y + e.x * d.y);
}

@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> Kept_ {
  let at: vec2i = vec2i(px.xy);
  let last: vec2i = vec2i(textureDimensions(u_cloudMarched)) - 1;
  let turn: vec2i = vec2i(i32(clouded_.march.z) & 1, i32(clouded_.march.z) >> 1u);
  let deep: f32 = textureLoad(u_onceDepth, min(2 * at, vec2i(textureDimensions(u_onceDepth)) - 1), 0);
  let w: Way_ = wayAt_(window - 0.25 * vec2f(dpdx(window).x, dpdy(window).y), deep);
  let ends: f32 = min(w.land * world_.R_ * 0.001, 60000.0);
  // (The rays round it that went as far, each by how near it is.)
  let mid: vec2i = at / 2;
  let framed: bool = smoothing.was.x > 0.0;
  var sum: vec4f = vec4f(0.0);
  var far: vec2f = vec2f(0.0);
  var all_: f32 = 0.0;
  var least: vec4f = vec4f(1e9);
  var most: vec4f = vec4f(-1e9);
  for (var k: i32 = 0; k < 9; k++) {
    let q: vec2i = clamp(mid + vec2i(k % 3, k / 3) - 1, vec2i(0), last);
    let its: vec4f = textureLoad(u_cloudMarched, q, 0);
    let away: vec2f = textureLoad(u_cloudMarchedFar, q, 0).xy;
    let off: vec2f = vec2f(2 * q + turn - at);
    let like: f32 = exp(-4.0 * abs(log2(max(away.y, 1e-3) / max(ends, 1e-3)))) + 1e-4;
    // (No frame before this one: each from the four rays round it, evenly, or a ray's point is seen as a square.)
    let tent: vec2f = max(1.0 - 0.5 * abs(off), vec2f(0.0));
    let by: f32 = like * select(tent.x * tent.y + 1e-5, exp(-0.55 * dot(off, off)), framed);
    sum += by * its;
    if (away.x > 0.0) { far += by * (1.0 - its.w) * vec2f(away.x, 1.0); }
    all_ += by;
    if (like > 0.05 || k == 4) {
      least = min(least, its);
      most = max(most, its);
    }
  }
  sum /= all_;
  let km: f32 = select(0.0, far.x / max(far.y, 1e-6), far.y > 1e-5);
  let mine: bool = all(2 * mid + turn == at);
  let was: vec3f = cloudWas_(window, select(min(ends, 200.0), km, km > 0.0));
  var out: Kept_;
  out.far = vec4f(km, ends, 0.0, 0.0);
  if (was.z < 0.5) {
    out.light = sum;
    return out;
  }
  let wide: vec4f = 0.15 * (most - least) + 0.003;
  let before: vec4f = clamp(wasAt_(was.xy), max(least - wide, vec4f(0.0)), most + wide);
  if (mine) {
    out.light = mix(before, textureLoad(u_cloudMarched, mid, 0), 0.16);
  } else {
    out.light = mix(before, sum, 0.03);
  }
  return out;
}
