// Made from the game's shaders by tools/today/modules.mjs.
//! uses: fires, grassSeen, ice, kit, made/blocks, made/cover, made/crowns, made/fire, made/globe, made/inputs, made/look, made/nearWaterPaint, made/pieces, made/plants, made/turf, made/wetGround, sums, world

// Which of its volcanoes lie on its piece (fire.ts), a bit each.
var<private> v_fires: i32;

fn over_(x: f32, w: f32, c: f32, h: f32) -> f32 {
  return clamp((min(x + 0.5 * w, c + h) - max(x - 0.5 * w, c - h)) / w, 0.0, 1.0);
}

fn ownClimate() {
  k_ = v_k;
  own_ = vec4f(v_climate.x + fr.u_land.z * fr.u_land.x + k_.x, v_climate.y, k_.y, k_.x);
}

// (Its craters seen at three places a pixel: relief.ts cratersOf6.)
const v_kind: i32 = 4;

const v_thin: f32 = 0.0;

const v_paint: vec4f = vec4f(0.0);

// (The terrain lit pixel by pixel, by its own height and its own star's height there (globeGlsl.ts starLitAt), its woods and stones too:
// docs/real-sky-plan/05 phase 3. All else by the eye's, u_direct and u_ambient.)
var<private> landDirect_: vec3f;

var<private> landAmbient_: vec3f;

var<private> landGround_: vec3f;

// Its covers here (cover.ts: one a spot, a pixel wide at their borders) and their tones now, mixed by their shares: its open ground's plants, its woods'
// canopy, its soil, how wooded (docs/LAND_UP_CLOSE_PLAN.md phase 3); the season's warmth now over its year's (its north's or its south's).
var<private> grassC_: vec3f;

var<private> leafC_: vec3f;

// How much of the north's year a place has (its woods' crowns, canopy.ts crownNorth_).
var<private> north_: f32 = 1.0;

var<private> soilC_: vec3f;

var<private> woodedC_: f32;

// How much of it its crowns hide, seen from above (cover.ts CROWNS_GLSL): what is painted where no tree is drawn.
var<private> crownsC_: f32;

// How its trees stand there, where it lies (cover.ts standHere, biomeKit.ts stand).
var<private> standC_: vec3f;

// How many firs are among its woods' trees (cover.ts firShare).
var<private> firsC_: f32;

var<private> seasonC_: f32;

// The field that breaks its covers' borders there (and its snow's: none of its ice's, nearWaterPaint.ts).
var<private> fieldC_: f32;

var<private> snowNow_: f32;

// The colours the far land and the ground at one's feet share (docs/land-up-close-plan/10 R1): its trees' tops' lumps (and its soil's patches), its
// meadow's grass, its rock in bands by height (its bare rock's, its cover's too).
// (Worked out once a pixel, before either is drawn and out of their branches (basesAt): their derivatives taken where every pixel takes them, each
// read once. Within the branches, copied into both, they had doubled the land's compile on Windows, 2026-12-11.)
var<private> tops_: f32;

var<private> meadow_: vec3f;

var<private> stone_: vec3f;

var<private> soil_: f32;

var<private> standsC_: f32 = 0.0;

var<private> lines_: vec2f;

var<private> woods_g: f32 = 0.0;

// How sunny its slope n (the chart's frame at its origin) is: facing the equator, by the sine of its slope (cover.ts SHIFTS); none near the equator.
fn sunnyOf(n: vec3f) -> f32 {
  return -sign(v_north.z) * smoothstep(0.05, 0.3, abs(v_north.z)) * dot(n.xz, v_north.xy);
}

// Whether the tones of its covers, their woods and their stands are asked too: not where a ring holds its ground.
var<private> tonesToo_: bool = true;
// Whether rock or snow hides all of its covers there.
var<private> bareAll_: bool = false;

