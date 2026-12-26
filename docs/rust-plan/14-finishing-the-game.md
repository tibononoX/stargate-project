# 14. Finishing the game: every plan left, in nine categories

Part of [RUST_PLAN](../RUST_PLAN.md). The plan the owner's overview shows first, with the gate.

**It is a sum, never told by hand** (the owner, 2026-12-23: "Rethink "finishing the game" plan to be a total of all the plans left, if new plan is made it should react accordingly, and is should have 9 main categories"). The nine categories are the nine headings of [RUST_PLANS](../RUST_PLANS.md), each plan a row under its own; a category holds the phases of its plans, as each plan's own page lists them and says
how they stand. So:

- **A new plan** joins by its row there, under one of the nine. There is never a tenth: what fits nowhere goes where a player would look for it.
- **A phase done, begun, added or dropped** is said in its plan's own page, and the category, the hours and the whole follow.
- **A chevron locks** at each ninth of the whole that is done, by its hours, the ninth at 100 %, in the order of the show; none is a category's (the owner, 2026-12-24: "the 9 categories
  shouldn't have an assigned chevrons to light up, chevrons should light up base on percentage of total completion divided by 9").
- **Nothing counts twice**: a phase another plan has taken says **Moved** (and where), one given up says **Dropped** (and why); neither counts.

Here: the work left that has no plan of its own, in the tables the index links; in what order all of it goes, and why; what the owner decided of it.

## Where it comes from

The evening of 2026-12-22 the owner asked "What's left of our plans?", then gave the order: "let it finish the space to ground plan, then once done make it continue and finish phase 9 of
rust conversion"; "bugfixes and optimization pass"; "have it do phase 10 as well after optimization"; "And yes I'd add the rework of the suns"; the plants going on beside. Then "display the
remaining "phases" [...] minimum of 7 phase for the gate and maximum of 9". Put in better order twice on 2026-12-23 ("reorganize this plan and name it better"; "That part is being taken care of already, can you reorgranize the
"Finishing the game" plan with the new workflow we have currently?"), it had grown to eleven phases told by hand; that evening it became what it is now, the weather in it with the rest. The step "the owner's walk over world 3000's
ground" was taken out the same day (the owner: "get rid of "You walk over world 3000's ground" step"): nothing waits for a walk any more.

It ends when the owner plays it in place of the web game, on their computer and in the browser.

## What has no plan of its own

Hours are guesses. A row that grows into a plan gets its page and its row in the index, and says **Moved** here.

### The clock at real time

| Step | What it brings | How it stands |
|---|---|---|
| C1 | **The worlds' clock at real time**: a day on Earth lasts 24 hours, every world's its own real length, the same moment for all; a player neither holds nor speeds it ([04](04-the-living-parts.md), its first section) | **Done**, 2026-12-23, by Game - 3D design |

### Through the gate

| Step | What it brings | How it stands |
|---|---|---|
| W1 | **A ride as long as the loading**: the wormhole stretches till the arrival is ready ([06](06-the-phases.md), 9c, v) | **Done**, 2026-12-23 |
| W2 | **Woods and plants there as one steps out** ([06](06-the-phases.md), 9c, w) | **Done**, 2026-12-23 |
| W3 | **The wormhole's look made better** | **Done**, 2026-12-25, by Game - Wormhole look, on its branch till merged (the owner: "Have a dedicated session to work on improving the wormhole in & out effect based on two videos I'll send it"): going in and coming out. The code and the older clips' figures are read; the two videos came that day, are measured, and [its five steps](../wormhole-plan/in-and-out.md#the-steps) have the owner's OK. Put off until then on 2026-12-23 ("Wormhole visual and sound itself will need some more improvements but that's for later") |
| W4 | **The wormhole's own sound** | **Done**, 2026-12-24, before its look, not heard by the owner yet: the owner, "Bring back the sound of the wormhole (webgl version had a decent one you can improve upon)" ([S13](21-the-sound/06-the-steps.md#the-steps)) |

### Speed

Quicker everywhere, the look unchanged. Where the time goes: [13, what was built](13-one-flow-from-space/what-was-built.md), its table of costs. The ground's own two steps on speed, G1 and G2, are in [its plan](20-the-ground/06-the-steps.md).

