# 35, part 1: what the loop is made of

Part of [35. The first loop](../35-the-first-loop.md). The owner: "making it modular". **[C]** read in the code; the rest is proposed.

**The rule: seven parts, each of which knows its neighbours by one thing alone.** To add to one is a file and a line in its list, as the person's four lists are already ([the person](../../../rust/docs/systems/the-person.md), "What is modular").

| Part | What it answers | What it hands on | To add to it | Step |
|---|---|---|---|---|
| **The galaxy** | Which gates are there; which leads to which | A seed's neighbours; an address's seed | Nothing: a list | FL1 |
| **The journal** | What has this player done | Lines, never changed: been here, learnt this, solved that | A kind of line | FL2 |
| **The finds** | What lies on this world, and where | For each: its number, its place, its shape, its verbs, what it says to a tool, what it gives | A kind of find | FL3 |
| **The verbs** | What one's hands can do | That it was done | A verb | FL3 |
| **The tools** | What one can see that eyes don't | What was read | A tool; a thing it reads | FL4 |
| **The riddles** | Is it solved | Yes, once | A riddle, with the program that solves it | FL6 |
| **The rounds** | What this world asks, and in what order | The finds to lay, the riddle, where the address is | A recipe | FL3 (one recipe), FL8 |

## How they fit

```
the galaxy ──> where this world leads ──┐
                                        v
the world's land ──> THE ROUND: a recipe, chosen by the seed ──> the finds, laid on the land
                                                                     │
                          eyes, hands (verbs), tools ───────────────>│
                                                                     v
                                      a riddle solved, a thing read ──> the journal ──> the book, the map
```

- **A find gives, it does not know what it is for.** It may give a symbol or six, a line of story, a tool, a ship, a way down. So the same address can be on a stone today, on a temple's wall later, and rings or a wreck come in with nothing else touched.
- **A riddle knows no place**: it has its state, its moves and its end. Standing stones carry it first, a temple's door after.
- **A round is words, not code**: "a carved stone by the gate, worn, all six symbols", "traces of a field, standing stones 900 m off, the order of a story, the address in two halves". Twenty recipes are twenty short texts, each tried over a thousand worlds.
- **The journal is the only thing kept.** The book, the map's gates, the finds' pages, what is open or shut: all worked out from its lines. So a save cannot disagree with itself, and a server can hold the same lines one day.

## What every find has

| | |
|---|---|
| **Number** | Its world's seed, its kind, which one: the same for every player, whatever the land does |
| **Place** | By rule, on the land as it is: level or not, how far from the gate, clear of water, trees and the gate's view |
| **Shape** | A model as the stones' are, solid, worn, buried or overgrown by this world's climate |
| **Verbs** | Those it takes, each with its hint and how long it is held |
| **To a tool** | What it is made of, whether it belongs here, what it tells |
| **Gives** | What the journal writes |

**Near alone**: a world's finds are some tens; their numbers and places are worked out once as the world is made, their shapes only as one comes near.

## Seen and tried

- **By orders in an open copy**: `find next`, `go to find 2`, `use`, `journal`: a whole round played by a program, for every recipe.
- **A test that walks the galaxy**: from a thousand first worlds, by what the finds give alone, one always gets on, and never more than a few worlds round in a circle.
- **In the developer's panel**: this world's recipe and its finds, each with a button that goes there. In the Ascended Editor: the finds, as its other models are; the places' maker at FL7.
