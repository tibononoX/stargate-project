//! uses: means

// Each point the mean of the 4 by 4 over it.
@fragment
fn pixels(@builtin(position) at: vec4f) -> Means {
  return means_(at, 4);
}
