# The Blood language: would it serve us?

The owner, 2026-12-31: "Have a study of the new Blood language and tell me if it could benefit us". Studied that day by Doc - Research and plans, from its makers' own pages and five write-ups. Nothing was downloaded, installed or tried.

Marks: **[R]** its own pages read; **[S]** told by others' write-ups; **[C]** counted in our code or records; **[sum]** worked out here; **[M]** judgement.

## The answer

**No: not for the game, and not for our tools for now.** Its one great strength, checking a change in a fifth of a second, falls where we spend almost no time. What we do wait for, building and linking, it does more slowly than Rust by its own figures. And it lacks what the game stands on: our graphics library, shaders of one's own, a finished Windows version, a promise that code goes on working. **One idea is worth taking, and Rust has it already** (below).

## What it is

- A language for programs that run straight on the machine, as Rust and Zig are, by **Anomaly**, the makers of the coding agent OpenCode. First shown on 22 December 2026 (0.0.19); 0.0.28 on 30 December. Free to use (MIT) [R].
- **Memory kept safe without a garbage collector, and without Rust's lifetimes to write.** A function says what it needs of the world outside (`needs`: a clock, files, the network) and how it can fail (`fails`) [R].
- **Made with coding agents in mind**: errors as data, outlines of code by a command, a page written for agents, a tool that rewrites code from one version to the next [R].
- **Not the other Blood** (`jkindrix/blood`), an older project of the same name.

## How ready it is, by its makers

- "Early pre-alpha", with "no backward compatibility before 1.0" [R]. From 0.0.19 to 0.0.28 in nine days; several broke older code [S].
- Its safety check "has known gaps" and still lets some unsafe programs through; its cryptography has been checked by nobody outside [R].
- **Windows is experimental** for all of 0.x [R].
- 3,506 open issues; changes from outside are not taken [R].

## Against what the game needs

The game: 357,000 lines of Rust in 23 parts, 60,000 of shaders, resting on some 350 libraries [C].

| We need | Blood has |
|---|---|
| **wgpu**: one way to draw on Vulkan, DirectX 12 and in a browser | A library for windows and buttons, by DirectX 12 on Windows and WebGL2 in a browser. Its Linux one stands on wgpu's C version, so that could be called, by declarations written by hand [R] |
| **Shaders of our own**, checked as the game is built (`naga`) | None found. Custom shaders are an open request (its issue 13866) [R] |
| **Rust's libraries** (windows, sound, controllers) | No way to call them found. Only C, each function declared by hand; no maker of such declarations found [R] |
| **The same sums to the bit on every machine** | Its sums avoid the shortcut that differs between machines, a good sign; no promise found [R] |
| **Many threads, in a browser too** | Tasks on several threads; in a browser they run one after another [S]. An open issue says eight tasks on four threads take four times as long since 0.0.25 [R] |
| **A debugger on Windows** | None found [R] |

## Its speed

**To check and to build**, by its makers' own test: a made-up program of a million lines, on a shared cloud machine, with version 0.0.17; they call it "exploratory" [R]:

| | Blood | Rust | |
|---|---|---|---|
| A line changed, **checked** | 0.08 s | 0.54 s | Blood 7 times faster |
| A line changed, **built** to be run | 9.5 s | 0.74 s | **Rust 13 times faster** |
| All built from nothing, quick kind | 38 s | 48 s | Blood a fifth faster |
| All built from nothing, fast kind | 62 s | 42 s | Rust a third faster |

- The figure told everywhere, "0.2 s for a line in 3.6 million", is the check alone: nothing one can run comes out of it.
- **Our sessions' time over two days: 36.5 h building, 27.9 h with the game open, 7.9 h testing, 1.9 h checking** ([build times](workflow/14-build-and-test-times.md)). So checking is **under 3 in 100** [sum]: were it free, nobody would notice.

**The programs it makes** run about as fast as C's in its makers' tests: a little slower in some, faster in a few, most of them "inconclusive" by their own word [R]. Nobody else has published a measure that was found. For a browser its files are 26 % smaller than Rust's, packed [R]; most of what our page loads is not that [M].

## What moving would cost

357,000 lines written again, in a language whose rules change every few days, with the drawing's base to be made first. Months of all sessions' work [M], for a game that would look and run the same at best. The shaders alone would stay.

A small tool of ours in it (the overview, a script) would gain nothing either: one more language to know, and LLVM and Microsoft's build tools for it on each machine.

## What is worth taking

| Its idea | Here |
|---|---|
| **The rules cannot read the clock, chance or a file unless they say so** | **Agreed by the owner on 2026-12-31, given to Debug - Optimization.** Our rules must give every player the same world. Looked at today: `rules`, `world` and `sim` read no clock, and no chance but the seed's [C], but nothing holds it so. Rust's own checker, clippy, can refuse named functions (`disallowed-methods`): a short file, **under an hour** [M]. It matters most once we play together. One way chance could still come in, not read yet: walking through a `HashMap`, whose order differs at each start (some 25 files use one); clippy finds those too (`iter_over_hash_type`), and it is part of that piece |
| Tests skipped when nothing they rest on has changed | We have it: `scripts/rustTests.mjs` |
| Outlines in place of whole files, for agents | We have it: `scripts/piece.mjs` |
| Tasks run in a set order in tests, to find what depends on luck | Later, with playing together, if such a fault shows |

## When to look again

When it reaches 1.0, **or** when Windows is no longer experimental **and** one can give it shaders of one's own. Not before the summer of 2027, by my guess [M].

## What I am least sure of

- **Every speed is its makers'.** No independent measure was found, and theirs are of an older version.
- "None found" is of the pages read: its guide is long and was read in part.
- Whether its Windows version runs well: nobody was found who tried a game with it.

## Sources

Read by readers on 2026-12-31. **Its own**: [site](https://blood-lang.org/), [repository](https://github.com/anomalyco/blood) with its security page, releases, issues, and guides on [targets](https://github.com/anomalyco/blood/blob/dev/docs/targets.md), [Windows](https://github.com/anomalyco/blood/blob/dev/docs/windows-bootstrap.md), [C](https://github.com/anomalyco/blood/blob/dev/docs/guide/ffi.md), testing, effects and packages; [its benchmarks](https://github.com/anomalyco/blood-benchmarks). **Others'**: [F. Copes](https://flaviocopes.com/blood/), [S. Eldem](https://sinaneldem.tr/en/blog/blood-anomaly-new-systems-programming-language), [Linuxiac](https://linuxiac.com/opencode-developers-unveil-blood-a-new-systems-programming-language/), [a summary of its Hacker News thread](https://zeli.app/story/51013015), [E. Mamdani](https://essamamdani.com/blog/blood-ownership-effects-concurrency-vs-rust-zig-2026) (reads as machine-written: used with care).
