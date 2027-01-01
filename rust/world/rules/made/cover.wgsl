// Made from the game's shaders by tools/today/modules.mjs.
//! uses: kit, made/blocks, made/fire, made/inputs, made/look, made/wetGround, soils, sums, world

// Its craters' height there, m (relief.ts cratersOf): a world without water's high ground and plains told by its ground as it lies under them; only where
// its height is near the ones that part them (craterNear: farther, its craters change nothing of it but on a big one's rim).
var<private> craterUnder_: f32 = 0.0;

// How fresh its ground is there, 0 to 1 (relief.ts craterFresh): a young crater's bowl, ejecta and rays.
var<private> craterFresh_: f32 = 0.0;

// How low and wet, how high and dry a place lies by its land's own forms, set before its covers are chosen (forms.wgsl; each asker's own: none, a place that has none).
var<private> formTold_: vec2f = vec2f(0.0);
// How much of a pixel is a wall of rock.
var<private> wallHere_: f32 = 0.0;
// The same of a place alone, as the grass and the stones on it read it: bare rock is told by its own mark (soils.wgsl `slabPoint_`).
// How much of it is a shore's bare sand (shores.wgsl).
var<private> shoreTold_: f32 = 0.0;
fn formGiven_(low: f32, high: f32) {
  shoreTold_ = shorePoint_(vec2f(low, high));
  wallHere_ = slabPoint_(vec2f(low, high));
  formTold_ = select(vec2f(low, high), vec2f(0.0), wallHere_ + shoreTold_ > 0.0);
}

var<private> burnt_: f32 = 0.0;

var<private> burntAsh_: f32 = 0.0;

// How much of its visible ground is its woods' floor: in their shade, where no map of the sun's has it.
var<private> floor_: f32 = 0.0;

// Its sea's colour where its floor lies so far over it, m (coasts.ts seaAt: the same).
fn seaAt(over: f32) -> vec3f {
  let down: f32 = max(0.0, -over);
  let water: vec3f = mix(vec3f(0.025, 0.085, 0.17), vec3f(0.05, 0.19, 0.28), 1.0 - smoothstep(40.0, 260.0, down));
  return mix(water, vec3f(0.62, 0.66, 0.52), exp(-vec3f(0.32, 0.068, 0.059) * (down + 1.5)));
}

fn side_(m: f32, field: f32, s: f32) -> f32 {
  return smoothstep(-s, s, m + field);
}

// Whether some of a bog may lie there, by what is known of a place before its covers are told: never no where `coverWeights` lays one flat enough for its pools
// (`poolOf`), its borders' field taken as wide as it goes, 2 either way. up: how far up its ground faces; low: how high over still water it is, m (1000: none near).
fn bogMay_(summer: f32, rain: f32, half_: f32, term: f32, floor_: f32, up: f32, low: f32) -> bool {
  let warm: f32 = summer - half_;
  let wets: f32 = rain / max(0.02, 0.02 * warm + term);
  // (Low by still water, higher where dry country's woods along it begin.)
  let by_: bool = warm < 6.0 && low < select(3.4, 10.5, wets < 1.5);
  let raised_: bool = warm < 6.0 && floor_ > 0.65;
  let blanket_: bool = rain > 0.9 && summer < 18.0 && warm < 15.0 && warm > 0.0;
  return up > 0.99 && (by_ || (wets > 1.3 && (raised_ || blanket_)));
}

// (So high over its sea, m, for its covers; sealess: 1 where that does not reach, cover.ts inland.)
fn overSea(above: f32, sealess: f32) -> f32 {
  return select(above, abs(above) + 1.8, sealess > 0.5);
}

fn craterNear(above: f32) -> bool {
  return abs(above - world_.kit_.w) < 600.0 || abs(world_.oldSea_ - above) < 600.0;
}

