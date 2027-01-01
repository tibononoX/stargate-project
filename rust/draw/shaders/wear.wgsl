//! uses: noised, soft

// What a place lays on what stands there: a green film, moss, dust or sand, rime, snow. One paint for the gate and its DHD (worn.wgsl) and for the ships (ship_worn.wgsl).
struct Lies_ {
  // The green as it stays on the metal; how much of a green film there is anywhere on it.
  film: vec4f,
  // The moss's colour, how much of that.
  moss: vec4f,
  // The dust's, or the sand's.
  dust: vec4f,
  // How much snow lies, how much rime.
  cold: vec4f,
}

// A place's colour with all that; how much of it is covered, 0 to 1 (what is covered is dull, its cast grain filled); how what lies there slopes, in `at`'s frame.
struct Wears_ {
  colour: vec3f,
  over: f32,
  slope: vec3f,
}

// What is there to be seen from close by alone (the owner, 2026-12-30: "improve the weathering/dirt/moss etc resolution when up close [...] lacks a bit of details/depth"): moss is cushions of
// shoots, dust is lumps of grains, snow is crystals: round things side by side, no two as wide, the gaps between them dark. How high at a place, 0 to 1; how that slopes; whose it is.
struct Clump_ {
  high: f32,
  slope: vec3f,
  own: f32,
}
// (The middle of each at most 0.3 out of its cell's, none wider than 0.7: none is ever cut by the edge of what is looked at.)
fn clumpsOf_(p: vec3f) -> Clump_ {
  let base: vec3f = floor(p - 0.5);
  var high: f32 = 0.0;
  var off: vec3f = vec3f(0.0);
  var steep: f32 = 0.0;
  var own: f32 = 0.0;
  let to: vec3f = p - base - 0.5;
  for (var k: i32 = 0; k < 2; k++) {
    // (Four side by side.)
    let r: FourWays_ = fourWays_(vec3i(base) + vec3i(0, 0, k));
    let x: vec4f = to.x - vec4f(0.0, 1.0, 0.0, 1.0) - 0.3 * r.x;
    let y: vec4f = to.y - vec4f(0.0, 0.0, 1.0, 1.0) - 0.3 * r.y;
    let z: vec4f = to.z - f32(k) - 0.3 * r.z;
    let each_: vec4f = fract(4.7 * r.x + 2.9 * r.y + 8.0);
    let wide: vec4f = 0.42 + 0.27 * each_;
    let tall: vec4f = 0.55 + 0.45 * fract(9.1 * r.z + 10.0);
    let slant: vec4f = tall / (wide * wide);
    let highs: vec4f = tall - slant * (x * x + y * y + z * z);
    let two: vec2f = max(highs.xy, highs.zw);
    let most: f32 = max(two.x, two.y);
    if (most > high) {
      // (Whose it is, the first of the four that is as high.)
      var is_: vec4f = vec4f(0.0, 0.0, 0.0, 1.0);
      if (highs.x >= most) {
        is_ = vec4f(1.0, 0.0, 0.0, 0.0);
      } else if (highs.y >= most) {
        is_ = vec4f(0.0, 1.0, 0.0, 0.0);
      } else if (highs.z >= most) {
        is_ = vec4f(0.0, 0.0, 1.0, 0.0);
      }
      high = most;
      off = vec3f(dot(x, is_), dot(y, is_), dot(z, is_));
      steep = dot(slant, is_);
      own = dot(each_, is_);
    }
  }
  return Clump_(high, -2.0 * steep * off, own);
}
// Lumps some 11 mm wide, on each its own some 3 mm wide; from farther than they can be told, neither high nor low. `push`: what bends their rows; `look`: how far along the face the eye goes
// for each metre it goes in: what is low between the lumps is seen past them, so that they stand out as one goes by.
fn closeUp_(at: vec3f, push: vec3f, look: vec3f, px: f32) -> Clump_ {
  let mean_: Clump_ = Clump_(0.45, vec3f(0.0), 0.5);
  if (px >= 0.005) {
    return mean_;
  }
  // (The cushions run into each other: their gaps black, they were a field of pebbles.)
  let a: Clump_ = clumpsOf_(noiseTurned_(at) * 90.0 + 1.6 * push);
  var high: f32 = 0.29 + 0.36 * a.high;
  var slope: vec3f = 0.12 * noiseBack_(a.slope);
  let near_: f32 = smoothstep(0.0018, 0.0008, px);
  if (near_ > 0.0) {
    let p: vec3f = noiseTurned_(noiseTurned_(at - look * 0.006 * (1.0 - a.high)));
    let b: Clump_ = clumpsOf_(p * 330.0 + 1.4 * a.slope);
    high += 0.62 * near_ * (b.high - 0.42);
    slope += 0.22 * near_ * noiseBack_(noiseBack_(b.slope));
  }
  let far: f32 = smoothstep(0.0018, 0.005, px);
  return Clump_(mix(high, mean_.high, far), slope * (1.0 - far), mix(a.own, mean_.own, far));
}

