//! uses: bound, afar, dots, dots_told, made/pass_dots_corners, shaped

// A tree standing far, seen as a dot: all it can know worked out here, once a tree, for the four corners of its square to read (draw/src/dotted.rs).
@vertex
fn corners(f: Far, @builtin(instance_index) which: u32, @location(8) moved: vec4f) -> Telling {
  a_place = fallen_(movedOn_(f.a_place, moved));
  a_how = f.a_how;
  a_ground = turnedOn_(f.a_ground, moved);
  a_which = f32(f.which);
  // (Its lower level's square, or its upper's: drawn apart. And where its tile's begin, all in the draw's own number.)
  a_copy = f32(f.corner & 1u);
  main_();
  if (all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    return Telling(gl_Position, vec4u(0u), v_its, v_light, vec4u(0u));
  }
  // (Its chance's part of it, then the lower level's or the upper's: its square as much smaller, by its side's root, as it covers less, about its
  // middle. Wholly kept, as all are short of the thinning: as it was.)
  let part: f32 = v_kept * select(1.0 - v_upper, v_upper, a_copy > 0.5);
  let px: f32 = v_px * select(sqrt(part), 1.0, part >= 1.0);
  // (A tree standing as its model's mirror image shows its picture turned over, left to right of its own up: its lit side was away from the sun. A group's
  // picture is no one tree's. Told by its width under 0.)
  let turned: bool = shape_(a_how.x).x < 0.0 && (v_group.x & 1u) == 0u;
  let at: vec4f = vec4f(gl_Position.xyw, select(px, -px, turned));
  let n: u32 = (f.corner >> 1u) + which;
  let on: vec2f = (vec2f(vec2u(n % DOTTED_.x, n / DOTTED_.x)) + 0.5) / vec2f(DOTTED_);
  return Telling(vec4f(2.0 * on.x - 1.0, 1.0 - 2.0 * on.y, 0.5, 1.0), bitcast<vec4u>(at), v_its, v_light, vec4u(bitcast<u32>(v_tone), bitcast<u32>(v_rods), v_group));
}
var<private> gl_Position: vec4f;
