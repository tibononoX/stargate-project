// Where trees and things stand, and what each is: ours since 2026-12-22 (the plant maker's slice 2, docs/plant-maker-plan/04), taken whole
// from tools/today/modules.mjs's made text (today's treePlaces.glsl), to grow each world's own kinds. Today's lines kept as they were.
//! uses: bamboo, bound, bushPlaces, creepPlaces, fromHigh, herbPlaces, kit, made/blocks, made/cover, made/globe, made/ground, made/inputs, made/look, made/relief, made/sky, made/treeStands, made/turf, soils, stonePlaces, sums, world

// Its way out of the planet where a thing may be (its relief's point q's): its fresh craters' blocks there (relief.ts craterBlocks).
var<private> thingUp_: vec3f = vec3f(0.0, 1.0, 0.0);

fn cellHash(c: vec2i) -> u32 {
  var h: u32 = ((u32(c.x + fr.u_face * world_.cells_) * 374761393u) ^ (u32(c.y) * 668265263u)) ^ (2094u * 1274126177u);
  h = (h ^ (h >> 13u)) * 1103515245u;
  return h ^ (h >> 16u);
}

fn drawOf(h_in: u32, k: u32) -> u32 {
  var h = h_in;
  h += k * 2654435769u;
  h = (h ^ (h >> 16u)) * 2246822507u;
  h = (h ^ (h >> 13u)) * 3266489909u;
  return h ^ (h >> 16u);
}

// A place e cells from the tile's middle, on the cube's plane, off its middle (treePlaces.ts stepIn); and back.
fn onPlane(e: vec2f) -> vec2f {
  let t: vec2f = world_.cellAngle_ * e;
  return t * (1.0 + fr.u_at * fr.u_at) / (1.0 - fr.u_at * t);
}

fn offPlane(on: vec2f) -> vec2f {
  return on / (1.0 + fr.u_at * fr.u_at + fr.u_at * on) * world_.perAngle_;
}

fn stepIn(e: vec2f) -> vec3f {
  let on: vec2f = onPlane(e);
  return on.x * fr.u_a + on.y * fr.u_b;
}

fn thingHash(c: vec2i) -> u32 {
  var h: u32 = ((u32(c.x + fr.u_face * world_.fineCells_) * 374761393u) ^ (u32(c.y) * 668265263u)) ^ (select(2097u, 2096u, fr.u_what == 1) * 1274126177u);
  h = (h ^ (h >> 13u)) * 1103515245u;
  return h ^ (h >> 16u);
}

fn drift_(a: f32, b: f32) -> f32 {
  return 0.04 + smoothstep(0.52, 0.74, 0.7 * a + 0.3 * b);
}

fn mayBe(q: vec3f, wood: f32, u_in: f32, shape: f32) -> i32 {
  var u = u_in;
  // (Stony as its pattern says, or as strewn with the blocks a fresh crater threw: thingPlaces.ts mayBe.)
  var t1_: f32;
  if (world_.craterRule_.x > 0.0) {
    t1_ = max(lookAt_(26, LOOK26_, q, 8), craterBlocks(q, thingUp_));
  } else {
    t1_ = lookAt_(26, LOOK26_, q, 8);
  }
  let stony: f32 = t1_;
  if (fr.u_what == 1) {
    let field: f32 = 0.35 + 2.3 * smoothstep(0.42, 0.78, 0.5 * lookAt_(15, LOOK15_, q, 45) + 0.5 * lookAt_(16, LOOK16_, q, 46));
    let s: f32 = max(0.0, stony);
    if (takes(&u, 0.0175 * min(1.0, s * s / 0.9) * field)) {
      // (Today's rock: none where the world's own stones are drawn, stonePlaces.wgsl.)
      return select(1, -1, world_.stoneMany_ > 0.0);
    }
    if (takes(&u, 0.00135 * wood)) {
      return 9;
    }
    if (takes(&u, 0.006 * wood)) {
      return 32;
    }
    return select(-1, 0, takes(&u, bushy_()));
  }
  if (takes(&u, 0.075 * (0.16 + 0.8 * smoothstep(0.5, 0.75, stony)))) {
    return select(11, -1, world_.stoneMany_ > 0.0);
  }
  if (takes(&u, 0.35 * smoothstep(0.7, 0.3, lookAt_(28, LOOK28_, q, 10)))) {
    return 18;
  }
  if (takes(&u, 0.1 * smoothstep(0.45, 0.65, lookAt_(7, LOOK7_, q, 31)))) {
    return 19;
  }
  if (takes(&u, 0.08 * (0.2 + 0.8 * smoothstep(0.5, 0.75, stony)))) {
    return 20;
  }
  // (Offered 0.7 where the land has its own forms: all of them kept in a wood's damp low places, as many as before elsewhere, `fernsKept_`.)
  if (takes(&u, select(0.094, 0.7, world_.ownForms_ > 0.0) * wood * smoothstep(select(0.42, 0.24, world_.ownForms_ > 0.0), select(0.62, 0.44, world_.ownForms_ > 0.0), lookAt_(27, LOOK27_, q, 41)))) {
    return 10;
  }
  if (takes(&u, 0.015 * (0.12 + 0.6 * wood * smoothstep(0.5, 0.7, lookAt_(10, LOOK10_, q, 38))))) {
    return 17;
  }
  if (takes(&u, 0.04 * drift_(lookAt_(29, LOOK29_, q, 43), lookAt_(32, LOOK32_, q, 52)))) {
    return 14;
  }
  if (takes(&u, 0.025 * drift_(lookAt_(30, LOOK30_, q, 44), lookAt_(33, LOOK33_, q, 53)))) {
    return 15;
  }
  if (takes(&u, 0.05 * drift_(lookAt_(31, LOOK31_, q, 45), lookAt_(34, LOOK34_, q, 54)))) {
    return 16;
  }
  if (takes(&u, 0.03 * drift_(lookAt_(30, LOOK30_, q, 44), lookAt_(34, LOOK34_, q, 54)))) {
    return 21;
  }
  return select(-1, 13, takes(&u, 0.1 * smoothstep(0.42, 0.66, lookAt_(28, LOOK28_, q, 10))));
}

