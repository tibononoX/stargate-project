//! uses: bound, finer, packed, made/inputs

var<private> v_at: vec3f;

// A quarter's finer relief, as each point of its page sees it.
@fragment
fn pixels(in: Packed) -> Finer {
  v_at = in.v_at;
  v_way = in.v_way;
  v_q = in.v_q;
  v_climate = in.v_climate;
  v_shape = in.v_shape;
  v_k = in.v_k;
  v_north = in.v_north;
  g_lie = in.v_lie;
  g_L = length(fwidth(v_at.xz)) * DENSE_;
  return finer_(round(in.v_depth + in.v_abk.z), max(g_L * 0.7, 0.0005));
}
