# The trip through the gate

## Job

From world to world through the gate: the world an open wormhole leads to is made ahead, unseen; one on foot who steps into the event horizon is, once that world is ready, before the gate there, as far aside as one went in, and steps out of it by oneself. The gates' machine goes with one: the gate there is the same wormhole's other end.
**Not its job**: making a world ahead ([a world flown over](a-world-flown-over.md): `ahead.rs`, `switching.rs`); the gate's machine ([the gate dialled](the-gate-dialled.md)); the tunnel seen meanwhile ([the tunnel between two gates](the-tunnel.md)).

## Owns

- `sim/src/passing.rs`
- `sim/tests/passing.rs`
- `desk/src/tripping.rs`
- `desk/src/ending.rs`
- `desk/tests/trip.rs`

**Door**: `sim::passing`: `steps_in`, `aside`, `steps_out`, `STEPS_OUT`, `WIDE`, `DEEP`, `EYES`, `ASIDE`; `desk::tripping`: `Trip` (`going`, `steps_out`, `gone`); `Flown::trip`, `Flown::by_gate`.

Door sum: `0130af60`

## In and out

In: where the gate's open wormhole leads (`Dialled::leads`), where one on foot is from the gate, the gates' machine's word on who enters (`GateEvent::EnterWormhole`). Out: the world there one's own (`Flown::over_to`), the eye before its gate, the gate there with the machine.

## How it is built

`Flown::trip`, each frame after the ships' worlds: while the gate leads to another seed's world, that world's gate land is asked for (`Made::ahead`), then its sky, land and scene (`Making`). Stepping in is today's rule (`CameraTrial.tsx`: within 2.4 m of its middle, from before it, past 0.12 m before its plane, 0.35 m sooner through one's own eyes, which the program always counts, behind him too: 0.47 m), only once the wormhole is ready and on foot, not seated (`tripping.rs`), and the machine says what comes of it: only `Outcome::Travel` takes one. One comes out as far aside as one went in, but never more than 1.4 m (`passing::ASIDE`); stepping out by oneself and nothing of one's own moving meanwhile are in `beats.rs` (`afoot`), the arrival in `Flown::trip`. Where no way through the galaxy is found there is no tunnel: one arrives as soon as the world there is ready. Between two gates nothing of one's own moves, and the tunnel is what is seen (its way: `Galaxy::wormhole_way` between the two worlds' places); the world there is one's own once the tunnel is all white, which then goes from over it. There: `over_to` with no ship's body (another system: the worlds held near the one left are let go), the eye 0.3 m before the gate's middle, one's back to it, as far to one's right as one went in; the machine kept, seen from the planet there (`Dialled::there`). Then forward by oneself till 1.1 m before it, 1.2 s at most, or till the player asks to go anywhere (`voyage.ts` `stepsOut`).

## What is modular

What is seen between the two gates: a `Tunnelled`, the arrival held till it is all white.

## What must hold

- One goes in from before it only, within its width: `one_goes_in_from_before_it_only`.
- One comes out as far aside, and stops right in front: `one_comes_out_as_far_aside_and_stops_in_front`.
- Walked into, the open gate takes one to the world dialled, before its gate, the wormhole's other end open there: `one_steps_through_the_gate_to_the_world_dialled`.

## Why so

The other world is made while the wormhole is open, not as one steps in: on this machine it is there 1.5 s after one walks 3 m to the gate, where today's page takes some 8 s under its tunnel.

## Cost

A second world held while a gate is open outwards (its land, its scene on the card): let go when the gate shuts.

## State

Written on 2026-12-20 (phase 6, step f). The ends at the gate are today's (by its back, by the wrong end, by the kawoosh: one is put back before the gate, a line printed), with the ripples of a touch. Not yet: what tells the player of an end on the screen; one's view kept from world to world; coming by ship through a gate.
