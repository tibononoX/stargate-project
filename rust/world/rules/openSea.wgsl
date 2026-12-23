//! uses: bound, fromHigh, made/blocks, made/cover, made/globe, made/inputs, made/look, made/relief, made/wetGround, relief, seaDepth, shallows, world

// The sea by itself (the owner's budget, 2026-12-23: the land's colour in 10 ms; a view over open sea took 21). A pixel of open sea shows none of the land the
// planet's rules work out under it: `groundAt` laid the sea over it whole. What the sea is made of is told here, for `groundAt`'s coasts and for the tiles that
// hold nothing else (`pass/sort.wgsl`, `draw/shaders/open_sea.wgsl`), which so have the same sea to the last number, without its land.

// Its colour and how much of it is ice: raw how far its floor lies under its surface (under 0), summer and now how warm its water is at the height of summer
// and today, country the soft noise its ice begins sooner or later by, q its flat place, edge how wide that ice's border is, degC, lakes how much of a lake's, salt how salt.
fn seaLies(raw: f32, summer: f32, now: f32, country: f32, edge: f32, lakes: f32, salt: f32, px: f32, m: vec4f, k: vec4f, w: vec4f, d: vec3f, q: vec3f) -> vec4f {
  let under: f32 = shallowsUnder(raw, m, k, w, d, lakes);
  let water: vec3f = mix(seaSeen(raw, under, px, m, k, w, d, lakes), vec3f(0.2, 0.46, 0.48), 0.7 * salt);
  // (Its ice where its water's summer stays under freezing (the map's warmth over water is its surface's: never colder for its depth), its shallows a little sooner.)
  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, under) - 3.0 * (country - 0.5);
  let floes: f32 = floesBy(smoothstep(2.0, -1.0, summer - sooner), (0.5 - (summer - sooner)) / 1.5, d, q, px);
  // (And its winter's, where it is cold enough now: the sea's salt water later than a lake's.)
  return vec4f(water, max(floes, 0.97 * floesBy(smoothstep(-1.0, 1.0, (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge), (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge, d, q, px)));
}

// How far its floor may stand over or under what its map has there (over, m: under 0), at the most: `shored`, its long swells and the hills, crests and gullies
// of a land so mountainous (land.x).
fn floorStrays(over: f32, mountains: f32) -> f32 {
  return 660.0 * rolled(over) + hilled(over) * (900.0 + 1300.0 * mountains) + 10.0;
}

// The way d, at the flat place q, a pixel so wide (px, m) that is sea all over, its surface's up: `groundAt` there, its land left out. m, w: its map and
// its water there.
fn openSea(d: vec3f, q: vec3f, px: f32, up: f32, m: vec4f, w: vec4f) -> vec4f {
  let k: vec4f = look_u_climate(asideOf(fr.u_toMap * d), 0.0);
  let lakes: f32 = smoothstep(1.0, 3.0, abs(w.x));
  let salt: f32 = clamp(w.z, 0.0, 1.0);
  let mountains: f32 = m.w * fr.u_land.y;
  let season: f32 = k.x * mix(fr.u_turned[1].w, fr.u_turned[0].w, smoothstep(-0.05, 0.05, (fr.u_toMap * d).y));
  // (Its floor's relief, its dearest number, only where it is seen or tells its warmth: over a kilometre down the sea's own colour is all there is, the same
  // however deep (`seaOver`); and no ice comes near water this warm, whatever its floor does.)
  let strays: f32 = floorStrays(m.x, mountains);
  let coldest: f32 = m.y - fr.u_land.z * strays;
  let open_: bool = coldest + season > 8.5 && coldest + k.x > 5.5;
  if (open_ && lakes <= 0.0 && m.x - w.x + strays < -1000.0) {
    landHigh_ = m.x + fr.u_land.x;
    return vec4f(mix(seaShown(seaOver(1000.0, vec3f(0.0), 1.0)), vec3f(0.2, 0.46, 0.48), 0.7 * salt), 1.0);
  }
  let high: f32 = reliefAt(q, vec2f(mountains, ruggedAt(d, m)), px) + overAt(d, vec2f(0.0), m, px);
  landHigh_ = high;
  let raw: f32 = mix(high - w.x - fr.u_land.x, m.x - w.x, lakes);
  if (open_) {
    let under: f32 = shallowsUnder(raw, m, k, w, d, lakes);
    return vec4f(mix(seaSeen(raw, under, px, m, k, w, d, lakes), vec3f(0.2, 0.46, 0.48), 0.7 * salt), 1.0);
  }
  let warm: f32 = m.y - fr.u_land.z * (high - m.x - fr.u_land.x);
  let country: f32 = 0.6 * mix(lookAt_(20, LOOK20_, q, 97), 0.5, blurred(px, 26000.0)) + 0.4 * mix(lookAt_(21, LOOK21_, q, 98), 0.5, blurred(px, 7300.0));
  // (How wide its ice's border is: the far land's lines' own, by its slope there and its roughness across a pixel.)
  let up_: f32 = clamp(up, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  farLive_ = true;
  nearWay_ = d;
  farRoughWide(q);
  farLinesBy(px);
  let soft: f32 = 14.0 + length(vec2f(0.5 * px * max(min(wetTan_, 1.0), linesRise(0.03 + 0.12 * m.w, px, mountains)), 90.0 * lost(px, 900.0))) + farRoughLost(px);
  let lies: vec4f = seaLies(raw, warm + k.x, warm + season, country, linesWide(0.3 + 0.004 * soft), lakes, salt, px, m, k, w, d, q);
  iced_ = lies.w;
  return vec4f(mix(lies.xyz, fr.u_snow, lies.w), 1.0 - lies.w);
}
