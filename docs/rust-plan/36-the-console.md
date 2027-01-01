# The console

Asked by the owner on 2027-01-01: "Can we have an in-game "console" to input commands, and would that actually be useful to for example, toggle dev mode?", then, of what was
proposed: "Yes, but hand that job to Tool - Ascended Editor"; and the same day: "Also those commands could tie up well with the DG we have for testing purposes". By Tool - Ascended
Editor.

## What it is

- The key left of 1 (² on a French keyboard; by its place, not its letter) opens a line at the bottom of the screen; the key again, or Esc, shuts it. It is one of the player's own
  keys, set on the Controls page with the others. While it is open no key reaches the game.
- As one types, the commands that fit are told over the line, only those that can be done where one is, and **Tab completes, as in a good terminal** (below).
- What a command answers is told over the line.

## Completion

The owner, 2027-01-01: "The console terminal should have proper autocompletion in mind with Tab, contextually ofc, like if I enter "dia" and press tab it can write "dial" for me, then I input a seed if I want, OR a planet name like "P4X" and it'd list me the P4X planets that exists etc, need to be intuitive, inssipire yourself from linux terminals like oh my zsh etc".

- **Tab** writes all that is certain: `dia` becomes `dial `, `p4x6` becomes `P4X-6`. Where several are left, it goes through their list, Shift+Tab or the arrows back and forth, each written in the line as it is
  lit; typing goes on from it, Enter does it, Esc gives back what was typed.
- **The list** is of what can follow there: the address book's worlds after `dial`, the show's after `world`, seats after `be`, the sky's bodies after `near`, `on` and `off`. Each with what the game says of it. A list longer than
  its place scrolls, its count told.
- **Found as it is meant**: no care for capitals, dashes or quotes; by the beginning of the name, of a word in it, of its code (`P4X-636` is Velona), then anywhere in it. A code works as the name does.
- **The rest in grey** after what is typed: the last line given that begins so, else the likeliest; the right arrow takes it.
- **The up arrow** goes through the lines given before that begin as what is typed; on an empty line, all of them.
- **The first word's colour**: green, a command; amber, none begins so.
- In our own builds the driving tool's orders are in the list too.

## One set of commands, for the console and the driving tool

A command is read and done in one place (`desk/src/commands/`): the console gives it a line typed, the driving tool a line of its list. What one learns to do, the other can. What acts on
the world itself is a command, in every build. What needs a hand or a file (`key`, `click`, `walk`, `look`, `shot`...) stays the driving tool's, in our own builds alone, and **there the
console takes it too**: `find "a lake"`, `fly to "the gate"` or `do` what a session's list does, typed by the owner in their own game.

| In every build | What it does |
|---|---|
| `help` | the commands there are |
| `dev on`, `dev off` | the developer's panel (F3) and its keys, remembered on this computer |
| `world 643809` | another world, by its number or its name |
| `respawn` | the game begun again, as by the pause menu |
| `go 25.9,41.3 60` | over a place of the world one is on, so high |
| `near "4b" 3` | by another body of the sky |
| `be "the pilot's seat"` | put in a seat, or before the gate |
| `hour 18` | the hour where one is |
| `weather off` | the clouds away, or back |
| `dial Chulak` | the gate here dials that world by itself. (The driving tool's own `dial` walks to the DHD and presses its keys, as a player does: there, `dial Chulak at once`) |
| `land` | the ship one flies stood on the ground under it; flying free, one is on foot there. (The driving tool's: `land at once`) |

## What goes from a player

- That the console was used, and which command, by its name alone: never what was typed. So nobody hunts a bug that a command made.
- **Where one is goes from a player as before**, every ten seconds, dev mode on or not: how often it is written is by the build, not by dev mode.

## The steps

**For 0.2.2** (the owner, 2027-01-01: "That'll make it into 0.2.2"): merged and told to `browser` before its commit is chosen.

| Step | What | State |
|---|---|---|
| CO1. The commands out of the driving tool | The orders that act on the world itself in a folder of their own, in every build; the driving tool does them from there | Done, 2027-01-01 |
| CO2. The line | The key, the line, what fits it, the lines before, the answers; no key to the game meanwhile; Tab as in a good terminal | Done, 2027-01-01 |
| CO3. Dev mode by a command | Off in a player's game until `dev on`, remembered; its F keys do nothing without it | Done, 2027-01-01 |
| CO4. Told in a run | The console's use in the run's log; where one is written by the build | Done, 2027-01-01 |
| CO5. The driving tool's orders, typed | In our own builds the console takes every order of the driving tool | Done, 2027-01-01 |
| CO6. Tried | In an open copy of our build, and of the game as a player has it | Done, 2027-01-01 |

## The developer's panel, mended

The owner, 2027-01-01: "Can you improve  the f3 dev menu too? it has some bugs". Seen in its code and on pictures of it, to mend:

| Step | What is wrong | How it will be |
|---|---|---|
| DP1. True in space | By a moon 193,000 km off it told "sun 30° up, rain", the gate 15,368 km away and the height over a sea | In space: the nearest body, how high over it; no weather, sea or gate |
| DP2. The right ship | The Tel'tak is told as "the jumper" | By its own name |
| DP3. Nothing off the screen | Its lines are never counted but beside the options: with many of them, or a small window, its buttons go under the screen | Its buttons always there; the costly parts of a frame left out first |
| DP4. Smaller | Five graphs, a row each, those of the memory empty to the eye; figures that go on a second line and back, the rest jumping | Each graph beside its figure, by its own least and most; a row each |
| DP5. Buttons that tell | None shows whether it is on | Lit while on: glow, levels, no HUD, waiting for the screen. What a key did is told in the panel, where it went to the terminal alone |
| DP6. Readable | The HUD and a bright ground show through its words | A darker ground |
| DP7. One hour | "hour 0.12 at the gate" and "07:57" here | Both as a clock tells them |
| DP8. Whole in a player's game | With `dev on` there, what F would do, the gate, the seat and what the world waits for are left out | There too |

Built, 2027-01-01, every step of it, and looked at: on foot, in the jumper and the Tel'tak, in space, in a small window, in a player's game; for 0.2.2 if it is ready in time.

## To settle

- **Playing together** ([23](23-playing-together.md)): a friend can find the console; alone that is fine. Before any playing together it is locked there, or one player's `hour` is
  everybody's.
- **The game in a page** (/galaxy/play): the same game, so the console is there too, its dev mode remembered by that browser. Not settled with the owner.
