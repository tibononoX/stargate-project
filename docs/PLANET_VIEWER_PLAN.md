# The star system viewer and the 3D planet viewer

The owner's request (2026-12-09): "The star system viewer should just let you see the star system, and when clicking on a planet, besides giving you
some info, should give you the option to open the 3D Planet Viewer (the current planet info tool we have, as a separate tool, which should have
options to edit the variables, much like the 2D version)."

Today one tool, /tools/system (web/system.html, src/tuner/system/), shows a seed's star system as its first step, then the planet step by step as it
is made (its body, plates, continents, history, sea, mountains, warmth, rain, climate, rivers, valleys, shapes, biomes, gate). It becomes two tools,
each on the hub (web/src/hub/tools.ts), admins only, its code in assets/tools, nothing kept in the browser (what is shown is in the address).

## Phase 1: two tools (done 2026-12-09)

- **The star system viewer** (/tools/system, as today): a seed box (and "Another", "The 3D world"), the game's star map (features/StarMap.tsx)
  filling the page, nothing else. Clicking a body gives its card, as in the game (lib/starMapCards.ts); the gate's world's card has a button, "Open in
  the 3D planet viewer" (a new StarMap prop for what a card adds, used by this tool only: the game's map unchanged).
- **The 3D planet viewer** (/tools/planet3d, web/planet3d.html, src/tuner/planet3d/): the steps of today's tool but its star system (the body,
  then the planet as it is made, to the gate), with their maps flat or on a globe, the finer levels zoomed in, what is under the pointer, the
  numbers; ?seed=&step=&view= as today. A link back to its star system. The making moves off the page's thread into the map's worker
  (camera/mapWorker.ts, made.ts `madeOf`): with edits it is made again each time, some 0.5 to 1 s.
- The hub's two lines; CLAUDE.md's notes; test/hub.test.ts and test/systemViewer.test.ts follow.
- **Both tools have their way back** (the owner's request, 2026-12-09: "buttons to go back one menu, including going back to the tool hub"):
  the star system viewer "‹ Tools", the 3D planet viewer "‹ Its star system" and "Tools" (src/tuner/system/Back.tsx).
- **The hub reorganised** with them (the owner's request, 2026-12-09: "more visually coherent ... trim overly long descriptions to not go more
  than 2 lines"): its groups the game, worlds (from the galaxy down to one scene), sky, sea and sun, the gate, characters and sound, measure; every
  tool a card of the same size; each description two lines at most (`ABOUT` characters in hub/tools.ts, test/hub.test.ts).

## Phase 2: its variables, by hand (done 2026-12-09)

The owner's answers (2026-12-09): the gate's world only (the other planets later); its variables "following the 2D viewer's visuals and UI, but
only modifiable the information relevant to our current planet generation system, gas giant etc shouldn't be part of it. Include only the necessary
stuff for 3D planet generation, like tilt, rotation speed etc, so I can test the generation algorithm with manual parameters".

- A panel in the 2D viewer's look (features/world/controls.tsx: `Group`, `Pick`, `Slider`, `SeedRow`; world.css), each control a number the
  3D planet is made from, "as drawn" (its seed's) until moved, the edited ones marked as the planet editor marks them:
  - **Its body**: its size (Earth radii: its gravity, how high its ranges stand, its air's scale height), its life (none, microbial, complex:
    whether plants hold its banks and carry its rain), how its crust moves (plates, a lid, ...: geology.ts `regimeOf`'s kinds).
  - **Its spin and orbit**: its day (hours), backwards or not, its axis's tilt, its orbit's eccentricity.
  - **Its warmth and air**: its sunlight (Earth's), its air's pressure, its mean warmth (as they make it, or by hand).
  - **Its water and its age**: its water (an even layer, km: Earth's 2.6), its star's age (its continents' share, its inner heat), its ice
    ages (none, mild, strong), its seas' long phase (high, low).
- Each change remakes the planet from those numbers 0.6 s after the last one (on the page, as before; its finer levels in the worker, which takes
  them too), the step and view shown kept; "Back to its seed's" undoes them all; the numbers are in the address, so a world made by hand can be
  shared. Nothing kept in the browser but which of its panel's groups are open (`sectionsOpen`, as every panel's).
- The generation takes them as overrides of its draws (globeMap.ts and its parts take a `Tuning`; the game and Play in 3D never pass one).
- Each control's "?" says what it does to the 3D planet (the help tips' rule); test/tips.test.ts follows.

## Later: the other planets

Its system's other rocky planets and moons opened in the 3D planet viewer, their worlds made from what the map knows of them (their size, their
distance from their star, their air as sky.ts `neighbourLook` has it), each from a seed of its own. Gas giants and stars have no button.
