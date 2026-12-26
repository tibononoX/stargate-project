//! uses: forms, lattice, sheet, sums, world

// The sand sea (rust-plan/20-the-ground, part 25): rows of dunes across one wind, each a long back up to a sharp crest and one slip face at 32 degrees down to the floor. What is
// low goes faster, so a row bends into crescents, their horns down the wind, and breaks where the sand runs out: crescents apart where there is little, closed ridges where there is
// much. Small ones ride the backs of the great, never their faces. The floor between is another ground, the stony desert's.

// How much of a sand sea a place is: too dry for anything else, never steep.
fn sandSea_(wets: f32, steep: f32) -> f32 {
  return (1.0 - smoothstep(0.07, 0.10, wets)) * (1.0 - smoothstep(0.02, 0.06, steep));
}
// How much of its floor shows on the mean, and how much sand lies over it, m.
const SAND_FLOOR_: f32 = 0.49;
const SAND_LIES_: f32 = 4.4;

// How much sand there is, 0 to 1: little here, much there, some 4 km across, and calm sheets of it between.
fn sandThere_(p: vec2f) -> f32 {
  return smoothstep(0.2, 0.8, 0.7 * sheetBroad_(p, 2, 7181) + 0.3 * sheetBroad_(p, 0, 7182));
}
// How much of its floor so much sand leaves bare, its rows too small to see (summed by chance over 40,000 crests: 0.87 to 0.11, all but straight).
fn sandLeaves_(sand: f32) -> f32 {
  return mix(0.87, 0.11, sand);
}

// Its wind on each face of the sheet's cube: whole numbers, so that a row is the same from cell to cell. .xy down it; the great rows are 1,024 m over its length apart, some 98 m.
fn duneWind_() -> vec2i {
  let k: i32 = sheetCell_.z;
  return select(select(select(select(select(vec2i(10, 3), vec2i(-3, 10), k == 1), vec2i(8, -7), k == 2), vec2i(-10, 4), k == 3), vec2i(5, 9), k == 4), vec2i(-7, -8), k == 5);
}

// A soft noise along a row: u how far along, in the row's own steps, from the whole one k0; so many times finer, or coarser by so many halvings.
fn duneAlong_(u: f32, k0: i32, row: i32, finer: i32, halved: i32, salt: i32) -> f32 {
  let whole: i32 = k0 * finer;
  let k1: i32 = whole >> u32(halved);
  let g: f32 = (f32(whole - (k1 << u32(halved))) + u * f32(finer)) / f32(1 << u32(halved));
  let o: f32 = floor(g);
  let t: f32 = g - o;
  let c: i32 = k1 + i32(o);
  return mix(sheetFour_(vec2i(c, row), salt).x, sheetFour_(vec2i(c + 1, row), salt).x, t * t * (3.0 - 2.0 * t));
}

// A row's crest at a place along it: .x how much of it there is, 0 to 1; .y how far down the wind it stands from its own line, in rows.
fn duneCrest_(u: f32, k0: i32, row: i32, bare: f32, small: bool, salt: i32) -> vec2f {
  let there: f32 = smoothstep(bare, bare + 0.42, 0.7 * duneAlong_(u, k0, row, 3, 2, salt) + 0.3 * duneAlong_(u, k0, row, 2, 0, salt + 1));
  // (Its broad bends are its neighbours' too, less and less.)
  let on_: i32 = row * 5;
  let near_: i32 = on_ >> 3u;
  let bends: f32 = mix(duneAlong_(u, k0, near_, 1, 2, salt + 2), duneAlong_(u, k0, near_ + 1, 1, 2, salt + 2), f32(on_ & 7) / 8.0);
  let own: f32 = 0.5 * (sheetFour_(vec2i(row, 77), salt + 3).x - 0.5) + 0.10 * (duneAlong_(u, k0, row, 3, 0, salt + 4) - 0.5);
  return vec2f(there, own + 0.95 * (bends - 0.5) + select(0.62, 0.25, small) * (1.0 - there));
}

