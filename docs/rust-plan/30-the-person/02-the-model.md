# The person, 2: the model

Part of [the person made anew](../30-the-person.md). The owner's question: "Should we make our 3d human ourselves or should we find some online for free, and dress them up as we need?" **[W]** a page read at its source by a reader; **[S]** a search's summary only; **[C]** our code; **[D]** our pages; **[M]** memory or my judgement; **[sum]** worked out here.

## The answer

**Both: a free body under clothes of our own.** The body (its head, face, hands, build) from MakeHuman's free data, read by a maker of our own; the uniform, vest, pack, cap and boots stay ours, made by our code as today, and are bound to that body so that they fit any build. No photograph on his skin: it is made by our own code ([below](#his-skin-his-eyes-his-cloth)).

Why:

1. **It gives what ours lacks, and what takes longest to sculpt by code**: hands with five fingers, a face with eyes, teeth and lashes, a body whose measures are right at every build.
2. **A person is a few numbers.** Man or woman, age, build, height, three ancestries mixed, and some hundred finer shapes of a face [W]: any face, any skin, by choice or by seed. Other players differ, and the people of other worlds can be made later as our plants are.
3. **It was made to be dressed in parts**: each point of a garment is held by three points of the body, so the garment follows whatever the body becomes; the body's skin under a garment is left out [W]. That is the owner's "dress them up as we need", already worked out.
4. **Its licence lets it lie in our public repository and be changed** (below). Most others do not.
5. **The owner's look is kept**: the colours, the uniform cut by our code, the boots "as in the owner's photographs" [D].

What it costs: a reader of plain files and a binder of garments, some 32 to 50 hours for the body and the clothes together (steps PE1 and PE2), against a guess of 40 to 70 hours to sculpt fingers and one face by code, each further face to be sculpted again [M].

## What each source gives

| Source | What it gives | Its licence, as read | In a public repository, changed? | |
|---|---|---|---|---|
| **Ours, by code** (today) | Body and clothes in one, 28,000 triangles, mitten hands, a plain face, one man and one woman | Ours | Yes | The clothes: kept. The body: replaced |
| **MakeHuman's data** | A body of 13,380 points (19,158 with its helpers: eyes, teeth, tongue, lashes, and shapes that clothes and joints hang on); shapes for sex, age (baby, child, young, old), ancestry (three), muscle, weight, height, proportions, and some hundred finer ones; skeletons with their weights as plain JSON; clothes bound to the body by three points each [W] | "All core assets are shared under" CC0: nothing to pay, nobody to name, changes free. Since 2020 the base body, its shapes and its other meshes are CC0 "no matter how you got hold of them"; the programs' code is not: MakeHuman's is AGPL, its Blender add-on's GPL 3, and we use none of either. The add-on's own licence for its assets is the whole CC0 text, with no exception. Read twice at the source, by two readers [W]. **Neither page names skeletons or weights**: that they are free rests on the weights' files, which say CC0 in their own header [W] | **Yes**, by CC0. The pages do not speak of repositories as such | **The pick** |
| **MakeHuman's packs** of clothes, hair, skins | Some sixty packs: shoes, boots, gloves, hats and helmets, bags and tools, suits, hair, skins. None is a uniform [W] | Each its own: CC0 or CC-BY, said on the list [W] | CC0: yes. CC-BY: with its maker named on our credits | Boots, gloves, a helmet to start from, CC0 ones only |
| **Quaternius, Universal Base Characters** | Six bodies ready to use (man and woman; hero, regular, teen), some 13,000 triangles each, a skeleton, twenty hair shapes, glTF [W]. Whether they have fingers and faces is not said | CC0; a part free, the Blender files paid [W] | Yes | **The second choice**: no maker to write, but six fixed bodies in another's style |
| **Blender Studio, Human Base Meshes** | 17 meshes to sculpt from, true to life and stylized; no skeleton [S] | CC0 [S: its own page refused the reader] | Yes | For someone who sculpts in Blender: not us |
| **Mixamo** (Adobe) | Many characters and moves | Free in a game; **the files themselves are not to be passed on** [S: Adobe's forum, several answers; Adobe's own page refused the reader] | **No** | Out |
| **MetaHuman** (Epic) | Faces true to life | Since June 2025 usable in any engine [S: the press]; the licence itself was not read; I take it the files may not be published [M] | No, to my knowledge | Out: also photoreal, which is not our look |
| **Ready Player Me** | Was avatars by a web service | Closed on 2026-01-31 after Netflix bought it [S] | | Gone |
| **Bodies made for research** (SMPL and its kin) | | Research only [M] | No | Out |
| **A whole character found** on a model site | One person, as made | Each its own; often a scan of someone real | | Not looked into: one body, nobody's likeness to be sure of, no parts |

## How he is made

