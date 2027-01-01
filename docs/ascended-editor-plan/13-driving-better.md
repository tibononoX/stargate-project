# The Ascended Editor, part 13: driving by orders, its shortcomings mended

Part of [ASCENDED_EDITOR_PLAN](../ASCENDED_EDITOR_PLAN.md). What comes after [part 08](08-driving-by-goals.md), whose orders all stay. Written 2026-12-29 by Doc - Research and
plans, for Tool - Ascended Editor, which keeps the tool. **Agreed, all seven steps (the owner, 2026-12-29: "Build all seven"). All seven are built, DG12 and DG13 after them; DG14 to DG16 are to do (the owner, 2027-01-01: "Build it").**
Kept true from here on by Tool - Ascended Editor.

## What the owner asked (2026-12-29)

"Make a little plan to improve/fix most of the issues our current Drive by Order system has for sessions to test their stuff / I think there are many shortcomings and we need to
mend them to make the testing more efficient, more commands or new systems to facilitate the session's testing work"

## What goes wrong today

Counted in the sessions' own records since 2026-12-25 and in the turns' since 2026-12-26 (`done.jsonl`). Sessions cut most answers short before reading them, so what is counted
in the answers is the least there was.

| What | How much | Mended by |
|---|---|---|
| **One wrong order throws the rest of the list away**, pictures that had nothing to do with it too | some 93 lists stopped, of some 550; some 1,300 orders never done, for 133 that went wrong | DG5 |
| **It refuses what it could do**: the view turned or a thing faced from a ship's seat (23), a place asked for from a seat (7), a name borne by words and by a button (6) | a quarter of what goes wrong | DG5 |
| **A list begun again is another place in the line** | 6 minutes in the line, half the time (13 on average), then 23 s until the world is in | DG5, DG7 |
| **Four to six lines for one picture**: the place, the hour, a wait, the place again, a wait, the picture | 313 places and 201 hours typed for 345 pictures, in the lists still kept | DG6 |
| **"Settled" is not all in**: ships are not waited for, so sessions add `wait 2` or `wait 3` by guess | 278 such waits | DG6 |
| **Each session writes its own script** to build, copy the game, open it, run its lists and cut the answers | 508 of 691 turns; 627 of 897 commands cut the answer | DG7 |
| **Before and after is done by hand**: two builds, two runs, pictures under two names | 75 commands | DG7 |
| **Places kept go stale**: the land moves, and a savanna stands where the badlands were; the tools that find places are programs apart, each to be built | not counted; several sessions say so | DG8 |
| **A picture does not say what is in it**: which ground, plant or slope that is | not counted | DG8 |
| **Checks are pictures**, where a word would do, and nothing is kept for the next one: each list is written anew | 668 pictures; 69 lists, in the sessions' own folders | DG9 |
| **Flying is by dead reckoning**: Space held 2.5 s, a wait, a look (DG4 was never built) | 79 commands | DG10 |
| **Most of an order's time is waiting for the world to be in** | 85 minutes of 139 | DG11 |

What works and stays: goals (`sit`, `dial`, `through`), answers in words, `--do`, a copy that closes by itself, silent and behind the owner's windows.

## The steps

Hours are of a session's own work, not counting the wait for a turn. Each leaves every order of today working, and changes the recipe
([driving an open copy](../../rust/docs/recipes/driving-an-open-copy.md)) in the same commit, or nobody will use it.

| Step | In plain words | Hours |
|---|---|---|
| DG5 | One wrong order loses only its own picture; fewer refusals; short answers | 2 to 3 |
| DG6 | One line, one picture: place, hour, weather and all | 2 to 4 |
| DG7 | One command to build, try, and lay before beside after | 2 to 4 |
| DG8 | `find` a place by what it is; `what` tells what one looks at | 3 to 5 |
| DG9 | Checks in words, lists and moments kept for all | 2 to 3 |
| DG10 | Fly by one order (DG4, both ships) | 2 to 4 |
| DG11 | Shorter waits, measured first | 3 to 5 |
| DG12 | A copy opens where its list begins, not at the gate; beside any moon or planet by one order | 1 to 2 |
| DG13 | The "before" pictures taken once and kept by the tool itself (ND1 of [workflow 17](../workflow/17-nothing-done-twice.md)); built, 2026-12-31 | 1 to 2 |
| DG14 | Every picture says what it shows, and warns by itself | 3 to 5 |
| DG15 | A look says what it must show; wrong, it fails at once | 1 to 2 |
| DG16 | The places of a list sought before any slot is taken | 2 to 4 |

