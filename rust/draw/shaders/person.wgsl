// The person one plays (forms::person, sim::person): his bones' places, the chart's shift, how much of him there is how many dots a metre the picture of what is worn has (draw/src/person.rs).
@group(3) @binding(100) var<uniform> prs: Person;
struct PersonCorner {
  @location(0) a_at: vec3f,
  @location(1) a_out: vec3f,
  @location(2) a_color: vec3f,
  @location(3) a_paint: vec4f,
  @location(4) a_look: vec2f,
  @location(5) a_joints: vec4u,
  @location(6) a_shares: vec4f,
  @location(7) a_on: vec2f,
}
// The same in the sun's map, and where it is.
struct PersonShaded {
  @invariant @builtin(position) at: vec4f,
  @location(0) p: vec3f,
}
struct PersonSeen {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_out: vec3f,
  @location(2) v_color: vec3f,
  @location(3) v_paint: vec4f,
  @location(4) v_look: vec2f,
  @location(5) v_air: vec4f,
  @location(6) v_shine: vec4f,
  @location(7) v_on: vec2f,
}
