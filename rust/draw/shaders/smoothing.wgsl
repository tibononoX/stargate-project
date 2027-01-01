//! uses: bound, falls, made/blocks, made/globe, piece, smoothing_told, suns_told, swift

// Edges smoothed over frames: how it is done (pass/smooth.wgsl), by what it is told (smoothing_told.wgsl).
// The picture before, smoothed: kept from frame to frame.
@group(3) @binding(41) var u_before: texture_2d<f32>;

// How much of the past a frame keeps.
const KEPT_ = 0.9;

// Its four neighbours.
const ROUND_ = array<vec2i, 4>(vec2i(0, -1), vec2i(0, 1), vec2i(-1, 0), vec2i(1, 0));

fn deep(p: vec2i, last: vec2i) -> f32 { return textureLoad(u_onceDepth, clamp(p, vec2i(0), last), 0); }
// The same by the place in the view, 0 to 1 each way: the frame may be drawn at fewer points than that has.
fn deepAt_(uv: vec2f) -> f32 {
  let size = vec2i(textureDimensions(u_onceDepth));
  return deep(vec2i(uv * vec2f(size)), size - 1);
}
fn bright(c: vec3f) -> f32 { return dot(c, vec3f(0.299, 0.587, 0.114)); }

// Light as edges are smoothed in it, 0 to 1: averaged so, an edge comes out as it did averaged in the screen's numbers (half of 2 and half of 0.05 of the eye's
// units: 150 of 255 for 151; averaged as light, 208: a dark twig eaten by a bright sky), with no brightness lost to a white (docs/render-tricks/07, 15.4).
fn evened(x: vec3f) -> vec3f { let c: vec3f = clamp(x, vec3f(0.0), vec3f(EVEN_MOST_)); return sqrt(c / (1.0 + c)); }
fn unevened(v: vec3f) -> vec3f { let s: vec3f = v * v; return min(s / max(1.0 - s, vec3f(1.0 / (1.0 + EVEN_MOST_))), vec3f(EVEN_MOST_)); }
const EVEN_MOST_: f32 = 1000.0;

// The picture before there, for an eye as open as it is now.
fn kept_(uv: vec2f) -> vec3f {
  let v = textureSampleLevel(u_before, held, uv, 0.0).rgb;
  if (smoothing.exposed == 1.0) { return v; }
  return evened(unevened(v) * smoothing.exposed);
}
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
  let sum = kept_(vec2f(t12.x, t0.y)) * (w12.x * w0.y)
    + kept_(vec2f(t0.x, t12.y)) * (w0.x * w12.y)
    + kept_(t12) * (w12.x * w12.y)
    + kept_(vec2f(t3.x, t12.y)) * (w3.x * w12.y)
    + kept_(vec2f(t12.x, t3.y)) * (w12.x * w3.y);
  let all = w12.x * w0.y + w0.x * w12.y + w12.x * w12.y + w3.x * w12.y + w12.x * w3.y;
  return max(sum / all, vec3f(0.0));
}

// Where what a pixel shows was in the picture before: its place there, and 1 where that is known.
fn whereWas(p: vec2i, at: vec2f, size: vec2i) -> vec3f {
  let last = size - 1;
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
  let g = 2.0 * at / vec2f(size) - 1.0;
  let far = d <= 0.0;
  let ahead = select(NEAREST_ / max(d, 1e-30), 1.0, far);
  var from_eye = vec3f(g * smoothing.wide * ahead, -ahead);
  // (What sways in the wind says how fast it goes along it, in the picture's fourth channel: where it was a frame ago. swift.wgsl.)
  let says = textureLoad(u_onceColor, clamp(nearest, vec2i(0), last), 0).a;
  // (A star's point is as fine as a pixel shows already, and shimmers: laid over its past it was dulled. Beside anything nearer it is smoothed with it.)
  if (far && ridesOf_(says)) { return vec3f(0.0); }
  let swift = select(swiftOf_(says), 0.0, far);
  if (swift != 0.0 && smoothing.later > 0.0) {
    let way = dr.u_see * vec4f(fr.u_wind.x, SLANT_, fr.u_wind.y, 0.0);
    from_eye -= vec3f(way.xy * smoothing.wide, -way.w) * (swift * smoothing.later);
  }
  var then = smoothing.turn * from_eye;
  if (!far) { then += smoothing.went; }
  let rides = !far && ridesOf_(says);
  if (rides) { then = smoothing.ridesTurn * from_eye + smoothing.ridesWent; }
  if (smoothing.mode < 2.5 && (!rides || smoothing.ridden > 0.5) && then.z < 0.0) {
    let uv = 0.5 * then.xy / (smoothing.was * -then.z) + 0.5;
    if (all(uv > vec2f(0.0)) && all(uv < vec2f(1.0))) { return vec3f(uv, 1.0); }
  }
  return vec3f(0.0);
}

