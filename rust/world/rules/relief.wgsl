//! uses: gullies, ledges, lattice, world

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

// How high its rolling hills are for their most, by how mountainous it is: today's higher in mountains; where these have spurs, a tenth of that, for round
// hills of 1.9 km all over their sides were what one saw of them.
fn hillsBy_(land: vec2f) -> f32 {
  let k: f32 = (0.45 + 0.55 * smoothstep(0.0, 0.6, land.x)) * hilly_();
  return select(k, k * (1.0 - 0.9 * smoothstep(0.0, 0.4, land.x)), world_.spurs_ > 0.0);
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
  // (Not as far aside as today where its mountains have spurs: by all of it, a crest curled back on itself.)
  let far: f32 = select(2600.0, 2000.0, world_.spurs_ > 0.0);
  *w = q + far * (vec3f(w0.x, w1.x, w2.x) - 0.5);
  return whole + far * transpose(mat3x3f(w0.yzw, w1.yzw, w2.yzw));
}

// The land's relief as it is laid, size after size: its height, m; its slope; its slope squared, a size at a time (what holds the finer); its way down as its gullies
// run (gullies.wgsl: turning over a crest's whole top, never at once); its mountains' share as rough as its ranges have them (roughBy_), how that
// changes; its crests of 2.1 km there, their slope whole and rounded at their tops.
struct Rise_ { h: f32, g: vec3f, sq: f32, way: vec3f, mx: f32, dmx: vec3f, s: f32, tS: vec3f, gS: vec3f }

// Its largest: its uplands, its ranges, its crests of 5.2 and 2.1 km; what the rest rises about in mean_.
fn risen_(q: vec3f, land: vec2f, px: f32, J: mat3x3f, G0: vec4f, W: ptr<function, array<vec4f, 5>>, z: ptr<function, Rise_>) {
  let Jt: mat3x3f = transpose(J);
  spurred_ = 1.0;
  calm_ = 1.0;
  if (land.y > 0.0) {
    let a: vec4f = crestFrom_((*W)[0], 9000.0, px, J);
    let ta: vec3f = Jt * a.yzw;
    (*z).g += land.y * 420.0 * 0.6 * crestTop_ * ta;
    (*z).way += land.y * 420.0 * 0.6 * crestWide_ * ta;
    let b: vec4f = crestFrom_((*W)[1], 3700.0, px, J);
    let tb: vec3f = Jt * b.yzw;
    (*z).g += land.y * 420.0 * 0.4 * crestTop_ * tb;
    (*z).way += land.y * 420.0 * 0.4 * crestWide_ * tb;
    mean_ = land.y * 420.0 * (0.6 * a.x + 0.4 * b.x - 0.648);
    (*z).h += mean_;
    // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
    (*z).sq += sq_(land.y * 420.0 * 0.6, ta) + sq_(land.y * 420.0 * 0.4, tb);
  }
  if (land.x <= 0.0) {
    return;
  }
  // (Its ranges first, the largest: what the rest is held by.)
  let G: vec4f = crestFrom_(G0, 25600.0, px, J);
  let tG: vec3f = Jt * G.yzw;
  let gG: vec3f = crestTop_ * tG;
  (*z).g += land.x * world_.ranges_ * gG;
  (*z).way += land.x * world_.ranges_ * crestWide_ * tG;
  (*z).h += land.x * world_.ranges_ * (G.x - 0.648);
  mean_ += land.x * world_.ranges_ * (G.x - 0.648);
  (*z).sq += sq_(land.x * world_.ranges_, tG);
  let mx: f32 = land.x * roughBy_(G.x, land);
  let dmx: vec3f = select(vec3f(0.0), land.x * 0.85 * gG, world_.ranges_ > 0.0);
  // (Where its mountains have spurs its crests' folds are three tenths higher, the finer ones three tenths of what they were, about the same mean.)
  let spurred: bool = world_.spurs_ > 0.0;
  let kC: f32 = select(1.0, 1.3, spurred);
  let kS: f32 = select(1.0, 0.3, spurred);
  let C: vec4f = crestFrom_((*W)[2], 5200.0, px, J);
  let r: f32 = C.x;
  let tC: vec3f = Jt * C.yzw;
  let off: f32 = crestWide_;
  let gC: vec3f = crestTop_ * tC;
  var high: f32 = 0.17 + 0.38 * r * r;
  high = select(high, 0.345 + kC * (high - 0.345), spurred);
  (*z).g += mx * 2500.0 * 0.76 * kC * r * gC + 2500.0 * high * dmx;
  (*z).way += mx * 2500.0 * 0.76 * kC * r * crestWide_ * tC;
  (*z).h += mx * 2500.0 * high;
  (*z).sq += sq_(mx * 2500.0 * 0.76 * kC * r, tC);
  // (Its spurs and side valleys down both sides of those: gullies.wgsl.)
  if (spurred) {
    var way: vec3f = (*z).way;
    let cut: vec4f = spursOf(q, mx * 2500.0 * 0.76 * kC * r * tC, off, mx, px, &way);
    (*z).way = way;
    (*z).h += cut.x;
    (*z).g += cut.yzw + cut.x / max(mx, 1e-3) * dmx;
    (*z).sq += gulliesSq_;
  }
  let S: vec4f = crestFrom_((*W)[3], 2100.0, px, J);
  let tS: vec3f = Jt * S.yzw;
  let gS: vec3f = crestTop_ * tS;
  let k: f32 = held_((*z).sq) * kS;
  let sK: f32 = 0.648 + k * (S.x - 0.648);
  (*z).h += mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * sK;
  (*z).g += mx * 2500.0 * 0.25 * (0.7 * sK * gC + (0.3 + 0.7 * r) * k * gS) + 2500.0 * 0.25 * (0.3 + 0.7 * r) * sK * dmx;
  (*z).way += mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k * crestWide_ * tS;
  if (spurred) {
    calm_ = 1.0 - smoothstep(0.0, 0.3, mx) * (1.0 - off * (0.5 + 0.5 * crestWide_));
  }
  (*z).sq += sq_(mx * 2500.0 * 0.25 * 0.7 * sK, tC) + sq_(mx * 2500.0 * 0.25 * (0.3 + 0.7 * r) * k, tS);
  (*z).mx = mx;
  (*z).dmx = dmx;
  (*z).s = S.x;
  (*z).tS = tS;
  (*z).gS = gS;
}

