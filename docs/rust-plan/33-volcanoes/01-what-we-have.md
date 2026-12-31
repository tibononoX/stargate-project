# Volcanoes, 1: what the game has

Part of [volcanoes](../33-volcanoes.md). Marks as there. Read in the code on 2026-12-31 (paths from `rust/`), in our docs, and in the few pictures other sessions kept. **No picture of a cone from 1 km or from 30 km was found, and none was taken: this plan opens no game.** What is said of a cone's look is read from its rule.

## Where they are, and what each is

| | What there is | Held by |
|---|---|---|
| **Which, where, how many** | Done, by the plates: arcs, hot spots and their chains, rifts, a still lid's giants, Io's paterae; big ones one by one, small ones by cells [D: [terrain 2.12](../../terrain/2.12-volcanoes.md)] | `world/src/map/volcanoes.rs` (`Kind`: shield, giant, swell, strato, caldera, patera, seamount; `State`: active, dormant, extinct), `lattices.rs` (`Lattice::Vents`) |
| **The mountain's shape** | One smooth round rule a kind, the same all the way round: a strato cone as `(1 - s)^1.8` of its height, a shield as `(1 - s²)^1.5`; a crater with a flat floor and steep sides. Its slopes are then made rough as any mountain's | `Volcano::rise`, `Volcano::rough` |
| **Rivers on it** | Streams run down its sides in gullies of 60 m at the most, 240 where old ice came down; great rivers are led round it [D: [rivers 5](../24-rivers-and-lakes/05-small-lakes-volcanoes-craters.md)] | `world/src/tiles/cones.rs` (`GULLY`) |
| **A lake in its crater** | In a wet crater or caldera that does not erupt (RW7) [D] | the rivers' own |
| **Which are live** | Active or dormant, on land: world 3000 has 2,082 [D: [the air](../../rust-weather-plan/20-what-the-air-carries.md)] | `world/src/map/fire.rs` (`LiveFire`, `may_live`) |
| **Whether one erupts** | **A fixed fact**: 6 in 100 of the active ones have a first flow that "runs now", for ever. None starts, swells or stops | `fire.rs` `flow_of` (`years` 0), `Drawn::erupts` |

## What a live one lays on the land

| | What there is | Held by |
|---|---|---|
| **Flows** | Up to six tongues, 1.5 to 22 km long, each with its age in years; 3.5 to 9.5 m thick | `fire.rs` `Flow`, `world/rules/made/fire.wgsl` `fireAt` |
| **A living flow's forms** | **Built since my page of 2026-12-26** [D: [the lava plain](../20-the-ground/21-lava-plain.md)]: a channel between two banks, open by its vent, crusted down its length, closed at its toe; the rest clinker | `fire.wgsl` `lavaChannel_`, `lavaShape_` |
| **A cold flow's forms** | Built too: swollen domes split along their tops, tilted sheets, a row of pits where a tube's roof fell | `fire.wgsl` `lavaParted_`, `lavaShape_` |
| **A lake of lava** | In an erupting one's crater, 0.45 of its width | `world/src/map/lava.rs` `LAKE` |
| **Ash** | A grey field round an active steep cone's vent, 0.5 to 6 km, 2.6 times as far one way: **one wind drawn by chance for each volcano, not the weather's** | `fire.rs` `Drawn::ash`, `Drawn::wind`; `lava.rs` `PLUME` |
| **Hot springs** | A field of pools at its foot, their sinter and colours | `fire.rs` `spring_of`, `made/firePaint.wgsl` |
| **What grows back** | By years, warmth and wet; dead trees on ash [D: [fire](../../biomes-plan/14-fire.md)] | `fire.wgsl` `fireShares` |
| **The paint** | Crust in plates, cracks and pools that glow, 1,200 to 16,000 cd/m² | `made/firePaint.wgsl` `meltGlows_` |
| **Its light on what stands by** | Up to eight lamps on molten ground round the eye, one orange (ticket 154, the plain version) | `world/src/patch/fires.rs` `molten_round`, `desk/src/lava_light.rs` |

Of my page of 2026-12-26, **not built** [C: nothing found]: anything that moves (a flow's front creeping, the channel's stream, a fountain at the vent), a skylight alight, smoke or steam over a flow, the glow's colour by its heat. **Steps VO3 and VO4 build them.**

## What is told of it

- **Sights**: an erupting volcano, the highest volcanoes, great calderas and fields of springs are sights of their world, marked on the jumper's glass ("Erupting volcano") and found by an order (`find volcano`) | `world/src/tiles/sights.rs` (`Kind::Burning`, `Kind::Volcano`, `Kind::Caldera`, `Kind::Springs`), `desk/src/hud_sights.rs`.
- **Gates**: one may stand 8 to 20 km before a burning volcano, off its lava and ash; no gate stands on lava, ash or springs, nor within 60 m of them [D: [where gates stand](../29-where-gates-stand.md)] | `lava.rs` `off_fires`, `CLEAR_BY`.
- **The Planet Viewer** draws them over its map by state | `ascended/src/planet/fiery.rs`.

## What is not there at all

| | |
|---|---|
| **Anything in the air** | No smoke over a crater, no steam over springs, no geyser, no fountain, no burst, no column, no ash falling, no glow on a cloud. **The old game's puffs (its `steam.ts`) were never brought over**: no file of the Rust game draws them [C: searched for steam, smoke, plume, geyser, fumarole in every `.rs` and `.wgsl`; the only hits are the gate's own splash and a sun's flares] |
| **Time** | Nothing begins or ends. A volcano that erupts has always done so |
| **The mountain's own build** | No rim that differs round its crater, no crater in a crater, no cone on its side, no scar, no dome, no layers in a crater's wall; one cone is a turned copy of another of its kind |
| **Its own colours** | Lava's black and grey, ash, sinter. No red by a vent, no sulphur, no pale burnt ground |
| **Its sound** | The covers' beds of the sound's plan name lava and vents [D: [the covers](../21-the-sound/04-the-covers.md)]; no eruption is heard |
| **Its weather** | None: [part 10](10-the-line-with-the-weather.md) |

## What it costs today

A pixel asks only the volcanoes that lie on its piece of the land, ten at the most; without that, 2.5 ms a frame at 2560 by 1440 with nothing there [D: fire, measured in the old game; the Rust game's own figure was not looked for].
