// Made from the game's shaders by tools/today/modules.mjs.
//! uses: apart, bound, falls, fires, forms, fromHigh, landTone, thaw, grassSeen, hash, ice, kit, lakeIce, lattice, made/air, made/airFar, made/blocks, made/cover, made/crowns, made/firePaint, made/ground, made/inputs, made/look, made/relief, made/turf, made/wetGround, northernOn, openSea, overBeds, relief, sea, seaDepth, shed, world

// (p counted from a whole cell of its lattice, c: worked out so from a place near by, p stays small, exact however far the lattice goes.)
fn same3In(c: vec3i, p: vec3f, n: i32) -> f32 {
  // (One floor for the cell and the place in it: the card's fract() and floor() could disagree on a point all but on a cell's edge, and the noise
  // jumped a whole cell there: the map read 110 km aside, the owner's spikes, 2026-12-10.)
  let cell: vec3f = floor(p);
  let i: vec3i = c + vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  var a: vec4f = vec4f(one3(i, n), one3(i + vec3i(1, 0, 0), n), one3(i + vec3i(0, 1, 0), n), one3(i + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(one3(i + vec3i(0, 0, 1), n), one3(i + vec3i(1, 0, 1), n), one3(i + vec3i(0, 1, 1), n), one3(i + vec3i(1, 1, 1), n));
  a = mix(a, b, f.z);
  return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y);
}

// The same with how it changes there, a cell.
fn same3Of(c: vec3i, p: vec3f, n: i32) -> vec4f {
  let cell: vec3f = floor(p);
  let i: vec3i = c + vec3i(cell);
  let g: vec3f = p - cell;
  let f: vec3f = g * g * (3.0 - 2.0 * g);
  let by: vec3f = 6.0 * g * (1.0 - g);
  let a: vec4f = vec4f(one3(i, n), one3(i + vec3i(1, 0, 0), n), one3(i + vec3i(0, 1, 0), n), one3(i + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(one3(i + vec3i(0, 0, 1), n), one3(i + vec3i(1, 0, 1), n), one3(i + vec3i(0, 1, 1), n), one3(i + vec3i(1, 1, 1), n));
  let m: vec4f = mix(a, b, f.z);
  let low: f32 = mix(m.x, m.y, f.x);
  let high: f32 = mix(m.z, m.w, f.x);
  let d: vec4f = b - a;
  return vec4f(mix(low, high, f.y), by * vec3f(mix(m.y - m.x, m.w - m.z, f.y), high - low, mix(mix(d.x, d.y, f.x), mix(d.z, d.w, f.x), f.y)));
}

fn same3(p: vec3f, n: i32) -> f32 {
  return same3In(vec3i(0), p, n);
}

// Its map read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight (globeMap.ts aside); q in the map's frame.
// By how much of a planet's radius (ways.rs WARP): enough to bend a cell's edge by a third of a cell, too little to squash the land it moves.
const ASIDE_: f32 = 0.01;
fn asideOf(q: vec3f) -> vec3f {
  let k: vec3f = q * world_.warpK_;
  let aside: vec3f = vec3f(same3(k, 72), same3(k + 7.0, 73), same3(k + 15.0, 74)) - 0.5;
  return normalize(q + ASIDE_ * aside);
}

// The flat land's place (m) the way d, and back.
fn atanOf(t_in: f32) -> f32 {
  var t = t_in;
  let big: bool = t > 1.0;
  if (big) {
    t = 1.0 / t;
  }
  let c: f32 = floor(t * 4.0 + 0.5) * 0.25;
  let u: f32 = (t - c) / (1.0 + t * c);
  let u2: f32 = u * u;
  var a: f32 = u * (1.0 - u2 * (1.0 / 3.0 - u2 * (0.2 - u2 * (1.0 / 7.0 - u2 / 9.0))));
  a += select(select(select(select(0.7853981633974483, 0.6435011087932844, c < 0.875), 0.4636476090008061, c < 0.625), 0.24497866312686414, c < 0.375), 0.0, c < 0.125);
  return select(a, 1.5707963267948966 - a, big);
}

// atan(r, y), r not under 0.
fn angleOf(r: f32, y: f32) -> f32 {
  var t2_: f32;
  if (y > 0.0) {
    t2_ = atanOf(r / y);
  } else {
    var t1_: f32;
    if (y < 0.0) {
      t1_ = 3.141592653589793 - atanOf(r / -y);
    } else {
      t1_ = 1.5707963267948966;
    }
    t2_ = t1_;
  }
  return t2_;
}

// How much the land the way d is cut into hills and valleys, 0 to 1 (globe.ts ruggedAt); m: its map there.
// (Where its land is read: how much of its relief it has there, by how high it stands over its sea, is kept for what reads its relief's slopes next.)
fn cutBy(noise: f32, m: vec4f) -> f32 {
  byShore_ = hilled(m.x);
  return min(1.0, smoothstep(0.42, 0.68, noise) + 0.5 * smoothstep(500.0, 2000.0, m.x));
}

fn ruggedAt(d: vec3f, m: vec4f) -> f32 {
  return cutBy(same3(d * world_.cutK_ + 4.4, 76), m);
}

// Which face of the cube a way of the map is on, where on it, 0 to 1 (globeMap.ts wayFace).
fn onCube_(q: vec3f, face: ptr<function, i32>) -> vec2f {
  let a: vec3f = abs(q);
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    *face = select(1, 0, q.x > 0.0);
    st = vec2f(select(q.z, -q.z, q.x > 0.0), -q.y) / a.x;
  } else if (a.y >= a.z) {
    *face = select(3, 2, q.y > 0.0);
    st = vec2f(q.x, select(-q.z, q.z, q.y > 0.0)) / a.y;
  } else {
    *face = select(5, 4, q.z > 0.0);
    st = vec2f(select(-q.x, q.x, q.z > 0.0), -q.y) / a.z;
  }
  return st * 0.5 + 0.5;
}

// The way through a place of a face of the cube, 0 to 1, a little past its edges too: `onCube_` the other way.
fn offCube_(face: i32, st: vec2f) -> vec3f {
  let a: vec2f = 2.0 * st - 1.0;
  switch (face) {
    case 0: { return vec3f(1.0, -a.y, -a.x); }
    case 1: { return vec3f(-1.0, -a.y, a.x); }
    case 2: { return vec3f(a.x, 1.0, a.y); }
    case 3: { return vec3f(a.x, -1.0, -a.y); }
    case 4: { return vec3f(a.x, -a.y, 1.0); }
    default: { return vec3f(-a.x, -a.y, -1.0); }
  }
}

// The coarsest map there (and its water, w) by smooth curves (cubic B-splines) through the sixteen cells round it: four reads, each between four of them.
fn smoothMap_(face: i32, st: vec2f, w: ptr<function, vec4f>) -> vec4f {
  let x: vec2f = st * 96.0 - 0.5;
  let i: vec2f = floor(x);
  let f: vec2f = x - i;
  let o: vec2f = 1.0 - f;
  let w0: vec2f = o * o * o / 6.0;
  let w1: vec2f = (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0;
  let w3: vec2f = f * f * f / 6.0;
  let past: vec2f = 1.0 - w0 - w1;
  let low: vec2f = i - 1.0 + w1 / (w0 + w1);
  let high: vec2f = i + 1.0 + w3 / past;
  var m: vec4f = vec4f(0.0);
  *w = vec4f(0.0);
  for (var k: i32 = 0; k < 4 + fr.u_zero; k++) {
    let far: vec2<bool> = vec2<bool>((k & 1) == 1, k > 1);
    let by: vec2f = select(1.0 - past, past, far);
    let way: vec3f = offCube_(face, (select(low, high, far) + 0.5) / 96.0);
    m += by.x * by.y * look_u_map(way, 0.0);
    *w += by.x * by.y * look_u_water(way, 0.0);
  }
  return m;
}

// How much of a level's square shows at a place of a face, `off` the eye's own way (0: it is not there; under 0: neither it nor a finer one reaches so
// far), and where its picture holds it.
fn squareAt_(l: i32, face: i32, st: vec2f, off: f32, there: ptr<function, vec3f>) -> f32 {
  let r: f32 = fr.u_levelReach[l];
  let w_: f32 = select(0.0, (1.0 - smoothstep(0.55 * r, 0.85 * r, off)) * fr.u_levelSeen[l], r > 0.0);
  if (w_ <= 0.0) {
    return -1.0;
  }
  let size: f32 = 96.0 * exp2(2.0 * f32(l + 1));
  // (To its face's very edge: a tile's cells one more all round are the next face's there, lod.ts Lod.at.)
  let x: vec2f = st * size - 0.5;
  let tile: vec2i = clamp(vec2i(floor(x / 64.0)), vec2i(0), vec2i(i32(size) / 64 - 1));
  let slot: u32 = fetch_u_where(vec3i(tile, l * 6 + face), 0).x;
  if (slot == 0u) {
    return 0.0;
  }
  let at: vec2f = x - vec2f(tile) * 64.0 + 1.0;
  *there = vec3f((at + 0.5) / 66.0, f32(slot - 1u));
  let s_: i32 = i32(slot) - 1;
  return w_ * fr.u_fade[s_ >> 2u][s_ & 3];
}

// Its map the way d (globe.ts mapHere): read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight; its finer levels
// over it round where one is, each within its reach, as lod.ts Lod.at has them; its water there in w, read the same way.
// (How its land lies there with it: overBeds.wgsl.)
// (Its coarsest map, where no finer square is in yet, by curves through its sixteen cells round there and not straight from one to the next: its cells are 100 km wide, and for the
// seconds a planet is first seen its coasts went in a staircase of them, its lakes as rounded squares, ticket 142. Not where the star map's ground is baked, which
// has its own way with its coasts: `straight_`, set by globed.wgsl.)
var<private> straight_: bool = false;
fn mapAt(d: vec3f, w: ptr<function, vec4f>) -> vec4f {
  let from_: vec3f = fr.u_toMap * d;
  let q: vec3f = asideOf(from_);
  var lie: vec4f = levelAt_(q);
  let off: f32 = length(q - fr.u_mapFocus);
  let none: bool = fr.u_levelReach.x <= 0.0 || off >= 0.85 * fr.u_levelReach.x;
  var face: i32;
  let st: vec2f = onCube_(q, &face);
  var held0: vec3f;
  let smooth_: bool = fr.u_globe.w >= 1.5 && !straight_ && (none || squareAt_(0, face, st, off, &held0) < 0.999);
  var m: vec4f;
  if (smooth_) {
    m = smoothMap_(face, st, w);
  } else {
    m = look_u_map(q, 0.0);
    *w = look_u_water(q, 0.0);
  }
  pondsOnMap(w);
  if (none) {
    lieAside_(from_, lie, m.x);
    return m;
  }
  for (var l: i32 = 0; l < 4; l++) {
    var st3: vec3f;
    let k: f32 = squareAt_(l, face, st, off, &st3);
    if (k < 0.0) {
      break;
    }
    if (k == 0.0) {
      continue;
    }
    m = mix(m, tileRead(st3), k);
    if (world_.ranges_ > 0.0) {
      lie = mix(lie, tileRead(st3 + vec3f(0.0, 0.0, f32(LIES_))), k);
    }
    *w = mix((*w), tileRead(st3 + vec3f(0.0, 0.0, 128.0)), k);
    pondShare_ = mix(pondShare_, pondBase_ * pondsLeft(96.0 * exp2(2.0 * f32(l + 1))), k);
  }
  lieAside_(from_, lie, m.x);
  return m;
}

// How its land lies alone, its map so high there.
fn lieAt(d: vec3f, high: f32) {
  if (world_.ranges_ <= 0.0) {
    return;
  }
  let from_: vec3f = fr.u_toMap * d;
  let q: vec3f = asideOf(from_);
  var lie: vec4f = levelAt_(q);
  var face: i32;
  let st: vec2f = onCube_(q, &face);
  let off: f32 = length(q - fr.u_mapFocus);
  for (var l: i32 = 0; l < 4; l++) {
    var st3: vec3f;
    let k: f32 = squareAt_(l, face, st, off, &st3);
    if (k < 0.0) {
      break;
    }
    if (k > 0.0) {
      lie = mix(lie, tileRead(st3 + vec3f(0.0, 0.0, f32(LIES_))), k);
    }
  }
  lieAside_(from_, lie, high);
}

// How those three noises grow there, a cell of theirs (steps.wgsl).
var<private> asideX_: vec3f;
var<private> asideY_: vec3f;
var<private> asideZ_: vec3f;
// The same as a square tells it, the way q, by the three noises that move it aside (`asideOf`) there and their slopes: a slope read aside, turned as
// the way there is, then to the land's frame.
fn lieBy_(told: vec4f, high: f32, q: vec3f, a: vec4f, b: vec4f, c: vec4f) {
  asideX_ = a.yzw;
  asideY_ = b.yzw;
  asideZ_ = c.yzw;
  let at: vec3f = normalize(q + ASIDE_ * (vec3f(a.x, b.x, c.x) - 0.5));
  let over: f32 = dot(told.xyz, at);
  let up: vec3f = told.xyz - over * at;
  uphill_ = transpose(fr.u_toMap) * (up + ASIDE_ * world_.warpK_ * (up.x * a.yzw + up.y * b.yzw + up.z * c.yzw));
  overBed_ = told.w;
  bedUnder_ = max(0.0, 1000.0 * over);
  mapHigh_ = high;
}
fn lieAside_(q: vec3f, lie: vec4f, high: f32) {
  if (world_.ranges_ <= 0.0) {
    return;
  }
  let k: vec3f = q * world_.warpK_;
  lieBy_(lie, high, q, same3Of(vec3i(0), k, 72), same3Of(vec3i(0), k + 7.0, 73), same3Of(vec3i(0), k + 15.0, 74));
}

// How much of what is seen there is its woods' crowns, how thick they stand.
// How high its land stands there as the near land has it, m over the gate's ground (glTrial.ts): what its climate goes by. Its own relief's noise, made for its coasts,
// had drawn a net of snow over every high country from 1,000 km up (2026-12-16).
var<private> landHigh_: f32 = 0.0;

// How steeply its ground is looked down on there, its own slope's way up (the sine).
var<private> grazes_: f32 = 1.0;

var<private> canopyFar_: f32 = 0.0;

var<private> woodsFar_: f32 = 0.0;

// How the game's light is shown (docs/rust-plan/15-the-new-light, rust/docs/systems/the-light-shown.md): the scene's picture holds light, in the eye's own units, and
// one pass gives it to the screen at the end (pass/tone.wgsl). A program that only lights ends in `dithered(asSeen(light))`; one that mixes what is painted in the
// screen's numbers calls `shown`, and `painted` on what it mixed.

// The most a picture of light holds: 16 bits end at 65,504, and what is laid over it adds to it.
const CEILING_: f32 = 60000.0;

// The noise that keeps soft skies from bands: half a step of the screen's each way.
fn noised(c: vec3f) -> vec3f {
  let n: vec3f = fract(52.9829189 * fract(gl_FragCoord.x * vec3f(0.06711056, 0.00583715, 0.04113713) + gl_FragCoord.y * vec3f(0.00583715, 0.06711056, 0.07193321)));
  return c + (n - 0.5) / 255.0;
}

// What a program ends with: held to what its picture may hold (a float keeps what is no number, and what passes white).
fn dithered(c: vec3f) -> vec3f {
  return clamp(c, vec3f(0.0), vec3f(CEILING_));
}

// The eye's night sight, a light for a light: what the rods see of it, as a blue-grey. Laid by each program, not once for the whole picture: a program alone knows how
// much more light a lamp-lit pixel truly holds than it is told (`lampSeen_`).
fn rodded(x_in: vec3f) -> vec3f {
  var x = x_in;
  x = max(x, vec3f(0.0));
  let cd: f32 = select(1e9, dot(x, vec3f(0.2126, 0.7152, 0.0722)) * fr.u_adapted.y + lampSeen_, fr.u_adapted.y > 0.0);
  // (None at all from 10^0.5 cd/m² up, where the cones see alone: no logarithm worked out a pixel by day.)
  if (cd < 3.1623) {
    let rods: f32 = 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd, 1e-9)) * 0.4342945));
    // (What the rods see of it, blue-green the most, as a blue-grey.)
    x = mix(x, dot(x, vec3f(0.02, 0.55, 0.43)) * vec3f(0.75, 1.02, 1.55), rods);
  }
  return x;
}

