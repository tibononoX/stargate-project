//! uses: holo

// Its pixel as it was laid, gone toward the block's rim.
@fragment
fn pixels(in: HoloFlat) -> @location(0) vec4f {
  let there = holoThere_(in.place);
  if (there <= 0.0) {
    discard;
  }
  return in.colour * there;
}
