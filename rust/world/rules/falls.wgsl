//! uses: made/blocks, made/globe

// The light that falls on a place, one text for all that is drawn (docs/rust-plan/15-the-new-light/02-the-design.md): the only one that reads how strong the
// lights are (their way alone is asked by others too: for a glint, for the side a shade lies on). What stands in its way is `falls/shade`'s, the lamps' are `falls/lamps`'s; what a thing makes of it is its own.

// The strongest light's way and its colour (one shines, the others' in the sky's: `starLitAt`), the sky's from above, the sunlit ground's from below; all as the eye
// is open now.
struct Falls_ {
  to: vec3f,
  direct: vec3f,
  ambient: vec3f,
  ground: vec3f,
}
// Where the eye is: for what stands near it.
fn fallsHere_() -> Falls_ {
  return Falls_(fr.u_sunTo, fr.u_direct, fr.u_ambient, fr.u_groundLight);
}
// The way `d` of the planet, so high (m, over the gate's ground): the land's, lit pixel by pixel by its own height and its own star's height there.
fn fallsAt_(d: vec3f, high: f32) -> Falls_ {
  var direct: vec3f;
  var ambient: vec3f;
  var to: vec3f;
  starLitAt(d, high, &direct, &ambient, &to);
  return overGround_(Falls_(to, direct, ambient, vec3f(0.0)));
}
// The same with its ground's: what the land round it gives back of what falls on it.
fn overGround_(l: Falls_) -> Falls_ {
  return Falls_(l.to, l.direct, l.ambient, fr.u_around * levelLit_(l));
}
// The same with the ground's where the eye is, no other to be told near it: `l`'s own, held through the whole of the ground's shader for what it mirrors alone, took
// 0.4 to 0.7 ms a frame.
fn groundHere_(l: Falls_) -> Falls_ {
  return Falls_(l.to, l.direct, l.ambient, fallsHere_().ground);
}
// Under crowns that close over it by `wood`: the sky's through what gaps they leave, a quarter of it where they close, and what falls on the crowns that their leaves let
// down to it, by their colour: some 5 % of its red, 9 % of its green, 3 % of its blue (a leaf lets through a tenth of the green, less of the others, and gives back as
// much, from one to the next). So at noon as bright as today's four fifths of an open sky, and no more blue.
// (`open_`: how much of the light no hill keeps from those crowns.)
fn underCrowns_(l: Falls_, wood: f32, open_: f32) -> Falls_ {
  let over: vec3f = l.direct * (max(l.to.y, 0.0) * open_) + l.ambient;
  return Falls_(l.to, l.direct, l.ambient * (1.0 - 0.75 * wood) + over * vec3f(0.05, 0.09, 0.03) * wood, l.ground);
}
// How closed the crowns are over the ground, by the wood its colours say there (`wood`, as much as `near` shows of them) and by what lies between the trees farther
// off (`floor`). The colours say none within 24 m of the gate, all of it from 62 (`woodAt_1`), where its trees stand to some 10 m of it: theirs there is told
// (`fr.u_shut`), and half of all of it where nothing stands, before the gate.
fn shutOver_(p: vec2f, wood: f32, near: f32, between: f32) -> f32 {
  let off: f32 = length(p - fr.u_gateAt - vec2f(0.0, 4.0));
  let shut: f32 = wood + fr.u_shut * (1.0 - smoothstep(24.0, 62.0, off));
  return min(1.0, shut * near + between) * mix(0.5, 1.0, smoothstep(8.0, 20.0, off));
}
// On level ground, nothing in its way.
fn levelLit_(l: Falls_) -> vec3f {
  return l.direct * max(l.to.y, 0.0) + l.ambient;
}
// On what is plain: as much of the strongest as it takes (`lit`) and as is let through (`open_`), as much of the sky's as it sees, and `back`, the light of the ground
// round it, as much as it is turned to it (`up`: how it faces the sky), less in its shade.
fn plainLit_(l: Falls_, sky: f32, lit: f32, open_: f32, back: vec3f, up: f32) -> vec3f {
  return l.ambient * sky + l.direct * lit * open_ + back * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}
// Through a blade or a leaf that stands between the eye and the light (`way`: from the eye).
fn thinLit_(l: Falls_, thin: f32, way: vec3f, open_: f32) -> vec3f {
  let through: f32 = max(dot(way, l.to), 0.0);
  return l.direct * open_ * thin * 0.75 * through * through * through * vec3f(1.05, 1.1, 0.6);
}
