//! uses: bound, farPages, fieldsSeen, landTone, lattice, made/blocks, made/cover, made/globe, made/look, north, relief, sheet, soils, winds, world

// From high up (plan, part 11, A2 and A3), behind a switch (fr.u_globe.w, 2 more than it is) till the owner has seen it: what is too fine to see of the land is not dropped,
// its effect is kept. The land's big forms (its crests of 2 to 9 km, up to 2,500 m high where it is all mountains) are lost to a pixel wider than
// they are; how steep they are on the whole is known from how mountainous its map says the land is (measured over 200,000 places of a world:
// a root mean square slope of 0.106 + 0.45 of it, the slopes' own mean 0.65 of it less 0.096, spread by 0.14).

// How much of the land's big forms a pixel so wide, m, no longer shows.
fn hiddenForms(px: f32) -> f32 {
  return step(1.5, fr.u_globe.w) * smoothstep(800.0, 6000.0, px);
}

// The share of such land too steep for soil, so high over the gate's ground: what the near land shows as bare rock on its steep sides.
fn hiddenSteep(mountains: f32, high: f32, px: f32) -> f32 {
  let ny: f32 = clamp(0.81 + 0.00003 * (high - fr.u_sea - 1000.0) * (1.0 - isDry()), 0.3, 0.995);
  let t: f32 = sqrt(1.0 - ny * ny) / ny;
  let mid: f32 = 0.65 * mountains - 0.096;
  return hiddenForms(px) * (1.0 - smoothstep(mid - 0.28, mid + 0.28, t));
}

// How much of the star's light such land keeps, the star so high over it (the sine of its height): its slopes shade one another as it gets low
// (Smith's, for slopes spread as a bell).
fn hiddenShade(mountains: f32, sun: f32, px: f32) -> f32 {
  let spread: f32 = (0.106 + 0.45 * mountains) * sqrt(hiddenForms(px));
  let mu: f32 = clamp(sun, 0.0, 0.9999);
  let a: f32 = mu / sqrt(1.0 - mu * mu) / max(1.4142 * spread, 1e-4);
  return select((3.535 * a + 2.181 * a * a) / (1.0 + 2.276 * a + 2.577 * a * a), 1.0, a >= 1.6);
}

// One planet from space to the ground (part 11, "The rule"; 9b, n), behind the same switch: how high the far land is, for its warmth, so its snow and its
// sea's ice, is its height as its map's levels and its relief within a pixel have it (own), not the points of the piece it is drawn on (drawn), once those
// are too far apart (apart, m) to hold its big forms; and under its sea always, whose warmth is its surface's. From 3,000 km a piece's points are some 20
// to 40 km apart, a height at each, the land between them straight, which the next piece down, twice as fine, has otherwise; under the sea a coarse
// piece's points lie 100 to 1,000 m under its surface, not on its floor, and the lapse rate made the sea that much colder: snow and sea ice came and
// went with each piece split, the levels' own heights agreeing (the pop flight's --pops-finer, 2026-12-21).
fn farHigh(drawn: f32, own: f32, apart: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return drawn;
  }
  return mix(drawn, own, max(smoothstep(600.0, 2500.0, apart), step(own, fr.u_land.x)));
}

// Haze by place (part 11, B2), behind the same switch: one air lies over the world, its gases and dust its own, and of its haze only the share that
// is everywhere (the processor's air_layers_everywhere, by rules light/atmosphere.rs haze_everywhere: a quarter up to a haze of 0.2, the Earth's clean
// air, some 0.045 at 550 nm on world 3000; all of it from 0.5, a Titan's, which fills its air). The rest lies low where the climate puts it, as the
// Earth's does: a layer of 1.5 km over the sea, high plateaus and peaks out of it, as many times the share's column as the place has of it. Warm
// air holds more water (some 7 % more a degree, Clausius and Clapeyron's), and haze grows on it where it is wet: thick over warm wet lowland (some
// 0.3 at 550 nm in all), thin over cold or dry ground (near the share's alone), a little over the sea (its salt); over hot dry land, dust (tan, some
// 0.3 more). On the Earth's land some 0.12 to 0.15 on the whole. In the far air's picture the land reads (pass_air sets airPlaced_) along each way;
// in the near air on foot as it is where the eye is (nearPlaced). The sky's light, its picture and the eye's metering take the share alone.
var<private> airPlaced_: bool = false;
// The layer's scale height, m.
const HAZE_LOW_: f32 = 1500.0;

// The rest of the haze, so many times the share's: the card knows the share by how high the haze reaches over the gas (0.5 times up to a haze of
// 0.2, 2 times at 0.8: air_layers), as the processor's haze_everywhere has it.
fn hazeRest() -> f32 {
  let lifted: f32 = clamp((fr.u_airs2.x / max(fr.u_airs.x, 1e-12) - 0.5) / 1.5, 0.0, 1.0);
  return 1.0 / mix(0.25, 1.0, smoothstep(0.0, 0.5, lifted)) - 1.0;
}

// Over a place of the land's frame (way, from the planet's middle): the low haze's column there, so many times the share's; how many times its own
// dust there is there.
fn hazePlaced(way: vec3f) -> vec2f {
  let d: vec3f = fr.u_toMap * normalize(way);
  let m: vec4f = look_u_map(d, 0.0);
  let k: vec4f = look_u_climate(d, 0.0);
  let wets: f32 = m.z / max(0.02, 0.02 * m.y + k.y);
  let vapour: f32 = exp(0.07 * (clamp(m.y, -30.0, 35.0) - 15.0));
  let sea: f32 = smoothstep(20.0, -20.0, m.x);
  let land: f32 = min(1.6, 0.6 * mix(0.3, 1.0, smoothstep(0.3, 1.5, wets)) * vapour);
  let rest: f32 = hazeRest() * mix(land, 0.25 * sqrt(vapour), sea);
  // (Dust: up to some 0.3 at 550 nm more over hot dry land, at most 9 times the world's own.)
  let desert: f32 = (1.0 - smoothstep(0.4, 1.0, wets)) * smoothstep(5.0, 20.0, m.y) * (1.0 - 0.7 * sea);
  let dust: f32 = fr.u_dustTakes.y * fr.u_airs.y;
  return vec2f(rest, 1.0 + desert * min(8.0, 0.3 / max(dust, 1e-4)));
}

// How thick the low haze is so high (radii over the gate's ground), per the share's at its foot.
fn hazeLow(high: f32) -> f32 {
  return (fr.u_airs2.x * world_.R_ / HAZE_LOW_) * exp(-max(high * world_.R_ - fr.u_sea, -200.0) / HAZE_LOW_);
}