| Step | What it brings | How it stands | Hours |
|---|---|---|---|
| V1 | **A much shorter first load** | **Done**, 2026-12-23: a world loads in a few seconds, its window answering all the while (5f18b324) | |
| V2 | **The open sea and the river banks**, the slowest views | **Done**, 2026-12-23 (e66d0d08): the open sea from 1 km up 24.4 to 5.7 ms, a coast from 400 km up 22.2 to 4.5, a river's bank 9.8 to 8.6 | |
| V3 | **What costs most, measured in every kind of view** | **Begun**, 2026-12-23: **at Ultra, as the owner plays, since 2026-12-26** (`--quality=ultra`; all before it was at High): twenty kinds of view at 2560x1440 take 6 to 13 ms of the card, a bare hill from 200 m up 18.8, now 17.3. That hill taken apart, a part out at a time: its colours' 12 ms are its covers and its lines (some 4), the looks its ground is laid in (2), its textures (2) and ten more of 0.3 to 0.8 each, all of it seen; the stones, sticks and leaves its program holds and never lays there cost nothing. Its smallest textures let go sooner would give 0.4 ms, there alone: left as it is. Lighter now only by asking less often, not by finding waste; the planet from high up 0.4 to 0.9 ms lighter. At 1600x900 with no limit the open game holds 113 to 120 frames a second, on foot, low and fast, from space: there the processor's 5 to 9 ms a frame come before the card's 4 to 6. Before: steep snow and round rocks done, a moor among rocks 59 to 85 frames a second; flying low, 60 m up over a moor, 19.7 to 12.7 ms a frame; the pass that draws the land's shape, a quarter to two fifths lighter everywhere; the land's colours past the near ground, 11.1 to 9.9 ms from 400 m up and 9.7 to 8.7 from 12 km; its fine relief from high up kept for all of it, 75 to 104 frames a second from 12 km, 70 to 91 from 40; the near ground's program without the far planet's rules it never used, 88 to 100 frames a second on foot, 75 to 103 from 400 m up, 72 to 119 from 600; the rivers' carving lighter, 0.1 to 0.3 ms in every view, and a wet forest's nearest trees first, 86 to 92; the sea without its floor where it cannot show, 106 to 138 frames a second over a cold sea, 119 to 193 over a warm one, 125 to 161 from space; steep ground with deep stones, 71 to 175 (the owner, 2026-12-24: "Use the new version"); grass and tree crowns seen from afar, 0.3 to 0.5 ms less in seven kinds of view (2026-12-24); the far land's colours and its air, 0.1 ms less; next, the land's colours still, 3 to 6 ms of 6 to 10: its air and its light. Its ground's textures and the rocks are left alone while they are made anew (the owner, 2026-12-24) | 1 to 2 |
| V4 | **Near worlds lighter on the graphics card** | **Begun**, 2026-12-24: a near moon without air no longer draws an air nothing read, and any near world is drawn only in the part of the window it fills: 1600x900, a small moon from 1,500 km 0.54 to 0.12-0.28 ms a frame (two timings), a middle one from 3,000 km 0.82 to 0.41-0.44, all of it by the air; the part of the window saves a planet with air 0.3 ms of its sky, 0.75 at 2560x1440, a moon nothing. Next, a near planet with air, by far the dearest: 4.8 ms from 9,000 km, 10.7 at 2560x1440 (timed alone), of which its land's colours 3.6 and 8.4. Its air, summed anew at each pixel there, in 8 steps where it had 16, the picture the same: 1.1 ms less from 9,000 km at 2560x1440, 0.7 from 14,000, 0.1 from 40,000 (`fromHigh.wgsl` `airToSeen`); seen from its moon, 4.8 to 4.2 ms in all, 10.7 to 9.3 at 2560x1440. **A near planet has its far land prepared**, 2026-12-24 (the owner, shown the two side by side: "Yes, give it"; [the land baked for afar](../../rust/docs/systems/the-land-baked-for-afar.md), `desk/src/far_land.rs`): seen from its moon it looks as from its own orbit, and takes half: 4.24 to 2.17 ms from 9,000 km at 1600x900, 9.26 to 4.67 at 2560x1440, for some 210 MB more of the card's memory; a moon without air, which gains nothing by it, has it only as one nears it. With it two late frames on the way to another world mended: 222 ms as one was first drawn, 60 as one's own changed, 47 at most now. **What a frame is drawn in is one for all the worlds drawn in it**, 2026-12-25 (`pictures::SHARED`): each had its own, some 120 MB a near world at 1600x900, 280 at 2560x1440. **And the late frames on the way to another world**, the same day: a near world's scene is opened on a job's thread, the world one leaves too, before the switch (`desk/src/opens.rs`), what a world begins with worked out on one, a moon's map put on the card four squares a frame: from the planet to seed 107's small moon at 1600x900, the switch 55 to 6 ms, the slowest frame 126 to 39. **Then the grounds of the sky's other planets**, made on a job's thread too: the same flight timed alone, half its frames in 2.2 ms, the switch 7.8, and three over 14 on the way: 34, 27 and 17, one after another, as the scene of the world one leaves begins to be opened (`desk/src/opens.rs`, `desk/tests/jumper.rs` `a_small_moon_s_land_is_drawn_beside_and_taken_over_unchanged`). Then the memory each takes, 0.28 GB | 1 to 4 |
| V5 | **The rest made quicker**, the slowest first | **Begun**, 2026-12-25, by **the ground seen close up** (the owner, the same day: "work on optimizing that"): round the gate, the DHD, the jumper's legs and the stones' lips the ground was worked out anew at every frame (`made/near_kept.wgsl`); read now from the rings it is kept in, as everywhere else near. 2560x1440, the card's whole frame: over the DHD, looking down at a wet forest's floor, 17.9 ms to 11.3; by the jumper's leg 32.8 to 17.8; by a stone in the woods, on the moor, in the meadow 13.4 to 14.1, 7.1 to 7.3, 8.1 to 8.5 (what is read costs a little more where little was worked out anew). The look held: 18 places with and without. **The processor's work each frame**, 2026-12-26: the ground's height read eight places at a time and kept (a fifth of a frame flown low), what the hills and the woods hide in half the time, a piece's volcanoes looked for once, not each frame. At 1600x900 at Ultra with no limit eight places of nine now hold the screen's own 120 frames a second (113 to 120 before); on foot, through the gate, low and fast, up and down again at a limit of 60, no frame over 17.4 ms once a world is open. **A first start with every shader to compile**, the same day: 50 s to 43, the picture and the card's time the same. **The ground near a river, the gate's too, no longer worked out for nothing**, the same day: on foot by the gate 11.5 to 10.9 ms of the card, looking down there 8.2 to 7.7, a snowy meadow 6.2 to 5.4, a frozen valley 8.7 to 6.8 (2560x1440); a bog's pools, gone within 100 m of one's feet, are back. **The last hitch at the switch between worlds**, the same day: flown from the owner's own moment to the moon and back at a limit of 60, the longest frame 62 to 25 ms going, 65 to 27 coming home (the finished version timed alone; 21 and 20 before its last mend, for a moon come down to at full speed), 60 a second all the way. What a frame waited for is made and blanked beside it (`draw/src/blank.rs`): the land's pages near and far, the pictures of trees and stones, the woods; the sun's maps go on from one world to the next. Next: the slowest views of all (V3) | 3 to 6 |
| V6 | **From one world to another without a sign of it** (the owner, 2026-12-25: "the switch should be purely seamless with no flicker or visual "reload", user shouldn't be able to tell when it happens") | **Done**, 2026-12-25: there and back between a planet and its moons, the frame another world's takes the jumper in is as near the one before it as any two are (0.09 and 0.15 of 255 on the mean; two ordinary ones, 0.09), and none after it changes at once. Flown in an open copy at 60 frames a second, nothing else running: the longest frame in the second of the change took 30 ms going down and 17 coming back. At first the planet and the cockpit brightened twice over for a second and a half, the planet turned from grey-teal to blue, the windshield's rim lost its speckles, a mark hopped, the height went from 232,048 km to 113, and that frame took 420 to 720 ms. Now all that goes with the jumper is handed over, the height is told over the world that holds it from before the change, what stands on the land is made and put on the card beside the frames, a little at a time, the change waits till all it needs is made, and the world left is let go of some frames on (`rust/desk/tests/seamless.rs`) | |
| V7 | **What an hour of play was slow at** (the owner, 2026-12-25: "analyze it thoroughly and make a list of things that are wrong. Then, I want you to fix all of the issues you found") | **Done**, 2026-12-25: flown again from the same seconds, before and after: low and fast over the land 31 to 38 frames a second to 57 to 60 (a frame's work 30 ms to 15), climbing off a wood 36 to 51 to 56 to 60, from space over it 33 to 55 to 60; the 100 to 130 ms frames before a moon and each 1.5 km flown gone; the frame that comes out at another gate, 144 to 274 ms, a map's first opening, 95 and 200, made ahead; a development build's look at its files, 2.5 ms of every third frame, and what a late frame printed, 100 ms of the next, off the frame's thread; a jumper left in flight flies on as the run starts again; each frame shown for as many of the screen's refreshes as the last (`desk/src/in_step.rs`): low and fast over the land, of 1,540 frames 46 were seen for one refresh and 47 for three, 8 and 10 now | |

### The finishing touches

| Step | What it brings | Done when | Hours |
|---|---|---|---|
| F1 | **What the first plan's phases left over** ([06](06-the-phases.md), "Left for later, by phase", and 9b's f); on hold, by the owner | Each done, or in the backlog on the owner's word | 1 to 3 |
| F2 | **The older mended bugs looked at**, and closed (the owner, 2026-12-23, asked whether to do it then: "Not now"). **Done**, 2026-12-24: since the owner let each session close what it tested itself, none of them waits on the page any more (125 there is newer, the browser's) | None left on the page Issues | 1 to 2 |
| F3 | **Quality levels**, set from measurements, weaker cards too | Each kind of card holds its frames | 1 to 3 |
| F4 | **A lost graphics card** met in the whole game. **Begun**: met by the game and the editor when lost on purpose; two faults left, the view dark after it (ticket 144) and a world held beside (151, read in the code, not tried) | It goes on after one, wherever it comes | 1 to 2 |
| F5 | **The installer** | The owner installs it and plays | 1 |

## In what order, and why

The categories are by what a player sees, not an order. A session takes the next step of its own plans; between plans, this holds:

1. **The light and the suns stay behind a switch** until the owner's yes, today's look kept meanwhile; the suns come after the light, whose floats they need, but their first step can start early.
2. **Nothing of the weather one can see before the new light and the suns** (the owner, 2026-12-23); its calculations change nothing in the game and could start earlier. Each of its phases begins on its own OK, and none has one
   ([its order](../rust-weather-plan/12-phases.md#the-order)).
3. **The ground's textures came first** ("before going further in the ground work", the owner, 2026-12-23): chosen from pictures and in the game since 2026-12-24, so its next steps wait for them no more. Its gloss (G6) comes after the new light, or it
   would be built twice; what answers the rain (G8, G9, G16) with the weather, some of whose hours are the same work.
   **How plants look is built on top of both** (the owner, 2026-12-24: "make sure this plan build on top of the light plan and ground plan"): its measure now, its looks in the editor meanwhile, in the game after the light's
   steps L3a and L5 and the ground's G14 ([its order](22-how-plants-look/07-on-the-light-and-the-ground.md#the-order)).
4. **The inside of a mountain range** (18, steps 5 to 7) waits for nothing more: done, 2026-12-24.
5. **New sounds go straight in the game**, and are put right as the owner hears them (the owner, 2026-12-24: "just improve the sounds and put them in"); till then each was to be chosen in the audio tuner first.
6. **Flying better comes after the HUD** ("Have [UI - Jumper HUD] work on that whole plan when it's done with its current one", the owner, 2026-12-23): four of its five phases done on 2026-12-24, the last, on the land, waits for their word.
7. **Quality levels, DLSS and the installer come late**: the light and the suns change what a frame costs, so levels set before them would be set again. DLSS waits for
   NVIDIA's terms, the owner's to accept ("It'll wait").
8. **The browser goes on beside all of it** ("The browser version should replace completely the Play in 3D from the current rebuild branch", the owner, 2026-12-23). Taking Play in 3D's place no longer waits for the rest
   ([17](17-in-the-browser.md)); what it installs and each push are asked of the owner first.

## Beside them, all along

Work with no end is no phase: it has a session that stays, and a page of the overview of its own.

- **Bugs**: Debug - Tickets, from the page Issues. Each session closes the tickets it mended ([WORKFLOW](../WORKFLOW.md), 8). A failing test is a ticket too.
- **Merging**: Tool - Merging. **What to look into or plan next**: Doc - Research and plans. A plan it writes gets its row in the index once the owner agrees to it, never before.
- **What waits with no plan**: [the backlog](../BACKLOG.md). It is not counted: nothing there has been agreed as work.

## Changing it

A plan's row and its category: [RUST_PLANS](../RUST_PLANS.md). A step: its plan's own page, or the tables above. Another page names a category by its name, never by its number. Until the evening of 2026-12-23 its phases and steps were told
to the overview by hand (`p6-03` and the like, in older commits and pages); what was told then is kept beside the overview's files (`plan-2026-12-23-evening.json`, and those before it).
