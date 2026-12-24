# 17. What a sun looks like, kind by kind: to an eye, from a planet, from 1 au, from a few radii

Part of [RENDER_TRICKS](../RENDER_TRICKS.md), its index. Researched on 2026-12-23 for the Rust game's phase "The suns"
([rust-plan 19](../rust-plan/19-the-suns.md)); the owner that day: "do a high intensity research on suns and how we could implement them in the game,
accurately but also taking into account stargate's lore". How others draw them: [section 18](10-how-suns-are-drawn.md).

How sure each figure is, said by a mark: **[R]** the source itself was opened and read (whole, unless "in part" is said); **[S]** a search's summary
of it only; **[M]** from memory, not checked that day; **my sum** a figure worked out here from the others (a throwaway sum, outside the repository).
A black body stands for a star in my sums: real stars differ by what 17.2 says.

## 17.1 Its size and its brightness follow from its warmth alone

A planet that gets S times the light the Earth gets (as heat) sees its sun with a radius of **0.267° × √S × (5,778 / T)²**, whatever the
star's kind or size: a cool star must be near to warm it, a hot one far (my sum, from a surface's light going as T⁴; the game's `star_size` already
says so). What an eye gets of that light is another matter: a cool or a very hot star gives most of it where the eye sees nothing.

| Surface, K | Such as | Disc's width beside the Sun's, at the Earth's warmth | Disc's brightness, cd/m² | Beside the Sun's | Light an eye gets for the same heat |
|---|---|---|---|---|---|
| 1,300 | An L brown dwarf | 20 times: 10.6° across | 650 | 0.000 000 35 | Almost none |
| 2,400 | The coolest red dwarf | 5.8 times: 3.1° | 3.7 million | 0.002 | 7 % |
| 3,000 | A red dwarf | 3.7 times: 2.0° | 30 million | 0.016 | 22 % |
| 3,900 | An M0 dwarf, a red giant | 2.2 times | 215 million | 0.12 | 56 % |
| 4,500 | A K dwarf, an orange giant | 1.65 times | 517 million | 0.28 | 76 % |
| 5,778 | The Sun | 1: 0.53° | 1,850 million | 1 | 100 % |
| 7,500 | An F or A star | 0.59 | 5,300 million | 2.9 | 101 % |
| 10,000 | An A star, a hot white dwarf | 0.33: 0.18° | 13,300 million | 7.2 | 80 % |
| 30,000 | A B or O star | 0.037: 1.2 minutes of arc | 122,000 million | 66 | 9 % |
| 100,000 | A Wolf-Rayet star's inside, a young white dwarf | A point | 567,000 million | 306 | 0.3 % |

All of it my sum: Planck's law through the eye's sensitivity (the CIE's 1931 curves, in Wyman, Sloan and Shirley's fit [M]); no darker edge counted.
It gives the Sun 1.85 × 10⁹ cd/m², where 1.6 × 10⁹ is the figure usually given for it from the ground [M]. What follows:

- **A red dwarf's sun is wide and mild**: two to three degrees across, a sixtieth to a five-hundredth as bright a surface. One could look at it
  low in a hazy sky. Its world gets a fifth of the Earth's daylight for the same warmth: the eye opens, and sees a day.
- **A hot star's sun is a point that cuts**: under a fifth of a degree for an A star, under what an eye can part (about a minute of arc [M]) for an
  O star, and tens of times brighter a surface than the Sun's.
- **A white dwarf from its world is a hot star's sun**: the same width, the same brightness at the same warmth. Only its year tells (hours to
  days) and its tides.
- **A red giant does not fill the sky of a mild world**: at 4,000 K it is twice the Sun's width. The great red sun of fiction is a scorched
  world's: 21 times the Sun's width needs a hundred times the Earth's light (my sum).
- **A brown dwarf's world lives in a red dusk**: an ember ten degrees across that lights the land as a lit street (some 17 lux where the Earth has
  100,000: my sum, 650 cd/m² over its disc). Under 1,000 K it gives the eye nothing at all.

## 17.2 Its colour to an eye