// How many of an evergreen forest's trees are gums, by its rain over its dry edge (cover.ts gumsBy): its dry side's bracken and tussocks too.
fn gumsBy(wets: f32) -> f32 {
  return 1.0 - smoothstep(2.2, 3.2, wets);
}

// A cover's own in a bush's or a tuft's place (thingPlaces.ts ofCover: the same); a world's own bushes in today's bushes'
// (bushPlaces.wgsl), its small plants in theirs (herbPlaces.wgsl).
fn ofCover(kind: i32, cover: i32, k: f32) -> i32 {
  // (Ferns in the place of its berries, tufts and flowers where a wood's floor is low and damp: woodland.wgsl.)
  if (dell_ > 0.17 && (kind == 13 || kind == 18 || kind == 19 || kind == 20) && k < dampOfWoods_()) {
    return herbOf_(10, cover);
  }
  return herbOf_(ofCoverOwn_(kind, cover, k), cover);
}
fn ofCoverOwn_(kind_in: i32, cover: i32, k_in: f32) -> i32 {
  if (world_.bushMany_ <= 0.0 || (kind_in != 0 && kind_in != 13 && kind_in != 18 && kind_in != 34)) {
    return ofCoverToday(kind_in, cover, k_in);
  }
  // (A savanna keeps none of the berries its small cells draw: its termites' small mounds have them.)
  if (kind_in == 18 && cover == 7) {
    return SMALL_NEST_;
  }
  // (What takes a big cell's bush's place and is none, in its own share of them: a jungle's big leaves, driftwood, bracken, a desert's cacti.)
  let big: bool = kind_in == 0;
  if (big && herbBig_(cover, k_in)) {
    return 33;
  }
  var kind: i32 = kind_in;
  if (kind_in == 13 || (big && k_in < NOT_BUSHES_)) {
    kind = ofCoverToday(kind_in, cover, select(k_in, k_in / NOT_BUSHES_, big));
    if (!isBush_(kind)) {
      return kind;
    }
  }
  // (Under 0 where the cover has none: `keptAt` keeps none.)
  return bushAt_(cover, big);
}
// What had a tall bush's place before the world's own bushes, where a big cell's bush does not stand after all, by the cell's own number: a jungle's big leaves, a beach's
// driftwood, a dry evergreen wood's bracken (`NOT_BUSHES_` alone left them a third of what they had, and in a jungle's gaps, where they stand, each such cell had one already).
// No bush moves. Under 0, none; a desert's cacti have more of their own cells instead (`keptToday_`).
fn afterBush_(kind: i32, cover: i32, k: f32) -> i32 {
  if (world_.bushMany_ <= 0.0 || (kind >= 0 && !isBush_(kind)) || k < NOT_BUSHES_ || !(cover == 8 || cover == 16 || cover == 20 || cover == 22)) {
    return -1;
  }
  let other: i32 = ofCoverToday(0, cover, (k - NOT_BUSHES_) / (1.0 - NOT_BUSHES_));
  if (isBush_(other)) {
    return -1;
  }
  return herbOf_(other, cover);
}
fn ofCoverToday(kind: i32, cover: i32, k: f32) -> i32 {
  if (isFungus_(kind)) {
    return fungusOf(cover, k);
  }
  if (kind == 13 && (cover == 2 || cover == 19) && k >= 0.65) {
    return 31;
  }
  if (kind == 0 && cover == 7) {
    return select(kind, 22, k < 0.7);
  }
  if (kind == 0 && cover == 9) {
    return cactusOf(24, k);
  }
  if (kind == 0 && cover == 8) {
    return select(27, 26, k < 0.5);
  }
  if (kind == 0 && cover == 16) {
    return 28;
  }
  if (kind == 13 && (cover == 9 || cover == 16 || cover == 18 || cover == 19 || (cover == 7 && k < 0.5))) {
    return select(25, cactusOf(25, k), cover == 9);
  }
  if (kind == 13 && cover == 2) {
    return select(25, 29, k < 0.5);
  }
  if (kind == 13 && cover == 6 && k < 0.5) {
    return 30;
  }
  if (kind == 0 && cover == 18) {
    return 24;
  }
  if (cover == 20) {
    return select(select(kind, 25, kind == 13 && k < 0.5), 33, kind == 0 && k < 0.5);
  }
  if (cover == 23 && kind == 13 && k < 0.7) {
    return 10;
  }
  if (cover == 22) {
    return select(select(kind, select(select(kind, 33, k < 0.8), 35, k < 0.4), kind == 0), 34, kind == 13 && k < 0.6);
  }
  if (cover == 31) {
    return select(kind, select(25, 10, k < 0.6), kind == 13);
  }
  if (cover == 21) {
    return select(select(kind, select(select(kind, 25, k < 0.6), 34, k < 0.3), kind == 13), 24, kind == 0 && k < 0.3);
  }
  return kind;
}

