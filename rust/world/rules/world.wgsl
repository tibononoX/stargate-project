struct World_ {
  R_: f32,
  twiceR_: f32,
  warpK_: f32,
  midK_: f32,
  midAt_: vec3f,
  cutK_: f32,
  sunward_: vec3f,
  locked_: f32,
  globeUnder_: f32,
  bentBy_: f32,
  spacing_: f32,
  cellAngle_: f32,
  perAngle_: f32,
  cells_: i32,
  fineCells_: i32,
  kit_: vec4f,
  rust_: f32,
  oldSea_: f32,
  forms_: i32,
  tall_: f32,
  bulge_: vec4f,
  bulgeLook_: vec4f,
  bulgeShift_: f32,
  craterAges_: vec4f,
  craterRule_: vec4f,
  craterComplex_: f32,
  craterSalt_: i32,
  craterFill_: f32,
  // Its highest land over its sea, m, as its map has it (today's groundWorker.ts `top`): what a finer ground's heights are a share of.
  top_: f32,
  // Its trees, by kind: how far each reaches, what it does in the open, in shade, in clearings; its elders' shares.
  treeOwn_: array<vec4f, 32>,
  treeElders_: array<vec4f, 16>,
  // How high its mountains' ridges stand over the valleys between them, m where its map says all mountains; over 0, its squares have them, left between
  // their streams, and its relief only roughens them (rust-plan/18, A5); 0 in today's game, whose blocks end before it.
  ranges_: f32,
  // Its glaciers (9b, o): how thick their ice stands at most over their valley's floor, m; 0 in today's game, whose blocks end before it.
  glaciers_: f32,
  // Its warm seas' banks, reefs and tidal flats (9b, p): how deep its banks' tops lie at the most under its surface, m; 0 in today's game, whose
  // blocks end before it.
  shallows_: f32,
  // Its lake districts' smallest lakes drawn near (9b, q: meres.wgsl): how many of their lattice's cells, some 1 km each, a face's side has; 0 in
  // today's game, whose blocks end before it.
  meres_: f32,
  // How much water and frost have cut gullies down its slopes (rust-plan/13, N2: gullies.wgsl): 1 where it has water, less where it had some, none
  // without air; 0 in today's game, whose blocks end before it.
  gullies_: f32,
  // How high its mountains' spurs stand over the valleys between them, m, where its map says all mountains (gullies.wgsl spursOf); 0 in today's game,
  // whose blocks end before it.
  spurs_: f32,
  // Its grass (the plant maker's slice 1, docs/plant-maker-plan/02-grasses.md): how many kinds it grows (0 in today's game, whose blocks end
  // before it: no kind); each kind's eight rows (forms::grass::genes `Grass::rows`); each cover's four slots, a slot its kind and 1 (0: none),
  // its share, the summers it grows in from and to, °C; each cover's kind under trees and 1 (0: none), four covers a row.
  grassMany_: f32,
  grassKinds_: array<vec4f, 128>,
  grassSlots_: array<vec4f, 128>,
  grassShade_: array<vec4f, 8>,
  // Its low cacti (the plant maker's slice 2, docs/plant-maker-plan/04-cacti.md): how many kinds it grows (0 in today's game, whose blocks end
  // before it: none), the things' kinds 43, 44... in their order; two rows a kind (world/src/numbers/cacti.rs `rows_of`): its form (0 barrel, 1
  // globes, 2 cholla, 3 pads), its size's least, m, how much more at its most, the room it takes round it, times its size (0: a small one); the
  // warmth of the coldest season it lives through, °C, its share of the cells it takes (a desert's grey shrubs' for a big one, its tussocks' for a
  // small one), 1 big or 0 small, how far it leans to the sun's side, radians.
  lowMany_: f32,
  lowKinds_: array<vec4f, 8>,
  // Its mushrooms (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md): how many kinds it grows (0 in today's game, whose blocks end
  // before it: today's one), the things' kinds 17, 47, 48, 49 in their order; two rows a kind (world/src/numbers/fungi.rs `laid`): its size's least,
  // m, how much more at its most, the covers it grows on, a bit each (the first sixteen, the rest); how many of the cells there it takes against
  // the others, 1 in woods or 0 in meadows, how many of the squares a ring may stand in have one of it.
  fungiMany_: f32,
  fungiKinds_: array<vec4f, 8>,
  // Its stones (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md): how many kinds it has (0 in today's game, whose blocks end before it:
  // today's rocks), the things' kinds 1 to 8, 11, 12, 50 to 55 in their order; the most of them there may be a square metre, on the small cells, then
  // on the big ones: those in stony patches, the rest, a crater's, a river's; five rows a kind (world/src/numbers/stones.rs `laid`): its least size, m,
  // how many times that its most, how many a square metre on the small cells and on the big ones; the sizes 0.4, 0.7, 0.9 and 0.98 of them are
  // under, on the small cells, then on the big ones, and from which to which on each (a share of the way from its least to its most, by its
  // logarithm); the covers it lies on, a bit each (the first sixteen, the rest), its pattern, 8 more if it gathers in groups, the room it takes round it, times its size.
  stoneMany_: f32,
  stoneTop_: array<vec4f, 2>,
  stoneKinds_: array<vec4f, 80>,
  // Its bushes (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md): how many kinds it grows (0 in today's game, whose blocks end before it:
  // today's six), the things' kinds 0, 18, 22, 24, 34, 35, 56, 57 in their order; two rows a kind (world/src/numbers/bushes.rs `laid`): its size's
  // least, m, how much more at its most, the covers it grows on, a bit each (the first sixteen, the rest); how thick it stands there (0 to 1), how
  // much of that under trees, the room it takes round it, times its size (0: a low one, on the small cells).
  bushMany_: f32,
  bushKinds_: array<vec4f, 16>,
  // Its small plants (the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md): how many kinds it grows (0 in today's game, whose blocks end
  // before it: today's 22), the things' kinds 10, 13 to 16, 19 to 21, 25 to 27, 29 to 31, 33, 36 to 42 in their order; two rows a kind
  // (world/src/numbers/herbs.rs `laid`): its size's least, m, how much more at its most, the room it takes round it, times its size (0: a small one,
  // on the small cells), how thick it stands; its law (herbPlaces.wgsl `herbKept_`). Then for each cover the kind of each part, 0 none, four to a row.
  herbMany_: f32,
  herbKinds_: array<vec4f, 44>,
  herbHere_: array<vec4f, 176>,
  // The stones too small to be things, which its ground is painted with (docs/rust-plan/20, small stones), a row a kind of stoneKinds_ (0 in today's game,
  // whose blocks end before it: none): the share of the ground under its large ones, its middle ones, its small ones, where its way has all it may; how
  // round, 0 to 1 (stonesUnder.wgsl).
  stoneUnder_: array<vec4f, 16>,
  // What stands on its ice and what broke off it (iceStands.wgsl): the most of them a square metre holds, on the small cells and on the big ones; 1 where there is
  // no air, the sun's blades (0 in today's game).
  stoneIce_: vec4f,
  // Its own creeping plant over its woods' ground (docs/rust-plan/22-how-plants-look/08; 0 in today's game): how much of it, 0 to 1; 1 where
  // it sheds its leaves; the coldest season it bears, °C (creepPlaces.wgsl); the coldest its desert's column cacti do (treePlaces.wgsl `columnKept_`).
  creepers_: vec4f,
  // Its winds' belts (winds.wgsl; docs/systems/weather-and-ground.md): its tropics' edge and where its polar easterlies begin, degrees from its rain belt; 1, or
  // -1 where it turns backwards (0 in today's game, whose blocks end before it: no wind of its own); where its rain belt lies over the year, degrees north.
  windBelts_: vec4f,
  // How far that belt follows its sun, degrees over the land and over the sea; free; where the swirls its belts bend in are read.
  windSun_: vec4f,
  // How much its land has of forms of its own (forms.wgsl; 0 in today's game: one net of frost, one of peat).
  ownForms_: f32,
  // Its fields of flowers (fields.wgsl; world/src/numbers/fields.rs; 0 in today's game: none): from how much of their pattern on there is one, the higher the fewer; how
  // much more in a desert; free.
  fields_: vec4f,
}
@group(0) @binding(1) var<uniform> world_: World_;
