//! The Nature Viewer's Helpbook page and its "?"s (`families::nature`, its tab, and its pages; the numbers under them: `recipes`): what each of its
//! parts does, and its keys.
use ui::help::{Key, Page, Part, Verb};

pub const HELP: Page = Page {
    about: "What grows on the world, as the Rust game makes it, a page a family, in a view of its own; under every page but the trees', its forms' numbers, tried and Saved.",
    parts: &[
        Part { name: "The world", does: "The world the view runs; its species, one a kind it fills (oak, spruce, palm...), as its numbers choose them." },
        Part { name: "Species", does: "Which of the world's species: its kind, its seed." },
        Part { name: "Age", does: "Young, half-grown, grown, old, ancient, dead, ancient dead: the seven ages every tree of the game has." },
        Part { name: "Tree", does: "Which tree of the species, by its number: each grows its own way from it." },
        Part {
            name: "Shown",
            does: "One tree, its seven ages, twelve of it or each of the world's species, in rows in the middle of the patch (alone, or among the world's trees: Round them); or a patch of the world's woods itself, its trees stood by the game's rule; or by biome, a patch of one of the world's biomes wherever it is on the world. In the world's light.",
        },
        Part {
            name: "Grown in it",
            does: "In a patch of forest or of a biome, which of the world's own grow in the view, each by its box: its trees (its bamboos, its tall cacti and what climbs them with them), its bushes, its grass, its small plants, its mushrooms, its low cacti, its stones, and its dead wood, driftwood and termites' mounds.",
        },
        Part {
            name: "Round them",
            does: "Round one tree, its ages, twelve of it or the species: nothing but the ground (the rows alone); the world's own trees and things cleared 30 m round them; or standing as the game stands them.",
        },
        Part { name: "Patch", does: "Which patch of the world's woods near its gate the view is in: the thickest first, each 160 m from the others at least." },
        Part {
            name: "Biome",
            does: "By biome: the world's biomes as its map gives them, the most of its land first. Under it, how much of a wood its trees are and its kinds of grass, numbered as on the grass page; its trees as they stand there in Its measures.",
        },
        Part {
            name: "Place",
            does: "Where in the biome chosen the view is, each 5° from the others at least, with the trees the game stands within 250 m: a wood's the thickest first (its trees stand in groves, a clearing among them), the others' the deepest in it first. The eye down in it, at 15:00 there.",
        },
        Part {
            name: "Its year",
            does: "Where the species chosen grows: its time of year (0 its spring, a quarter its summer), which moves the world's date, the hour kept; its season, its warmth and rain then; its year's warmth, rain and leaves, a line where it is now.",
        },
        Part { name: "Its numbers", does: "Its species' numbers, tried from a quarter to four times its own: grown at once, never saved; amber while tried." },
        Part {
            name: "Level",
            does: "How its trees are drawn: each by how far it is, as the game draws them (in full near, at its middle level farther, by its pictures past that, a dot farthest); or all in full, or all at their middle level, however far. The rows' own trees have no pictures: past their middle level they stay at it.",
        },
        Part {
            name: "Its measures",
            does: "In a patch of forest or of a biome, how the world's own trees stand in it, as the web's tree maker measured its patch: so many a hectare by their ages; how evenly (Clark and Evans's R: 1 by chance, over 1 apart, under 1 in clumps); so many of 100 under a taller one's crown, or with their crown mostly in another's; their own kind nearest, against chance; each species' count.",
        },
        Part {
            name: "Measured",
            does: "From the tree grown: how high, its trunk at its foot, the tries its check took, its triangles in full and at the middle level, the time to grow it.",
        },
        Part {
            name: "Page",
            does: "Which family: its trees, its grass, its cacti, its bamboo, its bushes, its small plants, its mushrooms, what climbs its trees, its stones, in the same view. Each page: what this world has, then the numbers of the form chosen, for every world, with their Saved. The trees are only looked at: their numbers are tried, never saved.",
        },
        Part {
            name: "Patch size",
            does: "How much of the world round the spot its view draws, by how wide it is across: past it, and where its sky would be, a plain backdrop, as the web's tree maker has it; or the whole world, to its horizon.",
        },
        Part {
            name: "Grass: the kind",
            does: "One of the world's own kinds of grass, made from its places, its seed and its gravity (16 at most): its form, its path, its height, what it was made for and where it grows (each cover by the summers it takes, and under which trees).",
        },
        Part {
            name: "Grass: its pictures",
            does: "Its 32 far pictures, painted from its numbers and its own seed: a row for each of the four sorts of card, eight of each, coloured as the cards are. Seen far off: how much of its ground's colour and of straw the land shows of it, at three slants, measured on them.",
        },
        Part {
            name: "Grass: where it grows",
            does: "Places of the world's map where it grows, the middles of its stretches first, some 290 km apart: the view goes there, down in it, at 15:00 there.",
        },
        Part { name: "Grass: in the view", does: "It alone on every cover, or among the world's other kinds as they grow; the view sent where it grows again." },
        Part {
            name: "Grass: the form",
            does: "Which of the 20 forms a world's kinds of grass take, by their places, and how many of this world's take it. One it has no kind of can be chosen too: its numbers are every world's.",
        },
        Part {
            name: "The form's numbers",
            does: "The ranges every plant of the form is drawn in, on every world, not this one's alone. Moved, this world's are made again at once by the game's own maker, in the view; amber, tried and not saved. Saved writes the form, alone, to rust/saved/: the World view and an open copy of the game make their world again with it where it grows, the game has it from its next build; Back to saved, Back to its own: as last saved, or as the code has it.",
        },
        Part {
            name: "Cacti: the form",
            does: "One of the five column cacti (saguaro, cardon, organ pipe, tree cactus, woolly column), grown on the world as it grows its own: on its column's place, its seed and its gravity; or one of the four low ones (barrel, globes, cholla, prickly pear), drawn by the game's own programs. Here: one the world really has, shown as it has it.",
        },
        Part {
            name: "Cacti: shown",
            does: "A column: one, its seven ages or twelve of its form, in rows 60 m south of the gate, the world's own trees and things cleared 30 m round them. A low one: one at its own height, twelve at the heights it stands at in the world, or the four forms side by side; a cholla's four plants too, young to old, and its five ways of growing side by side. In the world's light.",
        },
        Part {
            name: "Cacti: grows as",
            does: "A cholla's way of growing: teddy-bear, jumping, cane, staghorn or pencil. As its seed has it: one of those that live through the coldest nights where it stands. One chosen is grown on this world whatever its cold.",
        },
        Part {
            name: "Cacti: seed",
            does: "Which of a low form, by its seed: 1 is the world's own where it has that form; each other number another of it, made on the same place.",
        },
        Part {
            name: "Bamboo: the form",
            does: "One of the five bamboos (thicket, giant, thorned, grove, mountain), grown on the world as it grows its own in its monsoon forests, or as it would there. Here: the world's own.",
        },
        Part {
            name: "Bamboo: shown",
            does: "One clump (or a grove's culms), its seven ages, or twelve of its form, in rows 60 m south of the gate, the world's own trees and things cleared 30 m round them.",
        },
        Part {
            name: "Bushes: the form",
            does: "One of the 40 forms, each after a real shrub, from a mat a hand high to a thicket of 6 m. Here: one the world grows (eight kinds at most, by its eight sorts of places), shown as it grows it; any other, as it would grow where it is at home.",
        },
        Part {
            name: "Small plants: the form",
            does: "One of the 36 forms: ferns, flowers, creepers, moss, cushions, big leaves, what is like grass, what stands in water. Here: one the world grows (22 kinds at most, by its nine sorts of places), shown as it grows it; any other, as it would grow where it is at home.",
        },
        Part {
            name: "Mushrooms: the form",
            does: "One of the seven forms, each a group of its caps. Here: one the world has in its woods or its moist meadows (four at most), shown as it has it; any other, as it would grow there.",
        },
        Part { name: "Stones: the rock", does: "One of the nine rocks, or ice. Here: one the world's stones are of (its bedrock, and what else its crust makes), shown as it lies there." },
        Part {
            name: "Stones: how it came",
            does: "What broke it and brought it: fallen from a cliff, carried by ice, rolled by a river or the sea, weathered where it lies... Its size, its wear and how deep it sits are by this. Here: one of this rock's on this world.",
        },
        Part {
            name: "Small: shown",
            does: "One; twelve, from the least it stands at in the world to the most; five of its form, each by the next seed; a stone's own shapes, a kind having up to four; each look its rock is painted in, side by side (which of them its kind wears in the game is by how it came and by its world); a bush's four plants: a young one, a grown one, one its place has marked (shorn by the wind, bitten by what grazes, or another grown one), an old one, which the world mixes. By the gate, the world's own cleared round them; the eye comes as near as 25 cm.",
        },
        Part { name: "Small: seed", does: "Which of the form, by its seed: 1 is the world's own where it has that form; each other number another of it, made on the same place." },
        Part {
            name: "Small: round",
            does: "The world's own grass, bushes, small plants and stones among them, as they stand in it; or left out, to see them whole. Its trees stand 30 m off either way.",
        },
        Part {
            name: "Climbers: the form",
            does: "One of the nine that climb a tree or hang from it: lianas, twiners, ivy, shingle climbers, beard lichens, hanging moss, perched rosettes, shelf fungi, aerial roots. Here: one that grows on some of this world's trees.",
        },
        Part {
            name: "Climbers: on",
            does: "Which of the world's trees it is shown on, that one only looked at. Carries it: the world grows it there. On any other, it is made for the place that tree stands in.",
        },
        Part {
            name: "Climbers: shown",
            does: "One tree, or its seven ages, with all that can grow on it; twelve trees, each with its own share of it, as they stand in the world; or the nine forms, each alone on a tree of its own.",
        },
    ],
    keys: &[
        Key { key: "Mouse", verb: Verb::Hold, does: "In its view: turn round" },
        Key { key: "Wheel", verb: Verb::Turn, does: "In its view: nearer, farther" },
        Key { key: "W A S D", verb: Verb::Press, does: "In its view: move over the ground; the arrows turn" },
        Key { key: "Back to its own", verb: Verb::Press, does: "Every number tried forgotten" },
    ],
};
