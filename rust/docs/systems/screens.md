# The screens

## Job

What is laid over the game: the pause menu, the options' five pages (Game, Graphics, Sound, Controls, Interface), the star map (as today's, docs/webgl-features/01-maps.md: the ground, the planet, its star system, the galaxy), where one is (the world, its hour, the coordinates or "In space"), the key hints bottom right, the developer's panel; the settings, kept in `settings.json` and applied at once.
**Not its job**: what the settings change (the beat, the land's reach, the smoothing: their own systems); the sound itself ([what is heard](what-is-heard.md): the Sound page's settings reach it by `Heard::set`).

## Owns

- `ui/src/lib.rs`
- `ui/src/look.rs`
- `ui/src/menu.rs`
- `ui/src/pages.rs`
- `ui/src/settings.rs`
- `ui/src/controls.rs`
- `ui/src/stored.rs`
- `ui/src/pick.rs`
- `ui/src/controls_page.rs`
- `ui/src/tune.rs`
- `ui/src/map/mod.rs`
- `ui/src/map/view.rs`
- `ui/src/map/laid.rs`
- `ui/src/map/system.rs`
- `ui/src/map/clock.rs`
- `ui/src/map/galaxy.rs`
- `ui/src/map/painted.rs`
- `ui/src/map/ground.rs`
- `ui/src/map/looks.rs`
- `ui/src/map/bodies.rs`
- `ui/src/map/grounds.rs`
- `desk/src/afar.rs`
- `desk/src/skyward.rs`
- `ui/src/book.rs`
- `ui/src/dev.rs`
- `ui/src/shapes.rs`
- `ui/src/toast.rs`
- `ui/tests/screens.rs`
- `packet/src/screens.rs`
- `packet/src/map.rs`
- `draw/src/screens.rs`
- `draw/src/map/mod.rs`
- `draw/src/map/blocks.rs`
- `draw/src/map/earth.rs`
- `draw/src/map/outlines.rs`
- `tools/today/earth.ts`
- `draw/shaders/map/points.wgsl`
- `draw/shaders/map/stars.wgsl`
- `draw/shaders/map/marks.wgsl`
- `draw/shaders/map/halve.wgsl`
- `desk/tests/screens.rs`
- `desk/tests/globe.rs`

