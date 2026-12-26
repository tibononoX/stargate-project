//! uses: bound, finer, packed, made/inputs

var<private> v_at: vec3f;

// A quarter's finer relief, as each point of its page sees it.
@fragment
fn pixels(in: Packed) -> Finer {
  taken_(in);
  v_at = in.at_k.xyz;
  g_lie = v_lie;
  g_L = length(fwidth(v_at.xz)) * DENSE_;
  return finer_(round(in.along_.w), max(g_L * 0.7, 0.0005));
}