fn placedDensities(at: vec3f, high: f32) -> vec4f {
  var n: vec4f = densities(high);
  if (fr.u_globe.w < 1.5 || !airPlaced_) {
    return n;
  }
  let p: vec2f = hazePlaced(at);
  n.z = (n.z + p.x * hazeLow(high)) * HAZE_ON_LAND_;
  n.y *= p.y * HAZE_ON_LAND_;
  return n;
}

// No haze over the land for now (the owner, 2026-12-22: "no haze until weather is being worked on"; world/src/sky/mod.rs `HAZE_ON_LAND`, the same),
// behind the same switch: the land seen through its air's gas alone, near and far, from space to the ground; none of its haze, its dust, the
// weather's fog (none told: world/src/sky/hour.rs) or the low mist (`hazeOnLand`). The sky's own picture keeps them.
const HAZE_ON_LAND_: f32 = 0.0;

// How much of the haze over the land is seen: today's all of it.
fn hazeOnLand() -> f32 {
  return select(1.0, HAZE_ON_LAND_, fr.u_globe.w >= 1.5);
}

// The near air's, on foot: what the haze and dust where the eye is take a metre more, on the whole along a way from h0 to h1 (m over the gate's
// ground), its dust as thick as dust is on it.
fn nearPlaced(h0: f32, h1: f32, dust: f32) -> vec3f {
  if (fr.u_globe.w < 1.5) {
    return vec3f(0.0);
  }
  let p: vec2f = hazePlaced(fr.u_frame[1]);
  let l0: f32 = hazeLow(h0 / world_.R_);
  let l1: f32 = hazeLow(h1 / world_.R_);
  let low: f32 = select(HAZE_LOW_ * (l0 - l1) / (h1 - h0), l0, abs(h1 - h0) < 1.0);
  return fr.u_hazeHaze * p.x * low + fr.u_hazeDust * dust * (p.y - 1.0);
}

// Depth (part 11, B5), behind the same switch: the far air's picture (pass_air) sums each way in 16 steps where it had 8, closer together where
// the air is thickest, at the lower end of the way (the land below the eye: its far end; above it: the eye's), even where the two are as high.
fn tableSteps() -> i32 {
  return select(8, 16, fr.u_globe.w >= 1.5);
}

fn tableLean(dh: f32) -> f32 {
  return select(-1.0, 1.0, dh >= 0.0) * (1.0 + 0.6 * smoothstep(0.0, 1500.0, abs(dh)));
}

// One air from outside to inside (part 11, B6), behind the same switch: while one flies, at any height, the land's air is the far air's sum, the
// sky's and the planet's from space own (the picture of it, made each frame from the ground up), in place of the near air's Koschmieder's law by the
// sky's colour; what is nearer than its nearest (300 m) has so much of it. The weather's fog and dust and the gate country's low mist on it, as
// before. On foot, and without the switch, the near air's as it was.
fn airWhole(at: vec3f, way: vec3f, off: f32, weather: vec2f, low: f32, behind: vec3f, through: ptr<function, vec3f>, own: ptr<function, vec3f>) {
  if (fr.u_globe.w < 1.5 || fr.u_farAir.w < 0.5) {
    return;
  }
  var t: vec3f;
  var l: vec3f;
  airTo(way, off, at.y, &t, &l);
  let s: f32 = clamp(off / exp2(fr.u_farAir.x), 0.0, 1.0);
  let rest: f32 = weather.x + weather.y + low;
  let veil: f32 = exp(-rest);
  let restLight: vec3f = (fr.u_mistFog * weather.x + fr.u_mistDust * weather.y + behind * low) / max(rest, 1e-7) * (1.0 - veil);
  *through = pow(max(t, vec3f(1e-6)), vec3f(s)) * veil;
  *own = fr.u_globe.z * l * s * veil + restLight;
}

// The land's air from outside the air, behind the same switch (the owner, 2026-12-21, of the planet's night side seen from its moon: "That shadow
// doesn't look right"). The far air's picture has 96 ways round and 64 distances; from far off the whole planet lies within a few of them, and the
// lit air's light was spread past the day's edge over the night side: over world 3000 (6,800 km round) from 40,000 km a wide grey band, from
// 200,000 km lit patches; from 3,000 km none, from 6,800 km hardly. From as high as the planet's radius each pixel sums its own way as the picture
// does (its steps, its lean, the haze by place), all of them from twice that, where the planet is small enough for that to cost little: 0.35 ms
// more from 40,000 km at 2560 x 1440, where it would be 7 ms more with the land filling the window (from 120 or 400 km).
// In 8 steps, not the picture's 16 (2026-12-24): from up there no way to the land runs far through the thick of the air but at the very rim, and the
// planet comes out the same, by day, by night and across the day's edge, from 9,000, 14,000 and 40,000 km (1.1, 0.7 and 0.1 ms less).
const SEEN_STEPS_: i32 = 8;

fn airToSeen(way: vec3f, off: f32, high: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  airTo(way, off, high, through, light);
  let k: f32 = step(1.5, fr.u_globe.w) * smoothstep(1.0, 2.0, fr.u_globe.y);
  if (k <= 0.0) {
    return;
  }
  let to: vec3f = fr.u_frame * way;
  let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
  var t: vec3f;
  var l: vec3f;
  let was: bool = airPlaced_;
  airPlaced_ = true;
  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, SEEN_STEPS_, tableLean(high - fr.u_globe.y * world_.R_), &t, &l);
  airPlaced_ = was;
  *through = mix(*through, t, k);
  *light = mix(*light, l, k);
}

// Borders as they are (part 11, A4), behind the same switch. A smooth noise the planet's own, at p (in its cells), number n: what the far land's
// patches are made of.
fn farNoise(p: vec3f, n: i32) -> f32 {
  let cell: vec3f = floor(p);
  let i: vec3i = vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  let a: vec4f = vec4f(lookHash_(i, n), lookHash_(i + vec3i(1, 0, 0), n), lookHash_(i + vec3i(0, 1, 0), n), lookHash_(i + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(lookHash_(i + vec3i(0, 0, 1), n), lookHash_(i + vec3i(1, 0, 1), n), lookHash_(i + vec3i(0, 1, 1), n), lookHash_(i + vec3i(1, 1, 1), n));
  let e: vec4f = mix(a, b, f.z);
  return mix(mix(e.x, e.y, f.x), mix(e.z, e.w, f.x), f.y);
}

// How wide a cover's border is, s (in its margins: 1.5 °C each), once the land's heights within a pixel so wide, m, are more than one: its covers
// lie by height in its valleys and on its ridges, so a wide pixel holds them all by how much of it is so high (the land's big forms, some 150 m on a
// plain to 1,050 m where it is all mountains, as warm as the air is that much higher or lower).
fn farBorders(s: f32, px: f32, mountains: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return s;
  }
  let spread: f32 = fr.u_land.z * hiddenForms(px) * (150.0 + 900.0 * mountains) / 1.5;
  return sqrt(s * s + spread * spread);
}

// What the snow, the ice and the bare rock end by, m of height (with today's roughness of 230 m and 900 m): the land's own lie at 6, 24 and 80 km,
// so that their edges are ragged at every distance, never the map's cells (120 km); where a pixel is too wide for them, how much wider their edge
// (`farRoughLost`). The covers' borders go by the same, as much warmer or colder (`farField`).
fn farRough(d: vec3f, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return 0.0;
  }
  var r: vec3f;
  if (told_) {
    r = toldRough_;
  } else {
    r = roughOf(d);
  }
  return 500.0 * r.x * (1.0 - lost(px, 80000.0)) + 380.0 * r.y * (1.0 - lost(px, 24000.0)) + 170.0 * r.z * (1.0 - lost(px, 6500.0));
}

