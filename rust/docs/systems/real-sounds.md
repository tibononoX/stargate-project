# Real sounds

## Job

Recordings of real things, cut into single takes and dealt one at a time, never the same twice running: a pair of mountain boots on nine kinds of ground, a leg through tall grass; the notes of 13 birds of the day, two owls and a poorwill, a wolf pack, an elk, a bison, two frogs, put together anew for each species of each world.
**Not its job**: steps made by rule, on the other grounds ([the body heard](the-body-heard.md)); who sings where and when, and the made voices ([the animals' voices](the-animals-voices.md)); the show's own recordings ([the recordings](the-recordings.md)).

## Owns

- `sound/src/takes.rs`: a recording's takes found, brought to one level, one of them played
- `sound/src/boots.rs`: which ground and act is which recording
- `sound/src/sung.rs`: a song of real notes, by who sang them
- `sound/src/score/taken.rs`: the next take dealt; a real step whole from its heel
- `tools/recordings.mjs`: cuts what was fetched into takes
- `sound/tests/takes.rs`: the steps
- `sound/tests/sung.rs`: the singers

**Door**: `takes`: `TAKES`, `EVEN`, `Takes` (`of`), `weighed`, `Cut` (`new`, `heard`, `length`, `fill`); `boots`: `recorded`, `leapt`, `BRUSHED`; `sung`: `Sung` (`new`, `notes`, `by`, `length`, `fill`), `Note`, `asked`; `score`: `Trod`, `Hearing` (`dealt`, `trod`).

Door sum: `016c91fe`

## In and out

In: a file of takes under `sound/recordings/takes/`, a tenth of a second of nothing between two. Out: a `Cut`, which the mixer plays as any made sound (`Gen::Cut`), or `Trod::Made` where there is none, and the made way goes on.

## How it is built

`tools/recordings.mjs` holds a line for each file: which original, which part of it, how its takes are told apart (`gaps`, `strikes`, `land`, `jump`, `middle`, `dips`), which are left out. It cuts the hum under them, begins each as it is struck, brings their levels nearer to each other, and writes one mp3. The takes are in the crate's folder recordings, whose README says where each comes from; the originals are not kept in the repository, which is public and small.

`Clips` finds the takes by the silences between them as it reads the file, and measures what brings them to `EVEN`, the level every made step has: so a ground keeps its own loudness, whichever way it is made. Each is played at a pitch of its own, 4.5 % either way at most.

**A walk's step is one recording**, heel, sole and toes as the boot rolled: its ball and its push, told apart by the body, are left out if the heel came within 0.45 s (`trod`). A foot let down on its ball alone has a step of its own.

**A song** (`sung.rs`). Each kind of voice has its singers, each a line: the recording and the way its notes go together. `Runs`: short stretches of notes as they followed one another, from here and there in what it sang (a blackbird, a robin). `Parts`: whistles, then buzzes, then a trill (a sparrow). `Said`: a phrase all know by its rhythm, kept as it was sung (a dove, an owl). A species' seed picks one singer, moves its pitch a little for good (by half of how far its own pitch lies from its kind's middle, a quarter up or down at most) and its pace, and makes its three to five tunes; each song is one of them, its notes a hundredth higher or lower, its silences shorter or longer. The birds afar (`flock.rs`) sing the same way. A frog near by whose call is a croak or a snore calls by a real one's (`Caller::real`), in the beat its water keeps; its pond afar stays made.

Made still: roars and whoops, peeping and trilling frogs, all insects, all that lives in an alien wood; and any kind, if its recording is not there.

## What is modular

Another singer: its recording as below, its line in `singers` (`sung.rs`), its `db` by what `tests/sung.rs` prints.

Another recording: its line in `tools/recordings.mjs`, `node tools/recordings.mjs <folder of what was fetched> <name>`, its row in `sound/recordings/README.md` and in the page `/legal`; a boot's, its ground in `boots.rs`. Only what is free of any terms (CC0, public domain), 10 MB in all: the owner's choice.

## What must hold

- Every take is whole, begins and ends with no click, all of one level: `every_take_is_whole_clean_and_of_one_level`.
- A real step is heard as the foot lands: `a_real_step_is_loud_as_it_is_struck`.
- A real step is one sound, never the last one again: `a_real_step_is_one_sound_from_heel_to_toes_and_never_the_last_one_again`.
- Every singer has the notes asked of it, is as loud as the made voice it takes the place of, keeps its few tunes and never sings one twice alike: `every_singer_has_the_notes_asked_of_it`, `each_singer_is_as_loud_as_the_made_voice_it_takes_the_place_of`, `a_bird_keeps_its_few_tunes_and_never_sings_one_twice_alike`; so do the birds afar and the frogs: `the_birds_afar_sing_by_real_notes_too`, `a_real_frog_is_as_loud_as_the_made_one_and_calls_in_its_own_time`; no song clicks: `a_song_begins_and_ends_with_no_click_whatever_the_blocks`.
- A leg through real grass is as loud as through the made: `a_leg_through_real_grass_is_as_loud_as_through_the_made`.

## Why so

The owner, 2026-12-25, on fetching the list: "Also yes for this". One maker's boots on nearly every ground, so that one keeps one's boots from grass to rock. The owner's choice for the animals (2026-12-23): real ones' notes in a new order, moved in pitch and pace by each world, so that no world's wood is a wood of the Earth's played back. Dirt, dry sand, ice, metal, wood and the rarer grounds have no recording free of terms: they stay made.

## Cost

3.6 MB in the game (2.0 of steps); some 0.4 s to read, on a thread of its own, with the other recordings.

## State

Works by its tests. Not yet heard by the owner. Not used, too poor: the cranes, the flicker, the coyotes, the alligator, the green tree frog, the alder flycatcher; not used yet: the cuckoo, the fox, the toads, the frozen grass, the three leaves.
