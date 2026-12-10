# The weather engine, rebuilt (OK'd by the owner, 2026-12-05; phases 0 to 5 done, phase 6's measures put off)

The owner's request of 2026-12-05: weather that is realistic and coherent with the current art style, more varied
and detailed than now; tied to the seasonal biomes, with each planet's year turning through its seasons and the
weather each biome has in each of them; adapted on a gas giant's moons; clouds varied and layered as real ones are
(an overcast greys the whole sky, not a band); some clouds in front of distant ranges, others behind; and the boxed
cloud of the owner's screenshot fixed.

One phase at a time, each with its OK (the working rules). The art style stays: flat shapes in a few tones, lit
tops and shaded undersides, soft edges, the palette lit by the sky (`slotColors`). No new dependency.

**The index.** The text is in HTML files in [docs/weather-plan/](weather-plan/), one per part (the owner's rule, 2026-12-10: every .md is an index,
CLAUDE.md): read only the part you need.

| Part | What it holds | Lines |
|---|---|---|
| [01-what-there-is-now-and-what-it-lacks.html](weather-plan/01-what-there-is-now-and-what-it-lacks.html) | What there is now, and what it lacks · The model (pure, in packages/shared, the same for every player) · The look (web) · Phases | 137 |
| [02-0-the-boxed-cloud-of-the-screenshot.html](weather-plan/02-0-the-boxed-cloud-of-the-screenshot.html) | Phases: 0. The boxed cloud of the screenshot | 329 |
| [03-the-clouds-as-the-time-is-moved-by-hand.html](weather-plan/03-the-clouds-as-the-time-is-moved-by-hand.html) | Phases: The clouds as the time is moved by hand · The owner's decisions (2026-12-05) · The gusts seen in what falls (done 2026-12-07, for the owner to look at) · Squalls (done 2026-12-07, for the owner to look at) | 65 |
