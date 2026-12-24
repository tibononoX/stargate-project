//! uses: bound

// The ground at one's feet, in a tile that holds some of it: kept in rings, its near colours and its relief in depth, its shadows the sun's maps' (as far
// as 1.25 times where the far land's colours are whole). In its place where none of a tile is so near: `no_feet`.
fn atFeet() -> bool { return true; }
// How far the far land's colours have come over the near ground's, off m away: 0 to 1.
fn pastFeet(off: f32) -> f32 { return smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off); }
