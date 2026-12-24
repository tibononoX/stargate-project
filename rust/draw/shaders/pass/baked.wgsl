//! uses: bound, craters, fromHigh, made/blocks, made/cover, made/fire, made/globe, gullies, made/inputs, made/pieces, made/rivers, made/sky, relief, world

// The land baked for afar (draw/src/afar.rs; world/src/pieces/afar.rs, 9b y): a page of a square of the map's levels, `PAGE_` points a side, each point
// the mean of `reads` x `reads` places of the land itself (rust-plan/13, step 3): a page is one of the land's own pieces (its frame this page's: `u_middle`,
// `u_along`), each place read by the pieces' own rule (`landAt`), as the near land stands: its coasts, its lakes, its salt, its rivers as wide as they are; its
// colours those the far land is drawn with (globe's `groundAt`), each as a pixel as wide as they are apart sees it, its slope theirs. Before, its heights were
// the far rules' own (`reliefAt`, `overAt`), which have none of these: its coasts were frayed where the near land's are smooth, its rivers and its salt lost.
// Under its sea the depths are the far rules' still, as the near land's own pixels have them. What it keeps: farPages.wgsl `Page_`, each the mean of what its
// reads have, as much of the light they give back (not of their colours as told). Where it is (`dr.u_see`): its place, then its reads each way, the
// map's level it is read from.
const PAGE_: f32 = 128.0;

struct Baked {
  @location(0) lies: vec4f,
  @location(1) stands: vec4f,
  @location(2) woods: vec4f,
}

// How much of a pixel `px` wide a river of landAt's (`lastRivers`: one of its two, `lie` where its other thread lies) covers with its water, and with its bare bed.
fn riverCovers_(one: u32, lie: f32, px: f32) -> vec2f {
  if (((one >> 17u) & 7u) == 0u && ((one >> 11u) & 63u) == 0u) {
    return vec2f(0.0);
  }
  let W: f32 = 0.25 * exp(f32((one >> 11u) & 63u) * 0.13808753568587606);
  let off: f32 = sinh((f32(one & 2047u) - 1024.0) * 0.008785138647396846) * W;
  let threads: f32 = (f32((one >> 20u) & 7u) - 3.0) / 3.0;
  let look: vec3f = riverLook(off, px, W, threads, vec2f(f32((one >> 23u) & 127u) / 63.0 - 1.0, lie), bankOf(W), 1.0);
  return clamp(look.yz, vec2f(0.0), vec2f(1.0));
}

