// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/airNear, made/blocks, made/cover, made/crowns, made/flora, made/groundPaint, made/lamps, made/look, made/turf, things

var<private> v_thin_things: f32;

var<private> v_snow: f32;

var<private> v_shown: vec2f;

// Its ground at its foot (foot.ts): its colour, which of groundPaint.ts's materials; how high over its ground a place of it is, how big round it is, m.
var<private> v_ground: vec4f;

var<private> v_over: vec2f;

var<private> v_spot: vec3f;

var<private> v_rocky: vec3f;

var<private> v_grows: vec4f;

var<private> v_moss: vec4f;

var<private> v_to: mat3x3f;

var<private> v_air_things: vec4f;

var<private> v_shine_things: vec4f;

var<private> v_blue: vec3f;

var<private> v_orange: vec3f;

const BALLS: array<vec4f, 43> = array<vec4f, 43>(vec4f(0.030664, 0.437576, 0.071421, 0.611582), vec4f(0.0, 0.27, 0.0, 0.62), vec4f(0.0, 0.4, 0.0, 0.6), vec4f(0.0, 0.17, 0.0, 0.72), vec4f(0.0, 0.25, 0.0, 0.7), vec4f(0.0, 0.27, 0.0, 0.6), vec4f(0.0, 0.2, 0.0, 0.68), vec4f(0.0, 0.26, 0.0, 0.72), vec4f(0.0, 0.34, 0.0, 0.74), vec4f(0.027663, 0.287589, 0.044644, 0.700514), vec4f(0.064022, 0.233411, -0.012813, 0.805835), vec4f(0.0, 0.1, 0.0, 0.62), vec4f(0.0, 0.1, 0.0, 0.62), vec4f(-0.004062, 0.5238, -0.026678, 0.769088), vec4f(0.105257, 0.439388, 0.269558, 1.150684), vec4f(0.371808, 0.442561, 0.044799, 1.025886), vec4f(-0.020974, 0.442325, -0.040349, 0.486771), vec4f(-0.246159, 0.548773, 0.331381, 1.339631), vec4f(-0.074154, 0.422694, 0.082357, 2.495841), vec4f(-1.132136, 0.476617, -0.278239, 4.073049), vec4f(-0.008057, 0.474084, -0.028521, 1.924942), vec4f(0.053336, 0.469324, 0.046401, 0.555518), vec4f(0.022832, 0.482223, 0.01466, 0.740808), vec4f(-0.012078, 0.516923, -0.079633, 0.852994), vec4f(0.009658, 0.46743, 0.026029, 0.710292), vec4f(-0.005884, 0.467494, -0.014427, 0.740593), vec4f(0.045817, 0.506086, -0.017553, 0.739803), vec4f(-0.000713, 0.516861, 0.029378, 1.139897), vec4f(0.346948, 0.523854, -0.282525, 2.962489), vec4f(-0.121424, 0.43668, 0.029296, 0.732781), vec4f(0.068429, 0.482194, 0.080875, 0.826701), vec4f(0.039441, 0.479803, 0.000413, 1.772295), vec4f(-0.070913, 0.446782, 0.1399, 1.502577), vec4f(-0.080133, 0.462815, 0.02691, 1.175528), vec4f(0.041201, 0.453242, 0.027451, 1.640084), vec4f(-0.081988, 0.461213, 0.252305, 0.857934), vec4f(0.005798, 0.482495, 0.114614, 1.439221), vec4f(-0.526005, 0.5, -0.275012, 13.496393), vec4f(-0.002194, 0.534072, -0.010499, 0.562448), vec4f(-0.055012, 0.549222, -0.058394, 0.618434), vec4f(-0.028753, 0.492364, -0.004295, 0.505447), vec4f(0.098562, 0.47295, 0.010381, 0.503279), vec4f(0.007771, 0.483219, 0.079884, 10.535892));

