# Play in 3D at 60 a second, steady, at 2560 by 1440

The owner's words, 2026-12-11, playing Play in 3D in its desktop window (desktop/, Vulkan): "on vulkan 60 fps doesn't feel like 60 fps,
probably because of micro stutters"; "How come our game, which still looks quite simple and not fancy at all, is struggling in 2k 60fps with my
gpu??"; then, of the causes and remedies found: "Work on all these?", and of the land: "Will this reduce the quality of our terrain or does it
just mean it gets precomputed before each frame?". This plan answers that question (section 2) and lays the work out.
One phase at a time, each with the owner's OK; the tests it needs at each commit, `npm run check` before a push (CLAUDE.md).

**The index.** Its text is in [docs/frame-rate-plan/](frame-rate-plan/), one file per part (the owner's rule, 2026-12-10, CLAUDE.md): read
only the part you need. Where it stands: phases 0, 1 and 6 done; 4 and 7 closed; 2 and 3 measured and waiting; 5 put off by the owner (part 03).

| Part | What it holds | Lines |
|---|---|---|
| [01-measured-and-the-question.md](frame-rate-plan/01-measured-and-the-question.md) | Section 1, what was measured (the uneven beat, the card full screen) and why so heavy; section 2, whether working things out beforehand costs the land its quality | 46 |
| [02-phases-0-to-4.md](frame-rate-plan/02-phases-0-to-4.md) | Section 3, phases 0 to 4: where a frame goes (the profiler, the Vulkan window), an even beat, the leaves, the air, the stars; each one's "Done" or why it waits | 88 |
| [03-phases-5-to-7.md](frame-rate-plan/03-phases-5-to-7.md) | Phases 5 to 7: the land's own made once a piece (the land measured part by part), a resolution of its own, Direct3D's first draws; where it stands | 68 |
| [04-decisions-and-rules.md](frame-rate-plan/04-decisions-and-rules.md) | Sections 4 and 5: the owner's decisions F1 to F3, the rules that bind it | 18 |
| [05-on-the-ground-and-the-load.md](frame-rate-plan/05-on-the-ground-and-the-load.md) | Measured on 2026-12-15: where the land's time goes on foot (its craters, its textures), how to time a part rightly, where the first load's 70 s go; what was done about both | 79 |
