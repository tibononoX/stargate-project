# Sounds proposed

## Job

Sounds made beside today's for the owner to judge: **none of them is in the game** (the owner's choice, 2026-12-23: nothing new before it was heard). A family at a time: what the wind blows through, voice by voice; water, from places along its banks. What a proposition is, as a few lines of text that a tool reads; the files to listen to, today's then the proposed.
**Not its job**: what the game plays ([what is heard](what-is-heard.md), [sounds made](sounds-made.md)); reading the files of propositions and showing them ([the Audio Tuner](the-audio-tuner.md), its second phase).

## Owns

- `sound/src/proposed.rs`: what is proposed now, and its text
- `sound/src/blown.rs`: the wind's voices
- `sound/src/flowing.rs`: water's
- `sound/src/banks.rs`: where the waters near meet their land
- `sound/src/score/near.rs`: what the game's side plays of them
- `sound/tests/blown.rs`
- `sound/tests/flowing.rs`
- `sound/examples/wind_voices.rs`: the wind's beside today's, a file each
- `sound/examples/proposals/*`: the other families', each heard twice in a small place of its own

**Door**: `proposed`: `Proposed` (`ALL`, `with`; its fields `wind`, `water`; its default: the game), `Proposition`, `Set` (`OWN`, `of`, `among`), `Voiced`, `read`, `written`; `blown`: `Blown` (`new`, `fill`), `Through` (`in_season`), `ALL`, `OF_COVERS`, `Nature`, `Touch`, `Sough`, `nature`, `at`, `much`, `most`, `pitch`; `flowing`: `Flowing` (`new`, `beach`, `far`, `fill`), `Voice`, `ALL`, `Nature`, `nature`, `bubble`; `banks`: `Bank`, `reach`, `shore`, `Near`, `Want`, `near`, `PLACES`, `loud`, `waves`, `heavy`, `SWELL`.

Door sum: `2dc21f80`

## In and out

A tool sets `Hearing::proposed`, at any time: a family is then heard as proposed from the next beat, and as today once it is taken away. `Set::OWN` is each place its own voice, as the code has them; a voice named, with its numbers, is heard wherever there is something of its kind (a brook's numbers on a brook, a beach's on any beach). A proposition's text: its first line its family and its voice (`water brook`, `wind bare twigs`, `water own`), then a line for each number that parts from the code's own (`runs 4`, `size 1 4.5`), `#` before a remark; what is wrong in it is said with its line.

A bank is found on the ring the land was asked on, by what each `Patch` tells of its nearest river's middle (`away`) and of the height of the ground over the water (`over`); a land that tells neither (a tool's flat one) has its bank between two places asked.

## How it is built

**The wind's** (`blown.rs`, the plan's S3, 2026-12-23): eleven things the wind blows through (needles, broad and hard leaves, bare twigs, reeds, stiff and soft grass, heather, sand, a rock's edges, a gully), each by two makers: leaves touching, small knocks and scrapes in bunches as a branch trembles; and whirls shed off a stem, whose pitch is 0.2 times the wind's speed over its thickness, so that it climbs with each gust. The plants' numbers are the web game's (`lib/ambience/plants.ts`, from Fégeant 1999 and Bolin 2009); sand's, edges' and gullies' are reasoned. One voice for all the land near, that of most of it.

**Water's** (`flowing.rs`, S4, 2026-12-24): bubbles, each ringing at its size and no longer than one so wide does (Minnaert; van den Doel), in runs of about one size as a hollow of the brook lets them go; splashes; a rush under them. A brook by what it carries: more water, bigger hollows, lower and louder, until it runs deep and wide and hardly speaks. A still water's small waves by the wind and how far it blows over the water. The sea's by what the beach is of: sand draws back softly, shingle rattles, rock is slammed and drips. One beach has one swell: its waves are told by the clock, and run along it.

**Its places** (`banks.rs`, `score/near.rs`): a river's nearest place and one up and one down of it, a still shore's two, a beach's four, farther apart the farther they are; asked anew each half second, slid along the bank between. Whole to 45, 25 and 60 m, none past 80, 45 and 110, where the wide sound from its side is all there is, as today; near, that one is held 14 dB down.

## What is modular

- **A thing the wind blows through**: its `Through`, its line in `nature`, its name in `proposed.rs`, the covers that have it in `OF_COVERS`; its level by what `tests/blown.rs` prints.
- **A water's voice**: its `Voice`, its line in `nature`, its name; its level by what `tests/flowing.rs` prints; where it is heard, in `banks::near`.
- **A family**: its field in `Proposed`, its `Proposition`, its word in `read` and `written`, a `Voiced` for its voices; its scenes in `examples/proposals`, today's first.
- **A family chosen by the owner**: its row and its maker go to [sounds made](sounds-made.md), what plays it to [what is heard](what-is-heard.md), and its field here goes.

## What must hold

- The game has none of it: `the_game_has_none_of_what_is_proposed`; it goes as it came: `what_is_proposed_goes_away_as_it_came`.
- A proposition is a few lines of text, and what is wrong in it is said: `a_proposition_is_a_few_lines_of_text`.
- Each voice of the wind is as loud as today's leaves, with no click nor stop: `each_is_as_loud_as_todays_leaves_and_has_no_click_nor_stop`; its pitch rises with the wind: `needles_sigh_higher_as_the_wind_rises_and_twigs_lower_than_they_do`; none in a calm: `a_calm_has_none_of_it`; each cover has its own: `each_cover_s_wind_is_its_own_and_a_winter_wood_has_no_leaves`.
- Each of water's is near today's level, with no click nor stop: `each_is_near_todays_level_and_has_no_click_nor_stop`; a bubble rings as long as its size does: `a_bubble_rings_as_long_as_its_size_does_and_no_longer`.
- A brook is followed by ear along its bank: `a_brook_is_followed_by_ear_along_its_bank`; standing in it, it is on both sides: `standing_in_a_stream_it_runs_past_on_both_sides`; a great river is nearly silent: `a_great_river_is_nearly_silent_and_a_stream_louder_than_a_brook`.
- A lake laps by the wind, a marsh's pools do not: `a_lake_laps_as_the_wind_blows_and_a_marsh_s_pools_do_not`; a beach is heard by what it is of, its waves run along it: `a_beach_is_heard_by_what_it_is_of_and_its_waves_run_along_it`; shingle rattles as the wave draws back: `shingle_rattles_as_the_wave_draws_back_and_sand_does_not`.

## Why so

Text and not code, so that a tool, or the owner, changes one with nothing built again. Whole families and not single rows, because what is judged is a place: the brook's points and what is left of its wide sound go together. Bubbles rung one by one and not noise through a filter: today's river is that, and it is what makes it sound as wind.

## Cost

Not timed yet: the points of water and of the night together, once the last of them is written. A place asks two to nine of the 24 points.

## State

Works, by its tests. **Nobody has heard any of it yet**: the files wait on the owner's page, and the choice is theirs. No rapids nor falls: the land does not tell how steep a river runs.
