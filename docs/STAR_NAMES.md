# Naming the stars, their planets and their moons

Built for the Rust game (`rust/rules/src/names.rs`, `rust/rules/src/galaxy/region.rs` and `seen.rs`). The owner, 2026-12-26: "Come up with better star names, there is a doc
regarding galactic region so you could start with that, and then have some seed generated names for the main system star, than it'd be xxxxx A or B is it2s a second star / Then
xxxxx 1 for 1st planet, then xxxxx1a for 1st planet moon etc etc". Then, of a first try at invented names ("Thumutef", "Hevandeim"): "Names need to sound and look more
scientific from Earth, only lore worlds should have Names like you seem to generate (don't touch lore worlds for now tho)".

**Not for worlds with a gate**: those have a page of their own, [PLANET_NAMES](PLANET_NAMES.md) (the owner, the same day: "The planet name page is solely for planets with
stargates on them"). Till its codes are built such a world is called by the show's name, or by its number ("World 3000").

## The names

| What | Called | As |
|---|---|---|
| A star alone | Its designation | Sgr 142083 |
| Two stars | The same, A and B (a third C) | Sgr 142083 A, Sgr 142083 B |
| A planet | Its number from the nearest | Sgr 142083 4 |
| A planet's moon | Its planet's, and a letter from the nearest | Sgr 142083 4b |
| A moon's own moon | Its moon's, and a number | Sgr 142083 4b1 |
| A world with a gate | Its own name; its number is passed over, its moons are lettered by it | Abydos, Sgr 142083 3a |
| A real body (the Earth's system) | Its real name | Mars |

## A star's designation

As a catalogue made on Earth would have it, from the system's seed and place alone, the same for ever:

- **Sgr**: the constellation it is seen in from Earth, in the astronomers' three letters (Sagittarius): of 72, the one whose middle is nearest its way. Most lie along the Milky Way.
- **14**: its sector of the galaxy, 1 to 24.
- **2083**: four digits of its own, drawn from its seed. Two stars may share a designation, a few in a hundred.

They follow no real catalogue's letters (HD, Gliese, Kepler), so that none is taken for a real star's.

## The sectors

The 24 regions [PLANET_NAMES](PLANET_NAMES.md) drew ("So", 2): one round the galaxy's middle, then rings of 5, 8 and 10, their borders winding with the arms along squares of 1,000 light
years, each with a near-equal share of the stars. On the star map a star's figures tell its own: "Galactic Centre, sector 1", "Inner Disc" (2 to 6), "Middle Disc" (7 to 14), "Outer Disc"
(15 to 24).