// What lies on a rock on each cover: moss, lichens, a desert's dark skin (rocks/paint.ts GROWS).
const GROWS: array<vec3f, 32> = array<vec3f, 32>(vec3f(0.0, 0.05, 0.0), vec3f(0.06, 0.6, 0.0), vec3f(0.34, 0.9, 0.0), vec3f(0.64, 0.6, 0.0), vec3f(0.52, 0.35, 0.0), vec3f(0.3, 0.5, 0.0), vec3f(0.08, 0.5, 0.1), vec3f(0.04, 0.28, 0.3), vec3f(0.9, 0.16, 0.0), vec3f(0.0, 0.04, 0.75), vec3f(0.0, 0.0, 0.3), vec3f(0.0, 0.0, 0.2), vec3f(0.0, 0.0, 0.1), vec3f(0.0, 0.0, 0.0), vec3f(0.0, 0.0, 0.1), vec3f(0.0, 0.02, 0.6), vec3f(0.0, 0.2, 0.0), vec3f(0.1, 0.9, 0.0), vec3f(0.0, 0.2, 0.4), vec3f(0.6, 0.5, 0.0), vec3f(0.6, 0.3, 0.0), vec3f(0.1, 0.5, 0.15), vec3f(0.5, 0.8, 0.0), vec3f(0.9, 0.2, 0.0), vec3f(0.6, 0.2, 0.0), vec3f(0.9, 0.2, 0.0), vec3f(0.9, 0.4, 0.0), vec3f(0.2, 0.1, 0.0), vec3f(0.1, 0.2, 0.0), vec3f(0.2, 0.3, 0.1), vec3f(0.0, 0.0, 0.0), vec3f(0.5, 0.6, 0.0));

fn footMaterial(cover: i32) -> i32 {
  if (cover == 0) {
    return 5;
  }
  if (cover == 1) {
    return 4;
  }
  if (cover == 2) {
    return 0;
  }
  if (cover == 3) {
    return 2;
  }
  if (cover == 4) {
    return 2;
  }
  if (cover == 5) {
    return 0;
  }
  if (cover == 6) {
    return 0;
  }
  if (cover == 7) {
    return 0;
  }
  if (cover == 8) {
    return 2;
  }
  if (cover == 9) {
    return 6;
  }
  if (cover == 10) {
    return 1;
  }
  if (cover == 11) {
    return 4;
  }
  if (cover == 12) {
    return 4;
  }
  if (cover == 13) {
    return 4;
  }
  if (cover == 14) {
    return 1;
  }
  if (cover == 15) {
    return 6;
  }
  if (cover == 16) {
    return 6;
  }
  if (cover == 17) {
    return 4;
  }
  if (cover == 18) {
    return 4;
  }
  if (cover == 19) {
    return 10;
  }
  if (cover == 20) {
    return 2;
  }
  if (cover == 21) {
    return 0;
  }
  if (cover == 22) {
    return 0;
  }
  if (cover == 23) {
    return 2;
  }
  if (cover == 24) {
    return 10;
  }
  if (cover == 25) {
    return 10;
  }
  if (cover == 26) {
    return 10;
  }
  if (cover == 27) {
    return 10;
  }
  if (cover == 28) {
    return 10;
  }
  if (cover == 29) {
    return 2;
  }
  if (cover == 30) {
    return 4;
  }
  if (cover == 31) {
    return 4;
  }
  return 1;
}

fn qAt(p: vec2f) -> vec3f {
  let d: vec2f = p - fr.u_lookEye;
  return fr.u_eyeAxes * vec3f(d.x, -dot(d, d) / 15000000.0, d.y);
}

fn landOpen_things(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__things(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_things = airAt(at, way, off, 1.0, &through);
  v_shine_things = vec4f(through, landOpen_things(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

fn grassyOf(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.35, i == 31), 1.0, i == 29), 1.0, i == 28), 0.5, i == 26), 1.0, i == 24), 0.3, i == 23), 0.5, i == 22), 1.0, i == 21), 0.5, i == 20), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 2);
}

fn rocky(kind: i32) -> bool {
  return (kind >= 1 && kind <= 8) || (kind >= 11 && kind <= 12);
}

