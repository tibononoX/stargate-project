//! uses: bound, ground/laid, ground/laid_by, shed

// Fallen leaves laid over a ground and over what lies on it (rust-plan/20, part 12): each a piece of a sheet of sixteen at a place, a turn and a size of its own,
// thin, with a little shade under it. Its reader (ground/laid_by.wgsl) gives `fallenRead(uv, old, needles, dx, dy)`: a
// sheet of things' four numbers, the newly fallen ones' or those' that lay a while.

// Four grids askew of one another, a later one over an earlier: how wide a cell is, m, how it is turned. (Chosen, never a table: ground/laid.wgsl.)
fn fallGrid_(k: i32) -> vec2f {
  switch (k) {
    case 0: { return vec2f(0.148, 0.9); }
    case 1: { return vec2f(0.127, 2.17); }
    case 2: { return vec2f(0.109, 0.23); }
    default: { return vec2f(0.093, 1.61); }
  }
}
// How they drift together at a place, m: 0 thin, 1 thick.
// Its mean where they are smaller than a pixel.
fn fallCrowd_(there: vec2f, px: f32) -> f32 {
  let fine: f32 = mix(onDrift_(there / 0.55, 96u), 0.5, smoothstep(0.1, 0.3, px));
  return mix(smoothstep(0.3, 0.7, 0.6 * onDrift_(there / 1.9, 95u) + 0.4 * fine), 0.5, smoothstep(0.35, 1.0, px));
}
// How much of the ground is shed over where so much of it is on the mean: they lie thin between their drifts, and everywhere once there are many.
fn fallSome_(much: f32, crowd: f32) -> f32 { return clamp(much * mix(0.25 + 1.5 * crowd, 1.0, much * much), 0.0, 1.0); }

