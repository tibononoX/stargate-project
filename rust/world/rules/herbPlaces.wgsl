// Where a world's own small plants stand (the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md), the things' kinds of today's 22 small plants:
// two rows each of its block's herbKinds_, and which of them takes each part on each cover, herbHere_ (world/src/numbers/herbs.rs `laid`); none where
// its herbMany_ is 0 (today's game: its own 22). A part is the number of today's kind that had it: what a rule of where things lie asks for.
//! uses: creepPlaces, fields, made/blocks, made/cover, made/inputs, made/look, stonePlaces, world

// A kind's or a part's place among them; under 0, none of theirs.
const HERBS_: array<i32, 43> = array<i32, 43>(-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, -1, -1, 1, 2, 3, 4, -1, -1, 5, 6, 7, -1, -1, -1, 8, 9, 10, -1, 11, 12, 13, -1, 14, -1, -1, 15, 16, 17, 18, 19, 20, 21);
fn herbNth_(kind: i32) -> i32 {
  return select(-1, HERBS_[clamp(kind, 0, 42)], kind >= 0 && kind < 43);
}
fn isHerb_(kind: i32) -> bool {
  return world_.herbMany_ > 0.0 && herbNth_(kind) >= 0;
}
fn herbSized_(kind: i32) -> vec2f {
  return world_.herbKinds_[2 * max(herbNth_(kind), 0)].xy;
}
fn herbRoom_(kind: i32) -> f32 {
  return world_.herbKinds_[2 * max(herbNth_(kind), 0)].z;
}

// The part the last one asked for takes (`herbOf_`): how thick it stands goes by it, whichever kind it is.
var<private> herbPart_: i32 = 0;

// Which of a world's own takes a part on a cover, under 0 none; what is no small plant, itself.
fn herbOf_(part: i32, cover: i32) -> i32 {
  if (!isHerb_(part)) {
    return part;
  }
  herbPart_ = part;
  let i: i32 = clamp(cover, 0, 31) * 22 + herbNth_(part);
  let four_: vec4f = world_.herbHere_[i / 4];
  let kind: i32 = i32(four_[i % 4] + 0.5);
  return select(kind, -1, kind < 1);
}

// A swamp's cypresses have their knees round them, on its wet ground and in its shallows (as a mangrove's its breathing roots, wetGround.wgsl), but in a
// swamp too hot for cypresses; by a number of the cell's own, past those its reeds and ferns take.
fn kneesIn_(low: i32, cover: i32, over: f32, k: f32) -> i32 {
  return select(low, 42, world_.herbMany_ > 0.0 && low < 0 && cover == 25 && over > -0.4 && over < 0.5 && k > 0.5 && k < 0.75 && winterHere_ < 17.0);
}

// Of its big cells that may have a bush, how many have a tall herb or bracken in its place, on a cover today's game had none of either.
fn herbBig_(cover: i32, k: f32) -> bool {
  return world_.herbMany_ > 0.0 && k < 0.15 && (cover == 4 || cover == 5 || cover == 19 || cover == 23 || cover == 29);
}

// Whether a cell is in a field of flowers (fields.wgsl) where its cover has one; and whether it was that field's own flower it got.
var<private> fieldMay_: bool = false;
var<private> inField_: bool = false;
fn fieldMayBe_(q: vec3f) -> bool {
  inField_ = false;
  fieldMay_ = fr.u_what == 2 && fieldAt_(q, 0) > 0.0;
  return fieldMay_;
}
// What lies in a small cell, a field's flower in nearly all of its own: the part whose band it is in, or the next its cover has a flower for. `own`: a number of the cell's.
fn fieldHere_(kind: i32, cover: i32, q: vec3f, own: f32) -> i32 {
  let ground: i32 = fieldGround_(cover);
  if (!fieldMay_ || ground < 0 || isStone_(kind) || own >= 0.94 * fieldAt_(q, ground)) {
    return kind;
  }
  let nth: i32 = i32(floor(fieldBand_(q) + 0.6 * (fract(own * 61.7) - 0.5) + 4.0)) & 3;
  for (var k: i32 = 0; k < 4; k++) {
    let n: i32 = (nth + k) & 3;
    let part: i32 = select(14 + n, 21, n == 3);
    if (herbOf_(part, cover) > 0) {
      inField_ = true;
      return part;
    }
  }
  return kind;
}

// How many of their cells keep one: as its part's always did (`part`), as thick as its kind stands; or by its kind's own law: what creeps, over a wood's
// floor or a sward, in patches; a rosette of thick leaves, on dry open ground, on stony too; a tall herb, where the soil is deep and wet; bracken, where
// woods thin out.
fn herbKept_(kind: i32, part: f32, q: vec3f, wooded: f32, grows: f32, cover: i32, rock: f32, wets: f32) -> f32 {
  let i: i32 = 2 * max(herbNth_(kind), 0);
  let stands: f32 = world_.herbKinds_[i].w;
  let law: i32 = i32(world_.herbKinds_[i + 1].x + 0.5);
  if (isBare() > 0.5) {
    return 0.0;
  }
  // (A field's own, wherever its ground is no rock and no tree stands.)
  if (inField_) {
    return (1.0 - rock) * (1.0 - 0.85 * wooded);
  }
  let patches_: f32 = mix(0.4, 1.6, smoothstep(0.3, 0.7, lookAt_(13, LOOK13_, q, 43)));
  if (law == 1) {
    return min(1.0, stands * max(grassOf_(cover), 0.8 * woodedOf_(cover)) * grows * (1.0 - rock) * patches_);
  }
  if (law == 2) {
    return stands * (1.0 - 0.5 * rock) * (1.0 - wooded) * (1.0 - smoothstep(1.2, 2.2, wets));
  }
  // (A flower's that stands where there is soil: a jungle's floor, a desert's, few.)
  if (law == 5) {
    return min(1.0, stands * max(part, 0.6 * grows * soilOf_(cover) * (1.0 - rock) * patches_));
  }
  if (law > 2 && part <= 0.0) {
    let soil: f32 = grows * soilOf_(cover) * (1.0 - rock);
    return min(1.0, stands * soil * patches_ * select(0.6 - 0.3 * wooded, smoothstep(0.9, 1.8, wets), law == 3));
  }
  return min(1.0, stands * part);
}
