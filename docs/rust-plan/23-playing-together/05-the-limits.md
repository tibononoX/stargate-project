# 23, part 5: what would limit us

Part of [playing together](../23-playing-together.md). Marks: **[C]** our code; **[D]** our docs; **[R]** a page read ([part 6](06-how-others-do-it.md)); [M] a guess. Nothing was measured for this
plan: what only a run can tell is said to be so, and is a step.

## 1. Does everyone truly get the same land?

| What | Made by | The same on two machines | What it means for two players |
|---|---|---|---|
| A world's facts, its map, its orbits, where its gate stands | The processor, 64 bits, our own sums, but in three places of its orbits [C] | **Not sure between a desktop and a page**: `rules/src/orbits.rs` takes the machine's own `atan2`, and the world's `orbit` that comes of it is read by its climate ([part 1](01-what-holds-today.md), promise 3). Between two desktops it hangs on Windows' own sums, which we do not hold | Once that is mended (its ticket), a world and its hour are one. Until then its climate, and the land after it, may differ in a last bit |
| The ground stood on, landed on; trunks, stones and stumps that stop one | The processor, the land's rules as Rust | Yes by its build, once the leak above is mended; **never tried desktop against browser** | Each player's feet are set by his own machine, on the same ground. A landed jumper rests alike for all |
| The land as drawn | The card, the same rules | To 0.2 mm on average, 6.4 mm at the most; a crater at its cell's edge 34 cm, one point in 100,000 [D] | Another's foot may show some millimetres in or over my ground. At a crater's lip, rarely, a hand's width or more |
| The land drawn far off | The card, coarser with distance | No: each eye has its own levels | A player far away may stand a little in or over the land I draw there. **How much is not known**: to be looked at with two copies |
| Grass, flowers, far trees | The card | "To a hair" [D] | Nothing is told about them |

- **Two builds are two lands.** A rule of land changed between two versions moves the ground. The page of the site is always the newest; a desktop program may be older. So the first message carries
  the version and a sum of the land's rules, and **the server refuses to put two that differ together**. The desktop program must then say that it is out of date.
- **We need the land the same, not play.** Since each machine has the last word on its own body, a last bit's difference in how a step or a landing is worked out harms nothing. Only layouts that send
  asks alone would need more ([part 2](02-the-layouts.md)).

## 2. Places, over a planet and between planets

- From a planet's middle, 64 bits hold a place to better than a hundredth of a micron [D]. Sent as a cell of the planet's cube and millimetres within it, 12 bytes say any place on any world.
- **Away from the gate the chart is each player's own** (past some 2.5 km from it, laid anew every 1,500 m [C]): nothing told on it may be sent.
- High up and between worlds a jumper is told from the middle of the body that holds it, in that body's turning frame [C: `sim/src/aloft.rs`, `space.rs`]. When another body takes it, the pilot's
  machine says so once, with its place told anew there, and those who follow it change their list of who is here.
- **A planet turns**: a jumper still among the stars moves in its planet's turning frame. Carried forward by its speed alone it would drift from where its pilot has it; carried forward in the frame its
  pilot flies it in, not. One line of care in the step that does space.

## 3. Two players apart

- **On different worlds**: each is in his world's list; neither is told the other's moves. Both are told who is where, and the state of the gates they stand by.
- **A loading apart**: a world is made in seconds on a desktop and in over a minute on a first visit in a browser [D: [in the browser](../17-in-the-browser.md)]. Who crosses a gate is in the
  wormhole until his own machine has the world: the others, already there, see him step out late. Nobody waits for anybody else's machine to play on.
- **From world to world by ship**, with no cover: the pilot's machine makes the next world ahead, as today. Each passenger's must too, from the ship's path: **a slow passenger would see the next
  world late, or not yet whole**. The game already shows what is ready and never waits [C: `desk/src/switching.rs`]; what that looks like for a passenger is to be seen.

## 4. How many others a frame bears

**No figure of what a person or a jumper costs a frame is in our docs.** What is there:

- A figure is some 14,000 corners and 28,000 triangles, 41 joints, and a search for his next motion several times a second among 7,500 recorded moments [D: `docs/systems/the-person.md`].
- The jumper is 99,000 triangles near and 13,100 far, with a picture for its sun of 2,048 points a side made again when it moves [D: `docs/systems/the-jumper.md`].
- By a gate the whole pass of things, the person in it, took 0.41 ms without its grass [D: `docs/systems/grass.md`, 2026-12-22].
- **The card is given one person today** [C: `draw/src/person.rs`]: drawing a second is work to do, not a setting.
- The 2D game draws 24 at the most.

A guess: eight people and four jumpers in view cost little beside the land (17 to 20 ms a frame on a heath or in a wood on 2026-12-23), the jumpers' sun pictures the most. **The plan's first
step measures it** for people (one, four, eight and sixteen in one view), and TG15 for each jumper more (one, two, four and six).

