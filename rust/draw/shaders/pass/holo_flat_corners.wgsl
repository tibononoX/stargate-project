//! uses: holo

// A flat face of the hologram (its ground, its depth alone; what stands by a solid of its form), laid by desk in the block's frame, lit there.
@vertex
fn corners(@location(0) at: vec4f, @location(1) colour: vec4f) -> HoloFlat {
  return HoloFlat(holo.see * vec4f(at.xyz, 1.0), at.xyz, colour);
}