// The game's own curve: the light as the eye takes it, 0 to 1.
fn curved(x: vec3f) -> vec3f {
  let m: f32 = max(x.x, max(x.y, x.z));
  let kept: vec3f = x * ((1.0 - exp(-m)) / max(m, 1e-6));
  // (What is very bright, the sun and the moon, its aureole, goes white as it does in the eye.)
  return clamp(mix(kept, 1.0 - exp(-x), 0.25 + 0.6 * smoothstep(2.0, 14.0, m)), vec3f(0.0), vec3f(1.0));
}

// (Made for the screen as it takes it, sRGB (IEC 61966-2-1), by its usual fit of three roots, within 0.007 of it: the light itself is linear, the
// screen's numbers are not; shown as they were, every colour came out darker and more saturated than it is (docs/real-sky-plan/05 phase 2).)
fn encoded(t: vec3f) -> vec3f {
  let s1: vec3f = sqrt(t);
  let s2: vec3f = sqrt(s1);
  return clamp(0.662002687 * s1 + 0.68412206 * s2 - 0.323583601 * sqrt(s2) - 0.022541147 * t, vec3f(0.0), vec3f(1.0));
}

// Light, as the screen has it.
fn shown(x: vec3f) -> vec3f { return encoded(curved(rodded(x))); }