16 to 28 hours. **DG5, DG6 and DG7 first** (6 to 11): they mend what costs the most, and need nothing of the others. DG8 to DG11 can come in any order.
Each is handed over as it is finished, so that the sessions have it at once.

### DG5. Nothing lost to one wrong order (built, 2026-12-29)

As written below, but for this: `hour` and `weather` hang on nothing, so they are done though they lie between; if the world itself was not reached (`world`, `spot`, `through`
failed), only what names a world begins anew, or a picture would be of the wrong one; the editor's `wormhole`, `ground`, `sound` with their words begin anew too. The ship is turned by its stick in
the air; standing, one's head is, by free view.

- **After a wrong order, on to the next that begins anew**: `world`, `spot`, `go`, `be`, `respawn`, `look`. What lies between is left, as it hung on what failed; the rest is done.
  The list still ends as wrong, and says so first: "4 of 5 done; the third not: no way to the ramp". A list that is one long walk (`stop at the first`, its first line) stops as today.
- **`wrong.png` one for each failure** (`wrong-2.png`), or the second would lie over the first.
- **`turn` and `face` from a seat**: done by the mouse as it acts there, the head turned or the ship by its stick, till the view looks where it was asked.
- **`spot` from a seat**: up from it first, by itself, and told.
- **A name that both words and a control bear**: the control. Two controls: refused as today, each with its row.
- **A control not there yet is waited for** some seconds; not found then, the answer gives the names nearest to it.
- **Written as sessions write it**: `turn 90`, `hold W 6` (the same as `key W 6`), `point 800 450`, `go 10.4 84.9`, `help`.
- **`wait settled` out of time goes on**, the picture's line saying what was still missing, but where the list says `wait settled or stop`.
- **Short answers by themselves**: what failed, what was asked for (`here`, `screen`, `expect`), the pictures, one line of sum; the whole of it in `answer.txt`. `--whole` for today's.

**It ends when** a list of five looks, its second made wrong on purpose, gives the four others and says which failed, in under ten lines.

### DG6. One line, one picture (built, 2026-12-29)

As written below, but for this: what is not said is not "as it was" but the plainest (1.7 m high, level, north; the weather clear; only the hour stays), or the same line would give another picture
after another list. The wind too stands at one moment for a picture, but for a gate at work, and blows in a film. A thing by the gate is found from anywhere on its world. The edges' smoothing is
begun anew as a picture is to be taken (`Smooth::begins`): the same line twice, tried, is the same picture to the last pixel. In the editor, a look at a place is the World view's; the other views' eye goes round their own spot.

`look k1.png "20 76.806N 23.375E" 30 m north down 16 at 13 clear`: the place, how high, which way, the hour, the weather; gone to, settled, taken. What is not said stays as it was.

- **From a thing**: `look a.png "the jumper" from 20 m left`, `"the gate" from 8 m behind`, `"the DHD"`; the eye put on open ground there, in sight of it, or it says what hides it.
- **Several at once**: `hours 6 13 19 22`, `from 5 20 100 m`, `round 4`: a picture each, on one sheet with their names.
- **In time**: `film a.png 8 every 0.5`: eight pictures half a second apart on one sheet, for what moves (a walk, a wake, a flare, a pop).
- **The same light each time**: the hour held and the weather clear unless asked, so that no "before" is taken in the rain.
- **Settled means all**: the ships and their marks waited for too; and one placing enough. Why sessions place the eye twice: its height is set by the ground first read there, that of a coarse piece
  of the land; the fine ones come in seconds later and the ground moves under it. So a look measures again once all is in, and puts itself right (`Over::levels`).

**It ends when** four looks that take 24 lines today take four, with no `wait` among them, and the same list run twice gives the same pictures but for what moves by itself.

### DG7. One command to build, try and compare (built, 2026-12-29)

As written below. Tried on the same game twice: 0.1 to 0.3 % of a picture differs from one copy to the other, faint specks along leaves, so pairs no further apart than that are told as alike
(`tools/paired.mjs`, `ALIKE`). `--keep=<name>` keeps one build, the last one kept let go of.

`node tools/drive.mjs <folder> --build --do=<list>`, in a turn: built in one's own folder, the game copied aside (so that the next build may begin), opened, the list done, closed, the
short answer. A build that fails gives its errors alone, and opens nothing.

