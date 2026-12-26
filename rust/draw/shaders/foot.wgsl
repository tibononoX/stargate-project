//! uses: made/flora, noised, rings

// What a thing takes of the ground it stands in (docs/rust-plan/20-the-ground/08-what-stands-and-what-crosses.md, G14; the owner, 2026-12-24: "improve how the
// texture applied on rocks/objects takes the ground"): one rule for a stone, a trunk, dead wood, the gate, its DHD. Its ground's own colour, read under it;
// laid in the low places of the thing's own skin first (a stone's pits and cracks, a bark's furrows, what is carved), on what stands out of it last, so that
// it thins out up the thing by that skin's own grain, never along a line; a few specks of it thrown higher by the rain; a wash of it, and its dust.

// How a thing takes it: how high that climbs, m; how much of its dust lies on it; how much of it the rain throws; how wide a pixel is there, m.
struct Foot_ {
  high: f32,
  dust: f32,
  thrown: f32,
  px: f32,
}

// The ground's own colour under a place of the chart, from the coarsest of the rings kept on foot (12.5 cm a point: its ripples and its grit their mean); and how far
// that is kept there, 0 to 1: none some 80 to 170 m from the eye, or not painted yet, the one going into the other over its last ten metres.
fn groundKept_(p: vec2f) -> vec4f {
  // (From some 100 m up, none: a thing's foot is not seen from there.)
  let k: i32 = 5 - i32(rings.first.y);
  if (k < 3) {
    return vec4f(0.0);
  }
  let held_: vec4f = rings.held[k];
  let point_: f32 = rings.points[k].x;
  let in_: vec2f = min(p - held_.xy, held_.zw - p);
  let share_: f32 = clamp((min(in_.x, in_.y) - 2.0 * point_) / 10.0, 0.0, 1.0);
  if (point_ <= 0.0 || share_ <= 0.0) {
    return vec4f(0.0);
  }
  let c: vec3f = textureSampleLevel(u_ringColour, paint, ringUv(k, p), ringLayer_(k), 0.0).xyz;
  return vec4f(2.0 * c * c, share_);
}

// How much of a place is its ground, 0 to 1: `over` m over it; `low` how low it lies in its thing's own skin, 0 what stands out of it, 1 its deepest.
fn footFull_(at: vec3f, over: f32, low: f32, f: Foot_) -> f32 {
  let t: f32 = over / f.high;
  if (t > 1.7) {
    return 0.0;
  }
  // (Grains and specks some 3 cm apart: their mean, next to nothing, once a pixel is too wide for them.)
  let fine: f32 = 1.0 - smoothstep(0.004, 0.012, f.px);
  var grain: f32 = 0.0;
  var thrown: f32 = 0.0;
  if (fine > 0.0) {
    grain = 0.5 * fine * (footAt(at, 24.0) - 0.5);
    thrown = 0.6 * f.thrown * fine * smoothstep(0.76, 0.84, footAt(at, 31.0)) * (1.0 - smoothstep(0.5, 1.7, t));
  }
  // (How full its low places are: over their brim at its base, their very bottom alone at the top; a little uneven, at three sizes. By broad lobes more than
  // by its own skin, a stone was in flat patches with sharp edges, as if camouflaged.)
  let full: f32 = 1.12 - 1.4 * t + 0.35 * (footAt(at, 1.1 / f.high) - 0.5) + 0.35 * (footAt(at, 4.7 / f.high) - 0.5) + grain;
  let soft: f32 = 0.26 + min(1.5 * f.px / f.high, 0.6);
  let lies: f32 = smoothstep(-soft, soft, full - (1.0 - low));
  return max(lies, thrown);
}

// A thing's colour `c` with its ground's, `ground`, on it, where it faces up by `up`; and how much of it is that ground.
fn footed_(c: vec3f, ground: vec3f, at: vec3f, over: f32, low: f32, up: f32, f: Foot_) -> vec4f {
  let k: f32 = footFull_(at, over, low, f);
  // (What the rain left of it on what stands out: a wash of its hue, no darker and no lighter.)
  let hue: vec3f = min(ground / max(dot(ground, vec3f(0.3, 0.55, 0.15)), 0.02), vec3f(1.6));
  var d: vec3f = c * mix(vec3f(1.0), hue, 0.22 * (1.0 - smoothstep(0.0, 2.2, over / f.high)));
  // (Its dust, on what faces the sky, a little more in its low places: much more, it lay on small stones in flat pieces with sharp edges.)
  d = mix(d, ground, f.dust * smoothstep(0.2, 0.95, up) * (0.24 + 0.16 * low));
  if (k <= 0.0) {
    return vec4f(d, 0.0);
  }
  // (Uneven as it is, darker down in what holds it. Never much darker than what it lies on, which shows through so thin a coat: a dark wood's soil was black
  // blots on a pale gate, black paint on a mound in the shade.)
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  let coat: f32 = clamp(0.8 * dot(c, grey) / max(dot(ground, grey), 0.01), 1.0, 2.4);
  let soil: vec3f = coat * ground * (0.74 + 0.3 * footAt(at, 9.0)) * (1.0 - 0.14 * low);
  // (Thinner as it climbs, what it lies on seen through it.)
  let lies: f32 = k * (0.94 - 0.5 * smoothstep(0.1, 1.1, over / f.high));
  return vec4f(mix(d, soil, lies), lies);
}

