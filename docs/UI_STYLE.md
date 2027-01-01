# How the interface must look: the gate room's computer

The owner, 2026-12-17, of the conversion's status page: "this kind of UI is now our baseline, describe and save it for future use". Made after a picture they gave of the show's dialling computer ("stargate
computer themed"), drawn again by us, none of its art copied.

**It holds for** every new interface of Stargate Galaxy: menus, settings, the star map's panels, its tools and status pages. What is there already changes when it is redone, not before. The 2D game is a game
apart and keeps its own. What LOOK_RULES says of hints still holds: keys in the bottom right corner, explanations behind a "?".

**The example**: [ui-style/terminal.html](ui-style/terminal.html), the page itself with sample data. Open it in a browser; its CSS is the reference for what is not said here.

## The idea

A control room's screen, made to be read from across the room. Black glass lit blue from within, in a frame with cut corners; thin bright lines; the thing that matters large in the middle, its figures round it.

1. **All on one screen**, nothing to scroll: the letters shrink a little until the columns hold (`fit`). Only on a phone or a narrow window does it become one column that scrolls.
2. **Every figure is real.** The show's screens are full of meaningless numbers: never ours. An empty place stays empty.
3. **One picture in the middle**, and it tells something: here the gate, a chevron a phase.
4. **Plain words, in sentences' letters.** Capitals for headings alone, by the typeface, never for what is to be read.
5. **Colour says a state**, the same everywhere; a word or a shape says it too.

## Colours

| Name | | For |
|---|---|---|
| Ground | `#01070d`; glass `#041421` to `#0a2c47` in its middle | behind all |
| Frame | `#12809b` | the outer frame |
| Line | `#2aa9cf`; faint, at a quarter | rules, borders; between rows |
| Cyan | `#7fe9ff` | titles, bright edges, buttons |
| Blue | `#2c7dff`; headings `#6fa8ff` | drawings, "before" in a comparison |
| Text | `#d3f4ff`; second `#7fb6cb`; first of all `#ffffff` | |
| Green | `#3dff8f` | done, good, the gate's signs, "now" in a comparison |
| Lime | `#cbe83a` | live, times, the small square before a heading |
| Amber | `#ffb02e` | in progress, looked at |
| Orange | `#ff6a2a` | a chevron locked |
| Red | the alert alone (below); in the overview, a frame rate under 30 (`#ff4d3d`, the owner, 2026-12-23) | the player is needed |

## Letters

- **Michroma** for titles, headings and the great figure; **Chakra Petch** (500, 600) for all that is read. Both free (Open Font License); in the game they ship with it, and are credited with the rest.
- Sizes follow the screen: 1 unit = the smaller of 0.86 % of its width and 1.62 % of its height (16.5 px at 1920 x 1080). Text 1 to 1.1, headings 0.82, a panel's title 1.5, the great figure by the picture's size.
- Figures that change are of one width each (`tabular-nums`), so nothing trembles.

## Parts

| Part | How |
|---|---|
| Frame | one teal edge, corners cut at 45 degrees, a few notches along its sides; the glass inside cut the same; a grid of hair lines on it, hardly seen |
| Heading | Michroma, small, blue, after a lime square |
| Panel | no box: a heading, then rows parted by faint lines. Columns part by space, a side bar by one bright line |
| Tile | a filled teal rectangle, thin border: a name, its figure under it; its own fill can be its progress; amber border when it is the one in hand, green when done |
| Row with a state | a small square: empty, half, amber (breathing), green; then the words; then the state said, to the right |
| List longer than its place | fades to nothing over its last 2 units where there is more past them, at its top as at its bottom, little by little as it is scrolled; never cut through a row (the owner, 2026-12-23: "Make lists fade transparent when reaching their viewport limit instead of cutting them abruptly"). In a page: `mask-image`. In the overview: `parts::scrolled` does it |
| Bar | cut in segments like a level meter; two, one over the other, to compare |
| Button | cyan, dark letters, two corners cut; a lesser one is faint text that lights when pointed at |
| Figure on the jumper's HUD | its label an icon in the same thin lines, never words (but the mode in its tab, HOVER, FLIGHT, SPACE, ORBIT, ENGINE OFF, kept in words on the owner's word); its name said only where the cursor is on it; nothing told twice (the owner, 2026-12-26: "Prefer icons than text to pass information and keepe the HUD less cluttered") |
| Shortcut, one that opens a program or a tool | an icon alone, in the drawings' thin lines: no words, and no square nor frame round it; pointed at, it lights and its name is said under it (the owner, 2026-12-23: "Have icons rather than plain words", "don't put those icons in squares") |
| Status strip | a row of tiles along the bottom: times, counts |
| Control hint | in the view's bottom right corner: "Press", the key in dark letters on a filled cyan rectangle, what it does. Flat: no shadow nor outline, on the key or the words (the owner, 2026-12-17: every control hint is made so). **In the Ascended Editor, behind a "?"** in that corner, shown while it is pointed at (the owner, 2026-12-24: "In the AE, hide the control tips under a ? display on hover"); the game shows its own |
| Where one is | top right of the screen while a menu is open: the world's name large (Michroma, 2.5), under it the hour there (1.6), then the coordinates (1.25). Off a planet, "In space" in the place of both (the owner, 2026-12-17) |
| Words over a thing pointed at | in the overview (the owner, 2027-01-01: "better layout, better info, colored text and icons"): what it is first, white or cyan; a faint line; then a fact a line: its icon, its name in the second blue, its figure bright. A figure is lime for a time to come, amber for what weighs or went wrong, green for what went well, cyan for the laptop's. No sentence where a name and a figure will do |
| Toast | a short word for the player that needs nothing of them: top right of the screen (under where one is while a menu is open), a small frame switched on as a screen is (a line across, opened up and down, then its words), a square before one line of words: amber, breathing while something is in hand, steady once it is done or stopped. One at a time; it stays till its sender takes it away. Never for what needs the player: that is the red alert. In the Rust game: `ui::Toast` (the owner, 2026-12-21; first for the dev build's "Rebuilding…") |

**The gate** is drawn from our own gate's measures (`web/src/lib/gate3d/layout.ts`: `BAND`, `ARM`, `WEDGE`, `SHOULDER`) and its 39 signs (`signs.ts` `signOf`, at `mesh.ts` `SIGN`), never by eye: the owner, "Respect the gate's
proportions". Its chevrons lock in the order 1 to 3 down the right, 4 to 6 up the left, 7 and 8 at the bottom, 9, the last, at the top. Its ring stands still: the owner, "Don't make the ring spin".

## What moves

Little, slowly, and for a reason: what is in hand breathes (2.2 s); a chevron comes down, locks and goes back up lit as a step is passed (2.2 s). Nothing turns or scrolls for show. All of it stops where the player asks for less motion.

**A screen opens and shuts as one that is switched on** (the owner, 2026-12-17: "Can we have it animate when opening or closing"): a bright line drawn across, opened up and down (0.3 s), then its words, one block after another (0.2 s); shut the other way, quicker (0.17 s). A page changed: its rows slide in (0.16 s). What is pressed counts at once: nothing waits for it to end, and it can be turned back midway. At once, with no motion, where the player asks for less.

## Red alert

When the player is needed, and only then: the same screen turned red (`.alert` sets the same names anew), a red light swelling and fading behind the words (2.4 s, never a flash), the question large in a red box with an amber edge, what to
do said over it. No sound, unless the owner asks for one. Never for news, nor for what mends itself. A way to try it that says it is a test.

| Name | In alert |
|---|---|
| Ground, glass | `#0d0101`; `#1c0404` to `#5a0d0d` |
| Frame, line | `#c81e1e`, `#e0413a` |
| Cyan, text, second | `#ffb3a6`, `#ffe3dd`, `#e0938a` |
| Amber, lime | `#ffd23f` |
