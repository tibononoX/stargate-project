//! uses: made/blocks

// The trees drawn by their corners: each tree of the pool's own numbers (its box, its leaf's and its bark's, its colours, its year now), in a list; the one
// being drawn told by its place in it, which every tree standing carries.
@group(3) @binding(20) var<storage, read> treesOf: array<Tree>;
var<private> tr: Tree;
// (Which of a tree's two passes a program is, `isEarly_`: its depth alone first, then lit where it is the nearest; told by its pass's own text.)

// A corner as it is kept (forms::mesh::packed): its place over its tree's box and its own number, its normal and its material, its colour, its place on its
// card; then the tree standing: its foot and its size; its turn, its light, its share of the dither; whether it lies, its half of the planet, its ground's
// slope; which of the pool it is.
struct Corner {
  @location(0) p_at: vec4f,
  @location(1) p_normal: vec4f,
  @location(2) p_colour: vec4f,
  @location(3) p_uv: vec2f,
  @location(4) a_place: vec4f,
  @location(5) a_how: vec4f,
  @location(6) a_how2: vec4f,
  @location(7) which: u32,
  @location(9) bend: vec4f,
}
struct Leafed {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_local: vec3f,
  @location(1) v_normal: vec3f,
  @location(2) v_colour: vec3f,
  @location(3) @interpolate(flat) v_mat: i32,
  @location(4) v_uv: vec2f,
  @location(5) @interpolate(flat) v_how: vec4f,
  @location(6) v_at: vec3f,
  @location(7) @interpolate(flat) v_k: f32,
  @location(8) @interpolate(flat) v_h: i32,
  @location(9) v_air: vec4f,
  @location(10) v_shine: vec4f,
  @location(11) @interpolate(flat) which: u32,
  // (How fast it goes along the wind, m/s: sway.wgsl.)
  @location(12) v_swift: f32,
  // (How high over the ground, m, and how high that climbs it: foot.wgsl; how much snow lies on it: snowed.wgsl.)
  @location(13) v_foot: vec3f,
}
// (That, as its pixels have it.)
var<private> v_foot: vec3f;

// A point of a tree as it grew bent (docs/seeded-trees-plan/10, the Rust game's own; draw::trees `BEND`): `foot` where it stands, `b` its tip's
// offset along x and z over its height, the way its wind blows to (whole degrees) and how much its windward side is shorn (under 1) as one number,
// its height. It leans from its foot, curving more toward its top (its offset as 0.35 u + 0.65 u² of the tip's, u its height's share there), a
// little lower as it leans; its side to the wind drawn in toward its trunk, the higher the more. Upright where it has none.
fn bent_(at: vec3f, foot: vec3f, b: vec4f) -> vec3f {
  if (b.w <= 0.0) {
    return at;
  }
  var p: vec3f = at - foot;
  let u: f32 = clamp(p.y / b.w, 0.0, 1.3);
  let shorn: f32 = fract(b.z);
  if (shorn > 0.0) {
    let a: f32 = radians(floor(b.z));
    let lee: vec2f = vec2f(cos(a), sin(a));
    // (Its windward side, against its wind, drawn in.)
    let windward: f32 = max(0.0, dot(p.xz, -lee));
    let k: f32 = windward * shorn * smoothstep(0.15, 0.6, u);
    p = vec3f(p.x + lee.x * k, p.y, p.z + lee.y * k);
  }
  let off: vec2f = b.xy * b.w * (0.35 * u + 0.65 * u * u);
  return foot + vec3f(p.x + off.x, p.y / sqrt(1.0 + dot(b.xy, b.xy)), p.z + off.y);
}
