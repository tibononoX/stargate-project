//! Materials, as the ship's program paints them (today's `ships/mesh.ts` `MAT`), and their colours.
use super::super::V3;

pub const HULL: f64 = 0.0;
pub const GAP: f64 = 1.0;
pub const BEZEL: f64 = 2.0;
pub const GLASS: f64 = 3.0;
pub const CABIN: f64 = 4.0;
pub const LAMP: f64 = 5.0;
pub const SEAT: f64 = 6.0;
pub const ENGINE: f64 = 7.0;
pub const BELLY: f64 = 8.0;
pub const BEACON: f64 = 9.0;
pub const FLOOR: f64 = 10.0;
pub const DECK: f64 = 11.0;
pub const RUBBER: f64 = 12.0;
pub const LEAF: f64 = 13.0;
pub const RIM: f64 = 14.0;
pub const ROUGH: f64 = 15.0;
pub const TILE: f64 = 16.0;
pub const GRILLE: f64 = 17.0;
pub const HEAD: f64 = 18.0;
/// The top of one of its dimmers: its pointer drawn turned as it is set.
pub const DIAL: f64 = 19.0;
/// (20 is the ground it stands on, in the shaders.) The Tel'tak's hull, its gold inlays, the signs in its side windows (`teltak`); `PLATES`, below, are its inlays of plates.
pub const STONE: f64 = 21.0;
pub const GOLD: f64 = 22.0;
pub const SIGNS: f64 = 23.0;
/// Inside it: its dark walls and its fittings; its polished floor; plain gold; gold with signs; what is lit by itself.
pub const ROOM: f64 = 24.0;
pub const DECKED: f64 = 25.0;
pub const GILT: f64 = 26.0;
pub const SCRIPT: f64 = 27.0;
pub const LIT: f64 = 28.0;
pub const PLATES: f64 = 29.0;
/// Inside as well: satin steel, its pods' and its fittings'; plain matt stone, its stair's; a pane of dark glass; a gold border of leaves, that its paint cuts in it. Outside: a line
/// that stands out of its hull, round over; plain gold, its hatch's.
pub const STEEL: f64 = 30.0;
pub const HEWN: f64 = 31.0;
pub const SMOKED: f64 = 32.0;
pub const LEAFED: f64 = 33.0;
pub const RIDGE: f64 = 34.0;
pub const BRASS: f64 = 35.0;
/// The Tel'tak's front console: dark works of a machine, that its paint cuts in it.
pub const WORKS: f64 = 36.0;
/// The Tel'tak's two red balls, lit from within.
pub const EMBER: f64 = 37.0;
/// The ring under its console's hood: its red panes, two signs on each (told how far across and in, which pane); the green ball in it, that lights as it is powered.
pub const PANES: f64 = 38.0;
pub const ORB: f64 = 39.0;
/// A metal rubbed even, a fine grain on it and no patches: its console's gold, its pods' pale backs and their badges.
pub const SATIN: f64 = 40.0;
/// One dark tone, finely grained, no patches: its seats.
pub const GRAINED: f64 = 41.0;
/// Old gold, polished, with lines engraved in it: the hood over its green ball.
pub const POLISHED: f64 = 42.0;
/// The edge of a ship's thick windshield, seen in the glass (`windshield::edge`, `draw/shaders/glass_edge.wgsl`), the seal round it.
pub const PANE_EDGE: f64 = 43.0;
/// What is dark and sunk inside it (its dashboard's slots, its bulkhead's grooves): painted as `GAP`, the hull's own seams, but nothing of the weather gets to it.
pub const SLOT: f64 = 44.0;
/// What bears the marks of the places its ship stood in (`draw/shaders/ship_worn.wgsl`): the outside alone, never a thing of its rooms.
pub const WEATHERED: [f64; 14] = [HULL, GAP, BEZEL, BELLY, LEAF, RIM, ROUGH, TILE, STONE, GOLD, SIGNS, PLATES, RIDGE, BRASS];
/// What is folded away behind a shut panel, its drive pods' and its weapon bays': the hull's own materials so many on, for what bears the weather. The hull's weather never gets to it: a pod
/// has what was laid on it as it was out, a weapon bay nothing (the owner, 2026-12-30: "they're closed when landed").
pub const IN_POD: f64 = 64.0;
pub const IN_BAY: f64 = 128.0;
/// Which it is, folded away or not.
pub fn plain(of: f64) -> f64 {
    of % IN_POD
}
/// A material's colour (today's `COLOURS`: those that have one).
pub fn colour(of: f64) -> V3 {
    const ALL: [(f64, V3); 16] = [
        (HULL, [0.325, 0.312, 0.266]),
        (GAP, [0.1, 0.11, 0.09]),
        (BEZEL, [0.315, 0.295, 0.245]),
        (TILE, [0.47, 0.41, 0.3]),
        (GLASS, [0.1, 0.11, 0.08]),
        (CABIN, [0.32, 0.3, 0.276]),
        (LAMP, [1.0, 0.93, 0.62]),
        (SEAT, [0.4, 0.4, 0.39]),
        (ENGINE, [0.86, 0.94, 1.0]),
        (HEAD, [1.0, 0.97, 0.88]),
        (BELLY, [0.14, 0.15, 0.15]),
        (BEACON, [1.0, 0.16, 0.1]),
        (FLOOR, [0.2, 0.2, 0.19]),
        (DECK, [0.325, 0.312, 0.266]),
        (RUBBER, [0.16, 0.155, 0.155]),
        (LEAF, [0.325, 0.312, 0.266]),
    ];
    ALL.iter().find(|(m, _)| *m == of).map_or([0.0; 3], |(_, c)| *c)
}
