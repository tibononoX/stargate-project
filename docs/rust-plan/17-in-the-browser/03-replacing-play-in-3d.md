# Replacing Play in 3D completely

Part of [17. In the browser](../17-in-the-browser.md). The owner, 2026-12-23: **"The browser version should replace completely the Play in 3D from the current rebuild branch"**. So it is not one more tool beside it: once it is ready, the web's 3D game (TypeScript, WebGL2) goes.
**In two steps** (the owner, later that day: "The two can cohabit for a while actually, since some tools relies on Play 3D, the old webgl play 3d wouldn't be playable tho"): first it is no longer played, its address giving the new game; its code stays, for the five tools below, and goes with them, later.
Worked out from the code of `rebuild` at bc69f9eb, by its real imports; nothing removed.

## What goes, and what holds on to it

| | Files | Lines |
|---|---|---|
| Play in 3D's own code, `web/src/tuner/camera/` and its start | 186 | 57,287 |
| Used by Play in 3D and by nothing else, wherever it lies | 52 | 12,638 |
| Of `tuner/camera`, wanted by other tools too | 132 | 44,253 |

- **The 2D game, the hub and the rest of the site use none of it**: they stay as they are.
- **Five other tools do**: the 3D planet viewer (53 of its files), the tree maker (48), 3D models (131), Event horizon (132, for its kawoosh), Ground textures (1). The other twelve use none. So the game alone can go at once, some 12,600 lines; the rest only with those five.
- **131 of the web's 256 test files name it**: sorted one by one, those of the game gone with it.
- **The Rust game reads files of the web's**: the person's model and motions (`web/src/assets/characters`), the sounds (`web/src/assets/sounds`, the 2D game's too). They stay, or move to `rust/`, before anything is deleted.
- **The Rust game's comparisons with the web's** (`rust/today`, `rust/tools/today`) end there: their stored answers stay, none can be made again but from git.

## At the same address

It takes Play in 3D's place where it is, `/tools/camera`, for admins as today, so what leads there goes on working:

- the hub's line, "Stargate Galaxy";
- the Star system viewer's links (`?seed=…&at=…`): the page turns them into the game's own words (`--world`, `--at`);
- the Electron app (`desktop/`), which opens that address. It then shows the same game as `desk.exe`, slower: whether it is still wanted is the owner's to say.

The server's rule for that address (its pages in a frame, for the wormhole) goes, and the one WebAssembly needs comes ([part 4](04-serving-and-keeping-it-alive.md)).

## When it may take its place

**At once, on the test site** (the owner, 2026-12-23: "it's okay if player loses stuff. No need for test site, the rebuild branch IS the test site"). What was to be so before is what is worked on after, each measured on the owner's computer:

1. **As smooth**: no fewer frames a second than Play in 3D in the same views, both measured in the same browser, one after the other (not measured yet).
2. **As quick to start**: no longer than Play in 3D's own, 49 s the first time and 12.7 s after on world 3000 (part [05](../05-fast-and-sound.md), from before the conversion: to be measured again).
3. **All of a trip works**: on foot, the DHD, the gate, the jumper to space and down, the menus, the sound, a pad.
4. **Nothing missing that the owner wants**: the list below, the owner to say of each.

Then, in this order, each its own commit so that one alone can be undone: the address turned to the new page, the old game's start taken out of the site so that nothing opens it, the five tools opened once each; the owner plays it there. Later, whenever the owner wants it: the game's own 52 files and their tests removed; the five tools settled; CLAUDE.md, `docs/LAYOUT.md`, the backlog and the bugs that speak of Play in 3D put right.
Git keeps the old game whole.

## What Play in 3D has that the Rust game has not

Read from the words of both games' menus and panels, and from the Rust game's own lists of what is left, 2026-12-23. Not played side by side: that is done before the change of place, and may add to it.

| In Play in 3D | In the Rust game | The owner's word on it |
|---|---|---|
| **Clouds**, few to storm, picked in its panel | From orbit, by the world's own weather, since 2026-12-27; from the ground not yet | "Clouds for later" (2026-12-21): the rest come with [the weather](../../RUST_WEATHER_PLAN.md), 5 and 6 |
| Towns and fields seen from orbit | None | "We won't need human marks for now" (2026-12-21) |
| The woman | Played since 2026-12-28, a choice in the menu | "not bother with the woman character" (2026-12-21) |
| Any world by its number, typed in a panel | By the page's address (`?world=…`); in the game, by the address book and the DHD | to say |
| Tuners in the game: how the person moves, how the jumper flies, saved as the game's defaults | Not in the game; whether the Ascended Editor has the like is to be looked at | to say |

So far, clouds seen from the ground are the one thing a player would miss at once: the page takes its place without them till the weather brings them (the owner, 2026-12-23).

## For the owner to say, not needed to begin

- **The five tools**: kept as they are with the code they need, for a while (the owner, 2026-12-23). Dropped later, one by one, where the Ascended Editor does their work (its Planet Viewer, its Model Viewer, its trees)?
- **The Electron app**, once `desk.exe` has its installer.