// What is seen with the eye under water (`u_seaWaves.w`: how deep, m), its land drawn by its bed: each colour lost on its way, the red first, as in clear
// sea water (sea.wgsl's own numbers, and a little for what floats in it), the light gone down to what is seen first; and the water's own, lit by the day, all along.
const LOST_ = vec3f(0.34, 0.09, 0.08);
const WATER_ = vec3f(0.010, 0.062, 0.080);
fn throughWater(light: vec3f, d: f32, g: vec2f) -> vec3f {
  let under = fr.u_seaWaves.w;
  let ray = vec3f(g * smoothing.wide, -1.0);
  let long_ = length(ray);
  let rises = dot(ray, smoothing.up) / long_;
  let off = select(NEAREST_ * long_ / max(d, 1e-30), 1e6, d <= 0.0);
  let top = select(1e6, under / max(rises, 1e-6), rises > 0.0);
  let way = min(off, top);
  let day = WATER_ * levelLit_(fallsHere_());
  var x = light * exp(-LOST_ * max(0.0, under - rises * way));
  // (Flatter than 41 degrees its surface lets nothing in: it gives back the water under it. Straight up, the sky.)
  if (top < off) { x = mix(day, x, smoothstep(0.60, 0.72, rises)); }
  let by = LOST_ * max(1.0 - rises, 1e-3);
  return x * exp(-LOST_ * way) + day * exp(-LOST_ * under) * LOST_ * (1.0 - exp(-by * way)) / by;
}

