# The scene on the graphics card alone (OK'd by the owner, 2026-12-05)

The owner's request of 2026-12-05: "Can we get rid of the old SVG rendering completely and fully transition to
WebGL?" Today the landscape (`web/src/features/PlanetScene.tsx`) is drawn twice over: the graphics card (WebGL2) draws
the land, its particles, the gas giant's light, the aurora, the cloud decks and the clouds, on by default (Settings >
Display); everything else is SVG and CSS, and all of it still has an SVG and CSS twin that draws the scene when the
card can't (no WebGL2, a context lost) or when the player turns it off. Two ways of drawing everything: twice the
code to keep in step, and every new look made twice.

The goal: one renderer, on the graphics card, for the whole scene. One phase at a time, each with its OK (the working
rules). No new dependency.

**The index.** The text is in HTML files in [docs/gl-plan/](gl-plan/), one per part (the owner's rule, 2026-12-10: every .md is an index,
CLAUDE.md): read only the part you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-what-stays.html](gl-plan/01-what-stays.html) | What stays · Phases | 170 |
