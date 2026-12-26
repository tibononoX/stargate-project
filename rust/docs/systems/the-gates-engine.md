# The gates' engine

## Job

What every gate of the network does, from what players press and from the clock: dialling, locking, opening, the iris, who goes through, who dies; which sounds are heard where. And glyphs and addresses: a seed's own, with its gate's own point of origin (`OWN_ORIGIN`, 41: no address holds it, so every such gate reaches every other both ways; today's since 2026-12-17), and the canon worlds' (`canon`: the show's worlds and Earth as a new database of today's server has them, written by `tools/today/canon.ts`; those whose point of origin the show tells keep it).
**Not its job**: keeping time, sending, or drawing: who runs it calls `step`.

## Owns

- `rules/src/gate.rs`
- `rules/src/gate/run.rs`
- `rules/src/glyphs.rs`
- `rules/src/address.rs`
- `rules/src/canon.rs`
- `tools/today/canon.ts`
- `rules/src/timings.rs`
- `rules/tests/gate.rs`

**Door**: `step`, `next_wake_at`, `gate_of`, `ring_angle_at`; `GateWorld`, `GateEvent`, `Cue`, `Outcome`, `StepContext`; `seeded_address`, `check_address`, `route_kind`, `dial_sequence`, `GLYPHS`, `OWN` (a gate's own point of origin as a glyph), `TIMINGS`; `canon::CANON`, `canon::canon_of`. The ring turns to a glyph by the gate's own order (`ring::ring_angle_of`), its point of origin on top at rest.

Door sum: `31362245`

## In and out

In: the gates that are not at rest, an event, the moment (the server's ms), the planets. Out: the gates after, the sounds with their moments, which gates changed, what came of the event. Any thread.

## How it is built

`step` plays every deadline that is due, the soonest first, then the event, then what that made due. Ask `next_wake_at` when to call it again with `GateEvent::Tick`.
A gate is told by its number everywhere in a step: nothing holds one while another is changed. A gate that comes back to rest leaves the world.

## What is modular

- A phase: a name in `GatePhase`, what ends it in `end_of_step`, what its time running out does in `timed_out`.
- How long anything lasts: `TIMINGS`, or other `Timings` in the context.
- A hidden world: among the planets, marked `hidden`; `find_hidden` says which has the address dialled.

## What must hold

- Three trips are today's, every state, cue and outcome: `the_trips_are_today_s`.
- A gate that leads nowhere (`PlanetInfo::leads_nowhere`, P3W-451's) locks on any address there is, opens 0.2 s (`nowhere_max`) and shuts, takes nobody, and the gate dialled never stirs: `the_black_hole_s_world_strands_whoever_comes` (desk/src/dialled.rs; the owner, 2026-12-25).
- And 1,600 events at random on four gates, dialled by hand and by themselves, one of them hidden, with irises, deaths and time running out: `gates_at_random_are_today_s`.
- A seed's own address is today's, a thousand of them: `its_address_is_today_s`.

## Why so

The random ones were added since the three trips name their ways to dial in capitals, which today's engine takes for neither: none of them dials as Earth's gate does, nor has an iris. They stay held, less the chevrons' sounds they leave out.

Too many deadlines at once stop the step here, where today's throws.

## Cost

Not timed.

## State

Works. The show's worlds' addresses are told by its tables, left in today's game.