**Door**: `ui::Screens` (`new`, `frame`, `show`, `drawn`, `holds`, `has_pointer`, `again`), `ui::Input`, `ui::Map` (`seed`, `on`, `now`, `chart`, `book`, `seen`: what the star map is told; `grounds`: the other worlds' grounds the card keeps, `ui::Kept`), `ui::Chart` (its `ground`: the gate's world's ground frame on the card's cube), `ui::EARTH` (the book's Earth's seed: seen from elsewhere, the real one in the Solar System, `map::system_of`), `ui::map_framed` (a system's map framed on its gate's world, for the tests), `ui::MapLevel` (`fitting`), `ui::Here` (its `fits`: the map's level that fits; its `compass`, on foot: `ui::ground::Compass`; its `book`, open, and `aim`: the dot in the view's middle; its `toast`: a word top right, `ui::Toast`, amber square breathing while `busy`, under where one is while a menu is open), `ui::Asked` (its `book`: an address picked, or shut; its `ground`: the ground's view so high, dragged, back over one; its `grounds`: the worlds whose grounds the map asks for, `ui::Want`), `ui::ground` (`Ground`, `Seen`, `Asks`, `Compass`, `GROUND_HIGH`, `FIRST_HIGH`, `far_words`, `icon`, `kept_on`, `off_heading`, `compass`: the ground's level and the compass on foot, as today's), `ui::book` (`Book`, `Entry` (its `gone`, `about`), `sign`: a point of origin drawn, a gate's own in outline, `Route`, `Asks`: the address book down the view's left, the glyph font's letters; `listed`: today's order, filters and search; `Shown`: its filters and stars, kept in the settings; `reticle`), `ui::settings::Settings`; `packet::screens::Shapes` (its `map`: `packet::map::Map`); `draw::screens::Screens` (`new`, `draw`); `draw::map::Mapper` (`new`, `draw`: the star map in the game's view, under the screens, told the worlds' grounds on cubes by the numbers its draws name them by, `cube`), `draw::map::earth` (`picture`, `SIZE`: Earth's land, byte for byte today's); `desk::afar` (`Afar`: `beat`, `told`, `cubes`, `of`, its `kept`; `Ask`, `which_of`, `want_of`, `mean_of`, `MOST`, `MOST_FINE`, `SMALL`, `FINE`, each kept's `mean` read back without waiting and its `top`: the worlds' grounds kept on the card), `desk::skyward` (`Skyward`: `tell`, `asked`, `places`, `beat`, its `afar` and `wanted`: the sky told the grounds kept, and what it and the map ask for). In the program, `desk`'s `Screened` gives them what they need and applies what they ask ([the window and the devices](window-and-devices.md)).

Door sum: `d7a13d28`

## In and out

In: what the window did (keys, the mouse, the pads' presses and sticks), where one is (`Here`, from the flight: `whereabouts::here_of`). Out: `Shapes` (corners, colours, runs each with its cut and picture, the letters' pictures changed) drawn by `draw` over the frame before it is sent, and under them the star map's (`Shapes.map`: today's programs and what each is told, by name); `Asked` (quit, the settings changed, the hour asked, the developer's keys). Esc opens the pause menu and goes back a step; M the star map; F3 the developer's panel.

## How it is built

`ui` lays out with egui (its core alone, no window or card of its own) in points of 1/16 of a unit, a unit being 0.86 % of the width or 1.62 % of the height, the smaller: as the gate room's computer (the site's UI style). Its shapes are cut into triangles there and handed over as plain lists; `draw` keeps the letters' pictures by id and draws the lists with one program, each run cut to its rectangle. The layout is the mockup the owner approved (the artifact "Stargate Galaxy menus"): the pause menu at the left, halfway down, its entries wide; the options at the left the screen's height, their head (Back, the title, the page back to its defaults) over their tabs down the left and the page beside them. While a menu is open a faint vignette darkens the screen towards its edges, smoothly and the same at each corner, so where one is reads over any sky (`look::vignette`). A button that opens another screen goes through `Screens::show`, as Esc does, so what is drawn follows. A frame opens as the gate room's: a line across (0.3 s), then up and down; its words come in 0.2 s, it shuts in 0.17 s, a page's rows slide in in 0.16 s; all at once when "Motion of the view" is 0.

