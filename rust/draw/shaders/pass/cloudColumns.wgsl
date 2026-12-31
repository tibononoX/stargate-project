//! uses: bound, clouded, made/blocks, weather_seen

// The columns of a world's clouds round the eye, worked out ahead (draw/src/clouds/columns.rs): a strip of one of three windows a beat, into a list, from where it is copied to
// its picture. What the flat clouds have at a place (clouded.wgsl), cut by the same shapes, so that those marched near stand where those lie; but told as how deep in a
// cloud the place is, and how high that one stands. Read back by cloud_field.wgsl.
// The way to a window's middle; how far across and down its edges are; how many points a side, the strip's first row, how many rows, how wide a point is, km.
struct ColumnsAsk_ { middle: vec4f, across: vec4f, down: vec4f, strip: vec4f }
@group(3) @binding(171) var<uniform> columnsAsk_: ColumnsAsk_;
@group(3) @binding(172) var<storage, read_write> columnsMade_: array<u32>;

// How deep in a low cloud, in a middle one, in a tower, of the deepest there (-1 to 1: under 0, out of it); how thick the ice is over it. Then its base over the land's foot, km;
// how thick the low ones are there; how heaped; how much of the place they cover.
struct Told_ { deep: vec4f, stands: vec4f }

// (In one, of the deepest there; out of it, by how much the shapes fall short, which goes by how far off it is. Of what is hardly there, all is out.)
fn deepIn_(much: f32, shape: f32) -> f32 {
  let over: f32 = shape - 1.0 + much;
  return clamp(select(over, over / max(much, 0.12), over > 0.0) - 1.0 + smoothstep(0.0, 0.03, much), -1.0, 1.0);
}

fn columnHalf_(d: vec3f, px: f32, half: i32, hours: f32) -> Told_ {
  let km: f32 = weatherHeld_.hour.z;
  let east: vec3f = vec3f(d.z, 0.0, -d.x) / max(length(d.xz), 1e-6);
  let wind: vec2f = (textureSampleLevel(u_weather, weatherHolds_, d, 5 * half + 3, 2.0).xy - 0.5) * 320.0;
  let at: vec3f = normalize(d - (wind.x * east + wind.y * cross(d, east)) * hours / km);
  // (As the flat ones read them: over some 60 km.)
  let under: vec4f = textureSampleLevel(u_weather, weatherHolds_, at, 5 * half, 1.6);
  let over: vec4f = textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 1, 1.6);
  let towers: vec4f = textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 2, 1.6);
  let own: Showers_ = showersStand_(d);
  let p: vec3f = at * km;
  let masses: vec4f = shape_(p, MASSES_, px);
  let groups: vec4f = shape_(p.yzx, GROUPS_, px);
  let heaps: vec4f = shape_(p, HEAPS_, px);
  // (A point too wide for the smallest heaps has the larger alone.)
  let near: f32 = 1.0 - smoothstep(0.3, 0.9, px);
  let lobes: vec4f = shape_(p, EDGES_, px);
  let edges: vec4f = mix(vec4f(0.5), lobes, near);
  let tells: vec2f = (textureSampleLevel(u_weather, weatherHolds_, at, 5 * half + 4, 1.6).xy - 0.5) * 100.0;
  let swift: f32 = length(tells);
  let comb: f32 = smoothstep(3.0, 16.0, swift);
  let way: vec3f = (tells.x * east + tells.y * cross(d, east)) / max(swift, 0.5);
  var combed: f32 = 0.5;
  if (comb > 0.0 && under.x + over.x > 0.004) { combed = evened_(combed_along_(p.zxy, 17.5 * way.zxy, 1.6 * HEAPS_, px, false), 0.5); }
  let heaped: f32 = smoothstep(0.25, 0.75, under.y);
  let deck: f32 = mix(1.0, 0.65, comb) * (evened_(0.3 * masses.z + 0.25 * groups.z + 0.25 * heaps.y + 0.12 * heaps.z + 0.08 * heaps.w, 0.486) - 0.5) + 0.5 + 0.35 * comb * (combed - 0.5) + 0.08 * near * (edges.w - 0.5);
  // (Fair weather's heaps are a kilometre or two wide, in the groups the flat ones have.)
  let small: f32 = 0.42 * near;
  let fair: f32 = evened_(0.15 * masses.x + 0.3 * groups.x + (0.3 - 0.4 * small) * heaps.y + 0.1 * heaps.w + small * edges.y + 0.3 * small * edges.x, sqrt(0.1225 + (0.3 - 0.4 * small) * (0.3 - 0.4 * small) + 1.09 * small * small));
  let sheet: f32 = 0.5 + 0.5 * comb * (combed - 0.5) + mix(1.0, 0.5, comb) * (evened_(0.35 * masses.z + 0.3 * groups.z + 0.2 * heaps.x + 0.1 * heaps.w + 0.05 * edges.w, 0.514) - 0.5);
  let grown: f32 = evened_(0.45 * groups.x + 0.35 * heaps.x + 0.12 * heaps.w + 0.08 * edges.x, 0.587);
  var out: Told_;
  out.deep.x = deepIn_(under.x, mix(deck, fair, heaped));
  out.deep.y = deepIn_(over.x, mix(sheet, fair, 0.4 * over.y * (1.0 - comb)));
  out.deep.z = deepIn_(towers.x, grown);
  // (A weak storm is narrower, and by that lower: not each goes up to the ice.)
  if (out.deep.z > 0.0) { out.deep.z *= mix(0.3, 1.0, smoothstep(0.08, 0.6, towers.x)); }
  // (Round the eye each shower's own tower, its side in lobes, some leaner than others.)
  let stands: f32 = own.told.w + 0.7 * (0.5 * (lobes.x + lobes.y) - 0.5) + 0.3 * (heaps.y - 0.5);
  out.deep.z = mix(out.deep.z, clamp(stands, -1.0, 1.0), own.near);
  if (over.z + towers.y > 0.004) {
    var streaks: f32 = 0.0;
    for (var k: i32 = -2; k <= 2; k++) { streaks += 0.2 * shape_(p + way * f32(k) * 9.0, 1.9 * HEAPS_, px).z; }
    let wisps: f32 = evened_(0.45 * masses.z + 0.55 * streaks, 0.56);
    let spread: f32 = evened_(0.5 * masses.z + 0.3 * groups.x + 0.2 * heaps.z, 0.62);
    let h: vec2f = cut_(max(over.z, 0.85 * towers.y), mix(spread, wisps, max(over.w, 0.7 * comb)), 1.1, 0.42, 0.0);
    out.deep.w = h.x * pow(max(h.y, 0.0), 1.4);
  }
  // (A strong storm makes its own, round its head: its anvil stands in it.)
  let strong: f32 = mix(smoothstep(0.3, 0.65, towers.x), smoothstep(0.5, 1.3, own.told.z / max(own.told.x, 0.05)) * smoothstep(0.0, 0.1, own.told.x), own.near);
  out.deep.w = max(out.deep.w, 0.75 * strong * smoothstep(-0.5, -0.05, out.deep.z));
  out.stands = vec4f(under.z * 12.0, max(under.w - under.z, 0.0) * 12.0, heaped, under.x);
  return out;
}

