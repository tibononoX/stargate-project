//! uses: lattice, world, sums

// The gullies water and frost cut down every slope (rust-plan/13, N2: "gullies down every slope, branching as they go"), as a rule of the place alone, so that
// they hold at any size and on both sides alike. The idea is Clay John's (2018), Felix Westin's and Rune Skovbo Johansen's (2026: "Fast and Gorgeous Erosion
// Filter"), read as prose and written here from its sums: waves lying across the slope, so that their troughs run down it; each cell's corner has its own
// phase, and the eight round a place are mixed as turns, not as heights, so that a trough bends into the next cell's rather than ending. Each size goes down
// the slope the larger ones left, their gullies' sides too: so small ones run into large ones. Theirs is flat and on squares; ours in the planet's own space,
// on its own lattices, its slope written out whole, and as much of the land over its mean as under it, so that a size lost with distance moves nothing.

// The way up where the land is asked for, told by whoever asks: none, no gullies.
var<private> gullyUp_: vec3f = vec3f(0.0);

// Their lattices, from the widest: some 1,240, 510, 235, 125 and 60 m from trough to trough (`GULLY_TURNS_` to a cell); how deep each size is for its width.
const GULLY_LAT_: array<i32, 5> = array<i32, 5>(11, 12, 20, 6, 21);
const GULLY_DEEP_: array<f32, 5> = array<f32, 5>(0.22, 0.24, 0.22, 0.2, 0.18);
const GULLY_TURNS_: f32 = 1.7;

// The slope of the size read last, as its finer ones run down it: turning over the whole of a trough's foot, not at once.
var<private> gullyWay_: vec3f = vec3f(0.0);

// A slope along the ground alone.
fn along_(g: vec3f) -> vec3f { return g - dot(g, gullyUp_) * gullyUp_; }

// Four corners' own turns, by a number each from 0 to 1: their cosines and their sines, to a thousandth (two parabolas each: any even spread does).
struct Turns_ { c: vec4f, s: vec4f }
fn turnsOf_(h: vec4f) -> Turns_ {
  let x: vec4f = 1.0 - 2.0 * h;
  let y: vec4f = abs(x) - 0.5;
  let s: vec4f = 4.0 * x * (1.0 - abs(x));
  let c: vec4f = 4.0 * y * (1.0 - abs(y));
  return Turns_(c * (0.775 + 0.225 * abs(c)), s * (0.775 + 0.225 * abs(s)));
}

// The same of four angles, in turns, to a hundred-thousandth: half a turn's sine and cosine doubled, all four at once.
fn turnedBy_(t: vec4f) -> Turns_ {
  let x: vec4f = t - floor(t + 0.5);
  let z: vec4f = x * x;
  let s: vec4f = x * (((-0.559435001 * z + 2.54400022) * z - 5.16740577) * z + 3.14159026);
  let c: vec4f = ((-1.22193646 * z + 4.04121234) * z - 4.93393131) * z + 0.999993202;
  return Turns_(1.0 - 2.0 * s * s, 2.0 * s * c);
}

