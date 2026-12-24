# The land's voices

## Job

What the land itself sounds of, thing by thing, **in the game since 2026-12-24** (the owner: "just improve the sounds and put them in"; first held till it was heard): what the wind blows through, voice by voice; water, from places along its banks; what hides a sound besides the hills: woods, the gate, the DHD, the jumper, boulders; the night's callers, one by one; the day's birds in their trees; what happens seldom. Their numbers by name, which a file saved or a proposition's changes; files to listen to, each beside the plainer sound it took the place of.
**Not its job**: the rest of what the game plays ([what is heard](what-is-heard.md), [sounds made](sounds-made.md)); by what a hearing is heard, and what is saved of it (`own.rs`: [what is heard](what-is-heard.md)); reading the files of propositions and showing them ([the Audio Tuner](the-audio-tuner.md), [a sound proposed](../recipes/a-sound-proposed.md)).

## Owns

- `sound/src/voiced.rs`: the families' voices and their numbers, by name
- `sound/src/blown.rs`: the wind's voices
- `sound/src/flowing.rs`: water's
- `sound/src/shore.rs`: the sea from afar
- `sound/src/banks.rs`: where the waters near meet their land
- `sound/src/hides.rs`: what hides a sound
- `sound/src/nights.rs`: the night's callers
- `sound/src/songs.rs`: the day's birds
- `sound/src/rare.rs`: the land's rare sounds
- `sound/src/score/rare.rs`: when and where one happens
- `sound/src/score/near.rs`: what the game's side plays of them
- `sound/src/score/nights.rs`: where the night's stand, and when they fall silent
- `sound/src/score/calm.rs`: what a loud sound does to all who live there
- `sound/tests/blown.rs`
- `sound/tests/wind.rs`: the gusts, and each side's voice
- `sound/tests/flowing.rs`
- `sound/tests/shore.rs`: the sea from afar
- `sound/examples/shore_heard.rs`: it beside the plain one, a file each
- `sound/tests/hides.rs`
- `sound/tests/nights.rs`
- `sound/tests/songs.rs`
- `sound/tests/rare.rs`
- `sound/examples/rare_heard.rs`: the rare ones, a file each
- `sound/tests/perches.rs`: birds in their trees, their answers, the hush
- `desk/tests/perches.rs`: that those trees are the game's
- `sound/examples/wind_voices.rs`: the wind's beside today's, a file each
- `sound/examples/songs_heard.rs`: the day's birds', a file a kind
- `sound/examples/voices_file.rs`: a family's voices written as a proposition's file
- `sound/examples/proposals/*`: the other families', each heard twice in a small place of its own
- `desk/src/between.rs`: the gate, its DHD, the jumper and the boulders near, as plain shapes

**Door**: `shore`: `Shore`, `Open` (`new`, `fill`); `rare`: `Rare` (`new`, `length`, `fill`), `Event`, `ALL`, `Nature` (`may`), `nature`, `layer`, `OF_COVERS`; `voiced`: `Voiced` (`ALL`, `name`, `nature`, `each`), `numbers`, `with`, `of`, `whole`; `blown`: `Blown` (`new`, `fill`), `Through` (`in_season`), `ALL`, `OF_COVERS`, `Nature` (`numbers`, `with`), `VOICES`, `Touch`, `Sough`, `nature`, `at`, `most`, `by_sides`, `speaks`, `pitch`; `flowing`: `Flowing` (`new`, `beach`, `far`, `fill`), `Voice`, `ALL`, `Nature`, `nature`, `bubble`; `banks`: `Bank`, `reach`, `shore`, `Near` (`only`), `Want`, `near`, `PLACES`, `loud`, `waves`, `heavy`, `SWELL`; `hides`: `Thing` (`middle`, `moved`), `Veil`, `ALL`, `Nature`, `nature`, `past`, `woods`, `through`; `nights`: `Voice` (`of`, `bird`), `ALL`, `Nature`, `Callers`, `nature`, `Caller` (`new`, `sings`, `fill`), `Bird` (`new`, `length`, `fill`); `songs`: `Song` (`is`, `new`, `notes`, `length`, `fill`), `Note`; desk's `between`: `things`.

Door sum: `84c1c3e5`

## In and out