- **`--before=<.exe>`**: the same list in both, one after the other, the same clock and options; one sheet, before beside after, and for each pair how much of the picture differs, and
  where. Pairs that are alike are said in a word and not laid out.
- **`--keep=before`** puts today's build aside under that name: one a session, as the disk is short.
- **Several worlds in one list** need no new start (`world`, `look`): the recipe says so, as many still start once a world.

**It ends when** a session's look, from its code to a before-and-after sheet, is one command and no script of its own.

### DG8. Find it, and say what it is (built, 2026-12-29)

As written below, but for this: no cave is found yet, as the land has none where its rules can be asked (World - Better land's are on their way: a cave is then one more name in `finds/said.rs`). `find`
puts no eye anywhere, it tells; `look a.png "a lake"` finds, goes and takes. Where none is found in 4.5 s it says so, with what its world is made of: for a small ground (a beach, a bog)
that is "not found", never "there is none". Swamp woods stand by great fresh lakes alone (no small lake lies in a warm land today): on some twenty of the test
worlds, 3000 among them. A river's asked width is met by the nearest to it found, and that is said. Tree and stone names are the forest's own
(`grown::kinds`): `find "a birch"` where no birch grows gives the names of what does.

- **`find "a lake"`**, `"badlands"`, `"a volcano"`, `"a river" 5 m wide`, `"snow" steep`, `"a birch"`, `"the nearest cave"`, `2` for the second: where it is, told as a `spot` that can be
  pasted, and the eye put before it. By what the world itself holds: its covers, its waters, the sights the jumper tells of, where the forest places its kinds.
- **`look a.png "a lake" ...`** takes the same names: a list that says *what* it looks at is never stale when the land moves.
- **`what`** (or `what 812,300`, a place of the view): the ground's kind and its neighbours, height, slope, water and its depth, the plant or stone by its name, how far, the ship's part.
- It joins the search of `world/examples/spots.rs`, `waters.rs`, `plants.rs` and `desk/examples/sights.rs`, which stay for counts. The maps' one store of places
  ([plan 31](../rust-plan/31-the-maps.md), MP1) reads the same things: whoever comes second uses the first's.

**It ends when** `find` answers in under 5 s for each of 32 covers on a world that has it, and says so where none is.

### DG9. Checks in words, lists kept

- **`expect "the ramp" down`**, `expect "speed" over 50`, `expect "Saved"`: right or wrong, by the names and figures `here` and `screen` use. Wrong, it counts as a failure, with a picture.
- **`keep "aboard"`, then `back "aboard"`**: the moment put back in the same run: place, look, seat, ships, gate, hour. So ten tries of one thing need its way there once.
- **`do "aboard"`**: another list's orders, from the shared folder `rust/looks/`: one short list for each main thing of the game (boarded and lifted off, a world dialled and gone through,
  a landing, a swim, a cave, the menus). A piece that changes one runs its list; its session keeps it true.

**It ends when** six such lists are there, each under a minute and passing by its words alone, no picture looked at. They take the place of no test.

**Built, 2026-12-30.** The six: `boarding`, `landing`, `teltak`, `dialling`, `walking`, `menus`, 11 to 39 s each. No swim nor cave: the game has neither yet; whoever builds one adds its list. The
world one is on is a state too (`expect "the world" "Chulak"`). A name of its own now wins over one a bar or a field takes from the words beside it (`click "Audio Tuner"` found two). Kept moments
hold neither the menus, nor the HUD's pages, nor the tracks on the ground.

### DG10. Fly

`fly up 200`, `fly to 25.9,41.3 500`, `fly to "the gate"`, `land`, `hover 8`: by the ship's own stick and throttle, its guards on, the jumper and the Tel'tak; done when it is there and still, or
says what stopped it. It is part 08's DG4, asked for by nobody then; the ships' work has flown by held keys since.

**It ends when** each ship goes from the gate to a place 20 km off and down again by one command, nothing struck.

**Built, 2026-12-30** (`desk/src/driven/flies.rs`). The jumper 24 km off in 94 s and down in 12; the Tel'tak 18 km off in 130 s, down in 56 from 80 m, back to the gate in 151 and down: one list,
nothing struck. Far off, the game's own approach brings the ship in, as for a player who picks a place and lets go; under 900 m it is hovered. Its throttle goes to its notch, three quarters. By
the place the order takes the ship back: the approach goes by the world's whole map there, and set the jumper on the ground (ticket 235).

### DG11. Shorter waits