fn coversHere(q: vec3f, high: f32, n: vec3f, px: f32, way: vec3f) {
  nearWay_ = way;
  toneQ_ = q;
  // (Where it lies and how its slope faces: docs/LAND_UP_CLOSE_PLAN.md phase 4.)
  let sr: vec2f = shiftedBy(own_.x - fr.u_land.z * high, own_.y, v_shape.x, v_shape.y, v_shape.z, sunnyOf(n));
  let summer: f32 = sr.x;
  let rainHere: f32 = sr.y;
  let half_: f32 = own_.w;
  let warm: f32 = summer - half_;
  let wets: f32 = rainHere / max(0.02, 0.02 * warm + own_.z);
  told_ = false;
  toldRough_ = roughOf(nearWay_);
  toldChoice_ = choiceAt(q, px);
  told_ = true;
  lines_ = linesAt(q, high, n);
  let field: f32 = toldChoice_ + farField(nearWay_, 0.0);
  // (Its borders a pixel wide: how much its margins change across one.)
  let ends_: f32 = field + coverEnds(v_at.xz, px);
  let s: f32 = 0.6 * (fwidth(ends_) + fwidth(summer) / 1.5) + 0.002 + endsWide(px);
  farCoverWide(field);
  stonyBy(n.y, steepOver(n.y, high), v_shape.y, fwidth(n.y));
  let growing: f32 = growingWarmth(warm, half_);
  // (How wet it is there, by its own water, its sea's apart: wetGround.ts, land.ts sharesAt.)
  let above_: f32 = overSea(high - fr.u_land.x, sealess_);
  wetLow_ = select(-pieceWater_.x, 1000.0, !waterKept() || pieceWater_.x < -59.0 || pieceWater_.z > 0.05 || gravelOf(pieceWater_.w) > 0.45 || (pieceWater_.y < 0.0118 && seasOwn(-pieceWater_.x, high - fr.u_land.x)));
  wetSoft_ = 0.6 * fwidth(pieceWater_.x);
  wetRun_ = step(0.0118, pieceWater_.y);
  // (n as the chart's origin has it, its up y: sunnyOf.)
  let up_: f32 = clamp(n.y, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  wetFloor_ = v_shape.x;
  var t1_: f32;
  if (abs(above_) < 2.4 && wetTan_ < 0.06 && waterKept()) {
    t1_ = tideOf(lookAt_(20, LOOK20_, q, 97), wetLow_);
  } else {
    t1_ = 0.0;
  }
  wetTide_ = t1_;
  coverWeights(summer, warm, warm - half_, wets, growing, dryOf(rainHere, k_.z), own_.z, 0.0, ends_, s, above_);
  // (What fire laid over them, by its live volcanoes: fire.ts.)
  if (burns()) {
    fireAt(v_q, px);
    fired(warm, wets, field, above_);
  }
  let north: f32 = smoothstep(-0.05, 0.05, v_north.z);
  north_ = north;
  if (tonesToo_) {
  bareAll_ = max(max(lines_.x, lines_.y), max(cw0_, cw1_)) >= 1.0;
  // (One cover a spot but at its borders: that one's tones alone; one hemisphere's but near the equator.)
  var top: i32 = 0;
  var most: f32 = cw0_;
  if (cw1_ > most) {
    most = cw1_;
    top = 1;
  }
  if (cw2_ > most) {
    most = cw2_;
    top = 2;
  }
  if (cw3_ > most) {
    most = cw3_;
    top = 3;
  }
  if (cw4_ > most) {
    most = cw4_;
    top = 4;
  }
  if (cw5_ > most) {
    most = cw5_;
    top = 5;
  }
  if (cw6_ > most) {
    most = cw6_;
    top = 6;
  }
  if (cw7_ > most) {
    most = cw7_;
    top = 7;
  }
  if (cw8_ > most) {
    most = cw8_;
    top = 8;
  }
  if (cw9_ > most) {
    most = cw9_;
    top = 9;
  }
  if (cw10_ > most) {
    most = cw10_;
    top = 10;
  }
  if (cw11_ > most) {
    most = cw11_;
    top = 11;
  }
  if (cw12_ > most) {
    most = cw12_;
    top = 12;
  }
  if (cw13_ > most) {
    most = cw13_;
    top = 13;
  }
  if (cw14_ > most) {
    most = cw14_;
    top = 14;
  }
  if (cw15_ > most) {
    most = cw15_;
    top = 15;
  }
  if (cw16_ > most) {
    most = cw16_;
    top = 16;
  }
  if (cw17_ > most) {
    most = cw17_;
    top = 17;
  }
  if (cw18_ > most) {
    most = cw18_;
    top = 18;
  }
  if (cw19_ > most) {
    most = cw19_;
    top = 19;
  }
  if (cw20_ > most) {
    most = cw20_;
    top = 20;
  }
  if (cw21_ > most) {
    most = cw21_;
    top = 21;
  }
  if (cw22_ > most) {
    most = cw22_;
    top = 22;
  }
  if (cw23_ > most) {
    most = cw23_;
    top = 23;
  }
  if (cw24_ > most) {
    most = cw24_;
    top = 24;
  }
  if (cw25_ > most) {
    most = cw25_;
    top = 25;
  }
  if (cw26_ > most) {
    most = cw26_;
    top = 26;
  }
  if (cw27_ > most) {
    most = cw27_;
    top = 27;
  }
  if (cw28_ > most) {
    most = cw28_;
    top = 28;
  }
  if (cw29_ > most) {
    most = cw29_;
    top = 29;
  }
  if (cw30_ > most) {
    most = cw30_;
    top = 30;
  }
  if (cw31_ > most) {
    most = cw31_;
    top = 31;
  }
  if (most > 0.999) {
    grassC_ = toneOf(north, top, 0);
    leafC_ = toneOf(north, top, 1);
    soilC_ = toneOf(north, top, 2);
  } else {
    let h: i32 = select(32, 0, north > 0.5);
    grassC_ = tonesOf(h, 0);
    leafC_ = tonesOf(h, 1);
    soilC_ = tonesOf(h, 2);
    if (north > 0.001 && north < 0.999) {
      let o: i32 = 32 - h;
      let k: f32 = select(north, 1.0 - north, north > 0.5);
      grassC_ = mix(grassC_, tonesOf(o, 0), k);
      leafC_ = mix(leafC_, tonesOf(o, 1), k);
      soilC_ = mix(soilC_, tonesOf(o, 2), k);
    }
  }
  woodedC_ = 1.00 * cw3_ + 1.00 * cw4_ + 0.25 * cw7_ + 1.00 * cw8_ + 0.10 * cw16_ + 1.00 * cw20_ + 0.35 * cw21_ + 0.02 * cw22_ + 1.00 * cw23_ + 0.50 * cw24_ + 0.70 * cw25_ + 0.12 * cw26_ + 1.00 * cw27_ + 0.60 * cw29_ + 0.40 * cw31_;
  // (Its woods thinning towards their limit as their trees do: land.ts woodedAt, docs/LAND_UP_CLOSE_PLAN.md phase 5.)
  // (A marsh's trees a step above its water alone: wetGround.ts MARSH_TREES.)
  woodedC_ -= 0.50 * cw24_ * (1.0 - smoothstep(0.75, 0.95, wetLow_));
  let grown_: f32 = grownIn(growing, 0.0, wets, field);
  if (woodedC_ > 0.0) {
    crownsC_ = max(0.0, woodedC_ - crownsLess(wets, mix(lookAt_(35, LOOK35_, q, 2091), 0.5, fades(px, 700.0)))) * crownsGrown(grown_);
  } else {
    crownsC_ = 0.0;
  }
  woodedC_ *= 0.20 + 0.80 * grown_;
  standC_ = standHere(v_shape.x, v_shape.y, sunnyOf(n));
  firsC_ = firShare(warm, field);
  }
  // (Its season now: its winter's warmth at its year's coldest, the field making its snow's edge ragged.)
  let snowField_: f32 = field - 2.0 * farField(nearWay_, 0.0);
  seasonC_ = warm + half_ * mix(-fr.u_season, fr.u_season, north) + 1.5 * snowField_;
  fieldC_ = snowField_;
  // (None on a world without water but a Mars's frost, where it is as cold then as its caps are all summer: kit.ts, worldGlsl.ts kit_.)
  snowNow_ = tone(mix(-1.0, world_.kit_.z, isDry()) - seasonC_ - cw0_ * iceWarms_(), 0.3);
  // (None lies on a hot springs' warm ground, nor on a flow still hot: docs/biomes-plan/04.)
  if (burns()) {
    snowNow_ *= (1.0 - smoothstep(-28.0, -6.0, fireField_)) * select(1.0, 1.0 - clamp(fireEdge_, 0.0, 1.0), fireYears_ < 4.0);
  }
}

// (The ground at one's feet: the far land's own covers under its detail, its snow lying now among them, docs/land-up-close-plan/10 R1.)
// (By how much of it their crowns cover: few and small, towards their woods' limit, they stand in grass, not in a wood's litter.)
// Its bare soil among its plants: a desert's and every cover's without grass (biomeKit.ts), a tundra's patches by its trees' tops' noise (the far land's
// and the ground's at one's feet alike).
// (Its patches lost into their mean as they grow too small to see: globeGlsl.ts TUNDRA_SOIL.)
fn soilOf(tops: f32, px: f32) -> f32 {
  return cw3_ + cw8_ + cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + cw19_ + cw25_ + cw27_ + cw30_ + cw2_ * mix(0.35 * tone(tops - 0.62, 0.03), 0.08, fades(px, 11.0));
}

fn summerOwn(high: f32) -> f32 {
  return own_.x - fr.u_land.z * high;
}

// Bare rock over the trees and where it is too steep for soil; snow where it lies all year (summer under -1 °C): by its place's climate so high, ragged.
// The far land's lines, and the ground's at one's feet (docs/LAND_UP_CLOSE_PLAN.md phase 1: rock and snow underfoot where they are seen from afar).
fn linesAt(q: vec3f, high: f32, n: vec3f) -> vec2f {
  let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5) + farRough(nearWay_, 0.0);
  // (A world without water has neither its snow line nor its bare rock over its trees' line: its ground by its past, its caps, kit.ts.)
  let bare: f32 = max(tone(3.0 - summerOwn(high + rough), 12.0 * fr.u_land.z) * (1.0 - isDry()), tone(steepOver(n.y, high), 0.035));
  return vec2f(bare, tone(-1.0 - summerOwn(high + 0.7 * rough - 900.0 * max(0.0, 0.78 - n.y)), 14.0 * fr.u_land.z) * (1.0 - isDry()));
}