Harre and Heller 2021 [R, the tables as the page shows them] worked the colours out from model spectra (PHOENIX to 15,000 K, TLUSTY above), through
the eye's curves, seen with no air. Their codes are amounts of light, the largest of the three set to 1: written straight as a screen's code they
look too deep; through a screen's curve the hottest star is a pale blue, about #a1b9ff (my sum), where their table prints #5a7bff.

| Star | K | Red, green, blue as light (theirs) | A black body's (theirs to 3,500 K, my sum above) |
|---|---|---|---|
| M9.5 dwarf | 2,300 | 1, 0.49, 0.14 | 1, 0.41, 0.08 |
| M5.5 dwarf | 3,000 | 1, 0.64, 0.29 | 1, 0.56, 0.20 |
| M0 dwarf | 3,900 | 1, 0.64, 0.35 | 1, 0.65, 0.36 |
| K5 dwarf | 4,400 | 1, 0.70, 0.47 | |
| K0 dwarf | 5,300 | 1, 0.87, 0.75 | 1, 0.83, 0.71 |
| The Sun's kind, G2 | 5,800 | 1, 0.93, 0.905 | 1, 0.88, 0.82 |
| F5 dwarf | 6,500 | 0.87, 0.87, 1 | 1, 0.95, 0.99 |
| A0 dwarf | 10,000 | 0.48, 0.59, 1 | 0.61, 0.69, 1 |
| B5 dwarf and hotter | 16,000 to 55,000 | 0.36 to 0.41, 0.49 to 0.54, 1 | 0.34 to 0.46, 0.47 to 0.58, 1 |

- **Red dwarfs are orange, and all of one orange**: from 3,900 K down to 3,000 K the colour hardly moves, and it is less red than a black body's
  (their words: red dwarfs "actually look orange to the human eye"). **Hot stars are bluer than a black body**, and all of one blue from B5 up.
  There are no yellow, green or purple stars. The Sun is "slightly yellowish" beside a screen's white.
- **Old white dwarfs are pale orange, not white** [R, the same paper]: they cool as black bodies do.
- **Brown dwarfs**: a dull orange-red ember while they give light at all; sodium and potassium take the yellow and green out of what little there
  is, which leaves red and violet together: magenta to violet (Cranmer 2021, "Brown dwarfs are violet", for 400 to 2,000 K [S]). At their brightness
  an eye sees little colour in it.
- **The game's rule** (`star_color`: three wavelengths of a black body, the Sun made white) is within a tenth of a true black body's
  colour with the Sun made white (3,000 K: 1, 0.46, 0.16 against 1, 0.55, 0.19; 10,000 K: 0.46, 0.64, 1 against 0.50, 0.65, 1: my sum, light
  amounts), so its fault is the black body's: red dwarfs a little too red.
- **What the eye makes of it**: an eye gets used to its light, and takes it for white, but not wholly, and less so under a warm or a dim light
  (the CIE's committee JTC 16, and trials at KU Leuven and Hong Kong PolyU [S]; their figures not opened). Under a 3,000 K sun, as under a lamp of
  that warmth, the land looks warm, never orange; a camera set for daylight shows it orange.

## 17.3 Its edge

- **The Sun**: at its edge 30 % as bright as its middle at 550 nm, 80.5 % over the whole disc; I(ψ)/I(0) = 0.3 + 0.93 cos ψ − 0.23 cos² ψ
  (Wikipedia, "Limb darkening" [R]); more in blue than in red, which is the game's own rule (Hestroffer and Magnan's powers of cos ψ: 0.397 red,
  0.503 green, 0.652 blue).
- **Hot stars darken less, cool ones more**: a 50,000 K star's first coefficient is 0.17 in the band nearest the eye's (Claret 2019, as Harre
  and Heller quote it [R]), where the Sun's is about 0.6 [M] and a red dwarf's about 0.7 to 0.8 [M]. Claret's tables were not opened.
- **A supergiant has no sharp edge**: its air's scale height is some 0.6 % of its radius, thirty times the Sun's share (my sum: 15 Suns' mass,
  800 radii, 3,600 K). Betelgeuse measures 56 thousandths of a second across in visible light and 43 in the near infrared, 640 to 764 Suns' radii
  [R in part, Wikipedia]. A Wolf-Rayet star's seen surface lies in its own wind [M]: soft too.
