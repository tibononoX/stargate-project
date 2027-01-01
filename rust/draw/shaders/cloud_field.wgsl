//! uses: bound, clouded, made/blocks

// The clouds near as they stand: at any place in the air, how far in a cloud it is, or how far out of the nearest. From their columns (pass/cloudColumns.wgsl) and the four noises
// they are cut by, which heap and tear their outsides. Read by the march (pass/cloudMarch.wgsl) and by the shade they lay.
// Each window: its middle, how far its edges are (a tangent); its east, which of its two pictures is whole; its north, 1 once it is there. How far the wind has carried what is
// smaller than a column, km; how far aside it leans what stands in it, a km of its height.
struct ColumnsHeld_ { windows: array<mat3x4f, 3>, slid: vec4f, leans: vec4f }
@group(3) @binding(173) var<uniform> columnsHeld_: ColumnsHeld_;
@group(3) @binding(174) var u_cloudColumns: texture_2d_array<f32>;

struct Column_ { deep: vec4f, base: f32, tall: f32, heaped: f32, much: f32 }
// The column a place so high, km, stands in, the wind leaning all of them; none past the widest. `eased`: one window gives way to the next by degrees
// (else at a line: for a light's steps). Never by each ray's dice: where the wider one had no hole and the nearer had, the sea showed through a deck by dots.
fn columnOver_(over: vec3f, high: f32, eased: bool) -> Column_ {
  var sum: Column_ = Column_(vec4f(0.0), 0.0, 0.0, 0.0, 0.0);
  var left: f32 = 1.0;
  let on: vec3f = over - columnsHeld_.leans.xyz * (high / (world_.R_ * 0.001));
  for (var w: i32 = 0; w < 3; w++) {
    let it: mat3x4f = columnsHeld_.windows[w];
    let up: f32 = dot(on, it[0].xyz);
    if (it[2].w < 0.5 || up <= 0.0) { continue; }
    let at: vec2f = vec2f(dot(on, it[1].xyz), -dot(on, it[2].xyz)) / up / it[0].w;
    let out_: f32 = max(abs(at.x), abs(at.y));
    if (out_ > select(0.9, 0.98, eased)) { continue; }
    // (The widest has none to give way to.)
    let by: f32 = left * select(1.0, 1.0 - smoothstep(0.82, 0.98, out_), eased && w < 2);
    let layer: i32 = 4 * w + 2 * i32(it[1].w);
    // (By straight lines: they hold nothing finer than two of their points. By a curve that rests at each point a far tower's side was ribbed.)
    let uv: vec2f = at * 0.5 + 0.5;
    let a: vec4f = textureSampleLevel(u_cloudColumns, weatherHolds_, uv, layer, 0.0);
    let b: vec4f = textureSampleLevel(u_cloudColumns, weatherHolds_, uv, layer + 1, 0.0);
    sum = Column_(sum.deep + by * a, sum.base + by * b.x, sum.tall + by * b.y, sum.heaped + by * b.z, sum.much + by * b.w);
    left -= by;
    if (left < 0.004) { return sum; }
  }
  return Column_(sum.deep + left * vec4f(-1.0, -1.0, -1.0, 0.0), sum.base + left, sum.tall, sum.heaped, sum.much);
}

