//! uses: made/blocks

// A world's own stones on the card (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md): each kind's numbers by its thing's number, eight rows
// a kind, as draw/src/stones.rs `Kinds` tells them (none: its ball 0, drawn nowhere). Its ball for a stone 1 m across (its middle over its foot, how far
// round); its colour, and whether that is times its world's rock's; how it is turned and how far aslant it comes to rest, its sheen, its polish; its varnish, the salt at its foot, its streaks, its flutes; its scratches, how pale its breaks, its lichens, its moss; its lichens'
// two colours, each with one of its world's two mosses' (stones/grown `unpacked_`); which pictures it wears (stones/faced `faceOf_`, `rockOf_`).
struct StoneKinds { rows: array<vec4f, 512> }
@group(3) @binding(117) var<uniform> stoneKinds: StoneKinds;

fn stoneTold_(kind: i32, k: i32) -> vec4f { return stoneKinds.rows[8 * clamp(kind, 0, 63) + k]; }

// How much of an edge a corner of its model is, and its side's own way out (none: a worn stone's), of the one number that tells both
// (forms/src/rocks/whole.rs `edged`): whole as it is, a half added to one so large would round it up.
fn stoneEdge_(told: f32) -> f32 { return f32(i32(told) & 255) / 255.0; }
fn stoneSide_(told: f32) -> vec3f {
  let way: i32 = i32(told) >> 8u;
  if (way == 0) {
    return vec3f(0.0);
  }
  let p: vec2f = (vec2f(f32(way & 255), f32(way >> 8u)) - 1.0) / 127.0 - 1.0;
  let deep: f32 = 1.0 - abs(p.x) - abs(p.y);
  let back: f32 = max(-deep, 0.0);
  return normalize(vec3f(p - select(vec2f(-back), vec2f(back), p >= vec2f(0.0)), deep));
}

// Whether a kind is of ice (stones/ice.wgsl; its last row: forms::rocks::looks `ICE_BEDS`, where a rock tells how it lies in layers); whether it stands, or fell;
// whether it is old and grey, where there is no air; how much of its ground's colour is in what fell, the smaller the more (`r` its ball's half width, m).
fn isIced_(kind: i32) -> bool { return (i32(stoneTold_(kind, 7).w + 0.5) >> 3u) == 6; }
fn icedStands_(kind: i32) -> bool { return stoneTold_(kind, 4).x > 0.5; }
fn icedOld_(kind: i32) -> bool { return stoneTold_(kind, 4).y < 0.5; }
fn icedGround_(r: f32) -> f32 { return 0.62 * (1.0 - 0.55 * smoothstep(0.5, 1.7, r)); }

// A kind and its model's level in the number a stone lying is told by: 0 to 63 its kind, then 64 for its middle level.
fn stoneKind_(own: f32) -> i32 { return i32(own + 0.5) & 63; }
fn stoneLevel_(own: f32) -> i32 { return i32(own + 0.5) >> 6u; }
// How far its whole model has given way to its middle level, so many pixels across (desk/src/stones.rs `LEVELS`).
fn stoneLess_(px: f32) -> f32 { return clamp((130.0 - px) / 8.0, 0.0, 1.0); }
// The same of its middle level and its picture (what is listed, desk/src/lying.rs: its picture under 28 pixels, its model over 22).
fn stoneGone_(px: f32) -> f32 { return clamp((24.0 - px) / 2.0, 0.0, 1.0); }

// From its own frame to the world's: turned, then laid as its ground lies (g: its way up), as its kind came to rest. Any way; the bedrock itself all
// alike, half as steep as its ground; a river's down its slope, dipping up it; a fallen one's length down its slope, either end first; a tower of ice upright, a seventh
// as steep as its ground. Every other one but the bedrock (by the last bit of its turn, one of 1024) its form's mirror image, across it, its dip as it was: twice the
// shapes for nothing. A CHANGE TO THIS IS A CHANGE TO sim/src/met.rs `laid`: whoever walks meets it where it is drawn.
fn stoneLaid_(kind: i32, turn_in: f32, g_in: vec3f) -> mat3x3f {
  let how: vec4f = stoneTold_(kind, 2);
  let turned: i32 = i32(how.x + 0.5);
  var turn: f32 = turn_in;
  var g: vec3f = g_in;
  if (turned == 1) {
    g = normalize(g + vec3f(0.0, 1.0, 0.0));
    turn *= 0.05;
  } else if (turned == 4) {
    g = normalize(g + vec3f(0.0, 6.0, 0.0));
  } else {
    if (how.y > 0.0) {
      g = normalize(g + how.y * vec3f(sin(7.0 * turn), 0.0, cos(7.0 * turn)));
    }
    if (turned > 1) {
      let slope: f32 = length(g_in.xz) / g_in.y;
      let off: f32 = (turn_in / 3.1415927 - 1.0) * mix(0.14, 1.0, 1.0 - smoothstep(0.02, 0.12, slope));
      turn = select(0.0, atan2(g_in.z, g_in.x), slope > 1e-5) + 3.1415927 * off + select(0.0, 3.1415927, turned == 3 && fract(turn_in * 5.0) > 0.5);
    }
  }
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  let x: vec3f = normalize(vec3f(g.y, -g.x, 0.0));
  let side: f32 = select(1.0, -1.0, turned != 1 && (i32(turn_in * 162.97466 + 0.5) & 1) == 1);
  return mat3x3f(x, g, cross(x, g)) * mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s * side, 0.0, c * side);
}

// Its own colour before anything is laid on it: its rock's as written, or its world's rock's, made its own; on a flow and its ash the flow's (as `tintOf`).
fn stoneColour_(kind: i32) -> vec3f {
  let c: vec4f = stoneTold_(kind, 1);
  return c.xyz * select(vec3f(1.0), fr.u_rock, c.w > 0.5);
}
