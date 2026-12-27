# The person, 4: seeing through him, and using things

Part of [the person made anew](../30-the-person.md). Marks as in [part 2](02-the-model.md). Anything on the screen follows [UI_STYLE](../../UI_STYLE.md); the owner's rules given before hold and are named where they decide.

## His own body, through his eyes

Most first-person games draw no body, only hands or a weapon; without one, "timing and distance" of a jump are hard to judge [W: Wikipedia, First-person]. Mirror's Edge drew arms and legs to show what the body does, at the price of hundreds of moves made for that view, over forty for a ladder alone [W]. Star Citizen, the owner's reference, draws the one body every view sees [M].

**Ours: the same body in every view**, as the owner's rule of feel asks (no camera of its own for acting). Through his eyes:

| | Rule | From |
|---|---|---|
| **What is drawn** | All of him but his head's parts (head, hair, cap, what is on his face): the parts are named, so they are left out [C] | |
| **Where the eye is** | At his eyes' bone, steadied: it keeps looking at the same place 6 m ahead while his head moves under it, as `bob.rs` does today [C]. Never fixed hard to the bone | Star Citizen's steadied view [M] |
| **His body faces where one looks** | So he sidesteps and steps back ([part 3](03-moving.md)). Looking down one sees one's chest, hands and boots | |
| **Nothing of him cuts the view** | His arms are held a little lower and wider than seen from outside; the near edge of the view is 5 cm off [G] | |
| **Looking straight down** is where sickness is worst [W: Wikipedia, on virtual reality] | The view stops 80 degrees down | |
| **It can be turned off** | A setting: hands and held things only, or nothing | |

**From behind him** nothing changes but what [part 3](03-moving.md) adds. **Between the two**, V as today; the eye travels from behind him into his head in 0.3 s, his head's parts gone once it is within 0.4 m.

## Comfort

What the pages give: a desktop's view 90 to 100 degrees wide, a console's 60, a narrow one on a near screen sickens [W: Wikipedia]; a still mark in the view's middle lessens sickness, which is why Mirror's Edge has its dot [W]; the list of the Game Accessibility Guidelines [W], each line's level in brackets.

| Setting | Today | Proposed |
|---|---|---|
| How wide the view is | 91.5 degrees, a slider [C] | Kept (the guidelines: a fitting width [basic], a setting [intermediate]) |
| How much the view moves with his head | One slider with the jumper's sway [C] | Its own, 0 to 100 % |
| The view wider as he runs | 0 to some degrees, fixed [C: `wider_jog`, `wider`] | A slider, 0 to 100 % |
| The view shaken as he lands | None | With the landing's gesture (PE6), a slider, 0 at first |
| A dot in the view's middle | The interface has a reticle's strength [C: `ui/src/settings.rs`]; whether anything shows on foot was not looked at | Off, small, or only while something can be used |
| The mouse's and stick's speed, turned upside down | There [C: `rig.rs` `mouse`, `invert`] | Kept [basic] |
| Every key and button bound as one likes | All of them [C] | The new ones too [basic] |
| **Held or pressed** | Sprint and crouch held, walk pressed [C] | Each of sprint, crouch and walk: held, or pressed once [intermediate: "avoid holding buttons down"]. Nothing asks for two keys at once |
| "Weight" | | [Part 3](03-moving.md) |
| No harm | | [Part 5](05-carried-and-surroundings.md) [intermediate: practice without failing] |

Phones do not count. The size of letters and their contrast are the interface's own page.

## One way of using anything

The owner's rules: in first person F acts on what one looks at, with no camera of its own; a panel opens on its own key and never touches the camera or the walking; F held brings the cursor, and over a panel holds the view still; the key's hint is in the bottom right corner; only what can be used here is told.

**What is there** works by those rules, three times over, each written apart (part 1). **What is proposed: one list of things that can be used**, which the jumper, the DHD, the Tel'tak and all that comes after put themselves in.

| A thing that can be used says | |
|---|---|
| **Where** | A shape the look can meet (a box, a disc, a ball), on what carries it: the jumper's own frame aboard it, as today |
| **From how far** | 2.5 m at most, as beside the DHD today [C: `BESIDE`]; a thing may say less |
| **What F does to it now** | Two or three words from a short list of verbs ("Open", "Close", "Sit", "Take", "Press", "Dial"), or nothing: then it is not told, not lit, and F does nothing (the owner's rule) |
| **How** | F pressed; F held so long (what cannot be undone: leaving a seat is held today [C]); or F held for the cursor (a dial, a screen). What can harm asks twice, as the ramp does in flight [C] |
| **Where the hand goes** | A place on it, which hand, the hand's shape (a finger out, flat, a grip of so wide); none for what is too far |
| **What happens** | One event to the rules, as today's `GateEvent` and `ShipPart` [C]. It is the event that other players are sent ([part 6](06-the-parts.md)) |

**What one sees before acting**:

- The corner's hint, as today: the key, then the verb and the thing.
- **The thing itself, lit a little along its edge** while F would do something to it. No word in the view's middle, no ring drawn over the world: the owner keeps the middle for what happens.
- From behind him the look is the camera's, through the view's middle, and counts from his head on, so that nothing behind his back is used.

**What his body does**: his head turns to it as it is looked at; on F his hand goes to its place and comes back (0.25 s there, as long back [G]), the event sent as the hand arrives. Too far for his arm, he leans; farther, nothing is offered.

**To add a thing to use**: where the thing is made, one entry (its shape, its verbs, its hand's place); in the rules, what its event does. No camera, no hint, no key to write.

## The corner and the bar

- **Hints** stay bottom right: at most three on foot, what works at any time told for 8 s as one arrives (today's rule aboard [C: `hinted.rs` `NEW`]).
- **The bar of things carried** ([part 5](05-carried-and-surroundings.md)): bare icons, the name as one is pointed at, shown as it changes and gone after 2 s. Bottom middle, low, since the corner is the hints'.
- **How he is** (cold, out of breath, hurt, no air): his body says it first; an icon beside the bar only while it matters. No bars of life in a corner.
