//! uses: blooms, made/blocks

// The things of a world's own kinds, made from its seed (the plant maker's, docs/plant-maker-plan/08: its low cacti, its mushrooms, its bushes, its small plants): kinds 43 to 63
// of a thing's word, after today's 43, and today's a maker has taken over, each its numbers as its world made them (draw/src/sown.rs, told by desk/src/sown.rs): its ball for a model a
// metre high (its middle over its foot, how far round); what its model is drawn times, how it is turned (0 any way; 1 its tip to the sun's side, a
// barrel's; 2 its faces east and west, a prickly pear's; -1 any way, lying as its ground slopes), by how much it strays from that (radians, one standard deviation), how many of it
// stand all year where there is no winter (0: every one, always; -1 as well, its flowers closing by night: opens); how many pixels wide its model still is drawn, its picture from there on, and as which of today's kinds the snow
// and the cold hide it, whether its model has levels and how many times nearer than a bush's its whole one gives way (`sownShown`); its look far off now in each half of the planet, as today's plants'
// (`u_plantLooks`), and how many stand now where there is a winter; what it glows by night there on the whole, cd/m2 by colour (glowed), and how much of its look is its flowers', where
// they are of several sorts, or under 0 how many of its heads are open (`sownHeads_`); those sorts' colours there now, eight bits each (blooms). A kind its world has not: its ball 0, drawn nowhere. Then the way the wind always
// blows to there.
struct SownKinds { balls: array<vec4f, 64>, own: array<vec4f, 64>, ways: array<vec4f, 64>, looks: array<vec4f, 128>, glows: array<vec4f, 128>, sorts: array<vec4f, 128>, lee: vec4f }
@group(3) @binding(116) var<uniform> sownKinds: SownKinds;

// Which of them a kind is.
fn sownOf(kind: i32) -> i32 { return clamp(kind, 0, 63); }
// What one near is told by: its kind, 0 to 63; then 64 for its middle level, 128 for one the wind has shaped (draw/src/sown.rs `MIDDLE`, `BLOWN`).
fn sownKind(own: f32) -> i32 { return i32(own + 0.5) & 63; }
fn sownBlown(own: f32) -> bool { return (i32(own + 0.5) & 128) != 0; }

// Whether it is what a wood, a shore or termites left (world/src/numbers/remains.rs `kind_of`): a stump, a termites' mound, driftwood, what a tree's roots
// tore up.
fn sownLeft(i: i32) -> bool { return i == 9 || i == 28 || sownEarth(i); }
// Whether that is earth: a mound's, small or big, a tree's roots'.
fn sownEarth(i: i32) -> bool { return i == 23 || i == 32 || i == 58; }

// Whether it lies as its ground does, flat on its slope: what creeps over it (world/src/numbers/creeping.rs `KIND`).
fn sownCreeps(i: i32) -> bool { return i == 63; }
// Whether near it leans as its ground does: what creeps, and cushions and moss (a round thing stood upright on a slope is cut in a clean oval by it).
fn sownLies(i: i32) -> bool { return sownCreeps(i) || sownKinds.own[i].y < -0.5; }

// Its leaves' own hue among its kind's, by its chance (0.82 to 1.16): a little yellower or bluer, as light.
fn sownHue_(chance: f32) -> vec3f {
  let t: f32 = 2.0 * fract(chance * 43.17) - 1.0;
  return vec3f(1.0 + 0.055 * t, 1.0 - 0.006 * t, 1.0 - 0.11 * t);
}

// What its flowers' sort changes of its look far off, by how light it is among its kind.
fn sownSort_(i: i32, south: i32, light: f32) -> vec3f {
  let much: f32 = sownKinds.glows[2 * i + south].w;
  if (much <= 0.0) {
    return vec3f(0.0);
  }
  return much * (sortHue_(sownKinds.sorts[2 * i + south][sortOf_(light)]) - sortHue_(sownKinds.sorts[2 * i + south].x));
}
// Its flowers' heads, where its pictures hold them apart (made/pass_sprigged): how many are open now, under 0 where they do not; and this plant's colour of them.
fn sownHeads_(i: i32, south: i32) -> f32 { return -1.0 - sownKinds.glows[2 * i + south].w; }
fn sownHead_(i: i32, south: i32, light: f32) -> vec3f { return sortHue_(sownKinds.sorts[2 * i + south][sortOf_(light)]); }

