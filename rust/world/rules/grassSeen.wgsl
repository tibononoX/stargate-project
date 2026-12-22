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

// What grass makes of the open ground's colour own there, its covers' shares being what they are, seen so steeply (up, the sine), so much of it
// under its trees (wood): on a wooded cover the wood's floor is seen as its ground, as today's.
fn grassed(own: vec3f, up: f32, summer: f32, wood: f32) -> vec3f {
  let open_: f32 = 1.0 - wood;
  var g: GrassSeen = GrassSeen(vec2f(1.0, 0.0), vec3f(0.0));
  g = grassAdded(g, 2, cw2_, up, summer);
  g = grassAdded(g, 4, open_ * cw4_, up, summer);
  g = grassAdded(g, 5, cw5_, up, summer);
  g = grassAdded(g, 6, cw6_, up, summer);
  g = grassAdded(g, 7, cw7_, up, summer);
  g = grassAdded(g, 20, open_ * cw20_, up, summer);
  g = grassAdded(g, 21, cw21_, up, summer);
  g = grassAdded(g, 22, cw22_, up, summer);
  g = grassAdded(g, 23, open_ * cw23_, up, summer);
  g = grassAdded(g, 24, cw24_, up, summer);
  g = grassAdded(g, 26, cw26_, up, summer);
  g = grassAdded(g, 28, cw28_, up, summer);
  g = grassAdded(g, 29, cw29_, up, summer);
  g = grassAdded(g, 31, cw31_, up, summer);
  return own * g.by.x + g.straw;
}