// So many of its gullies, from the widest: laid on it.
fn gullied_(from_: i32, to_: i32, q: vec3f, low: f32, px: f32, z: ptr<function, Rise_>) {
  var way: vec3f = (*z).way;
  let cut: vec4f = gulliesCut_(from_, to_, q, low, &way, px);
  (*z).way = way;
  (*z).h += cut.x;
  (*z).g += cut.yzw;
  (*z).sq += gulliesSq_;
  fineRise_ += cut.x;
}

// Its height over its map's and its slope (m; rise over run) at q, by its lattices as they were read there: as a pixel px wide sees it, its hills one `hills` wide.
fn laid_(q: vec3f, land: vec2f, px: f32, hills: f32, J: mat3x3f, G0: vec4f, Q: ptr<function, array<vec4f, 7>>, W: ptr<function, array<vec4f, 5>>) -> vec4f {
  let hk: f32 = hillsBy_(land);
  mean_ = 0.0;
  let A: vec4f = softFrom_((*Q)[0], 1900.0, hills);
  let o: vec3f = vec3f(0.0);
  var z: Rise_ = Rise_(hk * 400.0 * (A.x - 0.34), hk * 400.0 * A.yzw, sq_(hk * 400.0, A.yzw), hk * 400.0 * A.yzw, land.x, o, 0.0, o, o);
  risen_(q, land, px, J, G0, W, &z);
  // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
  fineRise_ = 0.0;
  // (Its widest gullies first, down its broad slopes; the finer ones down theirs too, once its crests of 860 m and its hills of 620 are there.)
  let low: f32 = 1.0 - smoothstep(0.35, 0.6, select(A.x, z.s, land.x > 0.0));
  gullied_(0, 2, q, low, px, &z);
  let mx: f32 = z.mx;
  if (land.x > 0.0) {
    let B: vec4f = crestFrom_((*W)[4], 860.0, px, J);
    let tB: vec3f = transpose(J) * B.yzw;
    let k: f32 = held_(z.sq);
    let tK: f32 = 0.648 + k * (B.x - 0.648);
    let by: f32 = 0.2 + 0.8 * z.s;
    z.h += mx * 2500.0 * 0.14 * by * tK;
    z.g += mx * 2500.0 * 0.14 * (0.8 * tK * z.gS + by * k * crestTop_ * tB) + 2500.0 * 0.14 * by * tK * z.dmx;
    z.way += mx * 2500.0 * 0.14 * by * k * crestWide_ * tB;
    if (world_.spurs_ > 0.0) {
      calm_ *= 1.0 - 0.5 * smoothstep(0.0, 0.3, mx) * (1.0 - crestWide_);
    }
    z.sq += sq_(mx * 2500.0 * 0.14 * 0.8 * tK, z.tS) + sq_(mx * 2500.0 * 0.14 * by * k, tB);
    fineRise_ += mx * 2500.0 * 0.14 * by * k * (B.x - 0.648);
  }
  let D: vec4f = softFrom_((*Q)[4], 620.0, hills);
  var k: f32 = held_(z.sq);
  z.h += hk * 120.0 * k * (D.x - 0.5);
  z.g += hk * 120.0 * k * D.yzw;
  z.way += hk * 120.0 * k * D.yzw;
  z.sq += sq_(hk * 120.0 * k, D.yzw);
  fineRise_ += hk * 120.0 * k * (D.x - 0.5);
  gullied_(2, 5, q, low, px, &z);
  let F: vec4f = softFrom_((*Q)[6], 210.0, hills);
  // (Its layers of rock, by its height as it is so far: ledges.wgsl; before its finest crests and hills, which break them.)
  let ledge: vec2f = ledgesOf(z.h, dot(z.g, z.g), vec2f(D.x, F.x), px);
  z.h += ledge.x;
  z.g *= 1.0 + ledge.y;
  fineRise_ += ledge.x;
  if (land.x > 0.0) {
    let B: vec4f = crestFrom_((*Q)[5], 340.0, px, mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0));
    k = held_(z.sq);
    z.h += mx * 2500.0 * 0.06 * (0.648 + k * (B.x - 0.648));
    z.g += mx * 2500.0 * 0.06 * k * crestTop_ * B.yzw + 2500.0 * 0.06 * (0.648 + k * (B.x - 0.648)) * z.dmx;
    z.sq += sq_(mx * 2500.0 * 0.06 * k, B.yzw);
    fineRise_ += mx * 2500.0 * 0.06 * k * (B.x - 0.648);
  }
  k = held_(z.sq);
  z.h += hk * 34.0 * k * (F.x - 0.5);
  z.g += hk * 34.0 * k * F.yzw;
  fineRise_ += hk * 34.0 * k * (F.x - 0.5);
  z.sq += sq_(hk * 34.0 * k, F.yzw);
  slopes_ = z.sq;
  // (What it adds to its map's height, less near its sea: shored, which needs what it rises about: reliefAbout.)
  whole_ = z.h;
  mean_ += hk * 64.0 + max(0.0, mx) * 1444.0;
  return vec4f(z.h, z.g);
}

