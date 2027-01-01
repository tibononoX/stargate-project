// The showers round the eye laid into one picture as they stand at the moment that is (draw/src/weather_map/showers.rs): each itself, where the map's hours have only how
// many there are.
// How far its edges are from its middle, km; its side, and how many squares a side the showers are told by.
struct ShowersAsk_ { wide: vec4f }
@group(3) @binding(155) var<uniform> showersAsk_: ShowersAsk_;
// First each square's: from which place on its showers are told, how many. Then two a shower: its middle, km east and south, its reach, how much of it stands; how far from
// there it rains, how hard, mm/h, how strong it is.
// Laid: how much of the sky they cover, how hard it rains (the root of mm/h / 100), how strong the strongest is; and how far in the tallest one's tower a place is, 1 at its middle, 0 at its
// side, under 0 out of it: their cover is whole over half their reach and gone at its end, and towers cut by that stood as slabs with walls.
@group(3) @binding(156) var<storage, read> showersTold_: array<vec4f>;
@group(3) @binding(157) var<storage, read_write> showersLaid_: array<vec2u>;

// How wide a shower's tower is at its foot, of its reach: its ice goes on to the end of that.
const TOWER_: f32 = 0.62;

@compute @workgroup_size(8, 8)
fn laid(@builtin(global_invocation_id) id: vec3u) {
  let side: f32 = showersAsk_.wide.y;
  let squares: f32 = showersAsk_.wide.z;
  if (any(vec2f(id.xy) >= vec2f(side))) { return; }
  let part: vec2f = (vec2f(id.xy) + 0.5) / side;
  let at: vec2f = (2.0 * part - 1.0) * showersAsk_.wide.x;
  let square: vec2f = floor(part * squares);
  let list: vec4f = showersTold_[i32(square.y * squares + square.x)];
  var open: f32 = 1.0;
  var rain: f32 = 0.0;
  var strong: f32 = 0.0;
  var stands: f32 = -1.0;
  for (var k: i32 = 0; k < i32(list.y); k++) {
    let a: vec4f = showersTold_[i32(list.x) + 2 * k];
    let b: vec4f = showersTold_[i32(list.x) + 2 * k + 1];
    let km: f32 = length(at - a.xy);
    let cover: f32 = a.w * (1.0 - smoothstep(0.5, 1.0, km / a.z));
    open *= 1.0 - cover;
    strong = max(strong, b.z * cover);
    // (Growing and dying, or a weak one, it is narrower, and lower by that.)
    stands = max(stands, a.w - km / (TOWER_ * a.z) - 0.4 * (1.0 - smoothstep(0.2, 1.4, b.z)));
    if (km < b.x) { rain += b.y; }
  }
  showersLaid_[i32(id.y) * i32(side) + i32(id.x)] = vec2u(pack2x16float(vec2f(1.0 - open, sqrt(rain / 100.0))), pack2x16float(vec2f(strong, stands)));
}
