# 06. How others do it

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). Games and papers, read 2026-12-22, and what we take from each. Sources `[W…]` in [part 14](14-sources.md). Marked **(wiki)**:
read in a players' wiki or a modder's notes, not the maker's own words.

## Weather shared by many players

| Game | How | What it teaches |
|---|---|---|
| **Final Fantasy XIV** [W61] (from players' reading of its code) | The world's clock in 23-minute windows; one 32-bit hash of the day and the window's hour, `% 100`; each zone a table of shares that adds to 100 | **A formula of time needs no messages**: it holds for any number of players, after a reconnection, and gives forecasts (players hunt rare weathers by them). But the one number serves all zones at once, nothing moves, and the weather jumps at each window |
| **Valheim** [W62] (wiki) | A value "common to all clients" from the world's time, picked through each biome's weighted list | The same, per biome |
| **Sea of Thieves** [W65] (wiki) | One storm on a fixed looping path, the same on every server | **A moving storm as a closed form of the absolute time** |
| **World of Warcraft**, as an emulator does it [W63] | Each zone redrawn every few minutes on the server (30 % unchanged, 30 % milder, 30 % worse, 10 % anew) and sent to its players | A chain kept on a server: state, sent; what we do not do |
| **DayZ** [W68] (wiki), **Far Cry 6** [W70] | The server sets a forecast and the time to reach it, the clients follow; Far Cry 6 a preset an hour per region, five-day cycles, sent for co-op | Regions blend, never switch at a line |
| **Minecraft, Terraria** [W64, W66] | Rain on timers, kept and sent | |

## Weather that looks good

| Game | How | What we take |
|---|---|---|
| **Horizon Zero Dawn, Forbidden West** (Guerrilla, Schneider) [W71, W72, W73] | A map of the weather: cover, what falls, cloud kind; the next state picked by chance among those the hour allows, blended in 10 to 30 s; ten large zones and seventy small; clouds drawn within 35 km; since 2022 fields of cloud bottom and top heights and kinds, procedural fields summed with each region's | **The weather map** as the meeting of logic and look; types and heights by channel |
| **Red Dead Redemption 2** (Rockstar, Bauer) [W74] | A map of two cloud layers over the whole 32 km world at 512² (62 m a texel), made on the card from masks and noise by weather and hour in 0.04 ms on a PlayStation 4; a fog map 512² over 8 km; "localized weather" left for later | **The map made on the card each time, cheaply** |
| **Microsoft Flight Simulator 2020, 2024** [W77, W78, W79] | The real weather from Meteoblue, every 15 minutes; held on the card; a preset holds layers (bottom, top, density, scattering), winds with gusts, rain in mm/h and its kind, snow on the ground in m, storms 0 to 1 | What a layer of weather must say |
| **X-Plane 12** [W80, W81] | Real reports blended with a forecast; a base weather per square degree with variation added; changes faded over one to two minutes | Variation over a coarse base |
| **SpaceEngine** [W82] | Up to ten cloud layers a planet; bands (how many, how they wave and twist) and cyclones (how strong, how often, how many) as knobs; one great storm on a locked world | **The look of a world's clouds from space by a few seeded numbers**; but nothing happens in it: no time |
| **No Man's Sky** (Worlds Part I) [W83] | Clouds remade; cover by planet, by time and by local weather; no rain drawn where the cover is too thin; storms bring particles, fog and swell | Rain only under its clouds |
| **Kerbal Space Program**, Blackrack's clouds [W100] (forum) | A cover map as the odds that modulate 3D noise; clouds kept as cube maps; from orbit to the ground | A planet's clouds from orbit to the ground in a game |
| **Ghost of Tsushima** [W76] | One wind for the world, its strength varied by noise in time; small whirls summed by brute force, no fluid | **One wind** that the grass, the leaves and the cloth all read |
| **Assassin's Creed Shadows** [W75] | A procedural weather and cloud simulation; seasons by the story | |
| **Star Citizen, Elite Dangerous, Starfield** | Volumetric clouds shown; how their weather is chosen and shared is not told | |

**Clouds that look painted** [W111, W117] (how each draws its clouds, measured: [part 07](07-clouds-drawn.md)):

| Game | How | What we take |
|---|---|---|
| **The Witness** | First a painted dome (mostly plain blue, and sharp clouds need huge pictures); then a procedural gradient with painted layers; far clouds flat cut-outs, near puffy ones from crossed planes like its plants, shaded softly with no cloud shading another, normals bent out from each cloud's middle, a glow towards the sun | **Uniform masses, one large soft gradient, the glow round the sun**: the look to aim the light at |
| **Sea of Thieves** | Solid meshes lit cheaply as if light went through them, drawn at a quarter size and blurred, edges made fluffy by a warp, far ones cut crisp | Crisp far edges, soft near ones |
| **Ghost of Tsushima** | Clouds, haze and particles all lit from the same tables of the air, then shifted as a whole by artists | One light for clouds and air |
| **Genshin Impact**, **Zelda: Tears of the Kingdom**, **Sable**, **Firewatch** | Layers of painted sprites over a procedural dome; sparse volumes with far ones flat; fog by biome carrying the depth; fog coloured from a painted ramp by distance | |

**No game was found with weather that moves across a whole planet in fronts and storms, seeded, as a pure function of time.** SpaceEngine has a world's look
without time; the flight simulators have real data; the shared ones (FFXIV, Valheim) have time without place. Ours joins the two.

## Papers and techniques

| | What | Where we use it |
|---|---|---|
| **Counter-based random numbers** [W84, W85, W86] | A number from a hash of a key and a counter, in any order, on any thread: Random123's Philox and Threefry; the card's hashes (pcg3d, pcg4d, xxhash32) ranked by quality and speed; "noise-based random numbers" | Every draw of the weather keyed by integers: the card's only from `base::stream::cell`, whose WGSL twin is `one3`; `Stream` for the processor's own lists |
| **Weather generators** [W89] (Richardson's, its descendants) | A wet or dry chain a day, amounts drawn after; their numbers made to match a place's months | The climate's shares as the target |
| **Overdispersion** [W88] (Katz and Parlange) | Simple generators make every month too alike; a slow index of the circulation mends it | **Regimes** |
| **Clustered rain** [W89] (Neyman-Scott pulses) | Storms arrive at random, each with a cluster of cells, each cell with its life and strength; fitted to a place's statistics | **Cells** in clusters, children of systems |
| **Coupling from the past** [W87] (Propp and Wilson) | A chain's exact state at any step without running it from the start | Weighed for the regimes and left: its runs are geometric and it switches a sector at once (part 04) |
| **The Boolean model, Campbell's theorem** [W90, W91] | How much of the ground random shapes cover; the mean and spread of a sum of shapes at random places | The far cover of cells; not the evening of the fields, whose systems are not at random (part 04) |
| **Worley's cells** [W92] | Points placed in each cell of a grid on the fly, the nearest found by looking at the neighbours | The cells' grid |
| **Domain warping, curl noise, flow maps** [W93, W94, W95] | A field twisted by another; a flow without sources, from noise, asked anywhere; a texture slid along a flow, two phases to hide the reset | Fronts as a twisted air mass; wind's whirls; the clouds' drift (bounded in age, or noise sheared by the jets turns into streaks) |
| **Floating point the same everywhere** [W96, W97, W98] | WGSL does not fix rounding and may reorder or fuse; its sine is accurate only on [−π, π]; Rust's own sine and exponent may differ by platform; whole numbers wrap the same everywhere | Decisions in whole-number hashes, `base::sums` (libm) and the made Rust of one WGSL rule fed only shared inputs, on the processor; the card only for looks |