@compute @workgroup_size(8, 8)
fn worked(@builtin(global_invocation_id) id: vec3u) {
  let side: f32 = columnsAsk_.strip.x;
  if (f32(id.x) >= side || f32(id.y) >= columnsAsk_.strip.z) { return; }
  let p: vec2f = (vec2f(f32(id.x), f32(id.y) + columnsAsk_.strip.y) + 0.5) / side * 2.0 - 1.0;
  let d: vec3f = normalize(columnsAsk_.middle.xyz + p.x * columnsAsk_.across.xyz + p.y * columnsAsk_.down.xyz);
  // (Never finer than a quarter of a kilometre: what is smaller is the march's own, in all its three ways. Nor than a point and a third, or their edges are stairs.)
  let px: f32 = max(1.3 * columnsAsk_.strip.w, 0.25);
  let u: f32 = weatherHeld_.hour.x;
  let first: i32 = i32(weatherHeld_.hour.y);
  var c: Told_;
  if (u < 1.0) {
    let a: Told_ = columnHalf_(d, px, first, u);
    c.deep = (1.0 - u) * a.deep;
    c.stands = (1.0 - u) * a.stands;
  }
  if (u > 0.0) {
    let b: Told_ = columnHalf_(d, px, 1 - first, u - 1.0);
    c.deep += u * b.deep;
    c.stands += u * b.stands;
  }
  // (Their base goes up with the land, over some 25 km of it: peaks stand in them, high plains do not.)
  let land: f32 = max(look_u_map(d, max(log2(25.0 * f32(textureDimensions(u_map).x) / (1.5708 * weatherHeld_.hour.z)), 0.0)).x, 0.0) * 0.001;
  let base: f32 = c.stands.x + 0.9 * land;
  // (As halves: of 256 levels each was a ring round a tower.)
  let k: i32 = 2 * (i32(id.y) * i32(side) + i32(id.x));
  let next_: i32 = k + 2 * i32(side * columnsAsk_.strip.z);
  columnsMade_[k] = pack2x16float(c.deep.xy);
  columnsMade_[k + 1] = pack2x16float(c.deep.zw);
  columnsMade_[next_] = pack2x16float(vec2f(base, c.stands.y));
  columnsMade_[next_ + 1] = pack2x16float(c.stands.zw);
}
