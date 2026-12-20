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
}
