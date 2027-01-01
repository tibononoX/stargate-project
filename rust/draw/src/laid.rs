//! How each program's corners are laid in the card's memory: what a corner is read from, and what each thing drawn many times is.
use wgpu::{VertexAttribute as Attribute, VertexBufferLayout as Layout, VertexStepMode::{Instance, Vertex}, vertex_attr_array as attributes};

type Laid = Option<Layout<'static>>;
const fn laid(array_stride: u64, step_mode: wgpu::VertexStepMode, attributes: &'static [Attribute]) -> Laid {
    Some(Layout { array_stride, step_mode, attributes })
}

// (The land's grid, and a piece of it.)
const GRID: [Attribute; 1] = attributes![0 => Float32x2];
const PIECE: [Attribute; 4] = attributes![1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
static PIECES: [Laid; 2] = [laid(8, Vertex, &GRID), laid(64, Instance, &PIECE)];
// (A tree's corner as it is kept, 20 bytes; a tree standing: trees.rs.)
const CORNER: [Attribute; 4] = attributes![0 => Snorm16x4, 1 => Snorm8x4, 2 => Unorm10_10_10_2, 3 => Float16x2];
const STOOD: [Attribute; 5] = attributes![4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Uint32, 9 => Float32x4];
static TREES: [Laid; 2] = [laid(crate::trees::CORNER, Vertex, &CORNER), laid(size_of::<crate::trees::Stood>() as u64, Instance, &STOOD)];
// (A far tree of a tile, then the tile's move onto the chart now, one for all, read again by each: moves.rs.)
const MOVED: [Attribute; 1] = attributes![8 => Float32x4];
static TILED: [Laid; 2] = [laid(size_of::<crate::trees::Stood>() as u64, Instance, &STOOD), laid(0, Instance, &MOVED)];
// (A thing's corner, nine numbers; a thing lying, twelve: strewn.rs.)
const THING: [Attribute; 3] = attributes![0 => Float32x3, 1 => Float32x3, 2 => Float32x3];
const LYING: [Attribute; 3] = attributes![3 => Float32x4, 4 => Float32x4, 5 => Float32x4];
static THINGS: [Laid; 2] = [laid(36, Vertex, &THING), laid(48, Instance, &LYING)];
// (A plant's corner, twelve numbers; lying as any thing.)
const SPRIG: [Attribute; 4] = attributes![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x3];
const SPRUNG: [Attribute; 3] = attributes![4 => Float32x4, 5 => Float32x4, 6 => Float32x4];
static PLANTS: [Laid; 2] = [laid(48, Vertex, &SPRIG), laid(48, Instance, &SPRUNG)];
// (A thing seen by its pictures: lying as any, then its chance and how thick its wood is. A thing's corners as its pictures are made.)
const SPECK: [Attribute; 4] = attributes![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
const SPECK_MOVED: [Attribute; 1] = attributes![4 => Float32x4];
static SPECKS: [Laid; 2] = [laid(64, Instance, &SPECK), laid(0, Instance, &SPECK_MOVED)];
// (A blade's corner, seven numbers; its tuft's sixteen, one a tuft: grass.rs.)
const BLADE: [Attribute; 2] = attributes![0 => Float32x3, 1 => Float32x4];
const TUFT: [Attribute; 4] = attributes![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4];
static BLADES: [Laid; 2] = [laid(28, Vertex, &BLADE), laid(64, Instance, &TUFT)];
// (A card's corner, two numbers; its tuft's as a blade's.)
const CARD: [Attribute; 1] = attributes![0 => Float32x2];
static CARDS: [Laid; 2] = [laid(8, Vertex, &CARD), laid(64, Instance, &TUFT)];
// (A tree of a group's picture: pictured.rs.)
const GROUPED: [Attribute; 2] = attributes![0 => Float32x4, 1 => Float32x4];
static GROUP: [Laid; 1] = [laid(32, Instance, &GROUPED)];

// (A corner of the gate, nine numbers, and which of those drawn it is of; a line engraved in it, nine, its neighbours' far ends, and which.)
const DRAWN: [Attribute; 1] = attributes![3 => Float32];
static GATE: [Laid; 2] = [laid(36, Vertex, &THING), laid(4, Instance, &DRAWN)];
const CUT: [Attribute; 6] = attributes![0 => Float32x4, 1 => Float32x4, 2 => Float32, 4 => Float32x3, 5 => Float32x3, 3 => Float32];
static CUTS: [Laid; 1] = [laid(64, Instance, &CUT)];
// (A corner of the DHD, eight numbers: its place, its way out, its part and its key.)
const KEYED: [Attribute; 3] = attributes![0 => Float32x3, 1 => Float32x3, 2 => Float32x2];
static DHD: [Laid; 1] = [laid(32, Vertex, &KEYED)];
// (A corner of the horizon's sheet: how far out, how far round.)
const OUT_ROUND: [Attribute; 1] = attributes![0 => Float32x2];
static SHEET: [Laid; 1] = [laid(8, Vertex, &OUT_ROUND)];
// (The kawoosh: a corner of its skin; each puff's ball and its way.)
const PUFF: [Attribute; 2] = attributes![1 => Float32x4, 2 => Float32x4];
// (The tunnel's tube: how far along, how far round.)
// (A corner of the person: its place, its way out, its colours, its look, its joints and their shares, its place on the picture of what is worn: forms::person::model `BUFFER`.)
const BODY: [Attribute; 8] = [
    Attribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
    Attribute { format: wgpu::VertexFormat::Snorm8x4, offset: 12, shader_location: 1 },
    Attribute { format: wgpu::VertexFormat::Unorm8x4, offset: 16, shader_location: 2 },
    Attribute { format: wgpu::VertexFormat::Unorm8x4, offset: 20, shader_location: 3 },
    Attribute { format: wgpu::VertexFormat::Unorm8x2, offset: 24, shader_location: 4 },
    Attribute { format: wgpu::VertexFormat::Uint8x4, offset: 28, shader_location: 5 },
    Attribute { format: wgpu::VertexFormat::Unorm8x4, offset: 32, shader_location: 6 },
    Attribute { format: wgpu::VertexFormat::Unorm16x2, offset: 36, shader_location: 7 },
];
// (A corner of the jumper: its place, its way out, its colour, four numbers of its own, its material: forms::jumper::told.)
const HULL: [Attribute; 5] = attributes![0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x4, 4 => Float32x3];
static SHIP: [Laid; 1] = [laid(64, Vertex, &HULL)];
static PERSON: [Laid; 1] = [laid(40, Vertex, &BODY)];
static TRIP_TUBE: [Laid; 1] = [laid(8, Vertex, &OUT_ROUND)];
static PUFFS: [Laid; 2] = [laid(8, Vertex, &OUT_ROUND), laid(32, Instance, &PUFF)];

// (A way to a point over the sun's disc: sunseen.rs.)
const SPOT: [Attribute; 1] = attributes![0 => Float32x4];
static SPOTS: [Laid; 1] = [laid(16, Vertex, &SPOT)];
// (A flat face's corner of the hologram: its place, its colour: holo.rs `Flat`.)
const FLAT: [Attribute; 2] = attributes![0 => Float32x4, 1 => Float32x4];
static FLATS: [Laid; 1] = [laid(32, Vertex, &FLAT)];
// (A corner of the ship on it, then where that part of it is: holo.rs `Hull`.)
const HOLO_PART: [Attribute; 5] = attributes![5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Float32x4];
static HOLO_SHIP: [Laid; 2] = [laid(64, Vertex, &HULL), laid(80, Instance, &HOLO_PART)];

// (A corner of a solid of the displays: its place, its way out, its part; of a piece of land in small; then which of the solids told it is: solids.rs.)
const LIT: [Attribute; 3] = attributes![0 => Float32x3, 1 => Float32x3, 2 => Float32];
const LIT_WHICH: [Attribute; 1] = attributes![3 => Uint32];
static LITS: [Laid; 2] = [laid(28, Vertex, &LIT), laid(4, Instance, &LIT_WHICH)];
const SMALL: [Attribute; 1] = attributes![0 => Float32x3];
const SMALL_WHICH: [Attribute; 1] = attributes![1 => Uint32];
static SMALLS: [Laid; 2] = [laid(12, Vertex, &SMALL), laid(4, Instance, &SMALL_WHICH)];
const BALL_WHICH: [Attribute; 1] = attributes![0 => Uint32];
static BALLS: [Laid; 1] = [laid(4, Instance, &BALL_WHICH)];

// (A corner of a ship, then which of its parts: cutaway.rs.)
const OPENED: [Attribute; 1] = attributes![5 => Uint32];
static OPEN: [Laid; 2] = [laid(64, Vertex, &HULL), laid(4, Instance, &OPENED)];

// (A corner of a cave's wall: its place, its way out, that of all that meets there, how much of the sky it sees and how much land is over it; then which cave: caves.rs.)
const WALL: [Attribute; 4] = attributes![0 => Float32x3, 1 => Snorm8x4, 4 => Snorm8x4, 2 => Float32x2];
static LIDS: [Laid; 2] = [laid(12, Vertex, &SMALL), laid(4, Instance, &LIT_WHICH)];
static CAVES: [Laid; 2] = [laid(28, Vertex, &WALL), laid(4, Instance, &LIT_WHICH)];

/// What a program's corners are read from, by its name.
pub(crate) fn of(base: &str) -> &'static [Laid] {
    match base {
        "pack" | "cavePack" | "pages" | "shade" | "bed" => &PIECES,
        "trees" | "trees_early" | "shady" => &TREES,
        "bake" | "bake_twigs" => &TREES[..1],
        "afar" | "holocards" => &TREES[1..],
        "dotted" | "shadow" => &TILED,
        "stones" | "stoneShade" => &THINGS,
        "cave" => &CAVES,
        "caveLid" | "caveHole" => &LIDS,
        "sown" | "sown_early" | "sownShade" => &PLANTS,
        "sownFar" | "stoneFar" => &SPECKS,
        "sunseen" => &SPOTS,
        "holoflat" => &FLATS,
        "holoship" => &HOLO_SHIP,
        "solid" | "solidEdges" => &LITS,
        "solidLand" => &SMALLS,
        "solidWorld" => &BALLS,
        "cutHull" | "cutRoom" => &OPEN,
        "blades" => &BLADES,
        "cards" => &CARDS,
        "stonePainter" => &THINGS[..1],
        "sprigged" => &PLANTS[..1],
        "under" => &PLANTS[1..],
        "grouper" => &GROUP,
        "gate" | "gate_early" | "gateshade" => &GATE,
        "gateLines" => &CUTS,
        "dhd" | "dhd_early" | "dhdshade" => &DHD,
        "sheet" | "sheetdeep" => &SHEET,
        "puffs0" | "puffs1" => &PUFFS,
        "tripTube" => &TRIP_TUBE,
        "person" | "personshade" => &PERSON,
        "ship" | "ship_early" | "shipGlass" | "shipGlow" | "shipSun" | "shipShade" => &SHIP,
        _ => &[],
    }
}
