//! uses: whiten

// All white over the view, so much of it (today's cleared canvas over the page: `there`).
@fragment
fn pixels() -> @location(0) vec4f {
  return vec4f(whitened.x);
}
