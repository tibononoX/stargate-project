//! uses: finer, packed, packs, made/blocks, made/inputs, made/pass_pack

// The coarsest pieces, wide on the screen from far out: their finer relief worked out where it is seen, a page's points being wider than a pixel.
@fragment
fn pixels(in: Packed) -> Buffer {
  ownOf_(in);
  g_lie = v_lie;
  let finer: Finer = finer_(v_depth, max(length(fwidth(v_at.xz)) * 0.7, 0.0005));
  return withFiner_(finer.slopes, finer.fresh);
}
