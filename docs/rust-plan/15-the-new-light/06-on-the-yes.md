# 15, part 06. On the owner's yes: what leaves the game, by file and function

A part of [15, the new light](../15-the-new-light.md), for whoever does the end of L5. Written on 2026-12-25 from the code, before **the yes, given on 2026-12-25** ("Finish the light plan all of it looks amazing, you have my go").
Two commits, each leaving the game whole.

## First: on by default. Done, 2026-12-25

(`--before-air` and `--levels` are refused no more: they draw their colours as light. The tests open the new light; `desk/tests/light.rs` alone the old one, to turn it.)

| Where | What |
|---|---|
| `desk/src/told.rs` | `By.light` true by itself; `--new-light` still taken, saying nothing; `--old-light` the way back; the three refusals (`--before-air`, `--levels`) turned over: they ask for `--old-light` |
| `ascended`, `site` | They open a scene by `open::trust(By::default())`: on with the game. The editor's viewers looked at once, the browser version opened once: floats a colour are to be drawn into there (`pictures::colour`) |
| Tests held to today's pictures (`worlds`, the `whole_worlds_are_drawn_as_today` kind; `desk/tests`) | With `light: false` told, till the second commit |
| `rust/docs/systems/the-light-shown.md`, `docs/LOOK_RULES.md` | The look's reference is the new one from that day: said, with the date |

The second follows at once, on the same word.

## Then: the old way out

| Where | What goes |
|---|---|
| `world/rules/made/globe.wgsl` | `inLight` and one side of each that asks it: `dithered`, `asSeen` (then `rodded`), `painted`, `paintedOn`, `paintedOver`, `lightOver` (then a sum: its 5 callers), `letThrough` (then its own argument); `shown`, `noised` stay for `tone` and what is painted after it |
| `world/rules/falls/shade.wgsl` `landOpen`'s corner; `falls/lamps.wgsl` `listed_`; `falls.wgsl` `shutOver_` | The old answers of L3b and L3c, and in `blocks.wgsl` `Gate_` the old list's fields |
| `draw/shaders/made/` `near_kept`, `pass_colour`, `pass_dhd` (4), `pass_dots`, `pass_gate` (2), `pass_gateLines`, `pass_person`, `pass_sheet`, `pass_sky`; `pass/` `gateLines`, `lay`, `others` (2), `over`; `falls/ship`; `smoothing` (`unevened`, `evened`) | One side of each `inLight()`: 21 in all, `grep -rn "inLight()"` finds them |
| `draw/shaders/programs.txt`, `draw/src/programs.rs`, `list.rs` | The programs `over`, `smooth`, `rays`, `shafts` (their `Light` twins take their names), `When::Today`, `When::NewLight` |
| `draw/src/light.rs`, `scene.rs`, `frame.rs`, `whole.rs`, `pictures.rs`, `programs.rs` (`Trust.light`) | `Scene::new_light` and all that turns it (`light_ready`, `light_turned`); the pictures of eight bits; `shade::air_shade_made` then with the scene itself |
| `desk/src/switching.rs`, `window.rs` (F1), `flown.rs` (`air_shade.on`), `small_lamps.rs` | The turning of it, and the old gate's block (`Block::flat` as it was told) |
| `sim/src/gate_light.rs`, `desk/src/dialled.rs` | The gate's and DHD's lamps as the processor paints them for the old way |
| Tests | `desk/tests/light.rs`: "both ways" goes, the sun in the eye and what a picture may hold stay |

- **The bits**: with the switch gone, the new side must be to the bit what it was with it on: seven views before and after the second commit.
- **What it gives back**: each program is shorter by its old side (compile time more than the card's: the branch is one number's), and a scene that turns no more needs one set of programs.
- **The suns**: `fr.u_light.x` stays in the block, always 1, until they no longer read it; theirs is `.y` (proposed to their session on 2026-12-25).
- **The plants, the weather, the ground** build on the new side alone from the first commit on.
