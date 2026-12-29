//! uses: falls/ship, made/flora, noised, ship

// The marks a ship keeps for good (the owner, 2026-12-29: "see it as wear & tear, so ships carry marks of their time"): `u_scars`, its paint faded, its edges rubbed bare, the stains water left, the
// scratches of what it struck, each 0 to 1 (world/src/moment/ship_aged.rs).

// How near a pixel is to a plate's edge: 1 on it, 0 a few centimetres in; told by what draws the plate.
var<private> edgeShip_: f32 = 0.0;
fn rubsAt_(gap: f32) { edgeShip_ = max(edgeShip_, 1.0 - smoothstep(0.0, 0.055, gap)); }

// How much of a scratch is there, 0 to 1; the way it runs.
struct Scratch_ {
  much: f32,
  way: vec2f,
}
// How much of what falls on a scratch it sends to the eye, 0 to 1: all of it square to itself. `way`: along it; `turned`: the way to the eye and the way to the light, added.
fn catches_(way: vec3f, turned: vec3f) -> f32 {
  let off: f32 = dot(way, turned) / 0.055;
  return exp(-off * off);
}
// A few straight scratches beside each other, in one cell of so many, so far apart, m; `any_`: 0, most along the first of `q`'s two ways, to 1, every way.
fn scratchesOf_(q: vec2f, apart: f32, share: f32, any_: f32, px: f32) -> Scratch_ {
  let cell: vec2f = floor(q / apart);
  let own: vec3f = roundWay_(vec3i(vec2i(cell), 1000 + i32(100.0 * apart)));
  if (own.z < 1.0 - 2.0 * share) {
    return Scratch_(0.0, vec2f(1.0, 0.0));
  }
  let more: vec3f = fract(own * 23.7);
  let turn: f32 = mix(own.x * own.x * own.x * 1.2, own.x * 1.57, any_);
  let way: vec2f = vec2f(cos(turn), sin(turn));
  let p: vec2f = q - (cell + 0.5 + 0.12 * own.xy) * apart;
  let along: f32 = dot(p, way) / (apart * mix(0.12, 0.36, more.x));
  // (Hardly bent, as the hull went by.)
  let across: f32 = p.y * way.x - p.x * way.y + 0.012 * apart * own.y * along * along;
  let ends: f32 = max(1.0 - along * along, 0.0);
  let wide: f32 = mix(0.0004, 0.0013, more.y * more.y) * max(1.0, 8.0 * apart - 2.0) * ends;
  let next: f32 = mix(0.006, 0.02, more.z);
  let lines: f32 = max(smoothstep(wide + 0.6 * px, 0.3 * wide, abs(across)), 0.6 * smoothstep(0.6 * wide + 0.6 * px, 0.2 * wide, abs(across - next)) * step(0.4, more.y));
  return Scratch_(lines * min(1.0, 1.4 * wide / px) * step(1e-4, ends), way);
}
// A place of its hull told on the plane it faces the most.
fn facing_(p: vec3f, n: vec3f) -> vec2f {
  let a: vec3f = abs(n);
  if (a.y > a.x && a.y > a.z) { return p.zx; }
  return select(p.xy, p.zy, a.x > a.z);
}
// The way along that plane, on the hull itself.
fn alongHull_(w: vec2f, n: vec3f) -> vec3f {
  let a: vec3f = abs(n);
  var way: vec3f = select(vec3f(w, 0.0), vec3f(0.0, w.y, w.x), a.x > a.z);
  if (a.y > a.x && a.y > a.z) {
    way = vec3f(w.y, 0.0, w.x);
  }
  return normalize(way - n * dot(way, n));
}
struct Scars_ {
  colour: vec3f,
  // How dull it has become, how bare: 0 to 1.
  dull: f32,
  bare: f32,
}
// `c`: its own paint; `n`: the way out; `hollow`: how shut in it is; `lies`, `big`, `small`, `runs`: the noise its place's marks lie by (ship_worn.wgsl).
fn scarred_(c: vec3f, n: vec3f, hollow: f32, big: vec4f, small: vec3f, runs: f32, px: f32) -> Scars_ {
  let s: vec4f = shp.u_scars;
  let light: f32 = dot(c, vec3f(0.3, 0.55, 0.15));
  let low: f32 = 1.0 - smoothstep(0.2, 2.6, max(v_hull.y, 0.0));
  // Faded: paler and greyer where the day falls, more here than there.
  let faded: f32 = s.x * (0.35 + 0.65 * max(n.y, 0.0)) * smoothstep(0.1, 0.75, 0.55 * big.y + 0.3 * (1.0 - big.z) + 0.15 * small.x);
  var d: vec3f = mix(c, vec3f(1.03, 1.0, 0.94) * (1.22 * light + 0.03), 0.6 * faded);
  // Stained: brown and dark in its seams, down from them, along its foot.
  let stain: f32 = s.z * clamp(0.9 * runs * (1.0 - abs(n.y)) + 0.55 * hollow + 0.4 * low * smoothstep(0.35, 0.8, big.z), 0.0, 1.0);
  d *= mix(vec3f(1.0), vec3f(0.56, 0.47, 0.37), 0.8 * stain);
  // Rubbed: bare along its edges, more on some stretches than on others, in chips away from them, more on what goes first through the air.
  let chips: f32 = 0.5 * small.x + 0.35 * small.y + 0.15 * small.z;
  let bare: f32 = s.y * 0.95 * smoothstep(-0.03, 0.05, chips + 0.8 * edgeShip_ * mix(0.3, 1.0, smoothstep(0.35, 0.7, big.x)) + 0.12 * max(n.z, 0.0) + 0.2 * (big.y - 0.5) - (1.42 - 0.6 * s.y)) * (1.0 - hollow);
  let metal_: vec3f = mix(1.55 * c + 0.03, vec3f(0.56, 0.51, 0.41), 0.5);
  d = mix(d, metal_ * (0.85 + 0.3 * small.y), min(1.5 * bare, 0.9));
  // Scratched: low down and about its nose, in clusters.
  let share: f32 = s.w * (0.12 + 0.4 * low + 0.25 * max(n.z, 0.0)) * smoothstep(0.3, 0.8, 0.5 * big.x + 0.5 * big.z);
  let q: vec2f = facing_(v_at, n);
  let one: Scratch_ = scratchesOf_(q, 0.53, share, 0.0, px);
  let other: Scratch_ = scratchesOf_(q + 0.31, 0.21, 0.8 * share, 0.3, px);
  let lines: f32 = max(one.much, 0.8 * other.much);
  if (lines > 0.0) {
    // (Dull but where it catches the light: the owner, 2026-12-29: "a scratch should be visible under specific light".)
    let way: vec3f = alongHull_(select(other.way, one.way, one.much > 0.8 * other.much), n);
    let caught: f32 = catches_(way, normalize(shp.u_shipEye - v_world) + fallsShip_().to) * sunShip_ * step(0.0, dot(n, fallsShip_().to));
    d = mix(d, metal_ * (0.85 + 2.4 * caught), 0.8 * lines);
  }
  return Scars_(d, 0.5 * faded + 0.4 * stain, max(min(1.5 * bare, 0.9), lines));
}