fn keptAt(kind_in: i32, q: vec3f, wooded: f32, trees: f32, grows: f32, steep: f32, big: f32, cover: i32, summer: f32, rock: f32, wets: f32, near: f32, clump: f32) -> f32 {
  if (isStone_(kind_in)) { return 1.0; } // (As often as it is already: stonePlaces.wgsl `stoneHere_`.)
  if (kind_in < 0) { return 0.0; }
  if (kind_in == CREEPER_) { return creepKept_(grows, steep, rock); }
  if (kind_in == SMALL_NEST_) { return smallNestKept_(q, cover, rock); }
  if (isFungus_(kind_in)) { return fungusKept(kind_in, wooded, trees, grows, cover, rock, wets); }
  if (isBush_(kind_in)) { return bushKept_(kind_in, q, wooded, grows, cover, vec3f(rock, wets, summer), near, clump); }
  // (A world's own low cacti: a big one kept as the grey shrub it takes the place of, so that no other moves; a small one by its own.)
  if (kind_in >= CACTUS_AT_ && cactusRow(kind_in, 1).z < 0.5) {
    return cactusKept(kind_in, q, summer, rock, cover);
  }
  if (isHerb_(kind_in)) {
    return herbKept_(kind_in, keptToday_(herbPart_, q, wooded, trees, grows, steep, big, cover, summer, rock, wets, near, clump), q, wooded, grows, cover, rock, wets);
  }
  return keptToday_(select(kind_in, 24, kind_in >= CACTUS_AT_), q, wooded, trees, grows, steep, big, cover, summer, rock, wets, near, clump);
}

// A savanna's small termites' mounds, domes and mushrooms of mud in its grass (docs/plant-maker-plan/25-termite-mounds.md): their kind (world/src/numbers/remains.rs
// `kind_of`); how many of the cells that draw one keep it: in groups some 13 m wide, about a hundred a hectare; none on bare rock.
const SMALL_NEST_: i32 = 58;
fn smallNestKept_(q: vec3f, cover: i32, rock: f32) -> f32 {
  if (isBare() > 0.5 || cover != 7) { return 0.0; }
  return 0.28 * (1.0 - rock) * smoothstep(0.5, 0.72, lookAt_(7, LOOK7_, q, 6170));
}

