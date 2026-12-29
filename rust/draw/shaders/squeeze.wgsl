//! uses: bound, shafts

// The range of light squeezed (docs/rust-plan/15-the-new-light/10-the-range-of-light.md; the owner, 2026-12-29: "Can't we "clamp" is so that the brightest isn't as far
// to the darkest?"): a broad part of the view far brighter than the eye is set for, the land in the day from a dark cabin, is brought down toward the rest, all of it by
// as much, so that what is seen in it stays as plain and as coloured as it was. Nothing dark is lifted, and nothing small is touched: a lamp, a chevron, a glint, a sun.
// By how bright what is alike round a pixel is: across an edge nothing is taken, or there was a halo along it.
// The logarithm (of two) of the light, the mean of so many pixels: the glow's pictures keep it beside their colours (glow.rs), from an eighth of the window on.
@group(3) @binding(151) var u_broad: texture_2d<f32>;

// From how bright it is squeezed, the eye's units (1: what it sees near white); how many stops past that a broad part of the view is told, however bright; how sharply it
// comes to them: what is but a little past, the open gate or a dome close by, stays as it was.
const SQUEEZED_FROM_ = 1.2;
const STOPS_KEPT_ = 0.65;
const SHARPLY_ = 4.0;
// How far round it looks, a share of the window's height; how many places; how far from its own light one still is of the same part, stops.
const ROUND_IT_ = 0.07;
const PLACES_ = 12;
const ALIKE_ = 1.2;

fn stops_(x: vec3f) -> f32 { return log2(clamp(dot(x, vec3f(0.2126, 0.7152, 0.0722)), 1e-4, 4096.0)); }

// By how much the light `x` there is told: 1 where nothing is squeezed.
fn squeeze_(x: vec3f, uv: vec2f) -> f32 {
  let from_ = log2(SQUEEZED_FROM_);
  let own = stops_(x);
  // (What is a stop under it is not part of what is squeezed, whatever is beside it.)
  if (shafts.squeeze <= 0.0 || own < from_ - 1.0) { return 1.0; }
  let size = vec2f(textureDimensions(u_broad));
  let wide = vec2f(ROUND_IT_ * size.y / size.x, ROUND_IT_);
  var sum = 0.0;
  var all = 0.0;
  for (var k = 0; k < PLACES_; k++) {
    let r = sqrt((f32(k) + 0.5) / f32(PLACES_));
    let a = 2.3999632 * f32(k);
    let its = textureSampleLevel(u_broad, held, uv + wide * r * vec2f(cos(a), sin(a)), select(0.0, 1.0, k > 5)).a;
    let off = (its - own) / ALIKE_;
    let by = exp(-0.5 * off * off);
    sum += by * its;
    all += by;
  }
  let past = max(sum / max(all, 1e-4) - from_, 0.0);
  let broad = smoothstep(0.08, 0.3, all / f32(PLACES_)) * smoothstep(from_ - 1.0, from_, own);
  let kept = past * pow(1.0 + pow(past / STOPS_KEPT_, SHARPLY_), -1.0 / SHARPLY_);
  return exp2(-shafts.squeeze * broad * (past - kept));
}
