# The Ascended Editor, part 01: the Nature Viewer (the Tree viewer)

Renamed by the owner, 2026-12-22: "I want a tool to explore grass variation, make it part of the tree viewer, that we can rename "Nature Viewer" from now on,
and have it in the AE". Its trees are §1 to §9, as they were planned; its grass §10. Its file keeps its name.

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). The web game's Tree maker rebuilt in Rust, in AE, as a **viewer** (W11, W12): it shows the Rust game's
trees as the game grows them, and what a change does to them; it saves nothing, and has no "Saved". The web tool is read only as a list of what to offer (W4):
nothing here is held to it, compared with it or tested against its answers. Read at `66fba77c` and in the first draft's research; nothing run. ~: unsure.

## 1. What it is for

- **To see any world's trees as the Rust game grows them**: its species, each in its role, at its seven ages, through its year, in its own light.
- **To see what a change does to them**: a try of a tree's, a world's or a place's numbers (reading B, the index's Q3), shown at once and forgotten; and a change to
  the generator's code, made by the session expanding the trees (W11): the dev runner rebuilds AE and opens it again where it was, the trees then the new code's,
  their facts beside those before (§6).
- **Never**: a file written where the game reads, a number of the game changed, a "Saved" control (W12). Which of the Rust trees' rules may be saved later, and by
  what, the owner names: never the viewer.

## 2. Today's web tool, as a list (W4)

What the web's Tree maker (`/tools/trees`) offers, and what the Rust viewer makes of it. Its figures are a start where one is needed, never a test.