fn reliefOf(q: vec3f, land_: vec2f, px: f32, hills: f32) -> f32 {
  let land: vec2f = land_ * hilly_();
  var Q: array<vec4f, 7>;
  readsQ_(q, land, px, hills, &Q);
  var w: vec3f = q;
  let J: mat3x3f = warped_(q, land, &Q, px, &w);
  var W: array<vec4f, 5>;
  readsW_(w, land, px, &W);
  return laid_(q, land, px, hills, J, rangesRead_(w, land, px), &Q, &W).x;
}

fn reliefAt(q: vec3f, land: vec2f, px: f32) -> f32 {
  return byShore_ * reliefOf(q, land, px, 3.0 * px);
}

// How much higher it stands as a pixel pa wide sees it than as one pb wide does: `reliefAt` for both, each size of it read once where both are warped alike.
fn reliefRise(q: vec3f, land_: vec2f, pa: f32, pb: f32) -> f32 {
  let land: vec2f = land_ * hilly_();
  let least: f32 = min(pa, pb);
  var Q: array<vec4f, 7>;
  readsQ_(q, land, least, 3.0 * least, &Q);
  let alike: bool = lost(pa, 3900.0) == lost(pb, 3900.0);
  var w: vec3f = q;
  var J: mat3x3f;
  var W: array<vec4f, 5>;
  var G0: vec4f;
  var rise: f32 = 0.0;
  for (var way: i32 = 0; way < 2 + lattices.zero; way++) {
    let px: f32 = select(pb, pa, way == 0);
    if (way == 0 || !alike) {
      w = q;
      J = warped_(q, land, &Q, px, &w);
      readsW_(w, land, least, &W);
      G0 = rangesRead_(w, land, least);
    }
    let h: f32 = byShore_ * laid_(q, land, px, 3.0 * px, J, G0, &Q, &W).x;
    rise += select(-h, h, way == 0);
  }
  return rise;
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
  let G0: vec4f = rangesRead_(w, land, min(pa, pb));
  for (var way: i32 = 0; way < 2 + lattices.zero; way++) {
    let g: vec3f = byShore_ * laid_(q, land, select(pb, pa, way == 0), select(hb, ha, way == 0), J, G0, &Q, &W).yzw;
    if (way == 0) {
      slopeSeen_ = g;
    } else {
      slopeHeld_ = g;
    }
  }
}
