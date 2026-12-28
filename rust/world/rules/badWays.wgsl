//! uses: forms, gullies, lattice, relief, sheet, sums, world

// The ways water takes through badlands (badlands.wgsl), each cutting its own roof. A module by itself: its net costs a compiler, and the land baked for afar, whose points are
// hundreds of metres apart, has no_bad_ways in its place (draw/shaders).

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
  hagNet_ = 9;
  hagsRound_(c0, up, 7218);
  hagSteeps_();
  // (How deep they are cut: at once at the rim, no deeper farther in; and how wide their floors have grown.)
  let deep: f32 = 27.0 * smoothstep(-0.2, 0.22, inside);
  let worn: f32 = smoothstep(0.35, 1.0, inside);
  var h: f32 = 1e3;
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
      // (Past the reach of the widest floor and the highest side.)
      if (off > 84.0) {
        continue;
      }
      let runs: f32 = hagRuns_(me, to_, hagSteep_[me]);
      if (runs <= 0.0) {
        continue;
      }
      let met: f32 = smoothstep(0.0, 3.0, mix(hagInto_(me, 0.0), max(hagInto_(to_, 0.0), 1.0), t));
      // (Its ribs: down its sides, some 19 and 7 m apart, each way's by its own length; none at its foot.)
      let side_: f32 = max(off - 1.2 - 3.0 * met - 22.0 * worn * (0.4 + 0.6 * met), 0.0);
      let along: f32 = t * length(way) * wide + 31.0 * hagAt_[me].w;
      let great: f32 = abs(fract(along / 19.0) - 0.5) * 2.0;
      let small: f32 = abs(fract(along / 6.7 + 0.3) - 0.5) * 2.0;
      let ribs: f32 = 0.7 + 0.3 * mix(smoothstep(0.0, 1.0, great), 0.5, lost(px, 19.0)) + min(1.0, 4.0 / max(side_, 0.1)) * 0.12 * (mix(small, 0.5, lost(px, 6.7)) - 0.5);
      h = min(h, -deep * (0.55 + 0.45 * met) + 0.86 * side_ * ribs + 0.02 * off + 45.0 * (1.0 - runs));
    }
  }
  hagNet_ = 7;
  // (Cut flat by the old plain, its rim hardly rounded.)
  let k: f32 = 1.4;
  let cut: f32 = select(-log_(exp2_(-k * h * 1.4427) + 1.0) / k, h, h < -12.0);
  let there: f32 = smoothstep(1.0, 4.0, deep);
  let bare: f32 = there * smoothstep(0.25, 1.1, -cut);
  let floor_: f32 = bare * (1.0 - smoothstep(1.0, 2.6, h + deep * 0.9)) * (0.5 + 0.5 * worn);
  return vec3f(cut * smoothstep(0.0, 1.0, deep), max(floor_, 0.0), bare);
}