// How many of the ferns offered (`mayBe`) are kept: thick in a wood's damp dells and pits (woodland.wgsl), few between them.
// Lush in stretches some 100 m across too, wherever they lie, and some damp places with few, so that no wood is the same all over (the owner, 2026-12-27).
fn lushHere_(q: vec3f) -> f32 { return 0.7 * lookAt_(16, LOOK16_, q, 46) + 0.3 * lookAt_(7, LOOK7_, q, 31); }
fn fernsKept_(q: vec3f) -> f32 {
  if (world_.ownForms_ <= 0.0) { return 1.0; }
  let lush: f32 = lushHere_(q);
  return mix(0.05, 1.0, max(dampOfWoods_() * mix(0.3, 1.0, smoothstep(0.28, 0.42, lush)), smoothstep(0.52, 0.64, lush)));
}
// (As today's were kept.)
fn keptToday_(kind: i32, q: vec3f, wooded: f32, trees: f32, grows: f32, steep: f32, big: f32, cover: i32, summer: f32, rock: f32, wets: f32, near: f32, clump: f32) -> f32 {
  if (isBare() > 0.5 && (kind == 0 || kind == 9 || kind == 10 || kind == 14 || kind == 15 || kind == 16 || kind == 17 || kind == 18 || kind == 19 || kind == 20 || kind == 21 || kind == 22 || kind == 23 || kind == 24 || kind == 25 || kind == 26 || kind == 27 || kind == 28 || kind == 29 || kind == 30 || kind == 31 || kind == 32 || kind == 33 || kind == 34 || kind == 35 || kind == 36 || kind == 37 || kind == 38 || kind == 39 || kind == 40 || kind == 41 || kind == 42)) {
    return 0.0;
  }
  if (kind == 1 || kind == 11) {
    let held: f32 = rockyOf(cover) * (1.0 - smoothstep(0.9, 1.25, steep));
    return select(min(1.0, held * mix(0.85, 2.0, smoothstep(0.12, 0.5, big)) / 2.0), min(1.0, held), kind == 11);
  }
  let evergreen_: bool = cover == 20;
  if (kind == 10) {
    var t2_: f32;
    if (woodedOf_(cover) > 0.0) {
      var t1_: f32;
      if (evergreen_) {
        t1_ = 1.0 - gumsBy(wets);
      } else {
        // (No fern of damp shade in a savanna.)
        t1_ = select(1.0, 0.0, cover == 7 && world_.herbMany_ > 0.0);
      }
      t2_ = trees * t1_;
    } else {
      t2_ = 0.0;
    }
    // (Thick in a wood's damp dells and pits, few between them.)
    return t2_ * fernsKept_(q);
  }
  if (kind == 9 || kind == 17) {
    return select(0.0, trees, woodedOf_(cover) > 0.0);
  }
  if (kind == 32) {
    return select(0.0, trees, cover == 4 || cover == 3 || cover == 8 || evergreen_ || cover == 23);
  }
  if (kind == 31) {
    return select(0.0, 1.0 - rock, cover == 2 || cover == 19);
  }
  if (kind == 18) {
    return shrubsOf_(cover) * grows;
  }
  let stone_: f32 = stoneOf_(cover);
  if (kind == 19) {
    return lichenOf_(cover) * select(1.0 - rock, 1.0 - isBare(), stone_ > 0.0) * (1.0 - wooded) * (1.0 - wooded);
  }
  if (kind == 20) {
    var t3_: f32;
    if (stone_ > 0.0) {
      t3_ = stone_ * (1.0 - isBare());
    } else {
      t3_ = grassOf_(cover) * (1.0 - rock);
    }
    return t3_ * smoothstep(7.0, 3.5, summer);
  }
  let savanna_: bool = cover == 7;
  let desert_: bool = cover == 9;
  if (kind == 22) {
    return select(0.0, 0.4 * (1.0 - 0.6 * smoothstep(0.9, 1.6, wets)) * (1.0 - rock) * clump * select(1.0, 4.0, near < 2.0 && (world_.forms_ & 64) != 0), savanna_);
  }
  if (kind == 23) {
    return select(0.0, 1.0 - rock, savanna_);
  }
  if (kind == 26 || kind == 27) {
    return select(0.0, (1.0 - wooded) * (1.0 - wooded) * (1.0 - rock), cover == 8);
  }
  let med_: bool = cover == 21;
  if (kind == 24) {
    // (A desert's: more of them kept where bushes have seven tenths of the cells, `NOT_BUSHES_`; each had been offered nearly every cell before, and two in three were lost, ticket 206.)
    return select(select(select(0.0, 0.6, med_), 0.8, cover == 18), select(0.4, 1.0, world_.bushMany_ > 0.0) * (0.3 + 0.7 * smoothstep(0.02, 0.3, wets)), desert_) * (1.0 - rock);
  }
  let heath_: bool = cover == 22;
  if (kind == 34) {
    return select(0.0, (1.0 - rock) * (1.0 - wooded), med_ || heath_);
  }
  if (kind == 25) {
    var t5_: f32;
    if (savanna_ || cover == 19) {
      t5_ = 1.0;
    } else {
      var t4_: f32;
      if (evergreen_) {
        t4_ = gumsBy(wets);
      } else {
        t4_ = select(select(select(select(select(select(0.0, 0.6, desert_ && (world_.forms_ & 32) == 0), 0.7, cover == 18), 0.6, cover == 2), 0.5 * (1.0 - isBare()), cover == 16), 0.6, cover == 31), 0.7, med_);
      }
      t5_ = t4_;
    }
    return t5_ * (1.0 - rock);
  }
  if (kind == 36) {
    return 1.0 - rock;
  }
  if (kind == 28) {
    return select(0.0, 0.15 * (1.0 - isBare()), cover == 16);
  }
  return keptOnSoil(kind, q, wooded, grows, cover, wets);
}

// (Its last kinds, by its soil: keptAt's, cut from it to keep it under a hundred lines.)
fn keptOnSoil(kind: i32, q: vec3f, wooded: f32, grows: f32, cover: i32, wets: f32) -> f32 {
  let evergreen_: bool = cover == 20;
  let med_: bool = cover == 21;
  let heath_: bool = cover == 22;
  let soil: f32 = grows * soilOf_(cover);
  let patches_: f32 = mix(0.4, 1.6, smoothstep(0.3, 0.7, lookAt_(13, LOOK13_, q, 43)));
  if (kind == 35) {
    return select(0.0, soil * patches_, heath_);
  }
  if (kind == 33 && heath_) {
    return soil * patches_;
  }
  if (kind == 33) {
    var t6_: f32;
    if (evergreen_) {
      t6_ = gumsBy(wets) * soil * mix(0.4, 1.6, smoothstep(0.3, 0.7, lookAt_(13, LOOK13_, q, 43)));
    } else {
      t6_ = 0.0;
    }
    return t6_;
  }
  if (kind == 0) {
    return soil * mix(0.4, 1.6, smoothstep(0.3, 0.7, lookAt_(13, LOOK13_, q, 43))) * (0.36 + 0.24 * wooded) * select(1.0, 2.0, med_);
  }
  return grassOf_(cover) * soil * (1.0 - select(0.4, 0.3, kind == 13 || kind == 29 || kind == 30) * wooded);
}

