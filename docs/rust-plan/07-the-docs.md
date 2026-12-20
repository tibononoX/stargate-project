# 07. The docs: our framework, written down

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-17: "we need to DOCUMENT every system of our game, how it's built and what works and what's modular, our own framework basically optimized solely for
this game. But we'll need to DOCUMENT so you can reread thosse docs later on and not start wwriting spaghetti code like we did with the two bottleneck files".

**Why the two files grew** (`CameraTrial.tsx`, `glTrial.ts`): each session added its piece where the loop already was, since nothing said where it should go, what each part may know, or when a file is too long. A session remembers
nothing of the last one: what is not written, or not checked, is lost. So the docs are part of the framework, as the tests are.

## Where

`rust/docs/`, beside the code, changed in the same commit. Today's `docs/` keeps the plans, the science and the owner's choices; these pages say **what is**, never what was meant.

| | What | Read |
|---|---|---|
| `MAP.md` | The whole on one page: the crates, a frame from key to picture in its order, who hands what to whom, the laws, "I want to change X: read Y" | by every session, first |
| `systems/<name>.md` | One system each (list below), 120 lines at most | before touching that system |
| `recipes/<name>.md` | How to add one: each step, each file, the test that says it is right | before adding one |
| `made/*.md` | Made from the code by `tools docs`, never by hand: the crates' graph, the frame's passes with what each reads and writes, programs, caches and their sizes, tables of `sim`, events, messages, settings | to look something up |

## A system's page, always in this order

1. **Job**: two lines. **Not its job**: what one would look for here, and whose it is.
2. **Owns**: its files. **Door**: the few functions and types others may use.
3. **In and out**: the types that come in, that go out; on which thread, at which step of the frame.
4. **How it is built**: its data, its steps, the sums that matter.
5. **What is modular**: what can be added or changed alone, by which recipe; what cannot, and why.
6. **What must hold**: each rule with the name of the test that holds it.
7. **Why so**: choices made, with figures; what was tried and failed, so that it is not tried again.
8. **Cost**: its budget, its last measure, when and where.
9. **State**: works, works in part, not checked; known faults.

## The systems

| Crate | Pages |
|---|---|
| `base` | positions and frames · streams and exact sums · jobs · caches and the director · profiler |
| `rules`, `world` | facts · map and plan · tiles · relief · water · climate and covers · fire · places · rules once (the generator) · a world's life (made, kept, let go) |
| `forms` | trees · rocks · jumper · gate and DHD · people: rig and motion |
| `sim` | the beat and asks · meeting the world · walking · flight · space and moons · cameras · using things · gate and trips |
| `packet`, `draw` | the packet · the frame list · programs and shaders · memory on the card · land · sky and air · shadows · light · what is picked · leaves and grass · people and ships · gate's effects · smoothing and its setting · tone and eye |
| `sound` | what is heard · ways and echoes · the mixer |
| `ui`, `net`, `game`, `desk`, `tools` | painter and menus · star map · messages (when its time comes) · the loop and loading · settings and defaults · devices · crash reports · the developer's panel · benches and pictures |

**Recipes**, at least: a rule of land, a cover, a biome, a kind of tree or thing, a pass, a material, a light, a sound, a ship, something one can use, a camera, a setting, a menu, an event, a test against the card.

## Kept true by tests, not by care

`tools docs --check`, in the plain test run and on GitHub. It fails when:

- a source file is owned by no page, or by two;
- a page names a file, function, type or test that is not there;
- **a system's door changed and its page did not** (the page holds a sum of its public signatures, renewed only by editing the page);
- a rule under "What must hold" names no test;
- a page of `made/` is not what the code gives today;
- a page is over 120 lines, or lacks one of its nine headings.

## Kept from knotting by tests

The same run holds these, over our own code (what is generated apart):

| Limit | Figure |
|---|---|
| A file | 800 lines |
| A function | 100 lines |
| Other systems a file may use | 8; the files that join them, in `game`, 20 |
| Arguments and fields | 8 arguments; a struct over 25 fields is said |
| What joins the parts (`game`'s loop, `draw`'s frame list) | calls in order, no rule, no sum: 200 lines each |
| Into a system | by its door alone: the rest is private, which the compiler holds |

**A limit is never raised to let a change in**: the file is cut, along a line its page then shows. Where one truly must be, it takes the owner's yes and its reason in the page.

## How a session works

1. Read `MAP.md`, the page of each system touched, the recipe if there is one.
2. **Page before code** for anything new: its job, door, data and tests written first; it shows at once when a thing belongs elsewhere. A new system's page is shown to the owner in two plain lines.
3. Code and tests. Measure if it has a budget.
4. The page put right in the same commit: what changed, the new figure, the state, what was tried and did not work.

**At each phase's end, a fresh reader**: a session given the docs alone, without today's code, is asked ten questions and one small change. What it cannot find or gets wrong is a fault of the docs, mended before the phase is done.

In the code itself: no prose; exact names, and one line of why where a number or a trick would look like a mistake.

In phase 1, CLAUDE.md gets its line: for anything in `rust/`, `rust/docs/MAP.md` first, and these rules.
