//! uses: packed, packs, packs_paged

@fragment
fn pixels(in: Packed) -> Buffer {
  return paged_(in);
}
