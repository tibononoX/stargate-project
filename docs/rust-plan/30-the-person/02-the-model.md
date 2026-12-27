# The person, 2: the model

Part of [the person made anew](../30-the-person.md). The owner's question: "Should we make our 3d human ourselves or should we find some online for free, and dress them up as we need?" **[W]** a page read at its source by a reader; **[S]** a search's summary only; **[C]** our code; **[D]** our pages; **[M]** memory or my judgement; **[sum]** worked out here.

## The answer

**Both: a free body under clothes of our own.** The body (its head, face, hands, build) from MakeHuman's free data, read by a maker of our own; the uniform, vest, pack, cap and boots stay ours, made by our code as today, and are bound to that body so that they fit any build. Drawn in the flat tones he has now, no photograph on his skin.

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
| **MakeHuman's data** | A body of 13,380 points (19,158 with its helpers: eyes, teeth, tongue, lashes, and shapes that clothes and joints hang on); shapes for sex, age (baby, child, young, old), ancestry (three), muscle, weight, height, proportions, and some hundred finer ones; skeletons with their weights as plain JSON; clothes bound to the body by three points each [W] | "All core assets are shared under" CC0: nothing to pay, nobody to name, changes free. Since 2020 the base body, its shapes and its other meshes are CC0 "no matter how you got hold of them"; only the program's code is AGPL, and we use none of it. The weights' files say CC0 in their own header [W] | **Yes**, by CC0. The pages do not speak of repositories as such | **The pick** |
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
- **To our skeleton.** Our 28 bones keep their names; fifteen finger bones a hand, a jaw and two eyes are added: 61, with his straps and hair near the card's 72 a model [C]. Our recorded motion is kept on our skeleton in shares of his size [D]: nothing of it changes. Fingers go by a few shapes worked out (open, at rest, a fist, a grip of a given width, one finger out).
- **His skin and face** in our tones: a skin's colour by one number, lips, brows and eyes as flat shapes, as his vest and cap are today. MakeHuman's photographed skins are not used.
- **Hair** as ours is: a sculpted mass that swings, not MakeHuman's cards of painted strands.

## How he is dressed

| | |
|---|---|
| **A garment** | Its mesh, by our sculpting code or any tool; each of its points held by three of the body's, a little off them; its bones' weights taken from those points; the pieces of skin it hides; its layer (MakeHuman's own numbers: 31 next to the skin, 50 clothes, 63 coats [W]); its place; its colours |
| **Places** | Head (cap, helmet, hood), face (goggles, mask), trunk (shirt, jacket), over the trunk (vest), back (pack), hands (gloves), legs, feet, and the whole body (a suit) |
| **A set** | What is worn together: the uniform of today; cold gear (jacket, gloves, hood); a suit for no air. Which set is a rule of [part 5](05-carried-and-surroundings.md), by the world |
| **To add one** | Its file and its line in the list of garments. It fits every body there is |
| **Triangles** | Under a uniform only the head, neck and hands of the body are drawn: some 6,000 of its 26,700 [sum; G]. With the clothes, as many as today's 28,000 |
| **Far off** | Fewer: the fingers and the face still, then a body of a few thousand triangles (our maker already thins a mesh [D: `LIGHT`]) |

## For a creator

The owner asked later for a creator for players ([part 9](09-a-creator.md)). This body comes with the shapes one needs, 1,258 of them, free to give to players inside the game; the two other bodies do not. Whatever the creator becomes, PE1 leaves its door open: the maker runs in the game itself, from numbers to a mesh in a moment.

## What is not known

- **How large MakeHuman's files are**: on none of the pages read. To be read before the owner is asked for the download.
- **How he looks in our tones**: the reason PE1 ends with the owner looking at him before any clothes are made.
- **Faces from near.** A face that is nearly right is worse than a plain one. Kept simple, under a cap, and judged at PE1.
