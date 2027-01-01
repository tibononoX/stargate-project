// Where a world's own bushes stand (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md), the things' kinds 0, 18, 22, 24, 34, 35, 56, 57: two
// rows each of its block's bushKinds_ (world/src/numbers/bushes.rs `laid`), none where its bushMany_ is 0 (today's game: its six kinds). At most a tall
// one (on the big cells) and a low one (on the small) a cover.
//! uses: clusters, made/blocks, made/cover, made/inputs, made/look, world

// A row's kind, and a kind's row.
fn bushKind_(i: i32) -> i32 {
  return select(select(select(select(select(select(select(0, 18, i == 1), 22, i == 2), 24, i == 3), 34, i == 4), 35, i == 5), 56, i == 6), 57, i == 7);
}
fn bushNth_(kind: i32) -> i32 {
  return select(select(select(select(select(select(select(0, 1, kind == 18), 2, kind == 22), 3, kind == 24), 4, kind == 34), 5, kind == 35), 6, kind == 56), 7, kind == 57);
}
fn isBush_(kind: i32) -> bool {
  return world_.bushMany_ > 0.0 && (kind == bushKind_(bushNth_(kind)));
}
fn bushSized_(kind: i32) -> vec2f {
  return world_.bushKinds_[2 * bushNth_(kind)].xy;
}
fn bushRoom_(kind: i32) -> f32 {
  return world_.bushKinds_[2 * bushNth_(kind) + 1].z;
}
// Whether the i-th of them grows on a cover, a tall one or a low one.
fn bushOn_(i: i32, cover: i32, tall: bool) -> bool {
  let r: vec4f = world_.bushKinds_[2 * i];
  let bits: u32 = u32(select(r.z, r.w, cover > 15));
  return f32(i) < world_.bushMany_ && ((bits >> u32(cover & 15)) & 1u) == 1u && (world_.bushKinds_[2 * i + 1].z > 0.0) == tall;
}
// The tall one or the low one of a cover; under 0, none.
fn bushAt_(cover: i32, tall: bool) -> i32 {
  var out: i32 = -1;
  for (var i: i32 = 0; i < 8; i++) {
    if (out < 0 && bushOn_(i, cover, tall)) {
      out = bushKind_(i);
    }
  }
  return out;
}

// What grows low on wet ground (`wetKind`), its bogs' heather the world's own low bush there; its moss where it has none.
fn bushWet_(kind: i32, cover: i32) -> i32 {
  if (kind != 34 || world_.bushMany_ <= 0.0) {
    return kind;
  }
  let own: i32 = bushAt_(cover, false);
  return select(own, 20, own < 0);
}

// Its big cells that may have one, of all of them: today's bush's were 0.03, some 10 a hectare at the most, too few for a scrub. What takes a bush's
// place on a cover and is none keeps to the first three tenths of these: a third of what they had, for nearly every cell was offered at 0.03 already (`takes` counts by the m²);
// and to those of the others where no bush stands after all (`afterBush_`, treePlaces.wgsl).
const BUSHY_: f32 = 0.1;
const NOT_BUSHES_: f32 = 0.3;
fn bushy_() -> f32 {
  return select(0.03, BUSHY_, world_.bushMany_ > 0.0);
}
// How thick a cover's tall ones stand, and its low ones, by its number, 1 all its cells for them on good soil, over it where the soil is poor too
// (docs/biomes-plan/08: a hedge or two in a meadow, a maquis near closed; a heath's and a taiga's floor closed).
const BUSHES_TALL_: array<f32, 32> = array<f32, 32>(0.0, 0.0, 0.35, 0.4, 0.8, 0.08, 0.2, 0.9, 0.9, 0.8, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.2, 0.7, 1.0, 0.5, 0.9, 0.4, 0.8, 0.15, 0.0, 0.0, 1.0, 0.0, 0.5);
const BUSHES_LOW_: array<f32, 32> = array<f32, 32>(0.0, 0.0, 0.8, 1.4, 0.2, 0.0, 0.0, 0.0, 0.0, 0.15, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.4, 0.2, 0.5, 1.8, 0.25, 0.0, 0.0, 0.6, 0.0, 0.0, 0.0, 0.0, 0.3);

