//! uses: bound, holo

// The small pictures, as the dots read them: every tree of the pool's, a layer a tree (`pictured.rs`).
@group(3) @binding(28) var u_farColours: texture_2d_array<f32>;
@group(3) @binding(29) var u_farSurfaces: texture_2d_array<f32>;
// How much of what is behind a tree it hides.
const SEEN: f32 = 0.8;

// How much of it is left of one between the eye and the ship, seen aslant: so near the line from one to the other, by half the block's side, to all of it at the second.
const BEFORE: f32 = 0.35;
const ASIDE: vec2f = vec2f(0.08, 0.30);

// Its pixel: gone toward the block's rim, none where its picture covers less than half; else lit by its surface's turn (as its picture keeps it) to the
// light, turned to the eye, amber in the jumper's room; 80 % of it, so that the jumper is seen a little through a tree before it (the owner,
// 2026-12-22: "if a tree is in front, show it in front (make the trees in front have like 80% opacity so you can see through a bit)"). Premultiplied.
@fragment
fn pixels(in: HoloCard) -> @location(0) vec4f {
  let there = holoThere_(in.place);
  let at = (in.cell + 0.5 + 0.5 * clamp(in.f, vec2f(-0.995), vec2f(0.995))) / 12.0;
  let c = textureSample(u_farColours, held, at, in.layer);
  let s = textureSample(u_farSurfaces, held, at, in.layer);
  if (c.w < 0.5 || there <= 0.0) {
    discard;
  }
  let xy = (s.xy / c.w) * 2.0 - 1.0;
  var n = normalize(in.right * xy.x + in.up * xy.y + in.out * sqrt(max(0.0, 1.0 - dot(xy, xy))));
  if (dot(n, holo.eye.xyz - in.place) < 0.0) {
    n = -n;
  }
  let lit = holo.light.w + (1.0 - holo.light.w) * max(dot(n, holo.light.xyz), 0.0);
  let look = select(holo.thing, holo.room, in.how.x > 0.5);
  let ray = normalize(holo.eye.xz);
  let off = length(in.place.xz - ray * max(dot(in.place.xz, ray), 0.0)) / holo.ways.w;
  let before = select(mix(BEFORE, 1.0, smoothstep(ASIDE.x, ASIDE.y, off)), 1.0, holo.how.x > 0.5 || in.how.x > 0.5 || dot(in.place.xz, ray) < 0.0);
  let a = look.a * SEEN * before * in.how.y * there;
  return vec4f(look.rgb * lit * a, a);
}
