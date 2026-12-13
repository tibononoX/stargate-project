# Travelling through the wormhole, in Play in 3D

The owner's request (2026-12-12), with a clip of "The Ark of Truth": "I want you to start working on this wormhole effect that will exist once you enter
the gate. It will serve as a hidden loading time to load the destination planet. We current have Paths curves computed in the Galaxy viewer (depending each
an address, it determines a curved path around the galaxy to the destination), I want the wormhole curve to fit this path". Until then whoever stepped into
a gate in Play in 3D came back out of it (docs/DHD_PLAN.md).

Then (2026-12-13), with five more clips: "I want to have the all star shrinking horizontally effect present in 2nd and 3rd example (images attached), that comes with top
and bottom "bluish bands" as in season 1 (3rd example), but keep the modern look of the 1st and 4th one tunnel" (section 5).

**State: made (2026-12-12 and 13), for the owner to try.** A gate dialled to a canon world is walked into; the tunnel, the stars that close in half way; one steps out of that
world's gate, which closes behind one six seconds later, and dials on from there. To try the tunnel alone: "Wormhole travel" on the hub, `/tools/wormhole` (`web/wormhole.html`).

## 1. What the clips show

"The Ark of Truth", 22.6 seconds, measured picture by picture:

- stepping in, all white for 1.65 s; one's last view comes back bleached (whites, a cyan glow round them, slate blue darks), breaks up into fine dashes from
  what is ahead, then is all streaks; the eye turns into the tunnel, the dashes turning with it and shrinking to points by its mouth, a ring of light
  running ahead (some 2 s for both);
- the tunnel for 12 s: bands of light through its wall, some overtaking, some coming, at 11 to 13 times the tube's radius a second, each with a crisp rim on
  its far side; its bends some 40 radii wide; the stars seen through its wall, and its own far part outside it;
- the light at its end, white 0.3 s later, and the world there out of the white in 0.6 s.

All its colours are one light, (0.10, 0.45, 1.00), more or less of it, exposed as film is, over a faint teal haze. The whole view brightens and darkens about
one and a half times a second. The tunnels of Atlantis's pilot (green) and of "Continuum" (blue) are made the same way: ours stays after these.

"Stargate" (1994, 26 s in all) and "Children of the Gods" (21 s) share another trip: a tunnel of soft clouds, a light at its end, white, black, **the stars that close in**,
4.5 s, the same pictures in both; then 7 to 10 s between two bands of cloud, above and below, the starry night at the sides, a light coming between them. In season 4, clouds and
a light only.

## 2. From an address to a tube

- **The way through the galaxy** (`web/src/lib/galaxy/system.ts` `wormholeWay`). An address's three sheets meet two by two in three lines, which cross at the place
  dialled (docs/GATE_SYSTEM.md): straight in subspace, winding with the arms in the galaxy, as the galaxy explorer draws them. **None of them starts at the gate
  one leaves.** So the wormhole takes the one that runs the closest to the way there, joins it over the first 55 % of the trip, and follows it in. The
  explorer draws that way in white once six glyphs are dialled, from Earth. From Earth to Chulak: 15,223 light years for 10,867 as the crow flies.
- **The tube** (`web/src/lib/wormhole/tunnel.ts`, pure). The way zigzags where it crosses the arms: 82 to 3,155° of turns in all, the median 745°, over the 364 ways from
  Earth to the canon worlds and back. **It makes every turn of it, in order and to its side** (2026-12-13): each corner a bend of 16 radii, the way's straight stretches
  90 radii in all between them, laid one after the other, only its tiniest kinks rounded. It keeps 69 to 1,020° of turns, the median 681° (84 % of its way's); before, the
  whole way was eased like a stiff hose till no corner was sharper than 15 radii, which kept 52 to 213°, the median 115° (15 %). So its length is its turns' (Abydos 144
  radii, Chulak 174, Dakara 375): it takes as long at 25 radii a second, or the least time in the tunnel if that is longer, the bends then drawn wider, as they are while a
  world takes long to be there. Past 15 s of it, the way is eased as little as it takes, its smallest zigzags first, its big bends kept (Dakara: 1,014° of 2,754°). Heights
  count five times as much, as in the explorer: the disc is so thin that a tube would only turn left and right. Its sides are carried along it without a twist. A slow sway
  of its own is added, a radius or so.
