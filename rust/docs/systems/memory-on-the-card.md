# Memory on the card

## Job

The numbers and pictures of what is drawn put on the card, bound by the names the shaders give them; and all of it made again from what the processor keeps.
**Not its job**: the frame's own pictures ([the frame list](frame-list.md)); who writes a view out ([benches and pictures](benches-and-pictures.md)).

## Owns

- `draw/src/given.rs`
- `draw/src/data.rs`
- `draw/src/groups.rs`
- `draw/src/scene.rs`
- `draw/src/blank.rs`
- `draw/src/writes.rs`
- `draw/src/belt.rs`
- `draw/src/cuts.rs`
- `desk/src/laying.rs`
- `desk/tests/tables.rs`

**Door**: `Given` (`read`, `empty`, `hung`: whether walls hang from the land's edges), `given::walls`, `Files`; `Scene` (`new`, `new_beside`: one drawn only to be laid into another's, made on any thread of what that one lends it (`Scene::lends`, `Lends`: its programs, `programs::Lent`; the pictures they share, `pictures::Common`, `pictures::SHARED`), its programs then asked for (`asks`), [a world on the card](a-world-on-the-card.md); `again` (its layers hidden kept), `hide`, `hidden` (its layers hidden: [the frame's list](frame-list.md)), `give`, `look`, `live`, `land`, `resize`, `resize_by` (one beside another's, sharing that one's), `drawn_as` (at so many points at the most), `drawn_size` and `size` (what the world is drawn at; the window's, `pictures::Size`: [drawn at fewer](smooth-edges.md)), `tables`, `bytes`; `seen_deep`: the last frame's depth and its window's ways, for a viewer laying something over the view by where each place is, the Ascended Editor's; its `marks` go with it to another card; its `trees`: [trees drawn](trees-drawn.md); its `things`, its `sown_far` (a world's own kinds far off) and its `stone_far` (its stones): [things drawn](things-drawn.md); its `grass` and its `meadow`: [grass](grass.md)); `groups::Source` (its `numbers`: another world's numbers bound in the place of this one's, its ground baked from afar); `desk::laying` (`beside`, `Laying`, `Leaving`, `gives_way`, `Held`, `Put`); `Queue` (a card's queue: `put`, `lay` and `lay_sizes`, `send` and `send_all`, what a frame writes and sends; `open`, by the window's each frame, `shut` as its card is given up; a copy of it writes the card's own way); `cuts::Cuts` (`new`, `cut`, `ended`: the window's frame in short parts, `Scene::cuts`) and `cuts::ready`. `writes::After`: what is done once orders given with `writes::Queue::later_then` are sent; at once in a page.

Door sum: `b835cf14`

## In and out

`Given::read` takes files by name (from a disk, or fetched by a page). `Scene::new` puts them on a card; `look` moves the eye: the pieces, what hangs on its place, the sky's ways. On the frame's thread, but `Given::read`. `Given::empty`: nothing yet, for a world told moment by moment ([a world on the card](a-world-on-the-card.md)).

## How it is built

- Four groups: the world's and the frame's numbers with the samplers; the land's lists and maps; the air's pictures; what is a program's own. The first three are bound once a pass, for all programs alike.
- What is bound is found by its name in the shader: `bound::made` says the name, the place, the kind.
- `Scene` keeps the `Given`: a card lost, `again` makes the rest on another.
- Direct3D gives a program some 4,090 tables of 64 views, whatever the card's memory; past them whatever is made is "out of memory". wgpu keeps a view of each layer and size of every picture drawn into, some 190 tables for a world's relief pages and as many for its far land's: a view of one layer of a picture with many is had as it is drawn into and let go of, never kept (`Pages::into`; ticket 268; `desk/tests/tables.rs`: a world and four more as whole must fit).
- A picture never written is blanked by wgpu in the first frame that reads it, each layer and size a pass of its own: some 12,000 for a world's pages, 32 ms of the frame its
  frame took the jumper in. What is large is blanked by the job that makes it (`blank.rs`: zeros copied, no pass, whose lists took more than a gigabyte for a while: `every_layer_is_blank_at_every_size`), 128 layers a go, the frame let through between two, and no longer once its relief is about to be wanted (`Ahead.hurries`; `WholeAsked::make`,
  `Afar::made_blank`, `Room::blank`).