| Today's control | In the Rust viewer | When |
|---|---|---|
| The world: the Earth, a real world by its seed, or one's own (7 bars: gravity 0.4 to 2.5 g, oxygen 0.10 to 0.33, CO₂ 150 to 6,000 ppm, air 0.4 to 3 bar, star 2,600 to 9,000 K, sunlight 0.3 to 1.7, flares 0 to 1), under each what it did | the world AE runs (any planet, W2: by `--world`, where it was or through the gate; from the Worlds tab after A3), or the Earth's numbers; its 7 numbers as tries (B), each with a line of what it did (`said_of`, new) | A2 |
| Where it grows: 5 climates (mild, wet, cold, dry, meadow) or a place of one's own (summer and winter warmth, summer and winter rain, wind, trees apart) | the world's own places: each of its 28 roles with its climate from the map (`trees_of`); or the 5 climates; or a place of one's own, as tries (B; `place_from`, new) | A2 |
| Which of its species, ‹ › | the same; by 12 on the sheet of species | A2 |
| Shown: one tree, its seven ages, twelve trees of it, twelve species of the place, a patch of forest | the five: the world's species all, in rows of seven; the patch one of the world's own woods (W15) | A2 |
| Ground: flat, hills, a mountain side | the world's own ground where the trees stand | never as such |
| Age: young, half-grown, grown, old, ancient, dead, ancient dead | the same (`forms::age::AGES`) | A2 |
| Time of its year, 0 to 1, "{season}: {°C} °C, rain {m} m a year", the year's chart (warmth, rain, leaves) | the same: `YearHere::of`, `LeafYear`, 96 steps; the chart drawn by egui; the season's word new | A2 |
| Level: in full, middle, from afar, by how far | in full, middle, and by how far (as the game); from afar later (the far pictures' lists stop at 217) | A2; by how far done 2026-12-22; from afar later |
| Which of its trees, ‹ › | the same | A2 |
| Its 23 numbers by hand, each with its "?", "Back to its own" | tries, never saved (B); none under A | A2 |
| The list: names, shape, figures, triangles, time to grow, the check's verdict | the same, from what `forms` gives (names, shape and reasons new) | A2 |
| A patch's measures: trees a hectare, under others, old and dead, evenness, crowns in another, beside their own kind | with the patch: of the world's own trees as the forest stands them (one storey: under a taller one's crown measured), each species' count | done 2026-12-22 |
| A click in the view: a tree of a sheet shown alone; in a patch, the ground there the middle | the same in AE's view | A2 |
| Its camera: turned by a drag, slid by a right drag, nearer and farther by the wheel | its own view turned round the trees (§4): a button held and the mouse moved, the wheel, W A S D slide it | A2 |
| Its light from the eye, 35° to its left and 48° up; a grey gradient behind | the world's light (W6), or AE's lamp turned with the eye (part 02 §6); the world's sky behind | A2; the lamp A4 |
| A red cylinder 1.8 m high for scale | the game's own person, stood by them while one flies or orbits (the scene holds one person: on foot, one is he; part 02 §2) | A2 |
| All it shows kept in its address | kept in AE's state file, out of git | A2 |

## 3. What the Rust game has, and what `forms` lacks

| Need | In Rust | For the viewer |
|---|---|---|
| A species from a seed | `forms::species::whole_of(seed, &TreePlace, &TreeWorld, Want)` (`species.rs:254`), a `Whole` (serde) | it always asks a `Want`: **a free draw**, the seed choosing its sort and whether a giant, is new |
| Its 23 numbers | `species::Genes` (`species.rs:113-137`, `f64`; `stems` a whole number) | a try laid over a `Whole`'s genes, `Whole::at` takes them in; their bars' ranges from a table of `forms` beside `Genes` (new; today's tool's a start) |
| A tree grown and meshed | `forms::mesh::tree::made_in(&Whole, tree, Age, gravity)` (its broad boughs sagging by its world's gravity, as the game's pool since 2026-12-22): `Made { tree, tries, tall, perch, end }`, 76 ms of one thread, then `.packed()` | `.packed()` drops `tries` and `tall`: the facts are read before packing |
| Its check | `stands()`, a `pub(crate)` yes or no (`grow/mod.rs:290`); no try says it passed | **the reasons, and which try passed**, kept in `Made` (new) |
| Its triangles' limit | `LIMITS` (`mesh/tree.rs:21`), private | made public |
| Its ages, their looks | `forms::age`: `AGES`, `Whole::at`, `look(phase, age)` | as they are |
| Its year | `forms::year`: `YearHere::of`, `LeafYear::of`, 96 steps | as it is; **the season's word** new |
| A world's mark | `forms::place`: `Mark::of`, `TreeWorld::of` | **what each number did** (`said_of`) new |
| A world's species | `world::numbers::trees::trees_of`, by role (28 `ASKS`) | as the game grows them |
| Names, shape | none (`species::unlike` alone) | new: written in `forms`, or taken from the session expanding the trees |
| The climates, a place from six numbers | none | new, small |
| Growing on the threads | `base::jobs::Pool`, `base::cache::Cache`; `desk/src/pool.rs` grows a world's species at 7 ages (`Grown`); `numbers_of` private (`pool.rs:66`) | AE asks the pool itself; `numbers_of` public |
| On the card | `Scene::tree` (`draw/src/trees.rs:238`), `tree_told`, `Trees::stand` (the whole near list at each call, the forest's alone); 512 slots, plants from 448; the world's pool to slot 216 | 64 slots of AE's own ~ (384 to 447), stood through the forest's lists (part 02 §2); from afar only below 217 |

Each new function of `forms` is tested by what must be true of it, never against the web's answers (W4). They touch the files the session expanding the trees works in
(W11): written over its latest, each in a function of its own, said to that session first ~.

## 4. How it shows them in AE

- **In a view of its own** (W15, the owner, 2026-12-22: "in its own render winder, showing a patch of forest with options to view trees, like the current webgl
  does"): a second copy of the world AE runs (`crate::views`, made when the Nature Viewer is first opened, a few seconds; silent; its pictures lent apart), chosen by
  tabs over the view ("World", "Tree viewer"); the one shown alone is beaten and drawn. It stands at a **patch of the world's woods** near its gate: the thickest
  places within 1,200 m, counted on the woods' own tiles (40 m cells, 160 m apart at least, 24 at most; `families/patch.rs`), ‹ › going from one to the next.
- **Shown** as the web's: one tree, its seven ages, twelve of it, the world's species (all of them, 27 on World 3000), in rows of seven at most (twelve in two of
  six), 2 m between crowns, the first row nearest; or **a patch of forest**: the patch alone, as the game stands it, the eye in it (the web's: 0.7 round, 0.12
  up, 30 m off, 5.2 m high). The rows are given to the forest (part 02 §2, trees stood from outside): merged into its lists, culled by the sight in the same loop,
  in the sun's near map; past the middle level they stay at it (they have no pictures).
- **The world's own trees round the rows**: kept, or cleared (a switch, cleared at first) as far as the eye framed on them and 12 m more, so that none stands between:
  the near ones left out of the forest's lists, the far ones out of its pictures (`Afield::cleared`); dots past the pictures' reach are left.
- **"Look at it"**: the view turns round the spot: a mouse button held over it and the mouse moved turns it (0.005 rad a pixel), the wheel brings it nearer or
  farther (2 to 400 m), W A S D slide the spot over the ground, the arrows turn; it follows what is asked a little behind (sticky, not rigid); the eye never under
  1.6 m over the ground. Framed once the rows stand, as the web frames them. The eye is written from the orbit each frame (`At::on_chart`), no keys passed to the
  game's flight.
- **Its shadows**: the sun's maps follow the eye (the near one 90 m round it while flying, the far one 170 m): in Orbit their middle is the spot, so a tree 200 m
  from the eye keeps its shadow (part 02 §6).
- **Its year**: the time-of-year bar tells the trees their look (`tree_told`: nothing made again); the world's clock is set to the same share of its own year ~,
  and where the two disagree (a place of one's own in the world's other season) it is said under the bar. The hour is the world's (Light and layers).
- **Drawn** by the game's passes, in full and at the middle level, by how far they are (`LEVEL_AT`, `desk/src/forest.rs`); in the world's light, or the lamp's from A4.

## 5. Growing as one looks

- On the pool: `Need::UnderTheFeet` for what is in view, `Ahead` for the rest of a sheet; asked once a change has rested 180 ms ~; a new ask drops the one before
  (an `Asked` dropped is cancelled).
- Kept in a `Cache` of 60 ~ trees, by species, tree, age and numbers.
- Its facts read from `Made` before packing; then a model given to the host (`Model::Tree { packed, numbers }`, part 03 §1).
- A sheet fills as its trees come; the toast says "Growing…", amber, while any is asked.
- **Cost** ~: a broad tree 76 ms of one thread; a sheet of twelve 0.9 s of one, some 0.2 s over the pool; seven ages 0.5 s of one.

## 6. Before and now (W12: "visualize the change")

- Each tree shown keeps its facts in AE's state: height, crown, triangles in full and at the middle level against its limit, time to grow, the check's verdict.
- After a rebuild, what changed is shown beside: before in blue, now in green (UI_STYLE's comparison), on the list and in the facts; nothing when nothing moved.
- A try (B) shows its member's own as before, the try as now; "Back to its own" ends it, one or all.
- Later ~: the tree as it was drawn beside it, its packed mesh kept in AE's cache folder (out of git).

## 7. The panel

In the gate room's look, one column, so it fits a narrow dock column as well as a wide window (part 03 §2); sections, a heading each after its lime square:

| Section | Rows |
|---|---|
| The world | the world opened (its name, seed, body) or the Earth, or why it has no trees (no life, no land where trees stand); its 7 numbers (tries under B), under each a line of what it did |
| Where | its role and that role's climate, or one of the 5 climates, or a place of one's own (6 numbers, tries under B) |
| By biome | added 2026-12-22 (the owner: "listing you the biomes of the chosen planet and showing the nature of a specific biome when selected"): the world's biomes, the most of its land first; its places, their trees counted, a wood's thickest first; how much a wood, its grass's kinds; the view sent there, done (`families/biomes.rs`) |
| The trees | species ‹ ›, shown (one, ages, twelve, twelve species), age, which tree ‹ ›, level; the world's trees round the spot kept or cleared |
| The year | its bar, the season's word, the chart: warmth, rain, leaves |
| Its numbers | the 23, tries under B, each changed one amber with "Back to its own" |
| The list | each tree: its names, its shape, its figures, its verdict and why; clicked, it is shown alone |

Each row its "?" where its name is not enough; its keys behind the "?" of the view's bottom right corner; its Helpbook page (part 02 §8). The seed: ‹ ›, "Another", and a lock ~.

## 8. Day one, later, never

- **A2, day one**: the rows of §2 marked A2; §4 to §7.
- **Later**: a patch's measures (done 2026-12-22, `families/measures.rs`), a click on its ground moving there; from afar by
  the trees' pictures (the `Afar` block's three lists widened past 217, AE's own picture layers, some 100 MB ~); "Try it in this world": a try grown again at its seven
  ages in the world's own pool and seen in its woods, saved nowhere; a tree of the world clicked in the view, opened in the viewer; the tree as it was, beside.
- **Never**: the web's hand-made trees and "Beside Stargate Galaxy's own"; the 90 kinds of `kinds.ts` as trees; the flat, hill and mountain grounds (the world's ground
  stands in); the grey gradient; a "Saved" control.

## 9. Tests

- `the_tree_viewer_grows_what_the_game_grows`: the same species, tree and age give the same `Packed` as the game's pool (`Grown`, `desk/src/pool.rs:112`).
- `the_tree_viewer_saves_nothing`: after each of its actions, nothing written under `rust/saved/` nor anywhere the game reads.
- In `forms`, each by what must be true of it: `a_free_draw_gives_every_sort`, `the_check_says_why_a_tree_failed`, `every_species_has_its_names`,
  `a_world_s_numbers_say_what_they_did`, `a_place_of_six_numbers_has_its_year`, `every_year_has_its_season_s_word`.
- Against the card: `a_tree_shown_200_m_away_keeps_its_shadow`; in `desk`, `trees_stood_from_outside_are_drawn_culled_and_shaded` (the world's left out of a
  clearing), `a_person_stood_by_shows_only_while_one_flies`. `every_renderer_asks_the_sight` (`desk/src/sight.rs`): its forest row rewritten with the forest's door,
  since AE's trees kept past `most` at the middle level change the line it seeks in `forest.rs` (`sight.rs:126`); its person row's line kept by the person's door.
- Every tab's (part 03 §2): drawn without waiting, shut leaving nothing, its Helpbook page, at a narrow and a wide size.

## 10. Its grass (2026-12-22)

A page of the same tab, chosen by a dropdown (Trees, Grass), in the same view; a viewer as its trees are: nothing saved, nothing written where the game reads.
Built on the grass's slice 1 (docs/plant-maker-plan/02-grasses.md: a world's own kinds, `world::numbers::grass`; their far pictures, `forms::grass`).

- **The world**: how many kinds, its lines (the warm path over a mean year of so many °C, cold under a summer of so many).
- **The kind**, a dropdown: its form, its path (C3 or C4), its height and its blades, what it was made for and its share of the grassy land, the covers it grows on
  by the summers it takes, the woods it grows under.
- **Its pictures**: its 32 far pictures (four sorts of card, eight of each), coloured as its cards are, and what it is seen as far off at three slants.
- **Its numbers**: twelve bars within the ranges every kind is drawn in, "Another seed", "Back to its own"; painted on the pool once they rest 180 ms, amber while tried.
- **In the view**: where it grows (8 places of the world's map, the middles of its stretches first, ‹ ›), the eye 4.5 m from a spot in it at 15:00 there; it alone
  on every cover, or among the others; its numbers as tried and its pictures painted anew. The orbit stands on a chart laid at the place (`Orbit::sent`).
- **Tests** (`ascended/tests/grass.rs`): `the_view_shows_a_kind_alone_or_as_tried`, `every_grass_number_tried_is_its_own`,
  `a_viewer_sent_where_a_kind_grows_stands_there`; the old name kept: `a_renamed_tab_is_found_by_its_old_name` (`Tab::WAS`).
- **Not yet**: the grass beside the trees on one page; a kind's year (its green and its straw by the season); the person stood by it for scale; A5's family tab
  with Saved, which this page does not stand for.