// How deep a rock lies sunk in its ground, of its size (foot.ts SINK): its own by where its foot is.
fn sunkOf(kind: i32, foot: vec2f) -> f32 {
  let own: f32 = fract(sin(dot(foot, vec2f(12.9898, 78.233))) * 43758.5453);
  let s: vec2f = select(select(select(vec2f(0.0), vec2f(0.0, 0.1), (kind >= 11 && kind <= 12)), vec2f(0.0, 0.1), (kind >= 5 && kind <= 8)), vec2f(0.04, 0.22), (kind >= 1 && kind <= 4));
  // (A low one less: of how high its middle is, BALLS's.)
  return mix(s.x, s.y, own) * BALLS[kind].y / 0.27;
}

fn growsOn(cover: i32) -> vec3f {
  return GROWS[cover] * vec3f(fr.u_life, fr.u_life, 1.0);
}

fn toneAt(cover: i32, south: f32, t: i32) -> vec3f {
  return fr.u_tones[(select(0, 32, south > 0.5) + cover) * 3 + t];
}

// The grass's own colour at a place of the chart (turf.ts TUFT_VS): its cover's plants', its meadow's tint, its dry patches.
fn grassThere(cover: i32, south: f32, p: vec2f) -> vec3f {
  let tone: vec3f = toneAt(cover, south, 0);
  let q: vec3f = qAt(p);
  return mix(tone * vec3f(0.8, 0.9, 0.78), grassAt(tone, lookAt_(14, LOOK14_, q, 44)), 0.5) * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, lookAt_(7, LOOK7_, q, 31) * 0.7 + lookAt_(8, LOOK8_, q, 35) * 0.3)) / vec3f(0.93, 0.985, 0.875);
}

// One of the world's colours there (things.ts; p: where, on the chart): its leaves, darker leaves, its rock, its grass, what grows on the rock (nothing where no grass
// does: its rock, paler), bark.
fn tintOf(which: i32, cover: i32, south: f32, p: vec2f) -> vec3f {
  // (The rocks on a flow and on its ash broke off it: firePaint.ts.)
  if ((which == 2 || which == 4) && (cover == 30 || cover == 31)) {
    return vec3f(0.3, 0.285, 0.28);
  }
  if (which == 0) {
    return toneAt(cover, south, 1) * 1.12;
  }
  if (which == 1) {
    return toneAt(cover, south, 1) * 0.95;
  }
  if (which == 3) {
    return grassThere(cover, south, p) * 1.25;
  }
  if (which == 4) {
    var t1_: vec3f;
    if (grassyOf(cover) > 0.0) {
      t1_ = grassThere(cover, south, p) * 0.8;
    } else {
      t1_ = fr.u_rock * 1.07;
    }
    return t1_;
  }
  return select(fr.u_rock, vec3f(0.29, 0.21, 0.155), which == 5);
}

// How much light is left in a bush so high over its foot (of its model, some metre high): darker low down, where its own leaves shade it.
fn inBush(kind: i32, y: f32) -> f32 {
  return select(1.0, mix(0.55, 1.08, smoothstep(0.0, 0.55, y)), kind == 0);
}

// How warm it is there now, °C, from its year's mean and half its swing; how much snow lies on it, 0 to 1, as on the ground round it: where that is under freezing
// (glTrial.ts coversHere), all year on ice; but never or always where its ground has it so (thingPlaces.ts LIES).
fn warmNow(mean: f32, half_: f32, south: f32) -> f32 {
  return mean + half_ * select(fr.u_season, -fr.u_season, south > 0.5);
}

fn snowOn(cover: i32, now: f32, lies: i32) -> f32 {
  return select(select(smoothstep(-0.3, 0.3, -1.0 - now), 1.0, cover == 0), f32(lies - 1), lies > 0);
}

// Whether one is there at this season (chance: its own, 0 to 1).
fn thereNow(kind: i32, snow: f32, now: f32, chance: f32) -> bool {
  if (kind == 10 || kind == 11 || kind == 12 || kind == 13 || kind == 14 || kind == 15 || kind == 16 || kind == 17 || kind == 18 || kind == 19 || kind == 20 || kind == 21 || kind == 25 || kind == 29 || kind == 30) {
    if (chance < snow) {
      return false;
    }
    if (kind == 14 || kind == 15 || kind == 16 || kind == 21) {
      return chance < smoothstep(4.0, 9.0, now);
    }
  }
  return true;
}