fn sizeIn(kind: i32, r: f32, grows: f32) -> f32 {
  if (isStone_(kind)) {
    return stoneSize_(stoneNth_(kind), r);
  }
  if (kind == 1) {
    return (1.9 * r * r * r + 2.2 * pow_(r, 16.0)) / 4.1;
  }
  return select(r, (0.5 + 0.8 * r) * (0.6 + 0.4 * grows) - 0.3, kind == 0 && !isBush_(kind));
}

// A world's own low cacti (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md), the things' kinds from 43 on: two rows each of its block's
// lowKinds_ (world/src/numbers/cacti.rs `rows_of`), none where its lowMany_ is 0 (today's game).
const CACTUS_AT_: i32 = 43;
fn cactusRow(kind: i32, k: i32) -> vec4f {
  return world_.lowKinds_[2 * clamp(kind - CACTUS_AT_, 0, 3) + k];
}
fn cactusSized(kind: i32) -> vec2f {
  return cactusRow(kind, 0).yz;
}
fn cactusRoom(kind: i32) -> f32 {
  return cactusRow(kind, 0).w;
}
// The warmth of the coldest season it lives through, °C.
fn cactusLimit(kind: i32) -> f32 {
  return cactusRow(kind, 1).x;
}

// Which of them a desert's grey shrub is (24, a big thing's cell) or its tussock (25, a small one's): by a number of its cell's own, 0 to 1 (ofCover's,
// which no other of a desert's reads), each kind of its size its share of them; past their shares, what it was.
fn cactusOf(kind: i32, k: f32) -> i32 {
  let big: f32 = select(0.0, 1.0, kind == 24);
  var out: i32 = kind;
  var at: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let r: vec4f = world_.lowKinds_[2 * i + 1];
    if (out == kind && f32(i) < world_.lowMany_ && r.z == big) {
      at += r.y;
      if (k < at) {
        out = CACTUS_AT_ + i;
      }
    }
  }
  return out;
}

// The warmth of the coldest season where a thing may lie, °C, as its cell keeps it (pass_grown: its year's mean moved by its choosing field, in
// eighths of a degree from -64, less half its swing in eighths): its summer's (keptAt's), its climate read again where it is (thingUp_).
fn cactusWinter(q: vec3f, summer: f32) -> f32 {
  let k: vec3f = look_u_climate(asideOf(fr.u_toMap * thingUp_), 0.0).xyz;
  let warm: f32 = summer - k.x;
  let field: f32 = choiceAt(q, 0.0) + farField(thingUp_, 0.0);
  let mean: u32 = u32(clamp(floor((warm + 1.5 * (field - 2.0 * farField(thingUp_, 0.0)) - -64.0) * 8.0 + 0.5), 0.0, 1023.0));
  let half_: u32 = u32(clamp(floor(k.x * 8.0 + 0.5), 0.0, 255.0));
  return f32(mean) / 8.0 - 64.0 - f32(half_) / 8.0;
}

// How many of a desert's column cacti stand by its winter, °C: `creepers_.w`, the coldest season they live through (world/src/numbers/creeping.rs `laid`).
fn columnKept_(winter: f32) -> f32 {
  return select(1.0, smoothstep(world_.creepers_.w - 2.0, world_.creepers_.w, winter), wintry_());
}

// How many of a small low kind's cells keep one (the tussocks' it stands for, which a world with the cacti has none of): none on a world without
// life, off a desert, nor where its coldest season is colder than it lives through.
fn cactusKept(kind: i32, q: vec3f, summer: f32, rock: f32, cover: i32) -> f32 {
  if (isBare() > 0.5 || cover != 9) {
    return 0.0;
  }
  return select(0.0, 0.6 * (1.0 - rock), cactusWinter(q, summer) >= cactusLimit(kind));
}

// A world's own mushrooms (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md), the things' kinds 17, 47, 48, 49: two rows each of its
// block's fungiKinds_ (world/src/numbers/fungi.rs `laid`), none where its fungiMany_ is 0 (today's game: its one kind, 17).
fn isFungus_(kind: i32) -> bool {
  return world_.fungiMany_ > 0.0 && (kind == 17 || (kind > 46 && kind < 50));
}
fn fungusRow(kind: i32, k: i32) -> vec4f {
  return world_.fungiKinds_[2 * clamp(kind - 46, 0, 3) + k];
}
// Whether the i-th of them grows on a cover.
fn fungusOn(i: i32, cover: i32) -> bool {
  let r: vec4f = world_.fungiKinds_[2 * i];
  let bits: u32 = u32(select(r.z, r.w, cover > 15));
  return f32(i) < world_.fungiMany_ && ((bits >> u32(cover & 15)) & 1u) == 1u;
}
// The ring a thing's cell is on (`ringed_`): its own number, 0 to 1; under 0, none.
var<private> ringIs_: f32 = -1.0;

