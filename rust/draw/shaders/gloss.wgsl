//! uses: bound, falls, made/blocks, mirrored

// A waxed leaf's sheen (docs/rust-plan/22-how-plants-look, PL8): what its skin gives back of the sky, the trees and the star, by the one rule of all that shines (mirrored).
// `flat_only_`: laid flat (a mat of what creeps), its corners' ways alone.
// Near alone, and soft: a leaf is a little rough, so no point of light jumps from one frame to the next.

// How much wax a leaf of material `mat` has, its species' own as `own`: a climber's by what it is; none on what is no leaf (`foliage`).
fn waxOf_(mat: i32, own: f32, foliage: f32) -> f32 {
  return foliage * select(select(own, 0.3, mat == 66), 0.4, mat == 65);
}
// `c`, the leaf in its light, with its sheen. `mass`: its crown's way out there, `leaf` the same leant by its folds; `way`: from the eye; `ao`, `open_` as `litTree` has them.
fn waxed_(c: vec3f, l: Falls_, at: vec3f, mass: vec3f, leaf: vec3f, way: vec3f, wax: f32, ao: f32, open_: f32, flat_only_: bool) -> vec3f {
  let much: f32 = wax * (1.0 - smoothstep(16.0, 40.0, length(at - fr.u_eyeAt)));
  if (much <= 0.01) {
    return c;
  }
  // (The leaf's own plane more than its crown's: a sheen is seen on the leaves that lie so, not as a rim round the crown.)
  let flat_: vec3f = cross(dpdx(at), dpdy(at));
  let own: vec3f = flat_ / max(length(flat_), 1e-9);
  let v: vec3f = -way;
  let n: vec3f = normalize(select(0.7, 0.0, flat_only_) * select(-own, own, dot(own, v) > 0.0) + 0.6 * mass + 1.4 * (leaf - mass));
  // (Under a wood's own roof, less of the sky.)
  let slant: f32 = 1.0 - clamp(dot(n, v), 0.0, 1.0);
  let back: f32 = much * (0.03 + 0.17 * slant * slant * slant * slant);
  let to: vec3f = reflect(way, n);
  let seen: vec3f = mix(l.ground, overSeen_(l, at, to, skyRough_(to, l.ambient)) * (1.0 - 0.6 * woodsAbout_(at)), smoothstep(-0.15, 0.15, to.y));
  let half_: vec3f = normalize(v + l.to);
  let glint: f32 = 2.2 * pow(max(dot(n, half_), 0.0), 26.0) * max(dot(n, l.to), 0.0);
  let shows: f32 = 0.04 + 0.96 * pow(1.0 - clamp(dot(v, half_), 0.0, 1.0), 5.0);
  return c * (1.0 - back) + seen * back * mix(0.25, 1.0, ao) + l.direct * open_ * much * shows * glint;
}