// From its own frame to the world's: turned, then laid_things as its ground lies (g: its way up), if it lies (laidOf: the same for whoever walks; A CHANGE TO ONE IS A
// CHANGE TO THE OTHER). A rock came to rest a little aslant, each its own way; where
// the bedrock itself shows, its beds lie the same way all round there, and lean with the slope by half.
fn laid_things(kind: i32, turn_in: f32, g_in: vec3f) -> mat3x3f {
  var turn = turn_in;
  var g = g_in;
  if (kind == 8) {
    g = normalize(g + vec3f(0.0, 1.0, 0.0));
    turn *= 0.05;
  } else if ((kind >= 1 && kind <= 8)) {
    g = normalize(g + 0.16 * vec3f(sin(7.0 * turn), 0.0, cos(7.0 * turn)));
  }
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  let spin: mat3x3f = mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  if (!(kind == 1 || kind == 2 || kind == 3 || kind == 4 || kind == 5 || kind == 6 || kind == 7 || kind == 8 || kind == 11 || kind == 12)) {
    return spin;
  }
  let x: vec3f = normalize(vec3f(g.y, -g.x, 0.0));
  return mat3x3f(x, g, cross(x, g)) * spin;
}

// How far its model has given way to its picture, so many pixels across: 0 to 1.
fn givenWay(kind: i32, px: f32) -> f32 {
  let at: vec2f = select(select(vec2f(28.0, 22.0), vec2f(60.0, 48.0), kind == 18 || kind == 19), vec2f(13.0, 10.0), kind == 13 || kind == 16 || kind == 21);
  return clamp((at.x - px) / (at.x - at.y), 0.0, 1.0);
}

const v_kind_things: i32 = 1;

var<private> rockMoss_: f32 = 0.0;

var<private> rockPx_: f32 = 0.0;

fn footShare(over: f32, radius: f32, up: f32, ragged: f32) -> f32 {
  // (A pebble's no higher than a third of it: at FOOT.least the ground had covered all of one, 2026-12-13.)
  let high: f32 = clamp(0.25 * radius, min(0.04, 0.33 * radius), 0.45) * (1.0 + 0.5 * max(up, 0.0));
  return 0.8 * (1.0 - smoothstep(0.25 * high, high, over + 0.45 * high * ragged));
}

fn mossOn(ready: f32, much: f32) -> f32 {
  return select(0.0, smoothstep(0.0, 0.1, ready - 1.1 + 0.95 * much), much > 0.01);
}

// The blocks at a place, so many cells a metre; as small as a pixel takes of it there.
fn rockRelief(p: vec3f, cells: f32) -> vec4f {
  return look_u_relief(p * (cells / 16.0), log2(max(1e-4, rockPx_ * cells * 4.0)));
}

fn rockMarks(p: vec3f, cells: f32) -> vec4f {
  return look_u_marks(p * (cells / 16.0), log2(max(1e-4, rockPx_ * cells * 4.0)));
}