// Each cover's share of the spot (cover.ts coverWeights): summer, year and winter warmth so high, rain over the dry edge, the growing season's warmth,
// what the driest month lacks (mm), how mountainous; the choosing field, -1 to 1; how soft its borders are (a pixel's worth of its margins).
// (Its last, above: so high over its sea's level, m: a world without water's old high ground over its plains.)
// What its land's own forms make of its covers: low, sedge and wet moss where dwarf shrubs were, those where bare polar ground was; high, frost's stones and thin dry growth.
// (Low and high at once: a bare side of peat, no plants: formBare_.)
var<private> formBare_: f32 = 0.0;
// A ground's colour with the bare peat its forms leave there, near and far.
// (Its colour written as all of the ground's are, for the eye.)
const PEAT_: vec3f = vec3f(0.29, 0.215, 0.17);
fn peated_(c: vec3f) -> vec3f { return mix(c, PEAT_, 0.9 * formBare_); }
// A desert's old flats (washes.wgsl): their stones' dark skin, brown to black, whatever the rock. Laid once, on the soil's own colour, near and far.
var<private> varnish_: f32 = 0.0;
fn varnished_(c: vec3f) -> vec3f { return c * mix(vec3f(1.0), vec3f(0.56, 0.52, 0.52), varnish_); }
// How many of its trees a savanna keeps there: hardly one on a hollow's sides, where the ground is wet after the rains, more on its crests; as many in all (savannas.wgsl; the Kruger's
// slopes, 17 % under trees high up, 4 low down).
fn beltTrees_() -> f32 { return mix(1.25, 0.12, smoothstep(0.03, 0.12, formTold_.x)); }
// How dry its country is, for what its bare sides are: a moor's peat, or a badland's banded clay.
// How much of it is loose sand of dunes or a badland's clay, through which no rock shows however steep: a slip face had blue-grey smears of it (made/ground.wgsl, 2026-12-27).
var<private> loose_: f32 = 0.0;
var<private> formDry_: f32 = 0.0;
var<private> clay_: f32 = 0.0;
// How many of a wood's trees stand there: none in an old stream's bed.
fn bedless_() -> f32 { return 1.0 - smoothstep(0.62, 0.85, dell_); }
// How much of what is told low and high is but where a wall of rock begins (made/ground.wgsl), taken off once by `formed_`.
var<private> rimOut_: f32 = 0.0;
// Whether there is one near (made/inputs.wgsl `pieceBoth_`), told by `coversHere` alone and taken off as it is read: 1 where it is not told.
var<private> besideWall_: f32 = 1.0;
// How far a desert has no washed ground there, for a wall of rock is near: 0 where it is not told. By how low and how high alone, orange strokes were left along a cliff, wherever its edge met
// the old dark ground and the two shares came to a mix no limit had foreseen (ticket 236).
var<private> noWash_: f32 = 0.0;
fn formed_() {
  // (Fallen stones: low and high at once, more low than high, as nothing else is told: canyons.wgsl.)
  fell_ = fellBy_(formTold_, ragged_);
  if (fell_ > 0.0) {
    stony_ = max(stony_, 0.98 * fell_);
  }
  // (A wall of rock and what fell from it, and where they begin, are neither low nor high ground: read so where the rock was not yet whole, a rim of washed red earth ran along every
  // cliff and heap of a desert, 2026-12-29.)
  let part_: f32 = formTold_.y / max(formTold_.x, 0.01);
  formTold_ *= 1.0 - besideWall_ * smoothstep(0.36, 0.42, part_) * (1.0 - smoothstep(0.72, 0.8, part_)) * smoothstep(0.84, 0.9, formTold_.x + formTold_.y);
  formTold_ *= (1.0 - fell_) * (1.0 - rimOut_);
  rimOut_ = 0.0;
  if (cw9_ + cw18_ + cw15_ > 0.0) {
    // (Its beds' fresh sand; their threads the most of it.)
    // (The skin is off its beds already, washes.wgsl: less of it again for how low it lies left a pale line between the two.)
    varnish_ = formTold_.y * (1.0 - besideWall_ * formTold_.x) * (cw9_ + cw18_) * (1.0 - smoothstep(0.0, 0.5, cw15_));
    loose_ = cw15_ * formTold_.y;
    let washed: f32 = 0.7 * formTold_.x * (1.0 - noWash_);
    let stony_: f32 = cw9_ + cw18_;
    // (And a sand sea's floor, which is a stony desert's.)
    let floor_: f32 = 0.9 * formTold_.x * cw15_;
    cw15_ += washed * stony_ - floor_;
    cw9_ += floor_ - washed * cw9_;
    cw18_ *= 1.0 - washed;
  }
  besideWall_ = 1.0;
  noWash_ = 0.0;
  // (Its edge broken in patches as the covers' are, soils.wgsl `ragged_`: as its points told it, it lay in soft blots, 2026-12-26.)
  // (Told so by `sidesTold_`, forms.wgsl.)
  let both_: f32 = clamp(formTold_.x + formTold_.y - 1.0, 0.0, 1.0);
  formBare_ = smoothstep(0.0, 0.1, both_) * smoothstep(0.1, 0.36, both_ + 0.3 * ragged_);
  if (formDry_ > 0.0 && formBare_ > 0.0) {
    // (Badlands: their sides their own ground, whatever grew on the plain they ate.)
    clay_ = formBare_ * formDry_;
    formBare_ -= clay_;
    let kept: f32 = 1.0 - clay_;
    let was: f32 = cw5_ + cw6_ + cw7_ + cw9_ + cw18_ + cw21_;
    cw10_ += clay_ * was;
    cw5_ *= kept;
    cw6_ *= kept;
    cw7_ *= kept;
    cw9_ *= kept;
    cw18_ *= kept;
    cw21_ *= kept;
    clay_ *= was;
    loose_ = max(loose_, clay_);
    varnish_ *= kept;
  }
  let low: f32 = 0.9 * max(formTold_.x - formTold_.y, 0.0) * (1.0 - formBare_) * (1.0 - clay_);
  let high: f32 = 0.55 * max(formTold_.y - formTold_.x, 0.0) * (1.0 - formBare_);
  // (A savanna's hollows: green grass, no tree; its mounds' tops bare red earth.)
  let hollow_: f32 = 0.85 * low * cw7_;
  let mound_: f32 = high * cw7_;
  cw5_ += hollow_;
  cw10_ += mound_;
  cw7_ -= hollow_ + mound_;
  // (A meadow's and a steppe's valleys green, their tops pale and dry: meadows.wgsl.)
  let greener: f32 = 0.95 * min(1.0, 2.6 * low) * cw6_;
  let paler: f32 = min(1.0, 1.75 * high) * cw5_;
  cw5_ += greener - paler;
  cw6_ += paler - greener;
  // (A badland's floor: washed clay.)
  let floored: f32 = 0.8 * low * smoothstep(0.42, 0.66, low) * formDry_ * (1.0 - smoothstep(0.0, 0.05, hollow_));
  cw10_ += floored * (cw5_ + cw6_ + cw7_ + cw21_);
  cw5_ -= floored * cw5_;
  cw6_ -= floored * cw6_;
  cw7_ -= floored * cw7_;
  cw21_ -= floored * cw21_;
  // (A taiga's low places: wet moss.)
  let mossy_: f32 = 0.4 * low * cw3_;
  cw3_ -= mossy_;
  let wet: f32 = mossy_ + low * (cw2_ + cw19_);
  let dry: f32 = high * (cw2_ + cw17_);
  let green: f32 = low * cw17_;
  cw2_ += green - low * cw2_ - high * cw2_;
  cw19_ -= low * cw19_;
  cw17_ -= green + high * cw17_;
  cw26_ += wet;
  // (Lichens and a moor's dry growth more than bare stones: pale spots all over a green plain else, on a world of pale rock.)
  cw19_ += 0.7 * dry;
  cw13_ += 0.3 * dry;
}

