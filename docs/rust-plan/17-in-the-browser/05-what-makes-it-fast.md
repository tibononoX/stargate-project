# What makes it fast

Part of [17. In the browser](../17-in-the-browser.md). The owner, 2026-12-23: "What can we do to improve performances on browser? I mean some manages to run GTA V in browser, we surely can pull it off".
**Read** in our code and in what others say; the gains are guesses unless said to be measured. Nothing of it is built.

## How others did it

| | GTA V in Chrome (an unofficial port, October 2026) \[G1\] | Unreal 5.8's animation sample \[G2\] | Ours today |
|---|---|---|---|
| Threads | 75, the game's own; one more does nothing but speak to the graphics card | A pool of Workers on one memory; animation and physics shared out | **None** |
| Fast sums (SIMD) | not told | Yes | **Asked for, not written** |
| Its world | Made long before: some 20 GB of files, fetched piece by piece, 743 MB before it is seen | Made before | **Made from its seed, in the page, while one waits** |
| Its shaders | Thousands, translated before | Kept, not made twice | Compiled at the first visit |
| Memory | 64-bit, 16 GB at most | 1.2 GB | 1 GB, and rising |

Both are told by others than their makers' own measures, or by the maker alone: no frame rate of either was checked. That port was a copy of a game that is not theirs, and was taken down: we take how it is built from what was written of it, none of its code.

What it says for us: the browser is not what stops us. They have threads and a world ready made; we have one thread and make the world. We have the lighter game to send, 7 MB against 743.

## What we can do, the greatest gain first

1. **Threads** ([part 2](02-threads.md)). The desktop's jobs work 128 s for a first load of world 3000, shared by 14 threads; a page does them alone, between its frames. While one plays, frames stop waiting for them. Needs the owner's yes: a nightly Rust compiler, for the page alone.
2. **The fast sums** (`simd128`). The rules of land work eight points at a time. On a computer they use the processor's own eight (`base/src/num/avx2.rs`): a point in 68 ns, against 318 one at a time. In a page they go by `plain.rs`, eight in turn: "right, not quick" ([numbers](../../../rust/docs/systems/numbers.md)).
   The browser has four at a time: two of those for each eight, a file of some 180 lines like `avx2.rs`, held to the same bits by the same tests. Two to three times faster is a guess. Measured: at least 83 % of the page's time while one plays goes to these sums (ten seconds of world 3000 by its gate, still being made). **Needs nothing installed.**
3. **A world made once.** What stands on each tile is most of a load, and the computer keeps it: 29 s of work in place of 128. In a page: kept in the browser between visits; and for the gates one starts from, **made beforehand and fetched**, as GTA's is (some 60 MB a place on disk, not compressed; what it weighs compressed is to be measured).
4. **Shaders side by side**. The browser can compile several at once and keeps them between visits; our graphics library asks for them one by one. The library lends the browser's own functions, so there may be a way round. To be measured with our own list.
5. **The card's work given to a thread of its own**, as that port does: a slow frame then holds nothing else. After 1, if its figures ask for it.
6. **The sums done by the graphics card**: the rules of land are written once, in the card's own language, and run on both sides already. What is only seen (far woods, specks) could be made there; what one stands on stays the processor's, the same for every player. The largest change: last, if 1 to 3 are not enough.
7. **Quality by the machine**: the screen's size, how far woods and grass go, as the game's own levels have them.

1 and 2 multiply: every thread has the fast sums.

## Sources

- \[G1\] [PC Games Hardware, on the port's analysis](https://www.pcgameshardware.de/GTA-5-Grand-Theft-Auto-5-Spiel-4795/News/Browser-Port-WebAssembly-WebGPU-700-MB-1555937/) (it reports another's analysis; the size of the files is given otherwise elsewhere)
- \[G2\] [Unreal's forum, by who made it](https://forums.unrealengine.com/t/running-ue-5-8-natively-in-the-browser-via-webassembly-webgpu-game-animation-sample/2838620)
