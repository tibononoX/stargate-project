// Made from the game's shaders by tools/today/modules.mjs.
//! uses: badlands, fires, glade, grassSeen, ice, kit, made/blocks, made/cover, made/crowns, made/fire, made/globe, made/inputs, made/look, made/nearWaterPaint, made/pieces, made/plants, made/turf, made/wetGround, rockWalls, shoresSeen, stains, sums, world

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

// Under so much of radius, m, a moon is a rock, lumpy (world/src/map/rock.rs): most of its ground stands kilometres over its sphere, none of it mountains.
const ROCK_UNDER_: f32 = 300000.0;

fn coversHere(q: vec3f, high: f32, n_in: vec3f, px: f32, way: vec3f) {
  let n: vec3f = iceLevel_(n_in);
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
  wetSoft_ = 0.6 * waterStep_();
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
  // (Not round a wall of rock, where what tells it fades out over a point or two, canyons.wgsl `canyonTold_`: read as a low place's washed ground it drew an orange rim along every cliff. Nor
  // round a badland's bare sides, told as both: a brown band ran along its whole rim. Only where it is as dry as that, and by its forms themselves: a plain's, told by their means from
  // afar as a little of both, lost all their colours.)
  let rims_: f32 = (1.0 - smoothstep(0.95, 1.2, wets)) * (1.0 - lost(px, 22.0));
  let part_: f32 = pieceForm_.y / max(pieceForm_.x, 0.01);
  let rim_: f32 = smoothstep(0.3, 0.38, part_) * (1.0 - smoothstep(1.3, 1.6, part_)) * (1.0 - smoothstep(0.86, 0.98, pieceForm_.x + pieceForm_.y));
  // (Told as much of each, a bare side hardly begun: read as low alone, it drew a stream's bed.)
  let begun_: f32 = smoothstep(0.68, 0.78, part_) * (1.0 - smoothstep(1.2, 1.45, part_)) * (1.0 - smoothstep(1.03, 1.2, pieceForm_.x + pieceForm_.y));
  // (Taken off in `formed_`, which tells a wall by what is told whole: by what was left of it the two let a strip through between them, a thin orange ring: ticket 236.)
  formTold_ = pieceForm_;
  shoreTold_ = shoreEdge_(q, way, px);
  rimOut_ = pieceBoth_ * rims_ * max(rim_, begun_);
  besideWall_ = pieceBoth_;
  noWash_ = pieceBoth_ * rims_;
  plainHere_ = frozenPlain_(warm, summer, wetTan_ * wetTan_) * (1.0 - smoothstep(0.0002, 0.0008, wetTan_ * wetTan_));
  coverWeights(summer, warm, warm - half_, wets, growing, dryOf(rainHere, k_.z), own_.z, 0.0, ends_, s, above_);
  // (A mangrove's black mud lies on its flats alone, out of the water: where its shore slopes, and on its sea's floor, its trees stand in the beach's own sand and stones. A band of mud a few
  // metres wide ran there between the pebbles and the water, ticket 307. Nor within a hand or two of the sea's level: a beach's foot
  // may lie dead level there, a few metres wide.)
  let sandy_: f32 = cw27_ * max(smoothstep(0.003, 0.012, wetTan_), select(0.0, smoothstep(-0.40, -0.15, pieceWater_.x), waterKept()));
  cw16_ += sandy_;
  cw27_ -= sandy_;
  // (A meadow, told a little low and a little high all over, meadows.wgsl: turf holds on its banks however steep, neither rock nor grit shows through it, but where a wall of rock begins.)
  loose_ = max(loose_, (cw5_ + cw6_) * smoothstep(0.02, 0.07, min(pieceForm_.x, pieceForm_.y)) * (1.0 - smoothstep(0.0, 0.2, pieceRock_)));
  // (Nor rock nor grit through a shore's sand.)
  loose_ = max(loose_, shoreTold_);
  // (Nor does the snow that lies all year on a wall's face: what falls there now, below.)
  let faces_: f32 = wallHere_ * (1.0 - smoothstep(0.42, 0.74, n.y));
  cw1_ += faces_ * cw0_;
  cw0_ *= 1.0 - faces_;
  lines_.y *= 1.0 - faces_;
  // (Such a moon's ice lies over its rock, as from afar (globe.wgsl groundAt): by how high it stands all its ground was bare rock's (steepOver), and a moon
  // of ice, pale from afar, went dark as one came near.)
  if (world_.R_ < ROCK_UNDER_) {
    lines_.x *= 1.0 - cw0_;
  }
  lines_.x *= 1.0 - loose_;
  stony_ *= 1.0 - loose_;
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
  topCover_ = top;
  topShare_ = most;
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
  // (Peat where its forms leave it bare: told as its soil and its plants alike, or what meets there is blended as if it were green, and thin snow over it was pink.)
  soilC_ = varnished_(peated_(soilC_));
  // (A badland's clay in its rock's level beds.)
  if (clay_ > 0.0) {
    soilC_ = mix(soilC_, soilC_ * bedded_(high + fr.u_land.x, px), clay_);
  }
  grassC_ = peated_(grassC_);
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
  // (Longer in what lies low by its land's own forms, blown off what stands high: forms.wgsl. Its edge in patches of 47, 13 and 3 m, as it thaws and as it first falls
  // (soils.wgsl `ragged_`): it ended in smooth ovals, 2026-12-26; as soft as those are wide where they are too fine to be seen.)
  snowNow_ = tone(mix(-1.0, world_.kit_.z, isDry()) - seasonC_ - iceWarms_(cw0_) + 1.6 * pieceForm_.x - 0.8 * pieceForm_.y + 5.0 * ragged_, mix(0.3, 1.4, smoothstep(4.0, 40.0, px))) * (1.0 - 0.45 * pieceForm_.y);
  // (None lies on a hot springs' warm ground, nor on a flow still hot: docs/biomes-plan/04.)
  if (burns()) {
    snowNow_ *= (1.0 - smoothstep(-28.0, -6.0, fireField_)) * select(1.0, 1.0 - clamp(fireEdge_, 0.0, 1.0), fireYears_ < 4.0);
  }
  // (It lies on bare rock too, but where that is steep, as the far land has it: near, the rock was laid over it. Under both none of its covers is asked, `bareAll_`.)
  // (From some 40 degrees on it slides off: that edge in the same patches as its others, or a steep shoulder of the land was a soft brown blot on whole snow, ticket 294.)
  let slides_: f32 = mix(0.02, 0.06, smoothstep(4.0, 40.0, px));
  let lain_: f32 = snowNow_ * smoothstep(0.76 - slides_, 0.76 + slides_, n.y + 0.3 * ragged_);
  snowNow_ = mix(snowNow_, 1.0, lines_.x * smoothstep(0.0, 0.1, lain_));
  lines_.x *= 1.0 - lain_;
  // (None holds on a wall's face, only on its ledges and on what fell from it: it was one white sheet with its joints drawn on it, 2026-12-29.)
  snowNow_ *= 1.0 - faces_;
}

