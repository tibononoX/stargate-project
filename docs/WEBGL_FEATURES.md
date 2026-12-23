# Play in 3D's features, as the WebGL game has them (2026-12-21)

What today's WebGL game does, feature by feature, as a player sees and uses it: what each screen shows, each key and button, its states, figures and units, what is
kept between visits. Asked for by the owner on 2026-12-21, so the Rust conversion ([RUST_PLAN](RUST_PLAN.md)) can be held to it. Read from the code, not run; what the code
did not settle is said "not sure" where it stands. Not how it is made: each part names its source files in one line at its top.

The game is `web/src/tuner/camera/CameraTrial.tsx`, opened by `web/src/tuner/cameraMain.tsx` (the hub lists it at `/tools/camera`). What it lacks is said in each part too
(no other players, no frame rate setting, no adding an address to the book).

| Part | What it holds | Lines |
|---|---|---|
| [01-maps.md](webgl-features/01-maps.md) | The map screen (M): its four levels, ground, planet, star system, galaxy; going between them; the body and system cards, the clock, search, routes, filters; what is kept | 184 |
| [02-jumper.md](webgl-features/02-jumper.md) | The puddle jumper: boarding, ramp, door, seats, lamps and dimmers, power; hover, flight and space; the HUD's panels and readouts; the nav and its target mark; its hints and binds | 196 |
| [03-dialling.md](webgl-features/03-dialling.md) | The DHD by hand, the address book (search, chips, favourites, picking), the dialling as seen and heard, its time limits, the trip, failures and what resets | 185 |
| [04-menus.md](webgl-features/04-menus.md) | The pause menu and the Options pages Game, Controls, Graphics (its presets), Sound; where each setting is kept | 179 |
| [04b-menus-debug.md](webgl-features/04b-menus-debug.md) | Options > Debug: debug info, terrain overlays, the flight, character, camera, controls and world tuners, Save as new defaults | 111 |
| [05-on-screen.md](webgl-features/05-on-screen.md) | Over the view: the screens before the game, every message, the key hints, the compass, cursors, the "?" tips, the debug figures | 129 |
| [06-controls.md](webgl-features/06-controls.md) | The views and cameras, the mouse, on foot, controllers and devices, the full default key table | 157 |
| [07-world.md](webgl-features/07-world.md) | The rest a player meets: land, day and night, sky, weather, the gate in the world, the character, sound, the address's options (`?jumper` and others) | 144 |
