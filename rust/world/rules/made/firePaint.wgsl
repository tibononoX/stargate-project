// Made from the game's shaders by tools/today/modules.mjs.
//! uses: kit, made/blocks, made/cover, made/fire, made/globe, made/ground, made/inputs, made/nearWaterPaint, made/pieces, made/wetGround

// How much of it is sinter, a pool; the light it gives of its own, lit by what is molten.
var<private> sinterK_: f32 = 0.0;

var<private> springK_: f32 = 0.0;

var<private> fireGlow_: vec3f = vec3f(0.0);

// What of it is what the molten rock throws there, before the ground gives it back.
var<private> fireFalls_: vec3f = vec3f(0.0);

fn fireHash(c: vec2f) -> f32 {
  return f32(fireMix(u32(i32(c.x) * 73856093) ^ u32(i32(c.y) * 19349663)) & 0xffffu) / 65535.0;
}

// Plates of crust (cells round scattered middles): how near the crack between two (0 on it), its own number.
fn platesAt(p: vec2f) -> vec2f {
  let c: vec2f = floor(p);
  var a: f32 = 9.0;
  var b: f32 = 9.0;
  var own: f32 = 0.0;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let o: vec2f = c + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let h: f32 = fireHash(o);
    let d: f32 = length(o + vec2f(h, fireHash(o + 57.0)) - p) * (0.75 + 0.5 * fireHash(o + 113.0));
    if (d < a) {
      b = a;
      a = d;
      own = h;
    } else if (d < b) {
      b = d;
    }
  }
  return vec2f(b - a, own);
}

// Before its colours are mixed: its springs' ground, bare and white (no grass, no wood, its crust's texture).
fn groundByFire(px: f32) {
  // (No film of water on a young flow: the wet ground's it lies on shone through its rock, 2026-12-27.)
  filmK_ *= 1.0 - max(0.0, cw30_ - burntAsh_);
  // (None under its sea nor in its lakes.)
  if (fireField_ < -20.0 || (v_at.y - fr.u_land.x < 0.3 && sealess_ < 0.5) || (pieceWater_.x > 0.0 && waterKept())) {
    return;
  }
  sinterK_ = smoothstep(-5.0, 5.0, fireField_);
  // (Its pools shrink as its ground steepens, to nothing.)
  firePool_ -= 2.0 * firePoolWide_ * smoothstep(0.1, 0.18, wetTan_);
  springK_ = smoothstep(0.0, 0.15 + px, firePool_);
  soilC_ = mix(soilC_, vec3f(0.870, 0.850, 0.790), sinterK_);
  saltK_ = max(saltK_, sinterK_);
  bared_ = max(bared_, sinterK_);
  filmK_ = max(filmK_, 0.75 * springK_);
  woodedC_ *= 1.0 - sinterK_;
}

// Its colour c once mixed, px the pixel, m.
// What fire laid there, as the covers' shares have it now: its fresh flows, its old ones, its ash; their colours over the ground c where a pixel is too wide for
// anything finer (fireOver's means).
fn fireLaid() -> vec3f {
  return vec3f(max(0.0, cw30_ - burntAsh_), cw31_, burntAsh_);
}

fn fireFar(c_in: vec3f, laid: vec3f) -> vec3f {
  var c = c_in;
  let rock: vec3f = mix(vec3f(0.170, 0.165, 0.170), vec3f(0.300, 0.285, 0.280), smoothstep(10.0, 1200.0, fireYears_));
  c = mix(c, rock * mix(1.0, clamp(dot(c, vec3f(0.3, 0.5, 0.2)) / 0.3, 0.6, 1.5), 0.35), laid.x);
  c = mix(c, mix(rock * 0.95, vec3f(0.500, 0.530, 0.380), 0.15), laid.y * 0.86);
  c = mix(c, vec3f(0.265, 0.262, 0.268), 0.85 * laid.z);
  return mix(c, vec3f(0.265, 0.262, 0.268), 0.45 * (1.0 - burnt_) * smoothstep(0.1, 0.5, fireAsh_) * (1.0 - smoothstep(15.0, 120.0, fireAshYears_)));
}

