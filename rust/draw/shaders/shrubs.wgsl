// A world's own bushes' leaves (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md) in the plants' pixels, near, in their pictures and in the
// sun's maps: a spray cut by its kind's own leaf as a tree's is (made/flora `sprayOf`, its numbers `tr.u_leafA` to C), which the plants' had none of.
//! uses: made/blocks, made/flora

fn offSpray_(uv: vec2f) -> bool {
  var q: vec2f;
  return sprayOf(uv, &q) < 0;
}
// (In a sun's map, whose pixels are no measure of a card's.)
fn offSprayShade_(uv: vec2f) -> bool {
  var q: vec2f;
  return sprayOf_shady(uv, &q) < 0;
}
// A point of it: how light it is against its spray's colour, as a tree's (made/flora `paintedFlora`), each leaf a little lighter or darker, paler along its
// midrib and towards its tip; needles' ends paler, their heart dark; under 0: its twig. How much of it has browned (`worn`). How its leaf leans there, along
// its card and across it: folded along its rib, seen near alone, as its veins are (docs/rust-plan/22-how-plants-look, PL3). `k`: its card's own number.
struct Leaf_ { tone: f32, worn: f32, lean: vec2f }
fn sprayLeaf_(uv: vec2f, k: f32) -> Leaf_ {
  var q: vec2f;
  let i: i32 = sprayOf(uv, &q);
  if (i == 20) {
    return Leaf_(-0.55, 0.0, vec2f(0.0));
  }
  let card_: f32 = floor(61.0 * k);
  let own: f32 = h_trees(vec2f(f32(i), 1.7 + card_));
  if (tr.u_leafC.w > 0.5) {
    return Leaf_(0.74 + 0.16 * own + 0.34 * smoothstep(0.55, 1.0, q.x) + 0.14 * q.y, 0.0, vec2f(0.0));
  }
  var l: Leaf_ = Leaf_(0.84 + 0.24 * own + 0.1 * q.x + select(smoothstep(0.03, 0.0, q.y) * 0.14, 0.0, tr.u_leafC.x > 0.5), 0.0, vec2f(0.0));
  // (A few browned: from their tip, or eaten in from their edge.)
  let old_: f32 = h_trees(vec2f(f32(i) + 0.5, 7.9 + card_));
  if (old_ > 0.94) {
    l.worn = smoothstep(0.1, -0.1, 1.25 - 8.0 * (old_ - 0.94) - q.x - 1.4 * q.y + 0.25 * (vn2(vec2f(q.x * 5.0 + 40.0 * old_, uv.y * 9.0)) - 0.5));
  }
  // (Its fold and its veins: none where a leaf is but a few pixels long.)
  let near_: f32 = 1.0 - smoothstep(0.05, 0.12, length(vec2f(dpdx(uv.x), dpdy(uv.x))) / tr.u_leafA.y);
  if (near_ > 0.0 && tr.u_leafC.x < 0.5) {
    let side_: f32 = select(1.0, -1.0, uv.y < 0.0);
    // (Its rib's way on its card: its twig's own at the end, else slanting out, as `sprayOf` lays it.)
    let a: f32 = select(side_ * (0.94 + 0.24 * (h_trees(vec2f(f32(i), 4.1)) - 0.5)), 0.0, i == 18);
    let way_: vec2f = vec2f(cos(a), sin(a));
    var on_: f32 = side_;
    if (i != 18) {
      let gap_: f32 = (0.9 - tr.u_leafA.y) / tr.u_leafA.x;
      let foot_: f32 = 0.1 + gap_ * (floor(0.5 * f32(i)) + 0.4 * f32(i & 1));
      on_ = sign(dot(vec2f(uv.x - foot_, uv.y * tr.u_leafA.w), vec2f(-way_.y, way_.x)));
    }
    l.lean = near_ * 0.34 * on_ * vec2f(-way_.y, way_.x);
    l.tone += near_ * 0.045 * cos(6.2832 * (6.5 * q.x - 4.0 * q.y));
  }
  return l;
}
// Its way out leant so, along its card and across it: the card's own two ways, from how its place and its uv go over the picture.
fn leant_(n: ptr<function, vec3f>, lean: vec2f, uv: vec2f, at: vec3f) {
  let ux: vec2f = dpdx(uv);
  let uy: vec2f = dpdy(uv);
  let turned_: f32 = select(1.0, -1.0, ux.x * uy.y < ux.y * uy.x);
  let along: vec3f = turned_ * (dpdx(at) * uy.y - dpdy(at) * ux.y);
  let across: vec3f = turned_ * (dpdy(at) * ux.x - dpdx(at) * uy.x);
  *n = normalize((*n) + lean.x * along / max(length(along), 1e-9) + lean.y * across / max(length(across), 1e-9));
}
// A crown's leaves by their place in it: those out in the sun a little paler and yellower, those inside deeper and cooler, as they grow; about its colour as it is.
fn sunned_(at: vec3f, foliage: f32) -> vec3f {
  let p: vec3f = (at - tr.u_crown) / tr.u_crownSize;
  let out_: f32 = smoothstep(0.4, 1.05, length(p) + 0.2 * p.y);
  return mix(vec3f(1.0), mix(vec3f(0.86, 0.96, 0.98), vec3f(1.06, 1.01, 0.88), out_), step(0.5, foliage));
}
// What a browned leaf's colour is, as light as its own.
fn worn_(col: vec3f, worn: f32) -> vec3f {
  let light: f32 = dot(col, vec3f(0.3, 0.59, 0.11));
  return mix(col, light * vec3f(1.28, 0.95, 0.5), 0.75 * worn);
}
