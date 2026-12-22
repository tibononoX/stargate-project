//! uses: bound, lattice, made/blocks, made/cover, made/look, relief, world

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
  let ny: f32 = clamp(0.81 + 0.00003 * (high - fr.u_sea - 1000.0), 0.3, 0.995);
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
  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, tableSteps(), tableLean(high - fr.u_globe.y * world_.R_), &t, &l);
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
  let p: vec3f = fr.u_toMap * d * (world_.R_ / 80000.0);
  return 500.0 * (farNoise(p, 7100) - 0.5) * (1.0 - lost(px, 80000.0)) + 380.0 * (farNoise(3.3 * p + 0.5, 7101) - 0.5) * (1.0 - lost(px, 24000.0))
    + 170.0 * (farNoise(12.3 * p + 0.25, 7102) - 0.5) * (1.0 - lost(px, 6500.0));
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

// And in floes on the sea: t, how far into the ice (1 and -1 today's edge's ends), today, today's share: the ice breaks into floes of 9 km
// in fields of 60, over a band as wide, more of them the further in; too small to see, the share of them.
fn floesBy(today: f32, t: f32, d: vec3f, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  let p: vec3f = fr.u_toMap * d * (world_.R_ / 60000.0);
  let l0: f32 = lost(px, 60000.0);
  let la: f32 = lost(px, 9000.0);
  let n: f32 = 0.5 * mix(farNoise(p, 7110), 0.5, l0) + 0.5 * mix(farNoise(6.7 * p + 0.5, 7111), 0.5, la) - 0.5;
  // (Its edge as soft as the noise changes across a pixel, and as wide as what is lost of it.)
  let e: f32 = 0.03 + 0.3 * (0.5 * l0 + 0.5 * la) + 1.5 * px * (0.5 * (1.0 - l0) / 60000.0 + 0.5 * (1.0 - la) / 9000.0);
  return smoothstep(-e, e, 0.5 * t + n);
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
// by the wind (Cox and Munk: a spread of 0.003 + 0.00512 a m/s): a broad, soft glint, as much light in it. The wind over the sea by its belts: some 4
// m/s under the sun's path, 6 in the trades, 10 in the westerlies. As bright as a rough sea's facets give it (9b, j): what they reflect, F D / (4 cos of
// the eye's way off the vertical), of the star's light square on (pi times what the land's light is told by); seen: that cosine, lit: the star's, which the
// light is multiplied by where it is asked for. Before, 0.81 of the facets' spread, as much light as today's calm sea's glint, two to four times too dim.
fn glintBy(today: f32, shine: f32, d: vec3f, px: f32, seen: f32, lit: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return today;
  }
  let lat: f32 = abs((fr.u_toMap * d).y);
  let wind: f32 = 6.0 + 4.0 * smoothstep(0.5, 0.75, lat) - 2.0 * (1.0 - smoothstep(0.05, 0.2, lat));
  let s2: f32 = 0.003 + 0.00512 * wind;
  let c2: f32 = max(shine * shine, 1e-4);
  let lobe: f32 = exp(-(1.0 - c2) / (c2 * s2)) / (3.1415927 * s2 * c2 * c2);
  return mix(today, 3.1415927 * lobe / (4.0 * max(seen, 0.1) * max(lit, 0.02)), smoothstep(30.0, 600.0, px));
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

// A ground's colour c (what it reflects) with its tone: wooded, so much of it under woods; the wetter a little greener.
fn farMosaic(c: vec3f, d: vec3f, px: f32, wooded: f32) -> vec3f {
  if (fr.u_globe.w < 1.5) {
    return c;
  }
  let light: f32 = dot(c, vec3f(0.3, 0.6, 0.1));
  let a: f32 = mix(MOSAIC_, MOSAIC_SNOW_, smoothstep(0.45, 0.75, light)) * (1.0 - clamp(wooded, 0.0, 1.0));
  return c * (1.0 + a * landToneAt(toneQ_, d, px) * vec3f(1.1, 0.9, 1.1));
}

// The land lit by its own form at every size a pixel shows (9b, s; the owner, 2026-12-22, asked whether the mountains' detail should come from the slopes'
// shade or a softer contrast between snow and rock: "Do what's best for seamless visual transition, and what's more realistic"). The land's big forms (its
// mesh's, 70 m apart and more) are lit in the far land's bands (R2), what is finer softly over them, 1.1 a unit of how much more it faces the star. The bands
// lie flat once a slope faces the star at 0.9 and more, and nearly so from 0.6: under a high star (world 3000's mountains at the gate hour, 63 degrees up)
// a flank turned 20 degrees from it was 6 % darker than the level ground, one turned to it no brighter (as the star's light falls, 24 % and 11 %), and from
// afar, where all a pixel shows is big forms, the land lost its shade: ridges, valleys and their flanks hardly drawn. Once a pixel is wide (from 10 m, all
// of it from 100 m), the bands go by the level ground's facing, the star's height there, and all the land's form is lit as the finer is: near, today's.
fn bandsOver(big: f32, level: f32, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return big;
  }
  return mix(big, level, smoothstep(10.0, 100.0, px));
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
  let was: f32 = byShore_;
  byShore_ = hilled(finerLie_.z);
  // (What the pixel sees over what the mesh holds, as pass_relief tells its slopes: its points 0.44 of their spacing apart in its slopes' reads.)
  finerRise_ = fade * (reliefAt(q, finerLie_.xy, px) - reliefAt(q, finerLie_.xy, 0.44 * spacing));
  byShore_ = was;
  finerN_ = normalize(mix(mesh, n, fade));
}

