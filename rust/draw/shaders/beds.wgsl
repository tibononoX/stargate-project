// The water round the eye as it lies seen from above (docs/rust-plan/28-water, WA6; draw/src/waters.rs): the land's pieces in view drawn flat, 2 m a point, once a frame, before the sea's
// moved top, whose own mesh knows nothing of the land (pass/bed.wgsl). In bits: how deep it is, m, under 0 where dry, by how far its top would lie under the land; how high its level top stands
// from the eye, m; how much of it is drawn apart (`sunk_`); its coldest, 300 °C over it, nought where no piece was drawn, and under nought where its piece is a coarse one.
@group(3) @binding(171) var u_beds: texture_2d<u32>;
// From the eye to its edges, m.
const BEDS_: f32 = 768.0;

struct Bed_ { is_: bool, here: f32, top: f32, sunk: f32, cold: f32, fine: bool }
// At a place, m from the eye along its axes: between its four points, those that are there.
fn bedAt_(at: vec2f) -> Bed_ {
  let size: vec2i = vec2i(textureDimensions(u_beds));
  let p: vec2f = (0.5 + 0.5 * at / BEDS_) * vec2f(size) - 0.5;
  let from_: vec2f = floor(p);
  let f: vec2f = p - from_;
  var sum: vec4f = vec4f(0.0);
  var all_: f32 = 0.0;
  var fine: bool = true;
  for (var k: i32 = 0; k < 4; k++) {
    let by: vec2i = vec2i(k & 1, k >> 1u);
    let q: vec2i = vec2i(from_) + by;
    if (any(q < vec2i(0)) || any(q >= size)) { continue; }
    let one: vec4f = bitcast<vec4f>(textureLoad(u_beds, q, 0));
    if (one.w == 0.0) { continue; }
    fine = fine && one.w > 0.0;
    let w: f32 = select(1.0 - f.x, f.x, by.x == 1) * select(1.0 - f.y, f.y, by.y == 1) + 1e-6;
    sum += w * vec4f(one.xyz, abs(one.w));
    all_ += w;
  }
  if (all_ <= 0.0) { return Bed_(false, 0.0, 0.0, 0.0, 0.0, false); }
  sum /= all_;
  return Bed_(true, sum.x, sum.y, sum.z, sum.w - 300.0, fine);
}
