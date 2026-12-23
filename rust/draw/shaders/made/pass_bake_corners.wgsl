// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

var<private> v_at: vec3f;

fn main_() {
  v_normal = p_normal.xyz;
  v_colour = (p_colour.xyz * 2.0 - 1.0);
  v_at = (p_at.xyz * tr.u_fit.w + tr.u_fit.xyz);
  v_mat = i32(vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).x + 0.5);
  v_uv = vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).yz;
  v_k_bake = clamp((vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).x - floor(vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).x + 0.5)) / 0.449, 0.0, 1.0);
  var q: vec3f = bk.u_offset + turnedBy((p_at.xyz * tr.u_fit.w + tr.u_fit.xyz) * bk.u_size, bk.u_turn);
  q.y += dot(bk.u_lean, q.xz - bk.u_offset.xz) * max(bk.u_lies, 1.0 - smoothstep(0.0, 1.5, (p_at.xyz * tr.u_fit.w + tr.u_fit.xyz).y * bk.u_size));
  if (bk.u_pass == 1) {
    q = shadowOn(q, bk.u_sunWorld);
  }
  gl_Position = bk.u_view * vec4f(q, 1.0);
}
