// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/leaves, made/blocks, made/cover, made/ground, made/inputs, wood_ends

var<private> v_k: vec3f;

// Its own place's climate (docs/LAND_UP_CLOSE_PLAN.md phase 1: no country of the gate's): its warmth at the sea's level and its rain, its patch's
// (terrainGlsl.ts pass 0), its seasons' swing and its rain's season, its first level's: its summer so high (m over the gate's ground), what grows by it
// (land.ts woodedAt, the trees: their climate the same, globe.ts climateAt).
// Where it lies (terrainGlsl.ts pass 0): a valley's floor, a ridge, a closed hollow's depth, m (to 64).
// Its climate's year and the way north (TERRAIN_VS, at its vertices: read aside as the trees' is, globe.ts climateAt). (B: G's, glLandOnce.ts.)
var<private> own_: vec4f;

var<private> k_: vec3f;

var<private> crownNorth_: f32 = 1.0;

// The eye's height over the level there (its sine); how many firs among its trees; its crowns' colour; how much of what is painted there is crowns.
var<private> crownUp_: f32 = 0.0;

var<private> firs_: f32 = 0.0;

var<private> crown_: vec3f = vec3f(0.0);

var<private> canopy_: f32 = 0.0;

// How much of the place is wooded covers' (none: its crowns have no colour); its crowns' light.
var<private> crownedBy_: f32 = 0.0;

var<private> crownLit_: vec3f = vec3f(0.0);

fn edge(v: f32, w: f32) -> f32 {
  let e: f32 = max(fwidth(v), w);
  return smoothstep(-e, e, v);
}

// How steeply a way goes up over ground whose own way up is n (its tangent).
fn steepOn(n: vec3f, to: vec3f) -> f32 {
  let s: f32 = clamp(dot(n, to), 0.0, 0.999);
  return s / sqrt(1.0 - s * s);
}

// A wood's crowns together, seen that way (to the eye), the sun that way: how much of what is seen of them it reaches.
fn crownsLit(n: vec3f, thick: f32, eye: vec3f, sun: vec3f) -> f32 {
  let k: f32 = 1.0 / max(thick, 0.02);
  let up: f32 = steepOn(n, eye);
  let above: f32 = 1.0 - exp(-k * steepOn(n, sun) * length(vec2f(2.1, 1.15 / max(0.02, k * up))));
  // (Seen along the woods, as its trees drawn by groups are lit, which it goes on from: at a low sun it was twice as light as they are, 2026-12-28.)
  return mix(woodLit_(steepOn(n, sun), thick), above, smoothstep(0.1, 0.6, up));
}

fn crownTone(g: i32) -> vec4f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  return mix(fr.u_crowns[g + i], fr.u_crowns[g + i + 1], x - f32(i));
}

fn coverCrown(cover: i32, g: i32) -> vec3f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  let n: i32 = (cover * 2 + g) * 4 + i;
  let s: i32 = n + 80;
  return mix(mix(fr.u_coverCrowns[s].xyz, fr.u_coverCrowns[s + 1].xyz, x - f32(i)), mix(fr.u_coverCrowns[n].xyz, fr.u_coverCrowns[n + 1].xyz, x - f32(i)), crownNorth_);
}

fn coverBloom(cover: i32) -> vec4f {
  return mix(fr.u_coverBlooms[cover + 10], fr.u_coverBlooms[cover], crownNorth_);
}

fn crownWay(g: i32) -> vec2f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  return mix(fr.u_crownWays[g + i].xy, fr.u_crownWays[g + i + 1].xy, x - f32(i));
}

// Two colours side by side, too small to tell apart (k: the second's share): their light's mean, not their screen's numbers', darker by far where one is dark.
fn among(a: vec3f, b: vec3f, k: f32) -> vec3f {
  return sqrt(mix(a * a, b * b, k));
}

// Its crowns' colour: as many firs as its woods have there (firs: cover.ts firShare; the taiga's TAIGA_FIRS), stand by stand (groves: the noise there; three
// trees in four their stand's kind, treePlaces.ts ONE_KIND), lost into their share as a pixel grows too big to see them (fine 1 to 0); none in the jungle
// and the savanna (treePlaces.ts kindOf).
fn firsBy(share: f32, groves: f32, fine: f32) -> f32 {
  let stood: f32 = 1.0 - smoothstep(share - 0.02, share + 0.02, smoothstep(0.03, 0.97, groves));
  return mix(share, 0.32000000000000006 * stood + 0.6799999999999999 * share, fine);
}