The game's hearing has every one of them (`Own::game`), under what is saved (`rust/saved/<family>/`). A tool lays others in an `Own` and gives it to a hearing (`heard_by`), at any time: from the next beat each voice that is there is heard in place of the plain sound of its kind, wherever the land has that kind; one that is not there is that plain sound, as loud as it was (`Own::default`, the bare table: none of them). Four families, by the names a file has them under: `wind-voices`, `water-voices`, `what-hides`, `night-callers`; `Own::whole` has every voice of one, as the code has them; `Own::without` takes one's voices out of any other (the Audio Tuner's A: the game as it was before them).

A bank is found on the ring the land was asked on, by what each `Patch` tells of its nearest river's middle (`away`) and of the height of the ground over the water (`over`); a land that tells neither (a tool's flat one) has its bank between two places asked.

## How it is built

**The wind's** (`blown.rs`, the plan's S3, 2026-12-23): eleven things the wind blows through (needles, broad and hard leaves, bare twigs, reeds, stiff and soft grass, heather, sand, a rock's edges, a gully), each by two makers: leaves touching, small knocks and scrapes in bunches as a branch trembles; and whirls shed off a stem, whose pitch is 0.2 times the wind's speed over its thickness, so that it climbs with each gust. The plants' numbers are the web game's (`lib/ambience/plants.ts`, from Fégeant 1999 and Bolin 2009); sand's, edges' and gullies' are reasoned. **Each of the four sides has its own**, that of most of what grows there (`by_sides`), and keeps it till another is well over it (`speaks`): walked into, a wood comes ahead first, then at both sides, then behind; one becomes the other over 1.6 s (`Order::BedSide`). Trees are heard from over one, grass, reeds and sand from round one's feet.

**The gusts** (`wind::gust`, 2026-12-24): one wind for all that is heard, up and down by some fifth of its speed, a gust each quarter of a minute or so; it goes by, first where the wind comes from (`gust_at`), so that it is heard to come through the trees, pass over, and go. What blows and how hard is still the land's and, one day, the weather's to say.

**Water's** (`flowing.rs`, S4, 2026-12-24): bubbles, each ringing at its size and no longer than one so wide does (Minnaert; van den Doel), in runs of about one size as a hollow of the brook lets them go; splashes; a rush under them. A brook by what it carries: more water, bigger hollows, lower and louder, until it runs deep and wide and hardly speaks. A still water's small waves by the wind and how far it blows over the water. The sea's by what the beach is of: sand draws back softly, shingle rattles, rock is slammed and drips. One beach has one swell: its waves are told by the clock, and run along it.

**Its places** (`banks.rs`, `score/near.rs`): a river's nearest place and one up and one down of it, a still shore's two, a beach's four, farther apart the farther they are; asked anew each half second, slid along the bank between. Whole to 45, 25 and 60 m, none past 80, 45 and 110, where the wide sound from its side is all there is, as today; near, that one is held 14 dB down.

**The sea from afar** (`shore.rs`, 2026-12-24), in place of the plain surf and sea wherever a beach has a voice of its own. A shore: each wave's low roar gathers for two seconds, its crash runs along the beach for three, its foam's hiss comes last and stays longest, the next one there before it is over; farther stretches never fall silent. The waves are the near beach's own (`flowing::wave_of`): how late, how great, in sets of some seven, a few great ones, then lesser ones; to one side they come up to 6 s later than to another. The open water: a low roar on two swells that cross, and in a wind over 3 m/s crests that break, a rush of a second or two each; nearly silent in a breeze, as loud as its row says in a gale of 20 m/s, so that on a beach it is the waves one hears.

**What hides** (`hides.rs`, S9, 2026-12-24): the woods between, by how many metres of them the ring has on the way, take some of a sound and most of its highs (by ISO 9613-2's figures for thick leaves, the highs harder, as woods with their trunks measure). A thing near is a ball, a box or a hoop: a sound comes over it and past both its sides, and through a gate's ring while nothing fills it; each way loses by how much longer it is, in half waves (Maekawa's rule, as for a ridge), so that a small thing hides only the highs; the ways add up; clear of an edge it comes back little by little. They are asked twice a second (`Around::things`), a dozen of the nearest, within 30 m in desk. No thing hides who stands against it.

**The night's** (`nights.rs`, `score/nights.rs`, S6, 2026-12-24): each caller near is one animal in its own place, its call its world's own (`calls::call_of`), the wide chorus of its kind held down beside them. A cricket's wing rings a tone, each pulse of a chirp louder than the last; a bush cricket's teeth are drawn one by one; a frog's sac is rung by each beat of its throat. They sing in bouts, quicker in the warmth; the frogs of one water keep one beat, each in the silence of the one before. Insects stand in what grows, frogs along the nearest fresh water's edge or on wet ground; one who walks near silences them for eight seconds or more. An owl's phrase is its own kind's (a wood owl's three calls, a great owl's fixed rhythm) with its breath in it, a nightjar's a long churr of knocks in two gears. Nine callers at the most.

**The day's birds** (`songs.rs`, S5 by made ways, 2026-12-24): eight kinds (whistle, trill, warble, chirps, coo, caw, cry, pipe). What a bird sings is drawn once from its species' seed, which its world and its cover gave it: its notes, their rhythm, the three to six tunes a whistler has, the figures a warbler runs through. Each time it sings one of them again with small changes, so it can be known by ear and no two worlds' woods share a voice. Before, each phrase's notes were drawn from nothing: no bird was ever the same bird. A note glides (three pitches), sways a little, has a breath in it at its own pitch, a second voice beside it in some; a crow's is bent till it is rich and goes through an open mouth. Every song is as loud as the phrase it takes the place of. In a hearing with `Own::songs` (the game's); without it, the phrases.

**Its place** (`living.rs` `settled`, `perched`, S8, 2026-12-24). First a stretch of land: its middle is drawn once round the ear, 18 to 120 m off and more often near, and is the bird's if the land there is its kind's (else none, until the ear is 0.3 of the way elsewhere: so as many of a kind live round one as there is land for them); its mates' lie 0.3 of the way off. It is kept while the ear is within 1.25 times as far. Then a place on it, within 25 m of its middle and on its own cover: the tree that stands nearest to it within 12 m is asked of the game (`Around::tree`, `Forest::stands_near`: the woods' near tiles, by their cells first), and it sits a share of that tree's height up, by its kind (`habit`). No tree there after eight looks, it sings over the open ground; the trees still to come, it waits, at the most sixty looks. It goes to another place of its own after a song in ten, once that song is over. Two looks at the land (half a second) between which the ear has moved by 0.15 m or more: whoever is within 14 m flies off, its song cut (`birds_stop`), and is silent for 20 to 60 s. A place that fails is looked for again: only the stretch is drawn once, or a wood's edge would lose its birds one by one.

**The hush** (`score/calm.rs`, S8): each beat the loudest of the gate's, the jumper's and the weather's sounds as they are outside, at the ear. It silences a share of all who live there, none at 88 dB, all at 100; from 0.6 of them on, the birds' songs under way are cut too. Each class stays as silent as the loudest made it (insects 8 s, frogs 15, birds 25, far beasts 60, times that share), then comes back over 30 to 120 s: `lives`, its hour's and season's activity times what is left, which the choruses, the single callers, the bees and the singers all go by. A lesser bang after a greater one neither calls them back nor sends them off anew. One's own jumper, heard as one's own (`With`), startles nobody.

**What happens seldom** (`rare.rs`, S10, 2026-12-24): nineteen of them: ice that cracks or groans, a stone that ticks, a pebble, a rockfall, clay, a branch, a cone, a trunk that splits or groans, snow off a bough, a salt crust, a bubble in a bog, something in the water, a dune that booms (70 to 105 Hz), lava's skin, a vent, a pod, wings. Each is a sheet of at most 48 grains (when, its rise and its fall, a pitch that glides, how narrow, how much of it is noise, how loud), written anew from a seed by what really makes it, so that none comes twice alike: a crack in ice sends its highs before its lows, as a sheet of ice does; a trunk sticks and slips; a branch gives, breaks, goes down through the leaves and meets the ground. Each at the nominal level at its loudest or, if too short to be, its peak near the full scale (`level`); how loud a metre off, its row of the table.

**When and where** (`score/rare.rs`): one at a time, never within 60 s of the last, then by chance some 160 s more in the mean, quicker or slower by the cover underfoot (`OF_COVERS`); so never on a beat. A place is drawn round the ear, 3 to 900 m off; the cover that lies there says which may happen (a handful each), as far off as each does, in its own warmth, its sun's height and its wind (`Nature`), nothing alive where nothing lives or while the kawoosh's hush lasts. What is a tree's is at a tree that stands there (`Around::tree`), or does not happen. None found in twelve looks: tried again 15 s later. Each is told among the sounds of what makes it (`layer`): a branch with the leaves, a bubble with the water, wings with the birds, the rest with the wind. In a hearing with `Own::songs` (the game's).