- What a job makes is put there by another job while one plays (`desk::laying`: `Laying`, `beside`), and no frame waits for it; in a browser's page with threads it stays on the page's own (`Laid`). A job of one's own (`Hand`) that puts things there itself, as the caves' does, holds the card by `Held` and leaves them as `Put`: never a `wgpu::Device` nor a buffer in what a job keeps, or the page does not build. Orders of many passes that the window's thread writes apart from its frame are closed by jobs, up to eight at once (`Closing`: closing a tree's pictures was half of their time there, as samples had it on 2026-12-31): they go with the frame that finds them closed, in the order they were written, and only from that frame on is what they make drawn. The card's memory is one thread's at a time: large things go there one by one, a frame let through between them (`gives_way`). What drew a world is let go of some frames after its last (`Leaving`): at once, the card's list of the frames sent was its last holder, and the frame that next looked there gave back a world's gigabyte itself (456 ms, 2026-12-25); through a gate, the old land, the worlds held and their scenes too, one a frame, each on a job's thread.

## What is modular

Another picture or list for a shader: its line in `draw/shaders/bound.wgsl`, its data under the same name. One that changes each frame: [its recipe](../recipes/a-list-each-frame.md). A whole group more: no, the web has four.

## What must hold

- Orders closed by jobs go in the order they were written: `what_is_closed_comes_in_the_order_it_was_written`.
- What is let go goes some frames later, one a frame: `what_is_left_goes_one_a_frame_once_no_frame_draws_from_it`.
- A card lost is met with the same picture: `a_lost_card_is_met`. The next may be had another way (Vulkan where Direct3D gives none any more): how programs are given to it is the scene's alone (`Scene::trust`), asked anew for each card, and no one keeps another copy of it: `two_worlds_are_drawn_beside_at_once_and_a_card_lost_there_is_met`. The lost one's scene is let go of before another is made, so that the two are never held at once.
- A block of another length than its shader's is refused: `a_block_of_another_length_is_refused`.

## Why so

Names in place of numbers: today a texture's place is a number kept by hand in each shader's caller.

- What a frame writes into the card's buffers goes by `Queue::put`, a picture's rows by `Queue::lay` (one after another with nothing between: `rows_are_laid_as_they_are_told`), orders by `Queue::send` (`writes.rs`), never `write_buffer`, `write_texture` nor `submit`: the queue's own way asks the card for memory at each write, and waits there while a job takes a large piece of it: `nothing_is_written_or_sent_another_way`, `what_is_written_by_kept_memory_is_the_same`. What it keeps of the card, and the stretches' marks (`laps.rs`), are the queue's own (`writes::Queue`) and go with it: a thread's, they were let go of as the program ended, its other threads gone, and the driver waited for one of them for ever (2026-12-31).
- Orders nobody asks an answer of wait for the next that are sent (`Queue::later`), before them, in their order, what was put before each with it; what is to be done once they are sent goes with them (`later_then`: a sun's map's time asked back). Draws of a pass each, told each its own numbers, are written into one list with what is put before them (`Queue::within`: the horizon, the burst, the trip, a far ship); 64 of either go by themselves, where no frame comes to take them: `what_waits_goes_first_in_its_order`. The horizon, the burst, the trip, a far ship and the trees' and stones' pictures go so: some twenty sendings a frame at a gate's opening, each a wait for whoever holds the driver's lock (2026-12-31). What is asked back at once is sent (`send`): `what_waits_goes_first_in_its_order`.
- What is written goes through pieces of 256 KB the frames hand round (`belt.rs`); those some thousand sendings had no use for are let go of: `what_a_burst_took_is_let_go`. By wgpu's own way a loading left 194 MB of them at a gate, 406 by a moon (2026-12-31).
- The window's frame is written in parts of a few passes (`cuts.rs`): `a_frame_in_parts_is_the_frame_in_one`; the driver holds 0.22 MB of the computer's memory for each list, two a pass, and a recorder keeps as many as the longest thing it wrote. Those that go round have a part's before a new world is drawn (`cuts::ready`). A pass is only noted down as it is drawn, its lists written as its part is closed: by a thread or two of the frame's own beside the window's (`cuts::Hands`), which closes itself what nobody has begun and waits for what is in hand alone; none in a page: `parts_closed_by_other_hands_keep_their_order`.

## Cost

2026-12-17: 279 MB for a view at 1 km up, 160 over a moon; a world's own pages besides ([the land on the card](the-land-on-the-card.md)). `look` writes the pieces whole, some 130 KB. Again after a loss: 0.3 to 0.4 s by Vulkan, and by Direct3D 12 with its code kept.

## State

Works. A view of today's holds a few hundred metres round its eye alone; a world, all of itself.
