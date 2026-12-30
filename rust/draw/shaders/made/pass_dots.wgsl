// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, dots, falls/leaves, glowed, made/crowns, made/dots, made/flora, made/globe, snowed

fn main_() {
  let its: u32 = v_its.x;
  // (It takes its picture's place, or its model's, some ten to fifty pixels wide: other pixels each frame, as theirs. Where trees end it is one or two:
  // the same ones, or it would flicker.)
  let shown_: vec2f = vec2f(0.0, f32((its >> 23u) & 255u) / 255.0);
  let fine_: f32 = fwidth(v_on.x);
  if (!select(shownBy(shown_), shownNow(shown_), fine_ < 1.0 / 6.0)) {
    discard;
  }
  let lies: vec2f = unpack2x16snorm(v_its.y);
  let p: vec2f = vec2f(2.0 * v_on.x - 1.0, 1.0 - 2.0 * v_on.y);
  let f: vec2f = vec2f(p.x * lies.y - p.y * lies.x, dot(p, lies));
  if (max(abs(f.x), abs(f.y)) > 0.995) {
    discard;
  }
  let cell: vec2f = vec2f(f32(its & 15u), f32((its >> 4u) & 15u));
  var at: vec3f = vec3f((cell + 0.5 + 0.5 * f) / 12.0, f32((its >> 8u) & 255u));
  let grouped: bool = (v_group.x & 1u) > 0u;
  if (grouped) {
    let gi: u32 = its & 65535u;
    let tile: u32 = gi % 36u;
    at = vec3f((vec2f(f32(tile % 6u), f32(tile / 6u)) + 0.5 + 0.5 * f) / 6.0, f32(dts.u_groupPage + i32(gi / 36u)));
  }
  let small: f32 = f32((its >> 16u) & 127u) / 25.4;
  let c: vec4f = look_u_farColours(at, small);
  if (c.w < dts.u_cut) {
    discard;
  }
  var s: vec4f = look_u_farSurfaces(at, small) / c.w;
  let xy: vec2f = s.xy * 2.0 - 1.0;
  let z: f32 = sqrt(max(0.0, 1.0 - dot(xy, xy)));
  let to: vec2f = unpack2x16snorm(v_its.z);
  let sun: vec3f = vec3f(to, sqrt(max(0.0, 1.0 - dot(to, to))) * select(1.0, -1.0, (its >> 31u) > 0u));
  // (As glTrees.ts impostorAt has it: leaf or wood, how much light is left in the crown; then as canopy.ts litBy has its light.)
  let leaf: bool = s.w > 0.3;
  // (Its year on its leaves as its impostor has it: so many of its leaves' pixels gone, so many flowers, so many fruit, by where they are in it. A group's
  // pixel its own kind's, told by its picture at its full size.)
  var year_: i32 = i32((v_light.w >> 16u) & 255u);
  var leaves_: f32 = f32(v_light.w >> 24u) / 255.0;
  var leafC: vec3f = from30(v_its.w);
  if (grouped) {
    let k1: i32 = i32(fetch_u_farSurfaces(vec3i(vec2i(clamp(at.xy, vec2f(0.0), vec2f(0.9999)) * 384.0), i32(at.z)), 0).z * 255.0 + 0.5) - 1;
    if (k1 >= 0) {
      let south_: i32 = i32((v_group.x >> 3u) & 1u);
      let lk: vec4f = fa.u_looks[k1 * 2 + south_];
      leaves_ = lk.w;
      year_ = k1 * 2 + south_;
      leafC = lk.xyz;
    }
    s.z = 0.5;
  }
  let k_: f32 = fract(sin(dot(floor((f * 0.5 + 0.5) * 16.0), vec2f(12.9898, 78.233)) + f32((its >> 8u) & 255u) * 7.13) * 43758.5453);
  var t1_: i32;
  if (leaf) {
    t1_ = yearPixel(year_, k_, leaves_);
  } else {
    t1_ = 0;
  }
  let is_: i32 = t1_;
  if (is_ < 0) {
    discard;
  }
  let ao: f32 = select(stemLeft(leaves_), clamp((s.w - 0.25) / 0.75, 0.0, 1.0), leaf);
  let facing: f32 = dot(vec3f(xy, z), sun);
  let d: f32 = litFacing(facing, select(0.0, 1.0, leaf));
  var t2_: f32;
  if (grouped) {
    t2_ = f32((v_group.x >> 1u) & 3u) / 3.0;
  } else {
    t2_ = wayOf(-1.0 + 2.0 * cell / 11.0).y;
  }
  let high: f32 = t2_;
  let flat_: f32 = sqrt(max(0.0, 1.0 - high * high));
  let up: f32 = xy.y * flat_ + z * high;
  // (The sun on it over its neighbours' shade: how high in its ball this is.)
  let line_: f32 = f32(v_light.w & 255u) / 255.0;
  let lit: f32 = select(smoothstep(-0.15, 0.15, f.y * flat_ + (2.0 * s.z - 1.0) * high - (line_ * 2.5 - 1.5)), line_, grouped);
  let always: f32 = f32((v_light.w >> 8u) & 255u) / 127.5;
  // (What it reflects, over its crown's on the whole, lit as the eye sees it on that (its vertex shader): docs/real-sky-plan/05 phase 2; the air's own light
  // with it before the screen's encoding, as the land's: phase 6.)
  var t3_: vec3f;
  if (leaf) {
    t3_ = yearMean(year_, c.xyz / c.w * leafC, leaves_);
  } else {
    t3_ = c.xyz / c.w;
  }
  // (Its snow, as its model's, its clumps finer than a pixel.)
  let own_: vec3f = mix(t3_, snowOver_(), snowLies_(f32((v_group.x >> 8u) & 255u) / 255.0, up, vec3f(0.0), 1.0));
  if (fa.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), c.w);
    return;
  }
  let col: vec3f = reflects(own_) * v_tone * (from30(v_light.x) * mix(0.5, 1.0, ao) * (1.0 + 0.16 * (up - 0.5)) + from30(v_light.y) * lit * (always + d * mix(0.75, 1.0, ao)));
  var r_: vec3f = col + from30(v_light.z);
  var rods_: f32 = v_rods;
  // (What it glows by night, its lights apart as its picture from nearer has them, a spray a fortieth of its width; each as the eye sees so much light, its colour with it.)
  let part_: f32 = f32((v_group.x >> 16u) & 255u) / 255.0;
  if (part_ > 0.0) {
    let hue_: vec3f = fa.u_glows[(v_light.w >> 16u) & 255u].xyz;
    let lights_: vec3f = hue_ * (part_ * dot(from30(v_light.z), vec3f(0.2126, 0.7152, 0.0722)) / max(dot(hue_, vec3f(0.2126, 0.7152, 0.0722)), 1e-9));
    r_ = max(r_ + lights_ * (glowAfar_(vec3f(v_on, 0.0125), f32(v_group.x >> 24u), 0.025, 0.7 * fine_) - 1.0), vec3f(0.0));
    let cd_: f32 = dot(r_, vec3f(0.2126, 0.7152, 0.0722)) * bitcast<f32>(v_group.y) * fr.u_adapted.y;
    rods_ = 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd_, 1e-9)) * 0.4342945));
  }
  // (Its light itself: the curve's share at its crown's mean, by which its light is held to four, undone.)
  o = vec4f(dithered(mix(r_, dot(r_, vec3f(0.02, 0.55, 0.43)) * vec3f(0.75, 1.02, 1.55), rods_) * bitcast<f32>(v_group.y)), c.w);
}

var<private> o: vec4f;