- **A star that spins fast is oval, its poles brighter**: Altair's equator is 2.03 Suns' radii and its pole 1.63 (a quarter wider than tall), its
  pole 8,450 K and its equator 6,860 K, the equator's band 60 to 70 % as bright as the pole; it turns at 92 % of the speed that would tear it
  (Monnier et al. 2007 [R]). Hot stars do so; the Sun's kind and cooler turn slowly.

## 17.4 Its face: cells, spots, flares, what stands round it

- **Cells** (granules). The Sun's are about 1,000 km wide [M], a 1,400th of its width: 1.3 seconds of arc from the Earth, seen only from within
  some five of its radii (my sum, at a minute of arc), and of low contrast [M]. They grow with the star's warmth over its gravity [M; Schwarzschild
  1975, not opened]. **A giant has a few great ones**: on π¹ Gruis each is 1.2 × 10¹¹ m, 27 % of the star's width (Paladini et al. 2018 [S]);
  Betelgeuse shows bright patches, each 5 to 10 % of its light [R in part]. Those are seen from a planet.
- **Spots**. The Sun's dark middle is about 4,100 K and its rim 5,000 K. A spot is cooler than its star by 2,000 K on a G0 star down to 200 K
  on an M4 (Berdyugina 2005), or 1,500 K down to 500 K (Herbst et al. 2020 [R in part], who quote both). On active K and M dwarfs spots cover 2 to
  8.5 % of the disc (the same, four stars measured by Kepler); on the Sun, under half a percent [M]. A spot on a 3,300 K star, 500 K cooler,
  is a quarter as bright in green (my sum): well seen. Great spot groups of the Sun are seen by eye at sunset [M].
- **Flares**. The Sun's add under a ten-thousandth to its light [M]: never seen. A red dwarf's are: Proxima Centauri, 18 March 2016, **68
  times its own light** for an eye, some 38 times over two minutes, the whole lasting about an hour, three lesser ones after it each more than
  doubling it; 24 great flares in 1,344 hours watched (one every 56 hours); at least five such giants a year (Howard et al. 2018 [R]). A flare is a
  patch at 9,000 K and more (14,000 to 42,000 K measured on others [S]): blue-white on an orange disc.
