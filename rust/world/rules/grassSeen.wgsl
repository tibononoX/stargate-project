//! uses: made/inputs, world

// The grass far off: its colour where its blades and cards are no longer drawn, over the far land and the ground past the cards. Today's game's as
// it was made into world/rules/made/turf.wgsl, ours since 2026-12-22, a rule of world/rules so that tools/today/modules.mjs leaves the made one out;
// made anew by the plant maker's slice 1: each cover seen as its world's own kinds are, by their seen shares measured on their pictures and their
// own straw, no more today's nine.

// How much of its ground's colour and of straw a kind is seen as, so steeply (up, the sine): its rows 6 and 7 at three slants (grasses.wgsl `seenBy_`).
fn grassSeenOf(kind: i32, up: f32) -> vec2f {
  let low: vec4f = world_.grassKinds_[kind * 8 + 6];
  let a: vec2f = mix(low.xy, low.zw, clamp((up - 0.19) / 0.41, 0.0, 1.0));
  return mix(a, world_.grassKinds_[kind * 8 + 7].xy, clamp((up - 0.6) / 0.4, 0.0, 1.0));
}

// What a cover's grass is seen as: its slots' kinds by their shares at this summer (as its tufts pick them, their patches taken as their mean;
// past every slot's summers its slot of the largest share), less its open ground's own; and its straw, by how much of it is seen. A kind's rows
// read only where its slot's summers hold this one (its slots are one after another from the first: none past an empty one).
struct GrassSeen {
  by: vec2f,
  straw: vec3f,
}
// What a kind's straw far off is: its dead blades' straw and its heads' own colour, by how many of its blades are dead and how many seed stems (its
// row 1), as its pictures count both (forms::grass::seen): its heads far off its own colour, as near (the owner, 2026-12-22).
fn grassFarStraw(kind: i32) -> vec3f {
  let k1: vec4f = world_.grassKinds_[kind * 8 + 1];
  return mix(world_.grassKinds_[kind * 8 + 3].xyz, world_.grassKinds_[kind * 8 + 4].xyz, k1.y / max(k1.y + k1.z, 1e-4));
}
fn kindGrassSeen(kind: i32, up: f32) -> GrassSeen {
  let seen: vec2f = grassSeenOf(kind, up);
  return GrassSeen(seen, seen.y * grassFarStraw(kind));
}
fn coverGrassSeen(cover: i32, up: f32, summer: f32) -> GrassSeen {
  var by: vec2f = vec2f(0.0);
  var straw: vec3f = vec3f(0.0);
  var all: f32 = 0.0;
  var most: f32 = 0.0;
  var best: i32 = -1;
  for (var s: i32 = 0; s < 4; s++) {
    let slot: vec4f = world_.grassSlots_[cover * 4 + s];
    if (slot.x < 0.5) {
      break;
    }
    let kind: i32 = i32(slot.x + 0.5) - 1;
    if (slot.y > most) {
      most = slot.y;
      best = kind;
    }
    let w: f32 = slot.y * smoothstep(slot.z - 1.5, slot.z + 1.5, summer) * (1.0 - smoothstep(slot.w - 1.5, slot.w + 1.5, summer));
    if (w > 0.0) {
      let k: GrassSeen = kindGrassSeen(kind, up);
      by += w * k.by;
      straw += w * k.straw;
      all += w;
    }
  }
  if (all > 0.0) {
    return GrassSeen(by / all - vec2f(1.0, 0.0), straw / all);
  }
  if (best < 0) {
    return GrassSeen(vec2f(0.0), vec3f(0.0));
  }
  let k: GrassSeen = kindGrassSeen(best, up);
  return GrassSeen(k.by - vec2f(1.0, 0.0), k.straw);
}

// The grass seen so far, `g`, and a cover's, as much as there is of it (`share`).
fn grassAdded(g: GrassSeen, cover: i32, share: f32, up: f32, summer: f32) -> GrassSeen {
  if (share <= 0.0) {
    return g;
  }
  let seen: GrassSeen = coverGrassSeen(cover, up, summer);
  return GrassSeen(g.by + share * seen.by, g.straw + share * seen.straw);
}