// What a page's point keeps (rust-plan/13, step 2), each the mean of the finer under it, so that a coarser point is the mean of its finer ones and a
// pixel lit from it is lit as its parts would be, on the whole: what lies there (the light the ground gives back, as much of it as its woods let be seen)
// and how much of it is water; what stands there (the light its woods' crowns give back, as much of them as is seen) and how much of it they are; then its
// woods' numbers: how thick they stand and how many are firs, by as much of them as is seen, and how much of its open ground is a wood's floor. Before,
// one colour of both, the woods' a plain leaf's where the near land has its trees' own, lit by what the near land's rules had for the pixel: from
// 1,100 km a wood's edge was up to 5 ΔE off its reference, a part of the window at a time.
struct Page_ {
  lies: vec4f,
  stands: vec4f,
  woods: vec4f,
}

// The land baked for afar (9b, y; the owner, 2026-12-22, of the land from 2,800 km against 754: "The 754km one should be what the 2800km displays", then
// "Build the bake"). From afar the far land's rules guessed what a pixel some kilometres wide holds, from a map too coarse for it: its bays a notch, its
// reefs a pale band, its snow's patches soft. Each square of the map's coarser levels seen from far enough is baked once into a page, each point the
// mean of those rules read some 0.6 km apart (pass/baked.wgsl; which, world/src/pieces/afar.rs), and read here at the pixel's size: the finest page
// there that is no more than some 1.7 times as coarse as the pixel, each coming in over the coarser as it is baked, the land drawn live for what is
// left (none where the pixel is under some 0.9 km on a world of 7,600 km: there the land is drawn as before). The pixel's size its own here: how far
// the eye is and how slant the sphere is seen there, as `px` is on smooth ground, but never the mesh's (whose slopes step as its detail does, and
// would step the page read with them). What is read there in `out_`; how much of the pixel it is, 0 to 1.
const BAKED_SIDE_: f32 = 128.0;
// (Where how far each page has come in begins in its table; where the pixel's width is: afar.rs. Where each level's begins: in bakedGround.)
const BAKED_FADES_: i32 = 72792;
const BAKED_PIXEL_: i32 = 73304;

fn bakedGround(d: vec3f, out_: ptr<function, Page_>) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return 0.0;
  }
  let to: vec3f = (fr.u_up - d) * world_.R_ + fr.u_lift;
  let far: f32 = max(length(to), 1.0);
  let slant: f32 = max(dot(to / far, d), 0.05);
  let px: f32 = 0.7 * far * bitcast<f32>(fetch_u_bakedOf(BAKED_PIXEL_)) * sqrt(1.0 + 1.0 / (slant * slant));
  let q: vec3f = fr.u_toMap * d;
  let a: vec3f = abs(q);
  var face: i32;
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    face = select(1, 0, q.x > 0.0);
    st = vec2f(select(q.z, -q.z, q.x > 0.0), -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = select(3, 2, q.y > 0.0);
    st = vec2f(q.x, select(-q.z, q.z, q.y > 0.0)) / a.y;
  } else {
    face = select(5, 4, q.z > 0.0);
    st = vec2f(select(-q.x, q.x, q.z > 0.0), -q.y) / a.z;
  }
  // (How wide a point of the finest pages is here, m: less towards the face's edges and corners, as the cube's are; how many times as wide the pixel is, log 2.)
  let finest: f32 = world_.R_ * 2.0 / (96.0 * BAKED_SIDE_) * pow(1.0 + dot(st, st), -0.75);
  let size: f32 = log2(max(px, 1e-3) / finest);
  if (size < -0.75) {
    return 0.0;
  }
  st = st * 0.5 + 0.5;
  var sum: Page_;
  var left: f32 = 1.0;
  bakedMost_ = 0.0;
  // (The sixteenths of the second level's squares, their quarters, those squares, then the first level's: 96, 48, 24 and 6 pages along a face.)
  for (var level: i32 = 0; level < 4; level++) {
    // (How many times as coarse as the finest, log 2; its pages along a face; where its rows begin.)
    let finer: f32 = select(f32(level), 4.0, level == 3);
    let n: f32 = 96.0 * exp2(-finer);
    let begins: i32 = select(select(select(0, 216, level == 2), 3672, level == 1), 17496, level == 0);
    let lod: f32 = size - finer;
    if (lod < -0.75) {
      continue;
    }
    let ij: vec2i = min(vec2i(st * n), vec2i(i32(n) - 1));
    let e: u32 = fetch_u_bakedOf(begins + (face * i32(n) + ij.y) * i32(n) + ij.x);
    if (e == 0u) {
      continue;
    }
    let p: vec3f = vec3f(st * n - vec2f(ij), f32(e - 1u));
    let k: f32 = left * f32(fetch_u_bakedOf(BAKED_FADES_ + i32(e) - 1)) / 255.0 * smoothstep(-0.75, -0.25, lod);
    if (k > bakedMost_) {
      bakedMost_ = k;
      bakedLevel_ = level;
    }
    sum.lies += k * look_u_baked(p, max(lod, 0.0));
    sum.stands += k * look_u_bakedMore(p, max(lod, 0.0));
    sum.woods += k * look_u_bakedWoods(p, max(lod, 0.0));
    left -= k;
    if (left < 1e-3) {
      break;
    }
  }
  let k: f32 = 1.0 - left;
  if (k <= 0.0) {
    return 0.0;
  }
  (*out_).lies = sum.lies / k;
  (*out_).stands = sum.stands / k;
  (*out_).woods = sum.woods / k;
  return k;
}