// Each wooded cover its own trees (CROWN_SHARES, coverCrowns), in their own colours now, its flowers over them.
// How much there is of a cover that has crowns, by their order in their tables; past them, of those that have the broad woods' (cover.ts).
fn crownShare(k: i32) -> f32 {
  switch (k) {
    case 0: { return cw3_; }
    case 1: { return cw4_; }
    case 2: { return cw7_; }
    case 3: { return cw8_; }
    case 4: { return cw20_; }
    case 5: { return cw21_; }
    case 6: { return cw22_; }
    case 7: { return cw23_; }
    case 8: { return cw25_; }
    case 9: { return cw29_; }
    default: { return cw16_ + cw24_ + cw26_ + cw27_ + cw31_; }
  }
}
fn crownsHere(firs: f32, groves: f32, fine: f32) -> vec3f {
  var tree: vec3f = vec3f(0.0);
  var bloom: vec3f = vec3f(0.0);
  var all_: f32 = 0.0;
  var fir: f32 = 0.0;
  var blooms: f32 = 0.0;
  // (One cover after another of those there are, a bit each: one or two at nearly every place.)
  var left: u32 = select(0u, 1u, cw3_ > 0.0) | select(0u, 2u, cw4_ > 0.0) | select(0u, 4u, cw7_ > 0.0) | select(0u, 8u, cw8_ > 0.0) | select(0u, 16u, cw20_ > 0.0)
    | select(0u, 32u, cw21_ > 0.0) | select(0u, 64u, cw22_ > 0.0) | select(0u, 128u, cw23_ > 0.0) | select(0u, 256u, cw25_ > 0.0) | select(0u, 512u, cw29_ > 0.0)
    | select(0u, 1024u, cw16_ + cw24_ + cw26_ + cw27_ + cw31_ > 0.0);
  while (left != 0u) {
    let k: i32 = i32(firstTrailingBit(left));
    left &= left - 1u;
    let w: f32 = crownShare(k);
    let cover: i32 = select(k, 1, k == 10);
    let s: f32 = select(firsBy(select(clamp(firs, 0.04, 0.96), 0.9, cover == 0), groves, fine), fr.u_coverFirs[cover].x, cover > 1);
    let b_: vec3f = coverCrown(cover, 0);
    let c_: vec3f = coverCrown(cover, 1);
    tree += w * ((1.0 - s) * b_ * b_ + s * c_ * c_);
    fir += w * s;
    all_ += w;
    if (k < 10) {
      let b: vec4f = coverBloom(cover);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  crownedBy_ = all_;
  all_ = max(all_, 1e-4);
  firs_ = fir / all_;
  // (Their light's mean, as among's: summed as their squares.)
  crown_ = tree / all_;
  crown_ = sqrt(mix(crown_, bloom / max(blooms, 1e-4), blooms / all_));
  return crown_;
}

// Their light, over their colour: as a far tree is lit (forest.ts dotFs), by its crown's mean face to the eye (way: from the eye there), as
// the ground there has its axes.
fn crownLight(l: Falls_, way: vec3f, open_: f32) -> vec3f {
  let sun: vec3f = l.to;
  let ao: f32 = mix(crownTone(4).w, crownTone(0).w, firs_);
  let n: vec2f = mix(crownWay(4), crownWay(0), firs_);
  let flat_: f32 = sqrt(max(1e-4, 1.0 - crownUp_ * crownUp_));
  let to: f32 = -dot(way, sun);
  let facing: f32 = n.x * (sun.y - crownUp_ * to) / flat_ + n.y * to;
  // (Their faces round, not one flat: some turned more to the sun than the whole, some less.)
  let d: f32 = (litFacing(0.8 * facing - 0.4, 1.0) + litFacing(0.8 * facing, 1.0) + litFacing(0.8 * facing + 0.4, 1.0)) / 3.0;
  return litLight(l, crown_, d, n.x * flat_ + n.y * crownUp_, 1.0, ao, max(-to, 0.0), open_) / max(crown_, vec3f(0.02));
}

fn woodGaps(full: f32, up: f32, hides: f32) -> f32 {
  return pow(1.0 - hides * min(full, 1.0), 1.0 / max(up, 0.08));
}

fn crownsShown(full: f32, up: f32, off: f32) -> f32 {
  let gone: f32 = select(1.0, woodEnds_(off, fr.u_treesTo), fr.u_treesTo > 0.0);
  let all_: f32 = woodGaps(full, up, 0.95);
  var t1_: f32;
  if (gone >= 1.0) {
    t1_ = all_;
  } else {
    t1_ = all_ / mix(woodGaps(full, up, 0.30), 1.0, gone);
  }
  return 1.0 - t1_;
}

// What wet ground gives back of what is over it (docs/render-tricks/15-reflections.md): where crowns close over it by `shut`, their own colour in the light they
// have, and of the sky (`sky`) no more than their gaps let through that way; in the open, the sky alone. As rough as wet ground is, no lower than some
// 20 degrees up: far off it mirrors higher than still water does. (The owner, 2026-12-25: it "ignores completely the trees".)
// n: its finest slope; look: to the eye; open_: how much of the light no hill keeps from it.
fn woodsMirrored_(l: Falls_, shut: f32, n: vec3f, look: vec3f, sky: vec3f, open_: f32) -> vec3f {
  if (shut <= 0.0) { return sky; }
  let to: vec3f = reflect(-look, n);
  return mix(crownsBeside_(l, shut, to, open_), sky, woodGaps(shut, max(to.y, 0.35), 0.95));
}
// The crowns of the wood the eye is in, or was in last, as they are seen from beside the way `to`, closed by `shut`: as light.
fn crownsBeside_(l: Falls_, shut: f32, to: vec3f, open_: f32) -> vec3f {
  crownUp_ = 0.0;
  crown_ = fr.u_beside.xyz;
  firs_ = fr.u_beside.w;
  // (Those crowns stand higher than the floor, in less of their own shade.)
  let over_: f32 = 0.6 * shut;
  let sunlit: f32 = open_ * woodGaps(over_, l.to.y, 0.30);
  return reflects(crown_) * crownLight(groundHere_(underCrowns_(l, over_, open_)), to, sunlit);
}

fn floorShare(wood: f32, soil: f32) -> f32 {
  return smoothstep(0.15, 0.6, wood) * (1.0 - (1.0 - soil) * smoothstep(0.3, 0.55, 0.9 * (1.0 - 0.8 * wood)));
}

// How much of its light a wood shuts out where the tide comes in under it: a mangrove is a fringe 1.8 m high up the shore, open water beside it, and light comes in under it from the
// side. Shut in as the heart of a forest is, its mud was a black band along the whole shore (ticket 229). Its trees' own shadows fall on it as they are.
fn tideOpen_() -> f32 {
  return 1.0 - 0.8 * cw27_;
}

fn shadeOnFloor(full: f32, sun: f32) -> f32 {
  return floor_ * (1.0 - woodGaps(full, sun, 0.30));
}