fn coverWeights(summer: f32, warm: f32, winter: f32, wets: f32, growing: f32, dry: f32, term: f32, belts: f32, field: f32, s_in: f32, above: f32) {
  var s = s_in;
  cw0_ = 0.0;
  cw1_ = 0.0;
  cw2_ = 0.0;
  cw3_ = 0.0;
  cw4_ = 0.0;
  cw5_ = 0.0;
  cw6_ = 0.0;
  cw7_ = 0.0;
  cw8_ = 0.0;
  cw9_ = 0.0;
  cw10_ = 0.0;
  cw11_ = 0.0;
  cw12_ = 0.0;
  cw13_ = 0.0;
  cw14_ = 0.0;
  cw15_ = 0.0;
  cw16_ = 0.0;
  cw17_ = 0.0;
  cw18_ = 0.0;
  cw19_ = 0.0;
  cw20_ = 0.0;
  cw21_ = 0.0;
  cw22_ = 0.0;
  cw23_ = 0.0;
  cw24_ = 0.0;
  cw25_ = 0.0;
  cw26_ = 0.0;
  cw27_ = 0.0;
  cw28_ = 0.0;
  cw29_ = 0.0;
  cw30_ = 0.0;
  cw31_ = 0.0;
  s = max(s, 1e-6);
  // (A world without water's, by its caps, its old seas' floors and its high ground alone, at once: nothing of what follows is of one. The same as above.)
  if (isDry() > 0.5) {
    let caps: f32 = side_((world_.kit_.z - summer) / 1.5, field, s);
    let sea: f32 = side_((world_.oldSea_ - (above - craterUnder_)) / 150.0, field, s);
    let high: f32 = side_((above - craterUnder_ - world_.kit_.w) / 150.0, field, s);
    cw0_ = caps;
    cw14_ = (1.0 - caps) * sea;
    cw11_ = (1.0 - caps) * (1.0 - sea) * high;
    cw12_ = (1.0 - caps) * (1.0 - sea) * (1.0 - high);
    return;
  }
  let lw: f32 = log_(max(wets, 1e-6));
  let W: f32 = 0.1823215567939546;
  var rest: f32 = 1.0;
  var k: f32 = side_((-1.0 - summer) / 1.5, field, s);
  cw0_ = k;
  rest *= 1.0 - k;
  k = side_((3.0 - summer) / 1.5, field, s);
  let polar_: f32 = side_((1100.0 - above) / 300.0, field, s);
  cw17_ = rest * k * polar_;
  cw1_ = rest * k * (1.0 - polar_);
  rest *= 1.0 - k;
  let wetE_: f32 = max(0.06, wetSoft_);
  if (wetTide_ > 0.0) {
    k = wetTide_ * smoothstep(-wetE_, wetE_, 1.2 - above) * smoothstep(-wetE_, wetE_, above - -0.6) * (1.0 - smoothstep(0.03, 0.06, max(wetTan_, wetBed_))) * (1.0 - side_((-0.6931471805599453 - lw) / W, field, s));
    let hot_: f32 = side_((winter - 18.0) / 1.5, field, s);
    k *= 1.0 - shoreTold_;
    cw27_ = rest * k * hot_;
    cw28_ = rest * k * (1.0 - hot_);
    rest *= 1.0 - k;
  }
  k = max(smoothstep(-0.4, 0.4, 1.0 - above), shoreTold_);
  cw16_ = rest * k;
  rest *= 1.0 - k;
  // (Nothing of it on a slope, nor on dry ground far from its water.)
  if (wetTan_ < 0.2 && (wetLow_ < 10.2 || wets > 1.5)) {
    let ribbon_: f32 = side_(-lw / W, field, s);
    let boggy_: f32 = side_((3.0 - warm) / 1.5, field, s);
    let trees_: f32 = side_((lw - 0.6312717768418578) / W, field, s);
    let swamp_: f32 = (1.0 - boggy_) * side_((warm - 14.0) / 1.5, field, s) * trees_ * (1.0 - wetRun_);
    let top_: f32 = mix(mix(1.25 + 0.95 * field, 0.3 + 0.25 * field, wetRun_) + 0.8 * swamp_, 6.0 + 2.2 * field, ribbon_);
    let deep_: f32 = mix(mix(mix(-2.0, -0.2, boggy_), -0.25, wetRun_), -0.3, ribbon_);
    k = smoothstep(-wetE_, wetE_, top_ - wetLow_) * smoothstep(-wetE_, wetE_, wetLow_ - deep_) * (1.0 - smoothstep(0.12, 0.2, wetTan_)) * mix(1.0, side_((growing - 6.4) / 1.5, field, s), ribbon_);
    cw29_ = rest * k * ribbon_;
    // (A river's none: RUNS.)
    let bogged_: f32 = boggy_ * (1.0 - wetRun_);
    cw26_ = rest * k * (1.0 - ribbon_) * bogged_;
    cw25_ = rest * k * (1.0 - ribbon_) * swamp_;
    cw24_ = rest * k * (1.0 - ribbon_) * (1.0 - bogged_ - swamp_);
    rest *= 1.0 - k;
    let rainy_: f32 = wets * max(0.02, 0.02 * warm + term);
    let raised_: f32 = boggy_ * side_((wetFloor_ - 0.85) / 0.1 - 0.3, field, s) * (1.0 - smoothstep(0.04, 0.08, wetTan_));
    let blanket_: f32 = side_((rainy_ - 1.2) / 0.15, field, s) * side_((15.0 - summer) / 1.5, field, s) * side_((12.0 - warm) / 1.5, field, s) * side_((warm - 3.0) / 1.5, field, s) * (1.0 - smoothstep(0.1, 0.18, wetTan_));
    k = trees_ * (1.0 - (1.0 - raised_) * (1.0 - blanket_)) * side_((summer - 5.0) / 1.5, field, s);
    cw26_ += rest * k;
    rest *= 1.0 - k;
  }
  k = side_((-0.6931471805599453 - lw) / W, field, s);
  let sand_: f32 = side_((-2.4651040224918206 - lw) / W, 0.0, 3.0 * s);
  cw15_ = rest * k * sand_;
  let cold_: f32 = side_((12.0 - warm) / 1.5, field, s);
  cw18_ = rest * k * (1.0 - sand_) * cold_;
  cw9_ = rest * k * (1.0 - sand_) * (1.0 - cold_);
  rest *= 1.0 - k;
  let mass: f32 = 1.95 * clamp(belts, 0.0, 1.0);
  let forest: f32 = side_(min((growing + mass - 6.4) / 1.5, (lw - 0.6312717768418578) / W), field, s);
  let rain_: f32 = wets * max(0.02, 0.02 * warm + term);
  let drySummer_: f32 = side_((0.07 - term) / 0.02, field, s);
  let rainDry_: f32 = drySummer_ * side_((warm - 3.0) / 1.5, field, s) * side_((13.0 - warm) / 1.5, field, s) * side_((rain_ - 0.8) / 0.15, field, s);
  let rainWet_: f32 = side_((rain_ - 1.5) / 0.15, field, s) * side_((23.0 - summer) / 1.5, field, s) * side_((11.0 - (summer - warm)) / 1.5, field, s);
  k = drySummer_ * side_((winter - -3.0) / 1.5, field, s) * side_((18.0 - winter) / 1.5, field, s) * side_((summer - 17.0) / 1.5, field, s) * side_((lw - -0.2876820724517809) / W, field, s) * (1.0 - forest * rainDry_);
  cw21_ += rest * k;
  rest *= 1.0 - k;
  if (forest > 0.0) {
    let r: f32 = rest * forest;
    let taiga: f32 = side_((-1.0 - warm) / 1.5, field, s);
    let tropical: f32 = side_((winter - 18.0) / 1.5, field, s);
    let jungle: f32 = side_(-dry / 10.0, field, s);
    let evergreen_: f32 = side_((winter - 4.0) / 1.5, field, s);
    let heath_: f32 = side_((9.0 - (summer - warm)) / 1.5, field, s) * side_((16.5 - summer) / 1.5, field, s) * side_((warm - 3.0) / 1.5, field, s) * side_((rain_ - 0.9) / 0.15, field, s) * side_(0.001, field, s);
    var mild_: f32 = r * (1.0 - taiga) * (1.0 - tropical);
    cw3_ += r * taiga;
    cw8_ += r * (1.0 - taiga) * tropical * jungle;
    cw7_ += r * (1.0 - taiga) * tropical * (1.0 - jungle);
    let rainforest_: f32 = 1.0 - (1.0 - rainWet_) * (1.0 - rainDry_);
    let cloud_: f32 = side_((2.5 - (summer - warm)) / 1.5, field, s) * side_((warm - 9.0) / 1.5, field, s) * side_((above - 900.0) / 300.0, field, s);
    cw4_ += mild_ * cloud_;
    mild_ *= 1.0 - cloud_;
    cw22_ += mild_ * heath_;
    cw23_ += mild_ * (1.0 - heath_) * rainforest_;
    cw20_ += mild_ * (1.0 - heath_) * (1.0 - rainforest_) * evergreen_;
    cw4_ += mild_ * (1.0 - heath_) * (1.0 - rainforest_) * (1.0 - evergreen_);
    rest *= 1.0 - forest;
  }
  k = side_((8.0 - summer) / 1.5, field, s);
  let moor_: f32 = side_((6.0 - (summer - warm)) / 1.0, field, s) * side_(lw / W, field, s);
  cw19_ += rest * k * moor_;
  cw2_ += rest * k * (1.0 - moor_);
  rest *= 1.0 - k;
  let dry_: f32 = side_(max(-lw / W, (winter - 18.0) / 1.5), field, s);
  let hot: f32 = side_((warm - 18.0) / 1.5, field, s);
  cw7_ += rest * dry_ * hot;
  cw6_ += rest * dry_ * (1.0 - hot);
  cw5_ += rest * (1.0 - dry_);
  formBare_ = 0.0;
  fell_ = 0.0;
  varnish_ = 0.0;
  clay_ = 0.0;
  loose_ = 0.0;
  formDry_ = 1.0 - smoothstep(1.2, 1.4, wets);
  // (Its woods' own low and high places: soils.wgsl.)
  let woods_: f32 = cw3_ + cw4_ + cw8_ + cw20_ + cw23_;
  dell_ = woods_ * formTold_.x;
  knoll_ = woods_ * formTold_.y;
  if (formTold_.x + formTold_.y > 0.0) {
    formed_();
  }
  // (What the world can have, kit.ts, worldGlsl.ts kit_ and oldSea_: no plants, their place badlands, frost-broken stone where cold; no water, no ice
  // but its caps, its ground by its past.)
  if (isBare() > 0.5) {
    cw13_ += cw2_;
    cw2_ = 0.0;
    cw13_ += cw3_;
    cw3_ = 0.0;
    cw10_ += cw4_;
    cw4_ = 0.0;
    cw10_ += cw5_;
    cw5_ = 0.0;
    cw10_ += cw6_;
    cw6_ = 0.0;
    cw10_ += cw7_;
    cw7_ = 0.0;
    cw10_ += cw8_;
    cw8_ = 0.0;
    cw13_ += cw19_;
    cw19_ = 0.0;
    cw10_ += cw20_;
    cw20_ = 0.0;
    cw10_ += cw21_;
    cw21_ = 0.0;
    cw10_ += cw22_;
    cw22_ = 0.0;
    cw10_ += cw23_;
    cw23_ = 0.0;
    cw10_ += cw24_;
    cw24_ = 0.0;
    cw10_ += cw25_;
    cw25_ = 0.0;
    cw13_ += cw26_;
    cw26_ = 0.0;
    cw10_ += cw27_;
    cw27_ = 0.0;
    cw10_ += cw28_;
    cw28_ = 0.0;
    cw10_ += cw29_;
    cw29_ = 0.0;
    cw10_ += cw31_;
    cw31_ = 0.0;
  }
  // (A wall of rock has none of its land's covers: told by the face that is drawn, rockWalls.wgsl.)
  // (But a badland's clay, through which no rock shows: loose_.)
  wallHere_ *= 1.0 - loose_;
  if (wallHere_ > 0.0) {
    let left_: f32 = 1.0 - wallHere_;
    cw2_ *= left_;
    cw3_ *= left_;
    cw4_ *= left_;
    cw5_ *= left_;
    cw6_ *= left_;
    cw7_ *= left_;
    cw8_ *= left_;
    cw9_ *= left_;
    cw10_ *= left_;
    cw11_ *= left_;
    cw12_ *= left_;
    cw13_ *= left_;
    cw14_ *= left_;
    cw15_ *= left_;
    cw16_ *= left_;
    cw17_ *= left_;
    cw18_ *= left_;
    cw19_ *= left_;
    cw20_ *= left_;
    cw21_ *= left_;
    cw22_ *= left_;
    cw23_ *= left_;
    cw24_ *= left_;
    cw25_ *= left_;
    cw26_ *= left_;
    cw27_ *= left_;
    cw28_ *= left_;
    cw29_ *= left_;
    cw30_ *= left_;
    cw31_ *= left_;
    cw1_ = mix(cw1_, 1.0 - cw0_, wallHere_);
  }
}