// The waves such cuts are made of, at a place q, so wide from trough to trough, so many `turns` to a cell of the lattice i: lines across the way `across`, along the ground, a metre long.
// How far up each is, from -1 to 1, and how that changes. Even: each corner's phase none or half a turn, so that they are the same across the other way.
struct Wave_ { up: f32, by: vec3f }
fn waveOf_(i: i32, seed: i32, q: vec3f, across: vec3f, wide: f32, turns: f32, even: bool) -> Wave_ {
  let m: mat3x3f = R_ALL_[i];
  let turn: vec3f = wide * turns * turns * (m * across);
  let p: vec3f = lattices.within[i].xyz + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
  let f: vec3f = p - cell;
  let u: vec3f = f * f * (3.0 - 2.0 * f);
  let du: vec3f = 6.0 * f * (1.0 - f);
  // (The eight corners' turns, mixed: its cosine and its sine, and how each changes along the lattice. Each corner's is its own phase, how far the place is from
  // it along `turn`: the place's part and each axis's are the same for all eight, four sines for them in place of eight, and are turned by as they are mixed.)
  let o: vec2i = vec2i(0, 1);
  let hN: vec4f = vec4f(one3(c, seed), one3(c + o.xyx, seed), one3(c + o.xxy, seed), one3(c + o.xyy, seed));
  let hF: vec4f = vec4f(one3(c + o.yxx, seed), one3(c + o.yyx, seed), one3(c + o.yxy, seed), one3(c + o.yyy, seed));
  let near: Turns_ = turnsOf_(select(hN, 0.5 * step(vec4f(0.5), hN), even));
  let far: Turns_ = turnsOf_(select(hF, 0.5 * step(vec4f(0.5), hF), even));
  let by: Turns_ = turnedBy_(vec4f(-turn, dot(f, turn)));
  let xC: vec4f = far.c * by.c.x - far.s * by.s.x - near.c;
  let xS: vec4f = far.c * by.s.x + far.s * by.c.x - near.s;
  let aC: vec4f = near.c + u.x * xC;
  let aS: vec4f = near.s + u.x * xS;
  let yC: vec2f = aC.yw * by.c.y - aS.yw * by.s.y - aC.xz;
  let yS: vec2f = aC.yw * by.s.y + aS.yw * by.c.y - aS.xz;
  let bC: vec2f = aC.xz + u.y * yC;
  let bS: vec2f = aS.xz + u.y * yS;
  let xyC: vec2f = xC.xz + u.y * (xC.yw * by.c.y - xS.yw * by.s.y - xC.xz);
  let xyS: vec2f = xS.xz + u.y * (xC.yw * by.s.y + xS.yw * by.c.y - xS.xz);
  let mC: vec3f = vec3f(xyC.x, yC.x, bC.x);
  let mS: vec3f = vec3f(xyS.x, yS.x, bS.x);
  let hC: vec3f = vec3f(xyC.y, yC.y, bC.y);
  let hS: vec3f = vec3f(xyS.y, yS.y, bS.y);
  let zC: vec3f = hC * by.c.z - hS * by.s.z - mC;
  let zS: vec3f = hC * by.s.z + hS * by.c.z - mS;
  let vC: vec3f = mC + u.z * zC;
  let vS: vec3f = mS + u.z * zS;
  let eC: vec3f = du * vec3f(vC.xy, zC.z);
  let eS: vec3f = du * vec3f(vS.xy, zS.z);
  let C: f32 = vC.z * by.c.w - vS.z * by.s.w;
  let S: f32 = vC.z * by.s.w + vS.z * by.c.w;
  let dC: vec3f = eC * by.c.w - eS * by.s.w - 6.2831853 * S * turn;
  let dS: vec3f = eC * by.s.w + eS * by.c.w + 6.2831853 * C * turn;
  // (Made one long but where the corners cancel out, where a trough ends or forks: there it fades, by one smooth sum, or the finer sizes, which run down
  // this one's slope, would jump where it changed at once, and the land with them: steps of up to 1.7 m, 2026-12-23.)
  let n: f32 = 1.0 / sqrt(C * C + S * S + 0.04);
  let cosine: f32 = C * n;
  let dCos: vec3f = n * dC - (cosine * n * n) * (C * dC + S * dS);
  return Wave_(cosine, transpose(m) * dCos);
}

// One size of them at a place q, the land so steep round it (g, along the ground) and so low among its hills (0 to 1), as a pixel so wide sees them: m over their mean, then their own slope.
fn gulliesOf(k: i32, q: vec3f, g: vec3f, low: f32, px: f32) -> vec4f {
  let i: i32 = GULLY_LAT_[k];
  let wide: f32 = SIZE_ALL_[i] / GULLY_TURNS_;
  let steep: f32 = sqrt(dot(g, g));
  // (And where it comes out on low ground that lies nearly flat, its trough's line goes on as a low rise: the fan of what it carried down.)
  let fan: f32 = 1.5 * low * smoothstep(0.015, 0.05, steep) * (1.0 - smoothstep(0.08, 0.15, steep));
  let much: f32 = world_.gullies_ * spurred_ * (0.35 + 0.65 * calm_) * (smoothstep(0.05, 0.32, steep) - fan) * (1.0 - lost(px, wide));
  gullyWay_ = vec3f(0.0);
  if (much == 0.0) {
    return vec4f(0.0);
  }
  let w: Wave_ = waveOf_(i, 3110 + k, q, cross(gullyUp_, g) / steep, wide, GULLY_TURNS_, false);
  // (A trough sharp at its foot, round between: water cuts down, the slope between creeps. Rounder where it is wet and its soil thick.)
  // (And as wide as what looks can hold: a mesh's points either side of a sharp foot drew it as a saw.)
  let foot: f32 = 0.035 + 0.003 * round_ + 100.0 * (px / wide) * (px / wide);
  // (Its mean over a turn, to a thousandth or two.)
  let mean: f32 = sqrt(0.5 + foot) - 0.0705 / (1.0 + 7.0 * foot);
  let r: f32 = sqrt(0.5 + 0.5 * w.up + foot);
  let deep: f32 = much * GULLY_DEEP_[k] * wide * min(steep, 0.9);
  gullyWay_ = 0.4 * max(deep, 0.0) * w.by;
  return deep * vec4f(r - mean, w.by / (4.0 * r));
}

