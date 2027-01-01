//! uses: apart, bound, falls, fromHigh, made/blocks, made/crowns, made/globe, made/look, world

// What a page's point keeps (rust-plan/13, step 2), each the mean of the finer under it, so that a coarser point is the mean of its finer ones and a
// pixel lit from it is lit as its parts would be, on the whole: what lies there (the light the ground gives back, as much of it as its woods let be seen)
// and how much of it is water; what stands there (the light its woods' crowns give back, as much of them as is seen) and how much of it they are; then its
// woods' numbers: how thick they stand and how many are firs, by as much of them as is seen, and how much of its open ground is a wood's floor. Before,
// one colour of both, the woods' a plain leaf's where the near land has its trees' own, lit by what the near land's rules had for the pixel: from
// 1,100 km a wood's edge was up to 5 ΔE off its reference, a part of the window at a time.
struct Page_ {
  lies: vec4f,
  stands: vec4f,
  woods: vec4f,
}

// The land baked for afar (9b, y; the owner, 2026-12-22, of the land from 2,800 km against 754: "The 754km one should be what the 2800km displays", then "Build
// the bake"). From afar the far land's rules guessed what a pixel some kilometres wide holds, from a map too coarse for it: its bays a notch, its reefs a pale
// band, its snow's patches soft. Each square of the map's coarser levels seen from far enough is baked once into a page, each point the mean of those rules
// read some 0.6 km apart (pass/baked.wgsl; which, world/src/pieces/afar.rs), and read here at the pixel's size: the finest page there that is no more than some
// 1.7 times as coarse as the pixel, each coming in over the coarser as it is baked, the near land's rules for what is left. The finest pages come in where a
// pixel is from 1 to 1.4 times as wide as their points, and none is read nearer (a pixel under some 1 km on a world of 7,600 km): stretched over smaller pixels
// they drew the land soft, its small woods gone, where the near rules still hold them. The pixel's size its own here: how far the eye is and how slant the
// sphere is seen there, as `px` is on smooth ground, but never the mesh's (whose slopes step as its detail does, and would step the page read with them). What
// is read there in `out_`; how much of the pixel it is, 0 to 1.
const BAKED_SIDE_: f32 = 128.0;
// (Where how far each page has come in begins in its table; where the pixel's width is: afar.rs. Where each level's places begin, the finest's first.)
const BAKED_FADES_: i32 = 1178712;
const BAKED_PIXEL_: i32 = 1179224;
// A finer page gives way to the coarser over the last of the pixel's sizes it is wanted for (log 2 of its points'; afar.rs `WANTED`): read whole wherever there was one, it ended with its square,
// and where the two levels have a slope a little otherwise, rock on one and soil on the other, a crater's wall was in straight-edged patches (ticket 304).
const BAKED_GIVES_: f32 = 0.3;
const BAKED_BEGINS_: array<i32, 6> = array<i32, 6>(293976, 72792, 17496, 3672, 216, 0);