## What is modular

- **A rare sound**: its `Event`, its line in `ALL`, `nature`, `layer` and `level` (by what `tests/rare.rs` prints), its sheet in `write`, its row in the table, the covers that have it in `OF_COVERS`.

- **A thing the wind blows through**: its `Through`, its line in `nature`, its name in `Through::name`, the covers that have it in `OF_COVERS`; its level by what `tests/blown.rs` prints.
- **A water's voice**: its `Voice`, its line in `nature`, its name in `voiced.rs`; its level by what `tests/flowing.rs` prints; where it is heard, in `banks::near`.
- **A thing that hides**: its line in desk's `between::things`; another shape, in `hides::Thing` (its middle, how far it reaches along a way).
- **A caller of the night**: its `Voice`, its line in `nature`, its name in `voiced.rs`; which chorus or bird it is, in `Voice::of` and `Voice::bird`; its level by what `tests/nights.rs` prints.
- **Where a kind of bird sits**: its line in `living::habit`; who falls silent for how long: `calm::TAKES`.
- **A number of a voice**: its field in the family's `Nature`, its line in `Voiced::each`: its name, with its unit, and between what it may be.
- **A family**: a `Voiced` for its voices; in `own.rs` its field, its name in `FAMILIES`, its lines in `things`, `lay`, `numbers_of` and `whole`; its scenes in `examples/proposals`, today's first.