// A spot's summer warmth and rain, shifted by where it lies and how sunny its slope is (cover.ts shiftedBy).
fn shiftedBy(summer: f32, rain: f32, floor_: f32, ridge: f32, hollow: f32, sunny: f32) -> vec2f {
  return vec2f(summer - 2.0 * min(1.0, hollow / 30.0) + 3.0 * sunny, rain * (1.0 + 0.35 * floor_ - 0.25 * ridge) * (1.0 - 0.4 * sunny));
}

// How the trees stand there (cover.ts standOf): how closed their roof, how fine its gaps, what they open over, moved by where it lies and how sunny.
fn standHere(floor_: f32, ridge: f32, sunny: f32) -> vec3f {
  return vec3f(1.0 * cw3_ + 1.0 * cw4_ + 1.0 * cw7_ + 1.0 * cw8_ + 1.0 * cw20_ + 1.0 * cw21_ + 1.0 * cw22_ + 1.0 * cw23_ + 1.0 * cw25_ + 1.0 * cw26_ + 1.0 * cw27_ + 1.0 * cw29_, 1.0 * cw8_, cw0_ * 1.0 + cw1_ * 1.0 + cw2_ * 1.0 + cw3_ * (0.78 - 0.1 * (ridge - floor_) - -0.15 * sunny) + cw4_ * (0.74 - 0.12 * (ridge - floor_) - 0.2 * sunny) + cw5_ * 1.0 + cw6_ * 1.0 + cw7_ * 2.0 + cw8_ * (0.76 - 0.06 * (ridge - floor_) - 0.05 * sunny) + cw9_ * 1.0 + cw10_ * 1.0 + cw11_ * 1.0 + cw12_ * 1.0 + cw13_ * 1.0 + cw14_ * 1.0 + cw15_ * 1.0 + cw16_ * 1.0 + cw17_ * 1.0 + cw18_ * 1.0 + cw19_ * 1.0 + cw20_ * (0.74 - 0.12 * (ridge - floor_) - 0.2 * sunny) + cw21_ * (0.7 - 0.3 * (ridge - floor_) - 0.3 * sunny) + cw22_ * (0.5 - 0.6 * (ridge - floor_)) + cw23_ * (0.78 - 0.1 * (ridge - floor_)) + cw24_ * 1.0 + cw25_ * 0.72 + cw26_ * 0.6 + cw27_ * 0.8 + cw28_ * 1.0 + cw29_ * 0.62 + cw30_ * 1.0 + cw31_ * 1.0);
}

