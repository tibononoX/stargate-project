# The far trees placed by the card

The owner, 2027-01-01, to Debug - Optimization: "Alright move the far trees on the GPU then", after being told that the plan had them there from the start ([the drawing](../03-the-drawing.md): "Places near come from the processor (what one bumps into), far ones by compute from the same rule") and that the processor still places all of them.

**State**: begun 2027-01-01, on the branch `claude/far-trees`. Steps 1 to 4 done, its tests passed (trees, what is kept, the memory of the card, the quick ones); handed to merging before its timing (the owner, the same day, asked whether to wait for it: "Merge now"). The timing waits in line; slower, it is told to the owner, who says what becomes of it.

## Why

- On a world nothing is kept of, the far trees' tiles and the land baked for afar are what a load ends with: in two runs looked at, beside other sessions' jobs, the trees' tiles came in for over 30 s, their models grown in 2 to 3. So asking for them while the trees still grow, thought of first, would save next to nothing: left out.
- A tile of 64 x 64 cells takes the processor some 33 ms, 27 of them one rule: what grows in each cell (`places.wgsl`, [where things stand](../../../rust/docs/systems/where-things-stand.md), 2026-12-23). That rule is the card's own language already, and each of its cells stands alone.

## How it is now

`desk/src/afield.rs` `tiled`, on a job's thread: `Woods::tile` (kept on the disk, else `Grower::make`: `trees`, what would grow in the tile's cells and 8 round it, by `Grown`; then `Maker::trees`, who gives way to whom), `Woods::lows`, `bend::tile`, then the tile sorted by patch and by chance. The processor needs the outcome, not the card alone: what thick woods hide (`hides`), how high they stand for who flies low (`crests`), which are drawn by their pictures (`patches`), how many as dots (`Chances`).

## How it is to be

The card works out **what would grow** in the far tiles' cells, 80 x 80 with the rim, a tile on its own; the answer is copied back some frames later without any frame waiting for it, and the job does the rest as now.

- So all that reads a tile stays as it is, and the look with it. Left on the card whole, its trees could not hide what is behind them nor tell a ship how high they stand, without being asked for them again.
- **The near trees stay the processor's** (what one bumps into, the same for every player). So what the card made never goes where the near ones read: not in `Placed::grown`, nor on the disk under `trees-…`. The two differ by the last bits: at the edge of a rule a tree may be another or not there; counted in step 2.
- **The processor still does it** where the card cannot yet: its program not there, a page's one thread, a card that refuses it; and for a driven copy's one view (`Haste::OneView`), the same each time. A load waits for that program as for the scene's others: a release has its code ready-made.
- So many tiles a frame, by what one takes that card (as `desk/src/allowed.rs` learns it), or a slow card stops over it (ticket 258).

## Steps

| | What | State |
|---|---|---|
| 1 | The rule as a program of the card's: `run` in `programs.txt`, given a tile's `Frame`, the map and its squares | done, 2027-01-01: `draw/src/sprouts.rs`, `pass/sprouts.wgsl` |
| 2 | Held against the processor, tile by tile, on several worlds: how many trees differ | done, 2027-01-01, on world 3000 alone: in its jungle by the gate, its coldest wood and one between, 39 tiles, 6 of 57,861 trees are another or not there, the others' feet under 0.5 mm apart (`the_card_s_far_trees_are_the_processor_s`) |
| 3 | Asked and copied back, no frame waiting; `tiled` given it | done: the log tells how many tiles the card made |
| 4 | Looked at: the same views before and after, a walk from far to near; one copy driven | done: over the wood between, as the world opens (482 tiles by the card) and turned round, those tiles made as one plays: the same views by both, the leaves' sway apart |
| 5 | Timed, in a turn of `--timing`: a first load and a ride, both ways; a frame's cost while it works. Kept only if it is quicker. Ticket 260 (fewer tiles waited for) in both builds: one build, `STARGATE_TREES_HERE=1` for the processor's. Then whether a ride through the gate may have more than one tile a beat (`BY_THE_CARD`, `Haste::Played` there) | to do: the timings are off for now |

Then, if what is left on the processor is still much: who gives way to whom (`roof`, `under`), and the bends, by the card too.

## Next, agreed by the owner, not in 0.3.0

The owner, 2027-01-01, through Tool - Overview app, which had measured a load: "Yes, both, tell him but not for 0.3.0". The jobs' threads' time on worlds 3000 and 271, nothing kept: 154 s and 118 s in all, the far trees 36.5 and 20.9 of them; with all kept, 54 and 32.

| | What | State |
|---|---|---|
| 1 | **What is the same on every world kept on the disk**, in place of made at each load, as the ships' nooks are (`stood.rs` `nooks`): the clouds' shapes (`clouded.rs` `Shaping`, some 9 s: one block of bytes, the simplest); the ships' outsides (`shipped.rs` `worked_out`, 2.9 s: lists); their insides (`boarding.rs` `inside_of`, 3.7 s: a `Box<dyn Inside>`, not bytes, so its slow part alone is to be found and kept). Each by a sum of what makes it, so that a change of its code is never met by an old file | to do, first |
| 2 | **The far stones and plants by the card** (`specked.rs` `ask`, 20.0 and 12.6 s), the way of the far trees, once those are timed and proved quicker | to do |

The near squares' heights (`squares.rs`, 37.2 and 34.3 s) stay the processor's: they are walked on.