// The noise it all lies by.
// (The owner, 2026-12-29: "moss is too even spread, we shouldn't see patterns", first of the ships, then "the case for the gate and DHD too": seven sizes of one noise, each pushed out of its place by
// how the one before slopes, and rough here where it is smooth there, so that no size of blot comes back over and over; and each thing lies where it would, much of the metal left with little.)
struct WearGrains_ {
  // The noise at 3 m, 1 m, 35 cm, 10 cm; at 3 cm, 1 cm, 3 mm: each 0 to 1 about a half.
  big: vec4f,
  small: vec3f,
  // All of it, about nought; how its four finest slope.
  lies: f32,
  slope: vec3f,
  // What ran down its walls, 0 to 1.
  runs: f32,
  // Where that is, for `closeHere_`: its place, where the look goes, how wide a pixel is, m.
  at_: vec3f,
  look: vec3f,
  px: f32,
}
// What is there from close by, worked out once, by the first that asks: most of a hull is bare of all that shows it.
var<private> wearClose_: Clump_;
var<private> wearSeen_: bool = false;
fn closeHere_(g: WearGrains_) -> Clump_ {
  if (!wearSeen_) {
    wearClose_ = closeUp_(g.at_, g.slope, g.look, g.px);
    wearSeen_ = true;
  }
  return wearClose_;
}
fn wearSpread_(w: vec4f) -> vec4f {
  return clamp(0.5 + 1.8 * (w - 0.5), vec4f(0.0), vec4f(1.0));
}
// `look`: closeUp_'s; `runs_`: whether water runs down it, in a frame that stands upright.
fn wearGrains_(at: vec3f, look: vec3f, px: f32, runs_: bool) -> WearGrains_ {
  let mean_: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  let p0: vec3f = noiseTurned_(at);
  let p1: vec3f = noiseTurned_(p0);
  let p2: vec3f = noiseTurned_(p1);
  let p3: vec3f = noiseTurned_(p2);
  let a: vec4f = roundNoise_(p0 * 0.31);
  let b: vec4f = roundNoise_(p1 * 0.93 + 0.7 * a.xyz);
  let c: vec4f = roundNoise_(p2 * 2.9 + 0.65 * b.xyz);
  var d: vec4f = mean_;
  var e: vec4f = mean_;
  var f: vec4f = mean_;
  var g: vec4f = mean_;
  if (px < 0.07) {
    d = mix(roundNoise_(p3 * 9.7 + 0.65 * c.xyz), mean_, smoothstep(0.03, 0.07, px));
  }
  if (px < 0.022) {
    let p4: vec3f = noiseTurned_(p3);
    e = mix(softNoise_(p4 * 31.0 + 0.6 * d.xyz, 31.0 * px), mean_, smoothstep(0.009, 0.022, px));
    if (px < 0.007) {
      let p5: vec3f = noiseTurned_(p4);
      f = mix(softNoise_(p5 * 104.0 + 0.55 * e.xyz, 104.0 * px), mean_, smoothstep(0.003, 0.007, px));
      if (px < 0.0024) {
        let p6: vec3f = noiseTurned_(p5);
        g = softNoise_(p6 * 340.0 + 0.5 * f.xyz, 340.0 * px);
        if (px < 0.0009) {
          g = mix(g, 0.45 * g + 0.55 * softNoise_(p6.yzx * 930.0 + 5.0, 930.0 * px).zxyw, smoothstep(0.0009, 0.0004, px));
        }
        g = mix(g, mean_, smoothstep(0.0009, 0.0024, px));
      }
    }
  }
  let big: vec4f = wearSpread_(vec4f(a.w, b.w, c.w, d.w));
  let small: vec3f = wearSpread_(vec4f(e.w, f.w, g.w, 0.5)).xyz;
  let lies: f32 = 0.36 * (big.x - 0.5) + 0.32 * (big.y - 0.5) + (0.35 + 1.4 * big.y) * (0.2 * (big.z - 0.5) + 0.14 * (big.w - 0.5))
    + (0.3 + 1.5 * big.z) * (0.11 * (small.x - 0.5) + 0.07 * (small.y - 0.5) + 0.03 * (small.z - 0.5));
  // (Each slope back the way its noise was turned.)
  let slope: vec3f = noiseBack_(noiseBack_(noiseBack_(noiseBack_(0.3 * d.xyz + noiseBack_(0.4 * e.xyz + noiseBack_(0.3 * f.xyz + noiseBack_(0.2 * g.xyz)))))));
  // (Water runs down it here and there alone, a wide run and thin ones in it, wavering as the hull leads it.)
  var runs: f32 = 0.0;
  if (runs_) {
    let q: vec3f = at + 0.06 * c.xyz;
    // (Each noise only where the one before leaves something of it.)
    runs = smoothstep(0.42, 0.72, 0.55 * big.y + 0.45 * big.z);
    if (runs > 0.0) {
      runs *= smoothstep(0.47, 0.72, roundNoise_(vec3f(3.7 * q.x + 1.3 * q.z, 0.29 * q.y, 3.7 * q.z - 1.3 * q.x)).w);
    }
    if (runs > 0.0) {
      let thin: f32 = mix(softNoise_(vec3f(13.1 * q.x - 4.3 * q.z, 0.71 * q.y + 3.0, 13.1 * q.z + 4.3 * q.x), 13.8 * px).w, 0.5, smoothstep(0.02, 0.05, px));
      runs *= clamp(0.5 + 2.6 * (thin - 0.5), 0.0, 1.0);
    }
  }
  wearSeen_ = false;
  return WearGrains_(big, small, lies, slope, runs, at, look, px);
}
// What a place of the metal is to what lies on it: how far it faces the sky, and the side of it they come on, each -1 to 1; how shut in it is; how low; how much of it all it takes, 1 bare metal, less
// what is to be read; how sharp an edge is there: its own grains wide, a pixel from afar.
struct WearAt_ {
  up: f32,
  side: f32,
  hollow: f32,
  low: f32,
  takes: f32,
  soft: f32,
}
fn wearSoft_(px: f32) -> f32 { return 0.035 + min(4.0 * px, 0.14); }
// The side they come on: each gate's and each ship's own.
fn wearSide_(own: f32) -> vec3f { return vec3f(cos(2.4 * own), 0.0, sin(2.4 * own)); }