// Its three sizes there, 80, 24 and 6.5 km, nothing lost.
fn roughOf(d: vec3f) -> vec3f {
  let p: vec3f = fr.u_toMap * d * (world_.R_ / 80000.0);
  return vec3f(farNoise(p, 7100) - 0.5, farNoise(3.3 * p + 0.5, 7101) - 0.5, farNoise(12.3 * p + 0.25, 7102) - 0.5);
}

fn farRoughLost(px: f32) -> f32 {
  return step(1.5, fr.u_globe.w) * (125.0 * lost(px, 80000.0) + 95.0 * lost(px, 24000.0) + 42.0 * lost(px, 6500.0));
}

// The same in the covers' margins (1.5 °C each; 0.005 °C a m of it, as the snow's).
fn farField(d: vec3f, px: f32) -> f32 {
  return farRough(d, px) * 0.005 / 1.5;
}

// The near land's the same (9b, b): its covers' borders, its snow's and bare rock's lines and what grows and lies by them as ragged as the far land's,
// at 6, 24 and 80 km (`farRough` and `farField` at no width), so that they meet where the near land hands over to the far, as the far land's own
// pixels. Its way from the planet's middle: the near ground's pixels', told before its covers are read; the trees' and the ground's rules have
// theirs. Their frames on the processor told the switch as the card's are (world/src/patch/mod.rs `from_high`).
var<private> nearWay_: vec3f = vec3f(0.0, 1.0, 0.0);

// Ice ends in tongues down valleys: a glacier fills its valley, some 25 times as wide as the river it gives (so much of a pixel), down to where the
// summer is some 6 °C warmer than where ice lies (900 m lower), in mountains. A world with real glaciers has its own (glaciers.wgsl, 9b o).
fn iceTongues(ice: f32, summer: f32, river: f32, mountains: f32, sea: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || world_.glaciers_ > 0.0) {
    return ice;
  }
  let tongue: f32 = clamp(25.0 * river, 0.0, 1.0) * (1.0 - smoothstep(-1.0, 5.0, summer)) * smoothstep(0.15, 0.45, mountains) * (1.0 - sea);
  return max(ice, tongue);
}

const FLOE_LAT_: array<i32, 5> = array<i32, 5>(19, 20, 21, 22, 3);

// And in floes on the sea: t, how far into the ice (1 and -1 today's edge's ends), today, today's share: the ice breaks into floes of 9 km
// in fields of 60, over a band as wide, more of them the further in; too small to see, the share of them. Nearer (9b, b: floes as from afar, near), each
// one's edge breaks into pieces of 1.6 km, 400, 100, 25 and 3 m (the relief's lattices, exact near the eye), sharp once a pixel shows them: till then its edge is as soft as they make it, so that from afar
// it is as it was. Without them a floe seen from under some 30 km was a white blur 700 m wide at its rim.
// sea: how much of a sea's it is, 0 on a lake.
fn floesBy(today: f32, t: f32, d: vec3f, q: vec3f, px: f32, sea: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  return floesOf_(t, d, q, px, sea);
}

// How far into its ice, of that field, a sheet of the sea's is still broken into floes, and as far out of it they lie: some km.
const FLOE_RIM_: f32 = 0.2;
// One size of a rim's floes, so many cells to the sheet's: how much of a pixel at p is one's. at_: how far into the ice, -1 to 1: each floe grows from nothing at an `at_` of its own, all of
// them whole and closed up at 1. (Grown, never there or not by its pixel's `at_`: that cut floes along a line.)
fn rimFloes_(p: vec2f, n: i32, at_: f32, salt: i32, px: f32) -> f32 {
  if (at_ <= -1.0) {
    return 0.0;
  }
  let wide: f32 = SHEET_ / f32(n);
  let g: vec2f = p / wide + 0.3 * (sheetSoft_(p, 4 * n, salt + 1) - 0.5);
  let o: vec2f = floor(g);
  let c: vec2i = sheetCell_.xy * n + vec2i(o);
  var first: f32 = 9.0;
  var second: f32 = 9.0;
  var whose: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let k: vec2i = vec2i(i % 3 - 1, i / 3 - 1);
    let r: vec4f = sheetFour_(c + k, salt);
    let off: f32 = length(vec2f(k) + 0.5 + 0.8 * (r.xy - 0.5) - (g - o));
    if (off < first) {
      second = first;
      first = off;
      whose = r.z;
    } else {
      second = min(second, off);
    }
  }
  let grown: f32 = clamp((at_ + 1.0 - 1.4 * whose) / 0.6, 0.0, 1.0);
  let gap: f32 = 0.5 * (1.0 - grown) + 0.03 * (1.0 - at_) - 0.1 * smoothstep(0.7, 1.0, at_);
  let soft: f32 = 0.2 + 0.7 * px;
  return step(1e-3, grown) * smoothstep(-soft, soft, (0.5 * (second - first) - gap) * wide);
}