- The same trip for the same address, whoever makes it; the way back is another.

## 3. The trip, moment by moment (`web/src/lib/wormhole/trip.ts`, pure)

- **It begins the moment one touches the surface, and nothing of it ever stands still** (the owner, the same evening: "When entering the gate, the effect should appear
  immediately, right now we can see the screen freeze then the effect kicks in"). The very picture in which one touches it is half white already, the next few all
  white (`voyage.ts` `whiten`), and one goes on moving into it meanwhile. Out of the white, half a second long, one's last view comes rushing up and breaking up already
  (`ENTRY`); the tunnel is there two seconds in. What was wrong: that view came back as a still picture for 0.7 s, as the film has it but a game can't, the one walking stood
  still till the tunnel's first picture, and the tube was worked out only then: 0.3 to 0.8 s the first time. It takes some 5 ms now (its easing is done on its waves,
  `tunnel.ts` `wavesOf`), as the gate opens; the shader programs are asked for with the first world's. One's last view is taken one picture later, under the white: it holds Firefox up for 25 ms.
- **How long isn't known when one steps in.** It lasts as long as its way's turns take, never less than 10 s in the tunnel; what is left of the way is always drawn as long as
  the world there should still take (`expect`), every bend of it there, wider or tighter; the end waits until that world says it is there (`ready`), then comes in 2.6 s.
  From Earth, with a world there within 8 s: Abydos and Chulak 13.1 s a trip (the least), M4C-862 16.3, Dakara and Edora 19.9; 23.7 for any, if the world takes 20 s.
- **The stars close in** (section 5) so as to lead to the end, as in the show: their bands' time ends as the end comes, if that puts the first star between 5 and 14 s after one
  stepped in; nobody arrives before they are through. If the world is not there by the end of the bands' time, the tunnel closes round one again, and they come back after
  14 s more, only while there is time for all of it.
- **Fast** (the owner, 2026-12-13: "the speed effect is a bit low, make it feel faster overall"): the wall at 25 radii a second (13 before), the view 72° high (62), the eye
  turning after the bends in 0.16 s and leaning into them up to 24° as a flier does, a tremble of 0.2°, specks of light rushing past along the wall, the stars outside drawn
  out by as far as they go in a camera's exposure, the bands of light faster. Measured on films of the tool: half the moving patches of the tunnel go 2.4 heights of the view a
  second or faster (1.0 before).
