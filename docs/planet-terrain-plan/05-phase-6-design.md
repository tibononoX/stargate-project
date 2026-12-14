## Phase 6's design (2026-12-10, from four readers' maps of the code and a critic's)

**The relief on the sphere.** Its noises are of the planet's point under the place, in space: Q = R (d − UP) + OWN, d the way there in the
gate's frame (the planet's own, fixed for each world), R its radius: the gate at Q = OWN whatever the world's size, its relief the same round every
gate as before. Each size of noise is turned its own way (a plane along a lattice's axes is a smoother land, and the gate would stand on one), and
its values spread back to the flat noise's (a plane through noise in space varies less: `SPREAD`), so the land keeps its look and the owner's numbers:
only where it lies changes. On the graphics card each patch's middle is worked out by the processor in doubles (each size's whole cell and the place
in it), each point's step from it in small numbers: the land drawn the land walked on, as phase 5 left it. `OWN` found again by a search kept in
`scripts/` (its three parts gentlest within 20 m), the gate within 1° again. The planet viewer's twin (system/surface.ts) moves with it.

**The world round one, a chart that moves.** The trial's x, z stay a flat chart (azimuthal equidistant: the walker, the things, the grass and the
character's code keep their flat world, y the height), centred on an origin that moves: the gate while one is near it; past that, wherever one is,
moved on once one is some distance from it, its axes carried along (nothing turns at a move). Chart and planet through the origin's turn, the
same on both sides (globe.ts `wayTo`, `flatAt`, `frameAt`, their GLSL). The gate drawn where it is in that chart, its rules (its clearing, the
kawoosh's room, its light) in its own frame.

**What is made round one, keyed by the planet** (as built). What stands (the near pieces, the far woods' tiles) is keyed by cubes of a lattice in
space round the planet (cells.ts): those its sphere passes through, a piece's things drawn at random in its cube, kept within half a cube of the sphere
and laid on the land, as many to the square metre everywhere, no face or seam; each grows by the climate of its own place, each tree's kind by its own
draws. The look of the land (its woods, its grass's patterns, the near ground's earth, the far land's and the planet's tones, the clouds' shadows) is
noises in space of the planet's point (look.ts), the card's from the eye's cells. When the chart moves, what is held is moved back as far on it and
kept, nothing made again (glTrial.ts moved). The grass is anonymous: keyed by how far the chart has moved (turf.ts unrolled), the same all along one's
way; the finest litter still by the chart (docs/BACKLOG.md).

**Far from the gate** (as built). What grows goes by the climate of its own place (land.ts climates), the near land's look by the climate where the
chart is centred, its colours still the gate's country's (each world's biomes' look: BACKLOG); the planet's far tones begin some 210 km from where
the chart is centred, not from the gate: one walks in the near land's country wherever one is. One lands and walks on dry land only, the shore a wall
past 0.4 m of water (swimming: BACKLOG). `MADE` is gone for the planet terrain. The gate is drawn only while the chart is its own (within 3 km of it);
from farther, a few pixels, it is not (BACKLOG).