// How steep those cut last are, squared, one size at a time: what the land's finer sizes are held by.
var<private> gulliesSq_: f32 = 0.0;

// Its sizes from one up to another, each down the slope `way` the ones before it left, which it tells on: what they all add, and their own slope.
fn gulliesCut_(from_: i32, to_: i32, q: vec3f, low: f32, way: ptr<function, vec3f>, px: f32) -> vec4f {
  gulliesSq_ = 0.0;
  var all_: vec4f = vec4f(0.0);
  if (world_.gullies_ <= 0.0 || hilly_() <= 0.0 || gullyUp_.y == 0.0) {
    return all_;
  }
  for (var n: i32 = from_; n < to_ + lattices.zero; n++) {
    let cut: vec4f = gulliesOf(n, q, along_(*way), low, px);
    all_ += cut;
    *way += gullyWay_;
    gulliesSq_ += dot(cut.yzw, cut.yzw);
  }
  return all_;
}

// Its mountains' spurs and the side valleys between them (the owner, 2026-12-22, of the snow's ridges: "The ridges themselves looks kinda weird in the first
// place"): their crests are the folds of a smooth noise, single curled lines on a sheet, which never meet nor branch, and no water or ice makes such.
// Down both sides of each run valleys now, 2.6 km from one to the next: the same waves as the gullies', turned over, so that two sides meet in a sharp
// ridge and a valley's floor is round, as ice leaves them. As much of the land over its mean as under it. (One size of them alone, and none wider: a way
// down that turns within a wave's width curls it, and at 5.3 km they stood in petals round each peak and as combs along each range, 2026-12-23; and well under
// one of them to a cell, whose corners are then near: at one and a half they stood in stars, and at 0.95 a mesh of 64 m drew half as many teeth again; at 0.6 their sides were smooth domes.)
const SPUR_TURNS_: f32 = 0.8;

// How much of its gullies the land has there by its spurs: none on a spur's very ridge, where their way down swings from one side to the other within one's
// width and they stood as thin fins along it, which a mesh drew as a row of teeth.
var<private> spurred_: f32 = 1.0;

// The same by the mountains' crests, 0 on one's top to 1 (relief.wgsl): there the way down turns over a hundred m or two, and a wave that lies across it is swept
// into far finer ones, as deep as the wide: rows of teeth along the ridges on any mesh (2026-12-23). A third of their gullies stay there, or no crest had ribs.
var<private> calm_: f32 = 1.0;

// What they add, m, then their own slope, down the sides of a crest that go down by `down`, not rounded at its top: it only turns about there, and an even
// wave is the same to it, so that a spur and a valley of one side meet the other's over it; half as deep on the crest itself (`off`, 0 on its top to 1), or
// that stood as a row of cones. So rough the land is (`much`, 0 to 1). How steep they are,
// squared, in gulliesSq_: as steep on a ridge's top as on its sides, as a crest's is, or the finer sizes stood whole along it. A little of their own slope
// is added to `way`, what its gullies run down, from a ridge's nearest 600 m on.
fn spursOf(q: vec3f, down_: vec3f, off: f32, much: f32, px: f32, way: ptr<function, vec3f>) -> vec4f {
  gulliesSq_ = 0.0;
  if (much <= 0.0 || gullyUp_.y == 0.0) {
    return vec4f(0.0);
  }
  let down: vec3f = along_(down_);
  let wide: f32 = SIZE_ALL_[11] / SPUR_TURNS_;
  let steep: f32 = sqrt(dot(down, down));
  let deep: f32 = world_.spurs_ * much * (0.5 + 0.5 * off) * smoothstep(0.004, 0.3, steep) * (1.0 - lost(px, wide));
  if (deep <= 0.0) {
    return vec4f(0.0);
  }
  let w: Wave_ = waveOf_(11, 3120, q, cross(gullyUp_, down) / steep, wide, SPUR_TURNS_, true);
  let foot: f32 = 0.04 + 200.0 * (px / wide) * (px / wide);
  let mean: f32 = sqrt(0.5 + foot) - 0.0705 / (1.0 + 7.0 * foot);
  let r: f32 = sqrt(0.5 - 0.5 * w.up + foot);
  gulliesSq_ = 4.84 * (deep / wide) * (deep / wide);
  *way += 0.06 * deep * smoothstep(0.0, 0.6, 1.0 - w.up) * w.by;
  spurred_ = 1.0 - (1.0 - smoothstep(0.0, 0.35, 1.0 - w.up)) * min(1.0, deep / 300.0);
  return vec4f(deep * (mean - r), deep / (4.0 * r) * w.by);
}