// Where one that spreads by its runners or its suckers stands as a thicket (docs/plant-maker-plan/16, "Thickets"): a ragged patch 12 to 23 m wide at the most, one to a
// cell of the look's lattice 26 (26 m) at the most, nearly every one of its big cells with a bush. How far in it a place is, 0 (in none) to 1 in its middle, and its
// own chance to be there. None where no kind of its world spreads so.
// How much of the ground such patches take, were each there (held by world/tests/thickets.rs).
const THICKETS_: f32 = 0.18;
fn thicketAt_(q: vec3f) -> vec2f {
  var out: vec2f = vec2f(0.0);
  var most: f32 = 0.0;
  for (var i: i32 = 0; i < i32(world_.bushMany_); i++) {
    most = max(most, world_.bushKinds_[2 * i + 1].w);
  }
  if (most <= 0.0) {
    return out;
  }
  let p: vec3f = fr.u_lookIn[26] + LOOK26_ * q + 0.3 * (groupSoft_(7, LOOK7_, q, 6119u) - 0.5);
  let from_: vec3f = floor(p - 0.5);
  let first: vec3i = fr.u_lookCell[26] + vec3i(from_);
  for (var k: i32 = 0; k < 8; k++) {
    let o: vec3i = vec3i(k & 1, (k >> 1u) & 1, k >> 2u);
    let h: u32 = groupHash_(first + o, 6118u);
    let g: u32 = groupMixed_(h ^ 2654435769u);
    let wide: f32 = 0.23 + 0.22 * f32(g & 1023u) / 1023.0;
    let near: f32 = 1.0 - length(from_ + vec3f(o) + 0.2 + 0.6 * groupThree_(h) - p) / wide;
    if (near > out.x) {
      out = vec2f(near, f32((g >> 10u) & 1023u) / 1024.0);
    }
  }
  return out;
}
// Whether a kind is one that spreads so.
fn bushGathers_(kind: i32) -> bool {
  return isBush_(kind) && world_.bushKinds_[2 * bushNth_(kind) + 1].w > 0.0;
}
// How far in a thicket of its own kind the cell is that `thicketKept_` was asked of last: 0, in none.
var<private> thicketIs_: f32 = 0.0;
// How many of a place's cells keep a tall one that stands on `kept` of them on the whole and gathers `gathers` of these in its thickets: as many thickets as hold those,
// each whole, and the rest elsewhere, as many in all as if it did not. (Nearly every cell nothing else takes is drawn for a bush, `takes`: 0.1 a m² of its 31.)
fn thicketKept_(kept: f32, gathers: f32, q: vec3f) -> f32 {
  thicketIs_ = 0.0;
  let there: vec2f = thicketAt_(q);
  let chosen: f32 = min(1.0, kept * gathers / THICKETS_);
  if (there.x > 0.0 && there.y < chosen) {
    thicketIs_ = there.x;
    return 1.0;
  }
  return max(0.0, kept - chosen * THICKETS_) / (1.0 - chosen * THICKETS_);
}
// How big one of a thicket is, of its kind's sizes: the oldest in its middle, the young at its edge; whatever else as it was.
fn bushSpread_(kind: i32, size: f32) -> f32 {
  if (!bushGathers_(kind)) {
    return size;
  }
  return select(size, (0.1 + 0.9 * smoothstep(0.0, 0.7, thicketIs_)) * mix(0.7, 1.0, size), thicketIs_ > 0.0);
}

// How high a bush may stand by its summer, m (docs/terrain/sources.md, S142): a few cm at 3 °C, 15 at 5, 40 at 7, two metres at 9; and none held under some 12.
fn bushTop_(summer: f32) -> f32 {
  return select(select(0.4 + 0.8 * (summer - 7.0), mix(0.15, 0.4, 0.5 * (summer - 5.0)), summer < 7.0), max(0.03, 0.075 * (summer - 3.0)), summer < 5.0);
}
// How big one is, of its kind's sizes, by the same; whatever is no bush as it was.
fn bushHeld_(kind: i32, size: f32, summer: f32) -> f32 {
  if (!isBush_(kind)) {
    return size;
  }
  let s: vec2f = bushSized_(kind);
  return min(size, clamp((bushTop_(summer) - s.x) / max(s.y, 1e-3), 0.0, 1.0));
}

// How many of their cells keep one: on its covers' soil, in patches, as many under trees as its kind bears their shade; a savanna's in its trees' clumps and
// round its termite mounds, a desert's by its rain. None on bare rock, none on a world without life.
// (own_: how rocky it is, its rain over its dry edge, its summer's warmth.)
fn bushKept_(kind: i32, q: vec3f, wooded: f32, grows: f32, cover: i32, own_: vec3f, near: f32, clump: f32) -> f32 {
  let rock: f32 = own_.x;
  let wets: f32 = own_.y;
  let i: i32 = bushNth_(kind);
  let r: vec4f = world_.bushKinds_[2 * i + 1];
  let tall: bool = r.z > 0.0;
  if (isBare() > 0.5 || !bushOn_(i, cover, tall)) {
    return 0.0;
  }
  let dry: bool = cover == 7 || cover == 9 || cover == 18;
  var kept: f32 = r.x * select(BUSHES_LOW_[cover], BUSHES_TALL_[cover], tall) * mix(1.0, r.y, wooded) * (1.0 - rock);
  kept *= select(grows, 1.0, dry) * mix(0.4, 1.6, smoothstep(0.3, 0.7, lookAt_(13, LOOK13_, q, 43)));
  if (cover == 7) {
    kept *= clump * (1.0 - 0.6 * smoothstep(0.9, 1.6, wets)) * select(1.0, 4.0, near < 2.0 && (world_.forms_ & 64) != 0);
  }
  if (cover == 9) {
    kept *= 0.3 + 0.7 * smoothstep(0.02, 0.3, wets);
  }
  // (A stony desert's life draws its washes: thickest just beside a bed, few in it, hardly one on the old dark flats. washes.wgsl)
  if ((cover == 9 || cover == 18) && formTold_.x + formTold_.y > 0.0) {
    let beside: f32 = smoothstep(0.02, 0.2, formTold_.x) * (1.0 - smoothstep(0.6, 0.9, formTold_.x));
    kept *= mix(0.6 + 3.0 * beside, 0.06, formTold_.y);
  }
  kept = min(1.0, kept) * smoothstep(0.5, 1.0, bushTop_(own_.z) / max(bushSized_(kind).x, 0.01));
  return select(kept, thicketKept_(kept, r.w, q), tall);
}