// As which of today's kinds it goes under the snow and waits for the warmth (`thereNow`): what carpets the ground as the berries (18), what stands over it
// as the thorns (22), a mushroom by its own (17), a small plant by its part.
fn sownAs(i: i32) -> i32 { return i32(sownKinds.ways[i].y + 0.5); }

// How far its model has given way to its picture, so many pixels across (as `givenWay` today's): from a quarter wider than its model is listed to down to
// that width (desk/src/lying.rs `far`), so that none is gone before its picture is there.
fn sownGiven(i: i32, px: f32) -> f32 {
  let to: f32 = max(sownKinds.ways[i].x, 1.0);
  return clamp((1.27 * to - px) / (0.27 * to), 0.0, 1.0);
}
// Of a pixel's chances, those one's model is drawn at, so many pixels across: from where it has given way to what is drawn farther (its picture, or of a
// kind that has levels, its whole model to its middle one) to where what is drawn nearer has to it.
fn sownShown(i: i32, own: f32, px: f32) -> vec2f {
  let less: f32 = clamp((150.0 - px * sownKinds.ways[i].w) / 30.0, 0.0, 1.0);
  if (sownKinds.ways[i].z < 0.5) {
    return vec2f(sownGiven(i, px), 1.0);
  }
  return select(vec2f(less, 1.0), vec2f(sownGiven(i, px), less), (i32(own + 0.5) & 64) != 0);
}

// Whether one of a kind that has a season stands now (a mushroom's, docs/plant-maker-plan/05: from its first autumn rains to its first frosts): its
// chance (0 to 1) under the share of its year where there are winters, the more the further its warmth swings (`half_`, °C), and the same all year
// where there are none; none in frost nor under snow.
fn sownNow(i: i32, south: f32, half_: f32, now: f32, snow: f32, chance: f32) -> bool {
  let steady: f32 = sownKinds.own[i].w;
  if (steady <= 0.0) {
    return true;
  }
  let share: f32 = mix(steady, sownKinds.looks[2 * i + i32(south)].w, smoothstep(2.0, 8.0, abs(half_)));
  return chance < share * smoothstep(0.0, 3.0, now) * (1.0 - snow);
}

// From its own frame to the world's: upright, turned by its own share (`turn`, 0 to 2π, as any thing's); one that faces a way turned to it within
// its spread, the north read off the way the shaded side faces (`u_shady`, nothing by the equator: there it is turned any way). Its share read as a
// logistic's (its spread one standard deviation); a pad's either way round. One the wind has shaped: its model's +x to the lee, but for a little.
fn sownLaid(i: i32, turn_in: f32, blown: bool) -> mat3x3f {
  let own: vec4f = sownKinds.own[i];
  var turn: f32 = turn_in;
  let shady: vec2f = fr.u_shady.xz;
  if (own.y > 0.5 && dot(shady, shady) > 1e-6) {
    let n: vec2f = normalize(shady);
    let share: f32 = fract(turn_in / 6.2831853);
    let pad: bool = own.y > 1.5;
    let u: f32 = clamp(select(share, fract(2.0 * share), pad), 0.01, 0.99);
    // (Its model's +z, a barrel's tip, then to the sun's side, away from the shade; a pad's ±x across that, east and west.)
    turn = atan2(n.x, -n.y) + own.z * 0.5513 * log(u / (1.0 - u)) + select(0.0, 3.1415927, pad && share >= 0.5);
  }
  if (blown && dot(sownKinds.lee.xy, sownKinds.lee.xy) > 0.01) {
    let u: f32 = clamp(fract(turn_in / 6.2831853), 0.01, 0.99);
    turn = atan2(sownKinds.lee.y, sownKinds.lee.x) + 0.12 * log(u / (1.0 - u));
  }
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  return mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
}