// The scene's picture there, 0 to 1: its light `evened`.
fn here(p: vec2i, last: vec2i) -> vec3f {
  let c = textureLoad(u_onceColor, clamp(p, vec2i(0), last), 0).rgb;
  return evened(c);
}
// How much of a pixel nothing solid covers, its edges smoothed as the picture's are: a sun's halo in space lies behind all that is solid, a ship's frame first (the owner,
// 2026-12-30: "Star outline shows above cockpit"; `sunInEye_`, shafts.wgsl). Asked only while one is told; `was`: where it was a frame ago, as `whereWas` has it.
fn openThere_(p: vec2i, last: vec2i, was: vec3f) -> f32 {
  if (max(suns_.sun[0].halo[0].x, max(suns_.sun[1].halo[0].x, suns_.sun[2].halo[0].x)) <= 0.0) { return 1.0; }
  let own = select(1.0, 0.0, deep(p, last) > 0.0);
  if (smoothing.mode < 0.5) { return own; }
  var solid = 0.0;
  for (var k = 0; k < 9; k++) { solid += select(0.0, 1.0, deep(p + vec2i(k % 3, k / 3) - 1, last) > 0.0); }
  if (solid < 0.5 || solid > 8.5) { return own; }
  if (was.z < 0.5) { return 1.0 - solid / 9.0; }
  return mix(own, textureSampleLevel(u_before, held, was.xy, 0.0).a, KEPT_);
}
// The same where the frame is drawn at fewer points than the window has (draw/src/pictures.rs, `Size`): each frame, seen a hair aside from the last, has a point at another
// place among those of the window it stands for, and counts there as much as it is near. So the frames together have them all.
const NEAR_ = 2.3;
// The least a frame counts where its points are the farthest: what changes there is told in time.
const COUNTS_ = 0.012;
fn brought_(at: vec4f) -> vec4f {
  let size = vec2i(textureDimensions(u_onceColor));
  let last = size - 1;
  let by = vec2f(textureDimensions(u_before)) / vec2f(size);
  let q = at.xy / by;
  // (The stars stay where they are from frame to frame, no hair aside: `whereWas`.)
  let there = clamp(vec2i(q), vec2i(0), last);
  let star = deep(there, last) <= 0.0 && ridesOf_(textureLoad(u_onceColor, there, 0).a);
  let on = q + select(smoothing.aside, vec2f(0.0), star);
  let p = clamp(vec2i(floor(on)), vec2i(0), last);
  var was = vec3f(0.0);
  if (smoothing.mode > 1.5 && !star) { was = whereWas(p, q, size); }
  // (How near, by the window's points where the past has the rest; with none, by the frame's own: soft, not in squares.)
  let known = was.z > 0.5;
  let fine = select(vec2f(1.0), by, known);
  var sum = vec3f(0.0);
  var all_ = 0.0;
  var most = 0.0;
  var lo = vec3f(1e9);
  var hi = vec3f(-1e9);
  var one = vec3f(0.0);
  var two = vec3f(0.0);
  for (var k = 0; k < 9; k++) {
    let o = p + vec2i(k % 3, k / 3) - 1;
    let c = here(o, last);
    let d = (vec2f(o) + 0.5 - on) * fine;
    let w = exp(-NEAR_ * dot(d, d));
    sum += w * c;
    all_ += w;
    most = max(most, w);
    lo = min(lo, c);
    hi = max(hi, c);
    one += c;
    two += c * c;
  }
  let c = sum / all_;
  let open = openThere_(p, last, was);
  if (!known) { return vec4f(c, open); }
  // (What goes fast over the window is new at its edges in each frame: the past is held nearer to what this one shows there, and it counts more.)
  let gone = smoothstep(0.2, 3.0, length((was.xy - q / vec2f(size)) * vec2f(textureDimensions(u_before))));
  let mean = one / 9.0;
  let wide_ = mix(9.0, 1.25, gone) * sqrt(max(two / 9.0 - mean * mean, vec3f(0.0)));
  let past = clamp(before_(was.xy), max(lo, mean - wide_), min(hi, mean + wide_));
  return vec4f(mix(past, c, max((1.0 - KEPT_) * most, mix(COUNTS_, 0.05, gone))), open);
}
// A pixel with its edges smoothed, and how much of it is open sky (`openThere_`). Over several frames: this frame, seen a hair aside from the last, is laid over the picture before, read where each thing was
// then (from the eye alone: the land and the sky do not move); what the past shows that no neighbour here does is not taken, which keeps trails away. In this
// frame alone: a pixel on an edge takes some of what lies across it.
fn smoothed(at: vec4f) -> vec4f {
  if (any(textureDimensions(u_before) != textureDimensions(u_onceColor))) { return brought_(at); }
  let p = vec2i(at.xy);
  let size = vec2i(textureDimensions(u_onceColor));
  let last = size - 1;
  let c = here(p, last);
  if (smoothing.mode < 0.5) { return vec4f(c, openThere_(p, last, vec3f(0.0))); }
  let n = here(p + vec2i(0, -1), last);
  let s = here(p + vec2i(0, 1), last);
  let w = here(p + vec2i(-1, 0), last);
  let e = here(p + vec2i(1, 0), last);
  if (smoothing.mode < 1.5) {
    let open = openThere_(p, last, vec3f(0.0));
    if (deep(p, last) <= 0.0 && ridesOf_(textureLoad(u_onceColor, p, 0).a)) { return vec4f(c, open); }
    // (Where its neighbours differ enough to be an edge: across it, the two on either side; the more, the stronger it is.)
    let l = vec4f(bright(n), bright(s), bright(w), bright(e));
    let m = bright(c);
    let most = max(m, max(max(l.x, l.y), max(l.z, l.w)));
    let least = min(m, min(min(l.x, l.y), min(l.z, l.w)));
    let range = most - least;
    if (range < max(0.03, 0.125 * most)) { return vec4f(c, open); }
    let upright = abs(l.z + l.w - 2.0 * m) > abs(l.x + l.y - 2.0 * m);
    let sides = select(0.5 * (n + s), 0.5 * (w + e), upright);
    let k = 0.5 * smoothstep(0.0, 1.0, range / max(most, 1e-3));
    return vec4f(mix(c, sides, k), open);
  }
  // What the past may show here: nothing its eight neighbours and itself do not hold.
  let nw = here(p + vec2i(-1, -1), last);
  let ne = here(p + vec2i(1, -1), last);
  let sw = here(p + vec2i(-1, 1), last);
  let se = here(p + vec2i(1, 1), last);
  let lo = min(min(min(c, n), min(s, w)), min(min(e, nw), min(min(ne, sw), se)));
  let hi = max(max(max(c, n), max(s, w)), max(max(e, nw), max(max(ne, sw), se)));
  var keeps = 0.0;
  var past = c;
  let was = whereWas(p, at.xy, size);
  if (was.z > 0.5) {
    past = clamp(before_(was.xy), lo, hi);
    keeps = KEPT_;
  }
  return vec4f(mix(c, past, keeps), openThere_(p, last, was));
}