- **Bands of light** pass the eye one at a time, 0.7 to 1.3 s apart, never more than 1.5 a second whatever the numbers (`FLASHES`): a band passing lights the whole
  view, and some players are sensitive to flashes (the guidelines' limit is three). Over a trip it was measured at 0.7 to 0.8 a second.
- **Less motion** (who asks their system for it): no last view, no band, no stars closing in, no streaks or specks, no turn, no sway, no leaning or trembling, a slower tunnel.
- Every number is on the tool's sliders, with "Save as new defaults" (`web/src/defaults/wormhole.ts`).

## 4. How it is drawn (`glWormhole.ts`, `clouds.ts`; WebGL2)

Three walls one in the other, of the tube's own rings; clouds from a cube of noise made once, read round and along it, drawn out along it by its speed as a
camera's exposure would (0.018 s); near the eye, fine streaks as one steps in, then 1,100 specks rushing past along the wall, as long as they go in that exposure.
The bands, the light at the end, a haze with holes, the far part as a pale ribbon. 6,000 stars in a
box that goes on round the eye, hidden as much as the wall before them hides. Light is added up, then exposed. One's last view, bleached, then dashes, each of the colour of
where it comes from, in one pass. The wall at 60 % of the view's resolution, at most 1,280 pixels across; the whole never more pixels than a 1440p
screen.

## 5. The stars that close in, and the two bands (`slit.ts`, 2026-12-13)

**How the films' stars move**, from a hundred pictures of each clip, small patches matched from one to the next. They are not a round tunnel squeezed: **each star is lit on the
edge of a black hole as that closes**. It flies on inward a little (half its distance from the middle a second), slows down to a dot within 0.4 s, then falls back outward past the eye, faster
and faster, drawn out into a streak as long as 0.19 s of its way. So at any moment, from the middle out: the hole, dashes going in, a ring of dots, streaks going out.

- The hole comes in from the corners, round. After two seconds its width stops at some three quarters of the view's half height while its height goes on falling, to nothing in 3.5 s: an oval, a lens
  with pointed ends (two bows), a slit. Its two ends then run out of the view, white with the stars lying over one another there; the last stars are lit inside it, sparser and
  sparser, and all leave by the sides.
- That is all `holeAt`, `litAt` and `starAt` say, and the shader's text is made of the same numbers: 10,000 stars, each a round-ended dash worked out by the graphics card from
  its number alone. Other stars for each address, and for each time. A few white, most dim, blue or lilac, as in the film, or they burn into one white patch. Drawn twice: soft in the wall's
  light, for the glow round them, then crisp.
- **The way in**: the tunnel's mouth, its brightest ring, comes as fast as its wall goes by, and its rim passes the eye as the first stars come in from the corners. In the films a flash
  of white and half a second of black stand there.
- **The two bands** are the tunnel's own wall with its two sides open (58° either side of straight up and down), flatter and wider, its clouds drawn out along the way into fans:
  its same light and speed. A paler blue, between season 1's steel blue, (0.50, 0.74, 1.00), and the tunnel's. They come from overhead and underfoot on, as fast as the film's,
  2.8 s after the first star, with the starry night at the sides.
- **They follow the way** (the owner, 2026-12-13: "The star effect needs movement too, it should continue after the stars are gone and curve to follow the path"). Its bends
  are 1.6 times wider meanwhile (it goes on 1.6 times more slowly, the trip a little longer): still its own, so that one sees the bands wind with them. Each star is as deep in
  the tube as its size in the view says and is drawn round the tube's middle there, as far as 24 radii ahead, so that the hole and its streaks bow and drift as the way
  bends; the eye leans into the bends, the stars don't. Then 520 more go on streaming out of the slit between the bands, each lit again every 2.2 s, till the tunnel closes
  again or the end. (Before, the way was drawn 80 % straighter round them, and they stopped.)
- **The light at the end**, between them: a point with a glow and a few short rays, growing (`LIGHT_FS`), the bands fraying out round it; in the closed tunnel it is the end of the tube.
- **Back to the tunnel**: the sides close, the tube rounds and bends again, in 1.6 s.
- Cost (the owner's graphics card, the median of the pictures drawn): 0.3 to 0.75 ms a picture at 1920 × 1080, 0.4 to 1.0 ms at 3840 × 2160, the stars the most, the
  tunnel alone 0.7 and 0.75. (The first measure, 0.1 to 0.7, counted the beats on which nothing is drawn.)

## 6. Why it stays smooth while a world loads

A world is worked out once, as its page opens: its size, its land, its sky. Another world is another page. So (`web/src/tuner/camera/voyage.ts`):

- the page one first opened stays round everything. With its own world it makes the tunnel ready: a canvas drawn by a worker of its own (`voyageRun.ts`,
  `voyageWorker.ts`; by the page where a worker can't draw). Nothing the page does holds it up;
- one steps in: the page turns white at once, then the tunnel is over it, white too till it has one's last view. The world one leaves is then taken down, its graphics memory given back,
  and the world there opens in a frame of the page, under the tunnel. From then on each trip puts another frame in the place of the last;
- that world says how far it is, then that it is drawn and its land made (7 s after it was first drawn at most): it is waited for as long as it says so; a minute without a word from it, or a world that
  can't be drawn, and one arrives all the same;
- what one set in the menus, the view one had and the mouse are handed over; the address bar says which world one is on, so reloading opens that one.

**In production** the server's pages could be in nobody's frame (`frame-ancestors 'none'`): `/tools/camera`, and only it, may now be in a frame of this very site
(server/src/app.ts).

**One set of shaders for every world** (`worldGlsl.ts`, `worldBlock.ts`). Half of the 3D world's shader programs had the planet's radius written in their text, so
the browser compiled them all again for each world never opened there: 25 to 40 s. A world's own numbers are in one block now, and the text is the same for
all. **Never write a world's number in a shader**: `web/test/worldPrograms.test.ts` compares two worlds' programs.

## 7. Stepping in, coming out

- Through one's own eyes one is taken as the surface fills the view, a third of a metre before it.
- One comes out as far aside as one went in, on the other side of the gate's middle (the owner's rule, 2026-12-07), steps on out of the event horizon by oneself and stops
  right in front of it, 1.1 m from its middle (the owner, 2026-12-13: "remove the autowalk [...] the player needs to gain back control as soon as possible"; it walked on for
  two seconds): all that while the white fades, anything pressed taking over at once. In the third person the camera stays between one and the open horizon, a metre
  back, till one walks off or the gate closes. The gate is open from where one came (`../dialler.ts` `openFrom`); it closes six seconds later; its DHD then dials any canon
  world, or home.
- A wormhole goes one way: walking back into it while it is open is the end of one, as is going in from behind.
- Nothing of the world there is heard from inside the tunnel (`lib/audio.ts` `hold`); its sounds rise as one is let out. The tunnel has its own sound: section 11.

## 8. Measured (2026-12-12, the owner's machine, 1600 × 900 and 1920 × 1080)

| | Edge | Floorp (Firefox) |
|---|---|---|
| A world, first drawn, all its land there | 5 s, 9 s | 67 to 69 s, 72 to 82 s |
| From touching the surface to the first whitening picture, to all white | the same picture; 8 to 75 ms | the same picture; 40 to 66 ms |
| A whole trip | 10.3 to 11.5 s; 12.0 s with the stars; 20.0 s every turn made (2026-12-13, the same world) | 74 s |
| The tunnel's frames meanwhile | 16.7 ms, the worst 67 ms, once; the last trip: 11 of 1,305 over 34 ms, the worst 83 ms as one steps in | 16.7 ms; once 1 s |

Firefox keeps no compiled program from one page to the next, so each world compiles them all again. Five trips in a row in Edge: the page holds some 1.6 GB after each,
the browser's graphics process 1.2 GB, neither growing; some 700 MB of the first is the world one set out from, whose page stays round the others. Made on the built site too, under its
own headers: 11.8 s a trip (before its first seconds were made shorter).

## 9. Tests and tools

`web/test/wormhole.test.ts` (the tube, the trip, the stars against what was measured), `galaxy.test.ts` (the way), `voyage.test.ts` (the pages), `worldPrograms.test.ts`, `dialler.test.ts`,
`ambienceEngine.test.ts` (the held sound), server `app.test.ts` (the frame). The tool takes `?from=Earth&to=Chulak&load=8&at=6.2` (held there) and `&bare`; a picture
dropped on it is the last view.

## 10. Not done, not verified

- **Firefox**: a trip of over a minute. The way out: the next world drawn on the same canvas, its programs kept, now that they are the same for all.
- Players' gates (the canon ones alone are dialled), and travelling together: the server's gates in place of the page's.
- Not tried: a real controller, another graphics card than the owner's, a phone.

## 11. What it sounds like (2026-12-13)

The owner's request: "make the sound of the new wormhole animation during planet travel from gate to gate", with a recording of five clips: Atlantis' pilot, the 1994 film, the
show's first episode, Continuum, its fourth season. **Made, for the owner to hear: it was measured, nobody has listened to it.** Nothing recorded is used, theirs or any: it is made by code.

**What the clips have** (their music left out as far as it can be; `sound.ts`):
- a roar as loud at every octave from 30 Hz to 6 kHz, 3 dB more at 350, then falling; a few steady notes in it (126 Hz in four of the five); each side partly its own, 5 to 6 dB under what they share;
- **a whoosh for each band of light**, in Atlantis' clip, the one whose tunnel is ours: 0.2 s after its light, about what a recorded player's sound lags. Up some 10 dB in a fifth of a second and
  down as fast, 20 dB above 9 kHz; a throat at 1.5, 2 and 3.6 kHz; torn some fifteen times a second; its pitch falling as it goes by;
- thin glassy streaks at 5 to 9 kHz (the film, the first episode, Continuum): short ones that dive and climb, long hissing ones;
- stepping in, a burst, then a low swell 1.6 s later (the film); at the end a rise, and a low blow as all turns white;
- **the 1994 film, heard closely** after the owner listened to the first one ("there's a lot of details missing for us"; docs/sound-plan/07): a zip and a whoom going by from left to right as
  one is through, a jet in the tunnel's highs, and for the stars half way a low blow, a metallic swell, a sizzle, a rush as the bands close in, glassy ringing and big whooshes between them.
  The show's first episode uses the film's very effect, so what the two share is the effect;
- **then the voices too** (the owner, after a second listen: "eerie voices far away but still loud ... it gives presence"): tones that waver as a singer's, moans, whistles falling,
  given back by a great space; and more punch: a deep blow stepping in, a thump, a crack and the surface's water coming out, the whole some 9 dB louder (docs/sound-plan/07).

**How it is made.** The roar is three loops of unlike lengths (rumble, body, air), each from its spectrum, so with no seam; the streaks a fourth. A band's whoosh is made for that very band: how it is
heard follows from how it is drawn, every part of its length the fainter the farther, so what comes at one swells then stops, what overtakes bursts then dies away. Stepping in and the end
follow `ENTRY` and `ARRIVAL`. Against Atlantis' clip, half octave by half octave, the whole is within 3 dB or so; in the game, since the second listen, its roar is some 9 dB over the world one leaves,
held in by a compressor.
Stepping in raises what one hears by 5 dB as the ear weighs it (6 in Atlantis' clip and in the first episode); the blow at the end is some 5 dB over the tunnel (2 to 5 in the clips). Its roar is there
at once, half of it: the gate's hum stops as one touches the surface, and for a sixth of a second nothing low was left.

**How it stays in step** (`tunnelSound.ts`). A trip's bands are known from its first moment, so they are set on the audio clock up to 20 s ahead, where a page busy with a world doesn't touch them.
The page begins it as it gives the tunnel one's last view, before it takes the world one leaves down. The tunnel's thread says several times a second where it is and which way it goes off (the
roar leans that way), and when it will be all white, 2.6 s ahead. What was thought wrong is put right for what hasn't begun.
Measured in Edge, walking through a dialled gate, then through the next world's, from what came out of the page: each whoosh within 33 ms of where it was to be, most of them exactly there (what the
others are off by is the browser's own estimate of its sound's delay, which moves on the way), through page stalls of 0.7 to 0.9 s. On a loaded machine, in a trip begun by a script, one stall of 9 s:
no whoosh lost, none over 0.15 s off.

**Half way** (section 5), as the trip tells it (`Trip.slitHeard`: when the first star comes, once that is sure, which is 3.4 s before at least; when the tube closes again):
the stars' part is set on the audio clock ahead, as the whooshes are. From the tunnel's mouth to the bands no band of light is drawn, so none is heard, and the walls' sound is 8 dB down;
the clouds' loop between the bands; the tube's closing, if the world isn't there yet; the next time the stars come, other tones.

**The place it is heard in** is the tunnel, the same whatever world one leaves: no planet's air or echo is put on it. It is under the game's volume alone. Less motion: no whoosh, no burst, a lower, slower roar.

**Sliders** in the tool, "Its sound": each part in dB (the stars closing in, the clouds between the bands and the far voices among them), and how far a whoosh's pitch falls (`web/src/defaults/wormholeSound.ts`). It is heard from the first click on that page.

Not done: the steps and the breath of whoever travels; other players in the same tunnel.