// How much of it is wet ground (wetGround.ts WET_COVERS).
fn wetGround() -> f32 {
  return cw24_ + cw25_ + cw26_ + cw27_ + cw28_ + cw29_;
}

// How much of it its plants have all the water they need on (cover.ts wateredShare).
fn watered() -> f32 {
  return cw24_ + cw25_ + cw27_ + cw28_ + cw29_;
}

// How far within its woods' limits (cover.ts forestMargin), wholly grown from THIN.within: 0 to 1.
fn grownIn(growing: f32, belts: f32, wets_in: f32, field: f32) -> f32 {
  var wets = wets_in;
  wets = wateredBy(wets * (1.0 + 1.5066666666666664 * cw21_), watered());
  let m: f32 = min((growing + 1.95 * clamp(belts, 0.0, 1.0) - 6.4) / 1.5, (log_(max(wets, 1e-6)) - 0.6312717768418578) / 0.1823215567939546) + field;
  return smoothstep(0.0, 2.0, m);
}

// How many of its woods' trees are firs, before their groves (cover.ts firShare).
fn firShare(warm: f32, field: f32) -> f32 {
  return (9.0 - warm) / 12.0 + 0.35 * field;
}

// The growing season's warmth (cover.ts growingWarmth).
fn growingWarmth(mean: f32, half_: f32) -> f32 {
  let a: f32 = max(0.01, abs(half_));
  let c: f32 = (0.9 - mean) / a;
  if (c <= -1.0) {
    return mean;
  }
  if (c >= 1.0) {
    return -4.1;
  }
  let t0: f32 = acos_(c);
  return mean + a * sin_(t0) / t0;
}

