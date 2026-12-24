//! uses: bound, piece, swift

// Edges smoothed. Over several frames: this frame, seen a hair aside from the last, is laid over the picture before, read where each thing was then
// (from the eye alone: the land and the sky do not move); what the past shows that no neighbour here does is not taken, which keeps trails away.
// In this frame alone: a pixel on an edge takes some of what lies across it.
struct Smoothing {
  // From this frame's eye to the last one's: its turn, and how far it went, m, as the last eye had its right, up and back.
  turn: mat3x3f,
  went: vec3f,
  // 0 nothing; 1 this frame alone; 2 over the frames before; 3 the same, with no frame before.
  mode: f32,
  // The tangents of half the window's width and height, now and then.
  wide: vec2f,
  was: vec2f,
  // The way up, as the eye has its right, up and back.
  up: vec3f,
  // How long since the last frame, s, by the world's own clock: how far what sways has gone since.
  later: f32,
  // The same for what goes with the jumper (swift.wgsl `RIDES_`): it goes by its own way, not the land's. `ridden`: 1 where it was a frame ago is known.
  ridesTurn: mat3x3f,
  ridesWent: vec3f,
  ridden: f32,
}
@group(3) @binding(40) var<uniform> smoothing: Smoothing;
// The picture before, smoothed: kept from frame to frame.
@group(3) @binding(41) var u_before: texture_2d<f32>;

// How much of the past a frame keeps.
const KEPT_ = 0.9;

// Its four neighbours.
const ROUND_ = array<vec2i, 4>(vec2i(0, -1), vec2i(0, 1), vec2i(-1, 0), vec2i(1, 0));

struct Smoothed { @location(0) view: vec4f, @location(1) kept: vec4f }

fn here(p: vec2i, last: vec2i) -> vec3f { return textureLoad(u_onceColor, clamp(p, vec2i(0), last), 0).rgb; }
fn deep(p: vec2i, last: vec2i) -> f32 { return textureLoad(u_onceDepth, clamp(p, vec2i(0), last), 0); }
fn bright(c: vec3f) -> f32 { return dot(c, vec3f(0.299, 0.587, 0.114)); }
// The picture before, read sharply: by the curve through its points round the place (Catmull and Rom's, in five readings, its four corners left out).
// Read plainly between its four nearest, each frame of flying blurs it a little more, and what is a pixel fine (a far tree's dot) is smeared in a few
// frames (seen 2026-12-20, 300 m over a wood). Standing still, the place is a point's own middle, and this is that point.
fn before_(uv: vec2f) -> vec3f {
  let size = vec2f(textureDimensions(u_before));
  let at = uv * size;
  let mid = floor(at - 0.5) + 0.5;
  let f = at - mid;
  let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3 = f * f * (-0.5 + 0.5 * f);
  let w12 = w1 + w2;
  let t0 = (mid - 1.0) / size;
  let t3 = (mid + 2.0) / size;
  let t12 = (mid + w2 / w12) / size;
  let sum = textureSampleLevel(u_before, held, vec2f(t12.x, t0.y), 0.0).rgb * (w12.x * w0.y)
    + textureSampleLevel(u_before, held, vec2f(t0.x, t12.y), 0.0).rgb * (w0.x * w12.y)
    + textureSampleLevel(u_before, held, t12, 0.0).rgb * (w12.x * w12.y)
    + textureSampleLevel(u_before, held, vec2f(t3.x, t12.y), 0.0).rgb * (w3.x * w12.y)
    + textureSampleLevel(u_before, held, vec2f(t12.x, t3.y), 0.0).rgb * (w12.x * w3.y);
  let all = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
  return max(sum / all, vec3f(0.0));
}

// The screen's numbers back to light, and light to them (made/globe.wgsl `asSeen`, near enough: what is no brighter than a day).
fn lightOf(c: vec3f) -> vec3f { return -log(1.0 - min(c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878), vec3f(0.98))); }
fn seenOf(x: vec3f) -> vec3f { return pow(1.0 - exp(-max(x, vec3f(0.0))), vec3f(1.0 / 2.2)); }

