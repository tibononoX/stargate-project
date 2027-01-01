# The weather's map

## Job

A world's weather as pictures on the card: over the whole world and finer round the eye, at any moment, by the rule and the systems the processor has.
**Not its job**: what the weather is ([weather](weather-and-ground.md)); drawing it: clouds, rain and wet ground will read it.

## Owns

- `draw/src/weather_map.rs`
- `draw/src/weather_map/showers.rs`
- `draw/shaders/pass/weather_map.wgsl`
- `draw/shaders/pass/weather_asked.wgsl`
- `draw/shaders/pass/weather_showers.wgsl`
- `draw/shaders/weather_seen.wgsl`
- `desk/tests/weather_map.rs`

**Door**: `WeatherMap` (`new`, `laid` and `begun` (the same in two: all but its programs, on any thread, then those asked for), `rained`, `beat`, `whole`, `late` (a window still to be moved), `failed`, `bytes`, its `views`, `told` and `smooth` by the names of `READ`), `waits_for` (what of it is not there, in words; with its passes', `Scene::clouds_wait`: for who waited in vain, `desk::clouded`), `asked` (tests and tools alone); in a shader, `weatherSeen`

Door sum: `ba93ad31`

## In and out

In: a `Placed`, its `Made` weather, the hours since the epoch, the way to the eye in its map's frame. Out: a cube of six pictures and two windows, each at two whole hours, with their half sizes; `weatherSeen(d, px)` reads them between the two.

| Picture | Its channels |
|---|---|
| 0 | low clouds: cover, how heaped (0 a sheet), base, top (km over the ground / 12) |
| 1 | middle cover, how heaped; high cover, how streaked |
| 2 | towers, their anvils, how hard it rains (the root of mm/h / 100), what falls (0 rain, 1/3 snow) |
| 3 | the wind aloft, east and north (km/h, 0.5 + v / 320); at the ground, east and north (0.5 + 2v / 320) |
| 4 | the wind that combs the clouds: the drift and the turn round each low, east and north (m/s, 0.5 + v / 100); warmth at the ground now, by the hour ((°C + 80) / 160); fog |
| 5 | in 16 bits: how thick its low and middle column is, its high one |

## How it is built

- **Its programs are its own**: `Programs` leaves out all named `weather_`, and only a `WeatherMap` asks for them. With the weather off, it costs nothing.
- An hour's half is made when that hour comes near: the systems worked out once by the processor and told as a block, then a face a beat, each half size from the
  one before, in a list copied to the pictures. As an hour ends its half is made anew for the next but one, while the other stands alone (`tell`): two halves are enough.
- Its climate's grounds (`Grounds`: land, warmth, dryness, each layer's share, how often and how hard it rains, how it rises and its coast's fog) are a cube of the map's own cells in four layers, turned once a day of the weather's: the next day's worked out ahead, a share a beat (`AHEAD`), a new world's first over `FIRST` beats before its clouds come (`WeatherMap::grounded`; whole in one beat, 25 to 75 ms); a day jumped to, at once.
- **Moved, not laid over**: each moment is read back along its own wind aloft by its time from now, so a band goes on rather than paling and coming again.
- **The windows** (512 and 51 km wide) are planes round the eye's way, one moved made anew for both hours in one beat, once the eye is 0.3 of a half from its middle; one a
  beat, and none twice within `STAYS` beats (2026-12-31: an eye leaving a world fast had both made anew at every one). One that waits stands where it was. They hold what the rule has there.
- **In the list each picture begins at a whole row of the longest**: a window's five go in one copy, and none begins off the 512 bytes Direct3D asks, where wgpu makes a buffer of its own for each copy.
- **The showers round the eye** have a picture of their own (`showers.rs`, 512 km wide, a point a kilometre): one lives half an hour to an hour, so the map's whole hours would show each as a ghost of itself. Each frame
  `rained` tells those alive (`world::weather::round`) by the square of 32 km they reach into and lays them where they stand now; `showersSeen_` reads them, and they take the place of the map's towers near the eye.
- It binds only the world's block in the first group and its own in the fourth: it needs no scene.

## What is modular

A channel: its place in `pictures` (`weather_map.wgsl`), its row above. How fine it is: `side`. A window more: `WINDOWS`, `WeatherHeld_`, the pictures' layers.

## What must hold

- It is the processor's, at its hours and between them, better than one laid over the other: `it_holds_what_the_processor_has`; only the hour that comes is made.
- No world's own number stands in a program's text: `no_world_s_number_is_in_a_program`.

## Why so

Moved along the wind and not laid over: half an hour on, it is a third nearer to the processor's. Two hours are held, not three (some 50 MB each): the half made anew weighs nothing while it is made.

## Cost

On the card, a face or a window with its half sizes: 0.93 ms (an RTX 4060 Ti, timed alone on 2026-12-26: 320 in 297 ms, three times over; only eight in one go, 0.62 each: why is not known). One a beat at the most as an hour comes, a window for both hours as one goes far enough, every eighth beat at the most; else nought.
On the processor, an hour's systems: 0.43 ms, whatever the moment. 143 MB at 512 a face.

## State

Works, by its tests, and in the game: [the clouds from high up](clouds-from-high-up.md) read it. The ground does not yet (weather 3b).
