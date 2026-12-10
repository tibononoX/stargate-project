# The grounds

Every type of ground there is under a boot today, what each is and how it behaves, and what the rest of the code knows of
the ground. Written for the procedural generation's rework (the owner, 2026-12-07: "document all the types of ground you made
as it'll help with procedural gen rework later on").

- **In the code today**: the next four sections. `web/test/foley.test.ts` fails if a ground is missing from this file.
- **Proposals for the rework**: the sections marked so. Nothing uses them yet. The rework's plan: docs/GROUND_PLAN.md (not started).

Where it lives: the surfaces are `SURFACES` in `web/src/lib/character/cues.ts`; what wet and cold make of them is `underfoot` in
`web/src/lib/ambience/foley.ts`, with their loudness (`GROUND_DB`); how each sounds is `GROUNDS` in
`web/src/lib/ambience/foleySounds.ts`. To hear them: the sound tester's Character tab (`web/sound.html`).

**The index.** The text is in HTML files in [docs/grounds/](grounds/), one per part (the owner's rule, 2026-12-10: every .md is an index,
CLAUDE.md): read only the part you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-the-twenty-surfaces.html](grounds/01-the-twenty-surfaces.html) | The twenty surfaces · The five that wet and cold make · What wet and cold do · What else the code knows of the ground · Proposal: which grounds each biome has · Proposal: grounds still missing · Proposal: what one ground could say | 174 |
