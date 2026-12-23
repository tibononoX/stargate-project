# What makes it fast

Part of [17. In the browser](../17-in-the-browser.md). The owner, 2026-12-23: "What can we do to improve performances on browser? I mean some manages to run GTA V in browser, we surely can pull it off".
**Read** in our code and in what others say; the gains are guesses unless said to be measured. What is built says so.

## How others did it

| | GTA V in Chrome (an unofficial port, October 2026) \[G1\] | Unreal 5.8's animation sample \[G2\] | Ours today |
|---|---|---|---|
| Threads | 75, the game's own; one more does nothing but speak to the graphics card | A pool of Workers on one memory; animation and physics shared out | **None** |
| Fast sums (SIMD) | not told | Yes | Since 2026-12-23 |
| Its world | Made long before: some 20 GB of files, fetched piece by piece, 743 MB before it is seen | Made before | **Made from its seed, in the page, while one waits** |
| Its shaders | Thousands, translated before | Kept, not made twice | Compiled at the first visit |
| Memory | 64-bit, 16 GB at most | 1.2 GB | 1 GB, and rising |

Both are told by others than their makers' own measures, or by the maker alone: no frame rate of either was checked. That port was a copy of a game that is not theirs, and was taken down: we take how it is built from what was written of it, none of its code.

What it says for us: the browser is not what stops us. They have threads and a world ready made; we have one thread and make the world. We have the lighter game to send, 7 MB against 743.

## What we can do, the greatest gain first

1. **Threads** ([part 2](02-threads.md)). The desktop's jobs work 128 s for a first load of world 3000, shared by 14 threads; a page does them alone, between its frames. While one plays, frames stop waiting for them. Needs the owner's yes: a nightly Rust compiler, for the page alone.
2. **The fast sums** (`simd128`). **Done** (phase 1). The rules of land work eight points at a time, on a computer by the processor's own eight; in a page they went one after the other. They now go by the browser's own four at a time (`rust/base/src/num/simd128.rs`).
   Measured in Chromium's engine, a point, before and after: the relief 586 and 202 ns, with its mountains' ranges 1,024 and 437; a living world's craters 405 and 231, a moon's 2,272 and 1,135. At 100,000 places on three worlds, seen from three distances, **not one answer differs**.
   They were at least 83 % of the page's time in ten seconds of world 3000 by its gate, still being made. What the page itself gains is to be measured. A computer's own are still some three times faster (68 ns), and it has six threads or more of them.
3. **A world made once.** What stands on each tile is most of a load, and the computer keeps it: 29 s of work in place of 128. In a page: kept in the browser between visits; and for the gates one starts from, **made beforehand and fetched**, as GTA's is (some 60 MB a place on disk, not compressed; what it weighs compressed is to be measured).
4. **Shaders side by side**. **Built** (phase 2; `rust/draw/src/making.rs`), its gain below. Our graphics library asks for them one by one, and the browser then compiles each on the card's own thread as it is first drawn with: one took 35 s, all else waiting. They are asked for all at once now, by the browser's other way.
   Measured in Edge, 2026-12-23, other sessions at work beside: the 106 alone, 71 s on a first visit, 38 on a second; in the game, the world drawn some 30 s after a first visit's start, 20 to 25 after a second's, since it does not wait for all of them.
   The longest are the ground's (`colour.living.7`, `colour.living.3`, `baked.living`, `ringed.living`): they alone set the wait. The browser holds some 6 MB of compiled code in memory (Chromium's `kDefaultMaxProgramCacheMemoryBytes`, the oldest let go first), which would be why a second visit compiles most of the large ones again. It keeps them on disk too: closed and opened again, all of them took 24 s in place of 56 (closed five seconds after), then, measured again and closed 45 seconds after, 29 s in place of 65, and 48 s when the page was only loaded again in the same browser. **The largest are not reliably kept**, however long it is given: its disk held 12 MB of them after the first visit, 27 after the third. So a second visit is some twice as quick for its shaders, no more: what is left is to have fewer and lighter ones to wait for.
   Each one's time, on a second visit that evening, up to 8 at once: `colour.living.3` 59 s, `baked` 57, `ringed` 47, `fine` 25, `heights` 17, `colour.living.8` 16, `globed` 11, all others under 9. Then two at a time, once one plays: `colour.living.4` 59 s, `.1` 46, `.5` 40, `.0` 11, `.2` 10: 92 s in all, during which a page left holds the whole browser.
5. **The card's work given to a thread of its own**, as that port does: a slow frame then holds nothing else. After 1, if its figures ask for it.
6. **The sums done by the graphics card**: the rules of land are written once, in the card's own language, and run on both sides already. What is only seen (far woods, specks) could be made there; what one stands on stays the processor's, the same for every player. The largest change: last, if 1 to 3 are not enough.
7. **Quality by the machine**: the screen's size, how far woods and grass go, as the game's own levels have them.

1 and 2 multiply: every thread has the fast sums.

## Sources

- \[G1\] [PC Games Hardware, on the port's analysis](https://www.pcgameshardware.de/GTA-5-Grand-Theft-Auto-5-Spiel-4795/News/Browser-Port-WebAssembly-WebGPU-700-MB-1555937/) (it reports another's analysis; the size of the files is given otherwise elsewhere)
- \[G2\] [Unreal's forum, by who made it](https://forums.unrealengine.com/t/running-ue-5-8-natively-in-the-browser-via-webassembly-webgpu-game-animation-sample/2838620)