// The same whatever the switch. (A sea's sheet breaks into floes along its rim, of 340 m, 80 and 20, the smaller between the greater, and they lie loose off it. By its field's one line it ended
// in a clean edge on open water, km of it: ticket 242. From where a pixel no longer shows them, that line, which has as much ice on either side.)
fn floesOf_(t: f32, d: vec3f, q: vec3f, px: f32, sea: f32) -> f32 {
  // (So far from its edge that no floe of it can lie there, nor any gap.)
  if (abs(t) >= 2.0) {
    return step(0.0, t);
  }
  let p: vec3f = fr.u_toMap * d * (world_.R_ / 60000.0);
  let l0: f32 = lost(px, 60000.0);
  let la: f32 = lost(px, 9000.0);
  let n: f32 = 0.5 * mix(farNoise(p, 7110), 0.5, l0) + 0.5 * mix(farNoise(6.7 * p + 0.5, 7111), 0.5, la) - 0.5;
  // (Its edge as soft as the noise changes across a pixel, and as wide as what is lost of it.)
  var e: f32 = 0.03 + 0.3 * (0.5 * l0 + 0.5 * la) + 1.5 * px * (0.5 * (1.0 - l0) / 60000.0 + 0.5 * (1.0 - la) / 9000.0);
  var ice: f32 = 0.5 * t + n;
  var broken: f32 = sea * (1.0 - smoothstep(20.0, 80.0, px));
  // (Only where they can change it.)
  if (px < 1280.0 && abs(ice) < 0.19 + max(e, broken * FLOE_RIM_)) {
    var much: f32 = 0.16;
    var rim: f32 = ice;
    for (var k: i32 = 0; k < 5 + lattices.zero; k++) {
      // (Its floes stand in the place of its three finest.)
      if (k == 2) {
        rim = ice;
        if (broken >= 1.0) {
          break;
        }
      }
      let i: i32 = FLOE_LAT_[k];
      let size: f32 = SIZE_ALL_[i];
      let seen: f32 = much * (1.0 - lost(px, size));
      if (seen <= 0.0) {
        break;
      }
      ice += much * (softFrom_(latticeIf_(i, R_ALL_[i], size, q, 7112 + k, px, 0), size, px).x - 0.5);
      e += seen * (1.5 * px / size - 0.0952);
      much *= 0.5;
    }
    if (broken > 0.0) {
      let p2: vec2f = sheetAt_(q, d);
      // (Its plain line again along the edges of the sheet's faces, where its cells do not meet.)
      let at_: f32 = rim / FLOE_RIM_;
      var floes: f32 = step(0.0, at_);
      if (abs(at_) < 1.0) {
        floes = rimFloes_(p2, 3, at_, 7121, px);
        if (floes < 1.0) {
          floes = max(floes, max(rimFloes_(p2, 13, at_ - 0.25, 7123, px), rimFloes_(p2, 51, at_ - 0.5, 7125, px)));
        }
      }
      return mix(smoothstep(-e, e, ice), floes, broken * smoothstep(0.0, 1000.0, sheetEdge_));
    }
  }
  return smoothstep(-e, e, ice);
}

// How far under its edge (`floesBy`'s t, under 0) no floe of it can lie, whatever its noise, for a pixel so wide.
fn floesPast(px: f32) -> f32 {
  let l0: f32 = lost(px, 60000.0);
  let la: f32 = lost(px, 9000.0);
  let e: f32 = 0.03 + 0.3 * (0.5 * l0 + 0.5 * la) + 1.5 * px * (0.5 * (1.0 - l0) / 60000.0 + 0.5 * (1.0 - la) / 9000.0);
  return min(2.0, 1.38 + 2.0 * max(e, FLOE_RIM_));
}

