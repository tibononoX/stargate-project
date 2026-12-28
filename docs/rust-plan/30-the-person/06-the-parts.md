# The person, 6: the parts, their doors, what he costs

Part of [the person made anew](../30-the-person.md). The owner: "Should be modular to expand on it later on." Here are the parts, what each gives the others, and what one writes to add to it. They are lists and functions, as the game's other parts are: no plug-ins, no scripts, nothing made for a need nobody has. Paths from `rust/`; **new** where it is not there today.

## The parts

| Part | Where | Its door: what the others ask of it |
|---|---|---|
| **1. His looks** | `forms/src/person/made/` **new** | A few numbers (sex, age, build, height, face, skin, hair, a seed) in; his mesh, his joints and their weights out |
| **2. His clothes** | `forms/src/person/worn/` **new** | A list of garments and the sets they make; a body and a set in, the meshes to draw and the skin to leave out |
| **3. His skeleton and pose** | `forms/src/person/skeleton.rs`, `pose.rs` (there) | A way of holding himself (`Hold`) in, each joint's place out. Gains fingers, a jaw, eyes |
| **4. The rules of moving** | `sim/src/foot.rs` (there), `sim/src/foot/acts/` **new** | What is asked (`Input`) and the ground in, the mover a beat later out. A move with a beginning and an end (a climb, a ladder, sitting) is an act: when it may start, how the mover goes, when it ends |
| **5. Recorded motion** | `sim/src/person/motion.rs`, `recorded.rs` (there) | The mover and what he is doing in, his legs and trunk out. Its files made by a tool from recordings and a list |
| **6. What lies over the walk** | `sim/src/person/over/` **new**, from today's `holds.rs`, `gestures.rs`, `springs.rs` | A list in a fixed order; each takes a `Hold` and his state and gives the `Hold` back |
| **7. Things to use** | `sim/src/used.rs` **new** | Whoever makes a thing puts its entries in; an eye and a way in, the entry looked at out; an entry and F in, its event out |
| **8. Things carried** | `sim/src/kit.rs` **new** | The table of things; what he has, where, and what is in his hand |
| **9. His state** | `sim/src/person/state.rs` **new** | Where he is (the air, the cold, the wind, the water, how he landed) in; breath, warmth, air, hurt out |
| **10. The views** | `sim/src/rig.rs`, `bob.rs` (there) | The mover and his head in, the eye out. One's own alone |
| **11. Who drives him** | `sim::foot::Input` (there); the list of people is [plan 23](../23-playing-together.md)'s `sim/src/people.rs` | The keys, the line from another machine, or a mind of the game's: all give an `Input` a beat |

## To add

| One wants | One writes |
|---|---|
| Another face, build or skin | Nothing: numbers |
| A choice in the creator | Its row, its number in a person's data (never used again for another), the shapes it moves |
| A garment | Its file, its line in the list of garments (its place, its layer, what skin it hides) |
| A set of clothes for a kind of world | A line: which garments, when |
| A move | Its rule, a file in `foot/acts/`; its line in the list of acts; its recordings with their tag in the tool's list, or its formula |
| A recording | Its file in the folder the tool is given, its line in the tool's list (as today [D]) |
| Something his body shows (a limp, a shiver) | A function in `person/over/`, its line in the list |
| A thing to use | An entry where the thing is made; what its event does, in the rules |
| A thing to carry | Its line in the kit's table, its form, what its event does |
| Something that harms or helps him | A line in his state's rates |
| A way of seeing | A line in `View::ALL` (as today [C]) |

## What must hold

