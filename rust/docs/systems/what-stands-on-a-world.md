# What stands on a world

## Job

What the star map shows of what stands on the worlds, so that one knows where it is by looking (the owner, 2026-12-29: "objects like Gate and ships need to be highlighted so the user can know where those are just by
looking"): the gate, the ships wherever each was left, the sights of the world one is on; the card of the one picked, and each kind put out or shown.
**Not its job**: one's own marks ([one's own places](ones-own-places.md)); finding the sights, and telling them on a ship's glass ([its places](the-jumpers-hud-places.md)); where the ships are kept
(`desk/src/fleet.rs`, `berths.rs`). Of two ships that nearly touch, the one at hand is the one whose door he looks at; each has its own headlight (`Flown::head_of`; ticket 252).

## Owns

- `ui/src/map/stands.rs`
- `ui/src/map/sights.rs`
- `desk/src/whereabouts/standing.rs`

**Door**: `ui::Stands` (told to the map for a frame: `stands::Ship`, `sights::Sight`), `stands::What` (one of them), `stands::Stood` (what the map keeps: the kinds put out, the one picked), `stands::outline`;
`desk::whereabouts::standing`: `Sights::stands`.

Door sum: `e5ae8ec0`

## In and out

In: the ships of the world one is on (`Flown::vessels`) and those left elsewhere (`Fleet::away`); the ship's own list of sights (`hud_places::Places::list`); how each world's map lies, by those whose ground the card keeps
(`ui::Kept::lies`, `gate`). Out: icons on the four levels of the map; the one picked.

## How it is built

- **The gate and the ships** (`stands::brights`): always as large on the screen, a soft halo behind them, their names beside them. Those within a step of one another stand in a row, the gate first. On the far side of the
  ball: at its edge, dimmed, with an arrow the way they lie; a click turns the ball to them (`Sys::brights`). On the ground: at the view's edge while they are out of it.
- **A ship's icon is its own outline from above**: so many points measured on its model, in half lengths. A new craft gets its own in `outline`.
- **The sights** (`sights.rs`): an icon a kind, told apart by its lines alone; those over one another shown as one with how many are under it; none on the far side; name and figure as one is pointed at.
- **Where a ball is too small** (under 30 points round its middle): the gate and each craft there, small, beside the body's name (`stands::worn`); in the galaxy, beside a system's, the ships left there (not those
  parked by their own gate).
- **Another world's gate and ships** are on its ball once the card keeps its ground, which tells how its map lies; till then beside its name.
- **One thing is picked at a time**, a mark or one of these: `Marked::pick`, `Marked::picks`.
- The sights are found as a ship's HUD finds them, once a world, by a job; with nobody at the controls they are asked for while a map is open (`desk/src/placed/asked.rs`, `sights_beat`).

## What is modular

A kind of sight: a line of `sights::Kind` and its lines, its match in `standing::kind`. A kind to put out: a line of `stands::Sort`.

## What must hold

- Those that stand together are in a row, none over another: `those_that_stand_together_are_in_a_row`.
- A ship's outline is its model's: `the_ships_outlines_are_their_models`. Every kind of sight its own icon: `every_kind_has_its_own_icon`.
- Their names keep clear of all else that is written: `names_keep_clear_of_all_else`. One on the other side of the world is told at the ground's edge, the way it lies:
  `what_is_far_off_lies_out_of_the_map_s_view_its_own_way`.
- The whole of it on a ball, near side and far, picked, turned to, put out: `what_stands_on_a_world_is_seen_at_a_glance`.
- The nearest first, none put out: `the_nearest_first_and_none_put_out`. A ship's name: `a_ship_is_called_by_its_craft_and_where_it_is_from`.

## Why so

- The sights are the ship's own list, not a second one: a place has one name and one figure, on the glass and on the map.
- A ship's icon is measured and not drawn by eye: it is known by its shape alone, beside the gate's ring.
- Where another world's ships stand is told by the ground the card keeps of it: nothing more is made for it.

## Cost

None but while a map is open (`screened.rs`, `full`): a frame at a ship's controls asks for no memory.

## State

Works (2026-12-29), step MPS of [the maps](../../../docs/rust-plan/31-the-maps.md). Not done yet: the sights of a world one is not on; the name of every sight once the Region stop is there (MP5); "go there" on their cards
(MP2, one destination).
