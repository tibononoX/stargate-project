//! uses: cutaway

// A spot of its rooms, where they are not cut away: over the cut, past their walls, and what looks down (their ceilings, the walls' upper parts) are left out, so that nothing before hides what is
// behind it.
@fragment
fn pixels(in: CutSeen, @builtin(front_facing) front: bool) -> @location(0) vec4f {
  let rooms = in.what < 1.5;
  if (in.place.y > cut.how.y || (rooms && (abs(in.place.x) > cut.how.z || !front))) {
    discard;
  }
  return vec4f(cutFold_(in.way), in.place.y, 2.0 * floor(in.what + 0.5) + in.bright);
}
