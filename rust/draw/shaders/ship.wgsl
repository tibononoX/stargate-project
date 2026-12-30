// The puddle jumper (forms::jumper, draw/src/ship.rs): what one draw of it is told, the windshield's signs, how open the places by it are (nooks.wgsl), its own picture of the sun's depth.
@group(3) @binding(101) var<uniform> shp: Ship;
@group(3) @binding(102) var u_glyphs: texture_2d<f32>;
@group(3) @binding(103) var u_nooks: texture_3d<f32>;
@group(3) @binding(104) var u_sunDeep: texture_depth_2d;
fn look_u_glyphs(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_glyphs, held, p, lod); }
// (Its sun picture is drawn as today's depth is kept, from 0 to 1, its rows from the top as the card's are: read where today's reads it.)
fn shade_u_sunDeep(q: vec3f) -> f32 { return textureSampleCompareLevel(u_sunDeep, shaded, vec2f(q.x, 1.0 - q.y), q.z); }
// A light of its own of that colour as night vision leaves it (the owner, 2026-12-29: "only the bright, whiter ones"): what is white goes low, a red, a gold or an amber stays. `u_groups`' last: how much is taken.
fn whiteOf_(c: vec3f, from_: f32, to: f32) -> f32 { return smoothstep(from_, to, min(c.x, min(c.y, c.z)) / max(max(c.x, max(c.y, c.z)), 1e-6)); }
fn dimmed_(c: vec3f) -> vec3f { return c * (1.0 - whiteOf_(c, 0.42, 0.60) * shp.u_groups[1].w); }
// The same of a face or a strip that glows itself, looked right into: many times as bright as what it lights. What is white of it as good as out; what is coloured down with it to a third, or the eye,
// opened by the dark round it, has a red strip pink. (White, some ten thousand times down, and a cream too, as the jumper's console is: at a three hundredth it still glared, to an eye fifty times as open as by day.)
fn glowsLow_(c: vec3f) -> vec3f { return c * pow(1.0 - whiteOf_(c, 0.30, 0.46) * shp.u_groups[1].w, 3.6) * (1.0 - 0.7 * shp.u_groups[1].w); }
struct ShipCorner {
  @location(0) a_at: vec3f,
  @location(1) a_normal: vec3f,
  @location(2) a_colour: vec3f,
  @location(3) a_local: vec4f,
  @location(4) a_how: vec3f,
}
struct ShipSeen {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_normal: vec3f,
  @location(1) v_colour: vec3f,
  @location(2) v_at: vec3f,
  @location(3) v_hull: vec3f,
  @location(4) v_world: vec3f,
  @location(5) v_local: vec4f,
  @location(6) @interpolate(flat) v_how: vec3f,
  @location(7) v_chart: vec3f,
  @location(8) v_air: vec4f,
  @location(9) v_shine: vec4f,
}
fn shipCorner(c: ShipCorner) {
  a_at = c.a_at;
  a_normal = c.a_normal;
  a_colour = c.a_colour;
  a_local = c.a_local;
  a_how = c.a_how;
  main_();
}
