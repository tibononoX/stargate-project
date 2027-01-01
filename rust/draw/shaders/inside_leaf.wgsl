//! uses: bark, bound, made/blocks, made/flora, shrubs, stones/looked

// The inside of a leaf seen from near (docs/rust-plan/22-how-plants-look/13): one of five pictures painted as its world is made (stones/looks/leaf), its rib along the
// picture's middle, its edges on its two sides, two of its widths long; each leaf a run of it from a place of its own. It gives how much lighter a place is than its leaf,
// about the picture's own mean, so that the whole is as light as without it, and how its skin climbs. Gone where a leaf is but a few pixels wide.
const LEAVES_: i32 = BARKS_ + 5;
const LADDER_: i32 = 0;
const PLEATED_: i32 = 1;
const LEATHERY_: i32 = 2;
const RIBBED_: i32 = 3;
const CRINKLED_: i32 = 4;

// At `st` of a picture (along it, and across from one edge to the other), `dx` and `dy` how that goes over the view: its tone and its height about their means, how it climbs along
// and across, as its slopes are on the leaf.
fn insideAt_(which: i32, st: vec2f, dx: vec2f, dy: vec2f) -> vec4f {
  let near_: f32 = 1.0 - smoothstep(0.05, 0.14, max(length(dx * vec2f(2.0, 1.0)), length(dy * vec2f(2.0, 1.0))));
  if (near_ <= 0.0) {
    return vec4f(0.0);
  }
  let layer: f32 = f32(LEAVES_ + which);
  let t: vec4f = lookBy_u_looks(vec3f(st, layer), dx, dy);
  // (Not painted yet: plain.)
  if (t.z + t.w <= 0.0) {
    return vec4f(0.0);
  }
  return near_ * vec4f(t.xy - look_u_looks(vec3f(0.5, 0.5, layer), 9.0).xy, (t.zw - 0.5) * vec2f(1.0, 2.0));
}
// What a leaf's colour is times there: a vein paler and a little yellower, the blade between deeper.
fn insideTone_(t: vec4f) -> vec3f {
  return 1.0 + 1.25 * t.x * vec3f(1.2, 1.0, 0.55) + 0.35 * t.y;
}
// How steep a picture's slopes are laid, over what it was painted at (a leaf is thin, its veins stand out more than a stone's grain).
const STEEP_: f32 = 2.2;

