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

// One size of them at a place q, the land so steep round it (g, along the ground) and so low among its hills (0 to 1), as a pixel so wide sees them: m over their mean, then their own slope.
fn gulliesOf(k: i32, q: vec3f, g: vec3f, low: f32, px: f32) -> vec4f {
  let i: i32 = GULLY_LAT_[k];
  let wide: f32 = SIZE_ALL_[i] / GULLY_TURNS_;
  let steep: f32 = sqrt(dot(g, g));
  // (And where it comes out on low ground that lies nearly flat, its trough's line goes on as a low rise: the fan of what it carried down.)
  let fan: f32 = 1.5 * low * smoothstep(0.015, 0.05, steep) * (1.0 - smoothstep(0.08, 0.15, steep));
  let much: f32 = world_.gullies_ * (smoothstep(0.05, 0.32, steep) - fan) * (1.0 - lost(px, wide));
  gullyWay_ = vec3f(0.0);
  if (much == 0.0) {
    return vec4f(0.0);
  }
  let m: mat3x3f = R_ALL_[i];
  let turn: vec3f = 6.2831853 * wide * GULLY_TURNS_ * GULLY_TURNS_ * (m * (cross(gullyUp_, g) / steep));
  let p: vec3f = lattices.within[i].xyz + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
  let f: vec3f = p - cell;
  let u: vec3f = f * f * (3.0 - 2.0 * f);
  let du: vec3f = 6.0 * f * (1.0 - f);
  // (The eight corners' turns, mixed: its cosine and its sine, and how each changes along the lattice.)
  var C: f32 = 0.0;
  var S: f32 = 0.0;
  var dC: vec3f = vec3f(0.0);
  var dS: vec3f = vec3f(0.0);
  for (var j: i32 = 0; j < 8 + lattices.zero; j++) {
    let o: vec3i = vec3i(j & 1, (j >> 1u) & 1, j >> 2u);
    let e: vec3f = vec3f(o);
    let w: vec3f = 1.0 - e + (2.0 * e - 1.0) * u;
    let dw: vec3f = (2.0 * e - 1.0) * du * vec3f(w.y * w.z, w.x * w.z, w.x * w.y);
    let at: vec2f = sinCos_(6.2831853 * one3(c + o, 3110 + k) + dot(f - e, turn));
    let whole: f32 = w.x * w.y * w.z;
    C += whole * at.y;
    S += whole * at.x;
    dC += dw * at.y;
    dS += dw * at.x;
  }
  dC -= S * turn;
  dS += C * turn;
  // (Made one long but where the corners cancel out, where a trough ends or forks.)
  let L: f32 = sqrt(C * C + S * S);
  let n: f32 = max(L, 0.4);
  let cosine: f32 = C / n;
  let dCos: vec3f = select(dC / n, S * (S * dC - C * dS) / (n * n * n), L > 0.4);
  // (A trough sharp at its foot, round between: water cuts down, the slope between creeps. Rounder where it is wet and its soil thick.)
  // (And as wide as what looks can hold: a mesh's points either side of a sharp foot drew it as a saw.)
  let foot: f32 = 0.035 + 0.003 * round_ + 100.0 * (px / wide) * (px / wide);
  // (Its mean over a turn, to a thousandth or two.)
  let mean: f32 = sqrt(0.5 + foot) - 0.0705 / (1.0 + 7.0 * foot);
  let r: f32 = sqrt(0.5 + 0.5 * cosine + foot);
  let deep: f32 = much * GULLY_DEEP_[k] * wide * min(steep, 0.9);
  let way: vec3f = transpose(m) * dCos;
  gullyWay_ = 0.4 * max(deep, 0.0) * way;
  return deep * vec4f(r - mean, way / (4.0 * r));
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