// A green film and moss on it. `keeps`: how ready a place is for them; `green`: how much of the film there is there.
fn wearGreen_(was: Wears_, l: Lies_, g: WearGrains_, p: WearAt_, keeps: f32, green: f32) -> Wears_ {
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  var d: vec3f = was.colour;
  // A thin film that keeps the metal's own light and dark, thicker in what is shut in and where water runs.
  let there: f32 = keeps + 0.9 * g.lies + 0.34 * g.runs * (1.0 - abs(p.up)) - mix(0.5, 0.05, green);
  let stain: f32 = min(1.0, 4.0 * green) * smoothstep(-0.2, 0.5, there) * p.takes;
  let light: f32 = dot(d, grey) / max(dot(l.film.xyz, grey), 0.02);
  d = mix(d, l.film.xyz * mix(light * 0.92, 0.9, 0.3) * (0.6 + 0.24 * g.small.x + 0.3 * g.small.y + 0.24 * g.small.z), 0.7 * stain);
  // Its moss, in colonies: from what holds it out over the hull the more of it there is; pale and thin at their edge, dark and thick within, here and there a brown one; the metal damp round them.
  // (Cushion by cushion: at its edge the high ones are there, bare metal between them, in their shade.)
  var much: f32 = keeps + 1.15 * g.lies - mix(0.95, 0.3, l.moss.w);
  // (No cushion lifts it by more than 0.12, and under -0.16 nothing of it is left: there is only the film.)
  if (l.moss.w <= 0.0 || much < -0.28) {
    return Wears_(d, max(was.over, 0.5 * stain), was.slope);
  }
  let close: Clump_ = closeHere_(g);
  much += 0.2 * (close.high - 0.45);
  let is_: f32 = min(1.0, 8.0 * l.moss.w) * smoothstep(-0.6 * p.soft, 0.6 * p.soft, much) * p.takes;
  let thick: f32 = smoothstep(0.0, 0.34, much);
  let tall: f32 = 0.28 * thick + 0.3 * g.big.w + 0.3 * g.small.x + 0.26 * g.small.y;
  d *= 1.0 - 0.3 * min(1.0, 8.0 * l.moss.w) * p.takes * (0.7 * smoothstep(-0.16, 0.0, much) + 0.8 * smoothstep(-0.05, 0.0, much));
  var cushion: vec3f = l.moss.xyz * mix(vec3f(1.24, 1.12, 0.74), vec3f(0.74, 0.86, 0.78), thick);
  cushion = mix(cushion, vec3f(0.31, 0.25, 0.13), 0.6 * smoothstep(0.66, 0.95, g.big.z) * (1.0 - 0.7 * thick));
  // (Dark between its shoots, their tips paler.)
  cushion *= (0.37 + 1.4 * close.high) * mix(vec3f(1.0), vec3f(1.14, 1.08, 0.78), smoothstep(0.55, 1.0, close.high)) * (0.88 + 0.24 * close.own);
  d = mix(d, cushion * (0.42 + 0.86 * tall + 0.4 * (g.small.z - 0.5)), 0.96 * is_);
  return Wears_(d, max(was.over, max(0.5 * stain, is_)), was.slope + is_ * (0.55 * g.slope + 0.6 * close.slope));
}
// Dust or sand on it: a veil, never an edge: low down, on what is flat, deep in its seams, in runs under what holds it; blown off the side the wind came from.
// `flat_`: how level it lies there; `over`: how high over its ground, m; `foot_`: how much more of it lies low down.
fn wearDust_(was: Wears_, l: Lies_, g: WearGrains_, p: WearAt_, flat_: f32, over: f32, foot_: f32) -> Wears_ {
  let foot: f32 = 1.0 - smoothstep(0.1, 0.9 + 2.2 * g.big.x, over);
  let deep: f32 = 0.34 * flat_ + 0.5 * p.hollow + foot_ * foot - 0.12 * p.side + 1.1 * g.lies - 0.3;
  let laid: f32 = l.dust.w * p.takes * min(0.1 + 0.8 * smoothstep(-0.42, 0.5, deep) + 0.3 * g.runs * (1.0 - flat_), 0.94);
  let close: Clump_ = closeHere_(g);
  let grains: f32 = 0.95 + 0.1 * (g.big.z - 0.5) + 0.16 * (g.small.x - 0.5) + 0.2 * (g.small.y - 0.5) + 0.2 * (g.small.z - 0.5) + 0.3 * (close.high - 0.45) + 0.1 * (close.own - 0.5);
  // (A seam full of it is a seam yet.)
  return Wears_(mix(was.colour, l.dust.xyz * grains * (1.0 - 0.24 * p.hollow), laid), max(was.over, laid), mix(was.slope, 0.14 * g.slope + 0.28 * close.slope, laid));
}
// Rime and snow on it: a pale bloom, its needles in ragged patches, most on the side the wind came from; snow where it can lie and in what is shut in, swept off here and there, a sprinkling of it
// past its edge.
fn wearCold_(was: Wears_, l: Lies_, g: WearGrains_, p: WearAt_) -> Wears_ {
  let close: Clump_ = closeHere_(g);
  let needles: f32 = 0.6 + 0.45 * (g.small.y - 0.5) + 0.7 * (g.small.z - 0.5) + 0.35 * (close.high - 0.45);
  let lies: f32 = 1.15 * g.lies + 0.22 * p.side + 0.1 * (1.0 - p.low) + 0.12 * p.up - 0.1 * p.hollow;
  let rime: f32 = l.cold.y * p.takes * (0.12 + 0.55 * smoothstep(-0.4, 0.45, lies) + 0.33 * smoothstep(-2.5 * p.soft, 2.5 * p.soft, lies)) * (0.55 + 0.6 * needles);
  var d: vec3f = mix(was.colour, vec3f(0.7, 0.78, 0.85) * (0.78 + 0.34 * needles), min(0.8 * rime, 0.92));
  var slope: vec3f = was.slope + min(rime, 1.0) * (0.22 * g.slope + 0.2 * close.slope);
  let held_: f32 = p.up + 0.5 * p.hollow + 0.75 * g.lies - 0.3 * smoothstep(0.6, 0.95, 1.0 - g.big.x) - 0.36;
  let whole: f32 = smoothstep(-p.soft, p.soft, held_);
  let sprinkled: f32 = 0.7 * smoothstep(-0.42, 0.0, held_) * smoothstep(0.55, 0.8, 0.4 * g.small.x + 0.6 * g.small.y + 0.4 * held_);
  let snow: f32 = l.cold.x * max(whole, sprinkled) * mix(p.takes, 1.0, 0.25 * max(p.up, 0.0));
  // (Thin at its edge, the metal greys it.)
  d = mix(d, fr.u_snow * (0.7 + 0.08 * smoothstep(0.0, 0.3, held_) + 0.05 * g.big.w + 0.07 * g.small.x + 0.06 * g.small.y + 0.1 * (close.high - 0.45)), 0.96 * snow);
  slope = mix(slope, 0.34 * g.slope + 0.16 * close.slope, snow);
  return Wears_(d, max(was.over, max(0.7 * min(rime, 1.0), snow)), slope);
}
