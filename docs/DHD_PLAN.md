# The DHD (asked for by the owner, 2026-12-07)

The owner's request: "a Better DHD", with pictures of the show's. One DHD modelled on the Milky Way's, used twice: as the panel
one dials on, and standing in front of the gate. One phase at a time (the working rules). No new dependency.

## What was chosen (the owner, 2026-12-07)

- **Earth dials on the SGC's keyboard** (asked for later the same day, with photographs of one: "The SGC's keyboard", below); so do
  the players' planets that dial as it does (`dialMode: 'earth'`). The live app's grid of glyphs is left only where the graphics card
  doesn't draw the scene. No DHD by Earth's ramp.
- **Its proportions are the pictures'**, as near as can be. They were measured, not guessed: the photograph's camera worked out
  from the dial's circles, then the dish, its rim and the arms read off it (`lib/dhd/layout.ts` `HEAD`, `OVAL`; `mesh.ts` `RIM`). The dish
  is an oval, 1.7 dial radii to each side and 1.4 in front, which the dial nearly fills from front to back; the rim goes on
  behind as two arms, a third as thick at their ends, in line with it, the dish's back edge just under them.
- **Its side** (the owner's request, 2026-12-09, from a picture of the show from its side, photographs close up and the bare casting; the photograph's camera worked out again from
  the two rings of keys): the rim goes on as the arms level with it, nearly a circle 63 cm from the dial's middle, wider than the dish and reaching further back, clear of
  it, the small cuts fading out towards their tips. They had been taken for higher and further forward, which looks the same from in front. The dish curves over behind, in a wide
  soft roll, and under (`mesh.ts` `dish`).
- **Its legs** (asked for with the panel, from two more photographs): six thick, flared legs in pairs, two feet together then two tops,
  round a dark ribbed core; the head leans 31 degrees towards whoever stands at it, its dish's middle 0.82 m up (`mesh.ts` `LEAN`,
  `STANDS`, `LEGS`).
- **Round the dome** (reworked at the owner's request, from the photographs close up): a flat band with 32 small teeth pointing out, and
  under them a steep pleated skirt down to the keys, a ridge under each tooth (`mesh.ts` `BAND`, `SKIRT`).
- **Each planet's own point of origin** has a key among the others, at another place on each (since 2026-12-17: docs/GATE_PLAN.md).
- The look is the game's: flat, crisp tones, never marbled. In line with the gate since 2026-12-08 (the owner's request: "dark and a little brownish compared to the gate"; the keys'
  blue, violet and ochre patches "awful"): the gate's dark stone and grain (`gl3d.ts` `SPANGLE_GLSL`), a little browner, the keys' patches hardly apart, the unlit dome a little duller.

- **In the Rust game, since 2026-12-25**: a bronze from the owner's photographs of a prop (near black, soft golden brown clouds, satin), lit as the jumper is; no painted shade, over its stand's upper half, round its keys or at its foot; its keys as they were, never the
  prop's colours. rust/docs/systems/the-dhd-drawn.md.

## Phase 1: the dialling panel (done 2026-12-07, for the owner to try)

- `features/DhdFace.tsx` in the drawer of `features/Dhd.tsx`, on the planets that dial with a DHD. Drawn by `lib/dhd/glDhd.ts` as a
  layer of the scene's canvas (over the gate, `data-gl-z` 10), so its lights bloom with the rest and nothing needs a canvas of
  its own; drawn again only when something of it changes.
- **The keys** (`lib/dhd/layout.ts` `dhdKeys`): 38 symbols, two rings of 19, each where it is on the prop and turned as it is there (`PROP`),
  read off the production's own drawing of the dial, which the owner found, and checked on the photograph. That drawing has no
  Aquila, but a point of origin, which no constellation of ours is: Aquila has its place, on the left. The font's outlined glyphs are made solid (`symbols.ts` `solid`).