// The rows there: .x how high, m; .y 1 on a slip face. wind: theirs; high: their highest, m.
fn duneRows_(p: vec2f, wind: vec2i, bare: f32, high: f32, small: bool, salt: i32) -> vec2f {
  let w: vec2f = vec2f(wind);
  let s: f32 = SHEET_ / length(w);
  let down: f32 = dot(w, p) / SHEET_;
  let along: f32 = dot(vec2f(-w.y, w.x), p) / SHEET_;
  let o: vec2f = floor(vec2f(down, along));
  let r0: i32 = wind.x * sheetCell_.x + wind.y * sheetCell_.y + i32(o.x);
  let k0: i32 = -wind.y * sheetCell_.x + wind.x * sheetCell_.y + i32(o.y);
  let v: f32 = down - o.x;
  let u: f32 = along - o.y;
  var most: vec2f = vec2f(0.0);
  for (var i: i32 = -2; i <= 2 + lattices.zero; i++) {
    let row: i32 = r0 + i;
    let c: vec2f = duneCrest_(u, k0, row, bare, small, salt);
    if (c.x <= 0.01) {
      continue;
    }
    let bend: f32 = (duneCrest_(u + 0.06, k0, row, bare, small, salt).y - duneCrest_(u - 0.06, k0, row, bare, small, salt).y) / 0.12;
    let top: f32 = high * c.x * (0.62 + 0.38 * sheetFour_(vec2i(row, 78), salt + 3).y);
    let y: f32 = (v - f32(i) - c.y) * s / sqrt(1.0 + bend * bend);
    let back: f32 = min(top * 6.6, 0.90 * s) * (0.72 + 0.28 * duneAlong_(u, k0, row, 6, 0, salt + 5));
    let climbs: f32 = clamp(1.0 + y / back, 0.0, 1.0);
    // (The last metres to its crest all but level.)
    let its: f32 = select(top * climbs * climbs * (3.0 - 2.0 * climbs) * (1.0 - 0.10 * smoothstep(0.75, 1.0, climbs)), 0.9 * top - 0.625 * y, y > 0.0);
    if (its > most.x) {
      most = vec2f(its, step(0.0, y));
    }
  }
  return most;
}

// A sand sea's shape there: .x how high over its floor, m; .y how much of its floor; .z how much of its sand, told as high: no rock shows through it, however steep (made/cover.wgsl `loose_`).
fn dunes_(p: vec2f, px: f32) -> vec3f {
  let sand: f32 = sandThere_(p);
  let bent: vec2f = p + 6.0 * (sheetSoft_(p, 25, 7183) - 0.5) + 1.2 * (1.0 - lost(px, 9.0)) * (sheetSoft_(p, 114, 7184) - 0.5);
  let wind: vec2i = duneWind_();
  let great: vec2f = duneRows_(bent, wind, mix(0.42, 0.0, sand), mix(8.0, 21.0, sand), false, 7190);
  var on_: f32 = 0.0;
  let left: f32 = 1.0 - lost(px, 26.0);
  if (left > 0.0) {
    // (On what sand there is, not on a face, nor at a crest, nor on the bare floor.)
    let bed: f32 = (1.0 - great.y) * smoothstep(0.3, 2.0, great.x) * (1.0 - smoothstep(0.55, 0.9, great.x / mix(8.0, 21.0, sand)));
    if (bed > 0.0) {
      on_ = left * bed * duneRows_(bent + 311.0, 4 * wind + vec2i(1, 1), 0.05, 1.3, true, 7200).x;
    }
  }
  let h: f32 = great.x + on_;
  let lies: f32 = smoothstep(0.05, 0.55, h + 0.5 * (sheetSoft_(p, 331, 7185).x - 0.5));
  return vec3f(h, 1.0 - lies, lies);
}