// The choosing field at q (cover.ts choiceAt; look.ts, read from the eye).
// (Its finest size, 190 m, its mean where a pixel there is wider than a fifth of it: none of it seen, nothing grows by it so far off.)
fn choiceAt(q: vec3f, px: f32) -> f32 {
  if (told_) {
    return toldChoice_;
  }
  let k: f32 = smoothstep(40.0, 120.0, px);
  var t1_: f32;
  if (k < 1.0) {
    t1_ = mix(lookAt_(25, LOOK25_, q, 2093), 0.5, k);
  } else {
    t1_ = 0.5;
  }
  let fine: f32 = t1_;
  return clamp(2.4 * (0.55 * lookAt_(23, LOOK23_, q, 2093) + 0.3 * lookAt_(24, LOOK24_, q, 2093) + 0.15 * fine - 0.5) + raggedAt(q, px), -1.0, 1.0);
}

// What the driest moment lacks of being wet enough, mm (cover.ts coverClimate; climate.ts wetEnough).
fn dryOf(rain: f32, driest: f32) -> f32 {
  return min(60.0, 100.0 - rain * 40.0) - rain * driest * 1000.0 / 12.0;
}

// How much there is of a cover.
fn coverShare(cover: i32) -> f32 {
  switch (cover) {
    case 0: { return cw0_; }
    case 1: { return cw1_; }
    case 2: { return cw2_; }
    case 3: { return cw3_; }
    case 4: { return cw4_; }
    case 5: { return cw5_; }
    case 6: { return cw6_; }
    case 7: { return cw7_; }
    case 8: { return cw8_; }
    case 9: { return cw9_; }
    case 10: { return cw10_; }
    case 11: { return cw11_; }
    case 12: { return cw12_; }
    case 13: { return cw13_; }
    case 14: { return cw14_; }
    case 15: { return cw15_; }
    case 16: { return cw16_; }
    case 17: { return cw17_; }
    case 18: { return cw18_; }
    case 19: { return cw19_; }
    case 20: { return cw20_; }
    case 21: { return cw21_; }
    case 22: { return cw22_; }
    case 23: { return cw23_; }
    case 24: { return cw24_; }
    case 25: { return cw25_; }
    case 26: { return cw26_; }
    case 27: { return cw27_; }
    case 28: { return cw28_; }
    case 29: { return cw29_; }
    case 30: { return cw30_; }
    case 31: { return cw31_; }
    default: { return 0.0; }
  }
}
// The covers there are, a bit each.
fn coversThere() -> u32 {
  return select(0u, 1u, cw0_ > 0.0) | select(0u, 2u, cw1_ > 0.0) | select(0u, 4u, cw2_ > 0.0) | select(0u, 8u, cw3_ > 0.0) | select(0u, 16u, cw4_ > 0.0) | select(0u, 32u, cw5_ > 0.0) | select(0u, 64u, cw6_ > 0.0) | select(0u, 128u, cw7_ > 0.0) | select(0u, 256u, cw8_ > 0.0) | select(0u, 512u, cw9_ > 0.0) | select(0u, 1024u, cw10_ > 0.0) | select(0u, 2048u, cw11_ > 0.0) | select(0u, 4096u, cw12_ > 0.0) | select(0u, 8192u, cw13_ > 0.0) | select(0u, 16384u, cw14_ > 0.0) | select(0u, 32768u, cw15_ > 0.0) | select(0u, 65536u, cw16_ > 0.0) | select(0u, 131072u, cw17_ > 0.0) | select(0u, 262144u, cw18_ > 0.0) | select(0u, 524288u, cw19_ > 0.0) | select(0u, 1048576u, cw20_ > 0.0) | select(0u, 2097152u, cw21_ > 0.0) | select(0u, 4194304u, cw22_ > 0.0) | select(0u, 8388608u, cw23_ > 0.0) | select(0u, 16777216u, cw24_ > 0.0) | select(0u, 33554432u, cw25_ > 0.0) | select(0u, 67108864u, cw26_ > 0.0) | select(0u, 134217728u, cw27_ > 0.0) | select(0u, 268435456u, cw28_ > 0.0) | select(0u, 536870912u, cw29_ > 0.0) | select(0u, 1073741824u, cw30_ > 0.0) | select(0u, 2147483648u, cw31_ > 0.0);
}
// Their tones by their shares, north or south, one cover after another of those there are.
var<private> tonesNow_: array<vec3f, 3>;
fn tonesHere(north: f32) {
  tonesNow_ = array<vec3f, 3>();
  var left: u32 = coversThere();
  while (left != 0u) {
    let cover: i32 = i32(firstTrailingBit(left));
    left &= left - 1u;
    let w: f32 = coverShare(cover);
    tonesNow_[0] += w * toneOf(north, cover, 0);
    tonesNow_[1] += w * toneOf(north, cover, 1);
    tonesNow_[2] += w * toneOf(north, cover, 2);
  }
}