// A flow's crust at p, as a pixel px wide shows it: how much of a crack is there, its two sizes of plates' own numbers, how much of each size is seen.
struct Crust_ {
  cracks: f32,
  near: f32,
  wide: f32,
  seenNear: f32,
  seenWide: f32,
}
fn crustAt_(p: vec2f, px: f32, there: bool) -> Crust_ {
  var t1_: vec2f;
  if (px < 0.9 && there) {
    t1_ = platesAt(p / 1.7 + 0.22 * vec2f(rag(p, 0.6, 1.0), rag(p, 0.5, 4.0)));
  } else {
    t1_ = vec2f(1.0, 0.5);
  }
  let near: vec2f = t1_;
  var t2_: vec2f;
  if (px < 5.0 && there) {
    t2_ = platesAt(p / 9.0 + 0.2 * vec2f(rag(p, 2.1, 1.0), rag(p, 1.7, 4.0)));
  } else {
    t2_ = vec2f(1.0, 0.5);
  }
  let wide: vec2f = t2_;
  let seenNear: f32 = 1.0 - smoothstep(0.3, 0.9, px);
  let seenWide: f32 = 1.0 - smoothstep(1.6, 5.0, px);
  let cracks: f32 = max(seenNear * (1.0 - smoothstep(0.02, 0.04 + 0.08 * near.y + 0.5 * px, near.x)), seenWide * (1.0 - smoothstep(0.01, 0.02 + 0.06 * wide.y + 0.1 * px, wide.x)));
  return Crust_(cracks, near.y, wide.y, seenNear, seenWide);
}
// What glows of a living flow, over its rock: `fresh`, how much of it is there.
fn meltGlows_(p: vec2f, px: f32, fresh: f32, crust: Crust_) {
  // Molten: its crust's plates black, its cracks glowing; open melt in pools among them.
  let melt: f32 = smoothstep(0.0, 0.5 + px, fireMolten_) * fresh;
  if (melt > 0.0) {
    // (Rafts of crust and streaks, all drawn out the way it runs, longest in its middle, where it runs fastest.)
    let run_: vec2f = vec2f(lavaOn_.x, 4.5 * lavaAcross_);
    let pools: f32 = 0.9 * (2.0 * lavaSoft_(run_ + 6.0 * rag(p, 8.0, 7.0), 36.0, 89.0) - 1.0) + 0.35 * rag(p, 8.0, 7.0);
    let streaked: f32 = 1.0 - 0.34 * crust.seenWide * smoothstep(0.35, 0.8, lavaSoft_(vec2f(lavaOn_.x, 9.0 * lavaAcross_) + 3.0 * rag(p, 5.0, 3.0), 17.0, 97.0));
    // (Open by its vent, crusted down its length: how much of it is, by how far it has come; torn in long lines beside its banks.)
    let crusted: f32 = mix(-0.55, 0.62, smoothstep(0.0, 0.75, lavaOn_.x / lavaLong_));
    let torn: f32 = 0.55 * (1.0 - smoothstep(0.15, 0.5 + 0.5 * px, abs(fireMolten_ - 1.6 - 1.2 * lavaSoft_(vec2f(lavaOn_.x, sign(lavaAcross_)), 14.0, 71.0))));
    let open: f32 = max(smoothstep(crusted, crusted + 0.35, pools + 0.15 * crust.wide), torn * crust.seenWide);
    let hot: f32 = streaked * max(open, mix(0.12, crust.cracks * (0.35 + 0.65 * smoothstep(-0.5, 0.3, pools)), crust.seenWide));
    // (As bright as it is hot; at night, the eye wide open, never so far past what it bears that all of it goes one white: the hotter, the more it may.)
    let bright: f32 = mix(1200.0, 16000.0, hot * hot) * hot * gate_.lavaOn_.y / 127000.0;
    let most: f32 = 0.05 + 1.9 * hot * hot;
    let glow: vec3f = mix(vec3f(1.0, 0.09, 0.005), vec3f(1.0, 0.4, 0.07), hot * (2.0 - hot)) * (bright * most / (bright + most));
    // (Too far to tell its pools from its crust: their mean.)
    let all_: f32 = mix(1.0, 0.12, smoothstep(0.0, 0.75, lavaOn_.x / lavaLong_)) * 3000.0 * gate_.lavaOn_.y / 127000.0;
    fireGlow_ += mix(glow, vec3f(1.0, 0.3, 0.04) * (all_ * 0.6 / (all_ + 0.6)), smoothstep(4.0, 14.0, px)) * melt;
  }
}
// The same where its rock is read from a ring, which holds none of it (made/near_kept.wgsl).
fn meltOver_(px: f32) {
  if (fireMolten_ > 0.0) {
    // (Across its own channel, not that of the flow asked last.)
    _ = lavaShape_(px);
    meltGlows_(firePlace_, px, max(0.0, cw30_ - burntAsh_), crustAt_(firePlace_, px, true));
  }
}

