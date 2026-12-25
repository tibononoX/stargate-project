//! uses: bound, made/airNear, made/blocks, made/crowns, made/flora, falls/lamps, world

// What the grass's passes share, today's game's as it was made into made/grassy, ours since 2026-12-22 and made anew by the plant maker's slice 1:
// a world's own kinds of grass, their numbers in its block (`grassRow`), which of them a tuft is of by its cover, its wood and its summer
// (`grassKindOf`), how its blades and cards are lit, and how much of its ground's colour and of straw a card is seen as so steeply (`seenBy_`).

const LOOK22_: mat3x3f = mat3x3f(0.110832549, -0.00648548244, -0.00444562537, 0.00594378023, 0.110231096, -0.0126275875, 0.00514747938, 0.0123581150, 0.110301675);

var<private> t_root: vec4f;

var<private> t_form: vec4f;

var<private> t_tone: vec4f;

var<private> t_lie: vec4f;

// How much of its light a sward's blades have, from their foot (up 0) to their tips: tall thick grass lets little down to its foot, a lawn most of it
// (docs/rust-plan/22-how-plants-look, PL4). One rule for the blades near and the cards.
fn swardLit_(tall: f32, thick: f32, up: f32) -> f32 {
  let shut_: f32 = smoothstep(0.08, 0.7, tall) * clamp(1.6 * thick, 0.0, 1.0);
  return mix(mix(0.72, 0.30, shut_), 1.12, pow(up, mix(1.0, 0.8, shut_)));
}

fn summerHere(high: f32) -> f32 {
  return fr.u_here.x - fr.u_here.z * high;
}

fn grassyHere(high: f32) -> f32 {
  return smoothstep(0.35, 1.3, fr.u_here.y / fr.u_here.w) * smoothstep(3.0, 7.0, summerHere(high));
}

// How each cover's trees stand, alone (cover.ts STANDS; standHere has them by their shares, and where a place lies).
fn standOf_(i: i32) -> vec3f {
  return select(select(select(select(select(select(select(select(select(select(select(select(vec3f(0.0, 0.0, 1.0), vec3f(1.00, 0.00, 0.62), i == 29), vec3f(1.00, 0.00, 0.80), i == 27), vec3f(1.00, 0.00, 0.60), i == 26), vec3f(1.00, 0.00, 0.72), i == 25), vec3f(1.00, 0.00, 0.78), i == 23), vec3f(1.00, 0.00, 0.50), i == 22), vec3f(1.00, 0.00, 0.70), i == 21), vec3f(1.00, 0.00, 0.74), i == 20), vec3f(1.00, 1.00, 0.76), i == 8), vec3f(1.00, 0.00, 2.00), i == 7), vec3f(1.00, 0.00, 0.74), i == 4), vec3f(1.00, 0.00, 0.78), i == 3);
}

// A world's own grass (forms::grass::genes `Grass::rows`): row `r` of its kind `k`. 0: tall, thick, clumps, wide; 1: lean, heads, dead, blades
// shown of six; 2: tint, taper; 3: straw, twist; 4: heads' colour, head; 5: section, rolls, awns, family; 6, 7: seen so steeply, shade, habit.
fn grassRow(k: i32, r: i32) -> vec4f {
  return world_.grassKinds_[clamp(k, 0, 15) * 8 + r];
}

// Which of its world's kinds a tuft of a cover is, -1 none: under its trees (as much as its wood is), its cover's kind of the shade; elsewhere
// one of its cover's four slots whose summers hold the tuft's own, their edges soft over some 3 degrees, picked by their shares off `patches` (a
// noise some metres across, 0 to 1), so that kinds grow in patches, not tuft by tuft; past every slot's summers, its slot of the largest share.
fn grassKindOf(cover: i32, wood: f32, summer: f32, patches: f32, chance: f32) -> i32 {
  let shade: i32 = i32(world_.grassShade_[cover / 4][cover % 4] + 0.5) - 1;
  if (shade >= 0 && fract(chance * 23.3) < wood) {
    return shade;
  }
  var weights: vec4f = vec4f(0.0);
  var kinds: vec4i = vec4i(-1);
  var best: i32 = -1;
  var most: f32 = 0.0;
  for (var s: i32 = 0; s < 4; s++) {
    let slot: vec4f = world_.grassSlots_[cover * 4 + s];
    if (slot.x < 0.5) {
      continue;
    }
    kinds[s] = i32(slot.x + 0.5) - 1;
    weights[s] = slot.y * smoothstep(slot.z - 1.5, slot.z + 1.5, summer) * (1.0 - smoothstep(slot.w - 1.5, slot.w + 1.5, summer));
    if (slot.y > most) {
      most = slot.y;
      best = kinds[s];
    }
  }
  var pick: f32 = clamp(patches, 0.0, 0.999) * dot(weights, vec4f(1.0));
  for (var s: i32 = 0; s < 4; s++) {
    if (weights[s] > 0.0) {
      pick -= weights[s];
      if (pick < 0.0) {
        return kinds[s];
      }
    }
  }
  return best;
}

fn comes(off: f32, a: f32, b: f32, chance: f32) -> f32 {
  return smoothstep(0.0, 1.0, (off - mix(a, b, 0.5 * chance)) / max(0.5 * (b - a), 0.001));
}

fn woodedOf(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.4, i == 31), 0.6, i == 29), 1.0, i == 27), 0.12, i == 26), 0.7, i == 25), 0.5, i == 24), 1.0, i == 23), 0.02, i == 22), 0.35, i == 21), 1.0, i == 20), 0.1, i == 16), 1.0, i == 8), 0.25, i == 7), 1.0, i == 4), 1.0, i == 3);
}

fn plantsOf(cover: i32, north: f32) -> vec3f {
  let i: i32 = cover * 3;
  return mix(fr.u_tones[i + 96], fr.u_tones[i], north);
}

var<private> v_thin_blades: f32;

// The ground's lie under it (what it is lit by, as its ground); how much of it is there so far from the eye.
var<private> v_ground_blades: vec3f;

var<private> v_fade: f32;

var<private> v_air_blades: vec4f;

var<private> v_shine_blades: vec4f;

const v_kind_blades: i32 = 6;

fn faded(cover: f32) -> f32 {
  return select(cover * v_fade * 1.25 - 0.25 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715)))), cover, v_fade >= 1.0);
}

// Its place in its picture, and which; how much of its picture's light and dark shows.
var<private> v_card: vec3f;

var<private> v_grain: f32;

// How much of its ground's colour and of straw its grass is seen as, so steeply (grassSeen.ts): the flat colour it melts into far off.
var<private> v_seen: vec2f;

var<private> v_ground_cards: vec3f;

var<private> v_air_cards: vec4f;

var<private> v_shine_cards: vec4f;

fn seenBy_(kind: i32, up: f32) -> vec2f {
  let low: vec4f = grassRow(kind, 6);
  let a: vec2f = mix(low.xy, low.zw, clamp((up - 0.19) / 0.41, 0.0, 1.0));
  return mix(a, grassRow(kind, 7).xy, clamp((up - 0.6) / 0.4, 0.0, 1.0));
}

// (A card: its tuft lit as blades are.)
const v_kind_cards: i32 = 6;

var<private> v_thin_cards: f32;