// A cover's tone now (0 its plants, 1 its canopy, 2 its soil), north (h 0) or south (h 1).
// Its north's and its south's by how far north it is (north: 1; near the equator between them: no line along it).
// Every cover's tone t (0 its plants, 1 its canopy, 2 its soil) summed by its share, the hemisphere h's (0 the north's, N_COVERS the south's).
fn tonesOf(h: i32, t: i32) -> vec3f {
  return cw0_ * fr.u_tones[(h + 0) * 3 + t] + cw1_ * fr.u_tones[(h + 1) * 3 + t] + cw2_ * fr.u_tones[(h + 2) * 3 + t] + cw3_ * fr.u_tones[(h + 3) * 3 + t] + cw4_ * fr.u_tones[(h + 4) * 3 + t] + cw5_ * fr.u_tones[(h + 5) * 3 + t] + cw6_ * fr.u_tones[(h + 6) * 3 + t] + cw7_ * fr.u_tones[(h + 7) * 3 + t] + cw8_ * fr.u_tones[(h + 8) * 3 + t] + cw9_ * fr.u_tones[(h + 9) * 3 + t] + cw10_ * fr.u_tones[(h + 10) * 3 + t] + cw11_ * fr.u_tones[(h + 11) * 3 + t] + cw12_ * fr.u_tones[(h + 12) * 3 + t] + cw13_ * fr.u_tones[(h + 13) * 3 + t] + cw14_ * fr.u_tones[(h + 14) * 3 + t] + cw15_ * fr.u_tones[(h + 15) * 3 + t] + cw16_ * fr.u_tones[(h + 16) * 3 + t] + cw17_ * fr.u_tones[(h + 17) * 3 + t] + cw18_ * fr.u_tones[(h + 18) * 3 + t] + cw19_ * fr.u_tones[(h + 19) * 3 + t] + cw20_ * fr.u_tones[(h + 20) * 3 + t] + cw21_ * fr.u_tones[(h + 21) * 3 + t] + cw22_ * fr.u_tones[(h + 22) * 3 + t] + cw23_ * fr.u_tones[(h + 23) * 3 + t] + cw24_ * fr.u_tones[(h + 24) * 3 + t] + cw25_ * fr.u_tones[(h + 25) * 3 + t] + cw26_ * fr.u_tones[(h + 26) * 3 + t] + cw27_ * fr.u_tones[(h + 27) * 3 + t] + cw28_ * fr.u_tones[(h + 28) * 3 + t] + cw29_ * fr.u_tones[(h + 29) * 3 + t] + cw30_ * fr.u_tones[(h + 30) * 3 + t] + cw31_ * fr.u_tones[(h + 31) * 3 + t];
}