// A world without water's high ground and its old seas' beds are told by its ground under its craters, as the near land's are; its fresh craters bright, an
// airless one's: pass_colour.wgsl. (Left out, every deep crater was a dried sea from afar, pale or dark, and none from near.)
fn cratersNear_(d: vec3f, h: f32, mapped: f32, px: f32) {
  craterUnder_ = 0.0;
  craterFresh_ = 0.0;
  if (isDry() <= 0.5 || world_.craterRule_.x <= 0.0) {
    return;
  }
  let away: f32 = smoothstep(20.0, 50.0, world_.R_ * angleOf(length(d.xz), d.y));
  if (craterNear(h - fr.u_land.x)) {
    craterUnder_ = cratersOf2(v_q, d, mapped, px, px, 3, false).x * away;
  }
  if (world_.craterRule_.y < 1e-3) {
    craterFresh_ = craterFresh(v_q, d, mapped, px) * away;
  }
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> Baked {
  let n: i32 = i32(dr.u_see[1].x);
  let nf: f32 = f32(n);
  let level: i32 = i32(dr.u_see[1].y);
  let p: vec2f = floor(at.xy);
  // (Its reads on its piece's grid of 32 squares a side; how far apart they are there, m: as the cube has them here.)
  let each_: f32 = 32.0 / PAGE_ / nf;
  let from_: vec2f = 32.0 / PAGE_ * p + 0.5 * each_;
  let px: f32 = length(stepTo(stepOf(from_ + vec2f(each_, 0.0))) - stepTo(stepOf(from_)));
  mapWide_ = px;
  // (So wide a stretch of it tells how steep it is, in its piece's squares: the finest pages', some 1 km on a world of 7,600, at every level, or a gorge's
  // walls and a crater's rim go from one level to the next.)
  let over: f32 = world_.R_ * 2.0 / (384.0 * 32.0) / fr.u_spacing.x;
  var sides: vec4f;
  var up: f32 = 1.0;
  var leans: vec3f = vec3f(0.0);
  var out: Baked;
  // (Its trees' own colours worked out by the way, its covers as the ground's: farPages.wgsl `farCrowns`.)
  bakes_ = true;
  // (One loop, so that the land's rule is compiled once.)
  for (var k: i32 = -4; k < n * n + fr.u_zero; k++) {
    // First how steep the land is there, over one square of its piece's mesh (four of its points): what is rock or soil goes by its mesh's slopes, as the
    // near land's does. (Read finer, a page showed bare rock in strokes over hills where the land seen from 40 km has hardly any.) Then each of its reads.
    let side: bool = k < 0;
    let ab: vec2f = select(from_ + each_ * vec2f(f32(k % n), f32(k / n)), 32.0 / PAGE_ * (p + 0.5) + over * (f32(k & 1) - 0.5) * select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), k < -2), side);
    let x: vec3f = stepOf(ab);
    let d: vec3f = normalize(fr.u_middle + x);
    let stands: f32 = landAt(d, x, ab, select(px, over * fr.u_spacing.x, side), level, 0.0);
    if (side) {
      sides[k + 4] = stands;
      if (k == -1) {
        let slope: vec2f = (sides.yw - sides.xz) / (over * fr.u_spacing.x);
        up = inverseSqrt(1.0 + dot(slope, slope));
        leans = -up * (slope.x * normalize(fr.u_along) + slope.y * normalize(fr.u_across));
      }
      continue;
    }
    // How the land stands there; the water that lies there: how deep (a lake's), its salt, its rivers' share; its gravel, under 0 where its sea lies.
    var h: f32 = stands + level_();
    let a: vec2f = riverCovers_(lastRivers.x, f32((lastRivers.y >> 23u) & 127u) / 63.0 - 1.0, px);
    let b: vec2f = riverCovers_(lastRivers.y & 0x7fffffu, 0.0, px);
    // (A river as wide as some three reads is its bed's own water, as its pieces hold it; else as much of the pixel as it covers.)
    let bed: bool = lastWater.x > 0.0 && lastWater.y > 0.0118;
    let deep: f32 = select(lastWater.x, -60.0, bed);
    let river: f32 = select(max(a.x, b.x), 1.0, bed && max(a.x, b.x) > 0.5);
    // (What a glacier's ice tells there is how far across it, no salt: half of each was painted a salt lake's white.)
    let brine: f32 = select(lastWater.z, 0.0, lastWater.x < -60.0);
    glacierRead_ = clamp(0.5 + glacierInside_, 0.0, 1.0);
    let gravel: f32 = select(max(max(0.0, mapGravel_), max(a.y, b.y)), -1.0, seaHere_ && h <= fr.u_land.x + 0.5);
    // (From its piece's middle, where its noises are read from.)
    v_way = d;
    v_q = stepTo(x);
    gullyUp_ = d;
    // (Its map read again, for its climate and its ponds; what fire laid there.)
    var w: vec4f;
    var m: vec4f = mapAt(d, &w);
    landHigh_ = h;
    cratersNear_(d, h, m.x, px);
    // (Its climate moved by where it lies, a valley's floor or a ridge, and by how sunny its slope is, as the near land's covers have it: cover.ts shiftedBy.)
    let pole: vec3f = poleOf();
    let lat: f32 = dot(pole, d);
    let north: f32 = northBy(lat);
    let sunny: f32 = -sign(north) * smoothstep(0.05, 0.3, abs(north)) * dot(leans, pole - lat * d) / max(1e-3, sqrt(1.0 - lat * lat));
    let moved: vec2f = shiftedBy(0.0, m.z, lastShape.x, lastShape.y, lastShape.z, sunny);
    m = vec4f(m.x, m.y + moved.x, moved.y, m.w);
    if (gravel < 0.0) {
      // (Its sea: as deep as the far rules have it, which the near land's own pixels are drawn by.)
      h = reliefAt(v_q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px) + overAt(d, vec2f(0.0), m, px);
      landHigh_ = h;
    } else {
      // (Its land: a lake as deep as it is there, its surface told so that the map's own depth is that; none, and no sea either where the land stands over it.)
      let salt: f32 = select(brine, smoothstep(0.18, 0.48, brine), brine > 0.0);
      if (deep > 0.0) {
        w.x = m.x + deep;
        if (abs(w.x) < 3.5) {
          m.x += 3.5 - w.x;
          landHigh_ += 3.5 - w.x;
          w.x = 3.5;
        }
        h = w.x + fr.u_land.x - deep;
      } else if (abs(w.x) > 0.5) {
        w.x = -30000.0;
      }
      w = vec4f(w.x, river, salt, gravel);
      if (burns()) {
        fireAt(v_q, px);
      }
    }
    // (Seen from straight above, as the star map's ground is.)
    crownUp_ = 1.0;
    grazes_ = 1.0;
    let g: vec4f = groundAt(d, v_q, h, vec3f(sqrt(max(0.0, 1.0 - up * up)), up, 0.0), px, 0.0, m, w);
    let back: vec3f = reflects(g.xyz * (1.0 + 0.5 * craterFresh_));
    out.lies += vec4f(back * (1.0 - canopyFar_), g.w);
    out.stands += vec4f(back, 1.0) * canopyFar_;
    out.woods += vec4f(vec2f(woodsFar_, firs_) * canopyFar_, floor_ * (1.0 - canopyFar_), 0.0);
  }
  let each: f32 = 1.0 / (nf * nf);
  return Baked(out.lies * each, out.stands * each, out.woods * each);
}
