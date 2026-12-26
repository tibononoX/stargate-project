//! uses: bound, falls, foot, made/blocks, made/globe, made/strewn, rings

// A stone seated in its ground (docs/plant-maker-plan/23-rocks-painted-better.md, T5; the owner, 2026-12-24: "find a way to make those stones fit better on
// their ground visually, right now they look out of place"): the ground's own colour under it; the ground banked over its foot, up to a ragged line, lit as
// the ground beside it is; how shut in it is just over that line. Its soil and dust on it: foot. What the ground does round it: made/bulges `stonesBy`.

// Its ground at its foot: its colour, as the ground beside it is painted, where that is kept (its soil as its world tells it stood out orange on brown sand),
// else as the ground at one's feet has it there: its soil under its grass, its woods' floor, its soil, its stones, its snow; and what it is made of.
fn groundAt_(cover: i32, south: f32, snow: f32, p: vec2f) -> vec4f {
  let mat_: i32 = select(footMaterial(cover), 5, snow > 0.5);
  let soil_: vec3f = toneAt(cover, south, 2);
  var ground_: vec3f;
  if (mat_ == 0) {
    ground_ = mix(soil_, grassThere(cover, south, p), 0.4);
  } else {
    ground_ = select(select(select(soil_, mix(soil_, fr.u_rock, 0.5), mat_ == 4), fr.u_snow, mat_ == 5), fr.u_floor, mat_ == 2);
  }
  let kept_: vec4f = groundKept_(p);
  return vec4f(mix(ground_, kept_.xyz, kept_.w), f32(mat_));
}

// The earth itself there: what a termites' mound or an uprooted tree's is made of, dug from under what grows. Under grass, that ground's colour is half its grass's
// already: a mound was olive green on orange earth (World 27, 2026-12-25).
fn earthAt_(cover: i32, south: f32, p: vec2f) -> vec3f {
  return mix(groundAt_(cover, south, 0.0, p).xyz, toneAt(cover, south, 2), select(0.25, 0.8, footMaterial(cover) == 0));
}

// By what its ground is made of (made/groundPaint MATERIALS: grass's, earth, litter, rock, scree, snow, sand, humus, gravel, crust, mud): how loose it is,
// so how far it banks up against a stone; how much of its dust lies on one.
const LOOSE_: array<vec2f, 11> = array<vec2f, 11>(vec2f(0.5, 0.1), vec2f(0.6, 0.35), vec2f(0.6, 0.05), vec2f(0.1, 0.1), vec2f(0.3, 0.15), vec2f(1.0, 0.0), vec2f(1.0, 0.8), vec2f(0.6, 0.0), vec2f(0.45, 0.35), vec2f(0.5, 0.7), vec2f(0.6, 0.0));

// The ground banked against a stone `r` m from its middle to its side, at a place of it `over` m over that ground, facing `n`: how much of it is ground there
// (x), how shut in it is by it just over that (y). A thin ragged line, here and there only, higher on its lee side where the ground is loose. Wider, the stone
// looked dipped in cream; as even all round, it was an outline; by which way each side leans, it broke off at every edge.
fn banked_(at: vec3f, n: vec3f, over: f32, r: f32, loose: f32, px: f32) -> vec2f {
  let high_: f32 = clamp(r * (0.02 + 0.06 * loose), 0.006, 0.06);
  let broad_: f32 = noise_things(at.xz * (0.8 / r) + 31.7);
  let fine_: f32 = noise_things(at.xz * (4.5 / r)) + 0.5 * noise_things(at.xz * 27.0) - 0.75;
  let much_: f32 = 2.2 * broad_ + 0.7 * fine_ + 0.3 * loose * dot(n.xz, fr.u_wind.xy) - 0.75;
  let line_: f32 = high_ * max(1.3 * much_, 0.05);
  let soft_: f32 = max(0.45 * high_, px);
  return vec2f((1.0 - smoothstep(line_ - soft_, line_ + soft_, over)) * smoothstep(0.0, 0.3, much_), exp(-max(over - line_, 0.0) / (0.06 * r)));
}

// How a stone `r` m from its middle to its side takes its ground: as high up it as that is loose, a mossy one's soil hardly thrown.
fn stoneFoot_(r: f32, loose: vec2f, px: f32) -> Foot_ {
  return Foot_(clamp(0.24 * r, 0.03, 0.3) * (0.5 + 0.7 * loose.x), loose.y, smoothstep(0.1, 0.4, loose.y), px);
}

// How a bank of the ground faces, on a stone that faces `n` on ground that faces `g`: as the ground at its foot, steeper as it climbs.
fn bankWay_(n: vec3f, g: vec3f, over: f32, r: f32) -> vec3f {
  return normalize(g + 0.35 * clamp(over / (0.25 * r), 0.0, 1.0) * vec3f(n.x, 0.0, n.z));
}

// The ground's colour lit there as the ground beside it is (made/near_kept: its light by how it faces its star, its sky's, the sunlit ground's back).
fn bankLit_(c: vec3f, n: vec3f, open_: f32) -> vec3f {
  let falls_: Falls_ = fallsHere_();
  let facing: f32 = dot(n, falls_.to);
  let lit: f32 = 0.75 * (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.18) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.5));
  let own: vec3f = reflects(c);
  return own * plainLit_(falls_, 1.0, lit, open_, own * levelLit_(falls_), n.y);
}