- **The corona**. A millionth of the disc's brightness just off its edge, a thousand-millionth one diameter out; one to two million K; out to
  10 to 20 radii. The day sky is a thousand to a hundred thousand times brighter than it: it is seen only with the disc hidden (Wikipedia, "Solar
  corona" [R in part]). All of it together gives about a full Moon's light (4 × 10⁻⁶ of the Sun's [S]). Long streamers along the star's
  magnetic equator when it is quiet, all round when it storms [M]. From space, with the disc behind a planet's edge or a ship's frame, it is seen [M].
  Stars as cool as the Sun and cooler have one; A stars have none, and O and B stars only their winds' shocks (Wikipedia, "Stellar corona" [R]).
- **At its edge**: the thin pink layer over the surface and the prominences, arches of hydrogen's red light, seen at an eclipse [M].

## 17.5 Dead stars

- **A neutron star**: 12 km (RX J1856.5−3754: 12.1 km, 434,000 °C, magnitude 25.6 at some 120 parsecs: Wikipedia [R]). From 1 au that is
  magnitude −11.4 (my sum): a point between a half and a full Moon, blue-white. Its world, were it warmed as the Earth is, would see by 12,000 times
  less than daylight (my sum): dusk. **A pulsar's beams are not seen in empty space** [M]: nothing is there to scatter them. The game's pulsars
  turn 33 to 625 times a second: past what an eye follows (60 to 90 a second in bright light [M]) but for the slowest. A magnetar's 2 to 12 s
  pulses are in X-rays [M].
- **A black hole, from a planet, is never seen**: its shadow is 5.2 times its own radius across [M], 153 km for ten Suns' mass (my sum): a fifth
  of a second of arc from 1 au. **Its disc is**: fed by a mate, it reaches 0.8 to 0.9 of the hole's own lobe (Paczyński 1977 [S]), about one to ten
  Suns' radii for pairs that go round in hours to days (my sum, a guess); its rim some thousands of K, lit by its own middle, its middle millions of K
  and in X-rays [M]. From a planet: a thin bright ellipse or a line about as wide as a sun, white in its middle, orange at its rim, its mate a
  teardrop beside it. What films show (17.6) is a hole of a hundred million Suns seen from near.
- **The shadow from near** (James et al. 2015 [R in part]): D-shaped for a hole that spins fast, the disc's far side arched over it and its underside
  under it; the side coming at the eye far brighter and bluer than the other (it moves at about half of light's speed). The film left that out,
  slowed the spin to 0.6, and evened the brightness, "understandable for a mass audience".

## 17.6 Two suns, and pairs that touch

- **Each sun its own shadow and its own colour**; a shadow of one is lit by the other, so shadows are coloured: under a white sun and an orange
  one, the white one's shadow is orange and the orange one's is blue-white (physics; NASA of Kepler-16: two shadows, the deeper the larger star's
  [S]). The two go round each other in days: their places in the sky change within a week.
- **Pairs that touch** (W Ursae Majoris stars): two stars in one skin of gas, at about the same warmth whatever their masses; a star that fills its
  lobe is a teardrop pointing at its mate, and pours through the point (Wikipedia, "Contact binary", "Roche lobe" [R]). The game's rule (`detached`)
  keeps every seeded pair apart: none pours.

## 17.7 The galaxy's own colour

- **From outside, the Milky Way is white, a little warm**: as fresh spring snow an hour after dawn, a light of 4,840 K (Newman and Licquia, Pittsburgh, 2012,
  from galaxies like it in the Sloan survey [S]; its g-r is 0.682, among the reddest of spirals, Licquia, Newman and Brinchmann 2015 [S]). No blue arms on an orange heart.
- **Its middle is redder than its arms, by little**: a bulge and the inner disc round it are almost of one colour (Peletier and Balcells 1996 [S]); from there out, B-R falls by
  some 0.6 (de Jong 1996 [S]), by the stars' age more than by dust. Our own sum: some 4,300 K in the middle, 5,000 to 6,000 between the outer arms, 7,000 along
  them; painted so, all its light together is some 5,100 K.
- **Nothing in it is bluer than its hottest stars** (0.55, 0.68, 1 as a screen has it, the Sun's white). Dust takes some 1.3 times as much of blue as of green, and 0.8 of red [M]: brown lanes.
- **Clouds of gas round young stars are pink**, not salmon: hydrogen's red line with its blue ones, some of nitrogen's red and oxygen's green. By the eye's curves, with lines of
  4, 1, 0.4, 1.6 and 0.5 [M]: 1, 0.15, 0.75 as light; more oxygen, and one is white or green. The stars within add their blue-white.

## Sources

Harre and Heller 2021, Astron. Nachr. 342, arXiv 2101.06254 · Howard et al. 2018, arXiv 1804.02001 · James, von Tunzelmann, Franklin and Thorne
2015, arXiv 1502.03808 · Monnier et al. 2007, Science 317, arXiv 0706.0867 · Herbst et al. 2020, arXiv 2011.03761 · Berdyugina 2005, Living
Rev. Sol. Phys. 2, 8 (not opened: its site asks to sign in) · Paladini et al. 2018, Nature 553 [S] · Cranmer 2021, RNAAS 5, 201 [S] · Claret
2019 (through Harre and Heller) · Newman and Licquia 2012 (Universe Today, the University of Pittsburgh's own pages) and Licquia, Newman and Brinchmann 2015, arXiv 1508.04446 [S] · de Jong 1996, arXiv
astro-ph/9604010 [S] · Peletier and Balcells 1996 [S] · Wikipedia: Limb darkening, Solar corona, Stellar corona, Wolf-Rayet star, RX J1856.5−3754, Contact binary, Roche
lobe, Betelgeuse (read 2026-12-23). The sums: `colour.mjs`, kept out of the repository with the research's notes.