// Whether snow hides all of its ground there, its grass and its rock with it.
var<private> hid_: bool = false;

// off: how far it is, m; px: a pixel there, m. (Its patches of grass and its rock's bands lost into their mean as they grow too small to see.)
fn basesAt(q: vec3f, n: vec3f, off: f32, px: f32) {
  if (px < 9.0 && (cw2_ > 0.0 || (woodedC_ > 0.0 && !bareAll_))) {
    tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;
  } else {
    tops_ = 0.5;
  }
  // (How its woods stand there, read once for its grass and its crowns.)
  if (woodedC_ > 0.0) {
    standsC_ = woodsBy(q, px, 0.03, standC_);
  } else {
    standsC_ = 0.0;
  }
  hid_ = lines_.y >= 1.0 || (lines_.x <= 0.0 && (cw0_ >= 1.0 || (snowNow_ >= 1.0 && (crownsC_ <= 0.0 || (off > fr.u_nearGround.y && standsC_ <= 0.0)))));
  bareAll_ = bareAll_ || hid_;
  meadow_ = grassC_;
  stone_ = fr.u_rock;
  if (!bareAll_) {
    var dry_: f32 = 0.5;
    if (fades(px, 47.0) < 1.0) {
      dry_ = mix(lookAt_(14, LOOK14_, q, 44), 0.5, fades(px, 47.0));
    }
    meadow_ = mix(grassC_ * vec3f(0.8, 0.9, 0.78), grassAt(grassC_, dry_), 0.5);
    // (Under its grass, where its tufts are drawn no more: as they melt into the same, grassCards.ts cardVs.)
    let gone_: f32 = smoothstep(0.5 * fr.u_grassReach, max(0.95 * fr.u_grassReach, 1.0), off);
    if (gone_ > 0.0) {
      meadow_ = mix(meadow_, grassed(meadow_, crownUp_, summerOwn(v_at.y), standsC_ * woodedC_), gone_);
    }
  }
  if (!hid_) {
    stone_ = fr.u_rock * (0.9 + 0.16 * mix(tone(lookAt_(17, LOOK17_, q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5 + 1.2 * ragged_, select(0.03, 0.16, fr.u_globe.w >= 1.5)), 0.5, fades(px, 190.0)));
  }
  soil_ = mix(soilOf(tops_, px), 1.0, max(max(bared_, mudK_), 0.8 * stony_));
  farRoughWide(q);
}

// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
fn person(n: vec3f, eye: vec3f, all_: vec3f, open_: f32) -> vec3f {
  let own: vec3f = reflects(mix(v_paint.xyz, v_color, tone(v_paint.w - 0.5, 0.002)));
  let strong: f32 = clamp(dot(fr.u_direct, vec3f(1.0)) / max(dot(all_, vec3f(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  let from_: vec3f = normalize(mix(vec3f(0.0, 1.0, 0.0) + 0.25 * vec3f(eye.x, 0.0, eye.z), fr.u_sunTo * 1.6, strong));
  let dark: f32 = v_look.x;
  let facing: f32 = dot(n, from_);
  let seen_: f32 = facing - 0.7 * dark;
  let lit: f32 = (0.5 * tone(seen_ + 0.02, 0.002) + 0.5 * tone(seen_ - 0.3, 0.002)) * mix(1.0, open_, strong);
  let high: f32 = tone(seen_ - 0.8, 0.002) * lit;
  let deep: f32 = tone(dark - 0.62 - 0.2 * facing, 0.002);
  let gloss: f32 = v_look.y;
  let low: f32 = 0.76 - 0.14 * strong;
  // (Its shade the sky's light, as blue as the air makes it: docs/real-sky-plan/05 phase 2; the 2D's was a share of all the light, tinted by hand.)
  // (In the shade the sky's light, and the sunlit ground's as much as he faces it: light.ts groundLight.)
  let dim: vec3f = mix(all_ * vec3f(low, low + 0.015, low + 0.06), fr.u_ambient + fr.u_groundLight * (0.5 - 0.5 * n.y), strong);
  let shade: vec3f = dim * select(vec3f(1.0), vec3f(1.14, 0.98, 0.9), abs(gloss - 0.15) < 0.05);
  var light: vec3f = mix(shade * (1.0 - 0.3 * deep), all_ * (1.0 + 0.07 * high), lit * (1.0 - 0.45 * deep));
  let rim: f32 = 1.0 - dot(n, eye);
  light += (all_ - dim) * 0.55 * (1.0 - lit) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1), 0.002) * (1.0 - deep);
  let glint: f32 = tone(dot(n, normalize(from_ + eye)) - mix(0.93, 0.972, gloss), 0.002) * smoothstep(0.1, 0.9, gloss) * (1.0 - dark) * step(0.0, facing + 0.15) * mix(1.0, open_, strong);
  // (The gate's light on him as on all else: the place's lamps, after this.)
  return own * light + (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * all_ * glint * 0.6;
}

// (What its textures are chosen by, docs/land-up-close-plan/10 phase 2: the ground at one's feet's grass and litter, the far land's woods; 0 where
// that one isn't drawn.)
var<private> grown_g: f32 = 0.0;

var<private> under_g: f32 = 0.0;

// Small flat shapes strewn about, one in each square of a grid turned its own way: how much of one is here, its chance, which half of it.
fn strewn(p_in: vec2f, size: f32, narrow: f32, n: i32, px: f32) -> vec3f {
  var p = p_in;
  let t: f32 = f32(n);
  p = vec2f(p.x * cos_(t) - p.y * sin_(t), p.x * sin_(t) + p.y * cos_(t)) / size;
  let i: vec2i = vec2i(floor(p));
  let r: vec3f = vec3f(one(i, n), one(i, n + 50), one(i, n + 90));
  var q: vec2f = fract(p) - 0.5 - 0.34 * (r.xy - 0.5);
  let a: f32 = r.z * 6.283;
  q = vec2f(q.x * cos_(a) + q.y * sin_(a), q.y * cos_(a) - q.x * sin_(a));
  let w: f32 = narrow * (1.0 - pow_(abs(q.x) / (0.2 + 0.12 * r.x), 1.6));
  let e: f32 = px / size;
  return vec3f(smoothstep(-e, e, w - abs(q.y)) * (1.0 - smoothstep(narrow * 0.7, narrow * 2.4, e)), r.x * 0.5 + r.y * 0.5, step(0.0, q.y));
}

fn nearGround(q: vec3f, p: vec2f, steep: f32, px: f32, lines: vec2f, wood: ptr<function, f32>) -> vec3f {
  var turf: vec4f = vec4f(0.0);
  if (plantsOn_) {
    turf = turfAt(q, p);
    // (Its woods where its cover is woods, standing as the far land's and the trees' (biomeKit.ts stand): none over the tree line, its grass grown back there.)
    let wild: f32 = turf.y;
    turf.y = woodAt_1(q, p, standC_) * crownsC_;
    turf.x *= (1.0 - 0.8 * turf.y) / max(1.0 - 0.8 * wild, 0.2) * (1.0 - bared_);
    turf.x *= (1.0 - lines.x) * (1.0 - lines.y);
    turf.y *= (1.0 - lines.x) * (1.0 - lines.y);
  }
  *wood = turf.y;
  // (Its grass the far land's meadow, drier and greener patch by patch round it: their mean the meadow's.)
  let grass: vec3f = meadow_ * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, turf.w)) / vec3f(0.93, 0.985, 0.875);
  // Earth, darker where it is damp; under the trees, needles and dead leaves.
  let grain: f32 = lookAt_(9, LOOK9_, q, 37);
  let earth: vec3f = soilC_ * (0.9 + 0.2 * grain);
  let under_: f32 = smoothstep(0.15, 0.6, (*wood));
  under_g = under_;
  let under: vec3f = mix(earth, fr.u_floor * (0.9 + 0.2 * lookAt_(10, LOOK10_, q, 38)), under_);
  // (None where its covers grow none: under a thin taiga's trees it had grown all the same, 2026-12-16.)
  let grown: f32 = turf.x * (1.0 - smoothstep(0.1, 0.3, steep)) * (1.0 - smoothstep(0.5, 1.0, soil_));
  grown_g = grown;
  let a: vec3f = strewn(p, 0.25, 0.1, 61, px);
  let b: vec3f = strewn(p, 0.16, 0.11, 62, px);
  let d: vec3f = strewn(p + 3.1, 0.1, 0.13, 63, px);
  // (Its grass under its blades and its blades, by how much of it they cover: STREWN_COVER, their mean the grass's.)
  var c: vec3f = mix(under, grass * 0.9758, smoothstep(0.3, 0.55, grown + 0.35 * (same(p / 0.31, 39) - 0.5)));
  // (Where one becomes the other, leaf by leaf and blade by blade: never an outline.)
  for (var i: i32 = 0; i < 3; i++) {
    let s: vec3f = select(select(d, b, i == 1), a, i == 0);
    let chance: f32 = fract(s.y * 9.7);
    let blade: vec3f = grass * 1.1347 * (0.74 + 0.36 * s.y + 0.07 * s.z);
    let litter: vec3f = mix(fr.u_floor * (0.72 + 0.75 * s.y), vec3f(0.56, 0.38, 0.17), step(0.86, chance) * 0.7) * (0.92 + 0.12 * s.z);
    let grit: vec3f = mix(soilC_ * (0.78 + 0.5 * s.y), fr.u_rock * 0.9, step(0.8, chance));
    c = mix(c, select(select(grit, litter, (*wood) > 0.3 * chance + 0.12), blade, chance < grown * 1.15), s.x * step(0.25, s.y));
  }
  // (Its bare soil, as the far land's open ground has it.)
  c = mix(c, earth, soil_ * (1.0 - under_));
  if (cw1_ + cw0_ + snowNow_ + lines.x + lines.y > 0.0) {
    let stone: vec3f = stone_;
    var rock: vec3f = stone * (0.9 + 0.2 * grain);
    for (var i: i32 = 0; i < 2; i++) {
      let s: vec3f = select(d, a, i == 0);
      rock = mix(rock, stone * (0.62 + 0.6 * s.y), s.x * step(0.3, s.y));
    }
    let snow: vec3f = fr.u_snow * (1.0 + 0.06 * (grain - 0.5)) * (1.0 - select(0.0, 0.06, fr.u_globe.w < 1.5) * b.x * step(0.6, b.y));
    // (In the far land's order: its cover's rock, its cover's snow, its snow lying now (less of it under the trees), its lines.)
    c = mix(c, rock, cw1_);
    var ice: vec3f = snow;
    if (max(cw0_, lines.y) > 0.0) {
      ice = iceSeen_(q, p, v_out.xz / max(v_out.y, 0.1), px, stone, snowNow_) * (1.0 + 0.06 * (grain - 0.5));
    }
    c = mix(c, ice, cw0_);
    c = mix(c, snow * 0.97, snowNow_ * mix(1.0, 0.55, (*wood)));
    c = mix(c, rock, lines.x);
    c = mix(c, ice, lines.y);
  }
  return c;
}

fn mixed(v_in: vec3u) -> u32 {
  var v = v_in;
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return (v.x ^ v.y) ^ v.z;
}