// The ice of its water near the eye (nearWaterPaint.wgsl waterOver), as the far land has it (globe.wgsl groundAt: the same warmth, the same floes at the same
// places): its water's summer's warmth and what it is now, how deep it is, how high its surface stands over the sea's. Before, near, the sea froze over
// evenly along a band of warmth, with no floe, and the floes seen from afar went as one came down.
fn iceNear(today: f32, summer: f32, now: f32, deep: f32, over: f32, q: vec3f, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  return iceBy_(summer, now, deep, over, q, px);
}
// The same whatever the switch: what one stands on asks it (ground.wgsl `icedAt`).
fn iceBy_(summer: f32, now: f32, deep: f32, over: f32, q: vec3f, px: f32) -> f32 {
  // (Too warm for any, whatever its country and its depth: `sooner` 3 at the most.)
  if (summer > 6.5 && now > 2.6) {
    return 0.0;
  }
  let shallow: f32 = 1.5 * smoothstep(-300.0, 0.0, -deep);
  let lakes: f32 = smoothstep(1.0, 3.0, abs(over));
  // (Frozen all year whatever its country, or all of it for the season and none of it for the year: `country` 1.74 at the most either way, `floesOf_` whole from 2.)
  if (0.5 - summer + shallow > 4.75) {
    return 1.0;
  }
  if (0.5 - summer + shallow < -4.75 && -1.0 - now + shallow - 2.2 * (1.0 - lakes) > 2.35) {
    return 0.97;
  }
  let country: f32 = 0.6 * lookAt_(20, LOOK20_, q, 97) + 0.4 * lookAt_(21, LOOK21_, q, 98);
  let sooner: f32 = shallow - 3.0 * (country - 0.5);
  return max(floesOf_((0.5 - (summer - sooner)) / 1.5, nearWay_, q, px, 1.0 - lakes), 0.97 * floesOf_((-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / 0.3, nearWay_, q, px, 1.0 - lakes));
}

// Water (part 11, A5), behind the same switch. A lake district's lakes (tileShapes.wgsl districtLake: three sizes, 16, 4 and 1 km apart, each some
// 0.165 of the land where there is one) are drawn by a level of the map only as far as they are wider than its cells; those it leaves out keep their
// share of what is seen. The map's own fourth number of its water is the district's share of lake there, as less than nothing (draw/src/ground.rs).
var<private> pondBase_: f32 = 0.0;
var<private> pondShare_: f32 = 0.0;

// How much of the land a district's lakes left out by a level of the map with size cells along a face's side are, for each one of them a lake has.
fn pondsLeft(size: f32) -> f32 {
  let box: f32 = 1.5708 * world_.R_ / size;
  var left: f32 = 0.0;
  for (var k: i32 = 0; k < 3; k++) {
    let g: f32 = 16000.0 / exp2(2.0 * f32(k));
    let r0: f32 = 0.15 * g;
    let r1: f32 = 0.3 * g;
    let cut: f32 = clamp(0.8 * box, r0, r1);
    let drawn: f32 = select(0.0, (r1 * r1 * r1 - cut * cut * cut) / (r1 * r1 * r1 - r0 * r0 * r0), g >= 2.0 * box);
    left += 0.165 * (1.0 - drawn);
  }
  return left;
}

// The map's water as read (w): its share of lake taken out of it.
fn pondsOnMap(w: ptr<function, vec4f>) {
  pondBase_ = min(1.0, 2.0 * max(0.0, -(*w).w));
  pondShare_ = pondBase_ * pondsLeft(96.0);
  (*w).w = max((*w).w, 0.0);
}

// So much of a pixel of land, wet of it water already, as the lakes it does not draw.
fn pondsFar(wet: f32) -> f32 {
  return step(1.5, fr.u_globe.w) * pondShare_ * (1.0 - clamp(wet, 0.0, 1.0));
}

// The sea's colour so deep (under, m: less than nothing), as a pixel so wide sees it: its floor's heights within it (its banks and channels of 6 and 24
// km, a fifth of the land's, and what a wide pixel holds of them) seen together, the shallows of a wide shelf brighter than its mean depth's.
fn seaBy(under: f32, px: f32, mountains: f32, lakes: f32, d: vec3f) -> vec3f {
  if (fr.u_globe.w < 1.5) {
    return seaAt(under);
  }
  let u: f32 = under + 0.2 * (1.0 - lakes) * farRough(d, px);
  let s: f32 = (15.0 + 150.0 * mountains) * hiddenForms(px);
  return 0.25 * (seaAt(u - 1.27 * s) + seaAt(u - 0.32 * s) + seaAt(u + 0.32 * s) + seaAt(u + 1.27 * s));
}

// The star in the sea from high up: today's glint (Blinn's, as from a calm sea near by), once a pixel holds many waves, as their slopes are spread
// by the wind (Cox and Munk: a spread of 0.003 + 0.00512 a m/s): a broad, soft glint, as much light in it. The wind over the sea is the
// one wind (winds.wgsl `windOver`, in its season: `u_light.x`); on a world not told it, by the Earth's belts. As bright as a rough sea's facets give it (9b, j): what they reflect, F D / (4 cos of
// the eye's way off the vertical), of the star's light square on (pi times what the land's light is told by); seen: that cosine, lit: the star's, which the
// light is multiplied by where it is asked for. Before, 0.81 of the facets' spread, as much light as today's calm sea's glint, two to four times too dim.
fn glintBy(today: f32, shine: f32, d: vec3f, px: f32, seen: f32, lit: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  // (Near by, or far off the star's way back, no wind changes it.)
  let far: f32 = smoothstep(30.0, 600.0, px);
  if (far <= 0.0 || shine < 0.5) {
    return today * (1.0 - far);
  }
  let at: vec3f = fr.u_toMap * d;
  let lat: f32 = abs(at.y);
  var wind: f32 = 6.0 + 4.0 * smoothstep(0.5, 0.75, lat) - 2.0 * (1.0 - smoothstep(0.05, 0.2, lat));
  if (world_.windBelts_.z != 0.0) {
    wind = windOver(at, 0.0, fr.u_light.x).w;
  }
  let s2: f32 = 0.003 + 0.00512 * wind;
  let c2: f32 = max(shine * shine, 1e-4);
  let lobe: f32 = exp(-(1.0 - c2) / (c2 * s2)) / (3.1415927 * s2 * c2 * c2);
  return mix(today, 3.1415927 * lobe / (4.0 * max(seen, 0.1) * max(lit, 0.02)), far);
}

// The map's finer levels read smoothly from afar (9b, k), behind the same switch: between its cells by a cubic B-spline in the place of a straight line
// each way. Read straight, a shelf that drops a few hundred metres from one cell to the next drew the shallows' edge as a saw of teeth one cell apart
// (some 6 km on world 3000), and the borders of its snow and its woods as steps: the owner's picture from 400 km, 2026-12-21. Four reads of the card's
// in the place of one, the cells' weights put in where the reads fall (Sigg and Hadwiger's); a tile's border of one cell all round holds the next
// tile's but its last row, which the edge's own stands for. Only for a pixel wider than 30 m, all of it from 300 m (mapWide_, told by the far land
// before it reads its map): the near land's ground and its coasts as they were.
var<private> mapWide_: f32 = 0.0;
fn tileRead(st3: vec3f) -> vec4f {
  let k: f32 = step(1.5, fr.u_globe.w) * smoothstep(30.0, 300.0, mapWide_);
  if (k <= 0.0) {
    return look_u_tiles(st3, 0.0);
  }
  let p: vec2f = st3.xy * 66.0 - 0.5;
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  let f2: vec2f = f * f;
  let f3: vec2f = f2 * f;
  let w0: vec2f = (1.0 - 3.0 * f + 3.0 * f2 - f3) / 6.0;
  let w1: vec2f = (4.0 - 6.0 * f2 + 3.0 * f3) / 6.0;
  let w2: vec2f = (1.0 + 3.0 * f + 3.0 * f2 - 3.0 * f3) / 6.0;
  let w3: vec2f = f3 / 6.0;
  let g0: vec2f = w0 + w1;
  let g1: vec2f = w2 + w3;
  let lo: vec2f = (i - 0.5 + w1 / g0) / 66.0;
  let hi: vec2f = (i + 1.5 + w3 / g1) / 66.0;
  let z: f32 = st3.z;
  let smooth_: vec4f = g0.y * (g0.x * look_u_tiles(vec3f(lo.x, lo.y, z), 0.0) + g1.x * look_u_tiles(vec3f(hi.x, lo.y, z), 0.0))
    + g1.y * (g0.x * look_u_tiles(vec3f(lo.x, hi.y, z), 0.0) + g1.x * look_u_tiles(vec3f(hi.x, hi.y, z), 0.0));
  if (k >= 1.0) {
    return smooth_;
  }
  return mix(look_u_tiles(st3, 0.0), smooth_, k);
}

// Today's surface.ts's two gains in the ground baked from afar (9b, h), behind the same switch, and for the bake alone (pass/globed.wgsl sets
// `bakeWide_`): the far land drawn live keeps its edges as they were, since it has nothing a pixel to widen its lakes and lines by again. 1. Its
// coasts, lakes and snow, ice and bare rock lines mixed by how much its ground rises and falls within a texel, at most (surface.ts RELIEF: 40 m on a
// plain or a sea's floor, 1,540 m where it is all mountains), not by the texel's width: crisp over a plain, mottled over ranges. 2. And as wide again
// as what makes them changes from one texel to the next (surfaceTexture.ts: half the change across a texel, `texelSea_`, `texelLake_`,
// `texelSummer_`): a texel wide where they cross, never stairs. The one without the other made them stairs. Each returns today's with `--old-look`.
var<private> bakeWide_: f32 = 0.0;
var<private> texelSea_: f32 = 0.0;
var<private> texelLake_: f32 = 0.0;
var<private> texelSummer_: f32 = 0.0;
const RISE_FLAT_: f32 = 40.0;
const RISE_RANGES_: f32 = 1500.0;

// How much the ground rises and falls within a pixel so wide, m, at most: so mountainous (the map's, as high as its ranges stand).
fn riseWithin(px: f32, mountains: f32) -> f32 {
  return min(0.5 * px, RISE_FLAT_ + RISE_RANGES_ * clamp(mountains, 0.0, 1.0));
}

// A coast's width, m (today: by the pixel's width), by its land's rise there and how hilly it is so high over its sea (surface.ts `shore`).
// Drawn live (9b, y; the owner, 2026-12-22, of a bay from 2,800 km down to 378: "the closer LODs are fine but furthest ones are too off"): today's
// width grew with the pixel, 0.5 % of it on a plain (8 m from 1,500 km, 16 m from 3,000), and a bay or a shelf a few metres deep was drawn half
// land from afar, sea from nearer. As wide as its land rises across half a pixel, by its slope (up: its normal's), never wider than today's.
fn shoreWide(today: f32, px: f32, mountains: f32, hilledHere: f32, up: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  let flat: f32 = 0.2 + 0.5 * riseWithin(px, mountains) * max(0.04, hilledHere);
  if (bakeWide_ < 0.5) {
    let tan_: f32 = sqrt(max(0.0, 1.0 - up * up)) / max(up, 0.05);
    return min(today, length(vec2f(flat, 0.5 * tan_ * px)));
  }
  return length(vec2f(flat, texelSea_));
}

// A lake's shore, m.
fn lakeWide(today: f32, px: f32, mountains: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || bakeWide_ < 0.5) {
    return today;
  }
  return length(vec2f(1.0 + 0.5 * riseWithin(px, mountains), texelLake_));
}