The settings, today's to this one (the log of the status page, "Phase 8: the settings kept and dropped"): **Game**: the worlds' clock (Held, 1x real life, 10x, 60x, 300x), the hour here, the view's width, its motion (head bob, the camera's following; 0 for none), units. **Graphics**: a quality (Low, Medium, High, Ultra) that sets the four below, or each alone: land (its pieces' fineness), ground up close (the near ground's and the parallax's reach), trees (how far), grass and small things (how far); window or full screen, frame limit, edge smoothing (Off, Simple, Several frames), graphics API (at the next start). **Sound**: all of it, five kinds, headphones or speakers, loud and quiet (Night, Normal, Cinema): heard at once. **Interface**: the menus' background, how solid (75 % at first). **Controls**, all of today's and laid out as today's page, its five parts headings that open and shut, all shut at first (the owner: "main categories ... should be dropdowns, collapsed by default"; `look::section`, `Pick::parts`) (the owner, 2026-12-21: "lost all curves, invert settings"; then "webgl ui was much more intuitive"; `controls_page.rs`): **On foot**, a key each and the game's own keys (Use, Change the view, Star map, Address book), a line each pressed to wait for another, Reset the keys on foot; **Looking round** (the mouse, up and down the other way, the arrows' and the right stick's speeds, softness); **Controllers' sticks**, a line each (the right stick across, up and down, the left stick to one's speed) opened below it to its curve drawn, its curve and the right stick's dead zone; **Flight**: keys to full, the mouse stick and its return, then each way of going and turning a block, its binds a line each (a pair of keys pressed to bind both again, its minus way then its plus; a stick opened below it to tune it as DCS World's, `tune.rs`: invert, a throttle's full range, dead zone, saturation X and Y, curve, drawn with where the stick is now), each taken off by ×, then + Axis and + Keys; each of the jumper's buttons a block with its "?", its keys and buttons a line each, ×, + Key or button; Throttle reverse once a throttle has its full range; Reset flight; **Devices**, each controller plugged in, its sticks and the buttons held, live (`Input.pads`). Esc while a pair just added waits takes it off again. Today's "Read a device directly" (WebHID) is the browser's: gilrs reads every device whole.

The star map is drawn as today's, on the card and not by the menus (lib/glMap.ts, lib/glGalaxy.ts): over the whole view, space behind (its band of far light and its 6000 far stars, the system's own sky), no frame nor grid; the galaxy's disc from a picture of its glow drawn once (1024 px, its smaller copies made by halving), its 42,000 stars and boxes of the next ones round what the camera looks at; lines as ribbons; the systems as small suns. Today's GLSL for them is put into WGSL by `tools/today/mapShaders.mjs` (`draw/shaders/map/made/`, their blocks in `draw/src/map/blocks.rs`); what WGSL draws otherwise (points of a size: quads) is written by hand beside it. `ui/src/map/painted.rs` makes what each is told, as today's: the far stars, the galaxy's stars, the ribbons, the gate's and the rings' marks; the galaxy's routes are today's `drawWays` (an arc from one's own system as high as 0.13 of how far it goes, a stem down to the galaxy's plane and its cross). The planet and the system draw their bodies by today's programs too (`ui/src/map/bodies.rs`, glMap.ts `draw` and `mapLines`): each body a star, a black hole or a world, farthest first, its colours then its depth, told its look as today's makes it (`ui/src/map/looks.rs`, lib/starMapLooks.ts: a star by its kind and heat; the gate's world by its land, seas, ice, clouds and air; a giant's bands, storm and rings; a neighbour by its colour and air; the Solar System's worlds as known), its axes as seen and the light of its stars; the orbits with their trails, the habitable zone, a pulsar's beams and a magnetar's field, hidden by what stands in front of them; the small gate round the gate's world and a ring round what is picked or pointed at, over everything. The world one is on, when it is the gate's, has its own ground on its ball, as today's (`u_cubed` 1): the card bakes it on a cube ([a world on the card](a-world-on-the-card.md), `Globed`), and the program reads it by today's ground frame (`whereabouts::ground_frame`, groundFrame.ts: the gate's prime meridian, its east and its pole on its map's frame); till the cube is there the Mapper tells it 0 and the look stands in. Marks on that ball (where one is, the gate, the way the camera first faces) go by their longitude east of the gate's, as today's onBall: the chart's longitudes are its map's own, from the sunward meridian. Earth seen from elsewhere (the book's Earth, seed 0) is the real one in the Solar System, as today's `worldOf`; its ball shows its own land (`u_mapped`) from today's picture of it, filled from today's outlines (`tools/today/earth.ts` writes them into `draw/src/map/outlines.rs`; `draw/src/map/earth.rs` fills and blurs them, byte for byte today's, 720 by 360), put on the card the first time a world is drawn. Play in 3D makes no Earth of its own yet: one on seed 0 is on that seed's world, and its map shows that world's system, as its sky does. The other worlds have their own grounds too, as today's (StarMap.tsx `neighbourGrounds`, glMap.ts `groundShown`): the map asks for a rocky planet of the system that is not the gate's world, or another system's gate's world, once its ball is 6 px round its middle (`ui/src/map/grounds.rs`, the one shown biggest last; none in the Solar System seen from elsewhere, which Play in 3D does not make), and the game keeps them on the card (`desk/src/afar.rs`): one at a time, the last asked first, the world made on the jobs' threads (its map, the squares round its gate, its sky and land as when one goes over to it), its moment told far over its gate at the game's time, then its ground baked by the very program that bakes the world one is on's (`Scene::bake_elsewhere`, [a world on the card](a-world-on-the-card.md)) from its own map and numbers, kept 128 points a side as today's, its world let go of; 16 kept, those wanted longest ago let go first. The map draws each ball with its cube (`cube`, the number it is kept by; 0 the world one is on's), by its own ground frame, faded in over 0.8 s with today's smoothstep if its ball was drawn without it just before, else at once. So a world looks the same from the map as once one is on it: World 3000 baked from elsewhere is World 3000's own bake (`other_worlds_grounds_are_their_own`). The sky reads the same kept cubes (`desk/src/skyward.rs`, today's world.ts askShownGrounds and planetsFrom's `ground` and `near`): told before each moment which of its bodies the card keeps (each planet, moon or the world itself from far out, by its place on its system's map), it lays each on its disc ([a sky at an hour](a-sky-at-an-hour.md)); it asks for those in the view drawn 4 px across or more, and for one drawn 250 px across a finer ground, 512 a side, kept till it is under 150 px, so nothing is baked for what cannot be seen; the scene copies each into the sky's places ([a world on the card](a-world-on-the-card.md), `SkyGrounds`). One bake, one look of a world from afar to landing, as the owner asked (2026-12-21: 'the consistency of the planet hold until it's not visible anymore'). Bodies under the horizon are not in the sky's list, so none is asked for ([a sky at an hour](a-sky-at-an-hour.md)). Each small ground kept is read back once, not waited for, and what it reflects on the mean told to the sky, which lights its body by it; the finer one's highest land too, for the relief of the planet holding the eye. Stand-ins: the gate's world's look is Play in 3D's own land colours (`rules::palette::land_cover`), not the 2D game's palette today's reads.