fn bakedGround(d: vec3f, out_: ptr<function, Page_>) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return 0.0;
  }
  let to: vec3f = (fr.u_up - d) * world_.R_ + fr.u_lift;
  let far: f32 = max(length(to), 1.0);
  let slant: f32 = max(dot(to / far, d), 0.05);
  let px: f32 = 0.7 * far * bitcast<f32>(fetch_u_bakedOf(BAKED_PIXEL_)) * sqrt(1.0 + 1.0 / (slant * slant));
  let q: vec3f = fr.u_toMap * d;
  let a: vec3f = abs(q);
  var face: i32;
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    face = select(1, 0, q.x > 0.0);
    st = vec2f(select(q.z, -q.z, q.x > 0.0), -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = select(3, 2, q.y > 0.0);
    st = vec2f(q.x, select(-q.z, q.z, q.y > 0.0)) / a.y;
  } else {
    face = select(5, 4, q.z > 0.0);
    st = vec2f(select(-q.x, q.x, q.z > 0.0), -q.y) / a.z;
  }
  // (How wide a point of the finest pages is here, m: less towards the face's edges and corners, as the cube's are; how many times as wide the pixel is, log 2.)
  let finest: f32 = world_.R_ * 2.0 / (384.0 * BAKED_SIDE_) * pow(1.0 + dot(st, st), -0.75);
  let size: f32 = log2(max(px, 1e-3) / finest);
  if (size < 0.0) {
    return 0.0;
  }
  st = st * 0.5 + 0.5;
  var sum: Page_;
  var left: f32 = 1.0;
  bakedMost_ = 0.0;
  // (What a finer page has given way of, its own again where no coarser one is there to take it.)
  var spare: vec4f = vec4f(0.0);
  var spares: f32 = 0.0;
  // (384 pages along a face, 192, 96, 48, 24 and 6.)
  for (var level: i32 = 0; level < 6; level++) {
    // (How many times as coarse as the finest, log 2; its pages along a face; where its rows begin.)
    let finer: f32 = select(f32(level), 6.0, level == 5);
    let n: f32 = 384.0 * exp2(-finer);
    let lod: f32 = size - finer;
    if (lod < -0.75) {
      continue;
    }
    let ij: vec2i = min(vec2i(st * n), vec2i(i32(n) - 1));
    let e: u32 = fetch_u_bakedOf(BAKED_BEGINS_[level] + (face * i32(n) + ij.y) * i32(n) + ij.x);
    if (e == 0u) {
      continue;
    }
    let p: vec3f = vec3f(st * n - vec2f(ij), f32(e - 1u));
    let whole: f32 = left * f32(fetch_u_bakedOf(BAKED_FADES_ + i32(e) - 1)) / 255.0 * select(smoothstep(-0.75, -0.25, lod), smoothstep(0.0, 0.5, lod), level == 0);
    let ends: f32 = select(1.0, 2.0, level == 4);
    let gives: f32 = select(smoothstep(ends - BAKED_GIVES_, ends, lod), 0.0, level == 5);
    if (gives > 0.0) {
      spare = vec4f(p, max(lod, 0.0));
      spares = whole * gives;
    }
    let k: f32 = whole * (1.0 - gives);
    if (k > bakedMost_) {
      bakedMost_ = k;
      bakedLevel_ = level;
    }
    if (k <= 0.0) {
      continue;
    }
    sum.lies += k * look_u_baked(p, max(lod, 0.0));
    sum.stands += k * look_u_bakedMore(p, max(lod, 0.0));
    sum.woods += k * look_u_bakedWoods(p, max(lod, 0.0));
    left -= k;
    if (left < 1e-3) {
      break;
    }
  }
  let again: f32 = min(left, spares);
  if (again > 0.0) {
    sum.lies += again * look_u_baked(spare.xyz, spare.w);
    sum.stands += again * look_u_bakedMore(spare.xyz, spare.w);
    sum.woods += again * look_u_bakedWoods(spare.xyz, spare.w);
    left -= again;
  }
  let k: f32 = 1.0 - left;
  if (k <= 0.0) {
    return 0.0;
  }
  (*out_).lies = sum.lies / k;
  (*out_).stands = sum.stands / k;
  (*out_).woods = sum.woods / k;
  return k;
}