First measured, in a timing: what `wait settled` waits for at twenty looks, piece by piece. Most often it is the grass, the far trees and the land's pieces that come last. Then, of these, what pays:

- **The next look made ahead**, while this one settles and is taken: the list is known.
- **Only what the picture sees** waited for: no far trees for a picture of one's boots.
- **Looks taken in the order that travels least**, where the list does not say otherwise.

How much it saves is a guess until measured; one wait takes some 12 s today, so a third less would be 4 s a picture. Debug - Optimization helps if the cause is in the loading itself.

**Built, 2026-12-30, by what the measure said.** Nineteen looks of one list, world 3000, each time the game's own in a timing:

| | Before | Now |
|---|---|---|
| Places nothing is kept of yet, as nearly every session's are | 277 s | 119 s |
| The same places seen before | 92 s | 55 s |

- **Watched by nobody, a wait goes at the loading screen's pace** (`Flown::hurry`): all the jobs' threads, as much a beat as is ready. As one plays, each beat makes a little, so that no frame is late: a wait by order had
  gone by that too. The clouds, which fade in over 1.5 s, are there at once.
- **Only the woods the picture may hold are waited for** (`Haste::OneView`, `Spread::only`): what stands on some 1,700 tiles all round is worked out at 30 ms each, and was two thirds of a first visit. The rest comes as one plays.
- **A place is sought by how much ground is read, never by the clock** (`finds::BETTER`): on a busy computer the same order had found another mangrove, and a before and an after may not differ by that.
- The whole answer tells what each thing waited for took, a line under its order.
- **Left out**: the next look made ahead, and an order that travels least. A look is some 6 s the first time and 3 after: they would cost more to build than they save.
- **Found by it, a fault of the game's own, mended**: what lies near (bushes, stones) had no shadow where it came in after the trees and the eye stood still; the slow waits had hidden it.

### DG12. Begun where the work is

The owner, 2026-12-30: "It'd also be great if DG could start the game at specific places instead of the normal spawn / I often see a session spawning at spawn, telleporting into a jumper, then fly it
out to space only to check a little thing / It's wasting a lot of time".

Of the last 46 lists still kept, 32 waited for all that is round the gate of world 3000, then went to another place and waited again.

**Built, 2026-12-30**, and tried in open copies (a list begun straight on World 20 by a lake; a ship and the free camera by 4b, and by planet 3):

- **A copy opened for a list (`--do`) opens at that list's first place**, by itself: `world`, `spot`, `go`, `look` or `find`, with nothing before it but waits, an hour or the weather (`driven/begins.rs`, told by
  `--reads`; `begun`, `tools/drive.mjs`). Whoever gives `--at`, `--spot` or the like has their own way. A list that begins at the gate, or in a ship's seat, begins there as before.
- **`near "4b" 3`**: three of its radii from the middle of any body of the sky, on its lit side, looking at it: the free camera, or the ship one sits in, going as that body goes (`driven/skies.rs`). `here` names the bodies
  from a ship's seat in space too, and `face` turns to them.
- **`be` from one ship's seat to another's** left one sitting in the first, headless, in every picture after (World - Plants, 2026-12-30): mended.
- Found by it: a ship by a moon nearer than 30 of its planet's radii gains the planet's turning as its own speed when a world takes over: the game's own, ticket 240 (Game - Spaceships). `near` puts a ship so that it does not meet
  it from world 3000; from one near moon straight to another it still does.

### DG13. The "before" kept by the tool (built, 2026-12-31)

Agreed by the owner on 2026-12-30 ("Do them all": ND1 of [workflow 17](../workflow/17-nothing-done-twice.md)). Built as below (`rust/tools/before.mjs`, `rust/desk/src/driven/apart.rs`), but for this: a stretch hangs on its world and
the weather alone where it puts the eye itself, no hand has done anything before it, and its hour is its own or the clock's; else on **all** before it, and it is taken again with it. So the hour is
never carried over by guess: one says it in the look (`at 13`). A picture the old game did not give is tried for twice.
Tried on 2026-12-31: six looks on two worlds, the old game opened once; a look more, it was opened for that one alone, 20 s; the same again, not at all. What was thought out:

- **Where**: `both` in `rust/tools/drive.mjs` opens the two programs and empties both folders of pictures at each run; `opened`, `begun` and `apartNamed` serve it; `compared` in `rust/tools/paired.mjs` takes two whole folders.
- **What is kept**: in `<folder>/before`, beside the pictures, one file with the program (its path, and a sum of what is in it), the options without `--who`, the clock (`--now`, which later runs are given), and
  for each stretch of the list its lines, its pictures and the day they were taken. So the same `<folder>` is named each time. The program itself may be gone, as long as no picture is missing.
