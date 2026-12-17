//! uses: made/blocks

// In the place of the card's pictures (draw/shaders/bound.wgsl), lists: what the processor reads the planet's map by.
struct Map_ { size: i32, side: i32, whereSide: i32, slots: i32 }
@group(1) @binding(0) var<uniform> map_: Map_;
// Four numbers a cell, its faces one after another: its cells, its water, its climate; its tiles one after another, `side` by `side`; which tile each place has.
@group(1) @binding(1) var<storage, read> mapCells: array<vec4f>;
@group(1) @binding(2) var<storage, read> mapWater: array<vec4f>;
@group(1) @binding(3) var<storage, read> mapClimate: array<vec4f>;
@group(1) @binding(4) var<storage, read> tiles: array<vec4f>;
@group(1) @binding(5) var<storage, read> whereTiles: array<u32>;

// A cube's face and where on it a way goes.
fn onCube(d: vec3f) -> vec3f {
  let a: vec3f = abs(d);
  var face: f32 = 0.0;
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    face = select(1.0, 0.0, d.x > 0.0);
    st = vec2f(select(d.z, -d.z, d.x > 0.0), -d.y) / a.x;
  } else if (a.y >= a.z) {
    face = select(3.0, 2.0, d.y > 0.0);
    st = vec2f(d.x, select(-d.z, d.z, d.y > 0.0)) / a.y;
  } else {
    face = select(5.0, 4.0, d.z > 0.0);
    st = vec2f(select(-d.x, d.x, d.z > 0.0), -d.y) / a.z;
  }
  return vec3f(0.5 * st + 0.5, face);
}
fn cubeWay(face: i32, a: f32, b: f32) -> vec3f {
  let one: vec3f = select(select(vec3f(a, 1.0, b), vec3f(-1.0, -b, a), face == 1), vec3f(1.0, -b, -a), face == 0);
  let two: vec3f = select(select(vec3f(-a, -b, -1.0), vec3f(a, -b, 1.0), face == 4), vec3f(a, -1.0, -b), face == 3);
  return select(two, one, face < 3);
}
// A cell's number, the next face's past an edge.
fn cubeCell(face: i32, i: i32, j: i32) -> i32 {
  let n: i32 = map_.size;
  if (i >= 0 && j >= 0 && i < n && j < n) { return (face * n + j) * n + i; }
  let c: vec3f = onCube(cubeWay(face, (2.0 * f32(i) + 1.0) / f32(n) - 1.0, (2.0 * f32(j) + 1.0) / f32(n) - 1.0));
  return (i32(c.z) * n + clamp(i32(floor(c.y * f32(n))), 0, n - 1)) * n + clamp(i32(floor(c.x * f32(n))), 0, n - 1);
}
struct Four { at: vec4i, by: vec4f }
fn cubeFour(d: vec3f) -> Four {
  let c: vec3f = onCube(d);
  let p: vec2f = c.xy * f32(map_.size) - 0.5;
  let w: vec2f = p - floor(p);
  let i: i32 = i32(floor(p.x));
  let j: i32 = i32(floor(p.y));
  let f: i32 = i32(c.z);
  return Four(vec4i(cubeCell(f, i, j), cubeCell(f, i + 1, j), cubeCell(f, i, j + 1), cubeCell(f, i + 1, j + 1)), vec4f((1.0 - w.x) * (1.0 - w.y), w.x * (1.0 - w.y), (1.0 - w.x) * w.y, w.x * w.y));
}
fn look_u_map(d: vec3f, lod: f32) -> vec4f {
  let f: Four = cubeFour(d);
  return mapCells[f.at.x] * f.by.x + mapCells[f.at.y] * f.by.y + mapCells[f.at.z] * f.by.z + mapCells[f.at.w] * f.by.w;
}
fn look_u_water(d: vec3f, lod: f32) -> vec4f {
  let f: Four = cubeFour(d);
  return mapWater[f.at.x] * f.by.x + mapWater[f.at.y] * f.by.y + mapWater[f.at.z] * f.by.z + mapWater[f.at.w] * f.by.w;
}
fn look_u_climate(d: vec3f, lod: f32) -> vec4f {
  let f: Four = cubeFour(d);
  return mapClimate[f.at.x] * f.by.x + mapClimate[f.at.y] * f.by.y + mapClimate[f.at.z] * f.by.z + mapClimate[f.at.w] * f.by.w;
}
// (A picture holds 128 of a kind, then the next kind; a list as many as it was made for.)
fn fetch_u_tiles(p: vec3i, lod: i32) -> vec4f { return tiles[(((p.z >> 7u) * map_.slots + (p.z & 127)) * map_.side + p.y) * map_.side + p.x]; }
fn fetch_u_where(p: vec3i, lod: i32) -> vec4u {
  let i: u32 = u32((p.z * map_.whereSide + p.y) * map_.whereSide + p.x);
  return vec4u((whereTiles[i / 4u] >> (8u * (i % 4u))) & 255u, 0u, 0u, 1u);
}
