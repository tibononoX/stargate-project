//! uses: bound, fromHigh, lattice, made/blocks, made/cover, made/globe, made/inputs, made/look, made/relief, made/wetGround, relief, seaDepth, shallows, world

// The sea by itself (the owner's budget, 2026-12-23: the land's colour in 10 ms; a view over open sea took 21). A pixel of open sea shows none of the land the
// planet's rules work out under it: `groundAt` laid the sea over it whole. What the sea is made of is told here, for `groundAt`'s coasts and for the tiles that
// hold nothing else (`pass/sort.wgsl`, `draw/shaders/open_sea.wgsl`), which so have the same sea to the last number, without its land.

// Its colour and how much of it is ice: raw how far its floor lies under its surface (under 0), summer and now how warm its water is at the height of summer
// and today, country the soft noise its ice begins sooner or later by, q its flat place, edge how wide that ice's border is, degC, lakes how much of a lake's, salt how salt,
// icy whether any ice may come on it. (Asked for at one place by each program: its floor's noises are long to compile, and were three times in the land's, 2027-01-01.)
fn seaLies(raw: f32, summer: f32, now: f32, country: f32, edge: f32, lakes: f32, salt: f32, px: f32, m: vec4f, k: vec4f, w: vec4f, d: vec3f, q: vec3f, icy: bool) -> vec4f {
  // (Where it is too warm for ice, with its banks and its reefs for today's look and a lake's alone, which `seaSeen` asks them of.)
  var under: f32 = raw;
  if (icy || lakes > 0.0 || fr.u_globe.w < 1.5) {
    under = shallowsUnder(raw, m, k, w, d, lakes);
  }
  let water: vec3f = mix(seaSeen(raw, under, px, m, k, w, d, lakes), vec3f(0.2, 0.46, 0.48), 0.7 * salt);
  if (!icy) {
    return vec4f(water, 0.0);
  }
  // (Its ice where its water's summer stays under freezing (the map's warmth over water is its surface's: never colder for its depth), its shallows a little sooner.)
  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, under) - 3.0 * (country - 0.5);
  let floes: f32 = floesBy(smoothstep(2.0, -1.0, summer - sooner), (0.5 - (summer - sooner)) / 1.5, d, q, px, 1.0 - lakes);
  // (And its winter's, where it is cold enough now: the sea's salt water later than a lake's.)
  return vec4f(water, max(floes, 0.97 * floesBy(smoothstep(-1.0, 1.0, (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge), (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge, d, q, px, 1.0 - lakes)));
}

// A pixel of the sea before its floor is worked out, its dearest number: its climate, how much of a lake's it is, how salt, how mountainous its land, how much
// warmer or colder than its year's mean it is now; how far its floor stands over what its map has there, at the least and at the most, m; the soft noise its
// ice begins sooner or later by, how wide that ice's border is, degC; how much of it is ice, and whether that is told whatever its floor's relief, as its colour is.
struct Sea_ { k: vec4f, lakes: f32, salt: f32, mountains: f32, season: f32, stands: vec2f, country: f32, edge: f32, ice: f32, icy: bool, told: bool }

// How far its floor stands over what its map has there (over, m: under 0), at the least and at the most: its long swells and its rolling hills as they are, the
// crests, spurs and gullies of a land so mountainous as low and as high as they can be. (`overAt` and `reliefOf`, of which the swells and the first hills alone are read.)
fn floorStands(d: vec3f, q: vec3f, px: f32, over: f32, mountains: f32) -> vec2f {
  let land: vec2f = vec2f(mountains, 0.0) * hilly_();
  let hk: f32 = hillsBy_(land);
  let hill: f32 = softFrom_(latticeIf_(Q_LAT_[0], R_ALL_[Q_LAT_[0]], SIZE_ALL_[Q_LAT_[0]], q, Q_SEED_[0], 3.0 * px, 0), 1900.0, 3.0 * px).x;
  return rolled(over) * midAt(d, px, over) + hilled(over) * (hk * (400.0 * (hill - 0.34) + vec2f(-141.0, 13.0)) + world_.gullies_ * vec2f(-90.0, 60.0) + 1700.0 * vec2f(-land.x, land.x)) + vec2f(-10.0, 5.0);
}

// The way d, at the flat place q, a pixel so wide (px, m), its surface's up: what is told of it first. m, w: its map and its water there.
fn seaFirst(d: vec3f, q: vec3f, px: f32, up: f32, m: vec4f, w: vec4f) -> Sea_ {
  var s: Sea_;
  s.k = look_u_climate(asideOf(fr.u_toMap * d), 0.0);
  s.lakes = smoothstep(1.0, 3.0, abs(w.x));
  s.salt = clamp(w.z, 0.0, 1.0);
  s.mountains = m.w * fr.u_land.y;
  s.season = s.k.x * mix(fr.u_turned[1].w, fr.u_turned[0].w, smoothstep(-0.05, 0.05, (fr.u_toMap * d).y));
  s.stands = floorStands(d, q, px, m.x, s.mountains);
  // (Over a kilometre down the sea's own colour is all there is, the same however deep: `seaOver`.)
  s.told = s.lakes <= 0.0 && m.x - w.x + s.stands.y < -1000.0;
  // (No ice comes near water this warm, whatever its floor does.)
  let warm: vec2f = m.y - fr.u_land.z * s.stands;
  s.icy = warm.y + s.season <= 8.5 || warm.y + s.k.x <= 5.5;
  if (s.icy) {
    s.country = 0.6 * mix(lookAt_(20, LOOK20_, q, 97), 0.5, blurred(px, 26000.0)) + 0.4 * mix(lookAt_(21, LOOK21_, q, 98), 0.5, blurred(px, 7300.0));
    // (How wide its ice's border is: the far land's lines' own, by its slope there and its roughness across a pixel.)
    let up_: f32 = clamp(up, 1e-3, 1.0);
    wetTan_ = sqrt(1.0 - up_ * up_) / up_;
    farLive_ = true;
    nearWay_ = d;
    farRoughWide(q);
    farLinesBy(px);
    let soft: f32 = 14.0 + length(vec2f(0.5 * px * max(min(wetTan_, 1.0), linesRise(0.03 + 0.12 * m.w, px, s.mountains)), 90.0 * lost(px, 900.0))) + farRoughLost(px);
    s.edge = linesWide(0.3 + 0.004 * soft);
    // (All ice or none of it a little way off its ice's edges, by `seaLies`'s own measure, where its floor is too deep to bring it sooner: `floesPast`.)
    if (s.told) {
      let past: f32 = floesPast(px);
      let sooner: f32 = -3.0 * (s.country - 0.5);
      let all_: vec2f = (0.5 - (warm + s.k.x - sooner)) / 1.5;
      let now: vec2f = (-3.2 - (warm + s.season) + sooner) / s.edge;
      if (all_.x >= past) {
        s.ice = 1.0;
      } else if (all_.y <= -past && now.x >= past) {
        s.ice = 0.97;
      } else {
        s.told = all_.y <= -past && now.y <= -past;
      }
    }
  }
  return s;
}

// How high its floor stands (high, m, by its map and its relief), where it is a crater dug under the sea's level in land that its map has over it: by how deep its own water is there
// (deep, m), which alone knows of the crater. By its map there was no sea: pale shallows in the tiles of open sea, brown land round them, cut in squares (ticket 191). top: how high
// what is drawn there stands; a lake's or a river's is its own, over the sea's. In low land, which a coast may cross anywhere, only where that water is deep and its map and relief say land
// all the same, and only by points near enough to each other (apart, m) to know it: coarse ones cut a coast otherwise than it is.
fn craterFloor_(high: f32, top: f32, deep: f32, apart: f32, m: vec4f) -> f32 {
  if (deep <= 0.0 || top > fr.u_land.x + 0.5) {
    return high;
  }
  let low: f32 = smoothstep(3.0, 9.0, deep) * smoothstep(0.0, 4.0, high - fr.u_land.x) * (1.0 - smoothstep(200.0, 800.0, apart));
  return mix(high, min(high, fr.u_land.x - deep), max(smoothstep(40.0, 80.0, m.x), low));
}

// The same near the eye, where the land's own points say how deep it lies (deep, m, under 0 where it is dry) better than its map and its relief worked out again a pixel at a time, a metre or
// two otherwise: grass under water by a shore, sea over its dry beach, once its bed was seen (docs/rust-plan/28-water, WA3). By how far off it is (off, m), so that nothing steps from a piece to the next.
fn floorHere_(high: f32, top: f32, deep: f32, off: f32) -> f32 {
  floorTold_ = 0.0;
  if (top > fr.u_land.x + 0.5 || deep <= -59.0) {
    return high;
  }
  // (None where it lies deeper than its points can tell, 256 m (made/pieces.wgsl `waterFrom`): a floor of thousands of metres told as that was some 20 degC colder than it is, and the sea ice.)
  floorTold_ = (1.0 - smoothstep(500.0, 1500.0, off)) * (1.0 - smoothstep(150.0, 240.0, deep));
  return mix(high, fr.u_land.x - deep, floorTold_);
}

// Whether they tell it whole (`floorTold_` 1), so that neither its map nor its relief is asked.
fn floorWhole_(top: f32, deep: f32, off: f32) -> bool {
  return top <= fr.u_land.x + 0.5 && deep > -59.0 && deep <= 150.0 && off <= 500.0;
}

// The same where it is told without its floor: the deep sea's own colour, its ice.
fn seaDeep_(s: Sea_) -> vec4f {
  return vec4f(mix(mix(seaShown(seaOver(1000.0, vec3f(0.0), 1.0)), vec3f(0.2, 0.46, 0.48), 0.7 * s.salt), fr.u_snow, s.ice), 1.0 - s.ice);
}

// The colour there, and how much of it is open water: `groundAt` there, its land left out. high: how high its floor stands, m, where `seaFirst` has it needed.
fn openSea(s: Sea_, high: f32, d: vec3f, q: vec3f, px: f32, m: vec4f, w: vec4f) -> vec4f {
  if (s.told) {
    return seaDeep_(s);
  }
  let raw: f32 = mix(high - w.x - fr.u_land.x, m.x - w.x, s.lakes);
  let warm: f32 = m.y - fr.u_land.z * (high - m.x - fr.u_land.x);
  let lies: vec4f = seaLies(raw, warm + s.k.x, warm + s.season, s.country, s.edge, s.lakes, s.salt, px, m, s.k, w, d, q, s.icy);
  return vec4f(mix(lies.xyz, fr.u_snow, lies.w), 1.0 - lies.w);
}
