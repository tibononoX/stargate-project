//! uses: bound, textures/laid_on

// Fallen leaves laid over a ground and over what lies on it (rust-plan/20, part 12): each a piece of a sheet of sixteen at a place, a turn and a size of its own,
// thin, with a little shade under it. Its reader gives `fallenRead(uv, layer, dx, dy)`: a sheet of things' four numbers; its first face the newly fallen, its
// second those that lay a while.

// Four grids askew of one another, a later one over an earlier: how wide a cell is, m, how it is turned. (Chosen, never a table: `laid_on.wgsl`.)
fn fallGrid_(k: i32) -> vec2f {
  switch (k) {
    case 0: { return vec2f(0.148, 0.9); }
    case 1: { return vec2f(0.127, 2.17); }
    case 2: { return vec2f(0.109, 0.23); }
    default: { return vec2f(0.093, 1.61); }
  }
}
// How they drift together at a place, m: 0 thin, 1 thick.
fn fallCrowd_(there: vec2f) -> f32 { return smoothstep(0.3, 0.7, 0.6 * onDrift_(there / 1.9, 95u) + 0.4 * onDrift_(there / 0.55, 96u)); }
// How much of the ground is shed over where so much of it is on the mean: they lie thin between their drifts, and everywhere once there are many.
fn fallSome_(much: f32, crowd: f32) -> f32 { return clamp(much * mix(0.25 + 1.5 * crowd, 1.0, much * much), 0.0, 1.0); }
// How much of a cell one covers, the mean: what it comes to where they are smaller than a pixel.
// (Measured on the painted sheet, near against far, 2026-12-24.)
const FALL_MEAN_: f32 = 0.17;

// A ground's colour with them on it, its slopes too. `lie`: how much of the ground they were shed over, 0 to 1; how many of them are fresh; needles in place of
// leaves (1); `now`: the colour of the leaves on the trees, `floor_` of their floor.
struct Fell_ {
  c: vec3f,
  tilt: vec2f,
}
fn felled_(c_in: vec3f, tilt_in: vec2f, p: vec2f, dx: vec2f, dy: vec2f, px: f32, lie: vec4f, now: vec3f, floor_: vec3f) -> Fell_ {
  var o: Fell_ = Fell_(c_in, tilt_in);
  let needles: bool = lie.z > 0.5;
  let here: f32 = fallSome_(lie.x, fallCrowd_(p));
  // (Four grids; of each the four cells nearest, a leaf's middle anywhere in its own: kept inside them they lay in rows.)
  for (var n: i32 = 0; n < 16; n++) {
    let k: i32 = n / 4;
    let grid: vec2f = fallGrid_(k) * vec2f(select(1.0, 1.25, needles), 1.0);
    let g: vec2f = onSpun_(grid.y) * p;
    let cell: vec2i = vec2i(floor(g / grid.x - 0.5)) + vec2i(n & 1, (n >> 1u) & 1);
    let id: vec2u = vec2u(cell + 1048576);
    let fresh: f32 = clamp(lie.y * (0.55 + 0.25 * f32(k)), 0.0, 1.0);
    // (Far off: their mean.)
    let far: f32 = smoothstep(0.07 * grid.x, 0.3 * grid.x, px);
    let old: vec3f = floor_ * 0.92;
    let new_: vec3f = 1.06 * now;
    if (far > 0.0 && (n & 3) == 0) {
      o.c = mix(o.c, mix(old, new_, fresh), far * here * FALL_MEAN_);
    }
    if (far >= 1.0) {
      continue;
    }
    let one: vec2f = onTwo_(gMixed(vec3u(id, u32(401 + k))));
    if (one.x >= fallSome_(lie.x, 1.0)) {
      continue;
    }
    let two: vec2f = onTwo_(gMixed(vec3u(id, u32(411 + k))));
    let wide: f32 = grid.x * mix(0.74, 1.0, one.y);
    let mid: vec2f = (vec2f(cell) + two) * grid.x;
    if (length(g - mid) > 0.49 * wide || one.x >= fallSome_(lie.x, fallCrowd_(onSpun_(-grid.y) * mid))) {
      continue;
    }
    let own: u32 = gMixed(vec3u(id, u32(421 + k)));
    let hue: vec2f = onTwo_(gMixed(vec3u(id, u32(431 + k))));
    let spun: mat2x2f = onSpun_(6.28318530718 * f32(own & 0xfffu) / 4096.0);
    let at: vec2f = spun * (g - mid) / wide;
    let which: i32 = i32((own >> 12u) & 15u);
    let isNew: bool = f32((own >> 16u) & 0xffu) / 255.0 < fresh;
    let all_: mat2x2f = spun * onSpun_(grid.y);
    let by: f32 = 0.25 / wide;
    let t: vec4f = fallenRead((vec2f(f32(which & 3), f32(which >> 2u)) + 0.5 + at) * 0.25, select(1, 0, isNew), all_ * dx * by, all_ * dy * by);
    // (Soft over a pixel; its shade under it and a little round.)
    let soft: f32 = clamp(3.4 * px / wide, 0.01, 0.2);
    let is: f32 = smoothstep(0.5 - soft, 0.5 + 0.6 * soft, t.y) * (1.0 - far);
    let shade: f32 = smoothstep(0.26, 0.5, t.y) * (1.0 - far) * 0.42;
    // (Each its own: some yellower, some redder and deeper; the old ones browner, a few bleached.)
    let light_: vec3f = vec3f(0.3, 0.55, 0.15);
    var its: vec3f = new_ * mix(vec3f(1.16, 0.84, 0.72), vec3f(0.96, 1.1, 0.95), hue.x) * (0.72 + 0.62 * hue.y);
    if (!isNew) {
      let pale: f32 = step(0.86, hue.x);
      its = mix(old * mix(vec3f(1.1, 0.95, 0.82), vec3f(0.95, 1.0, 1.02), hue.x) * (0.55 + 0.75 * hue.y), vec3f(1.7, 1.55, 1.3) * old, pale);
      its = mix(its, now * dot(its, light_) / max(dot(now, light_), 1e-3), 0.18);
    }
    if (needles) {
      its = mix(its, old * (0.7 + 0.7 * hue.y), 0.5);
    }
    its *= 1.0 + 1.5 * (t.x - 0.5);
    let lean: vec2f = transpose(all_) * (2.0 * t.zw - 1.0) * (select(0.17, 0.05, needles) / ON_RELIEF_);
    o.c = mix(o.c * (1.0 - shade), its, is);
    o.tilt = mix(o.tilt, 0.35 * o.tilt + lean, is);
  }
  return o;
}