// (The ground at one's feet: the far land's own covers under its detail, its snow lying now among them, docs/land-up-close-plan/10 R1.)
// (By how much of it their crowns cover: few and small, towards their woods' limit, they stand in grass, not in a wood's litter.)
// Its bare soil among its plants: a desert's and every cover's without grass (biomeKit.ts), a tundra's patches and a tussock moor's by its trees' tops' noise (the far land's
// and the ground's at one's feet alike).
// (Its patches lost into their mean as they grow too small to see: globeGlsl.ts TUNDRA_SOIL.)
fn soilOf(tops: f32, px: f32) -> f32 {
  return cw3_ + cw8_ + cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + cw25_ + cw27_ + cw30_ + cw19_ * mix(0.4 * tone(tops - 0.66, 0.04), 0.07, fades(px, 11.0)) + cw2_ * mix(0.35 * tone(tops - 0.62, 0.03), 0.08, fades(px, 11.0));
}

fn summerOwn(high: f32) -> f32 {
  return own_.x - fr.u_land.z * high;
}

// Bare rock over the trees and where it is too steep for soil; snow where it lies all year (summer under -1 °C): by its place's climate so high, ragged.
// The far land's lines, and the ground's at one's feet (docs/LAND_UP_CLOSE_PLAN.md phase 1: rock and snow underfoot where they are seen from afar).
fn linesAt(q: vec3f, high: f32, n: vec3f) -> vec2f {
  let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5) + farRough(nearWay_, 0.0);
  // (Its rock's edge as ragged as the covers', soils.wgsl: in smooth ovals else.)
  // (A world without water has neither its snow line nor its bare rock over its trees' line: its ground by its past, its caps, kit.ts.)
  let bare: f32 = max(tone(3.0 - summerOwn(high + rough) - lowland_(high + rough) + 4.0 * ragged_, 12.0 * fr.u_land.z) * (1.0 - isDry()), tone(steepOver(n.y, high), 0.035));
  return vec2f(bare, tone(-1.0 - summerOwn(high + 0.7 * rough - 900.0 * max(0.0, 0.78 - n.y)), 14.0 * fr.u_land.z) * (1.0 - isDry()));
}