// Of a place so high: how far in the cloud it is, km (under 0: out of it); how thick that one is, a km of it; how far up it, 0 to 1; by how much its outside swells, is heaped, and torn, km.
struct Field_ { into: f32, thick: f32, up: f32, swells: f32, heaps: f32, torn: f32 }
fn fieldOf_(c: Column_, high: f32) -> Field_ {
  let tops: vec4f = clouded_.tops * 0.001;
  let over: f32 = high - c.base;
  // (Low: a deck with a rolling top, or heaps, taller the deeper in one.)
  let k: vec3f = max(c.deep.xyz, vec3f(0.0));
  let low: f32 = c.tall * mix(0.55 + 0.45 * smoothstep(0.0, 0.6, k.x), pow(k.x, 0.6), c.heaped);
  var out: Field_ = Field_(min(c.deep.x * mix(4.0, select(1.5, max(1.6 * c.much, 0.35), c.deep.x > 0.0), c.heaped), min(0.75 * (low - over), over)), 26.0, over / max(low, 0.05), 0.0, mix(0.07, 0.2, c.heaped) * min(1.0, 1.5 * c.tall), 0.05);
  // (Towers: how far in from their side, km, a side that draws in with the height: little up to their head, a waist under it, then round to a top. A weak one, less deep at its
  // middle, ends lower. As a height over each place it was no distance, and nothing swelled out of its sides.)
  let share: f32 = clamp(over / (tops.w - c.base), 0.0, 1.0);
  let drawn: f32 = 1.0 - pow(1.0 - share, 0.36) + 0.07 * smoothstep(0.08, 0.35, share) * (1.0 - smoothstep(0.45, 0.75, share));
  var tower: f32 = min(c.deep.z * select(1.4, 4.0, c.deep.z > 0.0) - 4.0 * drawn, min(tops.w - c.base - over, over));
  // (Over its head it falls off slowly, for the side is all but level there: a bulge half a km out was a ball two km up.)
  if (tower < 0.0) { tower *= 1.0 + 1.2 * smoothstep(0.4, 0.8, share); }
  // (Finer heaped the nearer its top: a slender one was eaten through there, a lace of balls.)
  let towers_: f32 = mix(0.42, 0.24, smoothstep(0.35, 0.8, share));
  if (tower > out.into) { out = Field_(tower, 34.0, sqrt(share), 1.1 * smoothstep(0.0, 0.2, share), towers_, 0.07); }
  // (Its anvil: where a storm's ice lies thick round its head, a flat cap drawn out from it, thinner the farther.)
  let round_: f32 = min(c.deep.z + 0.45, 1.2 * c.deep.w - 0.2);
  if (round_ > 0.0) {
    // (Spreading out of the head like a trumpet, thin over most of its way: as a plate it floated over a thin neck, as deep all over it was a bowl.)
    let deep_: f32 = 0.09 + 14.0 * pow(min(round_, 0.6), 4.0);
    let off: f32 = high - 0.88 * tops.w;
    // (All but level on top, its underside rising to the rim.)
    let cap: f32 = min(4.0 * round_, min(0.45 * (off - 0.3 + 1.4 * deep_), 0.3 - off));
    if (cap > out.into) { out = Field_(cap, 9.0, clamp(0.5 + 0.6 * off / deep_, 0.0, 1.0), min(0.3 * deep_, 0.3), 0.04 + min(0.25 * deep_, 0.35), 0.05); }
  }
  // (Middle: a sheet, small heaps with sky between them where it is thin, whole and rolling the deeper in it.)
  let half_: f32 = 0.04 + 0.6 * k.y;
  let from_: f32 = high - 0.85 * tops.y;
  // (Where it is deepest it goes on up, to near the ice.)
  let up_: f32 = half_ + 2.4 * smoothstep(0.55, 1.0, k.y);
  let sheet: f32 = min(c.deep.y * 6.0, min(half_ + from_, 0.6 * (up_ - from_)));
  if (sheet > out.into) { out = Field_(sheet, mix(2.5, 12.0, smoothstep(0.0, 0.6, k.y)), (from_ + half_) / (up_ + half_), 0.3 * half_, mix(0.9 * half_ + 0.1, 0.35 * half_, smoothstep(0.12, 0.4, k.y)), 0.04); }
  // (Both deep in one place, they are one: rain's thick grey sheet, from the low ones' base up into the middle one.)
  let both: f32 = min(c.deep.x, c.deep.y) - 0.3;
  if (both > 0.0) {
    let head: f32 = 0.85 * tops.y - c.base;
    // (Let down out of the middle one little by little, as they deepen: filled from the one to the other at once, its edge was a cliff some km high.)
    let down_: f32 = head * (1.0 - smoothstep(0.0, 0.35, both));
    let rain: f32 = min(both * 5.0, min(min(over, 0.7 * (over - down_)), head - over));
    if (rain > out.into) { out = Field_(rain, 14.0, over / max(head, 0.05), 0.0, 0.08, 0.12); }
  }
  // (A sheet that a tower stands in is lit as the tower is, by degrees: else a line lay across it at the sheet's top.)
  let in_: f32 = smoothstep(-0.3, 0.3, tower);
  out.up = mix(out.up, sqrt(share), in_);
  out.swells = mix(out.swells, 1.1 * smoothstep(0.0, 0.2, share), in_);
  out.heaps = mix(out.heaps, towers_, in_);
  out.up = clamp(out.up, 0.0, 1.0);
  // (Heaped on their heads and sides; their bases, where the damp first turns to droplets, all but level.)
  out.heaps *= mix(0.3, 1.0, smoothstep(0.0, 0.3, out.up));
  return out;
}
const SWELLS_OUT_: f32 = 0.45;
// How far in it a place is with its greatest bulges alone, km: asked only of what has any.
fn swellsTo_(f: Field_, at: vec3f, px: f32) -> f32 {
  if (f.swells <= 0.0) { return f.into; }
  // (Without its finest, which is hardly wider than the block's points: it showed as a net on a tower's side.)
  // (Nor finer than two of the block's points: its straight lines from one to the next stood as stairs on a storm's side.)
  let a: vec4f = shape_(at.zxy, 17.67, max(px, 0.35));
  // (Out of it by less than into it: as far, a storm had balls of cloud floating over it.)
  let by: f32 = 0.6 * a.y + 0.4 * a.x - 0.5;
  return f.into + 2.0 * f.swells * select(by, SWELLS_OUT_ * by, by > 0.0);
}
// How far in it that is, km, its outside heaped and torn; `p` the place, km from the planet's middle in its map's frame, `px` how wide a pixel is there, km.
fn cloudIn_(f: Field_, p: vec3f, px: f32) -> f32 {
  let at: vec3f = p - columnsHeld_.slid.xyz;
  let a: vec4f = shape_(at, 3.1, px);
  var into: f32 = swellsTo_(f, at, px) + 2.0 * f.heaps * (0.45 * a.y + 0.3 * a.x + 0.25 * a.w - 0.5);
  let near: f32 = 1.0 - smoothstep(0.03, 0.12, px);
  if (near > 0.0 && into > -f.torn && into < 0.25) {
    // (Round heads above; under them their base is frayed the other way.)
    let b: vec4f = shape_(at.yzx, 0.57, px);
    let fine: f32 = 0.6 * b.y + 0.4 * b.w - 0.5;
    into += 2.0 * near * f.torn * mix(-fine, fine, smoothstep(0.05, 0.3, f.up));
  }
  return into;
}
// How thick it is so far in, a km of it.
fn thickIn_(f: Field_, into: f32) -> f32 { return f.thick * smoothstep(0.0, 0.1, into); }
// The same with the larger of the shapes alone, for a light's first steps, each so `long_`, km: the heaps shade each other by it.
// (As soft as the step is long: asked at five points alone, a tower had the outline of what shades it five times over, like a net.)
fn heapAt_(f: Field_, p: vec3f, px: f32, long_: f32) -> f32 {
  let at: vec3f = p - columnsHeld_.slid.xyz;
  let a: vec4f = shape_(at, 3.1, px);
  return f.thick * smoothstep(-0.02 - min(0.4 * long_, 0.3), 0.12 + min(0.4 * long_, 1.2), swellsTo_(f, at, px) + 2.0 * f.heaps * (0.45 * a.y + 0.3 * a.x + 0.25 * a.w - 0.5));
}
// The same of its masses alone: what a light goes through on its way.
fn massAt_(f: Field_, long_: f32) -> f32 { return f.thick * smoothstep(-0.05 - min(0.4 * long_, 0.3), 0.2 + min(0.4 * long_, 1.2), f.into); }
