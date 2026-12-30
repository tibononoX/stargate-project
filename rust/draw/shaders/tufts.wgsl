//! uses: made/blocks

// The grass's tufts, their numbers worked out once a frame by the card (today's `TUFT_VS`), each patch's on its ground: a table of a patch's tufts
// (where each stands in it, its turn, its order among them), the patches in view (their 48 numbers each: `world::turf`), by bands (near to far:
// where each band's patches begin, how many they are, how many tufts of each are worked out, where its tufts are written), and every tuft's
// numbers, which the blades read one a tuft.
struct Tufting { u_far: f32 }
var<private> tf: Tufting;
struct Patch { corner: vec4f, toGrid: vec4f, g: array<vec4f, 10> }
struct Tuft { root: vec4f, form: vec4f, tone: vec4f, lie: vec4f }
struct Bands { first: vec4u, count: vec4u, each: vec4u, from_: vec4u }
@group(3) @binding(60) var<storage, read> tuftTable: array<vec4f>;
@group(3) @binding(61) var<storage, read> patchesOf: array<Patch>;
@group(3) @binding(62) var<uniform> bands: Bands;
@group(3) @binding(63) var<storage, read_write> tuftsOf: array<Tuft>;
// Where someone walks through it, and where they went these last seconds (world::moment::trodden): each place's x, its ground's height, z, how long
// ago (s; under 0, none), the first where they stand now.
// Then where the land under it is open, a cave's mouth, a hole in its roof (draw/src/caves.rs `Gap`).
struct Trodden { at: array<vec4f, 16>, gaps: array<Gap, 8> }
struct Gap { at: vec4f, way: vec4f, sides: array<vec4f, 16> }
@group(3) @binding(114) var<uniform> trodden: Trodden;

// A blade's corner (where its blade stands in its tuft and how it is turned; which side of it, how far up it, which blade, its chance), then its
// tuft's numbers; and what a corner passes to its pixels.
struct Blade {
  @location(0) a_root: vec3f,
  @location(1) a_blade: vec4f,
  @location(2) a_tuftRoot: vec4f,
  @location(3) a_form: vec4f,
  @location(4) a_tone: vec4f,
  @location(5) a_lie: vec4f,
}
struct Bladed {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_out: vec3f,
  @location(2) v_color: vec4f,
  @location(3) v_ground: vec4f,
  @location(4) v_air: vec4f,
  @location(5) v_shine: vec4f,
  @location(6) v_blue: vec3f,
  @location(7) v_orange: vec3f,
  // (On a seed stem's head: how far aside its stalk, how far up it; its form (0: a blade), its own share, the same all over it, or a hair's own would change
  // from a pixel to the next: grass/heads.wgsl.)
  @location(8) v_head: vec2f,
  @location(9) @interpolate(flat) v_form: vec2f,
}

// The grass far off: cards of painted tufts, in rings each twice as far out. Each card's own numbers as the processor tells it (where it stands, its
// ground's height there, how wide it is; its ground's slope, its covers), in a list; which of them are to be worked out this frame (each cell's
// first card and how many it has); and their tufts' numbers, kept: the same sixteen as a near tuft's.
struct Card { far0: vec4f, far1: vec4f }
struct Faring { cells: u32 }
@group(3) @binding(64) var<storage, read> cardsOf: array<Card>;
@group(3) @binding(65) var<storage, read> farWork: array<vec2u>;
@group(3) @binding(66) var<uniform> faring: Faring;
@group(3) @binding(67) var<storage, read_write> farTuftsOf: array<Tuft>;
// What each ring's cards are told: where it comes and where it goes (m: from, to, then from, to); then which of its grass's pictures it is drawn
// with, how deep its patches are, and under how much cover a pixel of it is left out. The ring a card is of is read off its width.
struct Carding { u_ring: vec4f, u_picture: f32, u_deep: f32, u_cut: f32 }
var<private> crd: Carding;
struct Cardings { rings: array<vec4f, 8>, pictures: array<vec4f, 8> }
@group(3) @binding(68) var<uniform> cardings: Cardings;
@group(3) @binding(69) var u_cards: texture_2d_array<f32>;
fn lookHere_u_cards(p: vec3f, bias: f32) -> vec4f { return textureSampleBias(u_cards, held, p.xy, i32(round(p.z)), bias); }
fn ringOf_(wider: f32) -> u32 { return u32(clamp(floor(log2(wider / 0.8) + 1e-4), 0.0, 7.0)); }
fn cardingOf_(ring: u32) -> Carding { return Carding(cardings.rings[ring], cardings.pictures[ring].x, cardings.pictures[ring].y, cardings.pictures[ring].z); }

// A card's corner (which side, how far up), then its tuft's numbers; and what a corner passes to its pixels.
struct CardIn {
  @location(0) a_corner: vec2f,
  @location(2) a_tuftRoot: vec4f,
  @location(3) a_form: vec4f,
  @location(4) a_tone: vec4f,
  @location(5) a_lie: vec4f,
}
struct Carded {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_out: vec3f,
  @location(2) v_color: vec4f,
  @location(3) v_card: vec3f,
  @location(4) v_seen: vec3f,
  @location(5) v_ground: vec3f,
  @location(6) v_air: vec4f,
  @location(7) v_shine: vec4f,
  @location(8) v_blue: vec3f,
  @location(9) v_orange: vec3f,
  @location(10) @interpolate(flat) ring: u32,
}