// Which of them grows on a cover, by a number of its cell's own, 0 to 1, or its ring's: each by its share of those that do; the first where none does
// (`fungusKept` keeps none of it there).
fn fungusOf(cover: i32, k_in: f32) -> i32 {
  let k: f32 = select(k_in, ringIs_, ringIs_ >= 0.0);
  var whole: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    whole += select(0.0, world_.fungiKinds_[2 * i + 1].x, fungusOn(i, cover));
  }
  var out: i32 = 17;
  var at: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let was: f32 = at;
    at += select(0.0, world_.fungiKinds_[2 * i + 1].x, fungusOn(i, cover));
    if (k * whole >= was && k * whole < at) {
      out = select(46 + i, 17, i == 0);
    }
  }
  return out;
}

// How many of their cells keep one: under its woods' trees as many as the trees, as today's; in open grass, on its soil, where it is not too dry; none off
// its covers; a ring only where its kind has one there, and then whole.
fn fungusKept(kind: i32, wooded: f32, trees: f32, grows: f32, cover: i32, rock: f32, wets: f32) -> f32 {
  let i: i32 = clamp(kind - 46, 0, 3);
  let r: vec4f = fungusRow(kind, 1);
  if (isBare() > 0.5 || !fungusOn(i, cover) || (ringIs_ >= 0.0 && fract(ringIs_ * 97.0) >= r.z)) {
    return 0.0;
  }
  if (r.y > 0.5) {
    return trees;
  }
  let there: f32 = grassOf_(cover) * soilOf_(cover) * grows * (1.0 - wooded) * (1.0 - rock) * smoothstep(0.7, 1.2, wets);
  return select(there, step(0.25, there), ringIs_ >= 0.0);
}

// A cell on a ring of mushrooms, where nothing else lies (docs/plant-maker-plan/05): a ring at the most a square of 64 small cells, some 90 m, well within
// it, 2 to 15 m from its middle to its rim (one that has grown 10 to 35 cm a year for some 10 to 100). f: where in its cell the thing lies.
fn ringed_(kind: i32, c: vec2i, f: vec2f) -> i32 {
  ringIs_ = -1.0;
  if (kind >= 0 || fr.u_what != 2 || world_.fungiMany_ <= 0.0) {
    return kind;
  }
  let square: vec2i = c / 64;
  let d: u32 = drawOf(thingHash(square), 11u);
  let middle: vec2f = 14.0 + 36.0 / 256.0 * vec2f(f32(d & 255u), f32((d >> 8u) & 255u));
  let out: f32 = length(vec2f(c - 64 * square) + f - middle);
  if (abs(out - 1.5 - 9.5 / 256.0 * f32((d >> 16u) & 255u)) > 0.28) {
    return kind;
  }
  ringIs_ = f32(d >> 24u) / 256.0;
  return 17;
}

// Which of wet ground's trees (treePlaces.ts wetTreeOf: the same).
fn wetTreeOf(cover: i32, k: f32, warm: f32, winter: f32) -> u32 {
  if (cover == 27) {
    return 30u;
  }
  if (cover == 26) {
    return select(0u, 5u, (world_.forms_ & 4) != 0);
  }
  if (cover == 24) {
    return select(select(3u, 2u, warm > 4.0 && (world_.forms_ & 1) != 0), 27u, k < 0.5);
  }
  let swamp: bool = cover == 25;
  let hot: f32 = select(smoothstep(17.0, 20.0, warm) * smoothstep(2.0, 6.0, winterHere_), smoothstep(17.0, 19.0, winter), swamp);
  if (k < hot) {
    return select(select(9u, 15u, swamp), select(15u, 13u, swamp), k / hot < select(0.9, 0.6, swamp));
  }
  return select(select(27u, 28u, (k - hot) / (1.0 - hot) < 0.65), 29u, swamp);
}

// A savanna's termite mounds (treePlaces.ts moundOf, moundNear: the same): a square's, in 256ths of a cell; how far the nearest is from a place so far (f)
// in cell c, in cells.
fn moundOf_(m: vec2i) -> vec2i {
  let d: u32 = drawOf(cellHash(m), 7u);
  return m * 2816 + 563 + vec2i((i32(d & 255u) * 1690) >> 8u, (i32((d >> 8u) & 255u) * 1690) >> 8u);
}

fn moundNear_(c: vec2i, f: vec2f) -> f32 {
  let m: vec2i = c / 11;
  var near: f32 = 1e9;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    near = min(near, length(vec2f(moundOf_(m + vec2i(k % 3 - 1, k / 3 - 1)) - c * 256) / 256.0 - f));
  }
  return near;
}

