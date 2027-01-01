//! uses: falls/ship, made/flora, metal, noised, ship, ship_scratches, soft, wear

// What lies on a ship's windshield of the places it stood in (the owner, 2026-12-29: "glass should have SOME of the effect, not strong enough to bother the player [...] on the rim and edges of the
// windshields, with some little marks in the middle, but not bothering or big enough to obstruct your view"): a thin veil over all of it, more along its rim.

// The Tel'tak's port pane by its four edges, how far in from each a place is (the second its foot's); the starboard one is its mirror. (`the_glass_ends_where_its_paint_has_it`,
// forms/tests/glass.rs.)
const TELTAK_POST_: vec4f = vec4f(0.94473, -0.28134, -0.16831, 2.58772);
const TELTAK_FOOT_: vec4f = vec4f(-0.08150, 0.52315, -0.84833, 6.97422);
const TELTAK_OUT_: vec4f = vec4f(-0.92882, 0.37053, 0.00302, -0.58503);
const TELTAK_HEAD_: vec4f = vec4f(0.59397, -0.56766, 0.57005, -3.13403);
// How far a place is from a line, its two ends told one after the other: that by itself.
fn besideLine_(q: vec2f, l: vec4f) -> f32 {
  let a: vec2f = q - l.xy;
  let way: vec2f = l.zw - l.xy;
  let to: vec2f = a - way * clamp(dot(a, way) / dot(way, way), 0.0, 1.0);
  return dot(to, to);
}
// The jumper's opening on its face's plane, across and up that from the lip, m, line by line (`glass()`, forms/src/jumper/windshield.rs), every step of its foot and its head (the owner, 2026-12-29: "make
// sure it correctly follows the outlines of the windshields, on the jumper some parts are ignored"): how far in from it. Its lower half looks for the lower lines alone, its upper for the upper.
fn jumperIn_(q: vec2f) -> f32 {
  var far: f32 = 0.49;
  if (q.y < 2.6) {
    far = min(far, besideLine_(q, vec4f(-1.100, 2.730, -1.110, 2.450)));
    far = min(far, besideLine_(q, vec4f(-1.110, 2.450, -1.110, 1.975)));
    far = min(far, besideLine_(q, vec4f(-1.110, 1.975, -0.985, 1.875)));
    far = min(far, besideLine_(q, vec4f(-0.985, 1.875, -0.760, 1.880)));
    far = min(far, besideLine_(q, vec4f(-0.760, 1.880, -0.700, 1.945)));
    far = min(far, besideLine_(q, vec4f(-0.700, 1.945, -0.245, 1.945)));
    far = min(far, besideLine_(q, vec4f(-0.245, 1.945, -0.065, 1.790)));
    far = min(far, besideLine_(q, vec4f(-0.065, 1.790, 0.170, 1.785)));
    far = min(far, besideLine_(q, vec4f(0.170, 1.785, 0.270, 1.895)));
    far = min(far, besideLine_(q, vec4f(0.270, 1.895, 0.955, 1.895)));
    far = min(far, besideLine_(q, vec4f(0.955, 1.895, 1.100, 2.030)));
    far = min(far, besideLine_(q, vec4f(1.100, 2.030, 1.100, 2.450)));
    far = min(far, besideLine_(q, vec4f(1.100, 2.450, 1.085, 2.700)));
  } else {
    far = min(far, besideLine_(q, vec4f(1.100, 2.450, 1.085, 2.700)));
    far = min(far, besideLine_(q, vec4f(1.085, 2.700, 1.040, 2.920)));
    far = min(far, besideLine_(q, vec4f(1.040, 2.920, 0.960, 3.130)));
    far = min(far, besideLine_(q, vec4f(0.960, 3.130, 0.830, 3.320)));
    far = min(far, besideLine_(q, vec4f(0.830, 3.320, 0.690, 3.460)));
    far = min(far, besideLine_(q, vec4f(0.690, 3.460, 0.555, 3.550)));
    far = min(far, besideLine_(q, vec4f(0.555, 3.550, 0.290, 3.550)));
    far = min(far, besideLine_(q, vec4f(0.290, 3.550, 0.237, 3.590)));
    far = min(far, besideLine_(q, vec4f(0.237, 3.590, -0.110, 3.590)));
    far = min(far, besideLine_(q, vec4f(-0.110, 3.590, -0.235, 3.485)));
    far = min(far, besideLine_(q, vec4f(-0.235, 3.485, -0.430, 3.485)));
    far = min(far, besideLine_(q, vec4f(-0.430, 3.485, -0.550, 3.575)));
    far = min(far, besideLine_(q, vec4f(-0.550, 3.575, -0.700, 3.485)));
    far = min(far, besideLine_(q, vec4f(-0.700, 3.485, -0.850, 3.340)));
    far = min(far, besideLine_(q, vec4f(-0.850, 3.340, -0.970, 3.160)));
    far = min(far, besideLine_(q, vec4f(-0.970, 3.160, -1.060, 2.950)));
    far = min(far, besideLine_(q, vec4f(-1.060, 2.950, -1.100, 2.730)));
    far = min(far, besideLine_(q, vec4f(-1.100, 2.730, -1.110, 2.450)));
  }
  return sqrt(far);
}
// How far in from the rim a place of the glass is, how far over its foot, m.
fn glassIn_(p: vec3f) -> vec2f {
  if (p.z > 5.0) {
    let q: vec4f = vec4f(abs(p.x), p.yz, 1.0);
    let foot: f32 = dot(q, TELTAK_FOOT_);
    return vec2f(min(min(dot(q, TELTAK_POST_), foot), min(dot(q, TELTAK_OUT_), dot(q, TELTAK_HEAD_))), foot);
  }
  let q: vec2f = vec2f(p.x, p.y * 0.60704 - (p.z - 4.555) * 0.79467);
  // (Its foot's steps, one after the other from starboard.)
  let foot: f32 = 1.975 - 0.1 * clamp((q.x + 1.11) / 0.125, 0.0, 1.0) + 0.07 * clamp((q.x + 0.76) / 0.06, 0.0, 1.0) - 0.158 * clamp((q.x + 0.245) / 0.18, 0.0, 1.0)
    + 0.108 * clamp((q.x - 0.17) / 0.1, 0.0, 1.0) + 0.135 * clamp((q.x - 0.955) / 0.145, 0.0, 1.0);
  return vec2f(jumperIn_(q), q.y - foot);
}
// Specks so far apart at the most, m, no two alike, a cell of theirs in so many with one; `ragged`: a finer noise, about nought. 0 to 1.
fn specksOf_(at: vec2f, apart: f32, share: f32, ragged: f32, px: f32) -> f32 {
  let cell: vec2f = floor(at / apart);
  let own: vec3f = roundWay_(vec3i(vec2i(cell), i32(1.0 / apart)));
  if (own.z < 1.0 - 2.0 * share) {
    return 0.0;
  }
  let size: f32 = 0.5 + 0.5 * fract(7.0 * own.z);
  let off: vec2f = (at / apart - cell - 0.5 - 0.3 * own.xy) * vec2f(1.0, 0.8 + 0.2 * own.x);
  let far: f32 = length(off) + 0.06 * ragged;
  // (A drop that dried: its edge the darker.)
  let r: f32 = 0.12 * size;
  let soft: f32 = 0.012 + 0.7 * px / apart;
  return smoothstep(r + soft, r - soft, far) * mix(0.5, 1.0, smoothstep(0.45 * r, 0.95 * r, far));
}
// Over a colour and how much of it covers, another.
fn overIt_(was: vec4f, c: vec3f, much: f32) -> vec4f {
  let left: f32 = was.w * (1.0 - much);
  return vec4f((was.xyz * left + c * much) / max(left + much, 1e-4), left + much);
}
// What lies there: its colour, how much of the glass it covers; how much of that is moss, how thick; how it slopes.
struct OnGlass_ {
  c: vec4f,
  moss: f32,
  thick: f32,
  slope: vec3f,
}
// The way up the glass, in the ship's frame; the Tel'tak's panes lean a little otherwise, and the light takes it across them (`glassMarks_`).
const UP_GLASS_: vec3f = vec3f(0.0, 0.60704, -0.79467);
// (The owner, 2026-12-29: "too simple, and only on the rim very strongly / The whole windshield needs some faint layer of dirt accumulation/moss etc, like the rest of the ship does, just make sure it
// doesn't fully obstruct the view (some little dirt is fine, like a real windshield would)": a thin veil over all of it, thicker here than there, washed down in tracks by the rain; more along its rim,
// in some stretches of it; its moss in colonies, along the rim.)
// How far in from the rim its moss and its thick dirt begin to thin out, and where none of either is left, m (half as far on the Tel'tak's small panes): over the middle nothing but the faint veil, even,
// and little marks (the owner, 2026-12-29: "some little marks in the middle, but not bothering or big enough to obstruct your view").
const AHEAD_: vec2f = vec2f(0.08, 0.32);
// `look`: closeUp_'s (wear.wgsl).
fn onGlass_(p: vec3f, look: vec3f, px: f32) -> OnGlass_ {
  // (The Tel'tak's panes are small: what grows in from their rim comes half as far.)
  let in_: vec2f = glassIn_(p) * select(1.0, 2.0, p.z > 5.0);
  let at: vec3f = v_at + shp.u_worn[3].w;
  let p1: vec3f = noiseTurned_(at);
  let p2: vec3f = noiseTurned_(p1);
  let p3: vec3f = noiseTurned_(p2);
  let none_: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  let b: vec4f = roundNoise_(p1 * 1.7);
  let c: vec4f = roundNoise_(p2 * 5.9 + 0.7 * b.xyz);
  let d: vec4f = roundNoise_(p3 * 21.0 + 0.7 * c.xyz);
  // (What is too fine to be told from here is not worked out.)
  var e: vec4f = none_;
  var g: vec4f = none_;
  var h: vec4f = none_;
  if (px < 0.012) {
    e = mix(softNoise_(noiseTurned_(p3) * 83.0 + 0.6 * d.xyz, 83.0 * px), none_, smoothstep(0.004, 0.012, px));
  }
  if (px < 0.0032) {
    g = mix(softNoise_(p2 * 290.0 + 0.5 * e.xyz, 290.0 * px), none_, smoothstep(0.0011, 0.0032, px));
  }
  if (px < 0.0012) {
    h = mix(softNoise_(p3 * 760.0 + 0.5 * g.xyz, 760.0 * px), none_, smoothstep(0.0005, 0.0012, px));
  }
  let big: vec4f = wearSpread_(vec4f(b.w, c.w, d.w, e.w));
  let grit: f32 = clamp(0.5 + 0.9 * (e.w - 0.5) + 1.6 * (g.w - 0.5) + 1.6 * (h.w - 0.5), 0.0, 1.0);
  let flat_: vec2f = vec2f(at.x, dot(at, UP_GLASS_));
  // Where one looks out: 1; its edge ragged, for no line to run along the rim.
  let mid_: f32 = smoothstep(AHEAD_.x, AHEAD_.y, in_.x + 0.1 * (big.y - 0.5) + 0.07 * (big.z - 0.5) + 0.05);
  // Tracks the rain washed down it, wavering, in some places of it.
  let run: vec2f = vec2f(flat_.x + 0.012 * c.x + 0.004 * d.x, flat_.y);
  var washed: f32 = smoothstep(0.25, 0.7, 0.6 * big.x + 0.4 * big.y);
  if (washed > 0.0) {
    washed *= smoothstep(0.5, 0.68, 0.6 * softNoise_(vec3f(23.0 * run.x, 1.1 * run.y, 3.7 + 7.1 * run.x), 23.0 * px).w + 0.4 * softNoise_(vec3f(57.0 * run.x, 2.3 * run.y, 9.1 + 17.3 * run.x), 57.0 * px).w);
  }
  washed *= 1.0 - 0.5 * mid_;
  // The veil, about 0.6 of all there may be; more at its foot; thicker here than there by the rim, even over the middle.
  let lies: f32 = mix(0.28 + 0.72 * smoothstep(0.1, 0.85, 0.35 * big.x + 0.4 * big.y + 0.25 * big.z), 0.5, 0.8 * mid_);
  let even: f32 = lies * (0.5 + grit) * (1.0 + 0.6 * smoothstep(0.5, 0.0, in_.y));
  let veil: f32 = even * (1.0 - 0.6 * washed);
  // Along the rim: a hand or two wide, but where it is bare.
  let reach: f32 = mix(0.12, 0.44, big.x * big.y) + 0.12 * big.y * smoothstep(0.35, 0.0, in_.y);
  let ragged: f32 = 0.45 * (g.w - 0.5) + max(in_.x, 0.0) / reach + 0.55 * (big.y - 0.5) + 0.5 * (big.z - 0.5) + 0.35 * (big.w - 0.5) + 0.4 * smoothstep(0.5, 0.2, big.x);
  let rim: f32 = (1.0 - smoothstep(-0.2, 1.2, ragged)) * (0.45 + 1.1 * grit) * (1.0 - 0.4 * washed) * (1.0 - mid_);
  let specks: f32 = max(specksOf_(flat_, 0.045, 0.2 * big.x, grit - 0.5, px), 0.7 * specksOf_(flat_.yx + 3.1, 0.08, 0.12 * big.y, grit - 0.5, px));
  // (Flecks of dirt by themselves, a millimetre or three, thicker where the veil is.)
  let askew: vec2f = vec2f(0.8 * flat_.x - 0.6 * flat_.y, 0.6 * flat_.x + 0.8 * flat_.y);
  let flecks: f32 = max(specksOf_(askew, 0.017, 0.1 + 0.25 * big.y, 1.6 * (h.w - 0.5), px), 0.8 * specksOf_(askew.yx + 5.3, 0.0075, 0.1 + 0.3 * big.z, h.w - 0.5, px));
  let film: vec4f = shp.u_worn[0];
  let moss: vec4f = shp.u_worn[1];
  let dust: vec4f = shp.u_worn[2];
  let cold: vec4f = shp.u_worn[3];
  var o: vec4f = vec4f(0.0);
  // (What never quite comes off, on an old one.)
  o = overIt_(o, vec3f(0.36, 0.32, 0.25), max(shp.u_scars.x, shp.u_scars.z) * (0.1 * veil + 0.16 * rim));
  // (Its film is as much dirt as green.)
  o = overIt_(o, mix(0.8 * film.xyz, vec3f(0.24, 0.2, 0.12), 0.3 + 0.4 * big.y), min(1.0, 2.0 * film.w) * (0.27 * veil + 0.46 * rim + 0.28 * specks));
  o = overIt_(o, dust.xyz * (0.86 + 0.28 * grit), dust.w * (0.21 * lies * (0.75 + 0.5 * grit) * (1.0 - 0.6 * washed) + 0.62 * rim + 0.28 * specks));
  o = overIt_(o, vec3f(0.72, 0.8, 0.87), cold.y * (0.19 * even + 0.85 * rim + 0.2 * specks));
  o = overIt_(o, mix(vec3f(0.17, 0.14, 0.09), dust.xyz, min(1.0, 1.5 * dust.w)), min(1.0, 2.0 * (film.w + dust.w)) * 0.5 * flecks);
  // (Snow heaped at its foot.)
  o = overIt_(o, fr.u_snow * 0.8, cold.x * 0.95 * smoothstep(0.012, -0.012, in_.y - (0.015 + 0.1 * big.x * big.y + 0.02 * big.z)));
  // (Away from the rim it never hides what is out there.)
  o.w = min(o.w, mix(0.92, 0.36, smoothstep(0.05, 0.4, in_.x)));
  // Its moss: pale and thin at a colony's edge, dark and thick within, brown here and there.
  var much: f32 = 0.4 * (big.x - 0.5) + 0.5 * (big.y - 0.5) + 0.34 * (big.z - 0.5) + 0.17 * (big.w - 0.5) + 0.12 * (g.w - 0.5)
    + 0.38 * (1.0 - smoothstep(0.0, 0.34, in_.x)) + 0.08 * smoothstep(0.3, 0.0, in_.y) - mix(0.64, 0.31, moss.w) - 0.8 * mid_;
  let slopes: vec3f = noiseBack_(noiseBack_(noiseBack_(0.35 * d.xyz + noiseBack_(0.6 * e.xyz))));
  // (Cushions of shoots, from close by: at a colony's edge one by one, the light between them.)
  var close: Clump_ = Clump_(0.45, vec3f(0.0), 0.5);
  if (moss.w > 0.0 && much > -0.1) {
    close = closeUp_(at, slopes, look, px);
    much += 0.12 * (close.high - 0.45);
  }
  let thick: f32 = smoothstep(0.0, 0.2, much);
  // (A thin green stain round each.)
  o = overIt_(o, moss.xyz * vec3f(0.95, 0.9, 0.6), min(1.0, 4.0 * moss.w) * 0.42 * smoothstep(-0.2, 0.04, much) * (0.45 + 0.9 * grit));
  let is_: f32 = min(1.0, 8.0 * moss.w) * smoothstep(-0.008, 0.02, much) * mix(mix(0.35, 0.9, smoothstep(0.05, 0.6, close.high)), 0.95, thick);
  let tall: f32 = 0.25 * thick + 0.25 * big.w + 0.2 * grit + 0.75 * close.high * (0.85 + 0.3 * close.own);
  var tuft: vec3f = moss.xyz * mix(vec3f(1.3, 1.14, 0.66), vec3f(0.62, 0.74, 0.58), thick);
  tuft = mix(tuft, vec3f(0.31, 0.25, 0.13), 0.55 * smoothstep(0.6, 0.92, big.z) * (1.0 - 0.6 * thick));
  tuft *= mix(vec3f(1.0), vec3f(1.14, 1.08, 0.78), smoothstep(0.55, 1.0, close.high));
  o = overIt_(o, tuft * (0.22 + 1.05 * tall), is_);
  return OnGlass_(o, is_, thick, is_ * (slopes + 0.6 * close.slope));
}
// Its scratches (`ship_scratches.wgsl`): the sun's light they send to the eye (xyz), how much they hide (w). Each spreads what falls on it square to itself, off the glass and through it alike, so that one is
// seen only where the sun, it and the eye stand so (the owner, 2026-12-29: "a scratch should be visible under specific light"): round the sun when one looks towards it. `v`: the way to the eye.
// (Round the sun as it is drawn: raised by the air near the ground's edge, the middle of what is seen of it; its true way in a viewer, where none is told.)
fn sunSeen_() -> vec3f {
  let to: vec3f = fallsShip_().to;
  let g: vec3f = vec3f(fr.u_glareWay.xy, -fr.u_glareWay.z);
  let seen: vec3f = vec3f(dot(shp.u_park[0].xyz, g), dot(shp.u_park[1].xyz, g), dot(shp.u_park[2].xyz, g));
  return select(to, seen, dot(seen, to) > 0.97);
}
fn glints_(n: vec3f, v: vec3f, within: bool, px: f32) -> vec4f {
  let struck: f32 = shp.u_scars.w;
  let worn: f32 = max(struck, shp.u_scars.y);
  if (worn <= 0.0) {
    return vec4f(0.0);
  }
  let to: vec3f = sunSeen_();
  let turned: vec3f = v + to;
  // (From its edge out: close to a star it is a disc.)
  let past: f32 = max(length(turned) - shp.u_wide.w, 0.0);
  let q: vec2f = vec2f(v_at.x, dot(v_at, UP_GLASS_)) + shp.u_worn[3].w;
  let along: vec3f = turned - n * dot(turned, n);
  // (Seen from outside: no sun to look into, its light thrown back.)
  let s: vec4f = scratched_(q, vec2f(along.x, dot(along, UP_GLASS_)), select(0.3, past * past, within), worn, struck, px);
  return vec4f(s.xyz * smoothstep(0.0, 0.1, dot(n, to)), s.w);
}
// The light of all that, as much of it as it covers, and how much; from within, what comes through it.
fn glassMarks_(n: vec3f, within: bool, px: f32) -> vec4f {
  if (shp.u_worn[0].w + shp.u_worn[1].w + shp.u_worn[2].w + shp.u_worn[3].x + shp.u_worn[3].y + dot(shp.u_scars, vec4f(1.0)) <= 0.0) {
    return vec4f(0.0);
  }
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let o: OnGlass_ = onGlass_(v_hull, (v - n * dot(v, n)) / max(abs(dot(v, n)), 0.35), px);
  let to: vec3f = fallsShip_().to;
  let m: vec3f = metalOut_(n, o.slope);
  let sun: vec3f = fallsShip_().direct * sunShip_;
  var falls: vec3f = open__ship(m) + wideShip_(n) + besideShip_(n) + lamps_(n);
  if (within) {
    // (The owner, 2026-12-29: "make sure the outside wear/dirt matches from inside too": the light it has outside, a little less of it; dirt lights up some before the sun, moss lets a little
    // through where it is thin.)
    let on: f32 = max(dot(n, to), 0.0);
    let ahead: f32 = max(-dot(v, to), 0.0);
    let thin: f32 = 0.7 * on + smoothstep(0.0, 0.1, on) * (0.1 * pow(ahead, 3.0) + 0.6 * pow(ahead, 14.0));
    // (Before a black sky the same dirt hid the stars: there it is dimmer, never where the air is lit; the owner, 2026-12-29: "not strong enough to bother the player".)
    let grey: vec3f = vec3f(0.2126, 0.7152, 0.0722);
    let space: f32 = smoothstep(0.06, 0.01, dot(fallsShip_().ambient, grey) / max(dot(fallsShip_().direct, grey), 1e-5));
    falls = (0.85 * falls + sun * mix(thin, (0.45 + 0.4 * (1.0 - o.thick)) * max(dot(m, to), 0.0), o.moss)) * mix(1.0, 0.3, space);
  } else {
    falls += sun * max(dot(m, to), 0.0);
  }
  // (Nothing glints under its moss.)
  // (A deep scratch is a pale line by any light.)
  let marks: vec4f = glints_(n, v, within, px) * (1.0 - o.moss);
  return vec4f((reflects(o.c.xyz) * o.c.w * (1.0 - marks.w) + 0.3 * marks.w) * falls + sun * marks.xyz, o.c.w + marks.w * (1.0 - o.c.w));
}