**The owner's "no limit"** (2026-12-24) is who may meet whom: every signed-in admin, all on one world if they wish. What a frame shows is still the nearest, up to what those figures
allow, and the server keeps its own caps (section 5; TG6).

## 5. The server: a small machine shared with another site

- **It builds nothing**: GitHub builds the image and the server only downloads it [D: CLAUDE.md]. Unchanged.
- **Traffic**: four players together two hours every day, some 3 GB a month; eight, 10 GB; sixteen all day and night, some 440 GB ([part 4](04-what-is-shared.md)'s sums). Whether the server's
  contract counts traffic is the owner's to say; nothing of it is written here.
- **Its work**: passing bytes on and running the gates it already runs. It holds no land and works out no physics. **Measured** on 2026-12-24 by Doc - Research and plans, TG6's relay as planned
  (`ws` 8, each player's latest move kept, one gathered message every 50 ms, moves of 40 bytes), as a program of its own:

  | Players | Worlds | Of one core | Out, kB a second |
  |---|---|---|---|
  | 4 | 1 | 0.4 % | 8 |
  | 8 | 1 | 1.1 % | 37 |
  | 16 | 1 | 3.1 % | 156 |
  | 32 | 1 | 2.7 % | 647 |
  | 64 | 1 | 6.2 % | 2,622 |
  | 64 | 8 | 4.3 % | 295 |
  | 200 | 25 | 9.7 % | 921 |

  Memory: 64 MB with nobody, 75 MB with 200, node's own part in it. Nobody's line was held back. **Its limits**: a desktop's processor (a Ryzen 7 5800X3D), the players on the same machine, no
  secure line and no front door before it. Windows' timers gave 16 rounds a second for the 20 asked: a quarter is to be added to every figure. Runs of 4 s: the small figures are rough (32 came
  out under 16). A small server's core is slower and a secure line adds to it: neither was measured. The test is a throwaway outside the repository; I did not read it.
- **What it says**: the work is small, and it is the traffic that grows, as the square of those in one world: 64 in one world send out nine times what 64 in eight do. So the most in one
  world's list is what keeps the server safe, more than the count of lines (TG6: 16 a world, 64 lines, proposed).
- **A fault in it stops the site's own program**, the 2D game and the hub with it, since it would live in the same process. It does not stop the other site, which runs apart [M: as CapRover keeps its
  apps]. A program that spins could still starve it of the processor.
- **So that a wrong build can never harm it**: the path is off unless a setting turns it on, and turned off without a build; so many connections, so many worlds' lists and so many bytes a second for
  each and no more; each kind of message held to a rate, as the 2D game's are (`rateLimit.ts`); a message too long or of no known kind closes that line; and a limit on the site's own share of
  processor and memory, set where the server is run (the owner's hand).
- **If that is not safe enough**: the same relay on a small machine of its own, from some $2 a month [R: Fly.io].

## 6. What a player learns of another, and the legal page

- Through our server **no player ever sees another's address**. Between players directly, each does.
- The server sees addresses as it does today, and would be told where each player's character is, to pass it on. It keeps none of it: gone when he leaves.
- **/legal** says today what the 2D game's characters send (`web/src/pages/LegalPage.tsx`). The same change that opens the path adds the Rust game's: where one is in a world, sent to the server and to
  the players in that world, kept nowhere; and the name shown, which is the account's. With the program's sign-in (TG7): what it keeps on the computer, its key in Windows' own store, and what the
  server keeps, a session as for a browser.

## 7. Cheating

Each machine is believed about its own place. The server refuses what it keeps itself (a seat already held, a gate's key from another world) and holds each line to its sizes and rates. **It passes
movement on unread, so it refuses no speed** (TG6): to do so it would have to read places, a small step left out until a cheat matters; a wall it could never check, having no land. A player who
changes his program can fly, and can be seen where he is not. **Nothing is won or lost by it today.** The day something is, [part 2](02-the-layouts.md)'s layout B.

## 8. Others at once

- **The clock**: a world's moment is every player's by the real date, but each computer's clock is off by its own seconds. The server's time, asked on joining as Kerbal's mod does [R], sets all to
  one. Another pace or a moment held, for who works on the game, cannot be shared: off while together.
- **One jumper a world today** [C]. The owner, on 2026-12-24: each player his own, shared if they wish, and later through the gate. So ships are a list the server keeps, several stand by one
  gate, and a ship's world is a line of its record ([part 11](11-gate-and-jumper.md), TG14, TG15).
- **The 2D game's gates and the Rust game's** are the same rule and could be one state. They differ already (in 3D every gate has a DHD and none an iris [C: `desk/src/dialling.rs`]) and the 2D game is a
  separate game: recommended apart, each its own gates.
- **A server restarted** forgets everything, as the 2D game's does: gates idle, jumpers back by their gates.
