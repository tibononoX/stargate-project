//! uses: gullies, lattice, world

var<private> byShore_: f32 = 1.0;

var<private> foot_: f32 = 1.0;

var<private> mean_: f32 = 0.0;

var<private> fineRise_: f32;

var<private> slopes_: f32;

var<private> whole_: f32 = 0.0;

var<private> slopeSeen_: vec3f;

var<private> slopeHeld_: vec3f;

const Q_LAT_: array<i32, 7> = array<i32, 7>(4, 7, 7, 7, 5, 13, 6);

const Q_SEED_: array<i32, 7> = array<i32, 7>(11, 18, 19, 20, 12, 17, 13);

const W_LAT_: array<i32, 5> = array<i32, 5>(8, 9, 10, 11, 12);

const W_SEED_: array<i32, 5> = array<i32, 5>(23, 24, 14, 15, 16);

fn bySea_(over: f32, whole: f32, deep: f32) -> f32 {
  return select(smoothstep(0.0, deep, -over), min(1.0, over / whole), over > 0.0);
}

fn hilled(over: f32) -> f32 {
  return bySea_(over, 150.0, 3000.0);
}

fn formBy(mean: f32, rain: f32, term: f32) {
  let wets: f32 = rain / max(0.02, 0.02 * mean + term);
  round_ = 15.0 * smoothstep(1.0, 2.0, wets) * smoothstep(-2.0, 2.0, mean);
  foot_ = 1.0 - 0.8 * (1.0 - smoothstep(0.4, 0.9, wets));
}

// None of its hills on a small moon, under 300 km (phase 9a; the owner, 2026-12-21: "Do what is realistic"): Phobos, Deimos and the asteroids seen
// close have no rolling land, no ridges and no valleys, which wind, water, ice and the crust's moving make; theirs is craters of every size
// (craters.wgsl) on a dust that softens them, and its finest bumps (made/relief.wgsl fineOf), boulders and dust.
fn hilly_() -> f32 {
  return select(1.0, 0.0, world_.R_ < 300000.0);
}

fn readsQ_(q: vec3f, land: vec2f, px: f32, hills: f32, Q: ptr<function, array<vec4f, 7>>) {
  for (var k: i32 = 0; k < 7 + lattices.zero; k++) {
    let i: i32 = Q_LAT_[k];
    let soft: bool = k == 0 || k == 4 || k == 6;
    let needed: bool = (soft && hilly_() > 0.0) || select(land.x > 0.0 || land.y > 0.0, land.x > 0.0, k == 5);
    var t1_: vec4f;
    if (needed) {
      t1_ = latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], q, Q_SEED_[k], select(px, hills, soft), k);
    } else {
      t1_ = vec4f(0.5, 0.0, 0.0, 0.0);
    }
    (*Q)[k] = t1_;
  }
}

fn readsW_(w: vec3f, land: vec2f, px: f32, W: ptr<function, array<vec4f, 5>>) {
  for (var k: i32 = 0; k < 5 + lattices.zero; k++) {
    let i: i32 = W_LAT_[k];
    var t1_: vec4f;
    if (select(land.x > 0.0, land.y > 0.0, k < 2)) {
      t1_ = latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], w, W_SEED_[k], px, 7 + k);
    } else {
      t1_ = vec4f(0.5, 0.0, 0.0, 0.0);
    }
    (*W)[k] = t1_;
  }
}

// Its mountains' ranges (9b, i; the owner, 2026-12-21: "New layer of relief"): ridges and the valleys between them some 10 to 50 km across, a ridged
// lattice of 25.6 km cells (the lattices' own 17th, a seed of its own), between the map's 120 km cells and the crests of 5 to 9 km. Without them a
// range from 400 km had no sunlit and shaded sides: what gives a range its sides from orbit is its forms of that size. As high over its valleys as
// world_.ranges_ where all is mountains, about their mean (0.648 of a crest), so that the land on the whole stands as high as before.
fn rangesRead_(w: vec3f, land: vec2f, px: f32) -> vec4f {
  if (land.x > 0.0 && world_.ranges_ > 0.0) {
    return latticeIf_(17, R_ALL_[17], SIZE_ALL_[17], w, 3100, px, 12);
  }
  return vec4f(0.5, 0.0, 0.0, 0.0);
}

// How rough its finer crests are there, by its ranges (9b, i): rougher on their ridges, smoother on the valleys' floors, as rough on the whole (0.45
// + 0.85 of the crest's mean of 0.648 is 1): what makes a range seen from orbit, its rugged ridges against its valleys. Today's 1, its ranges none.
fn roughBy_(g: f32, land: vec2f) -> f32 {
  return select(1.0, 0.45 + 0.85 * g, land.x > 0.0 && world_.ranges_ > 0.0);
}

