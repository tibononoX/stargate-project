//! uses: things

// The soft noise of `noised.wgsl` (`roundNoise_`) read from a block where it was worked out once (forms::soft), for the finer sizes of what lies on metal (2027-01-01: worked out a pixel, it cost the Tel'tak's
// wear 0.5 to 0.9 ms more, the windshield's, the DHD's and the gate's 0.2 to 0.4). It comes back every sixteen cells: never for the widest blots, and a size pushed out of its place by the one before,
// or read on a slant, or the eye finds the same blot again.
@group(3) @binding(172) var u_soft: texture_3d<f32>;
// How it slopes (xyz), how high it is, 0 to 1 about a half (w). `px`: how wide a pixel is, in its cells. (Its smaller blocks a size late: taken as soon as a pixel spans two numbers, its grain was softer
// than what was worked out; who reads it fades it to its mean by itself.)
fn softNoise_(p: vec3f, px: f32) -> vec4f {
  let t: vec4f = textureSampleLevel(u_soft, grained, p / 16.0, log2(max(3.0 * px, 1.0)));
  return vec4f(4.0 * (t.xyz - 128.0 / 255.0), t.w);
}