// The colour as told whose `reflects` is so much: as shown on a screen, then a step of Newton's on reflects' cubic.
fn unreflected(l: vec3f) -> vec3f {
  let c: vec3f = select(1.055 * pow(max(l, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055, 12.92 * l, l <= vec3f(0.0031308));
  let off: vec3f = c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878) - l;
  let slope: vec3f = c * (c * 0.915918033 + 1.364342222) + 0.012522878;
  return clamp(c - off / max(slope, vec3f(1e-3)), vec3f(0.0), vec3f(1.0));
}

// Its woods' own trees' colours, for the bake alone (`bakes_`): the near land's, by the covers `groundAt` has just worked out (crowns.wgsl). Drawn live, the
// near land has them for the pixel already: a second copy there made the land's programs 80 % longer to compile.
var<private> bakes_: bool = false;
fn farCrowns(warm: f32, field: f32, north: f32) {
  if (!bakes_) {
    return;
  }
  crownNorth_ = north;
  _ = crownsHere(firShare(warm, field), 0.5, 0.0);
}

// The page the far land's pixel is read from, and how much of the pixel it is (`farGround`): lit by `pageLit`.
var<private> page_: Page_;
var<private> pageShare_: f32 = 0.0;

// The far land's light off its ground: `live`, as its rules have it, but for what is read from a page, whose ground is lit as ground (litGround's own
// light there) and whose woods as their crowns (crowns.wgsl crownLight, the near land's), each as much as is seen of it.
fn pageLit(live: vec3f, ambient: vec3f, direct: vec3f, lit: f32, n: vec3f, look: vec3f, from_: vec3f, open_: f32) -> vec3f {
  if (pageShare_ <= 0.0) {
    return live;
  }
  let k: f32 = page_.stands.w;
  let thick: f32 = page_.woods.x / max(k, 1e-3);
  floor_ = clamp(page_.woods.z / max(1.0 - k, 1e-3), 0.0, 1.0);
  let told: vec3f = unreflected(page_.lies.xyz + page_.stands.xyz);
  var c: vec3f = page_.lies.xyz * (ambient + direct * lit * open_ * (1.0 - shadeOnFloor(thick, dot(n, from_))) + direct * told * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_));
  if (k > 1e-3) {
    crown_ = unreflected(page_.stands.xyz / k);
    firs_ = page_.woods.y / k;
    let was: array<vec3f, 3> = array<vec3f, 3>(landDirect_, landAmbient_, landGround_);
    landDirect_ = direct;
    landAmbient_ = ambient;
    landGround_ = fr.u_around * (direct * max(from_.y, 0.0) + ambient);
    c += page_.stands.xyz * crownLight(-look, from_, open_ * crownsLit(n, min(1.0, thick), look, from_));
    landDirect_ = was[0];
    landAmbient_ = was[1];
    landGround_ = was[2];
  }
  return mix(live, c, pageShare_);
}