fn held_(sq: f32) -> f32 {
  return 1.0 / (1.0 + 10.0 * sq);
}

fn sq_(k: f32, g: vec3f) -> f32 {
  return k * k * dot(g, g);
}

// Where its crests are read, moved from q by its warps: its place, and its slope back from there (J^T g, J's rows the warps' slopes).
fn warped_(q: vec3f, land: vec2f, Q: ptr<function, array<vec4f, 7>>, px: f32, w: ptr<function, vec3f>) -> mat3x3f {
  let whole: mat3x3f = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
  if (land.x <= 0.0 && land.y <= 0.0) {
    return whole;
  }
  let w0: vec4f = softFrom_((*Q)[1], 3900.0, px);
  let w1: vec4f = softFrom_((*Q)[2], 3900.0, px);
  let w2: vec4f = softFrom_((*Q)[3], 3900.0, px);
  *w = q + 2600.0 * (vec3f(w0.x, w1.x, w2.x) - 0.5);
  return whole + 2600.0 * transpose(mat3x3f(w0.yzw, w1.yzw, w2.yzw));
}

fn reliefOf(q: vec3f, land_: vec2f, px: f32, hills: f32) -> f32 {
  let land: vec2f = land_ * hilly_();
  var Q: array<vec4f, 7>;
  readsQ_(q, land, px, hills, &Q);
  let hk: f32 = (0.45 + 0.55 * smoothstep(0.0, 0.6, land.x)) * hilly_();
  mean_ = 0.0;
  let A: vec4f = softFrom_(Q[0], 1900.0, hills);
  var h: f32 = hk * 400.0 * (A.x - 0.34);
  var sq: f32 = sq_(hk * 400.0, A.yzw);
  // (Its slope as it is so far, which its gullies run down: gullies.wgsl; turning over a crest's whole top.)
  var g: vec3f = hk * 400.0 * A.yzw;
  var r: f32 = 0.0;
  var s: f32 = 0.0;
  var w: vec3f = q;
  let J: mat3x3f = warped_(q, land, &Q, px, &w);
  var C: vec4f = vec4f(0.0);
  var S: vec4f = vec4f(0.0);
  // (Its mountains as rough as its ranges have them there: roughBy_.)
  var mx: f32 = land.x;
  var W: array<vec4f, 5>;
  readsW_(w, land, px, &W);
  if (land.x > 0.0 || land.y > 0.0) {
    if (land.y > 0.0) {
      let a: vec4f = crestFrom_(W[0], 9000.0, px, J);
      g += land.y * 420.0 * 0.6 * crestWide_ * (transpose(J) * a.yzw);
      let b: vec4f = crestFrom_(W[1], 3700.0, px, J);
      g += land.y * 420.0 * 0.4 * crestWide_ * (transpose(J) * b.yzw);
      mean_ = land.y * 420.0 * (0.6 * a.x + 0.4 * b.x - 0.648);
      h += mean_;
      // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
      sq += sq_(land.y * 420.0 * 0.6, transpose(J) * a.yzw) + sq_(land.y * 420.0 * 0.4, transpose(J) * b.yzw);
    }
    if (land.x > 0.0) {
      // (Its ranges first, the largest: what the rest is held by.)
      let G: vec4f = crestFrom_(rangesRead_(w, land, px), 25600.0, px, J);
      g += land.x * world_.ranges_ * crestWide_ * (transpose(J) * G.yzw);
      h += land.x * world_.ranges_ * (G.x - 0.648);
      mean_ += land.x * world_.ranges_ * (G.x - 0.648);
      sq += sq_(land.x * world_.ranges_, transpose(J) * G.yzw);
      mx = land.x * roughBy_(G.x, land);
      C = crestFrom_(W[2], 5200.0, px, J);
      r = C.x;
      g += mx * 2500.0 * 0.76 * r * crestWide_ * (transpose(J) * C.yzw);
      h += mx * 2500.0 * (0.17 + 0.38 * r * r);
      sq += sq_(mx * 2500.0 * 0.76 * r, transpose(J) * C.yzw);
      S = crestFrom_(W[3], 2100.0, px, J);
      s = S.x;
      var k: f32 = held_(sq);
      let sK: f32 = 0.648 + k * (s - 0.648);
      h += mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * sK;
      g += mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k * crestWide_ * (transpose(J) * S.yzw);
      sq += sq_(mx * 2500.0 * 0.25 * 0.7 * sK, transpose(J) * C.yzw) + sq_(mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k, transpose(J) * S.yzw);
    }
  }
  // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
  var B: vec4f = vec4f(0.0);
  var k: f32 = 1.0;
  fineRise_ = 0.0;
  // (Its widest gullies first, down its broad slopes; the finer ones down theirs too, once its crests of 860 m and its hills of 620 are there.)
  let cut0: vec4f = gulliesCut_(0, 2, q, &g, px);
  h += cut0.x;
  fineRise_ += cut0.x;
  sq += gulliesSq_;
  if (land.x > 0.0) {
    B = crestFrom_(W[4], 860.0, px, J);
    k = held_(sq);
    let tK: f32 = 0.648 + k * (B.x - 0.648);
    g += mx * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k * crestWide_ * (transpose(J) * B.yzw);
    h += mx * 2500.0 * 0.14 * (0.2 + 0.8 * s) * tK;
    fineRise_ += mx * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k * (B.x - 0.648);
    sq += sq_(mx * 2500.0 * 0.14 * 0.8 * tK, transpose(J) * S.yzw) + sq_(mx * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k, transpose(J) * B.yzw);
  }
  B = softFrom_(Q[4], 620.0, hills);
  k = held_(sq);
  h += hk * 120.0 * k * (B.x - 0.5);
  fineRise_ += hk * 120.0 * k * (B.x - 0.5);
  sq += sq_(hk * 120.0 * k, B.yzw);
  g += hk * 120.0 * k * B.yzw;
  let cut2: vec4f = gulliesCut_(2, 5, q, &g, px);
  h += cut2.x;
  fineRise_ += cut2.x;
  sq += gulliesSq_;
  if (land.x > 0.0) {
    B = crestFrom_(Q[5], 340.0, px, mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0));
    k = held_(sq);
    h += mx * 2500.0 * 0.06 * (0.648 + k * (B.x - 0.648));
    fineRise_ += mx * 2500.0 * 0.06 * k * (B.x - 0.648);
    sq += sq_(mx * 2500.0 * 0.06 * k, B.yzw);
  }
  B = softFrom_(Q[6], 210.0, hills);
  k = held_(sq);
  h += hk * 34.0 * k * (B.x - 0.5);
  fineRise_ += hk * 34.0 * k * (B.x - 0.5);
  sq += sq_(hk * 34.0 * k, B.yzw);
  slopes_ = sq;
  // (What it adds to its map's height, less near its sea: shored, which needs what it rises about: reliefAbout.)
  whole_ = h;
  mean_ += hk * 64.0 + max(0.0, mx) * 1444.0;
  return h;
}