// The share of half a pixel its snow, ice and bare rock lines are spread over by its land's heights (today: 0.03 + 0.12 of its map's mountains),
// no more than the ground rises within it.
fn linesRise(today: f32, px: f32, mountains: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || bakeWide_ < 0.5) {
    return today;
  }
  return min(today, riseWithin(px, mountains) / max(0.5 * px, 1.0));
}

// Those lines' width, °C, and as wide again as the summer's warmth changes across a texel; drawn live, across a pixel (`farLinesBy`).
fn linesWide(today: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  if (bakeWide_ < 0.5) {
    // (The far land drawn live: as wide again as their warmth changes across a pixel, k's rest.)
    return select(length(vec2f(today, farLineW_)), today, farLineW_ <= 0.0);
  }
  return length(vec2f(today, texelSummer_));
}

// The far land's borders graded over a pixel or two, as the near land's are (9b, k's rest; the owner's picture from 400 km, 2026-12-21: "stair-stepped
// borders between snow, woods and grass"), behind the same switch. The far land (globe.wgsl groundAt) widened its covers' borders and its snow, ice and
// bare rock lines by a guess of how much a pixel so wide holds (0.6 of a margin per 1,500 m of a pixel; half a pixel's rise along its slope, 0.004 degC
// a m): what makes them changes three to five times as much across a pixel (from 400 km, some 320 m: its height along its slope, 0.0065 degC a m, its
// covers' field of 3 km and 900 m cells, its roughness of 900 m), and they were drawn a pixel hard, broken into specks and islands, the field's cells'
// edges showing as square notches some 3 km wide. The near land takes how much they change across a pixel itself (`fwidth`: ground.wgsl coversHere,
// linesAt's `tone`). The far land is drawn in a branch, where a pixel's neighbours are not worked out; but the near land's covers and lines are worked
// out at every pixel first, of the same field and the same roughness (the far's lost as a pixel grows too wide for them): what those change across a
// pixel is told there, and what its height changes is its slope times the pixel (`farRise`). The far
// land's borders are as wide again as all that, in quadrature with its own guess. Where no near land is worked out first (the planet's ball in the sky,
// the bake), none: `farLive_`.
var<private> farLive_: bool = false;
var<private> farFieldW_: f32 = 0.0;
var<private> farRoughW_: vec3f = vec3f(0.0);
var<private> farLineW_: f32 = 0.0;

// What the covers' field changes across a pixel, in their margins.
fn farCoverWide(field: f32) {
  if (fr.u_globe.w < 1.5) {
    return;
  }
  farLive_ = true;
  farFieldW_ = fwidthFine(field);
}

// What the roughness's three parts change across a pixel.
fn farRoughWide(q: vec3f) {
  if (fr.u_globe.w < 1.5) {
    return;
  }
  farRoughW_ = vec3f(fwidthFine(lookAt_(15, LOOK15_, q, 45)), fwidthFine(lookAt_(16, LOOK16_, q, 46)), fwidthFine(farRough(nearWay_, 0.0)));
}

// What its slopes' steepness (the up of the slopes' normal, as the far land is given it) changes across a pixel: its bare rock on what is too steep for soil
// was a line 0.04 of it wide, where it changes by some 0.1 across a pixel in mountains from 400 km.
var<private> farSteepW_: f32 = 0.0;

fn farSteepWide(n: vec3f) {
  if (fr.u_globe.w < 1.5) {
    return;
  }
  farSteepW_ = fwidthFine(n.y);
}

// So much of the far land too steep for soil, by how far past bare rock's slope it is (today: 0.02 either way).
fn farSteep(over: f32) -> f32 {
  let e: f32 = select(0.02, length(vec2f(0.02, farSteepW_)), farLive_);
  return smoothstep(-e, e, over);
}

// A cover's border in the far land (s: farBorders'), as wide again as what its covers go by changes across a pixel: the field, as far as it is not lost,
// and its warmth, by its summer (1.5 degC a margin) or by how wet it is, which goes by its warmth too (cover.ts: the log of its rain over its dry edge, 0.18 a
// margin: as much as 5.5 margins a degC where that edge is low, in the cold), whichever goes faster, at most 3 margins a degC.
fn farBordersBy(s: f32, px: f32, warm: f32, term: f32) -> f32 {
  if (!farLive_) {
    return s;
  }
  let edge: f32 = 0.02 * warm + term;
  let wet: f32 = select(0.0, 0.02 / max(edge, 0.02) / 0.1823, edge > 0.02);
  let w: f32 = (1.0 - smoothstep(600.0, 2000.0, px)) * farFieldW_ + farRise(px) * min(3.0, max(1.0 / 1.5, wet));
  return sqrt(s * s + w * w);
}

// What the far land's warmth changes across a pixel so wide by its height, degC: its slope (wetTan_, as groundAt tells it) times the pixel, 1.8 times
// (fwidth of the warmth itself over that, measured at the owner's place from 400 km: 2.0 on the median straight down in the far corners, 1.3 looking 30
// degrees down; its relief finer than its slopes' normal, and fwidth's sum of the two ways).
fn farRise(px: f32) -> f32 {
  return 1.8 * fr.u_land.z * min(wetTan_, 3.0) * px;
}

