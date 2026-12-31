//! uses: bound, clouded, made/blocks

// The clouds near as they stand: at any place in the air, how far in a cloud it is, or how far out of the nearest. From their columns (pass/cloudColumns.wgsl) and the four noises
// they are cut by, which heap and tear their outsides. Read by the march (pass/cloudMarch.wgsl) and by the shade they lay.
// Each window: its middle, how far its edges are (a tangent); its east, which of its two pictures is whole; its north, 1 once it is there. How far the wind has carried what is
// smaller than a column, km; how far aside it leans what stands in it, a km of its height.
struct ColumnsHeld_ { windows: array<mat3x4f, 3>, slid: vec4f, leans: vec4f }
@group(3) @binding(173) var<uniform> columnsHeld_: ColumnsHeld_;
@group(3) @binding(174) var u_cloudColumns: texture_2d_array<f32>;

struct Column_ { deep: vec4f, base: f32, tall: f32, heaped: f32, much: f32 }
// The column a place so high, km, stands in, the wind leaning all of them; `dice` (0 to 1) gives one window way to the next by degrees; none past the widest.
fn columnOver_(over: vec3f, high: f32, dice: f32) -> Column_ {
  let on: vec3f = over - columnsHeld_.leans.xyz * (high / (world_.R_ * 0.001));
  for (var w: i32 = 0; w < 3; w++) {
    let it: mat3x4f = columnsHeld_.windows[w];
    let up: f32 = dot(on, it[0].xyz);
    if (it[2].w < 0.5 || up <= 0.0) { continue; }
    let at: vec2f = vec2f(dot(on, it[1].xyz), -dot(on, it[2].xyz)) / up / it[0].w;
    if (max(abs(at.x), abs(at.y)) > 0.86 + 0.12 * dice) { continue; }
    let layer: i32 = 4 * w + 2 * i32(it[1].w);
    let a: vec4f = textureSampleLevel(u_cloudColumns, weatherHolds_, at * 0.5 + 0.5, layer, 0.0);
    let b: vec4f = textureSampleLevel(u_cloudColumns, weatherHolds_, at * 0.5 + 0.5, layer + 1, 0.0);
    return Column_(vec4f(2.0 * a.xyz - 1.0, a.w), b.x * 8.0, b.y * 4.0, b.z, b.w);
  }
  return Column_(vec4f(-1.0, -1.0, -1.0, 0.0), 1.0, 0.0, 0.0, 0.0);
}

// Of a place so high: how far in the cloud it is, km (under 0: out of it); how thick that one is, a km of it; how far up it, 0 to 1; by how much its outside is heaped, and torn, km.
struct Field_ { into: f32, thick: f32, up: f32, heaps: f32, torn: f32 }
fn fieldOf_(c: Column_, high: f32) -> Field_ {
  let tops: vec4f = clouded_.tops * 0.001;
  let over: f32 = high - c.base;
  // (Low: a deck with a rolling top, or heaps, taller the deeper in one.)
  let k: vec3f = max(c.deep.xyz, vec3f(0.0));
  let low: f32 = c.tall * mix(0.55 + 0.45 * smoothstep(0.0, 0.6, k.x), pow(k.x, 0.6), c.heaped);
  var out: Field_ = Field_(min(c.deep.x * mix(4.0, select(1.5, max(1.6 * c.much, 0.35), c.deep.x > 0.0), c.heaped), min(0.75 * (low - over), over)), 26.0, over / max(low, 0.05), mix(0.07, 0.2, c.heaped) * min(1.0, 1.5 * c.tall), 0.05);
  // (Towers: their sides steep, their heads round.)
  let grown: f32 = (tops.w - c.base) * pow(k.z, 0.45);
  let tower: f32 = min(c.deep.z * 3.0, min(0.6 * (grown - over), over));
  if (tower > out.into) { out = Field_(tower, 34.0, over / max(grown, 0.05), 0.42, 0.07); }
  // (Middle: a sheet, thicker the deeper in it.)
  let half_: f32 = 0.12 + 0.5 * k.y;
  let from_: f32 = high - 0.85 * tops.y;
  let sheet: f32 = min(c.deep.y * 6.0, half_ - abs(from_));
  if (sheet > out.into) { out = Field_(sheet, 9.0, 0.5 + 0.5 * from_ / half_, 0.09, 0.05); }
  out.up = clamp(out.up, 0.0, 1.0);
  return out;
}
// How thick it is there, a km of it, its outside heaped and torn; `p` the place, km from the planet's middle in its map's frame, `px` how wide a pixel is there, km.
fn thickAt_(f: Field_, p: vec3f, px: f32) -> f32 {
  let at: vec3f = p - columnsHeld_.slid.xyz;
  let a: vec4f = shape_(at, 3.1, px);
  var into: f32 = f.into + 2.0 * f.heaps * (0.45 * a.y + 0.3 * a.x + 0.25 * a.w - 0.5);
  let near: f32 = 1.0 - smoothstep(0.03, 0.12, px);
  if (near > 0.0 && into > -f.torn && into < 0.25) {
    // (Round heads above; under them their base is frayed the other way.)
    let b: vec4f = shape_(at.yzx, 0.57, px);
    let fine: f32 = 0.6 * b.y + 0.4 * b.w - 0.5;
    into += 2.0 * near * f.torn * mix(-fine, fine, smoothstep(0.05, 0.3, f.up));
  }
  return f.thick * smoothstep(0.0, 0.1, into);
}
// The same of its masses alone: what a light goes through on its way.
fn massAt_(f: Field_) -> f32 { return f.thick * smoothstep(-0.05, 0.2, f.into); }