fn rockNumber(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn rockPaint(at: vec3f, n: ptr<function, vec3f>, bed: f32, stone_things: vec3f, moss: vec3f, grows: vec4f, light: f32, own: f32, px: f32, up: f32, shade: f32, foot: f32, cut: f32) -> vec3f {
  rockPx_ = px;
  // (Each rock elsewhere in the blocks; they lie aslant: on a flat side their cells would stand in rows.)
  let q: vec3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64) * at + 23.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let wide: vec4f = rockRelief(q, 1.5);
  let patches: vec4f = rockMarks(q, 1.3);
  let middle: vec4f = rockRelief(q, 4.1);
  let close: vec4f = rockRelief(q, 15.0);
  let broad: f32 = wide.x;
  let mid: f32 = middle.x;
  let fine: f32 = close.x;
  // Its stone_things: broad patches, warmer and cooler, here and there rusty.
  var c: vec3f = stone_things * (0.82 + fr.u_grain.z * (0.26 * broad + 0.1 * mid) + 0.04 * fine);
  c *= mix(vec3f(1.05, 1.0, 0.93), vec3f(0.95, 1.0, 1.06), smoothstep(0.3, 0.7, patches.z));
  c = mix(c, c * vec3f(1.14, 0.93, 0.72), fr.u_grain.w * 0.6 * smoothstep(0.55, 0.8, 0.6 * patches.w + 0.4 * mid));
  // Its beds: each its own tone; between two, here and there, the crack it splits along.
  let across: f32 = (bed + min(0.3, 0.6 * fr.u_beds.x) * (broad - 0.5) + min(0.06, 0.3 * fr.u_beds.x) * (mid - 0.5) + min(0.012, 0.16 * fr.u_beds.x) * (fine - 0.5)) / fr.u_beds.x;
  let one_: f32 = floor(across);
  let in_: f32 = across - one_;
  c *= 1.0 + fr.u_beds.y * cut * (1.0 - smoothstep(0.12, 0.4, px / fr.u_beds.x)) * (rockNumber(vec2f(one_, floor(own * 97.0))) - 0.5);
  let runs: f32 = rockMarks(q + 1.9 * floor(across + 0.5), 2.3).z;
  let thin: f32 = 0.001 + 0.0075 * smoothstep(0.56, 0.85, runs) * (0.3 + 1.2 * fine);
  let crack: f32 = (1.0 - smoothstep(thin, thin + 0.003 + px, min(in_, 1.0 - in_) * fr.u_beds.x)) * smoothstep(0.54, 0.68, runs) * (1.0 - smoothstep(0.012, 0.05, px)) * cut;
  c *= 1.0 - fr.u_beds.z * crack;
  // Its crystals; its pits, where its fine relief is lowest.
  if (fr.u_grain.x > 0.0) {
    let fleck: f32 = rockMarks(q, 46.0).y;
    c *= 1.0 + fr.u_grain.x * (0.15 * smoothstep(0.7, 0.8, fleck) - 0.22 * (1.0 - smoothstep(0.2, 0.3, fleck)));
  }
  let pit: f32 = fr.u_grain.y * (1.0 - smoothstep(0.2, 0.3, fine));
  c *= 1.0 - 0.14 * pit;
  // Where it broke, paler, rubbed here and there.
  c = mix(c, c * 1.15 + 0.025, 0.9 * grows.w * smoothstep(0.3, 0.62, 0.6 * mid + 0.4 * fine));
  // Its relief: uneven, as the light shows it.
  let n0: vec3f = (*n);
  // (Smooth here, rough there: where it broke clean, where it crumbled.)
  let crumbled: f32 = 0.3 + 0.7 * smoothstep(0.42, 0.68, patches.w);
  var climb: vec3f = (0.34 * (wide.yzw - 0.5) + crumbled * (0.36 * (middle.yzw - 0.5) + (0.5 + 0.5 * pit) * (close.yzw - 0.5))) * 0.9600;
  climb = climb * mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  *n = normalize((*n) - climb + (*n) * dot((*n), climb));
  // A desert's dark skin, on what sees the sky.
  c = mix(c, c * vec3f(0.62, 0.52, 0.45), grows.z * smoothstep(-0.2, 0.5, up + 0.9 * (broad - 0.5)));
  // Its foot, stained by its soil.
  c = mix(c, c * vec3f(0.74, 0.68, 0.57), 0.65 * (1.0 - smoothstep(0.0, 0.15, foot + 0.12 * (mid - 0.5))));
  // Lichens: round crusts in companies, pale, a few of them rust yellow, most where the light is.
  if (grows.y > 0.01) {
    let often: f32 = grows.y * smoothstep(0.34, 0.66, patches.w) * (0.85 + 0.15 * up);
    let spot: f32 = max(rockMarks(q, 15.0).x, rockMarks(q + 3.7, 34.0).x) + 0.55 * (fine - 0.5) + 0.25 * (mid - 0.5);
    let crust: f32 = smoothstep(0.0, 0.12, spot - 1.02 + 0.62 * often);
    c = mix(c, mix(vec3f(0.63, 0.66, 0.56), vec3f(0.66, 0.5, 0.24), smoothstep(0.68, 0.71, patches.z)) * (0.45 + 0.6 * dot(stone_things, vec3f(0.34))), 0.55 * crust);
  }
  // Moss: on its tops, in its hollows, on its shaded side; its edge ragged.
  let tufts: f32 = 0.6 * mid + 0.4 * fine;
  rockMoss_ = 0.82 * up + 0.26 * shade + 0.6 * (1.0 - light) + 0.55 * (tufts - 0.5) + 0.75 * (broad - 0.5);
  let grown: f32 = mossOn(rockMoss_, grows.x);
  if (grown > 0.0) {
    c = mix(c, moss * (0.68 + 0.24 * tufts + 0.18 * smoothstep(0.05, 0.5, rockMoss_ - 1.1 + 0.95 * grows.x)), 0.95 * grown);
    *n = normalize(mix((*n), n0, 0.4 * grown));
  }
  return c;
}