## What must hold

- One rare sound every few minutes, never two within the least gap, none on a beat, each on a cover that has it: `one_every_few_minutes_never_two_together_on_a_cover_that_has_it`; by the warmth and where there is life: `ice_cracks_in_the_cold_and_nothing_flies_up_where_nothing_lives`; each ends, at its level, never twice the same: `each_is_near_the_nominal_level_ends_and_is_never_twice_the_same`.
- A bird sings from a tree that stands there, again and again from the same: `a_bird_sings_from_a_tree_that_stands_there_and_stays_in_it`; what the game gives it is the nearest of the trees drawn: `a_bird_is_given_a_tree_that_stands_there` (`desk/tests/perches.rs`).
- It is answered by another, not by itself, and all in all sings as often as its pace has it: `a_bird_is_answered_by_another_of_its_kind`, `they_sing_no_more_nor_less_for_answering`; it flies off as one comes, its song cut, and not as one creeps: `a_bird_flies_off_as_one_walks_up_and_not_as_one_creeps`, `a_bird_s_song_is_cut_as_one_comes_upon_it`; where only a part of the land is its own, none is lost: `a_wood_s_edge_does_not_empty_as_one_lingers_there`.
- The kawoosh silences the wood, which is back within minutes: `the_kawoosh_silences_the_wood_and_it_comes_back_within_minutes`, `the_night_s_insects_stop_too_are_back_the_first_and_mind_a_lesser_bang_less`.
- What the wind stirs swells and sinks, never held and let go (sand's hiss was, and sounded switched on and off): `sand_and_needles_swell_and_are_never_cut`.
- One bird's songs lie nearer to each other than to another bird's of its kind, never two alike: `a_bird_is_known_by_its_song_and_never_sings_it_twice_alike`; in a bird's band, from silence to silence, as loud as before: the rest of `sound/tests/songs.rs`.
- The bare table has no voice and the game has them all: `the_bare_table_has_no_voice_and_the_game_has_them_all`; they go as they came: `what_is_proposed_goes_away_as_it_came`.
- Each side speaks with its own, and keeps to it at an edge: `each_side_speaks_with_its_own_and_keeps_to_it_at_an_edge`; a wood is walked into with no break: `a_wood_is_walked_into_with_no_break`, only what changes begun again: `only_what_changes_begins_again`; a gust is one in the mean, and goes by with the wind: `a_gust_comes_and_goes_and_is_one_in_the_mean`, `a_gust_goes_by_with_the_wind`.
- Trees are over one, grass round one: `grass_is_heard_from_round_ones_feet_and_leaves_from_over_one`.
- One water given a voice leaves the others as they are: `one_water_proposed_leaves_the_others_as_they_are`.
- Every number of every voice is written and read again the same, and what is not one of its own is refused: `water_what_hides_and_the_night_are_their_numbers_by_name`.
- Each voice of the wind is as loud as today's leaves, with no click nor stop: `each_is_as_loud_as_todays_leaves_and_has_no_click_nor_stop`; its pitch rises with the wind: `needles_sigh_higher_as_the_wind_rises_and_twigs_lower_than_they_do`; none in a calm: `a_calm_has_none_of_it`; each cover has its own, and a beach's sea blows no sand: `each_cover_s_wind_is_its_own_and_a_winter_wood_has_no_leaves`.
- Each of water's is near today's level, with no click nor stop: `each_is_near_todays_level_and_has_no_click_nor_stop`; a bubble rings as long as its size does: `a_bubble_rings_as_long_as_its_size_does_and_no_longer`.
- The sea from afar is as loud as the plain one: `each_is_as_loud_as_the_plain_one_with_no_click_nor_stop`; a wave roars, then hisses, never a silence between two: `a_wave_roars_then_crashes_then_hisses_and_the_next_is_there_before_it_is_over`; its great waves come together, each side in its own time: `the_great_waves_come_in_sets_along_the_whole_shore_and_each_side_in_its_own_time`; on a beach the waves that break are louder than the open water: `on_a_beach_one_hears_the_waves_that_break_and_the_open_water_as_the_wind_rises`; the bare table keeps the plain one: `the_game_hears_the_sea_so_and_the_bare_table_the_plain_one`.
- A brook is followed by ear along its bank: `a_brook_is_followed_by_ear_along_its_bank`; standing in it, it is on both sides: `standing_in_a_stream_it_runs_past_on_both_sides`; a great river is nearly silent: `a_great_river_is_nearly_silent_and_a_stream_louder_than_a_brook`.
- A lake laps by the wind, a marsh's pools do not: `a_lake_laps_as_the_wind_blows_and_a_marsh_s_pools_do_not`; a beach is heard by what it is of, its waves run along it: `a_beach_is_heard_by_what_it_is_of_and_its_waves_run_along_it`; a wave topples in some third of a second along its crest, never as if switched on; shingle rattles as the wave draws back: `shingle_rattles_as_the_wave_draws_back_and_sand_does_not`.
- Behind an open gate the far side is dulled, through its empty ring it is not: `behind_the_gate_the_far_side_is_dulled`; a small thing hides little: `a_small_thing_hides_little_and_a_great_one_much`; walking past one makes no jump: `past_a_jumper_or_a_boulder_it_goes_and_comes_back_with_no_jump`; a voice deep in a wood is soft: `a_voice_deep_in_a_wood_is_soft_and_dull`.
- Each of the night's is near its level, a bird near today's phrase, with no click: `each_calls_near_its_level_and_has_no_click`; a cricket is quicker in the warmth and a frog answers its neighbour: `a_cricket_chirps_quicker_in_the_warmth_and_a_frog_answers_its_neighbour`.
- Frogs are at the water's edge, none on dry ground, no cricket under 5 °C: `frogs_are_at_the_water_s_edge_crickets_in_the_grass_and_none_in_the_cold`; each stays where it is and one come near is silent: `they_stay_where_they_are_as_one_walks_and_one_come_near_is_silent`.

## Why so

Numbers in a file and not code, so that a tool, or the owner, changes one with nothing built again. A voice and not a row of the table, because what is judged is a place: the brook's points and what is left of its wide sound go together. Bubbles rung one by one and not noise through a filter: the river was that, and it is what made it sound as wind. Four sides and not a voice for each thing that grows: four streams are what a wide sound has, and an ear tells no more of them.

## Cost

Timed alone, 2026-12-24, headphones, per cent of one core a point (`sound/examples/cost.rs`): a brook's place 0.17, a beach's 0.19, a cricket 0.13, a frog 0.09; today's brook as a point 0.19. The sea from afar, all four sides: a shore 0.19, the open water 0.17, as the plain ones. A place asks two to nine of the 24 points: nine callers of the night are some 1 %, over their wide choruses, which go on (1.2 each). What hides is worked out on the game's side, twice a second for the things near and with each sound's way: not timed.

## State

Works, by its tests, and plays in the game. **The owner has not heard it yet**: [the Audio Tuner](the-audio-tuner.md) has each family in places that let it out, and what they say of it is put right as it comes. No rapids nor falls: the land does not tell how steep a river runs. What hides was heard by tests in made places, not in a world: desk tells its things near, compiled and not tried.
