# The person, 9: a creator for players

Part of [the person made anew](../30-the-person.md). Added on 2026-12-27, on the owner's question: "should we have a character creation tool as well for players to create their own? I was tinking something like starfield does or similar". Marks as in [part 2](02-the-model.md).

## The answer

**Yes, and it costs little once the body is MakeHuman's**: a person there is already a few numbers, so a creator is a screen over the maker of PE1. **How far: small first, grown twice, short of Starfield's depth.**

- **When**: after the steps of play (the owner, 2026-12-28: cosmetic things "part of the later end/polish steps"). Until then one picks the man or the woman (PE0).
- **How far**: a dozen choices first; the face by its parts and one's way of walking later, each a step of its own, each decided after the one before has been played (choice 6).
- **Not**: a slider for each of the body's 234 pairs of shapes (a face's are some of them), tattoos, make-up, a voice.
- **Adults only, never undressed** ([part 6](06-the-parts.md), "What must hold"): the age, the chance and the seeds stay within adults, face, build and height together; no slider for intimate parts, MakeHuman's two for the chest left out with them; he wears his plain layer in the creator as everywhere.

## How others do it

| Game | Its creator | What is said of it |
|---|---|---|
| **Starfield** | 40 starting persons, each "a template" for the rest; then the body by a few measures, a way of walking, the skin; then the face, "by far the most complex" screen, which "can be skipped completely"; faces from scans of real people. Changed later in clinics in its cities [S: guides, Xbox's own page; its wiki refused the reader] | Praised as its maker's best. Complaints: nine skin tones only; hair, above all coiled hair, "limited and fairly underwhelming"; beards that look other in the game than in the creator; hours spent for a face one does not like [S: PCGamesN's review, players' forums] |
| **Baldur's Gate 3** | **No slider on a face**: heads to pick, four bodies for most peoples, then skin, eyes (two colours if wanted), hair with highlights and grey, beards, scars, freckles, age lines, tattoos. Changed at any time at a mirror in one's camp, but for body and people [W: bg3.wiki, its looks read whole] | The one players set above Starfield's [S: forums] |
| **Valheim**, by a handful of people | Man or woman; a slider of skin; hair and beard by arrows through a list; two sliders of hair colour. Nothing after, until a barber was added [S: guides] | Enough for its game |

What I take from them: **most of the liking comes from good starting faces, hair and colours, and from changing one's mind later; little from sliders.** No figure of how many players use what was found.

## What it asks of the model

A creator needs three things of a body: **shapes blended on one shared mesh** (build, face), **parts exchanged** (hair, brows, beard, cap, glasses), and **colours** (skin, eyes, hair); and clothes that still fit when the body changes.

| Base | Shapes on one mesh? | Clothes fit a changed body? | In our repository, changed, and given to players in the game? |
|---|---|---|---|
| **MakeHuman's** (the pick) | **Yes: 1,258 of them**, in 23 regions and 234 pairs (nose, chin, head, torso, arms...), and eight great ones (sex, age, muscle, weight, proportions, height...) with three ancestries mixed; each a plain list of points and how far they move [W: its own format pages] | Yes: bound by three points ([part 2](02-the-model.md)) | **Yes to all three**: CC0 asks nothing, of us or of players [W] |
| **Quaternius'** | None said: six fixed bodies, twenty hair shapes [W]. A creator would be picking among them, and colours | Per body | Yes to all three (CC0) |
| **Ours, by code** | None: a man and a woman sculpted apart, each mesh its own. A creator would need the sculptor run in the game, or both made again on one mesh | Sculpted on each body | Ours |
| **MetaHuman** | The deepest there is, in its maker's own tool | | Left out ([part 2](02-the-model.md)) |

**So the creator weighs for the pick, and closes nothing**: with MakeHuman's body it can come at any time. With Quaternius' it stays a choice among six; with ours it is a second making of the body.

**What it asks of PE1**: the maker runs in the game itself, not only in a tool; it is given numbers and gives a mesh in a moment. And of the files: only the shapes the creator offers are packed with the game. All of them are six million lines of text [W], 38.7 MB as they lie; some 150 of them, packed as our files are, come to 2 or 3 MB [sum].

- **Skin** by a slider or two, not a list of nine: the skin is worked out from one colour ([part 2](02-the-model.md#his-skin-his-eyes-his-cloth)). Freckles, stubble and marks of age are numbers of the same skin.
- **Hair** is where every creator is found short: twelve shapes of ours at first, straight, wavy, curled and coiled among them, long and short, tied, shaved; with and without the cap.
- **Eyes**: a colour. **Brows, beards**: parts.

## A made person, as data

| | |
|---|---|
| **What it is** | A version, then pairs: which choice, how much. Only the choices that are off their middle are written |
| **Small** | The first creator: some 12 bytes. With a face by its parts: 40 to 80 [sum] |
| **Still read when the creator has grown** | A choice keeps its number for ever. An old person in a new game: what is not written is at its middle. A new person in an old game: what it does not know is passed over. A choice whose making changes gets a new number |
| **Kept** | With the settings, as a short list of persons made, one of them one's own. Later as a line of letters to give to a friend (PC3) |
| **Sent** ([plan 23](../23-playing-together.md)) | Once as one arrives, again if changed; 128 bytes at the most, each value held within its range by whoever receives it: an adult's, as one's own |
| **Made** | Its shapes laid on the body and its clothes bound, once, on a job beside the frame: a goal of 50 ms [G]. Never in a frame |
| **Its cost in view** | A different person is a mesh of his own on the card: half a MB each by today's (993,780 bytes for the two [D]); eight, 4 MB. A frame costs what eight alike would: each has his own joints already. Past 24 different persons in view, the farthest share a body |

## The screen

By [UI_STYLE](../../UI_STYLE.md): one frame, a heading and rows parted by faint lines, no box, nothing that turns for show.

- **The person stands in the game itself**, where one is, in that place's own light, as others will see him: not in a studio. He is turned by dragging or the right stick; three distances, whole, trunk, face; a key makes him walk on the spot.
- **Few choices first**, one row each: person (a starting face and body, drawn by seed, with "another"), man or woman, skin, hair and its colour, eyes, build (two sliders), height, age, cap. A list is a dropdown, never a grid of buttons.
- **The finer ones behind** each row, opened only if asked: the face by its parts comes there (PC2).
- **Chance** for a row or for all; **undo and again**, as far back as the screen was opened; **as it was**, held, to compare.
- **By a controller as by the mouse**: the left stick through rows and sliders, the right turns him.
- **Explanations** behind a "?", none written out.
- **Opened**: never forced. A new player is given a person by seed and plays; "Your person" is in the menu. **Changed again**: there, at any time one stands on foot. Our game has nothing to pay with, so no clinic; others see the change as it is made.

## No real person's likeness

- **Offered**: starting persons drawn by seed from the shapes, numbered, not named; sliders that stay within the shapes' range; a skin made by our code, in which nobody is a photograph.
- **Left out**: a photograph or a scan brought in to make a face; any picture laid on the skin by the player; starting persons modelled on or named after anyone, the show's people among them.
- What a player shapes by hand is theirs to answer for; we offer no means made for it.

## The steps

They follow PE10, and none holds another step of the plan back.

| | Step, and what the player gets | Hours | Waits on |
|---|---|---|---|
| PC1 | **The first creator.** One's own person: a starting face of twelve by seed, man or woman, skin, hair, eyes, build, height, age, cap; chance, undo; kept, and seen by others | 10 to 16 | PE10; better with PL |
| PC2 | **The face by its parts.** Nose, jaw, cheeks, eyes, mouth, brows, ears: a few sliders each; beards; marks of age; twelve more hair shapes | 12 to 20 | PC1 played and liked |
| PC3 | **One's way of walking, and persons kept.** Three or four sliders over the walk (the seven traits are there [C: `sim/src/person/style.rs` `TRAITS`]); several persons kept; a line of letters to give one to a friend | 8 to 12 | PC1; PE6 |

- **PC1** touches `forms/src/person/made/` (the maker called in the game), `ui/src/` (the screen), `ui/src/settings.rs` (the persons kept), `desk/src/personed.rs` (made anew as it changes). Checked by: a person made, the game closed and opened: the same; a person of version 1 read by a test that knows a choice more, and the other way; every row by a controller; the uniform on the two ends of each slider, no skin through it; **a test that no choice, chance, seed or person received gives anyone but an adult**, and that a person with a garment missing wears the plain layer. **In the same change**: the site's /legal (`web/src/pages/LegalPage.tsx`) says that a person made is kept on the player's machine and shown to others on the same world.
- **PC2** is rows and packed shapes, no new code path: each part a line. Checked by: the ends of every slider looked at, alone and all together: no face that folds through itself.
- **PC3**: the traits are told with the person's data, so others see one's walk.
