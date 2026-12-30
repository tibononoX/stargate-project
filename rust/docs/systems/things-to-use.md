# Things to use

## Job

What the use key (F) acts on, on foot: which of the things round him a press is for, what the corner says of it, the thin line round a door or a seat in the view. What a press does happens at once.
**Not its job**: what each thing does ([the jumper](the-jumper.md), [the Tel'tak](the-teltak.md), [the gate dialled](the-gate-dialled.md)); how the corner's hints are drawn ([the window](window-and-devices.md)).

## Owns

- `sim/src/used.rs`, `desk/src/using.rs`
- `draw/src/outlined.rs`
- `draw/shaders/outlined.wgsl`, `draw/shaders/pass/outlined.wgsl`

**Door**: `sim::used`: `Event`, `Entry` (`of`), `Outlined`, `Met`, `looked` (the nearest box a look comes to), `chosen` (the one a press is for). `Flown::to_use`, `use_says` (the hint's words), `outlined` (a beat of the line), `outline_laid`; `desk::using::Used` (`outlines`: the player's setting). `draw::outlined`: `Seen`, `Block`, `BLOCK`, `Line`; `Scene::outlined_put`, `outlined_has`, `outlined_told`.
What others give it: `Boarding::to_use`, `lined` (`desk/src/boarding.rs` `Lined`); `sim::dhd_use::{part_on, dhd_hint}`; `Flown::lens`.

Door sum: `99189945`

## In and out

In: his eyes and the way he looks, the ship at hand and its doors as they are, the DHD where it stands, the frame's own eye. Out: the entry a press is for (`aboarding.rs` does the ship's, `stands.rs` and `dhd_hand.rs` the DHD's), the hint's words (`hinted.rs`), one block of numbers on the card.

## How it is built

**One press, one thing**: the nearest looked at; what is only within reach (the DHD, seen from behind him) comes after. A thing that is a box is looked at by `looked`, one for every ship; the DHD keeps its dial's own shape, 38 keys and a dome.

**The line** (the owner, 2026-12-29: "it needs to be more discreet, just an outline, and toggleable in the interface settings"), round doors and seats alone (the same day: "Some outlines don't need to exist: on the dhd for example / keep outlines for stuff like doors and seats for now"): one pass over the view by its depth, in the pass `hud`, before the HUD's marks. Each pixel's place is worked out in the thing's own frame; what lies in its box is the thing, and the line is where that ends, some 2 px wide, soft, white at 0.6. No line where something 0.25 m or more before the thing hides it.
Drawn in the view's own size and only in the part of the window the box is seen in. It comes in 0.12 s and goes in 0.2, one before another's comes. Options, Interface, "Outline what you can use" (`ui::settings::Interface::outlines`), On at first; the hint is said either way.

**What is taken for the thing** (`desk/src/boarding.rs` `Lined`): a door, open or shut, by its way through (`craft::Spec::openings`; the jumper's leans as its wall does), the Tel'tak's hatch by its face as far out as that is (`craft::Rooms::mouth`), told by itself and not by what lies in it; the jumper's ramp by its own outline (`ramp::taken_up`), turned about its hinge as it is; a pilot's seat by its outline from its side (`SEAT_SIDE` of the jumper's `cabin.rs`; `craft::Rooms::seat`), for the dashboard or the wall is as near as its cushion; another seat by the box it is looked at in, from 7 cm over its foot, or the floor would be of it. None round the DHD, the Tel'tak's green ball and the hood over it, the panels that work its doors: `lined` gives none for them, and only the corner's hint tells of them.

## What is modular

A thing to use more: its `Event`, its `Entry` where `Flown::to_use` gathers them (what the hint says, its key pressed or held, how far from his eyes, what is outlined, none but for a door or a seat), and what the event does, done by who made the entry. Its line asks for no change in how it is drawn: its frame and its box (`Seen`), an outline in it if a box is not enough.

## What must hold

- A press is for the nearest looked at, then for what is in reach: `a_press_is_for_the_nearest_looked_at_then_for_what_is_in_reach`, `a_look_meets_the_nearest_box_that_is_clear`.
- A line goes round doors and seats alone: `doors_and_seats_alone_are_outlined`.
- The line goes before another's comes, and none is drawn with the setting off: `a_line_comes_round_what_is_looked_at_and_goes_before_another`; it is looked for about the thing alone: `a_line_is_looked_for_about_the_thing_alone`.

## Why so

**No hand goes out to a thing** (the owner, 2026-12-29: "remove the hands animation to reach out to things completely"): built, and taken out.

By the depth and a box, not by the thing's own drawing: the ships, the gate and the DHD are each drawn their own way, and none of them has to know. A light on the thing itself was tried first: too much, and it drew the box's square on the floor.

## Cost

At the jumper's inner door, shut, in a window of 1600 by 900 on world 3000 (2026-12-29, alone): 60.0 frames a second with the line and without, the longest 17.2 and 17.3 ms. The game is held to 60, so this says that it takes no frame away, not how long its pass takes: that was not measured.

## State

Made on 2026-12-29 (PE4 of [its plan](../../../docs/rust-plan/30-the-person/07-the-steps.md)), seen in an open copy: the jumper's ramp, door, pilot's seat and bench, the Tel'tak's hatch, hold door and pilot's seat.