// Light, as the scene's picture holds it.
fn asSeen(x: vec3f) -> vec3f {
  return min(rodded(x), vec3f(CEILING_));
}

// The curve undone: the brightest of the three has the same share of it in both its halves; the others by two steps of Newton's. (White is then 9.2 of the eye's
// units: what passes it is lost.)
fn uncurved(t_in: vec3f) -> vec3f {
  let t: vec3f = clamp(t_in, vec3f(0.0), vec3f(0.9999));
  let far: vec3f = -log(1.0 - t);
  let m: f32 = max(far.x, max(far.y, far.z));
  if (m <= 0.0) {
    return vec3f(0.0);
  }
  let k: f32 = 0.25 + 0.6 * smoothstep(2.0, 14.0, m);
  let g: f32 = (1.0 - k) * (1.0 - exp(-m)) / m;
  var x: vec3f = far;
  for (var i: i32 = 0; i < 2; i++) {
    let e: vec3f = k * exp(-x);
    x = max(x - (x * g + k - e - t) / (g + e), vec3f(0.0));
  }
  return x;
}

// The screen's encoding undone, by the eighth root of the light (`encoded`, three roots of it): two steps of Newton's from the usual fit of a cube. (Held from a half
// up: under it the fit is flat.)
fn unencoded(c_in: vec3f) -> vec3f {
  let c: vec3f = clamp(c_in, vec3f(0.0), vec3f(1.0));
  var u: vec3f = max(sqrt(sqrt(sqrt(c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878)))), vec3f(0.5));
  for (var i: i32 = 0; i < 2; i++) {
    let u2: vec3f = u * u;
    let u4: vec3f = u2 * u2;
    u -= (0.662002687 * u4 + 0.68412206 * u2 - 0.323583601 * u - 0.022541147 * u4 * u4 - c) / (2.648010748 * u2 * u + 1.36824412 * u - 0.323583601 - 0.180329176 * u4 * u2 * u);
  }
  let u2: vec3f = u * u;
  let u4: vec3f = u2 * u2;
  return u4 * u4;
}

// What is painted in the screen's numbers, as the scene's picture holds it: the light that is shown so.
fn painted(c: vec3f) -> vec3f {
  return uncurved(unencoded(c));
}
// The same of a light that is added: none where it is painted black. (`encoded` shows all light under 0.0008 as black, so black is painted as that much of it:
// added over a whole view, it lifted every dark place by one or two of 255.)
fn paintedOn(c: vec3f) -> vec3f {
  return max(painted(c) - painted(vec3f(0.0)), vec3f(0.0));
}
// The same of what is laid over what is there, its colour told times how much of it there is (its fourth): nothing where there is none. (White held a little under:
// at its full it is 9.2 of the eye's units, of which a tenth laid over the dark is half way to white already; at 0.98, 3.1.)
fn paintedOver(c_in: vec4f) -> vec4f {
  let c: vec4f = clamp(c_in, vec4f(0.0), vec4f(1.0));
  if (c.w <= 0.0) {
    return vec4f(0.0);
  }
  return vec4f(painted(min(c.xyz / c.w, vec3f(0.98))) * c.w, c.w);
}

// How thick the gas, the dust, the haze and the ozone are so high up (radii; under the gate's ground, thicker).
fn densities(high: f32) -> vec4f {
  let h: f32 = max(high, -0.0006);
  return vec4f(exp(-h / fr.u_airs.x), exp(-h / fr.u_airs.y), exp(-h / fr.u_airs2.x), max(0.0, 1.0 - abs(h - fr.u_airs2.y) / fr.u_airs2.z));
}

fn takesAt(n: vec4f) -> vec3f {
  return fr.u_gasTakes * n.x + fr.u_dustTakes * n.y + fr.u_hazeTakes * n.z + fr.u_ozoneTakes * n.w;
}

// How much of the sun's light is left so high up, at that height of it (its sine): its table holds the air's optical depth and how much of its disc shows.
fn sunThrough(high: f32, sun: f32) -> vec3f {
  // (An airless world's top 0: every height its ground's.)
  let at: vec2f = vec2f(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(fr.u_airs.z, 1e-9), 0.0, 1.0)));
  let t: vec4f = look_u_through((at * vec2f(255.0, 63.0) + 0.5) / vec2f(256.0, 178.0), 0.0);
  return t.w * exp(-t.xyz);
}