// Whether snow hides all of its ground there, its grass and its rock with it.
var<private> hid_: bool = false;

// How far the ground has gone into the colour its drawn grass had, `off` m from the eye.
// So far off as its grass goes: by how high the eye stands over it too, so that from the air it goes everywhere at once as one climbs, over by some 445 m. By how far off alone it
// was a disc under the eye, plain to see (the owner, 2026-12-26).
const GRASS_UNDER_: f32 = 1.6;
fn grassOff_(off: f32) -> f32 { return max(off, GRASS_UNDER_ * (fr.u_eyeAt.y - v_at.y)); }
fn grassGone_(off: f32) -> f32 { return smoothstep(0.5 * fr.u_grassReach, max(0.95 * fr.u_grassReach, 1.0), off); }

// off: how far it is, m; px: a pixel there, m. (Its patches of grass and its rock's bands lost into their mean as they grow too small to see.)
fn basesAt(q: vec3f, n: vec3f, off: f32, px: f32) {
  if (px < 9.0 && (cw2_ + cw19_ > 0.0 || (woodedC_ > 0.0 && !bareAll_))) {
    tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;
  } else {
    tops_ = 0.5;
  }
  // (How its woods stand there, read once for its grass and its crowns.)
  if (woodedC_ > 0.0) {
    standsC_ = woodsBy(q, px, 0.03, standC_) * outOfGlade_(v_at.xz - fr.u_gateAt);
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
    let gone_: f32 = grassGone_(off);
    if (gone_ > 0.0) {
      meadow_ = mix(meadow_, grassed(meadow_, crownUp_, summerOwn(v_at.y), standsC_ * woodedC_), gone_);
    }
  }
  if (!hid_) {
    stone_ = fr.u_rock * (0.9 + 0.16 * mix(tone(lookAt_(17, LOOK17_, q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5 + 1.2 * ragged_, select(0.03, 0.16, fr.u_globe.w >= 1.5)), 0.5, max(fades(px, 190.0), 0.75 * smoothstep(1.0, 6.0, px))));
  }
  // (A wall's by its beds: rockWalls.wgsl.)
  stone_ *= rockTone_;
  soil_ = mix(soilOf(tops_, px), 1.0, max(max(max(bared_, mudK_), 0.8 * stony_), fell_));
  farRoughWide(q);
}

// (What its textures are chosen by, docs/land-up-close-plan/10 phase 2: the ground at one's feet's grass and litter, the far land's woods; 0 where
// that one isn't drawn.)
var<private> grown_g: f32 = 0.0;

var<private> under_g: f32 = 0.0;

// (The cover it has most of, and how much: what lies on it is that one's.)
var<private> topCover_: i32 = 0;

var<private> topShare_: f32 = 0.0;

// (How much of a wood stands over it, 0 to 1: what it sheds lies there.)
var<private> stoodHere_: f32 = 0.0;

fn nearGround(q: vec3f, p: vec2f, steep: f32, px: f32, fine: f32, lines: vec2f, wood: ptr<function, f32>) -> vec3f {
  var turf: vec4f = vec4f(0.0);
  // (Rock, or ice, all over it, and no crown: nothing of what grows is seen, nor what lies under it.)
  let bare: bool = crownsC_ <= 0.0 && max(max(lines.x, lines.y), max(cw0_, cw1_)) >= 1.0;
  if (plantsOn_ && !bare) {
    turf = turfAt(q, p);
    // (Its woods where its cover is woods, standing as the far land's and the trees' (biomeKit.ts stand): none over the tree line, its grass grown back there.)
    let wild: f32 = turf.y;
    turf.y = woodAt_1(q, p, standC_) * crownsC_;
    turf.x *= (1.0 - 0.8 * turf.y) / max(1.0 - 0.8 * wild, 0.2) * (1.0 - bared_);
    turf.x *= (1.0 - lines.x) * (1.0 - lines.y);
    turf.y *= (1.0 - lines.x) * (1.0 - lines.y);
  }
  *wood = turf.y * tideOpen_();
  stoodHere_ = *wood;
  // (Its grass the far land's meadow, drier and greener patch by patch round it: their mean the meadow's.)
  let grass: vec3f = meadow_ * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, turf.w)) / vec3f(0.93, 0.985, 0.875);
  // Earth, darker where it is damp; under the trees, needles and dead leaves.
  // (Both soft and some 4 m wide, quiet as the eye goes off, twice as soon as the stains: with no edge of their own, from 14 m they were lumps on sand. stains.wgsl.)
  let left: f32 = stainLeft_(2.15, fine);
  let grain: f32 = 0.5 + left * (lookAt_(9, LOOK9_, q, 37) - 0.5);
  let earth: vec3f = soilC_ * (0.9 + 0.2 * grain);
  // (Little in an old stream's bed: bare wet earth. Next to none under a mangrove, whose tide takes it: `tideOpen_`.)
  let under_: f32 = smoothstep(0.15, 0.6, (*wood)) * (1.0 - 0.75 * bedOfWoods_());
  under_g = under_;
  var under: vec3f = earth;
  if (under_ > 0.0) {
    under = mix(earth, fr.u_floor * (1.0 + 0.2 * left * (lookAt_(10, LOOK10_, q, 38) - 0.5)), under_);
  }
  // (None where its covers grow none: under a thin taiga's trees it had grown all the same, 2026-12-16.)
  let grown: f32 = turf.x * (1.0 - smoothstep(0.1, 0.3, steep)) * (1.0 - smoothstep(0.5, 1.0, soil_));
  grown_g = grown;
  // (No flat flecks strewn over it any more, blades, leaves and grit: its paints have their own, and its stones are laid, ground/stones_laid.wgsl.)
  var c: vec3f = under;
  if (grown > 0.12) {
    c = mix(under, grass, smoothstep(0.3, 0.55, grown + 0.35 * (same(p / 0.31, 39) - 0.5)));
  }
  // (Its bare soil, as the far land's open ground has it.)
  c = mix(c, earth, soil_ * (1.0 - under_));
  // (A cut's bare side of peat: forms.wgsl.)
  c = mix(c, PEAT_ * (0.8 + 0.4 * grain), 0.9 * formBare_);
  if (cw1_ + cw0_ + snowNow_ + lines.x + lines.y > 0.0) {
    let stone: vec3f = stone_;
    let rock: vec3f = stone * (0.9 + 0.2 * grain);
    let snow: vec3f = fr.u_snow * (1.0 + 0.06 * (grain - 0.5));
    // (In the far land's order: its cover's rock, its cover's snow, its snow lying now (less of it under the trees), its lines.)
    c = mix(c, rock, cw1_);
    var ice: vec3f = snow;
    if (max(cw0_, lines.y) > 0.0) {
      ice = iceSeen_(q, p, v_out.xz / max(v_out.y, 0.1), px, stone, snowNow_) * (1.0 + 0.06 * (grain - 0.5));
    }
    c = mix(c, ice, cw0_);
    c = mix(c, snow * 0.97, snowNow_ * (1.0 - iceWalled_) * mix(1.0, 0.55, (*wood)));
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
