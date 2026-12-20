//! uses: means

// Each point the mean of the 2 by 2 over it.
@fragment
fn pixels(@builtin(position) at: vec4f) -> Means {
  return means_(at, 2);
}
