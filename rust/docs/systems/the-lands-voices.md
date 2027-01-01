# The land's voices

## Job

What the land itself sounds of, thing by thing, **in the game since 2026-12-24** (the owner: "just improve the sounds and put them in"; first held till it was heard): what the wind blows through, voice by voice; water, from places along its banks; what hides a sound besides the hills: woods, the gate, the DHD, the jumper, boulders; what happens seldom. Their numbers by name, which a file saved changes; files to listen to, each beside the plainer sound it took the place of.
**Not its job**: who lives there, insects, frogs, birds ([the animals' voices](the-animals-voices.md)); the rest of what the game plays ([what is heard](what-is-heard.md), [sounds made](sounds-made.md)); by what a hearing is heard, and what is saved of it (`own.rs`: [what is heard](what-is-heard.md)); hearing one alone, in a place that lets it out ([the Audio Tuner](the-audio-tuner.md)).

## Owns

- `sound/src/voiced.rs`: the families' voices and their numbers, by name
- `sound/src/turbulence.rs`: how moving air and water come and go; the wind over open land
- `sound/src/blown.rs`: the wind's voices
- `sound/src/flowing.rs`: water's
- `sound/src/rapids.rs`: a river by how it runs
- `sound/src/shore.rs`: the sea from afar
- `sound/src/banks.rs`: where the waters near meet their land
- `sound/src/hides.rs`: what hides a sound
- `sound/src/rare.rs`: the land's rare sounds
- `sound/src/score/rare.rs`: when and where one happens
- `sound/src/score/near.rs`: what the game's side plays of them
- `sound/src/score/trees.rs`: the trees near, each from its crown
- `sound/tests/blown.rs`
- `sound/tests/wind.rs`: the gusts, and each side's voice
- `sound/tests/flowing.rs`
- `sound/tests/trees.rs`: a tree walked up to, a wood as loud as it was
- `sound/tests/shore.rs`: the sea from afar
- `sound/examples/shore_heard.rs`: it beside the plain one, a file each
- `sound/tests/hides.rs`
- `sound/tests/rare.rs`
- `sound/examples/rare_heard.rs`: the rare ones, a file each
- `sound/examples/wind_voices.rs`: the wind's beside today's, a file each
- `sound/examples/places.rs`: whole places as they are heard, steppe, woods, a brook, a beach, a file each; `sound/tests/beside_real.rs`: what is made beside real recordings
- `desk/src/between.rs`: the gate, its DHD, the jumper and the boulders near, as plain shapes

**Door**: `turbulence`: `Eddies` (`new`, `on`), `torn`, `Tumbling` (`new`, `on`), `along`, `Wind` (`new`, `fill`; told to others as `made::Wind`); `rapids`: `Run::white`, `loud`; `BROOK`, `goes`, `Goes`, `WHITES`, `CARRIES`; `shore`: `Shore` (`new`, `told`, `fill`), `Open` (`new`, `fill`); `rare`: `Rare` (`new`, `length`, `fill`), `Event`, `ALL`, `Nature` (`may`), `nature`, `layer`, `OF_COVERS`; `voiced`: `Voiced` (`ALL`, `name`, `nature`, `each`), `numbers`, `with`, `of`, `whole`; `blown`: `Blown` (`new`, `fill`), `Through` (`in_season`), `ALL`, `OF_COVERS`, `Nature` (`numbers`, `with`), `VOICES`, `Touch`, `Sough`, `nature`, `at`, `most`, `by_sides`, `speaks`, `pitch`; `flowing`: `Flowing` (`new`, `beach`, `far`, `fill`), `Voice`, `ALL`, `Nature`, `nature`, `bubble`; `banks`: `Bank`, `reach`, `shore`, `Near` (`only`), `Want`, `near`, `PLACES`, `loud`, `waves`, `heavy`, `SWELL`; `hides`: `Thing` (`middle`, `moved`), `Veil`, `ALL`, `Nature`, `nature`, `past`, `woods`, `through`; desk's `between`: `things`, `hull`.

Door sum: `10bc38e6`

## In and out

The game's hearing has every one of them (`Own::game`), under what is saved (`rust/saved/<family>/`). A tool lays others in an `Own` and gives it to a hearing (`heard_by`), at any time: from the next beat each voice that is there is heard in place of the plain sound of its kind, wherever the land has that kind; one that is not there is that plain sound, as loud as it was (`Own::default`, the bare table: none of them). Four families, by the names a file has them under: `wind-voices`, `water-voices`, `what-hides`, `night-callers`; `Own::whole` has every voice of one, as the code has them.

A bank is found on the ring the land was asked on, by what each `Patch` tells of its nearest river's middle (`away`) and of the height of the ground over the water (`over`); a land that tells neither (a tool's flat one) has its bank between two places asked.

## How it is built

**How moving air goes** (`turbulence.rs`, 2026-12-29): great eddies that break into lesser ones, each half as long and four fifths as strong, six sizes of them (`Eddies`); what they stir is torn by them (`torn`), as loud in the mean as if still. The wind over open land (`Wind`) is four bands, buffets, body, torn air, breath, each with its own eddies and all with the great ones, their pitches climbing with its speed, a whistle round edges from 8 m/s on that comes and goes with a buffet. (It was one band of noise on two slow turns: measured, its highs moved by 1 % from a quarter of a second to the next, a hiss.) Water's rush, splashes and foam, the shore's three parts, the crowds of insects and frogs afar have eddies of their own too.

**The wind's** (`blown.rs`, the plan's S3, 2026-12-23): eleven things the wind blows through (needles, broad and hard leaves, bare twigs, reeds, stiff and soft grass, heather, sand, a rock's edges, a gully), each by two makers: leaves touching, small knocks and scrapes in bunches as a branch trembles (five branches a side, each by itself, and few touches loud, most hardly heard, since 2026-12-29: all of a side fluttered as one), dulled over the whirls' pitch; and whirls shed off a stem, whose pitch is 0.2 times the wind's speed over its thickness, so that it climbs with each gust; a tree's are wide of pitch and most of what is heard of it, as recorded ([beside real recordings](../../../docs/rust-plan/21-the-sound/12-beside-real-recordings.md)). The plants' numbers are the web game's (`lib/ambience/plants.ts`, from Fégeant 1999 and Bolin 2009); sand's, edges' and gullies' are reasoned. **Each of the four sides has its own**, that of most of what grows there (`by_sides`), and keeps it till another is well over it (`speaks`): walked into, a wood comes ahead first, then at both sides, then behind; one becomes the other over 1.6 s (`Order::BedSide`). Trees are heard from over one, grass, reeds and sand from round one's feet; low grass and heather are far softer than their share of the ground (`blown::heard`).

**The gusts** (`wind::gust`, 2026-12-24): one wind for all that is heard, up and down by some fifth of its speed, a gust each quarter of a minute or so; it goes by, first where the wind comes from (`gust_at`), so that it is heard to come through the trees, pass over, and go. **In the game they are the gusts one sees** (`Fronts`, 2026-12-25): the fronts that cross the grass and sway the trees, by the shaders' own numbers and from the way they come there (`world::moment::fronts`, told each beat to `Hearing::fronts`): one over one's own feet is heard as the grass there goes down. Where none are drawn (the tuner's places) they are the wind's own. What blows and how hard is still the land's and, one day, the weather's to say.

**A tree near** (`score/trees.rs`, 2026-12-27): the two nearest that stand within 16 m (`Around::tree`, the birds' own question, asked with the ring) rustle each from its crown, by the leaves of its place, or on open land by those of what grows alone there (`blown::of_a_tree`). As loud as its leaves are of a wood's, by how big its crown is and how far; that much is taken from the wide leaves, so that a wood stays as loud as it was. A gust is in it when it gets there. One heard is kept till another is 2.5 m nearer.

**Water's** (`flowing.rs`, S4, 2026-12-24): bubbles, each ringing at its size and no longer than one so wide does (Minnaert; van den Doel), in runs of about one size as a hollow of the brook lets them go; splashes; a rush under them, which is most of it, as recorded. A brook by what it carries: more water, bigger hollows, lower and louder, until it runs deep and wide and hardly speaks. A still water's small waves by the wind and how far it blows over the water. The sea's by what the beach is of: sand draws back softly, shingle rattles (a clatter of thousands, the nearest pebbles told apart), rock is slammed and drips. One beach has one swell: its waves are told by the clock, and run along it.

**A river by how it runs** (`rapids.rs`, 2026-12-27): the land tells how fast and how steep each reach is (`Ground::runs`, asked by desk's `lay.rs` at each place that has a river within its reach). `Run::white`: how much of its top breaks, by its speed over its own waves' and by its fall; 0.35 is the brook over its stones, and a river untold is that. `Run::loud`: by what the water loses as it comes down, and how white it is. The voice follows (`goes`): a still reach has few bubbles and hardly a splash; whiter, the foam drowns the babble, a low steady roar comes up. By itself it is as loud however white (`OVER`, from what the test prints): how loud a place is, its place says.

**Its places** (`banks.rs`, `score/near.rs`): a river's nearest place and one up and one down of it, a still shore's two, a beach's four, farther apart the farther they are; asked anew each half second, slid along the bank between. Whole to 45, 25 and 60 m, none past 80, 45 and 110, where the wide sound from its side is all there is, as today; near, that one is held 14 dB down. A river's wide sound comes from its loudest reaches, each as it runs, so that a rapid down the river is heard over the still water at one's feet.

**The sea from afar** (`shore.rs`, 2026-12-24), in place of the plain surf and sea wherever a beach has a voice of its own (`Own::beaches`). A shore: each wave's low roar gathers for two seconds, its crash runs along the beach for three, its foam's hiss comes last and stays longest, the next one there before it is over; farther stretches never fall silent. The waves are the near beach's own (`flowing::wave_of`): how late, how great, in sets of some seven, a few great ones, then lesser ones; to one side they come up to 6 s later than to another; a side turned away from the shore is not played, and is told the time so that it keeps step (`Shore::told`). The open water: a low roar on two swells that cross, and in a wind over 3 m/s crests that break, a rush of a second or two each, some five a second in a gale; nearly silent in a breeze, as loud as its row says in a gale of 20 m/s, so that on a beach it is the waves one hears.

**What hides** (`hides.rs`, S9, 2026-12-24): the woods between, by how many metres of them the ring has on the way, take some of a sound and most of its highs (by ISO 9613-2's figures for thick leaves, the highs harder, as woods with their trunks measure). A thing near is a ball, a box or a hoop: a sound comes over it and past both its sides, and through a gate's ring while nothing fills it; each way loses by how much longer it is, in half waves (Maekawa's rule, as for a ridge), so that a small thing hides only the highs; the ways add up; clear of an edge it comes back little by little. They are asked twice a second (`Around::things`), a dozen of the nearest, within 30 m in desk. No thing hides who stands against it.

**What happens seldom** (`rare.rs`, S10, 2026-12-24): nineteen of them: ice that cracks or groans, a stone that ticks, a pebble, a rockfall, clay, a branch, a cone, a trunk that splits or groans, snow off a bough, a salt crust, a bubble in a bog, something in the water, a dune that booms (70 to 105 Hz), lava's skin, a vent, a pod, wings. Each is a sheet of at most 48 grains (when, its rise and its fall, a pitch that glides, how narrow, how much of it is noise, how loud), written anew from a seed by what really makes it, so that none comes twice alike: a crack in ice sends its highs before its lows, as a sheet of ice does; a trunk sticks and slips; a branch gives, breaks, goes down through the leaves and meets the ground. Each at the nominal level at its loudest or, if too short to be, its peak near the full scale (`level`); how loud a metre off, its row of the table.

**When and where** (`score/rare.rs`): one at a time, never within 60 s of the last, then by chance some 160 s more in the mean, quicker or slower by the cover underfoot (`OF_COVERS`); so never on a beat. A place is drawn round the ear, 3 to 900 m off; the cover that lies there says which may happen (a handful each), as far off as each does, in its own warmth, its sun's height and its wind (`Nature`), nothing alive where nothing lives or while the kawoosh's hush lasts. What is a tree's is at a tree that stands there (`Around::tree`), as far off as it does, or does not happen; no stone rolls in a lake, nothing slides into dry ground; where life is of no Earth's kind (`Living::earthly`), no wing beats and nothing falls from what stands there. None found in twelve looks: tried again 15 s later. Each is told among the sounds of what makes it (`layer`): a branch with the leaves, a bubble with the water, wings with the birds, the rest with the wind. In a hearing with `Own::songs` (the game's).

## What is modular

- **A rare sound**: its `Event`, its line in `ALL`, `nature`, `layer` and `level` (by what `tests/rare.rs` prints), its sheet in `write`, its row in the table, the covers that have it in `OF_COVERS`.
- **A thing the wind blows through**: its `Through`, its line in `nature`, its name in `Through::name`, the covers that have it in `OF_COVERS`; its level by what `tests/blown.rs` prints.
- **A water's voice**: its `Voice`, its line in `nature`, its name in `voiced.rs`; its level by what `tests/flowing.rs` prints; where it is heard, in `banks::near`.
- **A thing that hides**: its line in desk's `between::things`; another shape, in `hides::Thing` (its middle, how far it reaches along a way).
- **A number of a voice**: its field in the family's `Nature`, its line in `Voiced::each`: its name, with its unit, and between what it may be.
- **A family**: a `Voiced` for its voices; in `own.rs` its field, its name in `FAMILIES`, its lines in `things`, `lay`, `numbers_of` and `whole`.

## What must hold

- One rare sound every few minutes, never two within the least gap, none on a beat, each on a cover that has it: `one_every_few_minutes_never_two_together_on_a_cover_that_has_it`; by the warmth and where there is life: `ice_cracks_in_the_cold_and_nothing_flies_up_where_nothing_lives`; each ends, at its level, never twice the same: `each_is_near_the_nominal_level_ends_and_is_never_twice_the_same`.
- Each rare one happens where it can: `each_happens_where_it_can`. A wave swells and sinks, never switched on: `a_wave_swells_and_sinks_and_is_never_switched_on`; a side turned away keeps step: `a_side_that_was_turned_away_keeps_step_with_the_others`; the open water breaks the more the more it blows: `the_open_water_breaks_the_more_the_more_it_blows`. What comes by chance (a splash, a pop, a pebble) is waited for as fast as it comes now, or most waves on rock would slam with no spray: `chances`.
- What the wind stirs swells and sinks, never held and let go (sand's hiss was, and sounded switched on and off): `sand_and_needles_swell_and_are_never_cut`.
- The bare table has no voice and the game has them all: `the_bare_table_has_no_voice_and_the_game_has_them_all`; they go as they came: `what_is_proposed_goes_away_as_it_came`.
- Each side speaks with its own, and keeps to it at an edge: `each_side_speaks_with_its_own_and_keeps_to_it_at_an_edge`; a wood is walked into with no break: `a_wood_is_walked_into_with_no_break`, only what changes begun again: `only_what_changes_begins_again`; a gust is one in the mean, and goes by with the wind: `a_gust_comes_and_goes_and_is_one_in_the_mean`, `a_gust_goes_by_with_the_wind`.
- A tree alone is walked up to: `a_tree_alone_is_walked_up_to`; a wood is as loud as it was, its trees going by: `a_wood_is_as_loud_as_it_was_and_its_trees_go_by`.
- Trees are over one, grass round one: `grass_is_heard_from_round_ones_feet_and_leaves_from_over_one`.
- One water given a voice leaves the others as they are: `one_water_proposed_leaves_the_others_as_they_are`.
- Every number of every voice is written and read again the same, and what is not one of its own is refused: `water_what_hides_and_the_night_are_their_numbers_by_name`.
- Each voice of the wind is as loud as today's leaves, with no click nor stop: `each_is_as_loud_as_todays_leaves_and_has_no_click_nor_stop`; its pitch rises with the wind: `needles_sigh_higher_as_the_wind_rises_and_twigs_lower_than_they_do`; none in a calm: `a_calm_has_none_of_it`; each cover has its own, and a beach's sea blows no sand: `each_cover_s_wind_is_its_own_and_a_winter_wood_has_no_leaves`.
- Wind, pines, leaves, reeds, a brook, a rapid, shingle, sand and a far surf go as real ones were recorded to go, in colour, changes and grain: `each_goes_as_the_real_thing_was_recorded_to_go` (`tests/beside_real.rs`).
- Each of water's is near today's level, with no click nor stop: `each_is_near_todays_level_and_has_no_click_nor_stop`; a bubble rings as long as its size does: `a_bubble_rings_as_long_as_its_size_does_and_no_longer`.
- The sea from afar is as loud as the plain one: `each_is_as_loud_as_the_plain_one_with_no_click_nor_stop`; a wave roars, then hisses, never a silence between two: `a_wave_roars_then_crashes_then_hisses_and_the_next_is_there_before_it_is_over`; its great waves come together, each side in its own time: `the_great_waves_come_in_sets_along_the_whole_shore_and_each_side_in_its_own_time`; on a beach the waves that break are louder than the open water: `on_a_beach_one_hears_the_waves_that_break_and_the_open_water_as_the_wind_rises`; the bare table keeps the plain one: `the_game_hears_the_sea_so_and_the_bare_table_the_plain_one`.
- A brook is followed by ear along its bank: `a_brook_is_followed_by_ear_along_its_bank`; standing in it, it is on both sides: `standing_in_a_stream_it_runs_past_on_both_sides`; a great river is nearly silent: `a_great_river_is_nearly_silent_and_a_stream_louder_than_a_brook`.
- A river is heard by how it runs: `a_river_is_heard_by_how_it_runs`, `a_fall_thunders_where_a_brook_babbles`; a rapid from down its river: `a_rapid_is_heard_from_down_the_river`.
- A lake laps by the wind, a marsh's pools do not: `a_lake_laps_as_the_wind_blows_and_a_marsh_s_pools_do_not`; a beach is heard by what it is of, its waves run along it: `a_beach_is_heard_by_what_it_is_of_and_its_waves_run_along_it`; a wave topples in some third of a second along its crest, never as if switched on; shingle rattles as the wave draws back: `shingle_rattles_as_the_wave_draws_back_and_sand_does_not`.
- Behind an open gate the far side is dulled, through its empty ring it is not: `behind_the_gate_the_far_side_is_dulled`; a small thing hides little: `a_small_thing_hides_little_and_a_great_one_much`; walking past one makes no jump: `past_a_jumper_or_a_boulder_it_goes_and_comes_back_with_no_jump`; a voice deep in a wood is soft: `a_voice_deep_in_a_wood_is_soft_and_dull`.

## Why so

Numbers in a file and not code, so that a tool, or the owner, changes one with nothing built again. A voice and not a row of the table, because what is judged is a place: the brook's points and what is left of its wide sound go together. Bubbles rung one by one and not noise through a filter: the river was that, and it is what made it sound as wind. Four sides and not a voice for each thing that grows: four streams are what a wide sound has, and an ear tells no more of them.

## Cost

Timed alone, 2026-12-24, headphones, per cent of one core a point (`sound/examples/cost`): a brook's place 0.17, a beach's 0.19, today's brook as a point 0.19; a torrent's place less than a brook's (0.16 to 0.19, 2026-12-27); since 2026-12-29 a brook's reach 0.29, a torrent's 0.31, a beach's 0.17; a tree's leaves 0.07 (the 27th), two at the most. The sea from afar, all four sides: a shore 0.19, the open water 0.17, as the plain ones. A place asks two to nine of the 24 points. What hides is worked out on the game's side, twice a second for the things near and with each sound's way: not timed.

## State

Works, by its tests, and plays in the game. **The owner has not heard it yet**: [the Audio Tuner](the-audio-tuner.md) has each family in places that let it out, and what they say of it is put right as it comes. What hides was heard by tests in made places, not in a world: desk tells its things near, compiled and not tried.
