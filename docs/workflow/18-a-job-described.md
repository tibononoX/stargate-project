# 18. A job described, not scripted

Part of [sessions side by side](../WORKFLOW.md). The owner, 2027-01-01, of a run that showed a meadow for a beach: "sessions trying to open a copy and taking a whole slot to picture something, doing the full
run, only to realize it was all wasted because the view wasn't showing what it was supposed to show. This needs to be prevented"; and of a command that never opened the game: "maybe sessions should have a clearer
plan of what their job is supposed to do, and structure it better to avoid doing it by feel". The design below was agreed the same day ("Build it").

## The job's file

Write what the job is to do in `<folder of yours>/surf.job`, then ask for it, in the background, from your checkout:

```
node F:/devWeb/stargate-react/scripts/job.mjs F:/devWeb/stargate-build/<name>/surf.job --who=<name>
```

```
for: the surf on the beach of world 3000, four minutes
tests: desk:sea
build: desk
world: 3000
options: --size=1920x1080
show:
look surf.png "a beach" at 13        # shows "the sea" "sand"
look low.png "a beach" 2 m at 18.5   # shows "the sea" "foam at its edge"
```

- `for:` what the owner reads, last how long it should take. `tests:` as `rustTests.mjs` takes them, run first. `build:` `desk` (the game: what is taken when nothing is said and there are pictures), `ascended` (the
  editor) or `none`. `options:` the game's own or `drive.mjs`'s. `show:` from there to the end, the orders of the open copy ([driving an open copy](../../rust/docs/recipes/driving-an-open-copy.md)).
- The script is made by `scripts/job.mjs`, in `surf/` beside the file with the pictures, always the same way: each step only once the one before has passed, the game built by the job itself, so never an old one.
  `--made` shows it and asks for nothing. Your build folder is found by itself.
- All that is wrong in the file is told at once, in a second, before any place is taken.
- A timing, a run with no list (`--views=`, `--pops`), a search with no window: by `turn.mjs`, as before.

## What every job is asked, however it is written

`turn.mjs` looks before it takes a place in line (`scripts/turnReady.mjs`, `scripts/turnList.mjs`); what is wrong is told at once, "NOT RUN, and no place taken in line".

| It looks at | And says |
|---|---|
| **Each picture of a list** (`look`, `film`, `shot`) | **What it must show**, at the end of its line: `# shows "the sea" "sand"`. Every build there is takes it, as a remark. Things one sees in the picture, not what one hopes to learn |
| The hour | `at 13` in the line, `hour 13` before it, or `--hour=`: none said, it is as likely night |
| The world | `--world=`, or a place that names it |
| The build folder | Not named: the one you built in most of late, told to you. None known, and the game is to be built: refused |
| A build whose failure goes unseen, the game opened after it | `cargo build … \| grep …` then `--open=`: the game of **before** is opened. Mend: `cargo build … > build.log 2>&1 \|\| { grep -A9 "^error" build.log; exit 1; }` |
| The command, its script, its list | A file that is not there, a command quoted as one word, a script with a slip in it |

Once the job has ended, it tells again what each picture must show. **Look at each for just that, and say a miss as a miss**: a picture without its subject answers nothing, neither "it is mended" nor "it is not".

Not asked: of the editor's pictures, the hour and the world; of `--before=`, where pictures of before are kept already (they are found again by their own lines); of a list whose name the script keeps in a variable, or writes
itself. `--unchecked` goes by all of it but the build folder: for an order newer than your build, never for a picture that says nothing.

**A place**: by what it is (`look a.png "a beach"`), not by coordinates of some days ago: the land moves, and 283 of 452 looks were aimed at bare coordinates, a quarter of the misses at a place that had nothing of the kind any more.

## What was counted

Three days to 2027-01-01, 16:30, from the turns' record and the sessions' own words:

| | |
|---|---|
| Runs whose pictures missed their subject, as told by the sessions | some 35 (so at least that): night or a wrong hour; turned the wrong way; nothing of the kind there; something in front, or the eye in rock or cloud |
| Jobs that failed within two minutes of their slot | 190 of 2,618, after 37 hours in line in all; for some it is the code or a test, which is what a job is for |
| Of them, `drive.mjs` not told the build folder | 9 |
| Jobs in which a build that failed would have gone unseen before the game was opened | 29 among the scripts still there; the pictures of three are known to have shown the old game |
| Lists of orders that used `find`, `what`, `expect` | 5, 4 and none of 190 |

To be counted again about 2027-01-04, the same way.

## The steps

| | What | Who | State |
|---|---|---|---|
| JD1 | Every job looked at before it takes its place: this page's table | Tool - Overview app | **Built** (2027-01-01) |
| JD2 | The job described: `scripts/job.mjs` | Tool - Overview app | **Built** (2027-01-01) |
| JD3 | Each `look` and `shot` says by itself what it shows, by shares, and warns: night, the eye under water or ground, a picture black or of one colour | Tool - Ascended Editor | Agreed |
| JD4 | `shows` checked by the game itself: that view fails at once, the list goes on | Tool - Ascended Editor | Agreed |
| JD5 | `--scout=<list>`: its places sought with no window and no card, before the line; then called by `turnReady.mjs`, one at a time, after everything else on the computer | Tool - Ascended Editor, then Tool - Overview app | Agreed |
| JD6 | Places that are good, shared as lines of `rust/looks` ("a beach" at 13, what it shows), never as coordinates | Tool - Ascended Editor | Agreed |
| JD7 | Counted again | Tool - Overview app | About 2027-01-04 |

Even then not caught: trees in front farther off, a moment missed by a second, a model that looks wrong.
