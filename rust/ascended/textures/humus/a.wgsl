//! uses: bound, made/blocks, textures/painting, textures/leaf
// Its colours by the scale.

// Forest mould: dark soft crumbs, what is left of rotted leaves flat among them, a fine root here and there; its second face, broad.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 1181, 0.9, 0.8, 0.3);
  }
  let low: f32 = swells_(uv, 3, 1191, 3);
  let at: vec2f = bent_(uv, 0.005, 24, 1193);
  let a: Laid_ = things_(at, 19, 1195, Things_(0.8, 0.35, 1.25, 1.9, 1.4, 7, 0.8, 0.75, 0.2, 0.3, 2.0, 0.16, vec3f(0.35, -0.3, 0.2), 4, 0.35));
  let b: Laid_ = things_(at, 46, 1197, Things_(0.95, 0.5, 1.3, 1.5, 1.3, 6, 0.8, 0.85, 0.15, 0.3, 2.0, 0.2, vec3f(0.6, -0.4, 0.1), 4, 0.35));
  let crumbs: f32 = max(rests_(a, 19, 0.4), rests_(b, 46, 0.26));
  let id: f32 = select(b.id, a.id, rests_(a, 19, 0.4) >= crumbs);
  let l: Pile_ = piled_(uv, 13, 1201, 1, 0.4, 1.0);
  let root: Strand_ = strands_(bent_(uv, 0.02, 8, 1205), 6, 1207, Strands_(0.4, 3.0, 0.045, 0.7, 0.0, 0.6));
  let fine: f32 = swells_(uv, 60, 1209, 3);
  // (Leaves half sunk in it: gone where the crumbs stand higher.)
  let leaf: f32 = step(1e-4, l.h) * smoothstep(-0.02, 0.05, 0.16 + 0.12 * l.curl - 0.6 * crumbs);
  let is: f32 = step(1e-4, root.h);
  let bare: f32 = 0.36 + 0.1 * low + 0.12 * fine + 0.14 * (id - 0.5) * smoothstep(0.0, 0.05, crumbs) - 0.14 * max(a.foot, 0.5 * b.foot) + 0.1 * crumbs;
  return vec2f(mix(mix(bare, 0.47 + 0.16 * (l.id - 0.5) + 0.07 * l.vein - 0.1 * l.under + 0.08 * fine, 0.85 * leaf), 0.58 + 0.1 * (root.id - 0.5), 0.8 * is),
    clamp(0.2 + 0.18 * low + 0.07 * fine + max(crumbs, max(leaf * (0.12 + 0.1 * l.curl), is * (0.1 + 0.2 * root.h))), 0.0, 1.0));
}
