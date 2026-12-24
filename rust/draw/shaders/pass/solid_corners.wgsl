//! uses: solids

// A corner of a solid by its corners (the jumper, the gate): its part put where that part is, the whole where it stands.
@vertex
fn corners(@location(0) at: vec3f, @location(1) out: vec3f, @location(2) part: f32, @location(3) which: u32) -> SolidSeen {
  let k = u32(solidOf[which].how.y + part + 0.5);
  let on = solidParts[k].at;
  let stood = solidOf[which].stood;
  let own = on * vec4f(at, 1.0);
  let place = (stood * own).xyz;
  let n = (stood * vec4f((on * vec4f(out, 0.0)).xyz, 0.0)).xyz;
  let light = solidParts[k].light;
  let grows = solidOf[which].grows;
  let along = select(clamp(dot(own.xyz, grows.xyz) + grows.w, 0.0, 1.0), clamp(length(own.xz) / 1.42, 0.0, 1.0), all(grows.xyz == vec3f(0.0)));
  var seen = solidOf[which].seen * vec4f(place, 1.0);
  // (A line a hair before the faces it is the edge of.)
  seen.z -= light.w * 0.00001 * seen.w;
  return SolidSeen(seen, n, solidOf[which].eye.xyz - place, solidParts[k].colour, light, along, which);
}
