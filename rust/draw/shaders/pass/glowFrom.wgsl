//! uses: bound, shafts, squeeze, smoothing, suns_told, made/blocks

// What is scattered in the eye round what is brighter than the screen can show (draw/src/glow.rs), its first picture, a quarter as wide: of each pixel's light, what the
// screen gives none of. (What a screen does show, the player's own eye scatters.) x less the eye's curve of it, 1 - e^-x, near enough: x * x / (2 + x).
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;

// Not of the suns: their glare has all their light already, worked out from what they are (`sunInEye_`). None within a degree of one while it is up, whether or not its
// glare is laid (as high as the air's bending lifts it).
fn leftBy_(k: i32, d: vec3f, wide: f32) -> f32 {
  let way = suns_.sun[k].seen.xyz;
  let beside = smoothstep(0.010, 0.016, acos(clamp(dot(d, way), -1.0, 1.0)) - wide);
  // (One hidden leaves out nothing: before a sun risen from behind a planet, the bright air over it had a dark gap in its glow.)
  return mix(1.0, beside, smoothstep(0.0, 0.02, suns_.sun[k].seen.w));
}
// How much of what glows there is glowed; and how much of it is but held (`SLIVER_`): beside a sun of which but a part is over the world's edge. Its glare is small yet, and
// left out with it, the bright rim it comes over had a dark gap in its own glow.
fn besideSuns_(uv: vec2f) -> vec2f {
  if (shafts.glare.w < 0.5 && fr.u_sunway.y < -0.02) { return vec2f(1.0, 0.0); }
  let d = normalize(fr.u_way * vec3f(uv * 2.0 - 1.0, 1.0));
  let one = leftBy_(0, d, fr.u_seen.x);
  var left = one;
  var with_ = mix(one, 1.0, suns_.sun[0].askew_rest.w);
  for (var i = 0; i < min(fr.u_sunCount, 2); i++) {
    let other = leftBy_(i + 1, d, fr.u_suns[i].w);
    left *= other;
    with_ *= mix(other, 1.0, suns_.sun[i + 1].askew_rest.w);
  }
  return vec2f(left, with_ - left);
}
// So many times as bright as it is there on the whole, and between these, times the eye's white: a rim all as bright glows whole, the sliver of a sun, a thousand times that,
// hardly (a small box of light stood under it).
const SLIVER_ = vec3f(6.0, 4.0, 400.0);
// A point alone, a star or a planet a few pixels wide and thousands of times the eye's white, glows as one so many times white: with all its own, the picture's points showed as
// a small square of light round it. What is as bright all round it, a moon, a lamp close by, glows whole.
const POINT_ = 12.0;

// `x`, held to so much, its colour kept.
fn heldTo_(x: vec3f, most: f32) -> vec3f { return x * min(1.0, most / max(1e-6, max(x.x, max(x.y, x.z)))); }

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2i(textureDimensions(u_smoothed));
  let first = 4 * vec2i(at.xy);
  let beyond = any(first >= size);
  let uv = (vec2f(min(first, size - 1)) + 2.0) / vec2f(size);
  var all: array<vec3f, 16>;
  var light = vec3f(0.0);
  var stops = 0.0;
  for (var k = 0; k < 16; k++) {
    let p = min(first + vec2i(k & 3, k >> 2u), size - 1);
    var x = unevened(textureLoad(u_smoothed, p, 0).rgb);
    if (fr.u_seaWaves.w > 0.0) { x = throughWater(x, deepAt_((vec2f(p) + 0.5) / vec2f(size)), 2.0 * (vec2f(p) + 0.5) / vec2f(size) - 1.0); }
    all[k] = x;
    light += x / 16.0;
    stops += stops_(x) / 16.0;
  }
  // (Beside the glow's colours, how bright it is there: what the squeeze goes by, here as the last frame left it. What is squeezed glows as it is shown.)
  if (beyond) { return vec4f(0.0, 0.0, 0.0, stops); }
  let squeezed = squeeze_(light, uv);
  let beside = besideSuns_(uv);
  // (By what is farther round too, seven pixels off: a small lamp that filled one of these points whole shone there with all it has, a thousand whites, and those beside it held
  // to twelve: a square of light on one of the jumper's engines and none on the next; the owner, 2026-12-30.)
  var beyond_ = 0.0;
  for (var k = 0; k < 8; k++) {
    let way = 0.7853982 * (f32(k) + 0.5);
    let p = clamp(vec2i(round(vec2f(first) + 1.5 + 7.0 * vec2f(cos(way), sin(way)))), vec2i(0), size - 1);
    beyond_ += stops_(unevened(textureLoad(u_smoothed, p, 0).rgb)) / 8.0;
  }
  let around = SLIVER_.x * exp2(min(stops, beyond_));
  let sliver = clamp(around, SLIVER_.y, SLIVER_.z);
  var sum = vec3f(0.0);
  for (var k = 0; k < 16; k++) {
    let x = heldTo_(squeezed * all[k], max(POINT_, around));
    sum += beside.x * x * x / (2.0 + x);
    if (beside.y > 0.0) {
      let y = heldTo_(x, sliver);
      sum += beside.y * y * y / (2.0 + y);
    }
  }
  return vec4f(sum / 16.0, stops);
}
