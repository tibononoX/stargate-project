//! uses: made/blocks

// The things of a world's own kinds, made from its seed (the plant maker's, docs/plant-maker-plan/08: its low cacti first): kinds 43 to 63 of a
// thing's word, after today's 43, each its numbers as its world made them (draw/src/sown.rs, told by desk/src/sown.rs): its ball for a model a
// metre high (its middle over its foot, how far round); what its model is drawn times, how it is turned (0 any way; 1 its tip to the sun's side, a
// barrel's; 2 its faces east and west, a prickly pear's), by how much it strays from that (radians, one standard deviation); its look far off now
// in each half of the planet, as today's plants' (`u_plantLooks`). A kind its world has not: its ball 0, drawn nowhere.
const SOWN_AT: i32 = 43;
struct SownKinds { balls: array<vec4f, 21>, own: array<vec4f, 21>, looks: array<vec4f, 42> }
@group(3) @binding(116) var<uniform> sownKinds: SownKinds;

// Which of them a kind is.
fn sownOf(kind: i32) -> i32 { return clamp(kind - SOWN_AT, 0, 20); }

// From its own frame to the world's: upright, turned by its own share (`turn`, 0 to 2π, as any thing's); one that faces a way turned to it within
// its spread, the north read off the way the shaded side faces (`u_shady`, nothing by the equator: there it is turned any way). Its share read as a
// logistic's (its spread one standard deviation); a pad's either way round.
fn sownLaid(i: i32, turn_in: f32) -> mat3x3f {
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
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  return mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
}
