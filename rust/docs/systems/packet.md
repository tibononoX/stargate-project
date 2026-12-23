# The frame's packet

## Job

An eye: how it is turned, how wide it sees, and what follows from that alone. Plain values, copied.
**Not its job**: where it is on a world ([a moment](a-moment.md)); how anything is drawn.

## Owns

- `packet/src/lib.rs`
- `packet/src/eye.rs`

**Door**: `Packet`, `Eye`, `Stood` (where an eye stood for a frame: [smooth edges](smooth-edges.md)); `eye` (`of`, `see`, `way`, `shifted`, `go`, `air_reach`, `axes`); `screens` (`Shapes`: what the [screens](screens.md) laid out, as lists; its `map`); `map` (`Map`, `Draw`, `Program`, `Meets`, `Value`: what the star map asks of the game's view, [screens](screens.md)).

Door sum: `1aa58d70`

## In and out

A view of today's: made at the end of a beat, read by `Scene::look`. A whole world: `world::moment` makes its `Moment` by `eye::see` and `eye::way`, and that is what `draw` is told.

## How it is built

`see`: from the eye's right, up and back to the window, its depth by how far ahead alone; `way`: from the window to the sky's ways; `of`: the eye back from how it saw.

## What is modular

A new thing to draw: a field here, filled by who knows it, read by its pass.

## What must hold

- An eye seen again from what it was seen by is the same: `the_eye_it_was_taken_by_sees_the_same`. What is ahead is in the middle of the window: `what_is_ahead_is_in_the_middle`. An eye rolled to its right (`Eye::roll`, since phase 5: in a ship that banks) looks the same way, its right dipped: `rolled_its_right_dips_and_it_looks_the_same_way`.

## Why so

Today's drawing reads the game's state where it stands, in hundreds of places: neither can change alone, nor run on a thread of its own.

## Cost

Some tens of bytes.

## State

Works. `world` may use it, so that both sides see by the same sums. With things that move (phase 4 and 5) the packet holds them too, and `Moment` goes into it.
