//! uses: made/blocks

// Another world beside this one's (desk/src/beside.rs): its own scene drew it from the same eye, into its colour and its depth; laid in here
// where it is nearer than all this one has drawn, before the sky, which is drawn only where nothing is. Its depth is told as this one's is (piece.wgsl
// `placed`): so near over how far, the eye the same. Round its land, where the way passes through its air, the sky its scene drew there: its air
// as it draws it, over the stars behind; as this one's sky would have them. Those drawn beside are the sky's planets whose radius is told below
// nought (`Moment::apart`), `u_planetLight`'s w how far their air reaches, in their radii.
@group(3) @binding(105) var u_other: texture_2d<f32>;
@group(3) @binding(106) var u_otherDeep: texture_depth_2d;

struct Beside {
  @location(0) o: vec4f,
  @builtin(frag_depth) deep: f32,
}

/// Its sky's depth, round its land: nearer than nothing, farther than all.
const AIR_DEEP: f32 = 1e-30;

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> Beside {
  let p = vec2i(at.xy);
  let deep = textureLoad(u_otherDeep, p, 0);
  if (deep > 0.0) {
    return Beside(textureLoad(u_other, p, 0), deep);
  }
  // (Where it drew nothing but its sky: its air, if the way passes through that of one drawn beside; else this one's own sky.)
  let d = normalize(fr.u_way * vec3f(window, 1.0));
  let way = fr.u_frame * vec3f(d.x, d.y, -d.z);
  var through = false;
  for (var i: i32 = 0; i < 17; i++) {
    if (i >= fr.u_planetCount) {
      break;
    }
    let b = fr.u_planets[i];
    if (b.w >= 0.0) {
      continue;
    }
    let along = dot(way, b.xyz);
    let off = length(way - b.xyz * along);
    through = through || (along > 0.0 && atan2(off, along) < -b.w * max(fr.u_planetLight[i].w, 1.0));
  }
  if (!through) {
    discard;
  }
  return Beside(textureLoad(u_other, p, 0), AIR_DEEP);
}
