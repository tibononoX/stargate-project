//! uses: holo

// Its pixel as it was laid, none past the block's sides.
@fragment
fn pixels(in: HoloFlat) -> @location(0) vec4f {
  if (holoOff_(in.place)) {
    discard;
  }
  return in.colour;
}