The ground is today's (MapScreen.tsx, mapLevels.ts): the game's own camera rises over the player (the rig's map, `RigSettings::map_far`) as high as the wheel asks, 150 m to 6 km, a notch 1.25 times, eased; flying the free camera, the view is over it, as high over the ground there, at the map's tilt (72°), its heading the camera's (today's `groundView`: `Walking::aloft`); a drag moves the view, the land held under the mouse (today's `panBy`, at most 40 km off), and it goes back over the player when asked or when the map shuts. The gate's mark is put where the game drew it (`whereabouts::ground_seen`, today's `onScreen`), kept at the view's edge the way it lies; a click puts it on the compass at the top of the view on foot (`ground::compass`, today's Compass.tsx: 360 points for 120°, its bearing from the map's north).

While a screen is open, play hears none of the keys, the mouse or the pads (`Running::key`, the window's events). The settings' file is read only by a run that plays (`screened::plays`); a shot, a time, a tour keep the game's own numbers.

## What is modular

- **A setting**: its field in `settings.rs`, its row (`pages::row`: its name and "?" in one column, 17 units, what sets it after, so every page's bars start at one place) (clamped in `Settings::read`), its row in `pages.rs` with its "?" text, its effect in `desk`'s `Screened::apply`; `settings_are_written_and_read_again` holds it. A page: a `Page` (`ALL`, `name`) and its function in `pages::page`.
- **A figure shown live** (a frame rate, a speed): a field of `Here` (`lib.rs`), filled by `desk`'s `whereabouts::here_of` from the `Flown`, or by `Screened::draw` from what the window gives it; drawn in `drawn_ui`. The hints are made again only as one sits or stands (`Screened::hints`).
- **A bind**: a pressed thing of play is a button of `sim::binds` (`BUTTONS`, `Binds::default`; their count is in `sim/src/binds.rs` and `ui/src/stored.rs`, 7 today), named in `controls.rs` (`BUTTONS`, `rows`, which puts all of them under "In the jumper"), read by `desk/src/controls.rs` (`Controls::read`, while seated); a key that works anywhere is one of the own keys (`Controls.own`: Use, Change the view, and the star map's, which the screens alone read).
- **The menus' motion**: `OPENS`, `WORDS`, `SHUTS`, `SLIDES` (`lib.rs`). Their glass: the Interface page's "Menu background" (`Interface.glass`, 75 % solid at first), drawn by `look::framed`; the colours and letters: `look.rs`.
- **The developer's panel**: a line from `whereabouts::here_of`; a button: a `dev::Do` and its line in `dev::BUTTONS`, its key in `desk`'s `screened::key_of`, what that key does in `Running::pressed` (`desk/src/window.rs`), a key of its own that nothing else takes.
- **A level of the map**: `map::Level` (its name, its icon in `map::icon`, the level that fits in `Level::fitting`) and what draws it: the ground's panel in `map::ground`; the planet and the system in `map/system.rs` (`Sys`: its camera `view::Eased`, its layout `laid`, its clock `clock`); the galaxy in `map/galaxy.rs` (`Gal`: the address book's systems, each where `rules::galaxy::Galaxy::place_of` puts its address; its list shares the book's filters, `book::listed`); what it asks of the game's view: `map::painted`.
- **A figure on a body's card**: `Sys::figures`, from the rules' own (`rules::bodies::SystemBody`); distances by `system::distance`.
- **A toast** (UI_STYLE, Parts): `Here.toast = Some(Toast { text, busy })`, from `desk` (as `Screened::building` does for the dev build); `None` takes it away. Drawn by `toast.rs`, switched on anew each time it changes; `busy`: its square breathes.

## What must hold

- The settings written are read again the same: `settings_are_written_and_read_again`; every slot of the list: `every_slot_is_read_and_set_the_same_way`.
- A click on Options opens them and draws them: `options_is_opened_by_a_click`.
- Esc opens the menu and shuts it, a step at a time: `esc_opens_the_menu_and_shuts_it`; with no motion, at once: `the_menus_open_at_once_without_motion`.
- Every screen is drawn on the card, and draws nothing where it is not; the star map's levels but the ground, space over all the view: `every_screen_is_drawn` (its pictures left in `out/screens-*.rgba`).
- Today's map programs are good WGSL: `today_s_map_programs_are_good_wgsl`; their numbers laid where the blocks have them: `numbers_are_laid_where_the_block_has_them`; today's seeded numbers and star colours: `today_s_seeded_numbers`, `heat_colours_are_today_s`.
- Each system where the rules put its address, its height third, as today's: `each_system_is_where_its_address_puts_it_and_the_galaxy_keeps_them_in`.
- Earth's picture is today's byte for byte: `earth_s_picture_is_today_s`; Earth seen from elsewhere is the real one, drawn from it: `earth_from_elsewhere_shows_its_own_land`, `earth_s_ball_shows_its_own_land` (its picture left in `out/earth-sol.rgba`).
- The other worlds' grounds are asked for once their balls are big enough and fade in as they come: `other_worlds_grounds_are_asked_for_and_fade_in`; each is its own, baked by the program that bakes the world one is on's (World 3000 baked from elsewhere is its own bake; a neighbour not), in a second or two, and the sky reads the same (the neighbour in World 3000's sky has its ground's place, its turn, and that place its kept cube): `other_worlds_grounds_are_their_own` (the neighbour's faces left in `out/afar-3000.rgba`, 128 by 768).
- The planet's map of the world one is on lays its baked ground on its ball, a place where the map puts it (by its longitude east of the gate's) being where the cube has it: `the_planet_s_map_shows_its_ground` (its picture left in `out/planet-3000.rgba`, 1280 x 720, its rows upwards).

## Why so

egui (MIT or Apache): menus with text, lists that scroll, a search box, laid out each frame; its own renderer wants wgpu 30 where the game has 31, so `draw` has its own, 150 lines. The letters: Michroma and Chakra Petch (SIL Open Font License, their texts beside them in `ui/src/fonts/`), the gate room's.

**The laws' exception**: egui asks for memory as it lays out, so a frame with a screen open does; with none open and no hints nothing is laid out, and the hints are laid out only as they change.

## Cost

Not measured yet (phase 9's benches): what each setting costs is to be said beside it from them.

## State

Works: the menus, the five pages, the sound's settings heard, the settings applied and kept, the list of binds, pads, the star map's four levels (the ground from above, the player's own camera raised, dragged, its gate's mark, over the free camera too while flying, the legend, the compass on foot; the planet and the system in 3D, the world one is on and the other rocky worlds with their own grounds, their bodies, orbits and marks by today's programs, with Bodies, Whole system, Habitable zone, True scale, its clock and a body's card; the galaxy: the book's systems, routes, names, a scale bar, the Systems list with its search and filters, a system's card with Set destination, Star system, To the DHD), where one is, the hints, the developer's panel. Not yet: the drawn size (with the upscaler), shadows' and sun shafts' quality (no knob in Rust yet), names of worlds (a seed's number for now), the quality presets' figures from benches (phase 9).