fn fireOver(c_in: vec3f, px: f32) -> vec3f {
  var c = c_in;
  let p: vec2f = firePlace_;
  if (sinterK_ > 0.0) {
    let life: f32 = 1.0 - isBare();
    let out_: f32 = -firePool_ * mix(2.0, 1.0, life) * (1.0 + 0.45 * rag(p, 1.9, 3.0) + 0.3 * rag(p, 0.7, 5.0)) * 9.0 / (4.0 + firePoolWide_);
    let by: f32 = 0.35 + 0.5 * px;
    var ring: vec3f = mix(mix(vec3f(0.860, 0.820, 0.550), vec3f(0.820, 0.740, 0.260), life), mix(vec3f(0.760, 0.700, 0.550), vec3f(0.800, 0.470, 0.160), life), smoothstep(0.7 - by, 0.7 + by, out_));
    ring = mix(ring, mix(vec3f(0.680, 0.640, 0.580), vec3f(0.500, 0.300, 0.180), life), smoothstep(1.9 - by, 1.9 + by, out_));
    c = mix(c, ring * (0.96 + 0.08 * rag(p, 0.45, 2.0)), sinterK_ * 0.9 * (1.0 - smoothstep(3.8, 6.0, out_)));
    let water: vec3f = mix(vec3f(0.360, 0.680, 0.660), vec3f(0.060, 0.340, 0.520), smoothstep(0.15, 0.6, firePool_ / firePoolWide_));
    c = mix(c, water, springK_);
  }
  let fresh: f32 = max(0.0, cw30_ - burntAsh_);
  let old: f32 = cw31_;
  let ash: f32 = burntAsh_;
  if (fresh + old + ash > 0.001) {
    let crust: Crust_ = crustAt_(p, px, fresh + old > 0.0);
    var rock: vec3f = mix(vec3f(0.170, 0.165, 0.170), vec3f(0.300, 0.285, 0.280), smoothstep(10.0, 1200.0, fireYears_));
    rock *= (0.86 + 0.28 * mix(0.5, crust.wide, crust.seenWide)) * (0.9 + 0.2 * mix(0.5, crust.near, crust.seenNear)) * (1.0 - 0.42 * crust.cracks);
    // (Its splits and its pits: dark, and the first to be green; a living one's clinker black-brown, no sheen, few plates.)
    _ = lavaShape_(px);
    rock *= 1.0 - 0.55 * lavaLow_;
    if (fireYears_ == 0.0) {
      rock = mix(rock, vec3f(0.150, 0.138, 0.134) * (0.7 + 0.6 * mix(0.5, lavaSoft_(p, 0.6, 67.0), crust.seenNear)), 0.8 * (1.0 - smoothstep(-1.0, 1.0, fireMolten_)));
    }
    let own: f32 = dot(c, vec3f(0.3, 0.5, 0.2));
    c = mix(c, rock * mix(1.0, clamp(own / 0.3, 0.6, 1.5), 0.35), fresh * (1.0 - snowNow_));
    // (An old flow's rock shows between its plants, grey with moss and lichen.)
    let shows: f32 = mix(0.86, 0.95 - 0.7 * lavaLow_, 1.0 - smoothstep(1.0, 5.0, px));
    let moss: f32 = mix(0.15, 0.32 * lavaSoft_(p, 9.0, 73.0) * (0.55 + 0.9 * lavaSoft_(p, 2.2, 79.0)), 1.0 - smoothstep(1.0, 5.0, px));
    c = mix(c, mix(rock * 0.95, vec3f(0.500, 0.530, 0.380), moss), old * shows * (1.0 - snowNow_));
    c = mix(c, vec3f(0.265, 0.262, 0.268), 0.85 * ash * (1.0 - snowNow_));
    meltGlows_(p, px, fresh, crust);
  }
  // (A thin fall of ash dusts what still grows round it.)
  c = mix(c, vec3f(0.265, 0.262, 0.268), 0.45 * (1.0 - burnt_) * smoothstep(0.1, 0.5, fireAsh_) * (1.0 - smoothstep(15.0, 120.0, fireAshYears_)) * (1.0 - snowNow_));
  moltenLights_(c);
  return c;
}

// What is molten lights the ground round it, its colour `c`.
fn moltenLights_(c: vec3f) {
  if (fireMolten_ > -90.0) {
    fireFalls_ = vec3f(1.0, 0.36, 0.08) * min(1.6, 0.28 * 3000.0 * gate_.lavaOn_.y / 127000.0) * (1.0 - smoothstep(0.0, 5.0, fireMolten_)) * (1.0 - smoothstep(50.0, 90.0, -fireMolten_)) / (1.0 + pow(max(0.0, -fireMolten_) / 8.0, 2.0));
    fireGlow_ += reflects(c) * fireFalls_;
  }
}
