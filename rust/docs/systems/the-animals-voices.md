# The animals' voices

## Job

Who lives there, one by one, **in the game since 2026-12-24**: the night's callers (crickets, bush crickets, frogs, owls, nightjars), the day's insects, the crowds of insects and of frogs afar, the day's birds in their trees, the far beasts; and the hush a loud sound leaves behind.
**Not its job**: what lives on a world and in which cover (`life.rs`, `covers.rs`: [what is heard](what-is-heard.md)); real birds', owls', beasts' and frogs' notes, which most of them sing by since 2026-12-25 ([real sounds](real-sounds.md): what is told here of their made songs holds where a recording is missing); the land's own sounds and their numbers by name ([the land's voices](the-lands-voices.md)); the plain choruses and phrases (`calls.rs`: [sounds made](sounds-made.md)).

## Owns

- `sound/src/nights.rs`: the night's callers
- `sound/src/swarm.rs`: the crowds of insects afar
- `sound/src/strange.rs`: an alien wood's own afar
- `sound/src/wings.rs`: bees, flies and midges on the wing
- `sound/src/flock.rs`: the birds afar
- `sound/src/songs.rs`: the day's birds
- `sound/src/beasts.rs`: the far beasts
- `sound/src/score/nights.rs`: where the night's stand, and when they fall silent
- `sound/src/score/crowds.rs`: the wide choruses, from the sides their land lies on
- `sound/src/score/calm.rs`: what a loud sound does to all who live there
- `sound/tests/nights.rs`
- `sound/tests/days.rs`: the day's insects, the crowds
- `sound/tests/songs.rs`
- `sound/tests/beasts.rs`
- `sound/tests/perches.rs`: birds in their trees, their answers, the hush
- `desk/tests/by_the_gate/perches.rs`: that those trees are the game's
- `sound/examples/days_heard.rs`: them, a file each
- `sound/examples/songs_heard.rs`: the day's birds', a file a kind
- `sound/examples/beasts_heard.rs`: the far beasts', a file a kind

**Door**: `nights`: `Voice` (`of`, `over`, `bird`), `ALL`, `Nature`, `Callers`, `nature`, `Caller` (`new`, `sings`, `fill`), `Bird` (`new`, `length`, `fill`); `swarm`: `Swarm` (`new`, `fill`); `strange`: `Strange` (`is`, `new`, `fill`); `wings`: `Wings` (`new`, `fill`), `FEW`; `flock`: `Flock` (`new`, `fill`), `Kinds`, `KINDS`; `beasts`: `Beast` (`is`, `new`, `throats`, `length`, `fill`), `Knot`; `songs`: `Song` (`is`, `new`, `notes`, `length`, `fill`), `Note`.

Door sum: `cb7581d8`

## In and out

The game's hearing has every one of them; without the family `night-callers` (`own.rs`), only the plain wide choruses and phrases. Each is told the moment (the sun's height, the warmth, the season) and asks what lies round the ear (`Ring`), and `Around` for the ground and the trees.

## How it is built

**The night's** (`nights.rs`, `score/nights.rs`, S6, 2026-12-24): each caller near is one animal in its own place, its call its world's own (`calls::call_of`), the wide chorus of its kind held down beside them. A cricket's wing rings a tone, each pulse of a chirp louder than the last; a bush cricket's teeth are drawn one by one; a frog's sac is rung by each beat of its throat. They sing in bouts, quicker in the warmth; the frogs of one water keep one beat, each in the silence of the one before. Insects stand in what grows, frogs along the nearest fresh water's edge or on wet ground; one who walks near silences them for eight seconds or more, the call they were at dropped. An owl's phrase is its own kind's (a wood owl's three calls, a great owl's fixed rhythm) with its breath in it, a nightjar's a long churr of knocks in two gears. Nine callers at the most.

