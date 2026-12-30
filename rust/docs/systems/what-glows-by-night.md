# What glows by night

## Job

What of a world's plants gives light of its own at night: on which worlds, which kinds, which part of each, how brightly and in which hue; that light near, far, and on what is near it ([the plan](../../../docs/rust-plan/22-how-plants-look/11-what-glows-by-night.md)).
**Not its job**: the plants themselves ([a world's species](a-worlds-species.md), [plants made](plants-made.md), [what creeps at a gate](what-creeps-at-a-gate.md)); the lamps' list it gives its light to ([the light that falls](the-light-that-falls.md)).

## Owns

Its numbers, `world/src/numbers/glows.rs`, are [a world's numbers](a-worlds-numbers.md)'; its lamps, `desk/src/glowing.rs`, are [a world flown over](a-world-flown-over.md)'s.

- `world/examples/glows.rs`
- `draw/shaders/glowed.wgsl`
- `draw/shaders/glowed_near.wgsl`

**Door**: `world::numbers::glows` (`Glows::of` a world, none where nothing glows; `tree`, `creeping`, `small`, `bush`, `mushroom`, `left`: a kind's `Glow`; `Glow::told`, `mean`, `afar`: as the card and the lamps have it), `Mapped::glows`; `glows_plant` near, `glowNow_`, `glowChance_`, `glowAfar_` far; `desk::glowing::Glowing` (`tree`, `small`, `lamps`), `Flown::plants_shine`.

Door sum: `4fd0bfc1`

## In and out

In: the world's seed, its covers, how long its nights are, whether its life is strange; each kind's form. Out: two numbers of each kind's own (`Tree::u_shares` z, w: the parts and how bright; the hue), its mean for its far pictures (`Afar::u_glows`, `SownKinds::glows`), lamps in the shared list.

## How it is built

**In cd/m²**, like all light here: the shaders divide by what the eye is used to (`fr.u_adapted.y`), so that by day the sun drowns it and nothing says "at night"; each plant comes on at its own moment of the dusk (`glowNow_`, by how light it is among its kind).

**A part, never the whole** (`glowOf_`): lights on one or two cards of leaves in five; along the veins; patches in the bark's cracks at a trunk's foot; the ends of what hangs; flowers and fruit; a mushroom's gills. Past where a pixel tells them apart, each its mean, the same that its far pictures have (`LIT`). A far crown keeps lights of its own (`glowAfar_`): in places two pixels wide at least, wider by degrees as it goes off, one spray in forty lit forty times as bright, and the more sprays a place holds the nearer all are to that mean. Small things' far pictures have the same. Told of them is what their models give where the pictures take over (`AFAR`, `Glow::mean_afar`), three times what they give close by, since a light is drawn no thinner than a pixel; on the ground, what they give close by (`LIT`). So a wood has no line past which it is one flat grey band (ticket 237).

**On the ground** (`glowing.rs`): the trees within 30 m one by one, its crown a lamp and its foot another, small things by patches of 3 m within 16 m, a field's together little more than a few scattered ones (`FIELDED`), each as strong as what of it glows is wide, told soft (`Lamp::soft`): many small lights over a patch light no hot spot. The strongest first, beside the gate's own.

## What is modular

Another part that glows: a bit in `glows.rs`, its share in `LIT`, its place in `glowOf_`. Another plant: which sort it is, `Own::glow`.

## What must hold

- Most worlds have none; wet closed ones the most; strange ones always: `most_worlds_have_no_plant_that_glows_and_wet_closed_ones_the_most`.
- Where some do, one kind at least, seldom most of them: `a_world_where_some_glow_has_one_that_does_and_few_have_most`.
- The card has it whole, all in its world's hue: `a_plant_s_glow_is_told_whole_and_its_world_s_hue_kept`.
- They come on one by one, on the ground as in the picture: `plants_light_up_one_by_one_as_the_shaders_have_it`.
- No lamp is seen to light up, nor more told than the card takes: `a_patch_s_things_are_one_lamp_and_none_is_seen_to_light_up`, `there_are_never_more_than_the_card_takes`. A field that glows does not light its ground as day: `a_field_lights_its_ground_little_more_than_a_few_do`.

## Why so

In cd/m² rather than a switch for the night: dusk, a full moon, a torch and the gate's light all take of it what they should by themselves. Its light on the ground alone is told five times as strong as it would be (`FALLS`), or a lit wood would light its own ground less than the stars do.

## Cost

Timed alone on 2026-12-27, 2560 by 1440, against the game without it, twice each: by night in the woods of world 331, where most of what grows glows, 11.4 to 12.5 ms a frame on foot (86 to 78 a second; half of it the trees' own pass, the rest the lamps on the ground and the things) and 10.9 to 11.2 from 45 m up; on world 3000, which has none, the same in its woods and some 0.15 ms more in its jungle.

## State

Built on 2026-12-26. Not run in the browser version.
