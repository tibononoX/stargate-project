# Volcanoes, 4: the column, and what the air makes of it

Part of [volcanoes](../33-volcanoes.md). Marks as there.

## The column's three parts

| Part | What happens | Figures |
|---|---|---|
| **The jet** | Gas and ash thrown up by the blast alone | The first 1 to 2 km; out of the vent at 50 to 200 m a second, several hundred in the strongest [R: Wikipedia, Eruption column; R: Volcanic Skies, 2024] |
| **The rise** | The jet has pulled in air and heated it: now lighter than the air round it, it boils upward, widening | Most of the column. Its width grows with height, by some 0.12 of the height on each side [M: the theory of plumes of 1956, recalled, not read] |
| **The umbrella** | Where it is as heavy as the air round it, it stops and spreads sideways; its top overshoots, then sinks back to that level | 2 to 45 km up, 55 at the most in theory; above 20 to 40 km it is in the stratosphere [R] |

- **How fast it goes up**: 24 km in under 10 to 15 minutes in 1980 [S: Wikipedia's summary]: 27 to 40 m a second [sum].
- **How fast the umbrella spreads**: in 1991, 280 km across at 14:40 and 400 km an hour later [S: the US Geological Survey's book on Pinatubo, a search's answer]. A radius that grows as the time to the power two thirds fits both if the spread began 1.4 hours before the first [sum], which is when the great phase began [S]. In 1980: 64 km wide and 24 km high [R].
- **When it falls back**: if it cannot pull in enough air to become light (a vent too wide, too little gas, a rate that outruns the air), it falls as a fountain of ash and runs down the slopes at 100 to 200 km an hour [R]: [part 5](05-what-is-seen.md).
- **Wind**: a weak column is bent over and never forms an umbrella; a strong one stands straight and its umbrella is carried downwind [R, M].
- **Cloud made by it** [R: Volcanic Skies]: damp air lifted over the rising column makes a smooth white cap on its top, and skirts and bells round its sides where a damp layer is pushed up.

## How high, by strength

- **On the Earth**: the height goes as the fourth root of how much comes out a second: sixteen times the rate for twice the height [R: Eruption column].
- The rule of thumb [M: recalled; a search confirmed the paper, not the numbers]: height in km = 0.236 × (kg a second)^0.25, so 7.5 km for a million kg a second, 24 km for a hundred million, 42 km for a thousand million [sum]. For a given height the rate is known only within a factor of four [S: Mastin and others, 2009].

## How high, by the world's air and pull

The theory's rule [M: recalled, the paper not read] is height = 5 × F^¼ × N^-¾, with F what lifts it (the heat a second, times the pull, over the air's density, heat capacity and warmth) and N how strongly the air resists being lifted (it goes as the pull over the root of heat capacity times warmth). Worked through [sum]:

**height goes as (heat a second)^¼ × (pull)^-½ × (the air's density)^-¼**, and hardly with anything else.

| World | Against the Earth, the same eruption | Checked against |
|---|---|---|
| Half the pull | 1.4 times as high | |
| Mars: pull 0.38, air 0.014 of ours | 1.6 × 2.9 = 4.7 times | "About five times" in one model, three in another, while a third holds that such thin air cannot lift a column over some 10 km at all [S: Wilson and Head 1994; an abstract of 2015; Glaze and Baloga 2002]. **Argued** |
| Venus: pull 0.90, air 53 times as dense, 730 K at the ground | 1.05 × 0.37, and 0.82 for the smaller heat to give: 0.32 times | A model of 2025: a quarter of eruptions make a standing column at all, 87 in 100 of those stay under 15 km, 2 in 100 reach 45 km [R: Lefèvre and others, arXiv 2510.15492, in part] |

Ceiling: 55 km on the Earth is 6.5 of its air's scale heights [sum]: no column over that on any world.

**So thick air makes low, wide, slow columns and many that fall back as flows; thin air makes tall thin ones, if any.**

## No air, or next to none: an umbrella of another kind

With nothing to pull in, what is thrown flies as a stone does [R: Discover, 2016, quoting L. Wilson]. Each grain goes up to (speed)² ÷ (2 × pull) and lands at most (speed)² ÷ pull away: a dome of spray, brightest at its edge, a ring laid on the ground where it lands [sum].

| | Speed | Height | Ring's radius | Seen on Io [R: Wikipedia, Volcanism on Io, Pele, Prometheus] |
|---|---|---|---|---|
| The small kind | 0.5 km a second | 70 km | 139 km | Under 100 km high; a bright ring 100 to 250 km out; dusty, seen in sunlight; one has gone on since 1979 |
| The great kind | 1 km a second | 278 km | 557 km | 300 to 500 km high, 1,200 km wide; a red ring; faint, seen best against the dark; comes and goes |

- Io's lava: fountains at 1,300 °C, flows over 300 km, a lake 202 km across whose crust founders in a wave that moves 1 km a day [R].
- The small kind is not a vent's: it rises where a flow's front runs over frost and boils it [R]. So on an airless world with frost, **the plume is at the end of the flow**.
- An icy moon: jets of water ice 500 km high at 1.25 km a second, 200 to 250 kg a second in all, from over 100 vents [S: Wikipedia, Enceladus, a summary; R: Cryovolcano].

## What the plan takes from this

- One rule for every world: the height by the law above from the world's own pull and air (`rules/src/environment/air.rs`: its pressure and gases), with the ceiling; whether it stands or falls back by the air's density and the eruption's gas.
- Under some 0.001 bar, the stone's flight alone; between that and 0.03 bar, a jet that fans out with a thin column over it [M: the threshold is ours; the old game drew no puff under 0.03 bar].
- Fountains, bursts and blocks fly by the pull alone on any world: six times as high and as far where one weighs a sixth.
