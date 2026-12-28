//! uses: hash, lattice, sheet

// Badlands (rust-plan/20-the-ground, part 26): a front that eats a dry plain. On one side the old plain, level and grassy, to its very rim; then the wildest relief, its sides as
// steep as clay can stand, straight, down to narrow floors; then lower ribs and wider floors; then a new flat floor with a few cones and tables left. Each way water takes cuts its
// own roof: how far from it times a slope; the land is the least of them all, and the old plain where none has reached.

// How much of a country that could have them: rain in storms and few plants, never frozen for the year, no mountain side.
fn badCountry_(mean: f32, wets: f32, steep: f32) -> f32 {
  return smoothstep(-3.0, 0.0, mean) * smoothstep(0.16, 0.3, wets) * (1.0 - smoothstep(0.95, 1.2, wets)) * (1.0 - smoothstep(0.03, 0.1, steep));
}
// How much of such a country they take, and of them its floors, its bare sides.
const BAD_SHARE_: f32 = 0.23;
const BAD_FLOOR_: f32 = 0.42;
const BAD_SIDES_: f32 = 0.42;

// How far in from their rim a place is, 0 to 1: under 0, the old plain. Fields of some 1 to 4 km, their front
// eaten in bays and tongues: bent by one size alone, they were smooth blots from 30 km up (2026-12-27).
fn badIn_(p: vec2f, px: f32) -> f32 {
  let bent: vec2f = p + 420.0 * (sheetSoft_(p, 2, 7211) - 0.5) + 170.0 * (1.0 - lost(px, 205.0)) * (sheetSoft_(p, 5, 7215) - 0.5) + 60.0 * (1.0 - lost(px, 73.0)) * (sheetSoft_(p, 14, 7216) - 0.5);
  let field: f32 = 0.6 * sheetBroad_(bent, 1, 7212) + 0.3 * sheetSoft_(bent, 1, 7213).x + 0.1 * mix(sheetSoft_(p, 7, 7214).x, 0.5, lost(px, 146.0));
  return (field - 0.62) / 0.2;
}

// Its rock's beds, by its height over the world's middle alone: level through every rib, uneven, most faint, a few dark or red. What they make of its clay's colour; too thin to tell,
// their mean.
fn bedded_(high: f32, px: f32) -> vec3f {
  var c: vec3f = vec3f(1.0);
  for (var i: i32 = 0; i < 2; i++) {
    let thick: f32 = select(1.9, 6.1, i == 0);
    let y: f32 = high / thick;
    let k: f32 = floor(y);
    let r: vec3f = vec3f(one3(vec3i(i32(k), i, 1), 7219), one3(vec3i(i32(k), i, 2), 7219), one3(vec3i(i32(k) + 1, i, 1), 7219));
    let r2: f32 = one3(vec3i(i32(k) + 1, i, 2), 7219);
    let over: f32 = smoothstep(0.25 + 0.6 * r.y, 0.31 + 0.6 * r.y + 0.6 * px / thick, y - k);
    let tone: vec2f = mix(r.xy, vec2f(r.z, r2), over);
    let its: vec3f = mix(mix(vec3f(0.80, 0.81, 0.85), vec3f(1.16, 1.13, 1.08), smoothstep(0.15, 0.55, tone.x)), vec3f(1.02, 0.74, 0.62), smoothstep(0.72, 0.84, tone.y));
    c *= mix(mix(vec3f(1.0), its, select(0.55, 0.9, i == 0)), vec3f(0.99, 0.96, 0.94), lost(px, 1.3 * thick));
  }
  return c;
}
