//! uses: holo
// The ground on the hologram, smooth between the places it is told at (docs/rust-plan/16-flying-better/12-the-ground-under-a-hover.md).
// Each place: how high over the spot's ground it is, m; how far a ship set down there is clear of what stands, m (under 0: something is in its room); 1 for the sea; 1 where it is read.
@group(3) @binding(153) var<storage, read> holoLand: array<vec4f>;

struct HoloLand_ {
  rise: f32,
  // How it rises to the right and ahead, m a metre.
  slope: vec2f,
  clear: f32,
  sea: f32,
  known: f32,
}
// At a place of the block, points right of the spot and ahead of it: through each of its heights, the rest eased between them.
fn holoLand_(q: vec2f) -> HoloLand_ {
  let own = q / holo.ways.z;
  let w = holo.ways.xy;
  let p = holo.land.xy + vec2f(-own.x * w.y + own.y * w.x, own.x * w.x + own.y * w.y) * holo.land.z;
  let i = floor(p);
  let t = p - i;
  let t2 = t * t;
  let t3 = t2 * t;
  // (How much of each of the four either way: of its height, of how that changes, of the rest.)
  var high = array<vec2f, 4>(0.5 * (-t3 + 2.0 * t2 - t), 0.5 * (3.0 * t3 - 5.0 * t2 + 2.0), 0.5 * (-3.0 * t3 + 4.0 * t2 + t), 0.5 * (t3 - t2));
  var goes = array<vec2f, 4>(0.5 * (-3.0 * t2 + 4.0 * t - 1.0), 0.5 * (9.0 * t2 - 10.0 * t), 0.5 * (-9.0 * t2 + 8.0 * t + 1.0), 0.5 * (3.0 * t2 - 2.0 * t));
  var soft = array<vec2f, 4>((1.0 - t) * (1.0 - t) * (1.0 - t) / 6.0, (3.0 * t3 - 6.0 * t2 + 4.0) / 6.0, (-3.0 * t3 + 3.0 * t2 + 3.0 * t + 1.0) / 6.0, t3 / 6.0);
  let most = i32(holo.land.w) - 1;
  var rise = 0.0;
  var grad = vec2f(0.0);
  var rest = vec3f(0.0);
  for (var a = 0; a < 4; a++) {
    for (var b = 0; b < 4; b++) {
      let k = clamp(vec2i(i) + vec2i(a, b) - 1, vec2i(0), vec2i(most));
      let v = holoLand[k.x * (most + 1) + k.y];
      rise += high[a].x * high[b].y * v.x;
      grad += vec2f(goes[a].x * high[b].y, high[a].x * goes[b].y) * v.x;
      rest += soft[a].x * soft[b].y * v.yzw;
    }
  }
  grad *= holo.land.z;
  return HoloLand_(rise, vec2f(-grad.x * w.y + grad.y * w.x, grad.x * w.x + grad.y * w.y), rest.x, rest.y, rest.z);
}
