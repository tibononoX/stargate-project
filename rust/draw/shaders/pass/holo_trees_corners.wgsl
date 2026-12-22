//! uses: bound, trees, holo, made/pass_shady_corners

// A tree of the hologram by its middle level's corners, read as the sun's map reads them (`made/pass_shady_corners`): its foot where the hologram puts
// it (points, in the block's frame), its reach from it turned onto the block's ways and as many points a metre as the block, as high as the block
// eases it (its share, `a_how.y`); whether it stands in the jumper's room (`a_how.z`).
@vertex
fn corners(c: Corner) -> HoloLeaf {
  p_at = c.p_at;
  p_normal = c.p_normal;
  p_colour = c.p_colour;
  p_uv = c.p_uv;
  a_place = c.a_place;
  a_how = c.a_how;
  a_how2 = c.a_how2;
  tr = treesOf[c.which];
  main_();
  let off = v_at - c.a_place.xyz;
  let w = holo.ways;
  let lift = max(c.a_how.y, 0.05);
  let place = c.a_place.xyz + w.z * vec3f(-w.y * off.x + w.x * off.z, lift * off.y, w.x * off.x + w.y * off.z);
  let n = spin(v_normal, c.a_how.x);
  let normal = vec3f(-w.y * n.x + w.x * n.z, n.y / lift, w.x * n.x + w.y * n.z);
  return HoloLeaf(holo.see * vec4f(place, 1.0), v_mat, v_uv, v_k_shady, v_h, c.which, normal, place, c.a_how.z);
}
var<private> gl_Position: vec4f;
