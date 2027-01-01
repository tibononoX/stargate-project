# The Tel'tak's HUD

## Job

What the Tel'tak's pilot sees of its flight: a sheet of light that stands in its cockpit, over the console's near edge, as in the show ([its mockup, the owner's words and pictures](../../../docs/teltak-plan/hud.md)). What it tells, its keys, its lists and options are [the jumper's](the-jumpers-hud-displays.md): here, only how a ship of this sort shows them, and where.
**Not its job**: what is shown and what its keys do ([displays](the-jumpers-hud-displays.md), [places](the-jumpers-hud-places.md), [in space](the-jumpers-hud-space.md)); how a mark is drawn ([the HUD](the-jumpers-hud.md)); the cockpit ([the Tel'tak](the-teltak.md)).

## Owns

- `desk/src/displays/light.rs`: where the sheet stands, how it bends
- `desk/src/displays/plates.rs`: its colours, its plates, bevels and signs
- `desk/src/displays/tablet.rs`, `desk/src/displays/tablet/band.rs`, `desk/src/displays/tablet/shown.rs`, `desk/src/displays/tablet/ahead.rs`: its screens and their places; the band of figures; their plates and the ring; the way ahead on the glass
- `desk/src/displays/go/plated.rs`, `desk/src/displays/under/plated.rs`, `desk/src/displays/ship/plated.rs`: the three displays on its screens
- `desk/src/hud_modes/tablet.rs`: all of it laid, mode by mode; `desk/src/hud_modes/flat.rs`: the ground under a hover, on its screen
- `forms/src/teltak/lit.rs`: the ship in small, in light

**Door**: `sim::craft::Hud` (`Rim`, `Tablet`), a ship's own (`Spec::hud`); `Displays::{tablet_begun, tablet_plates, tablet_floor, tablet_land, tablet_laid}`, `ByMode::lay_on_sheet`; `Light::{of, on, point, plane}`; `Hand::{plate, wine, gilt, roof, arrow}`; `tablet::ahead::{ahead, Way, FAR}`; [the ship's own screen](the-ships-own-screen.md) in place of its two (`deck::plated`); `teltak::lit::{lit, posed}`.

Door sum: `8f34ce48`

## In and out

In: what the jumper's HUD is told ([displays](the-jumpers-hud-displays.md), "In and out"), the ship's own place and ways as the eye has them, "Screens" (`ui::settings::Game::hud_sides`). Out: marks on the same list as the jumper's (`hud_painter.rs`), those of the sheet after those of the glass (`Block::split`), each kind held to its own plane.

## How it is built

**Which HUD a ship has** is told in its `Spec`: `Hud::Rim`, lines along the windshield's rim, or `Hud::Tablet`. `Flown::hud_laid` asks that and nothing else of which ship it is: another ship picks one of the two, or brings a third.
**Three depths.** The sheet of light, 0.45 m before the eye (`light.rs`), on this side of all the cockpit is made of, its screens together or at the sides; the way ahead, some metres out along the ship's nose (`tablet/ahead.rs`, `FAR`), so that the post and the frames hide it as they would; names and orbits, where they are. What stands before a mark hides it, by the plane it is told to be in.
**It stays in the ship**: laid in its own picture's points (`light::POINTS`), it is put on the window by the ship's place under the eye, so that one looks round it, or leans, and it stands still (the ground on its screen is not drawn once that is out of the view: `Sheet::sees`); its seat left with the engine on, it stays lit there ([the HUD](the-jumpers-hud.md), "Its seat left"). From outside it is flat on the window, without the way ahead, a third smaller and its plates fainter (`hud_outside::{SMALLER, FAINTER}`; the owner, 2026-12-28: "external HUD is too big and not discreet enough"), and no screen comes up there by itself.
**Its plates** (`plates.rs`) are triangles of light that let little through (`Plate`), a lit edge above, a dark one below; the jumper's cyan and white said on it come out gold and ivory (`toned`), so that what the two share is drawn once.
**Its screens** (`tablet.rs`): the band parts and one or two rise from it, in the middle or at the sides; in a hover and in orbit the ground's or the body's comes up by itself, low. In a hover it is a flat map (`flat.rs`; the owner, 2026-12-29: the block "actually clips through the UI"): seen from straight above, the ship in its middle, its nose up, in bronze and dark red, too steep barred, laid between its screen's own corners so that it never leaves it (`it_never_leaves_its_screen`); beside it the same ground cut from tail to nose, the ship over it as high as it is. One coming, going or growing takes from 0.2 to 0.35 s.

## What is modular

- Another ship's HUD: its `Hud`, above. A colour or a plate: its line in `plates.rs`. A screen: `tablet::Screen`, its place in `SCREENS`, its picture beside the display it shows.
- The ship in small: `Spec::little` (its parts, their places, their colours, its size against the jumper's).

## What must hold

- In its list a planet has its ringed sign, a moon a small ring, each joined by a line to the one it goes round (the owner, 2026-12-29: "doesn't list the system's bodies properly it seems": both were near the same ball): `each_body_is_joined_to_the_one_it_goes_round`.
- It stands still in the ship as the eye turns: `it_stands_in_the_ship`; the level is where it truly is: `the_level_is_where_it_truly_is`; no frame of the cockpit cuts into it, from either seat: `nothing_of_the_ship_stands_before_it`.
- Its screens each at their place, coming and parting: `its_screens_have_their_places`, `they_come_and_part`; what the cursor is on is what is drawn there: `its_rows_are_under_the_cursor_where_they_are`, `its_buttons_are_under_the_cursor`.

## Why so

The owner asked for another look and the same functions (2026-12-27): so the displays' state, keys and sums are one, and each ship's drawing its own.

## Cost

Not timed yet.

## State

Written on 2026-12-27; being tried in the game.