// A mound's own earth, dug or torn up from under the very ground it stands on: that ground's colour, a little of its own in it, and nearly as light. Its
// world's alone, it was a dark red heap on a brown slope (World 53, 2026-12-24); half way there and as dark as it was, a dark brown one on orange earth (27).
fn earthOf_(c: vec3f, ground: vec3f) -> vec3f {
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  let light: f32 = dot(c, grey) / max(dot(ground, grey), 0.02);
  return mix(c, ground * mix(light, 1.0, 0.65), 0.78);
}

// How low a place lies in a bark or a wood whose own colour is `mean`: its furrows are its dark.
fn barkLow_(c: vec3f, mean: vec3f) -> f32 {
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  return clamp(0.4 + 2.2 * (1.0 - dot(c, grey) / max(dot(mean, grey), 0.004)), 0.0, 1.0);
}

// What the years laid on the gate and its DHD, `foot` their ground's colour and how high it is, `years` how much of a moss (worn.wgsl's), of lichens, of a desert's dark
// skin they bear there. (hollow: how shut in a place of it is, 0 open to the sky, 1 deep in a groove, a glyph, a corner: what the
// wind and rain leave there stays.)
fn yearsOn_(c_in: vec3f, at: vec3f, up: f32, high: f32, hollow: f32, foot: vec4f, years: vec3f) -> vec3f {
  var c = c_in;
  let low: f32 = 1.0 - smoothstep(0.0, 3.0 * high, at.y - foot.w);
  let patches: f32 = roundAt_(at, 1.7);
  // Grime in its corners, at the feet of its walls: anywhere, thick low down, faint and broken higher.
  let grime: f32 = hollow * mix(0.35 * smoothstep(0.35, 0.65, roundAt_(at, 4.0)), 1.0, low);
  c = mix(c, foot.xyz * (0.5 + 0.2 * roundAt_(at, 7.0)), 0.35 * grime);
  // A desert's dark skin, on what faces the sky.
  c *= 1.0 - 0.2 * years.z * smoothstep(-0.2, 0.6, up) * (0.5 + 0.5 * patches);
  // Dust and soil settled on what faces up, more low down.
  c = mix(c, foot.xyz * (0.85 + 0.3 * roundAt_(at, 8.0)), 0.3 * smoothstep(0.5, 0.95, up) * (0.4 + 0.6 * hollow) * (0.2 + 0.8 * low));
  // Lichens: round crusts, pale, a few rust yellow, sparse, a few more low down.
  // (On its open faces, where the light is: not down in its hollows.)
  let crust: f32 = years.y * (1.0 - hollow) * smoothstep(0.76, 0.8, (0.8 * roundAt_(at, 14.0) + 0.2 * roundAt_(at, 90.0)) + 0.06 * low + 0.06 * (patches - 0.5));
  c = mix(c, mix(vec3f(0.63, 0.66, 0.56), vec3f(0.66, 0.5, 0.24), step(0.7, roundAt_(at, 3.3))) * (0.6 + 0.3 * patches), 0.6 * crust);
  return c;
}

// The gate and its DHD with all that, `out_` the way out of them there, in the world: their years on them, then their ground, its colour as it lies before
// each place of them; darker where they meet it.
// (Their moss is worn.wgsl's alone, all over them; under it their soil climbs less: the owner, 2026-12-26: "the old way of weathering the gate overlaps with
// the new … the bottom part is too strong".)
fn standsIn_(c: vec3f, at: vec3f, out_: vec3f, high_: f32, hollow: f32, px: f32, foot: vec4f, years: vec3f) -> vec3f {
  let high: f32 = high_ * (1.0 - 0.5 * min(1.0, 1.4 * years.x));
  let over: f32 = at.y - foot.w;
  let up: f32 = out_.y;
  var its: vec4f = foot;
  if (over < 2.2 * high) {
    // (Half a metre out from it, the way it faces: right under it that picture has its own shade on it (made/bulges gateBy_), and its foot came out black.)
    let kept: vec4f = groundKept_(at.xz + 0.5 * out_.xz / max(length(out_.xz), 0.3));
    its = vec4f(mix(foot.xyz, kept.xyz, kept.w * (1.0 - smoothstep(1.2 * high, 2.2 * high, over))), foot.w);
  }
  let aged_: vec3f = yearsOn_(c, at, up, high, hollow, its, years);
  return footed_(aged_, its.xyz, at, over, 0.45 + 0.55 * hollow, up, Foot_(high, 0.0, 1.0, px)).xyz * (1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.06, over)));
}