// A ground's colour with them on it, its slopes too. `lie`: how much of the ground they were shed over, 0 to 1; how many of them are fresh; how many are
// needles; `now`: the colour of the leaves on the trees.
struct Fell_ {
  c: vec3f,
  tilt: vec2f,
}
fn felled_(c_in: vec3f, tilt_in: vec2f, p: vec2f, dx: vec2f, dy: vec2f, px: f32, lie: vec4f, now: vec3f) -> Fell_ {
  var o: Fell_ = Fell_(c_in, tilt_in);
  let here: f32 = fallSome_(lie.x, fallCrowd_(p, px));
  // (On a paler ground than its woods' floor the old ones are paler too, never less than three quarters as light: on pale needles they were nearly black.)
  let light_: vec3f = vec3f(0.3, 0.55, 0.15);
  let old: vec3f = fallOld_() * max(1.0, 0.75 * dot(c_in, light_) / max(dot(fallOld_(), light_), 1e-3));
  let new_: vec3f = fallNew_(now);
  // (All of them too small to be seen: four means, no more.)
  let small: bool = px >= 0.3 * 0.148;
  // (Four grids; of each the four cells nearest, a leaf's middle anywhere in its own: kept inside them they lay in rows.)
  for (var n: i32 = 0; n < select(16, 4, small); n++) {
    let k: i32 = select(n / 4, n, small);
    let grid: vec2f = fallGrid_(k);
    let g: vec2f = onSpun_(grid.y) * p;
    let cell: vec2i = vec2i(floor(g / grid.x - 0.5)) + vec2i(n & 1, (n >> 1u) & 1);
    let id: vec2u = vec2u(cell + 1048576);
    let fresh: f32 = clamp(lie.y * (0.55 + 0.25 * f32(k)), 0.0, 1.0);
    // (Far off: their mean.)
    let far: f32 = smoothstep(0.07 * grid.x, 0.3 * grid.x, px);
    if (far > 0.0 && (small || (n & 3) == 0)) {
      o.c = mix(o.c * (1.0 - FALL_SHADE_ * far * here), mix(old, new_, fresh), far * here * FALL_MEAN_);
    }
    if (far >= 1.0) {
      continue;
    }
    let one: vec2f = onTwo_(gMixed(vec3u(id, u32(401 + k))));
    if (one.x >= fallSome_(lie.x, 1.0)) {
      continue;
    }
    let two: vec2f = onTwo_(gMixed(vec3u(id, u32(411 + k))));
    let whole: f32 = grid.x * mix(0.74, 1.0, one.y);
    let mid: vec2f = (vec2f(cell) + two) * grid.x;
    let some: f32 = fallSome_(lie.x, fallCrowd_(onSpun_(-grid.y) * mid, px));
    if (length(g - mid) > 0.49 * whole || one.x >= some) {
      continue;
    }
    let own: u32 = gMixed(vec3u(id, u32(421 + k)));
    let hue: vec2f = onTwo_(gMixed(vec3u(id, u32(431 + k))));
    let spun: mat2x2f = onSpun_(6.28318530718 * f32(own & 0xfffu) / 4096.0);
    let which: i32 = i32((own >> 12u) & 15u);
    let needle_: f32 = 0.03 + 0.94 * f32(own >> 24u) / 255.0;
    let needles: bool = needle_ < lie.z;
    let isNew: bool = f32((own >> 16u) & 0xffu) / 255.0 < fresh;
    // (How many lie changes from place to place, and what they are: the last of them to lie there are smaller, down to nothing, or they were cut across, half of each.)
    let wide: f32 = whole * max(0.02, smoothstep(0.0, 0.14, (some - one.x) / some) * smoothstep(0.0, 0.03, abs(needle_ - lie.z)));
    let at: vec2f = spun * (g - mid) / wide;
    if (length(at) > 0.49) {
      continue;
    }
    let all_: mat2x2f = spun * onSpun_(grid.y);
    let by: f32 = 0.25 / wide;
    let t: vec4f = fallenRead((vec2f(f32(which & 3), f32(which >> 2u)) + 0.5 + at) * 0.25, select(1, 0, isNew), needles, all_ * dx * by, all_ * dy * by);
    // (Soft over a pixel; its shade under it and a little round.)
    let soft: f32 = clamp(3.4 * px / wide, 0.01, 0.2);
    // (A few points wide, its outline is lost in its sheet's mean, lower: seen from lower down, or a ring of the ground was 7 % darker than those round it.)
    let rim: f32 = 0.5 - 0.14 * smoothstep(0.06, 0.2, px / wide);
    let is: f32 = smoothstep(rim - soft, rim + 0.6 * soft, t.y) * (1.0 - far);
    let shade: f32 = smoothstep(0.26, 0.5, t.y) * (1.0 - far) * 0.42;
    // (Each its own: some yellower, some redder and deeper; the old ones browner, a few bleached; none so dark as to be a black spot.)
    var its: vec3f = new_ * mix(vec3f(1.16, 0.84, 0.72), vec3f(0.96, 1.1, 0.95), hue.x) * (0.72 + 0.62 * hue.y);
    if (!isNew) {
      let pale: f32 = step(0.86, hue.x);
      its = mix(old * mix(vec3f(1.1, 0.95, 0.82), vec3f(0.95, 1.0, 1.02), hue.x) * (0.76 + 0.38 * hue.y), vec3f(1.7, 1.55, 1.3) * old, pale);
      its = mix(its, now * dot(its, light_) / max(dot(now, light_), 1e-3), 0.18);
    }
    if (needles) {
      its = mix(its, old * (0.7 + 0.7 * hue.y), 0.5);
    }
    its *= 1.0 + select(1.0, 1.5, isNew) * (t.x - 0.5);
    let lean: vec2f = transpose(all_) * (2.0 * t.zw - 1.0) * (select(select(0.11, 0.17, isNew), 0.05, needles) / ON_RELIEF_);
    o.c = mix(o.c * (1.0 - shade), its, is);
    o.tilt = mix(o.tilt, 0.35 * o.tilt + lean, is);
  }
  return o;
}
