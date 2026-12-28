# 16, part 8: Ship, a ship's lights and doors on a map of its inside

Part of [16. Flying better](../16-flying-better.md). **Agreed by the owner on 2026-12-28 ("Build it"), by its [mockup](engineering.html)** (open it in a browser: the arrows, Enter, Esc, Page Up and Down; drag to move the map). **Built that evening** (steps 1 to 4, and looked at in both ships); how it is made: [the ship's own screen](../../../rust/docs/systems/the-ships-own-screen.md).

Asked for that day: "I'd like a dedicated screen to control individual groups of light in the jumper AND the tel'tak / Maybe a screen you can open through the options, as a submenu / Which shows a "wireframe" map of the inside of the ships and its doors and lights"; "Kinda like an "engineering menu" I'd say"; "Well you can make mockups first for me to see".

**The first drawing's map refused, the same day**: "Wireframe isn't good, too unreadable / Can we use the actual model of the interior of the ships, simplifief or made to loo "holographic", while hiding the frames that are first in perspective so what's in front doesn't hide the further parts? And maybe keep it to a top-down view instead of an aslant angle". And of its list: "Nest those into dropdowns like "Lights" "Doors" and keep critical not nested like "Power" "Engines" etc"; "By critical I mean "often used", like headlights too for example". And of the headlight: "should fit the headlight of the ship (mostly jumper, as tel'tak has not proper one yet)": now the strip across the jumper's nose (`hull::measures::headlight`) with the game's own beam (`HEADLAMP`: a core of 8°, a spill of 30°); the Tel'tak's a small lamp at the tip of its nose, where its light comes from now, until it has one modelled. Drawn again so, below; not agreed by the owner yet.

## As drawn

- **Opened from the ship's options** (the gear), its first row, "Ship ›" (called Engineering in the first rounds; the owner, 2026-12-28: "rename this as "Ship""); Enter opens it, Backspace or B goes back (in the game Esc pauses, here as in every display). The list becomes the ship's lights and doors, the map forms from the tail to the nose.
- **What is often used is always there**: Power (Auto, as the ship holds itself up now; On; Off), Engine, Headlight. Then **two lists that open under their row**: Lights (its own row sets them all at once) with Night dimming (the cockpit dark off the ground by night, on or off) and each group of lamps; Doors, whose row says how many are open. Enter opens and closes a list, Esc from inside it goes back to its row.
- Left and right set a group by tenths, Enter puts it out or lights it again as it was; on a door, Enter opens or shuts it. The ramp, the hatch, the engine off and the power off ask twice off the ground.
- **Each group's ten notches**: outlined, what it is set to; filled, what it gives now. So a cockpit set to 100 and dimmed for the night shows ten empty notches, not a level nobody set.
- **The map**: the ship's own rooms, the model the game walks one through, straight from above, the nose to the right. Cut open under the ceilings, so that nothing before hides what is behind; drawn as light: its edges as lines, its faces faint, round it its hull's outline. The rooms are lit by what the lamps really throw there, each room's own but through an open door. The group in hand has its lamps outlined in gold, a door in hand is in brackets; a door is pale shut and green open. A white arrow: one's seat. A click on a lamp or a door takes it in hand. A lamp is its own shape and the light round it, the same in both ships, in each one's colours (the owner, 2026-12-28, of the first build's: "Those weird flower "flare" spikes shoulnd't be there, jumper's version is better / Keep colors for each theme tho").
- **The jumper's** is on its glass, in blue, the list down the pillar as its options are. **The Tel'tak's** is one screen in place of its two, wine and gold, the map in coral.

| | Lights (and the headlight) | Doors |
|---|---|---|
| The jumper | Cockpit, Aft cabin, Side lamps, Dashboard, Headlight | Cabin door, Ramp |
| The Tel'tak | Cockpit, Console, Pod room, Pods, Hatchway, Hold, Headlight | Hold door, Hatch |

Its rooms are `make_jumper`'s and `make_teltak`'s (`rust/forms`), written out in `engineering/mockup/rooms.js`; its lamps where the shaders have them: `inside.js`; the map: `map.js`; the rest: `screen.js`, with each ship's own hand ([the jumper's](displays/mockup/glass.js), [the Tel'tak's](../../teltak-plan/hud/mockup/hand.js)).

## The steps

1. Done. **The groups in the rules** (`sim/src/craft/plan.rs`, `Spec::plan`; `sim/src/aboard/groups.rs`): each ship's own list, a name, its icon, whether the night dims it and how far; how far each is up, kept with the ship (`ships.txt`). A third ship brings its list and nothing else.
2. Done. **The light of each group told to the rooms' shaders.** The jumper's has the cockpit, the aft cabin, the sides and the dashboard apart already (`u_power`, `u_panels`; `forms/src/jumper/cabin.rs`); the Tel'tak's has two powers for its thirteen lamps (`teltak_room.wgsl`, `LAMPS_`): one a group. The eye's own reading of a cabin (`InCabin`) goes by the same numbers.
3. Done. **The map from the ship's own meshes on the card** (`draw::cutaway`, the ship's level in hand), as the mockup does it: once into a small picture of where each point is and how it is turned, faces that look down and what is over the cut left out (`map.js`, `PUT`), then drawn as light from that (`SHOW`); again only as something of it changes. Power as the player sets it: `power.rs` (`Power`), which holds itself up alone today.
4. Done. **The rows** (`desk/src/displays/deck.rs`), opened from `displays/go/options.rs`; the map in both HUDs; mouse, keys, controller; the "?" of the controls' page.
5. Flown by orders in both ships by day and by night, done; its frame asks for no memory, held by a test; timed alone on 2026-12-28: the limit's 60 frames a second in both ships, page open or shut, the longest frame 17.5 ms. The owner, the same evening: its lamps drawn as spikes in the Tel'tak, now plain rounded boxes in both; and "the tel'tak hud clips into the hull": its panel stands clear of the cockpit's frames, from either seat ([its HUD](../../teltak-plan/hud.md)). Flying that, the game fell as one's head turned from the panel, its ground's picture asked for larger than a card holds: mended (`hud_pictured.rs`, `FINEST`).

Later, as the owner said of the jumper's power ("we'll add deeper control by player in ship's submenus later on"): this is where it would go.
