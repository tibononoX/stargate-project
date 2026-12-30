//! uses: bound

// The suns as they truly are (world/src/sky/faces.rs `Told`): each one's disc by its own edge, colour and spots, its corona at an
// eclipse, a flare on it; its rays in the eye; the eye's own white. The sun's first, then the frame's others.
struct SunFace {
  // Its edge: how fast each colour fades to it (Hestroffer and Magnan's powers); how soft it is, a share of its radius.
  edge: vec4f,
  // What is shown of its light, by colour: less its flare's, less what the dark glass takes; how many spots it has.
  disc: vec4f,
  // What light is left in the middle of a spot; how strong its rays in the eye.
  left: vec4f,
  // Its corona: how bright by its edge, its disc's middle = 1 (0: none is told); how far out it is seen, in radii; how round it is; the star's own number.
  corona: vec4f,
  // The way to its north, the sky's; how much of its pink edge is shown.
  north: vec4f,
  // A flare's place on its ball, a way; its radius, in the star's. How bright it is beside the disc's mean; 1 where there is one.
  flare: vec4f,
  burns: vec4f,
  // The gas a storm throws off it (close.wgsl): the way to where it left, how far its top is over its ground, in radii (0: there is none); the way its arch lies there, how
  // bright it is.
  thrown: vec4f,
  gas: vec4f,
  // The loops its last great flare left (close.wgsl): the way to where they stand, how high, in radii (0: there are none); the way they lie there, for how many hours of life.
  loops: vec4f,
  rain: vec4f,
  // The small ones no flare begins, four rows each: as `loops` and `rain`, then their shape and how they are made (`sunLoops_`); the first not there has no height.
  showers: array<vec4f, 40>,
  // The way to where it is seen, raised by the air: where its glare is; how much of it nothing hides.
  seen: vec4f,
  // What it has beside (world/src/sky/looks.rs, kinds.wgsl): the way to its zero meridian, its own number; its waist over its pole, how wide it is drawn beside its radius,
  // the power of its poles' tone, which of them it is; its darker tone and its paler, beside its mean light, and how fine the one is laid over the other; how much of it burns, from close (`fire`, faces.rs).
  prime: vec4f,
  shape: vec4f,
  low: vec4f,
  high: vec4f,
  // From close (close.wgsl): the time, in its cells' lives; how many arches stand on it, or a black hole's disc's radius in the hole's own; how much of all this is shown;
  // how far a black hole is, in its own radii (0: it is none, or too far to bend a star). The hole that stands beside its sun has first how far it is beside that sun, third how much brighter it is drawn.
  close: vec4f,
  // Its life from close (life.wgsl), far quicker than in truth: seconds, begun again every six hours; how many lives a second a cell of its radius would have, a smaller one more; how many radii its
  // gas goes in one; how restless it is, 0 if nothing of that is on it.
  pace: vec4f,
  // Where its restless regions are, as many as its arches: ways, and their radii (`SunTold::settled`).
  places: array<vec4f, 14>,
  // What stands in them (world/src/sky/regions.rs), two rows each: the way to its foot, how tall it is, in radii (0: there is none); three arches a region, their ways along the
  // ground, half their widths; the one its flare lights; seven fans a region, the way each's plane looks, how far it leans.
  bows: array<vec4f, 84>,
  flares: array<vec4f, 2>,
  fans: array<vec4f, 196>,
  // A dead star's (dead.wgsl): the way one of its beams goes now, the pole its cap is on; how bright what stands round it is shown (0: nothing is). Then how far the eye is, in its
  // radii; how strong its beams are (1 a pulsar's, a half or less a magnetar's); a magnetar's flash: how long since it began, s, how strong.
  beam: vec4f,
  turns: vec4f,
  // Low over it: the point under the eye, in the star's own ways (`prime`, `cross(north, prime)`, `north`), in 2^30ths of its radius, and how high the eye is, its radii, the bits
  // of a float; the same turned by `ASKEW_`, and whether it is told; what either leaves out. The third's
  // last: 1 where it is a moon that would hide it, 0 where the world's own edge does. The fourth's last: how much of its glare's hard middle is taken away, as but a part of
  // it is over that edge.
  under: vec4i,
  askew: vec4i,
  rest: vec4f,
  askew_rest: vec4f,
  // Its own glare out in space (halo.wgsl), five rows, in degrees as it is seen: how strong by its disc (0: there is none), half as strong so far out, how fast it goes, from how
  // far off its middle; its colour, and how white it is at first; its colour farther out, and how strong the long points over its poles; how much sooner it is gone across its
  // poles and along them, how long those points are and how wide they begin; its broken shells: how strong, how far out, how thick (under 0: an even haze to there).
  halo: array<vec4f, 5>,
  // Its spots' places, ways too, and their radii.
  spots: array<vec4f, 14>,
}
struct SunFaces {
  // What makes white what they light, for an eye used to them.
  white: vec4f,
  // What each one's glare in the eye is held under; 0: nothing holds it.
  held: vec4f,
  // The sky's own glow is held past the first, by no more than the second in all; what is lit out there past the third, by no more than the fourth.
  glow: vec4f,
  // The strongest other sun, for what it lights from its own side (falls/suns.wgsl): the way to it as the land lies, 1 where its picture of what stands is there, -1 where
  // it is the northern lights, half a sky wide; its
  // light, how much of it is in the sky's light as it falls on level ground (1 in an air's reach, 0 out in space).
  besideTo: vec4f,
  beside: vec4f,
  sun: array<SunFace, 3>,
}
@group(3) @binding(129) var<uniform> suns_: SunFaces;

fn whitened_(x: vec3f) -> vec3f { return x * suns_.white.xyz; }

// How much of a light a face takes, by the cosine between them: of one half a sky wide (`soft`), some on what is turned a little from its middle too.
fn besideFaces_(turned: f32, soft: f32) -> f32 {
  return max(turned + 0.6 * soft, 0.0) / (1.0 + 0.6 * soft);
}