// How far a place lies across its rock's beds (rockPaint's cut): how fast bed goes by there for how far the place moves.
fn rockCut(bed: f32, at: vec3f) -> f32 {
  return smoothstep(0.5, 0.8, length(vec2f(dpdx(bed), dpdy(bed))) / max(length(vec2f(length(dpdx(at)), length(dpdy(at)))), 1e-6));
}

fn hash_things(p: vec2f) -> f32 {
  var q: vec3f = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn noise_things(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash_things(i), hash_things(i + vec2f(1.0, 0.0)), f.x), mix(hash_things(i + vec2f(0.0, 1.0)), hash_things(i + vec2f(1.0, 1.0)), f.x), f.y);
}

fn stone_things(at: vec3f, eye: vec3f, c: vec3f, n: vec3f, open_: f32, sky_: f32) -> vec3f {
  let to: vec3f = normalize(vec3f(eye.x - at.x, 0.0, eye.z - at.z));
  let sky: vec3f = normalize(to * 0.6 + vec3f(-0.2 * to.z, 0.8, 0.2 * to.x));
  let shade: f32 = clamp(1.04 + 0.95 * (dot(n, sky) - 0.6), 0.45, 1.35);
  let sun: f32 = clamp(1.0 + 1.0 * (dot(n, fr.u_sunTo) - 0.62), 0.55, 1.4);
  // (Its shade the sky's light alone, blue as the air makes it; the sun's added where it falls, as much as faces it straight at most: docs/real-sky-plan/05
  // phase 2. Before, the 2D's: the shade lit by all of the light, sun too, tinted blue by hand.)
  // (And the sunlit ground's, as much as it faces the ground: on an airless world all the shade has.)
  let shaded: vec3f = fr.u_ambient * shade * sky_ + fr.u_groundLight * (0.5 - 0.5 * n.y);
  return c * (shaded + fr.u_direct * 0.725 * sun * open_ * edge(dot(n, fr.u_sunTo) - 0.04, 0.02));
}

fn lampsOn_1_things(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return torchOn(rel, n, wrap) + gate + lavaLit(rel, n, wrap);
  }
  return torchOn(rel, n, wrap) + gate;
}

fn gateLight_1(at: vec3f, blue: vec3f, orange: vec3f) -> vec3f {
  var t1_: vec3f;
  if (gate_.gateOn_.x > 0.5 && length(at) < 100.0) {
    t1_ = blue * shimmer(at) + orange;
  } else {
    t1_ = vec3f(0.0);
  }
  return t1_;
}

fn litLight_things(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = fr.u_ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + fr.u_direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * fr.u_direct * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * fr.u_direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * fr.u_groundLight * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

fn litBy_things(col: vec3f, facing: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  return richer(litLight_things(col, litFacing(facing, foliage), up, foliage, ao, through, open_));
}
