// How far a wood has gone from its trees, drawn, to the ground painted as they are seen from afar, by how far off it is over how far they are drawn: 0, all
// its trees; 1, its paint alone. By degrees over most of the way: the paint is as light and as green as they are, but with none of their grain, and where one
// gave way to the other over the last 1.3 km of 8 it showed as an arc, the farther the plainer from high up.
fn woodEnds_(off: f32, reach: f32) -> f32 { return smoothstep(0.35, 1.0, off / reach); }
// The same of one of its trees, `own` its own two chances: each goes at its own distance, whole till then, so that a far hill's trees thin out and are not
// blurred away together. (By a chance apart from the one it is gathered by, or those left far off would all go at once.)
fn treeEnds_(off: f32, reach: f32, own: vec2f) -> f32 { return clamp((1.2 * woodEnds_(off, reach) - fract(own.y * 431.3 + own.x * 37.9)) / 0.2, 0.0, 1.0); }
// The share of a wood's crowns the sun reaches, of all there are, `up` how steeply it comes down there and `thick` how thick the wood is: a tree's own shade
// from its neighbours (`shadeUnder`) over every chance, at three heights of a crown 9 m deep, their mean. The trees drawn by groups are lit by it, and the paint
// that goes on past them.
fn woodLit_(up: f32, thick: f32) -> f32 {
  let its: vec3f = exp(-max(vec3f(0.9, 0.55, 0.2) * 9.0 / max(up, 1e-3) - 4.0, vec3f(0.0)) / max(7.7 / max(thick, 0.02) - 4.0, 0.1));
  return (its.x + its.y + its.z) / 3.0;
}