// Which one a spray's leaves wear, by its species' leaf: waxed, toothed, or its shape's own number.
fn sprayWears_() -> i32 {
  if (tr.u_shares[v_h].y > 0.2) {
    return LEATHERY_;
  }
  let own: f32 = fract(43.7 * tr.u_leafA.z + 17.3 * tr.u_leafC.y + 5.1 * tr.u_leafB.y + 0.61 * tr.u_leafA.y);
  if (tr.u_leafB.z > 0.02 && own < 0.4) {
    return CRINKLED_;
  }
  return select(PLEATED_, LADDER_, own < 0.65);
}
// A spray's leaf (shrubs `sprayLeaf_`) with its inside. `hold`: how much of its slopes, its plant's own.
fn sprayInside_(l: ptr<function, Leaf_>, uv: vec2f, k: f32, hold: f32) -> vec3f {
  let i: i32 = (*l).which;
  if (i < 0 || i == 20 || tr.u_leafC.w > 0.5) {
    return vec3f(1.0);
  }
  let x: f32 = ((*l).q.x - tr.u_leafC.z) / (1.0 - tr.u_leafC.z);
  if (x <= 0.0) {
    return vec3f(1.0);
  }
  // (Its rib's way on its card, and how long it is, as `sprayOf` lays it.)
  let side_: f32 = select(1.0, -1.0, uv.y < 0.0);
  let a: f32 = select(side_ * (0.94 + 0.24 * (h_trees(vec2f(f32(i), 4.1)) - 0.5)), 0.0, i == 18);
  let way: vec2f = vec2f(cos(a), sin(a));
  let over: vec2f = vec2f(-way.y, way.x);
  let long_: f32 = tr.u_leafA.y * select(0.84 + 0.3 * h_trees(vec2f(f32(i), 9.3)), 1.0, i == 18);
  let foot: f32 = select(0.1 + (0.9 - tr.u_leafA.y) / tr.u_leafA.x * (floor(0.5 * f32(i)) + 0.4 * f32(i & 1)), 1.0 - tr.u_leafA.y, i == 18);
  let on: f32 = select(1.0, -1.0, dot(vec2f(uv.x - foot, uv.y * tr.u_leafA.w), over) < 0.0);
  let wide: vec2f = vec2f(1.0, tr.u_leafA.w);
  let px: vec2f = vec2f(dot(dpdx(uv) * wide, way), dot(dpdx(uv) * wide, over)) / long_;
  let py: vec2f = vec2f(dot(dpdy(uv) * wide, way), dot(dpdy(uv) * wide, over)) / long_;
  let own: f32 = h_trees(vec2f(f32(i) + 0.25, 3.1 + floor(61.0 * k)));
  var t: vec4f;
  if (tr.u_leafC.x > 0.5) {
    // (Cut into leaflets: each its own, its rib slanting out from the stalk.)
    let n: f32 = tr.u_leafC.x;
    let st: vec2f = vec2f(own + 0.62 * n * (*l).q.y, n * (x - 0.55 * (*l).q.y));
    let by: vec2f = vec2f(1.0 / (1.0 - tr.u_leafC.z), -0.55 * on);
    t = insideAt_(PLEATED_, st, vec2f(0.62 * n * on * px.y, n * dot(px, by)), vec2f(0.62 * n * on * py.y, n * dot(py, by)));
    (*l).lean -= STEEP_ * hold * (t.z * normalize(0.55 * way + on * over) + t.w * way);
  } else {
    // (Narrower to its ends, its veins drawn in with its outline by half.)
    let out: f32 = tr.u_leafA.z * mix(0.45, 1.0, pow(max(sin(3.1416 * pow(x, tr.u_leafC.y)), 0.0), 0.72));
    let each: vec2f = vec2f(0.25 / tr.u_leafA.z, 0.5 / out);
    t = insideAt_(sprayWears_(), vec2f(own + each.x * (*l).q.x, 0.5 + on * min(each.y * (*l).q.y, 0.5)), each * px, each * py);
    (*l).lean -= STEEP_ * hold * (t.z * way + t.w * over);
  }
  // (Worn between its veins first.)
  (*l).worn = clamp((*l).worn * (1.0 - 2.2 * t.x), 0.0, 1.0);
  return insideTone_(t);
}
// What is one leaf to its card, or a card's own strips: laid over it, `tiles` pictures along, leant by it. What its colour is times there.
fn cardInside_(which: i32, n: ptr<function, vec3f>, uv: vec2f, at: vec3f, tiles: f32) -> vec3f {
  let by: vec2f = vec2f(tiles, 0.5);
  let t: vec4f = insideAt_(which, uv * by + vec2f(0.0, 0.5), dpdx(uv) * by, dpdy(uv) * by);
  leant_(n, -STEEP_ * t.zw, uv, at);
  // (So large a leaf shows its picture magnified: its veins quieter, or they were painted stripes.)
  return insideTone_(0.6 * t);
}
// The same of a leaflet, `strip` counting them along their card, each from the card's rib out.
fn stripInside_(which: i32, n: ptr<function, vec3f>, uv: vec2f, at: vec3f, strip: f32) -> vec3f {
  let side: f32 = select(1.0, -1.0, uv.y < 0.0);
  let st: vec2f = vec2f(0.37 * floor(strip) + 1.3 * abs(uv.y), strip);
  let t: vec4f = insideAt_(which, st, vec2f(1.3 * side * dpdx(uv.y), dpdx(strip)), vec2f(1.3 * side * dpdy(uv.y), dpdy(strip)));
  leant_(n, -STEEP_ * vec2f(t.w, side * t.z), uv, at);
  return insideTone_(t);
}
