# 6. Sea caves

Part of [the coasts' plan](../36-coasts.md), **a proposal, nothing built**. Marks and sources: [part 12](12-choices-risks-sources.md#marks). Asked by the owner on 2027-01-01 ("Beach side caves as well"). The caves' own plan is [27](../27-caves.md): its C9 says "limestone built; then sea and ice". This part says what a sea cave is, what of the caves' machinery serves as it is, what lacks, and **whose step each piece is, so that nothing is counted twice**.

## Real ones

| | | From |
|---|---|---|
| **What it needs first** | A weak line in the cliff: a fault, a dyke of another rock, the parting between two beds, the meeting of two rocks. No weak line, no cave | [R: Sea cave] |
| **What digs it** | Waves: the water and the air they drive into cracks, and the sand and stones they throw. Most of it breaks off piece by piece. Walls rounded smooth low down show where cobbles were rolled | [R] |
| **Its shape** | Along a fault: straight, high and narrow, like a canyon with a roof, often leaning. Along a bed: wide under a low roof. Mostly one passage or one room; great rooms where faults cross. Through a headland from both sides: a tunnel, then an arch | [R] |
| **Which rock** | Any. The biggest in lava and hard old rock; basalt goes deepest. None in rock too weak to hold a roof | [R] |
| **Which shore** | Facing the swell: the larger. In a sheltered bay: small. More mouths, faster | [R] |
| **How long** | **Mostly 5 to 50 m.** Of all the world's, 45 known over 200 m, 18 over 300, 10 over 400, 3 over a kilometre; the longest 1.5 km, with 12 mouths | [R] |
| **How large** | A mouth 40 m high; one 220 m wide; one room of 221,000 m³. Fingal's Cave: 45 to 85 m long by who measured, 20 to 23 m high, walled with basalt columns. Daylight still seen 189 m in | [R: Sea cave, Fingal's Cave] |
| **Its floor** | The sea at the mouth; inside, cobbles, or sand at the back. One cave 100 m long through a headland has a sand floor one walks at low tide, and is under water from end to end at high tide. Another has a walkway of broken columns just over high water | [R: Merlin's Cave, Fingal's Cave] |
| **Light from the water** | Where the mouth goes on under water, daylight comes in through the sea, which keeps the red: the whole cave glows blue from below. The famous one: 54 to 60 m long, 25 wide, its mouth above water 2 m wide and 1 m high, a larger opening under it | [R: Blue Grotto] |
| **A roof fallen in** | A round pit in the land behind the cliff with the sea in it; a ceiling with an eye of sky. Fallen all along: a narrow deep cleft running inland, a cave often left at its head | [R: Sea cave, Benagil, Geo] |
| **A blowhole** | A cave with a small hole up to the land at its inner end: each wave drives the air and the water up it. Spray 30 m high every 13 to 17 s; the air itself at 70 km/h | [R: Blowhole] |
| **Old ones** | Caves cut when the sea stood higher, now 30 m up the cliff and dry; others under today's sea for 12,000 years | [R: Sea cave] |
| **How many** | Not told by what was read. **One of 5 to 50 m each 1 to 3 km of exposed cliff in bedded or columnar rock; one over 100 m in 100 km; a blowhole in one cave of twenty** | [M] |

## What the caves' machinery gives already

Read in the caves' plan and code ([27](../27-caves.md), [its walls' field](../27-caves/09-the-walls-field.md), `forms/src/caves/`, `world/src/caves.rs`) [D, C]:

| Piece | Serves a sea cave as it is? |
|---|---|
| Two sheets from a middle line, floor and roof (`sheets.rs`) | **Yes**: "wedges" are among the shapes they hold. A kind of its own is one file, as `tube.rs` and `halls.rs` are |
| Walls from a field, with beds, cracks and fallen blocks (`build.rs`, `field.rs`, `nets.rs`) | **Yes**, and well: a sea cave is a crack widened. The cliff's own beds go on inside it |
| The hole in the land where the land lies between floor and roof (`caveHole`, `caveLid`) | **Yes**: in a cliff's face the mouth makes itself, and a second mouth on the far side of a headland too |
| A roof fallen in, its hole to the sky (`halls.rs` `may_open`) | **Yes**: the pit behind the cliff, the blowhole's eye |
| Light by how much sky each corner sees; walking on the floor's sheet; the echo | **Yes** |

## What lacks

| | What | Whose |
|---|---|---|
| **1. Where they are** | `cave_of` knows lava and limestone only; it wants a slope of 15 to 38° to walk in by, and a mouth at least 1 m over the sea (`STEEP`, `CLIFF`, `OVER_SEA`). A sea cave is the opposite on each count: in a wall, at the water. Its rule: an exposed cliff of a rock that holds a roof, a weak line (the cliff's own cracks, `Build`), so many a km | **This plan, CO6** |
| **2. The cliff round its mouth** | The notch along the foot, the cleft where a roof fell all along, the dark mouth seen from 3 km before the cave itself is made (caves are asked for within 2 km) | **This plan, CO6** |
| **3. The kind itself** | A wedge along a crack: high and narrow, or wide and low, by its weak line; its floor under the sea at the mouth, rising to cobbles and a beach at the back; its walls rounded below, broken above; far larger than a limestone passage (a mouth to 40 m), so coarser cells far from the eye | **The caves' C9**, as its plan says |
| **4. The sea inside** | The water is drawn over the land's height; inside, it must go by the cave's floor. The swell running in, rising and falling, white at the back; the blowhole's jet | **World - Water**: with its shore (WA7) and the water near one (WA12); the caves' C17 is still pools |
| **5. Light from the water** | The moving green-blue light the sea throws on a roof; the blue glow is the rare one, where the mouth goes on under water | The caves' C15 with the water's WA4 |
| **6. The tide in them** | A floor walked at low water and drowned at high | WA10, if the owner wants tides |
| **7. Its sound** | The boom of a wave shut in, the suck of its going out, the blowhole's roar | **Game - Sound**; the echo is built (C8) |
| **8. Wading and swimming** | A cave one cannot enter dry | [The person](../30-the-person.md): not asked here |

**An arch is a cave with two mouths.** A tunnel through a headland, the land's top still over it, is what the caves make already: two sheets, a hole in the land at each end. So an arch joined to its cliff needs no new way of drawing: [part 10](10-cliff-arch-needle.md).

**Counted once**: the hours of the kind itself are C9's (8 to 14 for sea and ice together, in the caves' plan). CO6 here counts only 1 and 2 and the arch's placing.