// The light scattered many times there, per unit of scattering; without its table, a little, as it was.
fn manyTimes(high: f32, sun: f32) -> vec3f {
  if (fr.u_manyOn < 0.5) {
    return 0.0035 * smoothstep(-0.16, 0.25, sun) * vec3f(0.7, 0.85, 1.0);
  }
  // (Its columns closer together round the level: 3.7 degrees apart, as they all were, a dusk's sky was up to six times too bright, and by jumps. `pass_many`.)
  let v: f32 = sign(sun) * (sqrt(0.01 + 3.6 * min(abs(sun), 1.0)) - 0.1) / 1.8;
  let at: vec2f = vec2f(0.5 + 0.5 * v, clamp(high / fr.u_airs.z, 0.0, 1.0));
  return look_u_manyTimes((at * vec2f(63.0, 31.0) + 0.5) / vec2f(64.0, 32.0), 0.0).xyz;
}

fn phaseR(c: f32) -> f32 {
  return 0.0596831 * (1.0 + c * c);
}

fn phaseCS(g: vec3f, c: f32) -> vec3f {
  let g2: vec3f = g * g;
  return 0.1193662 * (1.0 - g2) * (1.0 + c * c) / ((2.0 + g2) * pow(max(vec3f(1e-4), 1.0 + g2 - 2.0 * g * c), vec3f(1.5)));
}

// (1 - exp(-x)) / x, as x goes to nothing too.
fn within(x: vec3f) -> vec3f {
  return mix(1.0 - 0.5 * x, (1.0 - exp(-x)) / max(x, vec3f(1e-6)), step(vec3f(1e-3), x));
}

// How long the way o + d t, from t0 to t1, is inside the ball of radius r round the planet's middle.
fn inBall(o: vec3f, d: vec3f, t0: f32, t1: f32, r: f32) -> f32 {
  let b: f32 = dot(o, d);
  let s: f32 = b * b - dot(o, o) + r * r;
  if (s <= 0.0) {
    return 0.0;
  }
  let q: f32 = sqrt(s);
  return max(0.0, min(t1, -b + q) - max(t0, -b - q));
}

// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
fn meets(up: vec3f, d: vec3f, high: f32) -> vec2f {
  let r: f32 = 1.0 + fr.u_globe.y;
  let b: f32 = r * dot(up, d);
  let c: f32 = (fr.u_globe.y - high) * (r + 1.0 + high);
  var s: f32 = b * b - c;
  if (s < 0.0) {
    return vec2f(1.0, -1.0);
  }
  s = sqrt(s);
  // (Never two near numbers taken from one another.)
  let q: f32 = select(-b + s, -b - s, b > 0.0);
  return select(vec2f(c / q, q), vec2f(q, c / q), b > 0.0);
}

// Its light so, as a share of a white matte ground's lit straight on: Lommel and Seeliger's (`mu0` the light's cosine on the ground, `mu` the eye's),
// darkened by its phase as its law has it over theirs (heavens.ts moonPhase over dustPhase: `a` the phase angle, radians), twice its ground's own
// (its geometric albedo an eighth of its single scattering's). As the other pages' ball of it lights it.
fn dustLit(mu0: f32, mu: f32, a_in: f32) -> f32 {
  var a = a_in;
  a = clamp(a, 1e-3, 3.1405927);
  let deg_: f32 = degrees(a);
  let dust_: f32 = 1.0 - sin(0.5 * a) * tan(0.5 * a) * log(1.0 / tan(0.25 * a));
  return 2.0 * max(mu0, 0.0) / (max(mu0, 0.0) + max(mu, 1e-3)) * pow(10.0, -0.4 * (fr.u_dust.x * deg_ + fr.u_dust.y * deg_ * deg_ * deg_ * deg_)) / max(dust_, 1e-4);
}

fn reflects(c_in: vec3f) -> vec3f {
  var c = c_in;
  c = clamp(c, vec3f(0.0), vec3f(1.0));
  return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878);
}

// How far past bare rock's slope a slope is whose up is ny, so high over the gate's ground (relief.ts STEEP_ROCK: by its height over the sea, the
// planet viewer's too, system/surface.ts).
fn steepOver(ny: f32, high: f32) -> f32 {
  // (By its height over its sea alone: a world with none has no such height, and its land, some 7 km and more over what its map counts from, was bare rock all over near,
  // however flat, its ice under it: an icy moon was white from afar and dark gravel at one's feet.)
  return 0.81 - ny + 0.00003 * (high - fr.u_sea - 1000.0) * (1.0 - isDry());
}

// Where cold alone lays rock bare, so high over the gate's ground: in its highlands, as its covers have them (cover.wgsl `polar_`). A cold plain has its polar ground, its stones and its moss:
// it was bare rock all over wherever its summers stay under 3 °C, over its snow too (2026-12-26).
// (By how much colder a lower place must be for it, °C: a line, never rock half laid over what grows there.)
fn lowland_(high: f32) -> f32 {
  return 8.0 * (1.0 - smoothstep(-300.0, 300.0, high - fr.u_sea - 1100.0));
}

// The same for what tints a whole country, sooner (look.ts COUNTRY_GOES): never specks.
fn blurred(px: f32, size: f32) -> f32 {
  return smoothstep(0.08, 0.28, px / size);
}

// How high over the gate's ground its land stands the way d, at the flat place p, m, over its relief as it was last read (reliefAt: the sum of the two is land.ts farHeight, less of it
// near its sea: relief.ts shored).
fn overAt(d: vec3f, p: vec2f, m: vec4f, px: f32) -> f32 {
  return m.x + fr.u_land.x + shored(m.x, streamed(midAt(d, px, m.x), m.x, bedUnder_), whole_, mean_) - byShore_ * whole_;
}

// The sun's light on the land so high over its sea (radii), as much as the air leaves; on a world without water setting at the land's own horizon (air.ts
// sunOnLand: the same): its heights are over its lowest land, no sea.
fn sunOnLand(up: f32, sun: f32) -> vec3f {
  let left: vec3f = sunThrough(up, sun);
  return select(left, left * clamp(sun / 0.0094 + 0.5, 0.0, 1.0), isDry() > 0.5);
}

// The strongest other sun there, once `starLitAt` is asked: the way to it, its light, which `ambient` has as it falls on level ground (draw/shaders/falls/suns.wgsl).
var<private> besideTo_: vec3f;
var<private> besideLight_: vec3f;
// 1: that is the northern lights, half a sky wide.
var<private> besideSoft_: f32;

