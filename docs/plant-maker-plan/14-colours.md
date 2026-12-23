# 14. Every plant's colours, by its star; the ground by its grass

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Asked by the owner, 2026-12-22, after the sheet of sixteen kinds' cards (`world/tests/grass_sheet.rs`):
"all vegetation should behave realistically according to their star lights etc, like trees do", and "ground that have grass should be colored by its
grass, not the other way around (grass colored by ground)". Built for grass first (slice 1, its colours); every family after it the same way.
Paths from `rust/`.

## The rule, for every family

- **A plant's colours are its own under its star, as a tree's are**: its world's pigment by its star and its light (violet under a red dwarf to green
  under a Sun; `rules::palette::plant_color`), its own hue and lightness within it, and its guise by its place (a wax bloom where dry, sunny or flared;
  silver hairs where hot, dry and bright; red, rarely). One code for all: `forms::pigment::Colours::of`, the trees' own, given each family's base
  tones under the Sun. Never a second copy of it.
- **What dies or dries is its own straw, brown or gold**, not its star's: dead leaves are brown under any star (the trees' `DEAD`), cured grass its
  kind's straw (copper, orange, bronze, tan on the warm path; straw, gold, silver-buff on the cool; a sedge's orange-brown).
- **The ground where a plant grows takes its colour from it**, never the plant from its ground: the covers' plants' tones (`u_tones`, through the
  seasons) are made from what grows on them, so the near ground, the far land and the planet from space show the same plants.
- **Fungi are not plants**: no pigment of their star. Their browns, whites, reds and yellows are their own (part 05).
- Stones are not alive: their rock's colours, as part 06 says.

## Grass (slice 1, its colours)

- **A kind's green**: `Colours::of` with two base tones under the Sun by its group (`forms::pigment::green_of`, so much straw in it: a shaded
  wood's 0.04, wet 0.08, a meadow's 0.12, cold 0.16, a savanna's 0.22, salt 0.26, dry 0.32; its second tone 0.12 more), its world (`TreeWorld`, as the
  trees'), its place (its niche's: `trees::place_of`, open but under trees), its habit (dry where its group is, cold where it is cold). Its own
  draws, a salt of its own (6006). Kept as `Grass::green`, its first tone.
- **A cover's grass**: its kinds' greens and straws, each by the share of the world's grassy land its niches on that cover hold (its open niches; its
  shaded ones where it has none).
- **A cover's plants through the year** (`sky::seasons`): its grass, dried towards its kinds' own straw as far as each season dries its plants. How dry
  each season is stays as the land has it today: read off today's tones of that cover (how far each season's moved from its greenest towards straw),
  or the covers' own straw by season where they have one (Mediterranean, marsh, salt marsh). Mixed with today's tone by how much of it grass takes,
  as the land has it (`numbers::grass::GRASSY`, the land's `grassOf_`: a meadow's, a steppe's, a savanna's, a woods' floor all; an evergreen wood's,
  a heath's, a bog's half, their heather and moss kept; a rainforest's 0.3). Its season's own looks (heather's bloom, a salt marsh's red) laid on
  after, as today.
- **A blade**: its kind's `tint`, now its green over its home cover's grass (the cover it holds most of), so on its own cover a blade is its kind's
  own colour, and drier with its cover in a dry season. No shader changes.
- **Far off**: the far grass (`world/rules/grassSeen.wgsl`) is laid on the cover's tone, now its grass's: the same colour from the boots to space.
- **Cost**: none in a frame (the same rows, the same tones). At a world's opening, its grass made once more for its tones (some milliseconds).

## Tested

`world/tests/grass.rs`: grass takes its colour from its star (green's share over 0.38 under Sun-like stars, 0.08 less under red dwarfs:
`grass_takes_its_colour_from_its_star`); a cover's grass lies between its kinds' (`a_cover_s_grass_is_its_kinds`); a blade's tint on its home cover
gives its kind's green (`every_kind_is_within_its_ranges_as_tall_as_real_grass`). `sky::seasons`: a meadow's plants are its grass, green in its
greenest season, dried towards its straw as the land's seasons dry it, a cover grass takes half of half its own (`a_cover_s_plants_are_its_grass`).
The sheet again: `cargo test -p world --release --test grass_sheet -- --ignored`.

## Not yet

A kind's own year (a warm-path grass dormant in a cold spring, a cool one in a hot summer): today's seasons by cover, as above. Its autumn's own red or
copper before it cures (needs its season in the frame). The other families, each in its slice.