- **One body in every view and for everyone.** Nothing is drawn for one's own eyes that others would not see him do.
- **Others are worked out, not sent** ([plan 23](../23-playing-together.md), 4): what one machine sends of a person is what he was asked and what he did, never his joints.
- **The makers are the Rust game's own.** The web game's tree is read no more for him: its files stay as they are, for it.
- **Nothing of a world in a shader's text; what cannot be seen is not drawn**: his far bodies thin out, his fingers and face are not worked out past where they show.
- **No real person's likeness**, nobody's model traced: faces by numbers and seed.
- **Adults only.** MakeHuman's age goes down to a baby: ours does not. A person's age, face, build and height stay together within an adult's, whether chosen, drawn by chance or by seed, or received from another machine; a test holds the range.
- **Never undressed.** The body always wears a plain layer of ours, a shirt and shorts: under every set, in the creator, in the Model Viewer and in every picture, and when a garment is missing or fails to load. No slider for the body's intimate parts.

## What he costs, and the goals

**Measured by PE0** (2026-12-28, 2560x1440, by world 3000's gate, a frame of some 11.5 ms of the card; [the person's page](../../../rust/docs/systems/the-person.md), "Cost"): the body of before PE1, of 28,000 triangles (the new one, of 38,000, some 10 % more: [part 7](07-the-steps.md), PE1), takes 0.08 ms of the card seen from near, 0.035 from the middle distance, nothing through his own eyes (not drawn), 0.005 for his shadow when the map is drawn again; the processor 0.01 ms a beat standing, 0.027 running. Eight take 0.5 ms and 0.2; twenty-four 1.9 and 0.6. So the goals below hold already for today's body, and are what the new one may take more. The goals:

| | Oneself | Each other in view | Eight others |
|---|---|---|---|
| The card, a frame | 0.3 ms | 0.1 ms | 1 ms with their shadows ([plan 23](../23-playing-together/09-one-state-and-seeing.md)'s own) |
| The processor, a beat | 0.2 ms | 0.1 ms (the web game's rules and body took 0.1 ms a person [D]) | 0.8 ms |
| The card's memory | 3,456 bytes of joints (72 of 12 numbers [C]) and his mesh | The same joints; the mesh shared where the looks are | |
| Triangles | 30,000 near | 30,000 within 15 m; 8,000 to 60 m; 2,000 beyond; none past where he is a pixel tall | |

How they are kept: fingers and face only within 15 m; the search for his motion ten times a second near, four past 30 m, each person's on a beat of its own so that they never fall together; springs and reaching only for those in view.

**The card's 72 joints a model**: 70 are used by the new body, its two eyelids counted ([part 2](02-the-model.md)), two left. The number is ours: a joint is three rows of the 256 every card has [C: `model.rs`], so 85 at the most. Each joint more is 48 bytes told to the card a frame and its share of the pose worked out, for every person in view: eight more joints on eight people, 3 KB a frame, little; but past 85 a model must be cut in two.

## What is sent for others, piece by piece

| Piece | Bytes | When |
|---|---|---|
| His mover (plan 23) | 30 | As plan 23 says |
| Where he looks (two angles) | 2 | With it |
| What is in his hand, his set of clothes, how he is (cold, hurt) | 3 | As they change |
| An act begun (which, on what edge) | 4 | Once |
| A thing used (which, what) | 4 | Once |
| His looks ([part 9](09-a-creator.md)) | 12 to 80, 128 at the most | Once, as he comes, and when changed |

His fingers, his reach, his springs, his shiver: worked out on each machine.

## Who builds what

| | |
|---|---|
| **All the steps** | A session of its own (the owner, 2026-12-28), started when they say so: [the person](../../../rust/docs/systems/the-person.md)'s files have no session of their own today |
| **[Playing together](../23-playing-together.md)** | The list of people and the line. This plan gives it the bytes above; its TG steps draw several |
| **[Caves](../27-caves.md)** | Wait on PE5's getting up on things; ladders come with them |
| **[The sound](../21-the-sound.md)** | A cue for each new move and thing used; her own breath |
| **World - Weather** | The wind and the cold his body reads (PE6) |
| **UI** | The bar, the page of one's person, the settings: by [UI_STYLE](../../UI_STYLE.md) |