- **What lights** (`look.ts`): as in the owner's picture of them: a dialled key's edge a thin line of copper, its symbol pale and warm, the
  rest of the key as it was, for everyone on the planet, the key going down as it is
  pressed, whoever presses it, by little more than a millimetre (the owner's: nearly touch keys); the next symbol of a picked
  address the same in blue; nothing under the mouse (the owner's: only where the keyboard is); the dome glows low once the address is locked (the band round it blue if the address was picked)
  and is lit from its press until the gate has closed, on both worlds: red-orange round a yellow-white heart, the lamp in it, which
  warms the keys round it, the open gate shining at its back.
- **How it is seen** (`view.ts` `panelOf`): its dial alone, the two rings of keys and the dome, as big as the drawer takes (the owner's
  request, 2026-12-08; it first had its dish, rim and legs; the one standing by the gate keeps them); on a computer by someone standing at it,
  the drawer 15% lower than it was, the keyboard's too, so the gate shows over it (`LOWER`; a low window's as it was, for the keys); on a phone from above, as wide as
  the screen (half its height at most). The place lights it as it does the rest (the owner's rule): as much as the gate's
  stone, from where the light falls on the one standing; no more than that, its symbols neither, however dark the place (the owner's rule, 2026-12-08: no light that comes from nowhere); an open
  gate's light as much as on that one, soft round its rim, a sheen on the far keys.
- **Buttons**: real ones over the keys, each cut to its key's shape, with the names they had; mouse, touch, Tab and Enter. Until the
  card has drawn it they show the symbols themselves. Put away, they are out of the keyboard's reach (`inert`).
- The menus stand on it (`--dhd-rise`, app.css); in a low window, over its top rather than off the screen.
- **The address book is part of the drawer** (the owner's request, 2026-12-07; `features/addressBook.css`): in most of the space on the DHD's left,
  its addresses as cards in as many columns as fit, the one lit on the DHD in its keys' blue; there whenever the DHD is up, on every world (beside
  Earth's keyboard too); no button of its own, never closed. In a narrow window the DHD, or the grid, makes room for it (`view.ts` `BOOK`,
  `besideGrid`; the grid's buttons are smaller in a low window, `gridKey`, so its red button is never cut off); on a phone held upright there is none, so it is over the DHD, between the menu's buttons, a panel opened from them over it.
- **The planet's panel is the other side of the drawer** (the owner's request, 2026-12-08; `features/PlanetDetails.tsx` `PlanetSide`, `planetSide.css`): the weather
  now and to come (`lib/forecast.ts`, `features/Forecast.tsx`: two and a half hours of it, then the next storm within twelve; worked out from the server's time, so it
  comes true), then the planet info, which was behind a button of the menu. An address picked in the book: its world in a tab of its own, to see its weather before going.
  Where there is no room for it (`view.ts` `sideIn`: phones, narrow windows, the whole keyboard in a small one) it stays behind that button.
- **Who and where one is, and the time there**: one small line in the window's bottom right corner (the owner's request, 2026-12-08), in place of "Current planet: ..." over the
  gate and the clock beside the Show/Hide tab; with the planet's panel up, in its header. What happens at the gate (a gate dialling in, its wormhole, ours, an abort), the connection lost and a planet still to make are told in a slim strip over it, a few seconds, then in that line
  (`lib/gateAlert.ts`; the owner's request, the same day); on Earth a gate dialling in by the room itself, its alarm, its display and a red light turning (`lib/glWarning.ts`).
- Tests: `web/test/dhd.test.ts`. Looked at in Edge and Floorp without a window, from 375 × 600 to 2560 × 1440; phase 2 on sixteen worlds of
  as many kinds.

### A point of origin of its own (since 2026-12-17: docs/GATE_PLAN.md)

- A symbol no other gate has (shared `glyphs.ts` `exclusive`) gets a key of its own, anywhere among the others by its gate's address (shared `ring.ts`
  `originKey`), its ring then having 20; Earth's in the point of origin's place on the prop.
- What is drawn on a key is a `KeySymbol` (`lib/dhd/symbols.ts` `symbolOf`): a letter of the font, or an SVG path, a gate's own
  symbol. Nothing else of the drawing knows which. The buttons' letters, shown while the card gets ready, have it by features/OwnSign.tsx.

## Phase 2: the DHD standing by the gate (done 2026-12-07, for the owner to try)

- **Its place** (`lib/dhd/place.ts` `SPOT`): 5 m in front of the gate and 2.8 m to its left, as in the owner's picture, past the wormhole's vortex,
  turned a little towards the viewer. The same for everyone; on a narrow screen nearer the middle, so it shows whole. On every world that
  dials with one, under the sea and in caves too; not where the browser draws the scene. The scene viewer, the planet editor and
  sign-up show it (their `dhd`).
- **It keeps its place** (the owner's choice, 2026-12-07; it first came up to the player and was the panel): a click on it, or "Show DHD", slides the
  panel up from the window's foot, lit as it is (`lib/dhd/link.ts`).
- **Drawn** by `features/DhdStands.tsx`, a layer over the ground and under the characters and the near weather, which is a layer of its own
  wherever it stands now. Lit as the characters are: the hour, the sun's side, the air, the open gate; its shadow on the ground under the
  sun, crisp, fading past 1.6 m (`glDhd.ts` `CAST`), as if the ground were level.
- **The ground round it is clear** (`lib/mount.ts` `Clear`): what would lie there lies beside it, a tree or a rock nearer than it that would rise
  before it isn't drawn, a lava world's lava keeps off; all the rest of each world stays as it was.
- **The character** bumps into it, is hidden behind it, and within 1.35 m uses it with F (E until 2026-12-12; X or Square on a controller): it opens the
  panel, or puts it away. He begins across from it, to the right of the steps.

## The SGC's keyboard (done 2026-12-07, for the owner to try)

- The owner's request: "for Earth dialing mode, replace the current dhd with a visual similar to this", with three photographs of a white
  PC keyboard of the nineties, the gate's symbols stuck on its keys. The photographs are not in the repo.
- **Its keys** (`lib/keyboard/layout.ts` `boardOf`): a British one's, white and grey as there, the symbols where the stickers are: in the ring's
  order from Q to the right, row after row, the last six on the grey keys beside the space bar. The planet's own symbol is on Q;
  where its point of origin is one of the shared glyphs, Q is spare. The symbols stand upright, as in the address book, so
  one finds them by it. Enter is the red button, it alone (the owner's: no emblem's key beside it, a
  plain one there); the last key of the last row, spare on the owner's, works the iris
  for who may, and says so.
- **Its shape** (`mesh.ts`): the case with its two ridges, its wavy front edge, the lamps' plate, the cable; on a dark desk before the gate room.
- **What lights** (`glKeyboard.ts`): as on the DHD, a key's edge and its symbol alone: orange once dialled, blue for the next of a picked
  address; the iris's key green while it is shut. The three lamps: an address being dialled, locked, the gate open. The place lights the rest as
  it does the gate's stone. A key goes down under the finger, and for everyone as it is pressed.
- **What is heard** (`clicks.ts`; the owner's request, 2026-12-07): each key clicks as it goes down and as it comes back up, someone else's
  press fainter (docs/SOUND_PLAN.md, "The SGC's keyboard clicks").
- **In a window** (`view.ts` `boardPanel`): whole on a computer, its main block alone where its keys would be too small (`KEYS`); on a phone, or in a
  narrow window, its symbols alone, in rows of eight. The address book is on its left, over it on a phone; the SGC's display of the
  address is smaller over it in a low window (`--sgc-display`), gone on a phone while it is up (the drawer hid it there before).
- Tests: `web/test/keyboard.test.ts`. Looked at in Edge without a window from 320 × 480 to 2560 × 1300, and in Floorp.

## Used by hand in Play in 3D (2026-12-12, for the owner to try)

The owner's requests: the gate dialled again, entirely by hand, to other gates (the canon ones of the address book for now); the interaction key F by
default; in third person it moves the camera onto the DHD, to click each symbol as in the 2D game; held, the mouse appears and the camera stays, as in
Star Citizen, until it is let go; held, the view pans a little after the mouse ("sticky", not rigid); in first person, pressed, it presses the symbol in
the middle of the view, and never moves the camera onto the DHD; the address book opened by a key of its own, H by default, anywhere, on the side as beside
the dial, nothing of the camera nor of one's going changed, and used with the interaction key held. Going to the dialled world waited, the owner's word,
till the same evening: one travels there now, through the wormhole (docs/WORMHOLE_PLAN.md).

- **Its key** (`web/src/tuner/camera/dhdUse.ts` `used`, pure): let go within 0.22 s beside the DHD, the camera goes over its dial, or through his eyes
  a symbol is pressed; held longer, anywhere, the mouse comes. Another key can be picked in Options > Game (`lib/character/useKey.ts`, kept in the
  browser; the 2D game's character uses the same one).
- **Through his eyes** (`dhdHand.ts` `look`): within reach, a dot marks the middle of the view, a ring round it where that can be pressed, the symbol's
  name beside it once it rests there. A tap presses it as the key is let go (held, it is the mouse that is asked for), and what is pressed is what was
  there as the key went down, for one often looks on to the next symbol by then.
- **Over its dial** (`DIAL`, `overDial`): seen about as the 2D panel has it, no key smaller, but from a little to its side, so that the gate is beyond it
  and four of its chevrons are seen to light. The character dissolves if he stands before it (glTrial.ts `there`). The view gives the browser its
  mouse back, so that the address book (the game's own, its canon worlds alone) is used as ever, and takes it again after. F, Esc, the corner's Back,
  walking or another view (V) leaves it; come to it running, one stays until the keys have been let go.
- **Held** (`dhdHand.ts` `follow`, `STICKS`): the mouse is drawn by us (`cursor.ts`: the view keeps the real one, or the browser would say so each
  time), from the view's middle. The view turns 28 % of the way to what it is on, softly, in half a second, and the mouse stays stuck to that meanwhile,
  so that a key never slides from under it. Let go, the view stays turned so through his eyes; behind him it comes back on him.
- **The address book** (`dhdUse.ts` `bookAfter`, `bookAside`): H, or the key picked in Options > Game (the right bumper), opens it and shuts it wherever one
  is, flying and on the map too, at the place it has beside the dial, so that it stays still as the camera goes there. The dial brings it by itself, as the 2D
  game's DHD does, and takes it away again unless its key opened it. An address picked lights its next symbol in blue from any view.
- **The drawn mouse on the page** (`onPage.ts`): the view keeps the real mouse, so the browser tells the book nothing. What is under the drawn one is found
  (`elementFromPoint`), marked (`data-pointed`, which its styles take for `:hover`), clicked; the wheel, or a controller's triggers, scrolls its list softly;
  its titles are said beside the mouse. The corner's button is pressed so too. On the page the mouse is stuck to nothing and the view comes back to its own
  way, so that using the book leaves the camera as it was. To write in its search one gets the browser's own mouse, and the view takes it again once the field
  is left: by a click (after that click is over, or the view would get the end of it), or Esc, which then opens no menu.
- **What is under the mouse** (`partAt`): the way through it, met with the dial's rings and its dome; tested against every key, from each view. Nothing
  lights up under it (the owner's rule); it turns into a hand over what can be pressed, and the symbol's name shows once it rests there.
- **A controller**: X for F, the right bumper for H; the right stick moves the mouse, there as soon as X is held, A presses, the triggers scroll the book.
- **The dialling** (`useDialling.ts`, `gates.ts`, `../dialler.ts` `press`, `red`, `among`): the game's own rules, run on the page, among the canon worlds
  of the server's list of planets; their state goes in the game's store, so that the address book and what is lit are the game's code. A gate that is
  gone doesn't answer; what came of an address is said in a line, at the top of the view while the DHD is used, clear of its symbols.
- Tests: `web/test/cameraDhd.test.ts`, `dialler.test.ts`, `character.test.ts`. Tried in Edge without a window, in both views, from 600 × 900 to 2560 × 1080, with a
  controller made up by the page: not with a real one. The 2D game's character tried with F too, on a built copy.

## Later

The character's hand pressing the symbols; a DHD on Earth, if the owner wants one.

## Not verified yet

A real phone, a screen reader, two players' real browsers on the same DHD (its lights come from the server's gate state, the same for
everyone).