- **A stretch**: from one line that begins anew to the next, by the game's own rule (`Order::begins_anew`, `rust/desk/src/driven/orders.rs`). Taken with it, and part of what must be the same: the lines before the
  first of them, the last line before it that names a world if it names none (`moves_world`), and what lasts from one stretch to the next (`hour`, `weather`, `worn`).
- **What is opened**: the old game for the stretches not kept, those alone, by the kept clock; another program, other options or another clock, all of them, with the reason told. A picture the old game could not
  take is remembered so, or it would be opened for it at every run; one never opened (somebody times, a copy is open) is not.
- **`compared` told which pictures are this list's**: those kept for another list would be told as "before alone".
- **Cleared**: `<folder>/before` deleted by its session once the piece is merged (workflow 4); deleted earlier, it is taken again.

**It ends when** the same short list run twice opens the old game the first time only, one line added opens it for that line alone, and [the recipe](../../rust/docs/recipes/driving-an-open-copy.md)'s "Before and after" says so.

### DG14 to DG16. No picture of the wrong thing (to do; after the F3 panel and the editor's window)

The owner, 2027-01-01, to Tool - Overview app, which passed it on: runs that take a slot and show the wrong thing are to be prevented, "maybe with a better DG tool, see with Ascended Editor"; then, of
what follows, "Build it". That session has the jobs' side (`scripts/job.mjs`: a job described; each job checked before it takes its place in line); this one the copy's.

Counted in the lists still kept of the last three days, 190 that take pictures: 452 `look`s, 283 of them at bare coordinates; 101 lists with `shot` and no `look`, 18 of these with no hour; `find` in 5,
`what` in 4, `expect` in none. Some 35 pictures told as having missed: night, the eye turned wrong, nothing of the kind there, the eye in rock or cloud, something in front.

- **DG14, said unasked**: each `look` and `shot` tells in one line what it shows (the ground's covers, water, sky, by their shares of the view; the nearest thing; the sun's height) and warns: night with no
  hour asked, the eye under water or ground, a picture nearly black or of one colour. By rays over the ground as `what` casts one, and by the picture read back. What it costs a view is measured first. The
  eye is never moved from a place somebody named without saying so.
- **DG15, `shows "sea" "sand"`** after a `look`: not in view, that look has failed, at once, with what is there instead; the list goes on.
  The jobs' side writes it in every list already, as a remark (`look surf.png "a beach" at 13 # shows "the sea" "sand"`; Tool - Overview app, 2027-01-01): read there too, after `look`, `film` and
  `shot`, so that no list is written again.
- **A beach is looked at along its shore** (the first job by it, world 3000: the place right, 8.441766S 77.721269E, the picture nearly all sea, its edge in a corner): land and sea both in view. And `what`
  just after it said "no ground that way" over that sea: to be seen why.
- **DG16, `--scout=<list>`**: the built game reads the list as `--reads` does, and seeks its places with no window and no card: there or not, where, its hours of day; a line for each fault, an exit code. Called
  by the check before the line, one at a time.
- **No book of coordinates**: they go stale as the land moves. Lines that find good places are shared (`rust/looks`, done by `do "…"`), the scout telling which no longer hold.

**They end when** a list of five looks, one on a meadow asked for as a beach, one at night, one under the sea, tells these three wrong by itself, before its turn where the places alone tell it.

## Asked since

- **The editor's window moved by hand while a session drives it** (the owner, 2027-01-01: "when a session opens the AE for testing purposes, I can't drag its window to move it"): its heading moves it, its edges size it, its three put it away, over the whole screen or shut it, a tab's window out too; nothing else of it hears that hand, and no order moves it. Built, 2027-01-01; the owner dragged it themself: "it works"; handed over the same day.

## Left out

- **A live picture, finer keys, a page in a browser**: dropped before, with reasons ([part 08](08-driving-by-goals.md), [part 07](07-driven-while-open.md)).
- **One copy shared by several sessions**: each tries its own build.
- **Frame figures from a driven copy**: a timing's alone, as the owner has it.
- **A list that writes itself from the owner's play**: a run's `spot` does the needed part already.

## What the owner chose

All seven steps built (2026-12-29: "Build all seven").