**The day's insects** (`nights.rs`, 2026-12-24): a cicada halfway up a tree that stands there (`Around::tree`), whose drum buckles in and springs back some hundreds of times a second, never quite evenly, ringing its hollow body; its song, 7 to 16 s, a whine, a rattle that runs together or waves that sink, by its kind (`drummed`); one of the loudest of insects (10 dB over its row, `Voice::over`); met in the middle of its song, and silent as one comes near its tree's foot, however high it sits. A grasshopper in the grass, its leg drawn over its wing, nine pegs a stroke, soft, in short songs that grow; one kind in three goes on and on.

**Their crowds afar** (`swarm.rs`), of every insect that has a caller of its own: a shimmer of all their pitches that never stops, higher in the warmth as they are, the whole swelling by chance; five on each side heard through it in their own time, but for the cicadas, which run together. As loud as the plain chorus was, with neither its beat nor its silences, at a fifth of its cost. **The frogs' of a water** (`pond`, 2026-12-25), by which of the four calls their world gave them (a peep that climbs, a trill, a croak, a snore): each of the few at a pitch of its own; one begins, the others join in till most of them call, then fewer and fewer, some 5 to 17 s each way; a croak's beats struck and ringing, as those near. All of a crowd comes and goes with the air between (`Eddies`, 2026-12-29).

**The birds afar** (`flock.rs`, 2026-12-25): beyond those in their trees, on each side one after another of the kinds that live in the land there, faint (some 50 dB at the ear: at 65 they held the leaves down) and dulled by the air, their songs over one another at dawn, one now and then by day (`Lot::flock`; by the same hours and frights as those near). A wood at dawn had one bird in twenty seconds.

**On the wing** (`wings.rs`, 2026-12-25): bees over what flowers; flies or midges, by the world, over tundra, bog, marsh and swamp, from some 6 °C, held down by a wind over 4 m/s. Each flies its own line past the ear, 2 to 7 m off, loud by how near it is, its note bent as it comes and goes and straying a little, then sits a few seconds, a fly longer; a midge's whine is thin, 24 dB under the bees' hum, a fly 12: heard as one comes near, never a drone (at 12 the bog was the loudest place of all); the bees were one hum that never moved. As its note strays so does its loudness (2026-12-29): it turns to one and away.

**An alien wood's own** (`strange.rs`, 2026-12-25), where the plain chorus was a few that each kept a beat: a phrase its world gave its kind, the same for all of them; one begins it, a neighbour takes it up at a pitch of its own, and it runs through the wood till nobody does; then a pause, and it is begun elsewhere; single strokes from farther off. Clickers strike a hollow stem (a hard click over the stem's note), tickers' dry rolls overtake one another in waves, the lantern wood's glass rings on and answers a step up or down its own chord.

**The day's birds** (`songs.rs`, S5 by made ways, 2026-12-24): eight kinds (whistle, trill, warble, chirps, coo, caw, cry, pipe). What a bird sings is drawn once from its species' seed, which its world and its cover gave it: its notes, their rhythm, the three to six tunes a whistler has, the figures a warbler runs through. Each time it sings one of them again with small changes, so it can be known by ear and no two worlds' woods share a voice. Before, each phrase's notes were drawn from nothing: no bird was ever the same bird. A note glides (three pitches), sways a little, has a breath in it at its own pitch, a second voice beside it in some; a crow's is bent till it is rich and goes through an open mouth. Every song is as loud as the phrase it takes the place of. In a hearing with `Own::songs` (the game's); without it, the phrases.