// How much of a cover that has grass there is there.
fn grassShare(cover: i32) -> f32 {
  switch (cover) {
    case 2: { return cw2_; }
    case 4: { return cw4_; }
    case 5: { return cw5_; }
    case 6: { return cw6_; }
    case 7: { return cw7_; }
    case 19: { return cw19_; }
    case 20: { return cw20_; }
    case 21: { return cw21_; }
    case 22: { return cw22_; }
    case 23: { return cw23_; }
    case 24: { return cw24_; }
    case 26: { return cw26_; }
    case 28: { return cw28_; }
    case 29: { return cw29_; }
    case 31: { return cw31_; }
    default: { return 0.0; }
  }
}

// Which of them there are, a bit a cover.
fn grassCovers_() -> u32 {
  return select(0u, 4u, cw2_ > 0.0) | select(0u, 16u, cw4_ > 0.0) | select(0u, 32u, cw5_ > 0.0) | select(0u, 64u, cw6_ > 0.0)
    | select(0u, 128u, cw7_ > 0.0) | select(0u, 524288u, cw19_ > 0.0) | select(0u, 1048576u, cw20_ > 0.0) | select(0u, 2097152u, cw21_ > 0.0) | select(0u, 4194304u, cw22_ > 0.0)
    | select(0u, 8388608u, cw23_ > 0.0) | select(0u, 16777216u, cw24_ > 0.0) | select(0u, 67108864u, cw26_ > 0.0) | select(0u, 268435456u, cw28_ > 0.0)
    | select(0u, 536870912u, cw29_ > 0.0) | select(0u, 2147483648u, cw31_ > 0.0);
}

// The straw of the grass that stands there, what its kinds' dead blades are (their row 3): its covers' by their shares, a cover's kinds' by theirs at this summer, as
// its tufts pick them; past every kind's summers, that of the largest share; `none` where no grass is.
fn strawHere_(summer: f32, none: vec3f) -> vec3f {
  var sum: vec4f = vec4f(0.0);
  var left: u32 = grassCovers_();
  while (left != 0u) {
    let cover: i32 = i32(firstTrailingBit(left));
    left &= left - 1u;
    var own: vec4f = vec4f(0.0);
    var most: vec4f = vec4f(0.0);
    for (var s: i32 = 0; s < 4; s++) {
      let slot: vec4f = world_.grassSlots_[cover * 4 + s];
      if (slot.x < 0.5) {
        break;
      }
      let straw: vec3f = world_.grassKinds_[(i32(slot.x + 0.5) - 1) * 8 + 3].xyz;
      if (slot.y > most.w) {
        most = vec4f(straw, slot.y);
      }
      let w: f32 = slot.y * smoothstep(slot.z - 1.5, slot.z + 1.5, summer) * (1.0 - smoothstep(slot.w - 1.5, slot.w + 1.5, summer));
      own += w * vec4f(straw, 1.0);
    }
    let its: vec3f = select(most.xyz, own.xyz / max(own.w, 1e-6), own.w > 1e-3);
    sum += select(0.0, grassShare(cover), most.w > 0.0) * vec4f(its, 1.0);
  }
  return select(none, sum.xyz / max(sum.w, 1e-6), sum.w > 1e-3);
}

// What grass makes of the open ground's colour own there, its covers' shares being what they are, seen so steeply (up, the sine), so much of it
// under its trees (wood): on a wooded cover the wood's floor is seen as its ground, as today's. One cover after another of those
// there are, one or two at nearly every place: written out for each of the fourteen, they held the card's places for all of them (0.15 to 0.3 ms).
fn grassed(own: vec3f, up: f32, summer: f32, wood: f32) -> vec3f {
  var g: GrassSeen = GrassSeen(vec2f(1.0, 0.0), vec3f(0.0));
  var left: u32 = grassCovers_();
  while (left != 0u) {
    let cover: i32 = i32(firstTrailingBit(left));
    left &= left - 1u;
    let wooded: bool = cover == 4 || cover == 20 || cover == 23;
    g = grassAdded(g, cover, grassShare(cover) * select(1.0, 1.0 - wood, wooded), up, summer);
  }
  return own * g.by.x + g.straw;
}