- **A maker of our own, in Rust** (`forms/src/person/made/`, and a tool that writes his files), reading MakeHuman's files as they are: the body's mesh, its shapes (lists of points moved), a skeleton's joints (each from a small cube of the body's helpers, so that the bones follow any build [W]) and its weights. No Blender, none of MakeHuman's code, nothing at run time but our own packed files, as today. Their layouts are written down in MakeHuman's own repository [W: named, not read]: the step begins by reading them.
- **Why not Blender and its MakeHuman add-on**, which would do the same today: it needs Blender 4.2 (the owner's machine has 3.2, 3.6 and 4.0 [C]), a download of several hundred MB, and its results could be held by no test of ours. It stays the way out if the files prove harder to read than their pages say.
- **To our skeleton.** Our 28 bones keep their names. A hand's three (thumb, fingers, fingertips) become three of its fifteen finger bones, so twelve are new a hand; a jaw and two eyes are added: 28 + 24 + 3 = 55 bones, 68 joints with his 13 straps and hair (70 with the two lids [below](#his-skin-his-eyes-his-cloth)), of the 72 the card holds a model [C: `forms/src/person/model.rs` `MOST_JOINTS`, `draw/src/person.rs` `JOINTS`]. **Two are left** for all that will swing on a garment (a hood, a coat, a holster). The 72 is ours to raise ([part 6](06-the-parts.md)). Our recorded motion is kept on our skeleton in shares of his size [D]: nothing of it changes. Fingers go by a few shapes worked out (open, at rest, a fist, a grip of a given width, one finger out).
- **His skin and face**: [below](#his-skin-his-eyes-his-cloth). MakeHuman's photographed skins are not used.
- **Hair** as ours is: a sculpted mass that swings, not MakeHuman's cards of painted strands.

## His skin, his eyes, his cloth

Added on 2026-12-28. The owner, of MakeHuman's own pictures: "Will we be able to improve their textures and skin? Those looks kinda meh"; then, to this: "Yes, add it". **It comes last, in the step PL** (the owner, the same day: "cosmetic stuff should be part of the later end/polish steps"): the steps of play keep the plain tones he has now.
Nothing of theirs is used but the shape. What looks poor in theirs: a photograph wrapped round the body, one shine all over, no light through it, dead eyes [M: from four of their pictures].

| | What it is | How |
|---|---|---|
| **Colour that varies** | Redder at the cheeks, nose, ears, knuckles and elbows, paler elsewhere; lips, brows; by choice freckles, stubble, marks of age | A few numbers kept at each point of the body (how red, how thin, how oily, where hair grows), **set once: every body has the same points**, so they fit every face and build. The colour is worked out from the one the person has |
| **Relief from near** | Pores, the lips' creases, the knuckles' folds | Worked out in the shader from the place on the body; under 5 m, gone by 15 with the fingers' own level ([part 6](06-the-parts.md)). Soft: never contour lines nor marbling (the owner's rule) |
| **An uneven shine** | A little on nose and forehead, matt cheeks, wet lips and eyes; more in rain | A number a point; the game's own rule of light. The rain's from the weather, when it has it |
| **Light through it** | A warm edge where light turns to shade; ears and fingers lit from behind | How thin he is there, a number a point |
| **Eyes** | An iris set back under a clear front, one small glint, the lid's shade on the ball. What does most for a living face [M] | In the shader, on the body's own eye |
| **A blink**, and eyes that move | Every few seconds; the look itself is PE6's | Two bones for the upper lids, there from PE1: 70 joints of the card's 72, two left for what swings |
| **Cloth** | The weave, seams, worn edges on our garments; mud, dust and snow from where he walked | The weave as the skin's relief; the dirt is [the ground's plan](../20-the-ground/08-what-stands-and-what-crosses.md)'s, "On what moves" |

**The look it is held to**: our game's, painterly, textured and not over-detailed; a good painted person, never a photograph of one. **Its cost**: no pass of its own; the detail near alone; measured against PE0's figure of him, inside [part 6](06-the-parts.md)'s goals. **Hours**: 12 to 20, of which the cloth 4 to 6 [M].

## How he is dressed

| | |
|---|---|
| **A garment** | Its mesh, by our sculpting code or any tool; each of its points held by three of the body's, a little off them; its bones' weights taken from those points; the pieces of skin it hides; its layer (MakeHuman's own numbers: 31 next to the skin, 50 clothes, 63 coats [W]); its place; its colours |
| **Places** | Head (cap, helmet, hood), face (goggles, mask), trunk (shirt, jacket), over the trunk (vest), back (pack), hands (gloves), legs, feet, and the whole body (a suit) |
| **Always worn** | A plain shirt and shorts of ours, next to the skin, under every set and when a garment is missing or fails to load: the body is never shown without ([part 6](06-the-parts.md)) |
| **A set** | What is worn together: the uniform of today; cold gear (jacket, gloves, hood); a suit for no air. Which set is a rule of [part 5](05-carried-and-surroundings.md), by the world |
| **To add one** | Its file and its line in the list of garments. It fits every body there is |
| **Triangles** | Under a uniform only the head, neck and hands of the body are drawn: some 6,000 of its 26,700 [sum; G]. With the clothes, as many as today's 28,000 |
| **Far off** | Fewer: the fingers and the face still, then a body of a few thousand triangles (our maker already thins a mesh [D: `LIGHT`]) |

## For a creator

The owner asked later for a creator for players ([part 9](09-a-creator.md)). This body comes with the shapes one needs, 1,258 of them, free to give to players inside the game; the two other bodies do not. Whatever the creator becomes, PE1 leaves its door open: the maker runs in the game itself, from numbers to a mesh in a moment.

## What is not known

- **How many shapes there are**: its page of formats says 1,258 ship with it [W]; the list of its files shows 1,477 under its shapes' folder (read on GitHub by Doc - Research and plans, 2026-12-27, nothing downloaded). What the 219 others are, no page read says. The files' sizes are known: some 45 MB for what PE1 wants ([part 8](08-choices-and-sources.md)).
- **How he looks**: a plain body at PE1, our skin at PL; the reason PE1 ends with the owner looking at him before any clothes are made.
- **Faces from near.** A face that is nearly right is worse than a plain one. Kept simple, under a cap, and judged at PE1.