fn starLitAt(d: vec3f, high: f32, direct: ptr<function, vec3f>, ambient: ptr<function, vec3f>, from_: ptr<function, vec3f>) {
  let up: f32 = max(0.0, high - fr.u_land.x) / world_.R_;
  let sun: vec3f = carried(fr.u_sunAt, d, fr.u_chart[1]) * fr.u_chart;
  let star: vec3f = fr.u_star * (fr.u_eye / 3.1415927);
  let sunDirect: vec3f = star * fr.u_sunShows * sunOnLand(up, sun.y);
  *ambient = star * fr.u_skyShows * skyLightAt(up, sun.y);
  *direct = sunDirect;
  *from_ = sun;
  besideLight_ = vec3f(0.0);
  var strong_: bool = true;
  // (Its other bodies' (light.ts starLight): by day only the bright (a second sun, a lit giant), a moon's a hundred-thousandth of the sun's or less. Each
  // through the air its own way; the strongest down its way, one within 3 degrees of it with it (a close pair's: one shadow), the rest as they light level
  // ground.)
  for (var m: i32 = 0; m < 6; m++) {
    if (fr.u_bodyLight[m].w <= 0.0) {
      break;
    }
    if (fr.u_bodyLight[m].w < 1.5 && sun.y >= 0.1) {
      continue;
    }
    let body: vec3f = carried(fr.u_bodyAt[m], d, fr.u_chart[1]) * fr.u_chart;
    if (body.y <= -0.1 && fr.u_bodyLight[m].w < 1.5) {
      continue;
    }
    let bodyLight: vec3f = star * fr.u_bodyLight[m].xyz;
    let bodyDirect: vec3f = bodyLight * sunOnLand(up, body.y);
    *ambient += bodyLight * skyLightAt(up, body.y);
    let now: f32 = dot((*direct), vec3f(0.2126, 0.7152, 0.0722));
    if (now > 0.0 && dot(body, (*from_)) > 0.9986295) {
      *direct += bodyDirect;
    } else if (dot(bodyDirect, vec3f(0.2126, 0.7152, 0.0722)) > now) {
      *ambient += (*direct) * max(0.0, (*from_).y);
      if (strong_ && (*direct).y > besideLight_.y) {
        besideLight_ = *direct;
        besideTo_ = *from_;
      }
      *direct = bodyDirect;
      *from_ = body;
      strong_ = fr.u_bodyLight[m].w > 1.5;
    } else {
      *ambient += bodyDirect * max(0.0, body.y);
      if (fr.u_bodyLight[m].w > 1.5 && bodyDirect.y > besideLight_.y) {
        besideLight_ = bodyDirect;
        besideTo_ = body;
      }
    }
  }
  if (besideLight_.y > 0.0) {
    var its_: vec3f = besideLight_;
    var gone_: vec3f = vec3f(0.0);
    mistVeil(high, &its_, &gone_, besideTo_.y);
    besideLight_ = its_;
  }
  // (Through the weather's fog and dust over it: its direct light dimmed, the shade given what they scatter on down; docs/real-sky-plan/05 phase 6.)
  mistVeil(high, direct, ambient, (*from_).y);
  // (And the night's own light, the airglow's and the stars', as the sky's: docs/real-sky-plan/05 phase 5.)
  let north_: vec3f = northernOn_(d) * (fr.u_eye / 3.1415927);
  *ambient += fr.u_night * (fr.u_eye / 3.1415927) + north_;
  // (And the northern lights from their own side, where no other sun is stronger: half a sky wide, with no sharp shade.)
  besideSoft_ = 0.0;
  if (north_.y > besideLight_.y) {
    besideTo_ = carried(northernTo_(d), d, fr.u_chart[1]) * fr.u_chart;
    // (As much on level ground as `ambient` has: draw/shaders/suns_told.wgsl `besideFaces_`.)
    besideLight_ = north_ * (1.6 / (max(besideTo_.y, 0.0) + 0.6));
    besideSoft_ = 1.0;
  }
}

