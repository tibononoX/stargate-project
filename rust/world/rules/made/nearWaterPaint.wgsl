// Made from the game's shaders by tools/today/modules.mjs.
//! uses: apart, bound, flow, lakeIce, lakeMean, made/blocks, made/cover, made/crowns, made/ground, made/inputs, made/look, made/pieces, made/sky, made/wetGround, meresPaint, seaDepth, shallows, shoresSeen

// Of its ground, how much is bare for its water's sake, its salt's crust, its gravel, its shore's wet edge, its water and its ice (nearWaterPaint.ts).
var<private> bared_: f32 = 0.0;

var<private> saltK_: f32 = 0.0;

var<private> gravelK_: f32 = 0.0;

var<private> dampK_: f32 = 0.0;

var<private> waterK_: f32 = 0.0;

var<private> riverK_: f32 = 0.0;

// How much of its bed, its water drawn apart from it, shows its own stones: down to 1 or 2 m, where the waves lay it bare.
var<private> bedBare_: f32 = 0.0;

var<private> filmK_: f32 = 0.0;

var<private> iceK_: f32 = 0.0;

// How much of it a lake's or a river's ice is, not the sea's; what its water shows under that; how much of it is under snow.
var<private> lakeK_: f32 = 0.0;

var<private> underIce_: vec3f = vec3f(0.0);

var<private> lakeSnow_: f32 = 0.0;

// Its wet ground's mud, bare at its water's edge, and a bog's pools (wetGround.ts).
var<private> mudK_: f32 = 0.0;

var<private> poolK_: f32 = 0.0;

// 1 where its sea does not reach (terrain.ts sealess).
var<private> sealess_: f32 = 0.0;

// How much of it a river's water hides, worked out by each pixel (riverPixels.ts).
var<private> shareK_: f32 = 0.0;