// The far land's ground (globe's `groundAt`), from its pages where they hold it: worked out live only where they do not, or not all of it (then as it
// is live, its page laid over it as it is lit: `pageLit`).
fn farGround(d: vec3f, q: vec3f, high: f32, n: vec3f, px: f32, home: f32, m: vec4f, w: vec4f) -> vec4f {
  var page: Page_;
  let k: f32 = bakedGround(d, &page);
  var baked: vec4f;
  if (k > 0.0) {
    page_ = page;
    baked = vec4f(unreflected(page_.lies.xyz + page_.stands.xyz), page_.lies.w);
  }
  if (fr.u_globe.w >= 8.0) {
    return levelsTinted(d, q, high, n, px, home, m, w, k, baked);
  }
  pageShare_ = select(k, 1.0, k >= 0.999);
  if (k >= 0.999) {
    canopyFar_ = 0.0;
    return baked;
  }
  let g: vec4f = groundAt(d, q, high, n, px, home, m, w);
  if (k <= 0.0) {
    return g;
  }
  return vec4f(mix(g.xyz, baked.xyz, select(0.0, k, fr.u_albedo > 0.5)), mix(g.w, baked.w, k));
}

// The levels coloured (the owner, 2026-12-22, of the shelves that change on the way down: "have colored lods to differenciate"; the developer's panel,
// F4, which raises `fr.u_globe.w` by 8, from high up alone): each pixel of the far land tinted by where it comes from. Drawn live: by the finest of the
// map's levels that holds it (the base map's alone grey, the first level green, the second yellow, the third orange, the fourth red); baked, by the
// page that gives most of it (the first level's squares violet, the second's blue, their quarters cyan, their sixteenths white), a share baked mixing
// the two. Its own colours under the tint, as bright as they are.
const LIVE_TINTS_: array<vec3f, 5> = array<vec3f, 5>(vec3f(0.5, 0.5, 0.5), vec3f(0.1, 0.9, 0.1), vec3f(1.0, 0.9, 0.0), vec3f(1.0, 0.45, 0.0), vec3f(1.0, 0.0, 0.0));
const BAKED_TINTS_: array<vec3f, 4> = array<vec3f, 4>(vec3f(1.0, 1.0, 1.0), vec3f(0.0, 0.9, 1.0), vec3f(0.1, 0.3, 1.0), vec3f(0.7, 0.1, 1.0));
// (The page that gave most of what bakedGround read, and how much: its loop's level, 0 the finest.)
var<private> bakedLevel_: i32 = 0;
var<private> bakedMost_: f32 = 0.0;

fn levelsTinted(d: vec3f, q: vec3f, high: f32, n: vec3f, px: f32, home: f32, m: vec4f, w: vec4f, k: f32, baked: vec4f) -> vec4f {
  let g: vec4f = select(groundAt(d, q, high, n, px, home, m, w), baked, k >= 0.999);
  let c: vec4f = mix(g, baked, k);
  let bright: f32 = 0.25 + 0.75 * sqrt(dot(c.xyz, vec3f(0.2126, 0.7152, 0.0722)));
  let tint: vec3f = mix(LIVE_TINTS_[levelHeld(d)], BAKED_TINTS_[bakedLevel_], step(0.5, k));
  return vec4f(mix(c.xyz, tint * bright, 0.6), c.w);
}

// The finest of the map's levels that holds the way d fully (mapAt's weights), 0 for the base map's alone.
fn levelHeld(d: vec3f) -> i32 {
  let q: vec3f = asideOf(fr.u_toMap * d);
  let off: f32 = length(q - fr.u_mapFocus);
  if (fr.u_levelReach.x <= 0.0 || off >= 0.85 * fr.u_levelReach.x) {
    return 0;
  }
  let a: vec3f = abs(q);
  var face: i32;
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    face = select(1, 0, q.x > 0.0);
    st = vec2f(select(q.z, -q.z, q.x > 0.0), -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = select(3, 2, q.y > 0.0);
    st = vec2f(q.x, select(-q.z, q.z, q.y > 0.0)) / a.y;
  } else {
    face = select(5, 4, q.z > 0.0);
    st = vec2f(select(-q.x, q.x, q.z > 0.0), -q.y) / a.z;
  }
  st = st * 0.5 + 0.5;
  var held: i32 = 0;
  for (var l: i32 = 0; l < 4; l++) {
    let r: f32 = fr.u_levelReach[l];
    let w_: f32 = select(0.0, (1.0 - smoothstep(0.55 * r, 0.85 * r, off)) * fr.u_levelSeen[l], r > 0.0);
    if (w_ <= 0.0) {
      break;
    }
    let size: f32 = 96.0 * exp2(2.0 * f32(l + 1));
    let tile: vec2i = clamp(vec2i(floor((st * size - 0.5) / 64.0)), vec2i(0), vec2i(i32(size) / 64 - 1));
    let slot: u32 = fetch_u_where(vec3i(tile, l * 6 + face), 0).x;
    if (slot == 0u) {
      continue;
    }
    let s_: i32 = i32(slot) - 1;
    if (w_ * fr.u_fade[s_ >> 2u][s_ & 3] > 0.5) {
      held = l + 1;
    }
  }
  return held;
}