// The far land's lines' width for a pixel so wide, degC: their warmth's change across it, by its height and its roughness as far as it is seen.
fn farLinesBy(px: f32) {
  if (!farLive_) {
    return;
  }
  farLineW_ = farRise(px) + 0.006 * (260.0 * (1.0 - lost(px, 900.0)) * farRoughW_.x + 120.0 * (1.0 - lost(px, 230.0)) * farRoughW_.y + (1.0 - lost(px, 6500.0)) * farRoughW_.z);
}

// The ground's middle sizes (9b, l; the owner's even rule, 2026-12-22: each size from 1 to 32 km within 1.5 times its neighbours, no size standing
// out, judged on the land's colour before the air). Seen from afar the land's colour was its covers' big patches (snow, rock, desert, woods) and
// little between: its power doubled with each octave up, 1 to 32 km (desk --scales). What varies a ground's tone within a cover is laid over its open
// ground, its rock and its snow, each size lost into its mean as a pixel grows too wide for it, on the near land and the far alike (the same place,
// the same pixel), none under woods (their trees are drawn near; their colour from afar is theirs) nor on water. Its tone a share up or down: so much
// on open ground and rock, less on snow, which saturates and looks soiled above that.
// Tied to the land (9b, u; the owner, 2026-12-22, shown l's mosaic from 400 km, six value noises of 1 to 32 km, read as a noise laid evenly over the
// land: "Tie it to the land"): by what the land's rules know there. Its hollows wetter and its rises drier, by the relief's own soft hills (the
// lattices of 1,900 and 620 m the land's height is made of, relief.wgsl: what its light shows, darker and greener where it lies low); its soils, the
// country's own (the look's cells of 7.3 and 26 km that its tides and its sea ice go by); and what its covers go by, the field that moves their
// borders (choiceAt's 0.9 and 3 km, farField's 6.5, 24 and 80 km: where it plays cooler and wetter, darker, as the woods and the snow there go
// further), so that the tone follows the patches of woods and the snow's edge, never across them. Weaker than l's, the slopes' own shade
// (bandsOver) carrying more of the detail.
const MOSAIC_: f32 = 0.30;
const MOSAIC_SNOW_: f32 = 0.12;
// (Where the land's tone is read: the planet's point a step from the eye, told where its covers are worked out, near and far.)
var<private> toneQ_: vec3f = vec3f(0.0);

// The land's tone at q (d: the way from the planet's middle), -1 (wetter, cooler) to 1 (drier) at most, for a pixel so wide, m.
fn landToneAt(q: vec3f, d: vec3f, px: f32) -> f32 {
  // (Kept till a pixel is half as wide again as the relief keeps them, 3 times the pixel there, for its heights: only their tone is read here.)
  let a: vec4f = softFrom_(latticeIf_(4, R_ALL_[4], SIZE_ALL_[4], q, 11, 0.5 * px, 0), 1900.0, 0.5 * px);
  let b: vec4f = softFrom_(latticeIf_(5, R_ALL_[5], SIZE_ALL_[5], q, 12, 0.5 * px, 4), 620.0, 0.5 * px);
  let high: f32 = (0.5 * (a.x - 0.5) + 0.5 * (b.x - 0.5)) * hilly_();
  let soils: f32 = 0.35 * (mix(lookAt_(20, LOOK20_, q, 97), 0.5, smoothstep(2080.0, 7280.0, px)) - 0.5) + 0.65 * (mix(lookAt_(21, LOOK21_, q, 98), 0.5, smoothstep(584.0, 2044.0, px)) - 0.5);
  let field: f32 = mix(choiceAt(q, px), 0.0, smoothstep(600.0, 2000.0, px)) + farField(d, px);
  return clamp(TONE_HILLS_ * high + TONE_SOILS_ * soils + TONE_FIELD_ * field, -1.0, 1.0);
}
const TONE_HILLS_: f32 = 2.4;
const TONE_SOILS_: f32 = 1.6;
const TONE_FIELD_: f32 = 0.45;

// How much of its rock's own colour its gravel shows: a polar desert's little, its stones dark with the lichens its ground has: pale blotches all over it else.
fn stoneIn_() -> f32 { return 0.4 - 0.3 * min(cw17_, 1.0); }

// How much of its ground's near paint is lost into that colour, a pixel px m wide: a line lay across a polar gravel some 800 m off, 15 % darker on its near side, 2026-12-26.
// How far a ground shows the grain of its main material alone, not of the two that meet there: its colour is of both all the way.
fn oneFar_(px: f32) -> f32 { return smoothstep(0.18, 0.36, px); }
const PAINTED_: f32 = 2.58;
fn paintedFar_(px: f32) -> f32 { return smoothstep(0.46 * PAINTED_, 0.97 * PAINTED_, px); }

// What its bare ground's materials make of its soil's colour, on the whole (rust-plan/13, step 5): humus darker, gravel greyer, a crust paler, mud and wet earth
// darker, each as much of it as its covers have, in patches (the ground at one's feet: pass_near.wgsl, gHum to gWet). They were laid only where a pixel is
// under 2.58 m: from some 2 km up a gravel plain lost its stones' grey all at once, half as bright again. rain: its climate's, m a year.
fn bareTint(soil: vec3f, stone: vec3f, bared: f32, salt: f32, rain: f32) -> vec3f {
  if (fr.u_globe.w < 1.5) {
    return vec3f(1.0);
  }
  var hum: f32 = 0.456 * clamp(cw8_ + 0.5 * cw3_ + 0.5 * cw4_ + 0.6 * cw20_ + 0.4 * cw2_ + cw19_ + cw22_ + cw23_ + cw26_, 0.0, 1.0);
  var grav: f32 = 0.504 * clamp(0.5 * cw6_ + 0.6 * cw21_ + cw10_ + cw11_ + cw13_ + 0.6 * cw18_ + 0.6 * cw17_ + 0.5 * cw12_ + cw30_ + 0.5 * cw31_, 0.0, 1.0);
  var crust: f32 = 0.544 * clamp(cw9_ + cw14_ + 0.4 * cw18_ + 0.4 * cw17_ + 0.3 * cw7_, 0.0, 1.0);
  let kinds: f32 = max(1.0, hum + grav + crust);
  hum *= (1.0 - bared) / kinds;
  grav = mix(grav / kinds, 1.0, bared * (1.0 - salt)) * (1.0 - salt);
  crust = mix(crust / kinds, 1.0, salt) * (1.0 - bared * (1.0 - salt));
  // (Its steep slopes' loose stones: soils.wgsl.)
  hum *= 1.0 - stony_;
  grav = mix(grav, 1.0, stony_);
  crust *= 1.0 - stony_;
  let earth: f32 = max(0.0, 1.0 - hum - grav - crust);
  let marsh: f32 = clamp(cw24_ + cw25_ + cw27_ + cw28_ + 0.4 * cw26_, 0.0, 1.0);
  let rainy: f32 = smoothstep(1.10, 3.00, rain);
  let mud: f32 = max(0.35 * rainy, marsh);
  var c: vec3f = (earth + hum) * mud * vec3f(0.74, 0.72, 0.7) + earth * (1.0 - mud) + hum * (1.0 - mud) * vec3f(0.76, 0.73, 0.7);
  c += grav * mix(vec3f(1.0), stone / max(soil, vec3f(0.02)), stoneIn_() * (1.0 - bared)) + crust * mix(vec3f(1.1, 1.08, 1.04), vec3f(1.0), salt);
  // (Its sand as it is; then how wet its climate keeps it, the sand and the gravel least.)
  let sand: f32 = clamp((cw9_ + cw15_ + cw16_) / max(soilOf(0.0, 100.0), 0.001), 0.0, 1.0) * (1.0 - bared);
  c = mix(c, vec3f(1.0), sand);
  let wet: f32 = clamp(0.56 * rainy * mix(earth + hum + 0.7 * crust + 0.4 * grav, 0.4, sand) + mud * (earth + hum) * (1.0 - sand), 0.0, 1.0);
  return c * mix(vec3f(1.0), vec3f(0.76, 0.76, 0.8), wet);
}