fn toneOf(north: f32, cover: i32, tone: i32) -> vec3f {
  return mix(fr.u_tones[(32 + cover) * 3 + tone], fr.u_tones[cover * 3 + tone], north);
}

fn tone(v: f32, w: f32) -> f32 {
  let e: f32 = max(fwidth(v), w);
  return smoothstep(-e, e, v);
}

fn fired(warm: f32, wets: f32, field: f32, above: f32) {
  burntAsh_ = 0.0;
  burnt_ = burntAsh_;
  if (above <= 0.0 && isDry() < 0.5) {
    return;
  }
  let laid: vec3f = fireShares(warm, wets, field, isBare());
  let all_: f32 = laid.x + laid.y + laid.z;
  if (all_ <= 0.0) {
    return;
  }
  var k: f32 = select(1.0 - cw0_, 1.0, min(fireYears_, fireAshYears_) < 80.0);
  // (A wall of rock keeps its own face: an old flow went round its foot, and ash lies on none. Black rock stood painted straight up a cliff, ticket 205.)
  if (fireYears_ > 0.0) {
    k *= 1.0 - wallHere_;
  }
  burnt_ = k * all_;
  cw0_ *= 1.0 - burnt_;
  cw1_ *= 1.0 - burnt_;
  cw2_ *= 1.0 - burnt_;
  cw3_ *= 1.0 - burnt_;
  cw4_ *= 1.0 - burnt_;
  cw5_ *= 1.0 - burnt_;
  cw6_ *= 1.0 - burnt_;
  cw7_ *= 1.0 - burnt_;
  cw8_ *= 1.0 - burnt_;
  cw9_ *= 1.0 - burnt_;
  cw10_ *= 1.0 - burnt_;
  cw11_ *= 1.0 - burnt_;
  cw12_ *= 1.0 - burnt_;
  cw13_ *= 1.0 - burnt_;
  cw14_ *= 1.0 - burnt_;
  cw15_ *= 1.0 - burnt_;
  cw16_ *= 1.0 - burnt_;
  cw17_ *= 1.0 - burnt_;
  cw18_ *= 1.0 - burnt_;
  cw19_ *= 1.0 - burnt_;
  cw20_ *= 1.0 - burnt_;
  cw21_ *= 1.0 - burnt_;
  cw22_ *= 1.0 - burnt_;
  cw23_ *= 1.0 - burnt_;
  cw24_ *= 1.0 - burnt_;
  cw25_ *= 1.0 - burnt_;
  cw26_ *= 1.0 - burnt_;
  cw27_ *= 1.0 - burnt_;
  cw28_ *= 1.0 - burnt_;
  cw29_ *= 1.0 - burnt_;
  cw30_ *= 1.0 - burnt_;
  cw31_ *= 1.0 - burnt_;
  cw30_ += k * (laid.x + laid.z);
  burntAsh_ = k * laid.z;
  cw31_ += k * laid.y;
}

fn crownsLess(wets: f32, fire: f32) -> f32 {
  return cw7_ * 0.2125 * (1.0 - smoothstep(0.38, 0.62, fire)) + cw20_ * 0.5 * (1.0 - smoothstep(2.2, 3.2, wets));
}

fn crownsGrown(grown: f32) -> f32 {
  let wide: f32 = mix(0.35, 1.0, grown);
  return mix(0.2, 1.0, grown) * wide * wide;
}

fn sealess(w: f32) -> f32 {
  return step(w, -0.5);
}
