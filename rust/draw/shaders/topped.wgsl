// A corner of the sea's moved top, as its pixels have it: from the eye, m, along its axes; where it lay before its waves moved it, and how far they raised it, m.
struct Topped {
  @invariant @builtin(position) at: vec4f,
  @location(0) rel: vec3f,
  @location(1) laid: vec3f,
}