// What the land there is seen to be, its sea and its rivers left out (`drySeen_`), and what those are told by.
struct DrySeen_ { c: vec3f, burnt: vec3f, k: vec4f, summer: f32, now: f32, country: f32, edge: f32, salt: f32, woods: f32, bare: f32, ice: f32, lies: f32, gravel: f32 }
// (Its surface's height, m, how much of a lake's it is, how much of it is sea: `groundAt`'s.)
fn drySeen_(d: vec3f, q: vec3f, high: f32, n: vec3f, px: f32, m: vec4f, w: vec4f, surface: f32, lakes: f32, sea: f32) -> DrySeen_ {
  // Its warmth there over the year: its place's on the map, cooler as it stands higher than the map has it; its rain. The same climate everywhere, the
  // gate's country too, as its trees have it (globe.ts climateAt; docs/LAND_UP_CLOSE_PLAN.md phase 1, the owner's D4: no noise of its own over it).
  let warm: f32 = m.y - fr.u_land.z * (landHigh_ - m.x - fr.u_land.x);
  let rain: f32 = m.z;
  // Its climate there (climate.ts, its first level's): half its year's swing, what its rain's season adds to its dry edge, its driest moment. Its
  // summer's warmth (what trees, snow and sea ice go by), its coldest season's; its rain over Köppen's dry edge.
  let k: vec4f = look_u_climate(asideOf(fr.u_toMap * d), 0.0);
  let summer: f32 = warm + k.x;
  let winter: f32 = warm - k.x;
  let wets: f32 = rain / max(0.02, 0.02 * warm + k.y);
  let country: f32 = 0.6 * mix(lookAt_(20, LOOK20_, q, 97), 0.5, blurred(px, 26000.0)) + 0.4 * mix(lookAt_(21, LOOK21_, q, 98), 0.5, blurred(px, 7300.0));
  // Its covers there, by the chain the land near one goes by (cover.ts coverWeights; biomes.ts biomeAt names them by it): the field that breaks their
  // borders lost where a pixel is wider than a fifth of its largest size (3 km), their borders as wide as a pixel's worth of their margins, and once the
  // field is lost, as wide as it would have broken them (a band some 0.4 of their tolerance each way: what its ragged borders average to over a wide
  // pixel, never a line along the climate); each in its own tones now (cover.ts tonesNow, the near land's), its north's or its south's. (The near land
  // keeps its own shares in the same numbers: given back.)
  let was0_: f32 = cw0_;
  let was1_: f32 = cw1_;
  let was2_: f32 = cw2_;
  let was3_: f32 = cw3_;
  let was4_: f32 = cw4_;
  let was5_: f32 = cw5_;
  let was6_: f32 = cw6_;
  let was7_: f32 = cw7_;
  let was8_: f32 = cw8_;
  let was9_: f32 = cw9_;
  let was10_: f32 = cw10_;
  let was11_: f32 = cw11_;
  let was12_: f32 = cw12_;
  let was13_: f32 = cw13_;
  let was14_: f32 = cw14_;
  let was15_: f32 = cw15_;
  let was16_: f32 = cw16_;
  let was17_: f32 = cw17_;
  let was18_: f32 = cw18_;
  let was19_: f32 = cw19_;
  let was20_: f32 = cw20_;
  let was21_: f32 = cw21_;
  let was22_: f32 = cw22_;
  let was23_: f32 = cw23_;
  let was24_: f32 = cw24_;
  let was25_: f32 = cw25_;
  let was26_: f32 = cw26_;
  let was27_: f32 = cw27_;
  let was28_: f32 = cw28_;
  let was29_: f32 = cw29_;
  let was30_: f32 = cw30_;
  let was31_: f32 = cw31_;
  let lost_: f32 = smoothstep(600.0, 2000.0, px);
  toneQ_ = q;
  let field: f32 = mix(choiceAt(q, px), 0.0, lost_) + farField(d, px);
  let growing: f32 = growingWarmth(warm, k.x);
  // (Its wet ground, by its lakes and on its quiet coasts: wetGround.ts, as the land near one has it.)
  let above_: f32 = overSea(high - fr.u_land.x, step(w.x, -0.5));
  wetLow_ = select(1000.0, high - surface, lakes > 0.5 && w.x > -1000.0);
  wetSoft_ = 0.1 + 0.01 * px;
  wetRun_ = 0.0;
  let up_: f32 = clamp(n.y, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  wetFloor_ = 0.0;
  var t1_: f32;
  if (abs(above_) < 2.4 && wetTan_ < 0.06) {
    t1_ = tideOf(mix(lookAt_(20, LOOK20_, q, 97), 0.5, blurred(px, 26000.0)), wetLow_);
  } else {
    t1_ = 0.0;
  }
  wetTide_ = t1_;
  formsTold_(warm, summer, wets, wetTan_ * wetTan_, wetTan_ * wetTan_);
  formTold_ = formsMean_();
  coverWeights(summer, warm, winter, wets, growing, dryOf(rain, k.z), k.y, 0.0, field, farBordersBy(farBorders(mix(0.002 + 0.6 * px / 1500.0, 0.4, lost_), px, m.w * fr.u_land.y), px, warm, k.y), above_);
  // (What fire laid over them, as the near land has read it for this pixel: fire.ts.)
  if (burns()) {
    fired(warm, wets, field, above_);
  }
  // (Along its rivers in a dry land, its green ribbon, some 130 m either side: so much of a pixel or of its map's cell.)
  let green_: f32 = (1.0 - isBare()) * 0.75 * smoothstep(0.004, 0.012, w.y) * (1.0 - smoothstep(0.8, 1.2, wets)) * smoothstep(4.9, 7.9, growing) * min(1.0, 260.0 / max(px, 1.0)) * (1.0 - smoothstep(0.12, 0.2, wetTan_));
  if (green_ > 0.0) {
    cw0_ *= 1.0 - green_;
    cw1_ *= 1.0 - green_;
    cw2_ *= 1.0 - green_;
    cw3_ *= 1.0 - green_;
    cw4_ *= 1.0 - green_;
    cw5_ *= 1.0 - green_;
    cw6_ *= 1.0 - green_;
    cw7_ *= 1.0 - green_;
    cw8_ *= 1.0 - green_;
    cw9_ *= 1.0 - green_;
    cw10_ *= 1.0 - green_;
    cw11_ *= 1.0 - green_;
    cw12_ *= 1.0 - green_;
    cw13_ *= 1.0 - green_;
    cw14_ *= 1.0 - green_;
    cw15_ *= 1.0 - green_;
    cw16_ *= 1.0 - green_;
    cw17_ *= 1.0 - green_;
    cw18_ *= 1.0 - green_;
    cw19_ *= 1.0 - green_;
    cw20_ *= 1.0 - green_;
    cw21_ *= 1.0 - green_;
    cw22_ *= 1.0 - green_;
    cw23_ *= 1.0 - green_;
    cw24_ *= 1.0 - green_;
    cw25_ *= 1.0 - green_;
    cw26_ *= 1.0 - green_;
    cw27_ *= 1.0 - green_;
    cw28_ *= 1.0 - green_;
    cw29_ *= 1.0 - green_;
    cw30_ *= 1.0 - green_;
    cw31_ *= 1.0 - green_;
    cw29_ += green_;
  }
  toneKinds_ = toneKindsNow_();
  fieldShares_ = fieldSharesNow_();
  toneFar_ = true;
  let north: f32 = smoothstep(-0.05, 0.05, (fr.u_toMap * d).y);
  tonesHere(north);
  let grass: vec3f = tonesNow_[0];
  let leaf: vec3f = tonesNow_[1];
  let soil0_: vec3f = tonesNow_[2];
  stonyBy(n.y, steepOver(n.y, landHigh_), 0.0, farSteepW_);
  let soil: vec3f = varnished_(soil0_) * bareTint(soil0_, fr.u_rock * 0.98, 0.0, 0.0, rain);
  // How much of it is wooded, its woods thinning towards their limit (land.ts woodedAt), its trees standing as the near land's do (turf.ts woodsAt); how
  // much of its open ground is bare soil (no grass: a desert's, the bare grounds', a tundra's patches as they average out).
  let grown_: f32 = grownIn(growing, 0.0, wets, field);
  let trees_: f32 = 1.0 * cw3_ + 1.0 * cw4_ + 0.25 * cw7_ + 1.0 * cw8_ + 0.1 * cw16_ + 1.0 * cw20_ + 0.35 * cw21_ + 0.02 * cw22_ + 1.0 * cw23_ + 0.5 * cw24_ + 0.7 * cw25_ + 0.12 * cw26_ + 1.0 * cw27_ + 0.6 * cw29_ + 0.4 * cw31_;
  let wooded: f32 = max(0.0, trees_ - crownsLess(wets, 0.5)) * crownsGrown(grown_);
  // (Standing as its covers' trees stand, under one roof or in groves (biomeKit.ts stand); where it lies is too small to see from here.)
  let stood_: f32 = woodsBy(q, px, 0.03, standHere(0.0, 0.0, 0.0));
  let woods: f32 = crownsShown(stood_ * wooded, grazes_, 1e9);
  var bareSoil: f32 = cw3_ + cw8_ + cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + 0.07 * cw19_ + cw25_ + cw27_ + cw30_;
  bareSoil = mix(bareSoil, 1.0, 0.8 * stony_);
  floor_ = floorShare(stood_ * wooded, bareSoil) * tideOpen_();
  let tundra_: f32 = 0.08 * cw2_;
  let dry: f32 = cw9_;
  // (Its meadows as the near land's on average (glTrial.ts basesAt: MEADOW_MEAN), under their grass as it is seen past its last tufts (grassSeen.ts); its
  // woods their own trees' crowns (canopy.ts), as they are painted where no tree is drawn; its rock the near land's, its bands' mean.)
  var open: vec3f = mix(grassed(grass * vec3f(0.865, 0.9425, 0.8275), crownUp_, summer, stood_ * trees_ * mix(0.2, 1.0, grown_)), soil, bareSoil);
  open = among(among(open, soil, tundra_), floorNow_(leaf, firShare(warm, field), north), floor_);
  // (Its crowns' colour, and their light in litGround, the near land's own for this pixel, worked out already (glTrial.ts farLand): a second copy of either had made the land's
  // programs 80 % longer to compile. Where the near land has no wood, its canopy's leaves.)
  farCrowns(warm, field, north);
  var c: vec3f = among(open, select(leaf, crown_, crownedBy_ > 0.0), woods);
  let stone: vec3f = fr.u_rock * 0.98;
  // Its bare rock and its ice as covers, as near one (glTrial.ts farLand); what fire laid.
  c = mix(c, stone, cw1_);
  c = mix(c, fr.u_snow, cw0_);
  var t2_: vec3f;
  if (burns()) {
    t2_ = fireLaid();
  } else {
    t2_ = vec3f(0.0);
  }
  let burnt: vec3f = t2_;
  canopyFar_ = woods * (1.0 - cw1_) * (1.0 - cw0_);
  woodsFar_ = wooded;
  cw0_ = was0_;
  cw1_ = was1_;
  cw2_ = was2_;
  cw3_ = was3_;
  cw4_ = was4_;
  cw5_ = was5_;
  cw6_ = was6_;
  cw7_ = was7_;
  cw8_ = was8_;
  cw9_ = was9_;
  cw10_ = was10_;
  cw11_ = was11_;
  cw12_ = was12_;
  cw13_ = was13_;
  cw14_ = was14_;
  cw15_ = was15_;
  cw16_ = was16_;
  cw17_ = was17_;
  cw18_ = was18_;
  cw19_ = was19_;
  cw20_ = was20_;
  cw21_ = was21_;
  cw22_ = was22_;
  cw23_ = was23_;
  cw24_ = was24_;
  cw25_ = was25_;
  cw26_ = was26_;
  cw27_ = was27_;
  cw28_ = was28_;
  cw29_ = was29_;
  cw30_ = was30_;
  cw31_ = was31_;
  let rough: f32 = 260.0 * (mix(lookAt_(15, LOOK15_, q, 45), 0.5, lost(px, 900.0)) - 0.5) + 120.0 * (mix(lookAt_(16, LOOK16_, q, 46), 0.5, lost(px, 230.0)) - 0.5) + farRough(d, px);
  farLinesBy(px);
  // (Its lines as wide as its land rises within a pixel, by its slope there and by how mountainous it is, what is too fine to see of it; and as ragged as its noise had
  // them, once that is lost. Half a pixel's width whatever its land, snow lay thin over every bare height from space; by its slope alone, its lines were a map's.)
  let soft: f32 = 14.0 + length(vec2f(0.5 * px * max(min(wetTan_, 1.0), linesRise(0.03 + 0.12 * m.w, px, m.w * fr.u_land.y)), 90.0 * lost(px, 900.0))) + farRoughLost(px);
  // Bare rock over the trees and on what is too steep for soil, snow over the snow line: by its warmth there (the gate's country by its own).
  let steep: f32 = max(farSteep(steepOver(n.y, landHigh_)), hiddenSteep(m.w * fr.u_land.y, landHigh_, px));
  let bare: f32 = max(smoothstep(-1.0, 1.0, (3.0 - summer - lowland_(landHigh_ + rough) + 0.006 * rough) / linesWide(0.1 + 0.004 * soft)) * (1.0 - isDry()), steep);
  c = mix(c, stone, bare);
  var ice: f32 = smoothstep(-1.0, 1.0, (-1.0 - summer - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough) / linesWide(0.1 + 0.004 * soft));
  // (Without water, its caps alone: where even its summer stays colder than its coldest land's, kit.ts.)
  ice = mix(ice, smoothstep(-1.0, 1.0, (world_.kit_.z - summer) / 1.5), isDry());
  ice = glacierTongues(ice, summer, w.y, m.w * fr.u_land.y, sea, rain, px);
  ice = iceTongues(ice, summer, w.y, m.w * fr.u_land.y, sea);
  if (ice > 0.0) {
    c = mix(c, iceFar_(q, glacierBare_, rain, px, stone), ice);
  }
  if (burns()) {
    c = fireFar(c, burnt);
  }
  // (Its plants are in the season it is now already, as near one: their covers' tones are.)
  let lushWoods: f32 = woods * (1.0 - bare) * (1.0 - ice);
  // And its snow, where its warmth now is under freezing: ragged, less of it on its steep ground, less of it seen on its woods.
  let now: f32 = warm + k.x * mix(fr.u_turned[1].w, fr.u_turned[0].w, north);
  let edge: f32 = linesWide(0.3 + 0.004 * soft);
  // (Without water, a Mars's frost alone, where it is as cold now as its caps are all summer: its year, kit.ts.)
  let lies: f32 = smoothstep(-1.0, 1.0, (mix(-1.0, world_.kit_.z, isDry()) - now - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough) / edge);
  c = mix(clamp(c, vec3f(0.0), vec3f(1.0)), fr.u_snow * 0.97, lies * (1.0 - 0.45 * min(1.0, lushWoods)));
  // Bare gravel: a braided river's bed, a dry fan (docs/TERRAIN_PLAN.md phase 7).
  let gravel: f32 = clamp(w.w, 0.0, 1.0);
  c = mix(c, mix(vec3f(0.6, 0.57, 0.5), soil, 0.35), gravel);
  // A salt lake's white shores and its flats, where the water has gone.
  let salt: f32 = clamp(w.z, 0.0, 1.0);
  c = mix(c, vec3f(0.88, 0.86, 0.8), 0.85 * salt * smoothstep(0.35, 0.9, salt));
  // Its loess (its water's third number under 0: marks.ts): a pale yellow-brown silt, most where little grows on it.
  c = mix(c, vec3f(0.72, 0.64, 0.44), 0.5 * clamp(-w.z, 0.0, 1.0) * (1.0 - 0.6 * woods * (1.0 - dry)) * (1.0 - ice));
  return DrySeen_(c, burnt, k, summer, now, country, edge, salt, woods, bare, ice, lies, gravel);
}

// What it is made of the way d, at the flat place p, so high (m, over the gate's ground), on ground facing n, m its map there: its colour; a: how much of it is
// sea. Its biomes as the land near one has them (the biomes plan's phase 1: one rule on foot, at the gate, on the maps and from space): its covers by
// their chain (cover.ts), each in its own tones now, its woods standing as the near land's (turf.ts woodsAt); bare rock and snow up its mountains.
// (The 3D planet viewer's From space paints by these same rules, system/surface.ts: a change to one is a change to the other.)
fn groundAt(d: vec3f, q: vec3f, high: f32, n: vec3f, px: f32, home: f32, m: vec4f, w: vec4f) -> vec4f {
  // Its sea and its lakes: wherever the ground lies under their surface (docs/TERRAIN_PLAN.md phase 5): the sea's (its surface 0, its level) as it is
  // drawn; a lake's, or none (its surface far under any ground), as its map has it, under the noise drawn over it. (Its shore as sharp as its land rises within a pixel there: hardly on
  // a plain or over a shelf, where the colours of its land showed kilometres out through the shallows, 2026-12-12.)
  let surface: f32 = w.x + fr.u_land.x;
  let lakes: f32 = smoothstep(1.0, 3.0, abs(w.x));
  let sea: f32 = mix(1.0 - smoothstep(-1.0, 1.0, (high - surface) / shoreWide(0.2 + px * mix(0.005, 0.05, min(1.0, 2.0 * m.w)), px, m.w * fr.u_land.y, hilled(m.x), n.y)), 1.0 - smoothstep(-1.0, 1.0, (m.x - w.x) / lakeWide(1.0 + 0.01 * px, px, m.w * fr.u_land.y)), lakes);
  // (All of it sea: none of its land is asked, which the sea was laid over whole. Not in its bakes, whose woods are kept apart.)
  let open: bool = sea >= 1.0 && lakes <= 0.0 && fr.u_globe.w >= 1.5 && bakeWide_ < 0.5;
  var on: DrySeen_;
  var icy: bool = true;
  if (open) {
    canopyFar_ = 0.0;
    woodsFar_ = 0.0;
    let s: Sea_ = seaFirst(d, q, px, n.y, m, w);
    if (s.told) {
      return seaDeep_(s);
    }
    let warm: f32 = m.y - fr.u_land.z * (high - m.x - fr.u_land.x);
    on.k = s.k;
    on.summer = warm + s.k.x;
    on.now = warm + s.season;
    on.country = s.country;
    on.edge = s.edge;
    on.salt = s.salt;
    icy = s.icy;
  } else {
    on = drySeen_(d, q, high, n, px, m, w, surface, lakes, sea);
  }
  // The sea and the lakes: by how deep they are (seaAt), a salt lake's paler and greener; frozen where it is cold all year.
  let seaHas_: vec4f = seaLies(mix(high - surface, m.x - w.x, lakes), on.summer, on.now, on.country, on.edge, lakes, on.salt, px, m, on.k, w, d, q, icy);
  if (open) {
    return vec4f(mix(seaHas_.xyz, fr.u_snow, seaHas_.w), 1.0 - seaHas_.w);
  }
  var c: vec3f = on.c;
  // Its rivers, as wide as they are: over a pixel wider than them, so much of it. Its ice where its water's summer stays under freezing (the map's
  // warmth over water is its surface's: never colder for its depth), its shallows a little sooner.
  let river: f32 = clamp(w.y, 0.0, 1.0) * (1.0 - sea);
  let floes: f32 = seaHas_.w;
  // (A lake's ice clear under its snow, as near: lakeIce.wgsl.)
  let snowed_: f32 = lakeSnowed_(on.summer);
  let still: vec3f = mix(seaHas_.xyz, mix(fr.u_snow, lakeIceOf_(seaHas_.xyz, snowed_), lakes), floes);
  c = mix(c, mix(vec3f(0.06, 0.16, 0.24), fr.u_snow, floes), river);
  canopyFar_ *= (1.0 - on.bare) * (1.0 - on.ice) * (1.0 - min(1.0, on.burnt.x + on.burnt.y + on.burnt.z)) * (1.0 - on.gravel) * (1.0 - on.salt) * (1.0 - river) * (1.0 - sea) * (1.0 - on.lies * (1.0 - 0.45 * min(1.0, on.woods * (1.0 - on.bare) * (1.0 - on.ice))));
  c = farMosaic(c, d, px, on.woods);
  let ponds_: f32 = max(pondsFar(sea + river), thawLeft_(formsBy_.x, wetTan_ * wetTan_, 1000.0) * (1.0 - clamp(sea + river, 0.0, 1.0)));
  canopyFar_ *= 1.0 - ponds_;
  return vec4f(mix(mix(c, mix(seaAt(-4.0), lakeIceOf_(seaAt(-4.0), snowed_), floes), ponds_), still, sea), (sea + river + ponds_) * (1.0 - floes));
}

// The ground or the sea the way d as it is lit (starLitAt), as the eye has it before its curve (asSeen): what it reflects times its light; open_: how much
// of the light reaches it (the land's own shadow, where it is worked out: 1 from the sky's shader).
fn litGround(d: vec3f, q: vec3f, high: f32, n_in: vec3f, px: f32, home: f32, m: vec4f, w: vec4f, look_in: vec3f, open_: f32) -> vec3f {
  var n = n_in;
  var look = look_in;
  look = carried(fr.u_eyeTurn * look, d, fr.u_chart[1]) * fr.u_chart;
  // (Its grass and its crowns by how steeply one looks down on them there.)
  crownUp_ = clamp(look.y, 0.0, 1.0);
  grazes_ = clamp(dot(n, look), 0.0, 1.0);
  return litBy(farGround(d, q, high, n, px, home, m, w), d, high, n, px, look, m, open_);
}

// What is told of the ground or the sea there (g: its colour, how much of it is open water), lit: look, the way to the eye as its ground has its axes.
fn litBy(g: vec4f, d: vec3f, high: f32, n_in: vec3f, px: f32, look: vec3f, m: vec4f, open_: f32) -> vec3f {
  var n = n_in;
  if (fr.u_albedo > 0.5) {
    return g.xyz;
  }
  n = normalize(mix(n, vec3f(0.0, 1.0, 0.0), g.w));
  let falls_: Falls_ = fallsAt_(d, high);
  let from_: vec3f = falls_.to;
  // (In the near land's bands (glTrial.ts, docs/land-up-close-plan/10 R2): as much of the light as it faces, level ground lit as it faces it; the sunlit
  // ground round it lighting what is turned to it, by its own colour. No clouds' shade: none in Play in 3D for now, the owner's request, 2026-12-11.)
  let facing: f32 = dot(n, from_);
  let bands_: f32 = bandsOver(facing, from_.y, px);
  var lit: f32 = max(0.0, 0.5 * smoothstep(-0.1, 0.9, bands_) + 0.3 * smoothstep(-0.05, 0.05, bands_ - 0.18) + 0.3 * smoothstep(-0.05, 0.05, bands_ - 0.5) + 1.10 * (facing - max(bands_, 0.0))) * 0.75 * hiddenShade(m.w * fr.u_land.y, from_.y, px);
  // (An airless world from high up as its dust is, as the other pages' ball of it: docs/real-sky-plan/11 phase 5.)
  if (fr.u_dust.z > 0.0) {
    lit = mix(lit, dustLit(facing, dot(n, look), acos(clamp(dot(look, from_), -1.0, 1.0))), fr.u_dust.z);
  }
  var light: vec3f = falls_.ambient + falls_.direct * lit * open_ * (1.0 - shadeOnFloor(woodsFar_, facing)) + falls_.direct * g.xyz * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  // (Its woods their trees' light, as the near land's: glTrial.ts.)
  if (canopyFar_ > 0.0 && canopy_ > 0.0 && fr.u_dust.z <= 0.0) {
    light = mix(light, crownLit_, canopyFar_);
  }
  var c: vec3f = pageLit(reflects(g.xyz) * light, falls_, lit, n, look, open_);
  if (fr.u_globe.w >= 1.5) {
    // (Its water drawn apart from it: what its top gives back is that one's, pass/water.wgsl.)
    if (g.w <= 0.0 || sunk_ > 0.0) { return c; }
    return seaWaved(c, g.w, d, look, from_, px, step(3.0, high - fr.u_land.x), falls_.ambient, falls_.direct * open_);
  }
  // The star in the sea: its light off the water as off a mirror a little rough (Blinn's, as much light as comes in; Schlick's share of it reflected,
  // 2 % straight down, all of it grazing).
  let sun: vec3f = carried(fr.u_sunAt, d, fr.u_chart[1]) * fr.u_chart;
  if (g.w > 0.0 && sun.y > 0.0) {
    let half_: vec3f = normalize(look + sun);
    let shine: f32 = max(0.0, half_.y);
    let reflected: f32 = 0.02 + 0.98 * pow(1.0 - clamp(dot(look, half_), 0.0, 1.0), 5.0);
    let up: f32 = max(0.0, high - fr.u_land.x) / world_.R_;
    let starLit: vec3f = fr.u_star * fr.u_sunShows * (fr.u_eye / 3.1415927) * sunThrough(up, sun.y);
    c += g.w * reflected * starLit * sun.y * glintBy(6.1 * pow(max(shine, 1e-4), 90.0) + 56.8 * pow(max(shine, 1e-4), 900.0), shine, d, px, look.y, sun.y);
  }
  return c;
}

// What is seen through an air, by what it lets through of it, by colour, and the light it adds (all as `asSeen` gives them).
fn throughAir(c: vec3f, through: vec3f, shines: vec3f) -> vec3f {
  return c * through + shines;
}

// All of the planet and its air the way d (as the planet has it), over what is behind it; px: how much of the way a pixel is.
fn globeOver(behind: vec3f, d: vec3f, px: f32) -> vec3f {
  let up: vec3f = fr.u_frame[1];
  let o: vec3f = up * (1.0 + fr.u_globe.y);
  var air: vec2f = meets(up, d, fr.u_airs.z);
  if (air.x > air.y || air.y <= 0.0) {
    return behind;
  }
  air.x = max(air.x, 0.0);
  let land: vec2f = meets(up, d, world_.globeUnder_ + min(fr.u_globe.y, 0.0));
  let hits: bool = land.x <= land.y && land.x > 0.0;
  var through: vec3f;
  var light: vec3f;
  let inside: bool = length(o) - 1.0 < fr.u_airs.z;
  if (hits) {
    airLight(o, d, air.x, land.x, 16, (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, (length(o) - 1.0))) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, (length(o) - 1.0)))))), &through, &light);
  } else {
    // (Along the limb, closer steps on each side of where the way passes nearest the ground, where its air is thickest: no rings.)
    let mid: f32 = clamp(-dot(o, d), air.x, air.y);
    if (mid - air.x < 1e-7) {
      airLight(o, d, air.x, air.y, 16, 1.7, &through, &light);
    } else {
      var far: vec3f;
      var more: vec3f;
      airLight(o, d, air.x, mid, 12, -1.7, &through, &light);
      airLight(o, d, mid, air.y, 12, 1.7, &far, &more);
      light += through * more;
      through *= far;
    }
  }
  return throughAir(behind, through, asSeen(fr.u_globe.z * light));
}

fn ruggedHere(x: vec3f, m: vec4f) -> f32 {
  return cutBy(same3In(fr.u_wideCell[4], fr.u_wideIn[4] + x / 350000.0, 76), m);
}