// A ground's colour c (what it reflects) with its tone: wooded, so much of it under woods; the wetter a little greener.
fn farMosaic(c_in: vec3f, d: vec3f, px: f32, wooded: f32) -> vec3f {
  // (Its flowers' first, their ground's tone over them as over the rest.)
  let c: vec3f = fieldSeen_(c_in, toneQ_, select(fieldSharesNow_(), fieldShares_, toneFar_), 1.0 - clamp(wooded, 0.0, 1.0), px, (fr.u_toMap * d).y >= 0.0);
  if (fr.u_globe.w < 1.5) {
    return c;
  }
  let light: f32 = dot(c, vec3f(0.3, 0.6, 0.1));
  let a: f32 = mix(MOSAIC_, MOSAIC_SNOW_, smoothstep(0.45, 0.75, light)) * (1.0 - clamp(wooded, 0.0, 1.0));
  return landShown_(c, toneQ_, normalize(d), landToneAt(toneQ_, d, px), a, px);
}

// The land lit by its own form at every size a pixel shows (9b, s; the owner, 2026-12-22, asked whether the mountains' detail should come from the slopes'
// shade or a softer contrast between snow and rock: "Do what's best for seamless visual transition, and what's more realistic"). The land's big forms (its
// mesh's, 70 m apart and more) are lit in the far land's bands (R2), what is finer softly over them, 1.1 a unit of how much more it faces the star. The bands
// lie flat once a slope faces the star at 0.9 and more, and nearly so from 0.6: under a high star (world 3000's mountains at the gate hour, 63 degrees up)
// a flank turned 20 degrees from it was 6 % darker than the level ground, one turned to it no brighter (as the star's light falls, 24 % and 11 %), and from
// afar, where all a pixel shows is big forms, the land lost its shade: ridges, valleys and their flanks hardly drawn. Once a pixel is wide (from 10 m, all
// of it from 100 m), the bands go by the level ground's facing, the star's height there, and all the land's form is lit as the finer is: near, today's.
// (Turned from the star, the big forms take nothing off what is finer: `max(bands_, 0.0)`. Told how much less turned from it than they a bump was, one that faced away as well
// was lit for the difference: a slope a low sun only grazes was a grid of lit and dark squares, ticket 277.)
fn bandsOver(big: f32, level: f32, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return big;
  }
  // (The reference drawing, which alone reads every level of the map wherever the eye is, lit as the pixels it is the reference of: desk's reference.rs TIMES.)
  return mix(big, level, smoothstep(10.0, 100.0, px * select(1.0, 4.0, fr.u_levelReach.x > 999.0)));
}

// The near land's covers by the land as the pixel sees it (9b, s). Its covers, its snow, ice and bare rock lines and its rock on what is too steep go by
// its height and its slope; the near land took them from its mesh, whose points are some 2 km apart and more from 150 km up (the pieces' spacing grows
// with the distance), the finer relief in its light alone (pass_relief): so its snow line followed a land smoothed over 2 to 4 km, in round patches,
// where the far land past its disc goes by its relief at the pixel (globe groundAt, farHigh). Where the mesh is coarser than the pixel, as pass_relief
// fades its slopes in, its height takes what the relief the pixel sees adds to what the mesh holds, and its slope the pixel's own (n, G's): the snow
// lies by the land's own form down to the pixel, near and far the same. Told by the passes that read G (finerLie_: its land, how mountainous and how cut,
// and how high over its sea); none elsewhere, and on foot, where the mesh is finer than the pixel, none either.
var<private> finerLie_: vec3f = vec3f(0.0);
var<private> finerOn_: bool = false;
var<private> finerRise_: f32 = 0.0;
// The same as its page keeps it (draw's finer.wgsl), told where G is read: 6e4, not kept.
var<private> finerKept_: f32 = 6e4;
var<private> finerN_: vec3f = vec3f(0.0, 1.0, 0.0);

fn finerHere(q: vec3f, px: f32, mesh: vec3f, n: vec3f) {
  finerRise_ = 0.0;
  finerN_ = mesh;
  if (fr.u_globe.w < 1.5 || !finerOn_) {
    return;
  }
  let spacing: f32 = world_.spacing_ / exp2(v_depth);
  let e: f32 = max(70.0, px);
  let fade: f32 = max(0.0, smoothstep(e, 2.0 * e, spacing) - 0.05) / 0.95;
  if (fade <= 0.0 || fr.u_finer < 0.5) {
    return;
  }
  finerN_ = normalize(mix(mesh, n, fade));
  // (Kept in its page whole: read there, not worked out again, and gone as its pixel grows too wide for it.)
  if (finerKept_ < 5e4) {
    finerRise_ = fade * finerKept_;
    return;
  }
  let was: f32 = byShore_;
  byShore_ = hilled(finerLie_.z);
  gullyUp_ = normalize(v_way);
  lieAt(gullyUp_, finerLie_.z);
  // (What the pixel sees over what the mesh holds, as pass_relief tells its slopes: its points 0.44 of their spacing apart in its slopes' reads.)
  finerRise_ = fade * reliefRise(q, finerLie_.xy, px, 0.44 * spacing);
  byShore_ = was;
}
