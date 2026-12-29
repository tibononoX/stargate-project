# The ships heard

## Job

What the ships one flies sound of, each its own: the Tel'tak's below; the puddle jumper's: its hum and its pods' drive, its turbines winding, the air torn over its hull, its cabin's own air; and what is heard of it once: its power up and down, its pods out and in, its ramp, its lamps. From its cabin (sat or on foot), from behind it as one flies it seen from outside, and from the ground beside it; how hard it goes told by ear, and from outside how fast.
**Not its job**: how it flies, strains and is pressed on ([play](play.md), [the feel of speed](the-feel-of-speed.md)); its walls to the rest of the world's sounds, its voices' places and levels ([what is heard](what-is-heard.md)).

## Owns

- `sound/src/craft.rs`: what lasts, as it is heard; what is heard once, and when
- `sound/src/craft/ships.rs`: what is each ship's own: how its engine follows it, where on it each thing is
- `sound/src/craft/made.rs`: their recordings, made as the game starts
- `sound/src/craft/rush.rs`: the rush of one that goes by near and fast
- `sound/src/craft/tears.rs`: what tears as the Tel'tak passes right by
- `sound/src/craft/travels.rs`: its sound on its way to one
- `sound/src/craft/breaks.rs`: the sky ripped, by one faster than sound
- `sound/src/craft/voice.rs`: what of each is set by hand, its bars and their ends
- `sound/src/craft/tried.rs`: one ship heard alone, doing one thing, for the Ascended Editor's Spaceship editor
- `sound/tests/tried.rs`: each of those, and what each bar does
- `sound/src/craft/leak.rs`: the air rushing by an opening of it, [its rooms' air](the-air-in-a-ship.md)
- `sound/src/craft/air.rs`: the air torn past it, from outside
- `sound/src/score/passes_by.rs`: one going by: how its pitch glides, how it swells and sinks
- `sound/examples/flies_by.rs`: each going by one who stands there, slow to as fast as it goes, written as recordings and measured
- `sound/tests/passes_by.rs`: a ship going by
- `sound/examples/jumper_heard.rs`: it, faster and faster, from outside and from its cabin, written as recordings and measured
- `sound/tests/craft.rs`: the jumper
- `sound/tests/teltak.rs`: the Tel'tak
- `desk/src/heard/ship.rs`: the ship flown read into it, each frame

**Door**: `craft`: `Ship` (`recording`), `Engine` (`new`, `of`, `as_it_is`, `fill`; its fields `strain`, `press`, `up`, `pods`, `moves`, `open`), `Shot` (`told`, `from_within`), `Does` (`heard`), `THROUGH_WALLS`, `MADE`, `recording`; `travels` (`Path`: `told`, `arrives`, `forget`, `clear`; `Arrives`; `Watched`: `told`; `left`, `pitch`); `breaks` (`Breaks`: `new`, `fill`, `length`); `rush` (`Rush`, `rushes`, `is_fast`, `pace`); `tears` (`Tears`: `new`, `of`, `block`; `Cloth`; `COMES_OUT`); `voice` (`Voice`: `values`, `set`; `Control`, `CONTROLS`; `Ship::ALL`, `key`, `voice`, `has`, `called`); `tried` (`Tried`: `new`, `beat`, `again`, `ends`; `State`: `ALL`, `name`, `called`, `from_within`, `from_outside`). What tells it: `events::Jumper` (`set`, `more`, `ship`, `does`, `mode`, `screens`, `gone`, `ends`), `JumperNow`, `More`, in [what is heard](what-is-heard.md).

Door sum: `90a51b82`

## In and out

Each frame desk says where it is, how far its engine is wound up, how hard it strains and is pressed on (`JumperNow`), which way its left and its nose are, how far its pods and its ramp are out and how much it moves about in hover (`More`), and what of it is on or on its way (`Does`). Out: two lasting voices, one a side (and its rush, going by), each a point in the mixer, and one or two voices for what is heard once.

## How it is built

**What it is made of** (`made.txt`, from the web's `lib/ambience/craftMade.ts`): the notes and the noise measured in the show and in the owner's reference, as the web's app made them; no recording. Hum and drive last 5.9 s, their two sides drawn from the same notes with other phases, each note wandering a little: no seam, and never the same in both ears. They are played some thousandths apart in pitch, so that they turn slowly round one. Made at the start of the game on the threads that read the recordings (0.5 s of one thread; all of them read and made in 0.33 s, 2026-12-24).

**How it follows the ship** (`Engine::fill`, each value eased): its pitch climbs as its power comes up; its hum sinks as its pods go out and its drive comes up; coasting, its drive falls to a fifth however fast it goes, but from outside it is held up against the air (`Own::held`), or it would be softer the faster it goes; pushed, it labours, some twenty beats a second.

**The air torn past it** (`Air`, by its share of the most speed the air there lets it have; from outside alone): four wide bands of noise, its blunt body's wake (50 to 120 Hz), the roar along its hull (150 to 570), the air torn off its pods and edges (600 to 2300), the hiss over it (3200 to 6500). Each climbs in pitch with its speed, the higher ones come in later; each swells by itself, from once a second to nine times, on each side otherwise, all of it in long and short gusts too, deeper the faster it goes; the highs come and go with the roar under them. No narrow note in it: those ring as a can does. It is under the engine till it goes very fast, and the engine is louder in its cabin too (`WIND`, `LOUDER`; the owner, 2026-12-28): said in what is made, since the ear gets used to an engine and evens out what the table says. As it stands nothing of it is worked out.

**From inside**: its walls keep most over 1 kHz out (to 6 kHz with its ramp down), one is between its two sides, its cabin's air is round one; of the air torn past, a trace under 220 Hz (`TRACE`), well under its engine at rest; the world outside is kept out, 20 dB and its highs, 5 with its ramp down. In space its engine is heard through its body. **From outside**: all of it, from where it is, its two sides apart by its own width; followed by who flies it, by a level of its own (`FOLLOWED` in `events.rs`). At a change of view it goes on as it was.

**Its sound on its way** (`travels.rs`, 2026-12-28; the owner: "sound needs time to travel, ships fly-by should respect that as well"; from outside, by who is not flying it): its last half minute is kept (`Path`), and what is heard is the ship as it was when that sound left it: where it was, how it strained, its pods. So from 1700 m it passes 5 s after one saw it pass. Where several moments of it come at once, the last is heard. What it did before one knew of it: as if it had always gone so (`left`). A leap of the ship or of the ear starts it anew, with no rip.

**Going by** (`passes_by.rs`): its pitch is by how fast it came to one or went then (`pitch`), so it is higher as it comes, glides down as it passes and stays lower: at 80 m/s, 1.30 times its own then 0.81, never over 2.6. The mixer plays the voice so much faster (`Bent`): no line holds what is on its way. It swells by its way half as much again as other sounds do (`SWELLS`), some 15 dB from 500 m to 40, and the ear does not get used to it as it does (`goes_by`).

**Faster than sound** (`breaks.rs`; the owner: "Not a boom like in real life, but it should have a strong sound, kind like what you did with the tel'tak but more powerful and ripping (closer to thunder but different for each ships)"): it comes in silence; then its sound is there all at once and the sky rips open, where the ship was, and rolls on there as it leaves. So too for one behind it as it breaks through, when that has come so far. Who flies it, or is in it, hears nothing of it (the owner: "it's only for external people not in the ship"). Made as it is heard, never twice alike: what tears (`Cloth`), claps, a roar torn with it; from afar it rips less and rolls longer. Each ship's its own (`Sky`): the Tel'tak's heavy canvas, four claps in a second, a roar sinking from 105 Hz to 34; the jumper's one sharp crack and its answer, a quick bright rip that shrieks down to its own note. Near, a pass is already at the top of what is let out: it is stronger by lasting.

**Its rush** (`rush.rs`, a third voice; the owner, 2026-12-28: "Tel'tak fly by lacks its punch, and the jumper's one isn't good enough"; then: "lacking a "rumble" right when it passes at you", "Jumper fly by is too far from jumper's sound too"), told by how many seconds off its nearest it is at its pace (`rushes`): near and fast is what rushes, none under 10 m/s, whole at 40, none for who follows it. Four things, each ship's own (`passes`), measured in the show:
- the air: six bands of noise that open as it comes, the highest the most, and shut in half that time, the lows some 0.3 s after the highs; each octave less than the one under it (made even, it hissed and had no weight);
- its rumble, the Tel'tak's most: right as it passes, a low roar whose pitch sinks from 130 Hz to 45 in 1.2 s, whole for a quarter of a second and gone in one or two, rolling unevenly, all of its lows at once, driven hard so that small speakers have it too;
- what tears, the Tel'tak's alone (`tears.rs`; the owner of 1:06 in their clip: "a "ripping"/"tearing" rumble that sounds like a spaceship, it happens only as it passes right by, on TOP of the normal hum"): bursts of all pitches at once, never evenly, from 75 a second as it comes to 28 as it goes, each some 10 ms, fluttering, for half a second (`RIPS`); most of the rumble is torn with them (`TORN`). In the show its levels say nothing of it: it is that all from 1 to 10 kHz bursts at the same instants then, and at no other moment;
- its song, the jumper's alone, and what makes it a jumper: 632 Hz with fainter notes over it (1.28, 1.83, 2.33, 2.77 and 3.28 times it), each sung by two voices 1.2 % apart and a faint third, so that it beats some eight times a second; heard seconds before the rest. Found in five passes of the show, where it glides and the music's notes stay. One pure note there was no jumper.

An ear used to the wind, or to the cabin it has just left, hears it whole all the same (`CUTS`): without that a pass was 6 dB softer in the game than by itself.

**What is heard once** (`Shot`): its power and its pods from both its sides at once, its ramp from aft and never muffled aboard, its lamps from over one, aft then fore, then its sides, then its dashboard, each a row of small clicks and hums as they light.

**No room of its own put on it**: each of its two sides is heard from where it is, as it is, and nothing widens it; outside, the place it is in sends it back as it does the rest. On 2026-12-25 the owner found it "a bit too "reverby", sound tincanny": its width and its air had been made by short delays, which ring; its cabin's own air was all in the middle pitches, as in a tin, and is now low (90 to 700 Hz); its whine, a near note, is a breath now, and half as loud.

**The Tel'tak** (`ships.rs` `TELTAK`, `teltak.txt`; 2026-12-28): the same engine, told otherwise. Made after what the owner's cut of the show has under its music ([what was measured](../../../docs/teltak-plan/sounds.md)). Its hum is a note at 40 Hz with two by it, soft noise and a faint ring, in its cabin itself and not behind its walls (`hums_within`), half of it outside; its drive is a deep note that drifts round 70 Hz (`drifts`) under a roar, louder outside; a breath of the roar stands out, half an octave wide, up to 2 kHz as it is pushed and down to 0.7 as it is eased, most while it moves (`whistles`); it is there as it hovers, louder as it is pushed, beating slowly. Its power begins with its keys, for who is aboard, and goes as in the show (the owner, 2026-12-28: "need some work still to get closer to the refs"): three small ticks, the one that starts it and two after, a roar at once, some thirty rough notes gliding up in it at their own pace, 7.4 s; down on the ground with its engine on, the roar swells and the whistle falls from 3 kHz to 0.6 (`Shot::Settles`; not at a bump: `heard/ship.rs` `OFF`, `GENTLY`); going down, a crackle, the notes and the whistles falling, the highs gone first, 7 s. Each is told band by band and note by note from what was measured (`g`, `c` in `made.rs`), the music and the screens' blips left out; turned off as it comes up, what was heard of that stops; its landing gear, its hatch and its hold's door are heard as long as they go; its screens at a change of mode. Its wings and its hold's door have no sample: made of its hatch's grit.

## What is modular

Another ship: its line in `Ship`, its `Own` and its page of notes and noise; a sound it has none of is not heard. Another sound of it: a line in `made.txt` (or notes in `made.rs`), a `Shot` with its row, its level aboard and its place, and what sets it off in `Does::heard`. How far its walls muffle: `walls`. The air: a line of `BANDS` (`air.rs`); how much of it is felt in the cabin: `TRACE`. How loud it is aboard and beside it: the rows `cabin`, `engine` and `jumper's …` of `TABLE`.

## What must hold

- Each is made whole, its two sides unlike: `each_of_its_sounds_is_made_whole_and_unlike_from_its_two_sides`; what lasts has no seam and does not come back: `what_lasts_has_no_seam_and_does_not_come_back`.
- Wide from its seat, whole from outside, heard in space: `it_is_wide_from_its_seat_and_whole_from_outside_it_in_space_too`.
- Heard once as it does each thing: `it_is_heard_once_as_it_does_each_thing`; from the cabin too: `its_moments_are_heard_from_the_cabin`.
- No start again at a change of view: `it_goes_on_from_one_view_to_the_other`.
- The air past it is louder and higher the faster it goes, in gusts, from outside; a trace in its cabin: `the_air_is_torn_past_it_outside_and_a_trace_in_its_cabin`.
- Its engine pushing is told by ear in its cabin, the air from space from outside it: `the_jumper_s_speed_is_told_by_ear` ([what is heard](what-is-heard.md)).
- The Tel'tak hums deep and round, and deeper than the jumper: `its_cabin_hums_deep_and_round`; it is heard to fly by: `it_is_heard_to_fly_by`; either's pitch glides down as it passes, with no jump, however fast: `its_pitch_glides_down_as_it_passes`, `a_note_going_by_bends_and_stays_clean`; it swells and sinks: `it_swells_and_sinks`; it rushes by: `it_rushes_by`; it is heard where it was, faster than sound not before it is there, and breaking through once: `it_is_heard_where_it_was`, `faster_than_sound_it_comes_in_silence`, `it_is_heard_to_break_through`; the sky ripped, each ship's its own: `faster_than_sound_it_rips_the_sky_each_ship_its_own`, but for who flies it: `who_flies_it_does_not_hear_it_break_through`; the jumper's song comes first: `the_jumper_sings_from_afar`; the Tel'tak rumbles, and tears, then alone: `the_teltak_rumbles_as_it_passes`, `the_teltak_tears_as_it_passes`; its keys, its doors, its wings: `its_moments_are_heard`; from one ship to another nothing is left of the first: `another_ship_is_heard_as_it_is`; its whistle, and its landing: `it_whistles_as_it_is_pushed_and_as_it_lands`; as long as it moves: `the_teltak_is_heard_as_long_as_it_moves` (`heard/ship.rs`).
- The Tel'tak is as loud as the jumper from outside: `it_is_as_loud_from_outside_as_the_jumper`.
- What is over is let go: `what_is_over_is_let_go`.

## Why so

The owner, 2026-12-24: "Jumper sounds will need improvement too"; and of the web's, 2026-12: that it should sound all the time, muffled in the cockpit and whole outside. On 2026-12-25: "Improve the wind sound of the flying jumper, and make it audible only from outside, and only very lightly from inside, if at all": in the cabin at its most speed the wind stood 15 dB over the engine, a hiss that hardly moved (0.8 dB from one moment to the next). One place in the middle was why it sounded shut in: the two ears heard the same (alike 1.0; now 0.3 hovering, 0.5 flown hard, 0.7 from behind it).

## Cost

[The sound mixer](the-sound-mixer.md#cost) has its two voices' cost. 4 MB of memory for what is made.

## State

Works; tried in an open copy (2026-12-24, world 3000: sat in it, powered, hovering, its pods out, at 1490 km/h from inside and from behind), measured from what it sends out: -33 dB hovering, -25 at that speed. Heard by the owner on 2026-12-25: "nice, but a bit too "reverby""; mended since, not heard again. Its wind made anew the same day, flown at 286 m/s over world 500: from its seat its cabin alone over the surf below, from outside, with its engine, 82 dB a side where the wind of the place is 59; not heard by the owner yet. On 2026-12-28: "make the wind in external camera quieter, and the engine sounds (for the jumper too) a bit more loud": 9 dB less, 3 more. Each going by, flown in an open copy (2026-12-28, world 28) over one who stands at the gate: from -39 dB to -25 for the jumper; the Tel'tak at -15 at its nearest, 9 dB louder than before its rumble, its tearing and `CUTS`; not judged by the owner's ear yet. Faster than sound (the same day, the jumper let go at 382 m/s just short of that gate, twice): silence, then from -47 dB to -11 at once, and nothing of it for who flew it; the Tel'tak's in recordings alone. A ship left with nobody at its controls slows under that speed in a few seconds, so till others fly by, one seldom hears it. The door between its two rooms makes no sound.