// A savanna's trees and shrubs on the same small clumps (treePlaces.ts clumpOf).
fn clumpOf_(q: vec3f) -> f32 {
  return 0.3 + 1.4 * smoothstep(0.4, 0.6, lookAt_(9, LOOK9_, q, 37));
}

// Which conifer it is (treePlaces.ts coniferOf: the same): dwarf pines where the woods thin out in the cold, larches where winters are coldest, pines
// on drier ground and on ridges, spruces else.
fn below_(e: vec2f, v: f32) -> f32 {
  return 1.0 - smoothstep(e.x, e.y, v);
}

fn coniferOf(k: f32, warm: f32, wets: f32, grown: f32, ridge: f32) -> u32 {
  var t1_: f32;
  if (warm < 3.0) {
    t1_ = below_(vec2f(0.1, 0.35), grown);
  } else {
    t1_ = 0.0;
  }
  let dwarf: f32 = t1_;
  var t2_: f32;
  if ((world_.forms_ & 2) != 0) {
    t2_ = below_(vec2f(-9.0, -4.0), warm);
  } else {
    t2_ = 0.0;
  }
  let larch: f32 = t2_;
  var t3_: f32;
  if ((world_.forms_ & 4) != 0) {
    t3_ = select(below_(vec2f(1.1, 1.8), wets), below_(vec2f(1.9, 3.0), wets - 0.6 * ridge), wintry_());
  } else {
    t3_ = 0.0;
  }
  let pine: f32 = t3_;
  if (k < dwarf) {
    return 6u;
  }
  if (k < dwarf + (1.0 - dwarf) * larch) {
    return 4u;
  }
  if (k < dwarf + (1.0 - dwarf) * (larch + (1.0 - larch) * pine)) {
    return 5u;
  }
  return 0u;
}

// Which of a savanna's trees (treePlaces.ts savannaOf: the same): thorns in its dry half, bush trees in its wet, a baobab where its world has them.
fn savannaOf(k: f32, wets: f32, winter: f32) -> u32 {
  let wet: f32 = smoothstep(0.9, 1.6, wets);
  let baobab: f32 = select(0.0, 0.03 * (1.0 - wet) * smoothstep(10.0, 14.0, winter), (world_.forms_ & 16) != 0);
  if (k < baobab) {
    return 11u;
  }
  return select(10u, 9u, (k - baobab) / (1.0 - baobab) < 0.9 + -0.6000000000000001 * wet);
}

// Which of a cloud forest's trees, a jungle's mountains' or, higher and cooler, a mild wood's: a mountain's bamboo in its tracts, on a world that has it
// there; of the rest four mossy trees to a fern.
fn cloudTreeOf(k: f32, q: vec3f) -> u32 {
  let others: f32 = 1.0 - select(0.0, bambooIn(q), (world_.forms_ & 128) != 0);
  return select(select(18u, 16u, k < others), 17u, k < 0.8 * others);
}

// Which of a jungle's trees (treePlaces.ts jungleOf: the same but for the bamboo's tracts): a cloud forest's, a monsoon forest's, the lowland's; a giant
// now and then. A monsoon forest's: its bamboo as much of them as its place's tract has it (bamboo.wgsl); of the rest seven canopy trees to a palm. Or, on
// a world of more cloud forest than that (`own_forms::CLOUDED`), its bamboo a mountain's, so among a cloud forest's (`cloudTreeOf`).
fn jungleOf(u: f32, giant: f32, warm: f32, wets: f32, q: vec3f) -> u32 {
  let cloud: f32 = below_(vec2f(16.0, 21.0), warm);
  let monsoon: f32 = below_(vec2f(1.6, 2.6), wets) * (1.0 - cloud);
  if (giant < 0.016 * (1.0 - cloud)) {
    return 14u;
  }
  if (u < cloud) {
    return cloudTreeOf(u / cloud, q);
  }
  if (u < cloud + monsoon) {
    let k: f32 = (u - cloud) / monsoon;
    let others: f32 = 1.0 - select(bambooIn(q), 0.0, (world_.forms_ & 128) != 0);
    return select(select(18u, 15u, k < others), 13u, k < 0.875 * others);
  }
  let k: f32 = (u - cloud - monsoon) / max(1e-6, 1.0 - cloud - monsoon);
  return select(select(16u, 15u, k < 0.9), 13u, k < 0.6);
}

// Which of an evergreen forest's trees (treePlaces.ts evergreenOf: the same), by how much its place is a valley's floor.
fn evergreenOf(k: f32, wets: f32, floor_: f32) -> u32 {
  let gums: f32 = gumsBy(wets);
  let ferns: f32 = 0.3 * smoothstep(0.45, 0.75, floor_) * (1.0 - gums);
  if (k < ferns) {
    return 16u;
  }
  return select(20u, 21u, (k - ferns) / (1.0 - ferns) < gums);
}