// Its ground by its water: before its colours are mixed (soilC_, woodedC_: coversHere's), its salt's, its gravel's and its shore's where they lie. (dD: how much its
// depth changes across a pixel; px: the pixel, m; ny: how far up its big forms face.)
fn groundByWater(q: vec3f, px: f32, dD: f32, ny: f32) {
  let w: vec4f = pieceWater_;
  let stones: f32 = gravelOf(w.w);
  let wet_: f32 = wetGround();
  // (A bog's pools of brown water, their share alone where a pixel is too wide to see them; none under its snow.)
  let bog_: f32 = cw26_ * (1.0 - snowNow_);
  if (bog_ > 0.01) {
    poolK_ = bog_ * mix(poolOf(lookAt_(13, LOOK13_, q, 43), lookAt_(11, LOOK11_, q, 41), wetTan_), 0.15 * (1.0 - smoothstep(0.05, 0.08, wetTan_)), smoothstep(6.0, 30.0, px));
    filmK_ = 0.8 * poolK_;
  }
  if (w.x <= -59.0 && w.y <= 0.0 && w.z == 0.0 && stones <= 0.0) {
    return;
  }
  // (Over 2.3 m above its water, no river in its pixel, no salt and no gravel: nothing below but its loess.)
  if (w.x < -2.3 - 0.5 * dD && w.y <= 0.023622047244094488 && w.z <= 0.1 && stones < 0.02 && !drowned()) {
    soilC_ = mix(soilC_, vec3f(0.720, 0.640, 0.440), 0.5 * clamp(-w.z, 0.0, 1.0));
    grassC_ = mix(grassC_, vec3f(0.720, 0.640, 0.440), 0.4 * clamp(-w.z, 0.0, 1.0));
    return;
  }
  // (Not asked over deep water, whose shores, whose salt and whose gravel are all told without it.)
  var n: f32 = 0.0;
  if (w.x < 3.0 + dD || w.z > 0.0 || stones >= 0.02) {
    n = mix(0.6 * lookAt_(11, LOOK11_, q, 41) + 0.4 * lookAt_(13, LOOK13_, q, 43), 0.5, smoothstep(8.0, 60.0, px)) - 0.5;
  }
  saltK_ = smoothstep(0.18, 0.48, w.z * (1.0 + 1.2 * n)) * smoothstep(0.91, 0.97, ny);
  // (Its wet season's film of still water: nearWater.ts FILM.)
  if (saltK_ > 0.0) {
    let turn: f32 = mix(-fr.u_season, fr.u_season, north_);
    filmK_ = max(filmK_, smoothstep(0.35, 0.6, w.z) * smoothstep(0.6, 0.8, 0.5 + 0.5 * turn * clamp((own_.z - 0.14) / 0.14, -1.0, 1.0) + 0.3 * n));
  }
  // (What grows out of wet ground's water stands in black mud, where a bare bank has its gravel: wetGround.ts.)
  gravelK_ = (1.0 - wet_) * 0.9 * smoothstep(0.2, 0.5, stones + 0.3 * n * step(0.04, stones));
  // (Its shore's as wide as a pixel sees it.)
  let soft: f32 = 0.5 * dD;
  var shore: f32 = (1.0 - wet_) * smoothstep(-1.3 - soft, -0.15 + soft, w.x + 1.6 * n);
  dampK_ = smoothstep(-0.3 - soft, -0.02 + soft, w.x + 0.15 * n);
  mudK_ = wet_ * smoothstep(-0.4 - soft, -0.04 + soft, w.x + 0.5 * n);
  riverK_ = smoothstep(0.3, 0.7, w.y / 0.023622047244094488);
  shareK_ = clamp((w.y - 0.023622047244094488) / 0.9763779527559056, 0.0, 1.0);
  // (The bed a river lies on, some of it seen through: bare and wet under as much of a pixel as its water takes, however little.)
  // (A shore's sand is wet and bare there, no gravel.)
  if (shoreTold_ > 0.0 && w.x > -2.4) {
    shore *= 1.0 - shoreTold_;
    dampK_ = max(dampK_, shoreTold_ * shoreWet_(q, nearWay_, -w.x, soft));
    let lies: vec4f = shoreLies_(q, nearWay_, -w.x, soft, px);
    soilC_ = mix(soilC_, mix(soilC_ * lies.xyz, vec3f(0.075, 0.055, 0.032), lies.w), shoreTold_);
  }
  shore = max(shore, min(1.0, 1.7 * shareK_));
  dampK_ = max(dampK_, min(1.0, mix(1.7, 2.9, gravelK_) * shareK_));
  // (Still water lies level: none up a shore's steep side, where the depth between two of the mesh's points drew it in teeth.)
  // (Under still water its floor is pale, as the sea has it from a quarter of a metre down (seaDepth.wgsl): dark as what is wet in the air, a flat shore had a black band some tens of metres
  // wide in its thinnest water. A swamp's and a bog's stay dark.)
  // (Come by and by: all at once at the still level, it was a dark line there that stood while the waves went to and fro over it, and a milky band beside the beach's pebbles where they had drained.)
  let still_: f32 = 0.9 * (1.0 - riverK_) * (1.0 - clamp(cw24_ + cw25_ + cw26_, 0.0, 1.0));
  let pale: f32 = still_ * smoothstep(-0.02, 0.45 + soft, w.x);
  let under_: f32 = still_ * smoothstep(-0.28 - soft, 0.35 + soft, w.x);
  dampK_ *= 1.0 - under_;
  mudK_ *= 1.0 - under_;
  bedBare_ = sunk_ * step(0.0, w.x) * (1.0 - smoothstep(1.0, 2.2, w.x));
  waterK_ = max(smoothstep(-soft - 1e-4, soft + 1e-4, w.x) * max(riverK_, smoothstep(0.80, 0.94, ny)), shareK_);
  // (Still and dark under its trees and its reeds, the sky on it: as a salt flat's film has it.)
  filmK_ = max(filmK_, 0.85 * waterK_ * wet_ * (1.0 - smoothstep(0.7, 1.9, w.x)) * (1.0 - smoothstep(0.3, 0.7, snowNow_)));
  // (Not on a bed whose water is drawn apart from it: that water has the sky on it.)
  filmK_ *= 1.0 - sunk_ * step(0.0, w.x);
  bared_ = max(max(saltK_, gravelK_), max(shore, waterK_ * (1.0 - shoreTold_)));
  // (The eye under it: its bed alone, not darkened as what is wet in the air is; the water between is pass/smooth.wgsl's.)
  if (drowned()) {
    dampK_ *= step(w.x, 0.0);
    waterK_ = 0.0;
    filmK_ = 0.0;
  }
  let gravel: vec3f = mix(vec3f(0.600, 0.570, 0.500), soilC_, 0.35);
  soilC_ = mix(soilC_, gravel, max(gravelK_, 0.7 * shore));
  if (pale > 0.0) {
    // (Through its water as the sea's own floor is seen, so that the one goes over into the other.)
    let warm: f32 = shallowsWarm(own_.x - 2.0 * own_.w - fr.u_land.z * fr.u_land.x);
    soilC_ = mix(soilC_, seaShown(seaOver(max(w.x, 0.0), reflects(mix(BED_SAND_COLD_, BED_SAND_WARM_, warm)), warm)), pale);
  }
  soilC_ = mix(soilC_, vec3f(0.880, 0.860, 0.800), saltK_);
  // (Its loess, a pale silt, most where little grows on it.)
  soilC_ = mix(soilC_, vec3f(0.720, 0.640, 0.440), 0.5 * clamp(-w.z, 0.0, 1.0));
  grassC_ = mix(grassC_, vec3f(0.720, 0.640, 0.440), 0.4 * clamp(-w.z, 0.0, 1.0));
  woodedC_ *= 1.0 - bared_;
  crownsC_ *= 1.0 - bared_;
}