// The colour as told whose `reflects` is so much: as shown on a screen, then a step of Newton's on reflects' cubic.
fn unreflected(l: vec3f) -> vec3f {
  let c: vec3f = select(1.055 * pow(max(l, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055, 12.92 * l, l <= vec3f(0.0031308));
  let off: vec3f = c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878) - l;
  let slope: vec3f = c * (c * 0.915918033 + 1.364342222) + 0.012522878;
  return clamp(c - off / max(slope, vec3f(1e-3)), vec3f(0.0), vec3f(1.0));
}

// Its woods' own trees' colours, for the bake alone (`bakes_`): the near land's, by the covers `groundAt` has just worked out (crowns.wgsl). Drawn live, the
// near land has them for the pixel already: a second copy there made the land's programs 80 % longer to compile.
var<private> bakes_: bool = false;
fn farCrowns(warm: f32, field: f32, north: f32) {
  if (!bakes_) {
    return;
  }
  crownNorth_ = north;
  _ = crownsHere(firShare(warm, field), 0.5, 0.0);
}

// The page the far land's pixel is read from, and how much of what `litGround` draws there it is (`farShare`): lit by `pageLit`.
var<private> page_: Page_;
var<private> pageShare_: f32 = 0.0;

// How much of a pixel of the near land may be the sea's, its top so high (top, m), so far off (off, m): by the land's own points, which say near the eye whether it lies under water
// (deep, m; under 0 where it is dry; -60 where they do not tell). By its height alone every bank and beach under half a metre over the sea was drawn as the far land is: flat brown in
// place of its sand, and black, in teeth along the water, where a mangrove's crowns are its colour from afar (ticket 229).
// Under water drawn apart from its bed (apart.wgsl) come by and by down to `seaFrom_`: from a quarter of a metre down all of it was the sea's floor as it is from afar, smooth sand or dark
// grass, and the waves laid it bare beside the beach's own pebbles in a milky strip (ticket 307), and in dark teeth up a steep shore (308).
// (A metre, no more: what is deeper is painted without its land, in tiles told by this same number, pass/sort.wgsl `bank`.)
fn seaFrom_() -> f32 { return 0.25 + 0.75 * sunk_; }
fn seaShare_(top: f32, deep: f32, off: f32) -> f32 {
  if (top > fr.u_land.x + 0.5) {
    return 0.0;
  }
  return 1.0 - select(1.0 - smoothstep(500.0, 1500.0, off), 0.0, deep <= -59.0) * (1.0 - smoothstep(0.0, seaFrom_(), deep));
}

// How much of the near land's pixel is drawn over by `litGround`: its sea (`sea`, wherever it is), and its page as far as one holds it. The far land's own
// rules are drawn live on no land (rust-plan/13, step 2): they are the bake's, the sea's and the star map's ball's; what no page holds is the near land's,
// however far, so nothing is handed from one set of rules to another on the way down. In today's look: beyond 210 to 400 km from the chart's middle
// (`home`), and where a pixel is over 300 to 3,000 m. (The levels coloured, `levelsTinted`: all of it drawn by the far land's.)
fn farShare(home: f32, sea: f32, px: f32, d: vec3f) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return max(max(1.0 - home, sea), smoothstep(300.0, 3000.0, px));
  }
  var page: Page_;
  let k: f32 = bakedGround(d, &page);
  if (k > 0.0) {
    page_ = page;
  }
  let share: f32 = select(max(sea, k), 1.0, fr.u_globe.w >= 8.0);
  pageShare_ = select(0.0, min(k / max(share, 1e-4), 1.0), k > 0.0);
  return share;
}

// The far land's light off its ground: `live`, as its rules have it, but for what is read from a page, whose ground is lit as ground (litGround's own
// light there) and whose woods as their crowns (crowns.wgsl crownLight, the near land's), each as much as is seen of it.
fn pageLit(live: vec3f, l: Falls_, lit: f32, n: vec3f, look: vec3f, open_: f32) -> vec3f {
  if (pageShare_ <= 0.0) {
    return live;
  }
  let k: f32 = page_.stands.w;
  let thick: f32 = page_.woods.x / max(k, 1e-3);
  floor_ = clamp(page_.woods.z / max(1.0 - k, 1e-3), 0.0, 1.0);
  let told: vec3f = unreflected(page_.lies.xyz + page_.stands.xyz);
  var c: vec3f = page_.lies.xyz * (l.ambient + l.direct * lit * open_ * (1.0 - shadeOnFloor(thick, dot(n, l.to))) + l.direct * told * 0.5 * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_));
  if (k > 1e-3) {
    crown_ = unreflected(page_.stands.xyz / k);
    firs_ = page_.woods.y / k;
    c += page_.stands.xyz * crownLight(l, -look, open_ * crownsLit(n, min(1.0, thick), look, l.to));
  }
  return mix(live, c, pageShare_);
}

// The far land's ground (globe's `groundAt`), from its pages where they hold it (`farShare`, before): worked out live only for a sea they do not hold, or not
// all of (then as it is live, its page laid over it as it is lit: `pageLit`).
fn farGround(d: vec3f, q: vec3f, high: f32, n: vec3f, px: f32, home: f32, m: vec4f, w: vec4f) -> vec4f {
  let k: f32 = pageShare_;
  var baked: vec4f;
  if (k > 0.0) {
    baked = vec4f(unreflected(page_.lies.xyz + page_.stands.xyz), page_.lies.w);
  }
  let tinted: bool = fr.u_globe.w >= 8.0;
  if (k >= 0.999) {
    pageShare_ = 1.0;
    canopyFar_ = 0.0;
    if (!tinted) {
      return baked;
    }
  }
  // (Asked for at this one place: each call is a whole copy of it in every program that reaches it, a fifth of the land's largest.)
  var g: vec4f = baked;
  if (k < 0.999) {
    g = groundAt(d, q, high, n, px, home, m, w);
  }
  if (tinted) {
    return levelsTinted(d, g, k, baked);
  }
  if (k <= 0.0) {
    return g;
  }
  return vec4f(mix(g.xyz, baked.xyz, select(0.0, k, fr.u_albedo > 0.5)), mix(g.w, baked.w, k));
}

