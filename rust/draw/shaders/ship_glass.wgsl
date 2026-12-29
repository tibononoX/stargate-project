//! uses: falls/ship, made/flora, noised, ship, wear

// What lies on a ship's windshield of the places it stood in (the owner, 2026-12-29: "glass should have SOME of the effect, not strong enough to bother the player [...] on the rim and edges of the
// windshields, with some little marks in the middle, but not bothering or big enough to obstruct your view"): a crust along its rim, a haze and a few specks further in.

// The jumper's glass, on its face's plane: its middle across and up that from the lip, its halves, how round its two upper corners are, m; the face's foot, the way up it. The Tel'tak's port pane by its
// four edges, how far in from each a place is (the second its foot's); the starboard one is its mirror. (`the_glass_ends_where_its_paint_has_it`, forms/tests/glass.rs.)
const JUMPER_PANE_: vec4f = vec4f(0.0, 2.73, 1.105, 0.83);
const JUMPER_ROUND_: vec2f = vec2f(0.1, 0.85);
const TELTAK_POST_: vec4f = vec4f(0.94473, -0.28134, -0.16831, 2.58772);
const TELTAK_FOOT_: vec4f = vec4f(-0.08150, 0.52315, -0.84833, 6.97422);
const TELTAK_OUT_: vec4f = vec4f(-0.92882, 0.37053, 0.00302, -0.58503);
const TELTAK_HEAD_: vec4f = vec4f(0.59397, -0.56766, 0.57005, -3.13403);
// How much of the glass by its rim is behind its frame from the seats, m: the jumper's, which is deep; the Tel'tak's, laid over its panes.
const FRAMED_: vec2f = vec2f(0.1, 0.055);
// How far in from the rim a place of the glass is, how far over its foot, m.
fn glassIn_(p: vec3f) -> vec2f {
  if (p.z > 5.0) {
    let q: vec4f = vec4f(abs(p.x), p.yz, 1.0);
    let foot: f32 = dot(q, TELTAK_FOOT_);
    return vec2f(min(min(dot(q, TELTAK_POST_), foot), min(dot(q, TELTAK_OUT_), dot(q, TELTAK_HEAD_))), foot);
  }
  let up: f32 = p.y * 0.60704 - (p.z - 4.555) * 0.79467 - JUMPER_PANE_.y;
  let round_: f32 = select(JUMPER_ROUND_.x, JUMPER_ROUND_.y, up > 0.0);
  let d: vec2f = abs(vec2f(p.x, up)) - JUMPER_PANE_.zw + round_;
  return vec2f(round_ - length(max(d, vec2f(0.0))) - min(max(d.x, d.y), 0.0), up + JUMPER_PANE_.w);
}
// Specks so far apart at the most, m, no two alike, a cell of theirs in so many with one; `ragged`: a finer noise, about nought. 0 to 1.
fn specksOf_(at: vec2f, apart: f32, share: f32, ragged: f32, px: f32) -> f32 {
  let cell: vec2f = floor(at / apart);
  let own: vec3f = roundWay_(vec3i(vec2i(cell), i32(1.0 / apart)));
  let size: f32 = 0.5 + 0.5 * fract(7.0 * own.z);
  let off: vec2f = (at / apart - cell - 0.5 - 0.3 * own.xy) * vec2f(1.0, 0.6 + 0.4 * own.x);
  let far: f32 = length(off) + 0.06 * ragged;
  // (A drop that dried: its edge the darker.)
  let r: f32 = 0.12 * size;
  let soft: f32 = 0.012 + 0.7 * px / apart;
  return step(1.0 - 2.0 * share, own.z) * smoothstep(r + soft, r - soft, far) * mix(0.5, 1.0, smoothstep(0.45 * r, 0.95 * r, far));
}
// Over a colour and how much of it covers, another.
fn overIt_(was: vec4f, c: vec3f, much: f32) -> vec4f {
  let left: f32 = was.w * (1.0 - much);
  return vec4f((was.xyz * left + c * much) / max(left + much, 1e-4), left + much);
}
// What lies there: its colour, how much of the glass it covers.
fn onGlass_(p: vec3f, within: bool, px: f32) -> vec4f {
  // (From within its rim is where its frame ends.)
  let in_: vec2f = glassIn_(p) - select(0.0, select(FRAMED_.x, FRAMED_.y, p.z > 5.0), within);
  let at: vec3f = v_at + shp.u_worn[3].w;
  let p1: vec3f = noiseTurned_(at);
  let p2: vec3f = noiseTurned_(p1);
  let p3: vec3f = noiseTurned_(p2);
  let b: vec4f = roundNoise_(p1 * 1.7);
  let c: vec4f = roundNoise_(p2 * 5.9 + 0.7 * b.xyz);
  let d: vec4f = roundNoise_(p3 * 21.0 + 0.7 * c.xyz);
  let e: vec4f = mix(roundNoise_(noiseTurned_(p3) * 83.0 + 0.6 * d.xyz), vec4f(0.0, 0.0, 0.0, 0.5), smoothstep(0.004, 0.012, px));
  let g: vec4f = mix(roundNoise_(p2 * 290.0 + 0.5 * e.xyz), vec4f(0.0, 0.0, 0.0, 0.5), smoothstep(0.0011, 0.0032, px));
  let big: vec4f = wearSpread_(vec4f(b.w, c.w, d.w, e.w));
  let grit: f32 = clamp(0.5 + 1.3 * (e.w - 0.5) + 1.7 * (g.w - 0.5), 0.0, 1.0);
  // (How far in the crust comes: a few fingers here, a hand or two there, more at the foot. Its frame is deep: from the seats the glass's first four to nine centimetres are hidden behind it.)
  let reach: f32 = mix(0.07, 0.34, big.x * big.y) + 0.1 * big.y * smoothstep(0.35, 0.0, in_.y);
  let ragged: f32 = 0.45 * (g.w - 0.5) + max(in_.x, 0.0) / reach + 0.55 * (big.y - 0.5) + 0.5 * (big.z - 0.5) + 0.35 * (big.w - 0.5);
  let edge: f32 = 1.0 - smoothstep(-0.1, 1.1, ragged);
  let crust: f32 = 1.0 - smoothstep(0.0, 0.4, ragged);
  let flat_: vec2f = vec2f(at.x, 0.7 * at.y - 0.7 * at.z);
  let specks: f32 = max(specksOf_(flat_, 0.045, 0.16 * big.x, grit - 0.5, px), 0.7 * specksOf_(flat_.yx + 3.1, 0.08, 0.1 * big.y, grit - 0.5, px));
  let haze: f32 = 0.35 + 0.65 * big.x * big.y;
  let film: vec4f = shp.u_worn[0];
  let moss: vec4f = shp.u_worn[1];
  let dust: vec4f = shp.u_worn[2];
  let cold: vec4f = shp.u_worn[3];
  var o: vec4f = vec4f(0.0);
  o = overIt_(o, film.xyz * 0.8, min(1.0, 2.0 * film.w) * (0.46 * crust + 0.24 * edge + 0.03 * haze + 0.2 * specks));
  o = overIt_(o, moss.xyz * (0.4 + 0.45 * big.w + 0.6 * grit), moss.w * 0.92 * smoothstep(0.05, -0.03, ragged - 0.16 - 0.5 * big.y));
  o = overIt_(o, dust.xyz * (0.88 + 0.24 * grit), dust.w * (0.42 * crust + 0.34 * edge + 0.06 * haze + 0.24 * specks));
  o = overIt_(o, vec3f(0.72, 0.8, 0.87), cold.y * (0.35 * crust + (0.12 + 0.6 * grit) * edge + 0.04 * haze + 0.2 * specks));
  // (Snow heaped at its foot.)
  o = overIt_(o, fr.u_snow * 0.8, cold.x * 0.95 * smoothstep(0.012, -0.012, in_.y - (0.015 + 0.1 * big.x * big.y + 0.02 * big.z)));
  // (Away from the rim it never hides what is out there.)
  o.w = min(o.w, mix(0.95, 0.2, smoothstep(0.1, 0.36, in_.x)));
  return o;
}
// The light of that, as much of it as it covers, and how much; from within, what comes through it.
fn glassMarks_(n: vec3f, within: bool, px: f32) -> vec4f {
  if (shp.u_worn[0].w + shp.u_worn[1].w + shp.u_worn[2].w + shp.u_worn[3].x + shp.u_worn[3].y <= 0.0) {
    return vec4f(0.0);
  }
  let o: vec4f = onGlass_(v_hull, within, px);
  let falls: vec3f = open__ship(n) + wideShip_(n) + besideShip_(n) + lamps_(n) + fallsShip_().direct * max(dot(n, fallsShip_().to), 0.0) * sunShip_;
  return vec4f(reflects(o.xyz) * falls * select(1.0, 0.6, within) * o.w, o.w);
}