// Its water over its ground c: its bed seen through its shallows, then its own colour by how deep it is; its ice in its cold (frozen all year where its summer
// stays cold; its season's now over its year's). As the planet has it from afar.
fn waterOver(c_in: vec3f, q: vec3f, p: vec2f, high: f32, px: f32) -> vec3f {
  var c = c_in;
  let w: vec4f = pieceWater_;
  let deep: f32 = max(0.0, w.x);
  let salt: f32 = clamp(w.z, 0.0, 1.0);
  c *= mix(vec3f(1.0), vec3f(0.62, 0.62, 0.66), dampK_ * (1.0 - 0.5 * saltK_)) * (1.0 - 0.18 * filmK_);
  c = mix(c, vec3f(0.085, 0.060, 0.040), 0.92 * poolK_);
  if (waterK_ <= 0.0) {
    return c;
  }
  // (A river's, narrow and its bed dark under it, a lake's as the sea's: by how deep each is.)
  let still: vec3f = mix(seaAt(-deep), vec3f(0.200, 0.460, 0.480), 0.7 * salt);
  var own: vec3f = mix(still, vec3f(0.060, 0.160, 0.240), riverK_);
  // (Black in a swamp, brown in a bog, over the peat and the leaves that stain it: docs/biomes-plan/04.)
  // (Not a river's where most of its pixel is its bank: near one its water runs clear between its reeds.)
  own = mix(own, vec3f(0.100, 0.100, 0.070), (1.0 - riverK_ * step(w.x, 0.0)) * (1.0 - smoothstep(0.7, 1.9, deep)) * clamp(0.9 * (cw25_ + cw26_) + 0.5 * cw24_, 0.0, 1.0));
  own = mix(c, own, max(1.0 - exp(-1.6 * (1.0 - sunk_) * deep), shareK_ / max(waterK_, 1e-3)));
  // (White water, and what is under it paler for the air it beats in.)
  flowSeen_(deep, px);
  own = mix(own, vec3f(0.360, 0.500, 0.510), 0.35 * white_);
  own = mix(own, vec3f(0.700, 0.760, 0.770), 0.88 * white_);
  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, -deep);
  let summer: f32 = own_.x - fr.u_land.z * high;
  let ice: f32 = iceNear(max(smoothstep(2.0, -1.0, summer - sooner), smoothstep(-1.0, 1.0, (-1.0 - (seasonC_ - 1.5 * fieldC_) + sooner) / 0.3)), summer, seasonC_ - 1.5 * fieldC_, deep, high - fr.u_land.x, q, px);
  iceK_ = waterK_ * ice;
  if (ice > 0.0) {
    // (The sea's white and grey; a lake's clear, snow blown together on it, a river's most of it under snow.)
    let lakes: f32 = smoothstep(1.0, 3.0, abs(high - fr.u_land.x));
    var blown: f32 = 0.5;
    if (lakes < 1.0) {
      blown = mix(0.5 * lookAt_(13, LOOK13_, q, 43) + 0.5 * lookAt_(11, LOOK11_, q, 41), 0.5, smoothstep(8.0, 60.0, px));
    }
    let some: f32 = max(lakeSnowed_(summer), 0.8 * riverK_);
    lakeSnow_ = select(some, lakeCovered_(q, p, some, px), lakes > 0.0 && px < 6.0);
    lakeK_ = iceK_ * lakes;
    if (lakes > 0.0) {
      lakeNet_ = lakeCracked_(q, px);
    }
    underIce_ = own;
    own = mix(own, mix(mix(vec3f(0.660, 0.770, 0.820), fr.u_snow * 0.97, clamp(0.3 + 0.9 * blown, 0.0, 1.0)), lakeIceOf_(own, lakeSnow_), lakes), ice);
  }
  return mix(c, own, waterK_);
}

// The sky in a lake's ice by its slant, as in its water, that way's own (sea.wgsl `seaWaved`), all of it from high up; none in its snow. (`c`: its light; `look`: the way to the eye.)
fn lakeShone_(c: vec3f, look: vec3f, ambient: vec3f, planet: f32) -> vec3f {
  if (lakeSnow_ >= 1.0) {
    return c;
  }
  let to: vec3f = normalize(vec3f(-look.x, max(look.y, 0.02), -look.z));
  let sky: vec3f = mix(fr.u_skyHdr.y * look_u_skyView(skyAt(to), 0.0).xyz, ambient, smoothstep(0.0003, 0.002, fr.u_globe.y));
  return mix(c, sky, lakeK_ * (1.0 - lakeSnow_) * (1.0 - planet) * (0.02 + 0.9 * pow(1.0 - clamp(look.y, 0.0, 1.0), 5.0)));
}