// The levels coloured (the owner, 2026-12-22, of the shelves that change on the way down: "have colored lods to differenciate"; the developer's panel,
// F4, which raises `fr.u_globe.w` by 8, from high up alone): each pixel of the far land tinted by where it comes from. Drawn live: by the finest of the
// map's levels that holds it (the base map's alone grey, the first level green, the second yellow, the third orange, the fourth red); baked, by the
// page that gives most of it (6 a face violet, then blue, cyan, white, pink and, the finest, 384, dark green), a share baked mixing
// the two. Its own colours (`g`, live) under the tint, as bright as they are.
const LIVE_TINTS_: array<vec3f, 5> = array<vec3f, 5>(vec3f(0.5, 0.5, 0.5), vec3f(0.1, 0.9, 0.1), vec3f(1.0, 0.9, 0.0), vec3f(1.0, 0.45, 0.0), vec3f(1.0, 0.0, 0.0));
const BAKED_TINTS_: array<vec3f, 6> = array<vec3f, 6>(vec3f(0.0, 0.35, 0.15), vec3f(1.0, 0.4, 0.7), vec3f(1.0, 1.0, 1.0), vec3f(0.0, 0.9, 1.0), vec3f(0.1, 0.3, 1.0), vec3f(0.7, 0.1, 1.0));
// (The page that gave most of what bakedGround read, and how much: its loop's level, 0 the finest.)
var<private> bakedLevel_: i32 = 0;
var<private> bakedMost_: f32 = 0.0;

fn levelsTinted(d: vec3f, g: vec4f, k: f32, baked: vec4f) -> vec4f {
  let c: vec4f = mix(g, baked, k);
  let bright: f32 = 0.25 + 0.75 * sqrt(dot(c.xyz, vec3f(0.2126, 0.7152, 0.0722)));
  let tint: vec3f = mix(LIVE_TINTS_[levelHeld(d)], BAKED_TINTS_[bakedLevel_], step(0.5, k));
  return vec4f(mix(c.xyz, tint * bright, 0.6), c.w);
}

// The finest of the map's levels that holds the way d fully (mapAt's weights), 0 for the base map's alone.
fn levelHeld(d: vec3f) -> i32 {
  let q: vec3f = asideOf(fr.u_toMap * d);
  let off: f32 = length(q - fr.u_mapFocus);
  if (fr.u_levelReach.x <= 0.0 || off >= 0.85 * fr.u_levelReach.x) {
    return 0;
  }
  let a: vec3f = abs(q);
  var face: i32;
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    face = select(1, 0, q.x > 0.0);
    st = vec2f(select(q.z, -q.z, q.x > 0.0), -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = select(3, 2, q.y > 0.0);
    st = vec2f(q.x, select(-q.z, q.z, q.y > 0.0)) / a.y;
  } else {
    face = select(5, 4, q.z > 0.0);
    st = vec2f(select(-q.x, q.x, q.z > 0.0), -q.y) / a.z;
  }
  st = st * 0.5 + 0.5;
  var held: i32 = 0;
  for (var l: i32 = 0; l < 4; l++) {
    let r: f32 = fr.u_levelReach[l];
    let w_: f32 = select(0.0, (1.0 - smoothstep(0.55 * r, 0.85 * r, off)) * fr.u_levelSeen[l], r > 0.0);
    if (w_ <= 0.0) {
      break;
    }
    let size: f32 = 96.0 * exp2(2.0 * f32(l + 1));
    let tile: vec2i = clamp(vec2i(floor((st * size - 0.5) / 64.0)), vec2i(0), vec2i(i32(size) / 64 - 1));
    let slot: u32 = fetch_u_where(vec3i(tile, l * 6 + face), 0).x;
    if (slot == 0u) {
      continue;
    }
    let s_: i32 = i32(slot) - 1;
    if (w_ * fr.u_fade[s_ >> 2u][s_ & 3] > 0.5) {
      held = l + 1;
    }
  }
  return held;
}