**Its place** (`living.rs` `settled`, `perched`, S8, 2026-12-24). First a stretch of land: its middle is drawn once round the ear, 18 to 120 m off and more often near, and is the bird's if the land there is its kind's (else none, until the ear is 0.3 of the way elsewhere: so as many of a kind live round one as there is land for them); its mates' lie 0.3 of the way off. It is kept while the ear is within 1.25 times as far. Then a place on it, within 25 m of its middle and on its own cover: the tree that stands nearest to it within 12 m is asked of the game (`Around::tree`, `Forest::stands_near`: the woods' near tiles, by their cells first), and it sits a share of that tree's height up, by its kind (`habit`). No tree there after eight looks, it sings over the open ground; the trees still to come, it waits, at the most sixty looks. It goes to another place of its own after a song in ten, once that song is over. Two looks at the land (half a second) between which the ear has moved by 0.15 m or more: whoever is within 14 m flies off, its song cut (`birds_stop`), and is silent for 20 to 60 s. A place that fails is looked for again: only the stretch is drawn once, or a wood's edge would lose its birds one by one.

**The far beasts** (`beasts.rs`, S5 by made ways, 2026-12-25), 0.7 to 3 km off, where the plain phrases were two or three tones. Each is a throat, or up to four of a pack: cords that beat (32 overtones, those of half its pitch let in as it grows hoarse), a mouth that opens and closes over them (a tube's three hollows, by its length), a breath in the cords' time; it strays a little from its pitch, and the air between lets it through better and worse. A call is a line of marks (`Knot`: when, pitch, loudness, mouth, hoarseness, breath). A howl climbs, is held and sinks, and the pack comes in on it, none at another's pitch; a roar comes after moans and dies away in grunts; a whoop is thrown up an octave or more, again and again; a bugle climbs by steps to a whistle; a bellow is drawn out, or runs off in short ones. A species has its own way of it; no call is made twice.

**Their answers** (`living.rs` `calls`): two of a kind live round one, one smaller than the other; the second answers up to ten seconds after the first is done, four times in ten; none begins over another of its kind, in whatever cover, each call's true length told (`lasts`).

**The hush** (`score/calm.rs`, S8): each beat the loudest of the gate's, the jumper's and the weather's sounds as they are outside, at the ear. It silences a share of all who live there, none at 88 dB, all at 100; from 0.6 of them on, the birds' songs under way are cut too. Each class stays as silent as the loudest made it (insects 8 s, frogs 15, birds 25, far beasts 60, times that share), then comes back over 30 to 120 s: `lives`, its hour's and season's activity times what is left, which the choruses, the single callers, the bees and the singers all go by. A lesser bang after a greater one neither calls them back nor sends them off anew. One's own jumper, heard as one's own (`With`), startles nobody by its sound: it does as it goes by, below.

**A jumper low over them** (`score/calm.rs` `jumper_by`, `passes`, 2026-12-27), told by `events::Jumper` while its power is up: as it goes by (0.3 m in half a second), it frightens as the loudest sound does from 12 m, not at all from 80, by its way to the ear, or, one's own, by its height over the ground; the birds within 35 m leave (`Living::flees`). One that stands there with its engine running is got used to. **Wings** (`fly_off`): a bird that leaves its place, before it or before one's feet, is heard to (`rare`'s wings), two at once at the most, within 50 m.

## What is modular

- **A caller of the night**: its `Voice`, its line in `nature`, its name in `voiced.rs`; which chorus or bird it is, in `Voice::of` and `Voice::bird`; its level by what `tests/nights.rs` prints.
- **A far beast**: how it calls, a function of `Of` in `beasts.rs`; its level by what `tests/beasts.rs` prints; where and when it calls: `covers.rs`.
- **Where a kind of bird sits**: its line in `living::habit`; who falls silent for how long: `calm::TAKES`.

## What must hold

- A bird sings from a tree that stands there, again and again from the same: `a_bird_sings_from_a_tree_that_stands_there_and_stays_in_it`; what the game gives it is the nearest of the trees drawn: `a_bird_is_given_a_tree_that_stands_there` (`desk/tests/by_the_gate/perches.rs`).
- It is answered by another, not by itself, and all in all sings as often as its pace has it: `a_bird_is_answered_by_another_of_its_kind`, `they_sing_no_more_nor_less_for_answering`; it flies off as one comes, its song cut, and not as one creeps: `a_bird_flies_off_as_one_walks_up_and_not_as_one_creeps`, `a_bird_s_song_is_cut_as_one_comes_upon_it`; where only a part of the land is its own, none is lost: `a_wood_s_edge_does_not_empty_as_one_lingers_there`.
- The kawoosh silences the wood, which is back within minutes: `the_kawoosh_silences_the_wood_and_it_comes_back_within_minutes`, `the_night_s_insects_stop_too_are_back_the_first_and_mind_a_lesser_bang_less`.
- By day cicadas sing from trees that stand there, grasshoppers in the grass, none by night: `cicadas_sing_from_trees_that_stand_there_and_grasshoppers_in_the_grass_by_day`; a crowd afar is as loud as the plain chorus, never stops, keeps no beat: `a_crowd_is_as_loud_as_the_plain_chorus_never_stops_and_keeps_no_beat`, `a_pond_afar_is_as_loud_as_the_plain_chorus_and_swells_on_no_beat`.
- Birds afar sing over one another at dawn, seldom by day: `birds_afar_sing_over_one_another_at_dawn_and_seldom_by_day`.
- Insects on the wing come and go, as loud as the plain hum was, flies where it is wet or cold and mild and calm that hour: `insects_on_the_wing_come_and_go_as_loud_as_the_plain_hum`, `flies_are_over_the_bog_and_the_tundra_when_it_is_mild_and_calm`.
- An alien wood is as loud as before, on no beat, now many and now few: `an_alien_wood_is_as_loud_as_before_keeps_no_beat_and_its_calls_run_through_it`.
- A far beast calls out of silence and into it, as loud as before, its species known by it, never twice alike, a pack each at a pitch of its own: `sound/tests/beasts.rs`; from afar, one at a time, answered from elsewhere: `they_call_from_afar_one_at_a_time_and_are_answered_from_elsewhere`.
- One frightened in mid-song comes back no louder, one just come is heard soon: `one_frightened_in_mid_song_comes_back_no_louder_and_one_just_come_is_heard_soon`; a crowd sings at the pitch of those near, whatever the warmth: `a_crowd_sings_at_the_pitch_of_those_near`.
- One bird's songs lie nearer to each other than to another bird's of its kind, never two alike: `a_bird_is_known_by_its_song_and_never_sings_it_twice_alike`; in a bird's band, from silence to silence, as loud as before: the rest of `sound/tests/songs.rs`.
- Each of the night's is near its level, a bird near today's phrase, with no click: `each_calls_near_its_level_and_has_no_click`; a cricket is quicker in the warmth and a frog answers its neighbour: `a_cricket_chirps_quicker_in_the_warmth_and_a_frog_answers_its_neighbour`.
- Frogs are at the water's edge, none on dry ground, no cricket under 5 °C: `frogs_are_at_the_water_s_edge_crickets_in_the_grass_and_none_in_the_cold`; each stays where it is and one come near is silent: `they_stay_where_they_are_as_one_walks_and_one_come_near_is_silent`.

## Why so

A caller in its place and a crowd afar, not one wide chorus: what tells a meadow is that one can walk up to a cricket and it stops. The crowd is noise shaped, not many callers: past thirty metres no ear tells them apart, and it costs a fifth.

## Cost

Timed alone, 2026-12-25, headphones, per cent of one core (`sound/examples/cost`): a cricket, a cicada, a grasshopper, a frog as a point 0.05 to 0.13 each, nine at the most; a crowd afar, all four sides, 0.27 for crickets, 0.23 for frogs, 0.15 for the others (the plain chorus 1.2, 1.2 and 0.6); a far beast 0.45, a pack howling 0.47, one or two at a time, minutes apart.

## State

Works, by its tests, and plays in the game. **The owner has not heard it yet.** The alien woods' choruses (clicks, ticks, glass) are the plain ones still. No whine of flies over a tundra or a bog.