// What is seen with the eye under water (`u_seaWaves.w`: how deep, m), its land drawn by its bed: each colour lost on its way, the red first, as in clear
// sea water (sea.wgsl's own numbers, and a little for what floats in it), the light gone down to what is seen first; and the water's own, lit by the day, all along.
const LOST_ = vec3f(0.34, 0.09, 0.08);
const WATER_ = vec3f(0.010, 0.062, 0.080);
fn throughWater(c: vec3f, d: f32, g: vec2f) -> vec3f {
  let deep = fr.u_seaWaves.w;
  let ray = vec3f(g * smoothing.wide, -1.0);
  let long_ = length(ray);
  let rises = dot(ray, smoothing.up) / long_;
  let off = select(NEAREST_ * long_ / max(d, 1e-30), 1e6, d <= 0.0);
  let top = select(1e6, deep / max(rises, 1e-6), rises > 0.0);
  let way = min(off, top);
  let day = WATER_ * (fr.u_ambient + fr.u_direct * max(fr.u_sunTo.y, 0.0));
  var x = lightOf(c) * exp(-LOST_ * max(0.0, deep - rises * way));
  // (Flatter than 41 degrees its surface lets nothing in: it gives back the water under it. Straight up, the sky.)
  if (top < off) { x = mix(day, x, smoothstep(0.60, 0.72, rises)); }
  let by = LOST_ * max(1.0 - rises, 1e-3);
  return seenOf(x * exp(-LOST_ * way) + day * exp(-LOST_ * deep) * LOST_ * (1.0 - exp(-by * way)) / by);
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> Smoothed {
  var out = smoothed(at);
  if (fr.u_seaWaves.w > 0.0) {
    let size = vec2f(textureDimensions(u_onceColor));
    // (Not in what is kept for the next frame.)
    out.view = vec4f(throughWater(out.view.rgb, deep(vec2i(at.xy), vec2i(size) - 1), 2.0 * at.xy / size - 1.0), 1.0);
  }
  return out;
}
fn smoothed(at: vec4f) -> Smoothed {
  let p = vec2i(at.xy);
  let size = vec2i(textureDimensions(u_onceColor));
  let last = size - 1;
  let c = here(p, last);
  if (smoothing.mode < 0.5) { return Smoothed(vec4f(c, 1.0), vec4f(c, 1.0)); }
  let n = here(p + vec2i(0, -1), last);
  let s = here(p + vec2i(0, 1), last);
  let w = here(p + vec2i(-1, 0), last);
  let e = here(p + vec2i(1, 0), last);
  if (smoothing.mode < 1.5) {
    // (Where its neighbours differ enough to be an edge: across it, the two on either side; the more, the stronger it is.)
    let l = vec4f(bright(n), bright(s), bright(w), bright(e));
    let m = bright(c);
    let most = max(m, max(max(l.x, l.y), max(l.z, l.w)));
    let least = min(m, min(min(l.x, l.y), min(l.z, l.w)));
    let range = most - least;
    if (range < max(0.03, 0.125 * most)) { return Smoothed(vec4f(c, 1.0), vec4f(c, 1.0)); }
    let upright = abs(l.z + l.w - 2.0 * m) > abs(l.x + l.y - 2.0 * m);
    let sides = select(0.5 * (n + s), 0.5 * (w + e), upright);
    let k = 0.5 * smoothstep(0.0, 1.0, range / max(most, 1e-3));
    let out = mix(c, sides, k);
    return Smoothed(vec4f(out, 1.0), vec4f(out, 1.0));
  }
  // What the past may show here: nothing its eight neighbours and itself do not hold.
  let nw = here(p + vec2i(-1, -1), last);
  let ne = here(p + vec2i(1, -1), last);
  let sw = here(p + vec2i(-1, 1), last);
  let se = here(p + vec2i(1, 1), last);
  let lo = min(min(min(c, n), min(s, w)), min(min(e, nw), min(min(ne, sw), se)));
  let hi = max(max(max(c, n), max(s, w)), max(max(e, nw), max(max(ne, sw), se)));
  // Where it was: by the nearest of it and its four neighbours, so that an edge is carried with what stands in front.
  var nearest = p;
  var d = deep(p, last);
  for (var k = 0; k < 4; k++) {
    let q = p + ROUND_[k];
    let its = deep(q, last);
    if (its > d) {
      d = its;
      nearest = q;
    }
  }
  // (The window from -1 to 1, its rows from the lowest: piece.wgsl `placed`.)
  let g = 2.0 * at.xy / vec2f(size) - 1.0;
  let far = d <= 0.0;
  let ahead = select(NEAREST_ / max(d, 1e-30), 1.0, far);
  var from_eye = vec3f(g * smoothing.wide * ahead, -ahead);
  // (What sways in the wind says how fast it goes along it, in the picture's fourth channel: where it was a frame ago. swift.wgsl.)
  let says = textureLoad(u_onceColor, clamp(nearest, vec2i(0), last), 0).a;
  let swift = select(swiftOf_(says), 0.0, far);
  if (swift != 0.0 && smoothing.later > 0.0) {
    let way = dr.u_see * vec4f(fr.u_wind.x, 0.0, fr.u_wind.y, 0.0);
    from_eye -= vec3f(way.xy * smoothing.wide, -way.w) * (swift * smoothing.later);
  }
  var then = smoothing.turn * from_eye;
  if (!far) { then += smoothing.went; }
  let rides = !far && ridesOf_(says);
  if (rides) { then = smoothing.ridesTurn * from_eye + smoothing.ridesWent; }
  var keeps = 0.0;
  var past = c;
  if (smoothing.mode < 2.5 && (!rides || smoothing.ridden > 0.5) && then.z < 0.0) {
    let uv = 0.5 * then.xy / (smoothing.was * -then.z) + 0.5;
    if (all(uv > vec2f(0.0)) && all(uv < vec2f(1.0))) {
      past = clamp(before_(uv), lo, hi);
      keeps = KEPT_;
    }
  }
  let out = mix(c, past, keeps);
  return Smoothed(vec4f(out, 1.0), vec4f(out, 1.0));
}