fn reliefAt(q: vec3f, land: vec2f, px: f32) -> f32 {
  return byShore_ * reliefOf(q, land, px, 3.0 * px);
}

fn reliefSlopes(q: vec3f, land_: vec2f, pa: f32, ha: f32, pb: f32, hb: f32) {
  let land: vec2f = land_ * hilly_();
  var Q: array<vec4f, 7>;
  readsQ_(q, land, min(pa, pb), min(ha, hb), &Q);
  // (Warped as its mesh is, for both: the same crests in the same places.)
  var w: vec3f = q;
  let J: mat3x3f = warped_(q, land, &Q, max(pa, pb), &w);
  var W: array<vec4f, 5>;
  readsW_(w, land, min(pa, pb), &W);
  let Jt: mat3x3f = transpose(J);
  let G0: vec4f = rangesRead_(w, land, min(pa, pb));
  for (var way: i32 = 0; way < 2 + lattices.zero; way++) {
    let px: f32 = select(pb, pa, way == 0);
    let hills: f32 = select(hb, ha, way == 0);
    let hk: f32 = (0.45 + 0.55 * smoothstep(0.0, 0.6, land.x)) * hilly_();
    let A: vec4f = softFrom_(Q[0], 1900.0, hills);
    var g: vec3f = hk * 400.0 * A.yzw;
    // (And as its gullies run down it: reliefOf's, the same.)
    var gd: vec3f = g;
    var sq: f32 = sq_(hk * 400.0, A.yzw);
    var r: f32 = 0.0;
    var s: f32 = 0.0;
    var C: vec4f = vec4f(0.0);
    var S: vec4f = vec4f(0.0);
    var gS: vec3f = vec3f(0.0);
    // (Its mountains as rough as its ranges have them, and that roughness's own slope: roughBy_.)
    var mx: f32 = land.x;
    var dmx: vec3f = vec3f(0.0);
    if (land.x > 0.0 || land.y > 0.0) {
      if (land.y > 0.0) {
        let a: vec4f = crestFrom_(W[0], 9000.0, px, J);
        g += land.y * 420.0 * 0.6 * crestTop_ * (Jt * a.yzw);
        gd += land.y * 420.0 * 0.6 * crestWide_ * (Jt * a.yzw);
        let b: vec4f = crestFrom_(W[1], 3700.0, px, J);
        g += land.y * 420.0 * 0.4 * crestTop_ * (Jt * b.yzw);
        gd += land.y * 420.0 * 0.4 * crestWide_ * (Jt * b.yzw);
        // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
        sq += sq_(land.y * 420.0 * 0.6, Jt * a.yzw) + sq_(land.y * 420.0 * 0.4, Jt * b.yzw);
      }
      if (land.x > 0.0) {
        let G: vec4f = crestFrom_(G0, 25600.0, px, J);
        let gG: vec3f = crestTop_ * (Jt * G.yzw);
        g += land.x * world_.ranges_ * gG;
        gd += land.x * world_.ranges_ * crestWide_ * (Jt * G.yzw);
        sq += sq_(land.x * world_.ranges_, Jt * G.yzw);
        mx = land.x * roughBy_(G.x, land);
        dmx = select(vec3f(0.0), land.x * 0.85 * gG, land.x > 0.0 && world_.ranges_ > 0.0);
        C = crestFrom_(W[2], 5200.0, px, J);
        r = C.x;
        let gC: vec3f = crestTop_ * (Jt * C.yzw);
        g += mx * 2500.0 * 0.76 * r * gC + 2500.0 * (0.17 + 0.38 * r * r) * dmx;
        gd += mx * 2500.0 * 0.76 * r * crestWide_ * (Jt * C.yzw);
        sq += sq_(mx * 2500.0 * 0.76 * r, Jt * C.yzw);
        S = crestFrom_(W[3], 2100.0, px, J);
        s = S.x;
        gS = crestTop_ * (Jt * S.yzw);
        var k: f32 = held_(sq);
        let sK: f32 = 0.648 + k * (s - 0.648);
        gd += mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k * crestWide_ * (Jt * S.yzw);
        g += mx * 2500.0 * 0.25 * (0.7 * sK * gC + (0.3 + 0.7 * r) * k * gS) + 2500.0 * 0.25 * (0.3 + 0.7 * r) * sK * dmx;
        sq += sq_(mx * 2500.0 * 0.25 * 0.7 * sK, Jt * C.yzw) + sq_(mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k, Jt * S.yzw);
      }
    }
    // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
    var B: vec4f = vec4f(0.0);
    var k: f32 = 1.0;
    g += gulliesCut_(0, 2, q, &gd, px).yzw;
    sq += gulliesSq_;
    if (land.x > 0.0) {
      B = crestFrom_(W[4], 860.0, px, J);
      k = held_(sq);
      let tK: f32 = 0.648 + k * (B.x - 0.648);
      gd += mx * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k * crestWide_ * (Jt * B.yzw);
      g += mx * 2500.0 * 0.14 * (0.8 * tK * gS + (0.2 + 0.8 * s) * k * crestTop_ * (Jt * B.yzw)) + 2500.0 * 0.14 * (0.2 + 0.8 * s) * tK * dmx;
      sq += sq_(mx * 2500.0 * 0.14 * 0.8 * tK, Jt * S.yzw) + sq_(mx * 2500.0 * 0.14 * (0.2 + 0.8 * s) * k, Jt * B.yzw);
    }
    B = softFrom_(Q[4], 620.0, hills);
    k = held_(sq);
    g += hk * 120.0 * k * B.yzw;
    gd += hk * 120.0 * k * B.yzw;
    sq += sq_(hk * 120.0 * k, B.yzw);
    g += gulliesCut_(2, 5, q, &gd, px).yzw;
    sq += gulliesSq_;
    if (land.x > 0.0) {
      B = crestFrom_(Q[5], 340.0, px, mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0));
      k = held_(sq);
      g += mx * 2500.0 * 0.06 * k * crestTop_ * B.yzw + 2500.0 * 0.06 * (0.648 + k * (B.x - 0.648)) * dmx;
      sq += sq_(mx * 2500.0 * 0.06 * k, B.yzw);
    }
    B = softFrom_(Q[6], 210.0, hills);
    k = held_(sq);
    g = byShore_ * (g + hk * 34.0 * k * B.yzw);
    if (way == 0) {
      slopeSeen_ = g;
    } else {
      slopeHeld_ = g;
    }
  }
}