// Which of a mediterranean's trees (treePlaces.ts mediterraneanOf: the same), by how much its place is a valley's floor and a ridge, how high over its sea.
// (No olive where the winter is under some 2 to 4 °C: the holm oak has its place.)
fn mediterraneanOf(k: f32, floor_: f32, ridge: f32, above: f32, winter: f32) -> u32 {
  if (k < 0.1) {
    return 24u;
  }
  let r: f32 = (k - 0.1) / 0.9;
  let pines: f32 = 0.25 + 0.35 * below_(vec2f(60.0, 300.0), above);
  if (r < pines) {
    return 23u;
  }
  let holm: f32 = 1.0 - (1.0 - clamp(0.4 + 0.5 * (floor_ - ridge), 0.0, 1.0)) * smoothstep(2.0, 4.0, winter);
  return select(22u, 20u, (r - pines) / (1.0 - pines) < holm);
}

// Which of a temperate rainforest's trees: firs, hemlocks, mossy maples; where it never turns cold, laurels and tree ferns are half of it.
fn rainforestOf(k: f32, winter: f32) -> u32 {
  let mild: f32 = select(0.0, 0.5 * smoothstep(9.0, 12.0, winter), wintry_());
  if (k < mild) {
    return select(16u, 20u, k / mild < 0.65);
  }
  let r: f32 = (k - mild) / (1.0 - mild);
  return select(select(26u, 0u, r < 0.9), 25u, r < 0.4);
}

// A taiga's patch of one age by its last fire (treePlaces.ts burnOf): 0 young, 1 grown, 2 old.
fn burnOf_(fire: f32) -> i32 {
  return select(select(1, 2, fire < 0.423), 0, fire > 0.649);
}

// How many of a savanna's trees stand by its fires' pattern (cover.ts unburnt: the same).
fn unburnt_(fire: f32) -> f32 {
  return 0.15 + 0.85 * smoothstep(0.38, 0.62, fire);
}

// Which broadleaf (treePlaces.ts broadleafOf: the same): oaks, beeches and birches where it is warm enough for each, small blossoming trees where the wood
// thins to its edge.
fn broadleafOf(k: f32, warm: f32, wooded: f32) -> u32 {
  let beech: bool = (world_.forms_ & 1) != 0;
  let oaks: f32 = select(0.55, 0.3, beech) * smoothstep(4.0, 6.0, warm);
  let beeches: f32 = select(0.0, 0.47500000000000003 * smoothstep(3.0, 5.0, warm), beech);
  var t1_: f32;
  if ((world_.forms_ & 8) != 0) {
    t1_ = 0.3 * below_(vec2f(0.35, 0.75), wooded) * smoothstep(4.0, 6.0, warm);
  } else {
    t1_ = 0.0;
  }
  let blossom: f32 = t1_;
  if (k < blossom) {
    return 8u;
  }
  let r: f32 = (k - blossom) / (1.0 - blossom);
  return select(select(3u, 2u, r < oaks + beeches), 1u, r < oaks);
}

// How much the ground climbs a metre from one place to another (step_: over its way up, d), in a byte (treePlaces.ts climbOf).
fn climbOf(step_: vec3f, d: vec3f) -> u32 {
  let up: f32 = dot(step_, d);
  return u32(clamp(floor(up / length(step_ - up * d) * 64.0 + 0.5) + 128.0, 0.0, 255.0));
}

fn kindIn(t: u32) -> i32 {
  return i32(((t >> 7u) & 511u) / 7u);
}

fn ageIn(t: u32) -> i32 {
  return i32(((t >> 7u) & 511u) % 7u);
}

fn reachOf(t: u32) -> f32 {
  return world_.treeOwn_[kindIn(t)].x * CROWN_AT[ageIn(t)] * f32(t & 127u) * 0.01;
}

fn placeIn(t: u32) -> vec2f {
  return vec2f(f32(t & 255u), f32((t >> 16u) & 255u)) / 256.0;
}

fn offBy(e: vec2f) -> f32 {
  return sqrt(dot(e * e, fr.u_metric.xz) + 2.0 * fr.u_metric.y * e.x * e.y);
}

fn chanceOf(h: u32) -> f32 {
  return f32(drawOf(h, 1u)) / 4294967296.0;
}

// (By a thing's number in KINDS, as it is packed: none but the big ones take room.)
const ROOMS: array<f32, 43> = array<f32, 43>(0.62, 0.6, 0.5, 0.72, 0.68, 0.56, 0.67, 0.69, 0.68, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.6, 0.45, 0.5, 0.0, 0.45, 0.7, 0.5, 0.0, 0.0, 0.0, 1.6, 0.9, 0.0, 0.85, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);

fn orderAt(c: vec2i) -> u32 {
  var h: u32 = ((u32(c.x + fr.u_face * world_.fineCells_) * 374761393u) ^ (u32(c.y) * 668265263u)) ^ (2096u * 1274126177u);
  h = (h ^ (h >> 13u)) * 1103515245u;
  h = (h ^ (h >> 16u)) + 2654435769u;
  h = (h ^ (h >> 16u)) * 2246822507u;
  h = (h ^ (h >> 13u)) * 3266489909u;
  return h ^ (h >> 16u);
}
