//! uses: forms, gullies, hash, lattice, relief, sheet, sums, world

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

// How high the old plain stands over the water there, m (landAt): their ways are cut deeper than that by a low coast, and the sea stands in them. Where it is not told, high.
var<private> badOver_: f32 = 10000.0;
// How round the crests between their ways are under water, m: rain cuts no ribs there, and what the waves wash off fills them. As sharp as on land, they showed through a clear sea as pale
// wedges with straight edges, one from each point of land (ticket 275).
const BAD_DROWNED_: f32 = 2.5;

// Their shape there: .x how high over the old plain, m; .y how much of a floor; .z how much of a bare side.
fn badlands_(q: vec3f, d: vec3f, p: vec2f, inside: f32, px: f32) -> vec3f {
  if (inside <= -0.2) {
    return vec3f(0.0);
  }
  // (By its map's slope and its broad hills': by all its slope the ways turned within a metre at every crest and gully, and the land jumped there, up to 14 m, 2026-12-27.)
  let rises: vec3f = along_(uphill_ + 0.4 * hillsWay_);
  let steep: f32 = length(rises);
  let swell: vec3f = vec3f(sheetSoft_(p, 3, 7215).x, sheetSoft_(p + vec2f(12.0, 0.0), 3, 7215).x, sheetSoft_(p + vec2f(0.0, 12.0), 3, 7215).x);
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(steep, 1e-4), d) - p) * (steep / 8.0) + (9.0 / 12.0) * (swell.yz - swell.x);
  let n: i32 = 13;
  let wide: f32 = SHEET_ / f32(n);
  let bent: vec2f = p + 17.0 * (sheetSoft_(p, 27, 7216) - 0.5) + 2.6 * (sheetSoft_(p, 121, 7217) - 0.5);
  let g: vec2f = bent / wide;
  let o: vec2f = floor(g);
  let f: vec2f = g - o;
  let c0: vec2i = sheetCell_.xy * n + vec2i(o);
  // (Its ways two cells off too: a way's sides reach some 60 m, and by those that begin in the nine cells round a place alone, one from farther off was left out from a cell's edge on, and
  // its side ended there in a wall as by a ruler, up to 12 m high: ticket 189. So the points of nine by nine, for how many run into each of them.)
  hagsRound_(c0, up, 7218, 9);
  hagSteeps_(9);
  // (How deep they are cut: at once at the rim, no deeper farther in; and how wide their floors have grown.)
  let deep: f32 = 27.0 * smoothstep(-0.2, 0.22, inside);
  let worn: f32 = smoothstep(0.35, 1.0, inside);
  // (Its crests rounded and its ribs gone before the land's points are too far apart to follow them: lattice.wgsl `WALL_POINTS_`. Sharp, and with ribs three points wide, every ridge
  // was a saw, near by and from the air: the owner, 2026-12-29.)
  // (Rounded no more than so: by a half of points 70 m apart, as its big forms are read, each crest lay a hundred metres down.)
  let apart: f32 = apartBy_(px);
  let round_: f32 = min(0.5 * apart, 5.0);
  let ribbed: vec2f = vec2f(lost(apart, 14.0), lost(apart, 6.0));
  var sum: f32 = 0.0;
  // (The same with its ribs' mean and rounder, for what of it lies under water.)
  let wets_: bool = badOver_ < deep;
  let soft_: f32 = max(round_, BAD_DROWNED_);
  var under_: f32 = 0.0;
  for (var i: i32 = 0; i < 25 + lattices.zero; i++) {
    let me: i32 = (i / 5 + 2) * 9 + i % 5 + 2;
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      let to_: i32 = me + (j / 3 - 1) * 9 + j % 3 - 1;
      if (j == 4) {
        continue;
      }
      let a: vec2f = hagAt_[me].xy;
      let way: vec2f = hagAt_[to_].xy - a;
      let t: f32 = clamp(dot(f - a, way) / dot(way, way), 0.0, 1.0);
      let off: f32 = length(f - a - t * way) * wide;
      // (Past the reach of the widest floor and the highest side. Let go of by degrees: left out at a line, each way ended there in a step of its big forms, metres high where they are
      // rounded most, which the ground's paint took for bare rock: jagged brown trails and beads over sand and snow, the owner, 2026-12-29.)
      let kept: f32 = 1.0 - smoothstep(50.0, 76.0, off);
      if (kept <= 0.0) {
        continue;
      }
      let runs: f32 = hagRuns_(me, to_, hagSteep_[me]);
      if (runs <= 0.0) {
        continue;
      }
      let met: f32 = smoothstep(0.0, 3.0, mix(hagInto_(me, 0.0, 9), max(hagInto_(to_, 0.0, 9), 1.0), t));
      // (Its ribs: down its sides, some 19 and 12 m apart, each way's by its own length; none at its foot.)
      let side_: f32 = max(off - 1.2 - 3.0 * met - 22.0 * worn * (0.4 + 0.6 * met), 0.0);
      let along: f32 = t * length(way) * wide + 31.0 * hagAt_[me].w;
      let great: f32 = abs(fract(along / 19.0) - 0.5) * 2.0;
      let small: f32 = abs(fract(along / 12.0 + 0.3) - 0.5) * 2.0;
      let ribs: f32 = 0.7 + 0.3 * mix(smoothstep(0.0, 1.0, great), 0.5, ribbed.x) + min(1.0, 4.0 / max(side_, 0.1)) * 0.12 * (mix(small, 0.5, ribbed.y) - 0.5);
      let most: f32 = kept * min(1.0, 5.0 * runs);
      let foot: f32 = -deep * (0.55 + 0.45 * met) + 0.02 * off + 45.0 * (1.0 - runs);
      sum += most * exp2_(-(foot + 0.86 * side_ * ribs) / round_);
      if (wets_) {
        under_ += most * exp2_(-(foot + 0.73 * side_) / soft_);
      }
    }
  }
  // (The lowest of them all, rounded where two are as low: a crest. None that reaches it: far over the plain.)
  let h: f32 = select(1e3, -1.4427 * round_ * log_(max(sum, 1e-37)), sum > 1e-37);
  // (By degrees, from a little over its shore, as waves wear a headland, down to some way under it: at once, the bed fell off there by some metres in a step.)
  var lies_: f32 = h;
  if (wets_ && under_ > 1e-37) {
    lies_ = mix(h, -1.4427 * soft_ * log_(under_), smoothstep(-2.0, 6.0, -(h + badOver_)));
  }
  // (Cut flat by the old plain, its rim hardly rounded.)
  let k: f32 = 1.4;
  let cut: f32 = select(-log_(exp2_(-k * lies_ * 1.4427) + 1.0) / k, lies_, lies_ < -12.0);
  let there: f32 = smoothstep(1.0, 4.0, deep);
  // (Not its shallowest heads, narrower than the land's points stand apart: told by one point and not by the next, they were strings of brown beads, the owner's "dotted patches", 2026-12-29.)
  let bare: f32 = there * smoothstep(0.6 + 0.2 * apart, 1.8 + 0.3 * apart, -cut);
  // (No floor where they are hardly cut yet: all of a rim was one, a brown band along it.)
  let floor_: f32 = bare * smoothstep(5.0, 12.0, deep) * (1.0 - smoothstep(1.0, 2.6, h + deep * 0.9)) * (0.5 + 0.5 * worn);
  return vec3f(cut * smoothstep(0.0, 1.0, deep), max(floor_, 0.0), bare);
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
