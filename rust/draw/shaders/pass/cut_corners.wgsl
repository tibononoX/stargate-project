//! uses: cutaway

// A corner of the ship, from over the middle of what is seen of it: its nose to the right, port up.
@vertex
fn corners(@location(0) at: vec3f, @location(1) out: vec3f, @location(2) colour: vec3f, @location(5) which: u32) -> CutSeen {
  let part = cutParts[which];
  let place = (part.at * vec4f(at, 1.0)).xyz - vec3f(0.0, cut.how.x, 0.0);
  let off = CUT_HIGH_ - place.y * part.own.y;
  // (Ten metres under its floor to ten over it are within its depth, the nearest the least.)
  let seen = vec4f((place.zx - cut.see.xy) * cut.see.zw * CUT_HIGH_, (0.5 + 0.05 * (off - CUT_HIGH_)) * off, off);
  return CutSeen(seen, place, (part.at * vec4f(out, 0.0)).xyz, clamp(1.6 * dot(colour, vec3f(0.3, 0.55, 0.15)), 0.05, 1.0), part.own.x);
}
