// Whose each entry is, on the net map: the people it is one of, was made by or is told of. Read from the volume and the section it stands in, then from its name where a section holds several.
// The timeline's eight lines have the same (page.css). The Jaffa's orange-brown is the owner's choice. Each other colour was set by a program as far from every other as thirteen can be (16 at least as they are seen, 9 by those who do not see red or
// green; 15 and 8 are what is asked), so none is changed by eye.
export const RACES = [
  ['Ancients', '#009eff'],
  ['Ori', '#fc48e6'],
  ["Goa'uld", '#fed600'],
  ['Jaffa', '#bc5b02'],
  ["Tok'ra", '#63ff92'],
  ['Asgard', '#31caba'],
  ['Replicators', '#ff2769'],
  ['Earth', '#09c900'],
  ['Human worlds', '#975da8'],
  ['Wraith', '#a200ff'],
  ['Pegasus', '#aef3ff'],
  ['Other beings', '#ecadff'],
  ['No one people', '#638a7a'],
];
const [ANCIENTS, ORI, GOAULD, JAFFA, TOKRA, ASGARD, REPLICATORS, EARTH, HUMANS, WRAITH, PEGASUS, OTHERS, NONE] = RACES.keys();

/** By "volume / section / name", the first that answers. */
const WHOSE = [
  [GOAULD, /\/ (Anubis, half ascended|Kull warriors)$/],
  [ORI, /\/ (Hallowed are the Ori|Supergate|Ori ship)$|^ancients-and-ori \/ The Ori \//],
  [ANCIENTS, /^ancients-and-ori \//],
  [GOAULD, /^goauld \//],
  [JAFFA, /^jaffa-tokra-unas \/ [^/]*Jaffa|\/ Customs of the Jaffa \//],
  [TOKRA, /^jaffa-tokra-unas \/ The Tok'ra \//],
  [OTHERS, /^other-peoples \/ .*\/ (Nox|Furlings|Lya|Anteaus|Urgo|Harlan)/],
  [ASGARD, /^other-peoples \/ The great ones \//],
  [REPLICATORS, /^other-peoples \/ Machines \/|^pegasus \/ The Asurans \//],
  [OTHERS, /^(other-peoples|jaffa-tokra-unas) \//],
  [EARTH, /^earth \/|\/ (Of|Ships of) Earth \/|\/ (The expedition|Midway|Icarus Base|P90)$/],
  [HUMANS, /^human-worlds \/|^destiny \/ .*\/ (Ginn|Varro|Kiva|Novus|Tenera)/],
  [WRAITH, /^pegasus \/ The Wraith \/|^(pegasus|ships-and-weapons) \/ .*(Wraith|culling|Michael Kenmore|Todd)/],
  [PEGASUS, /^pegasus \/ Peoples \/|\/ (Teyla Emmagan|Ronon|Acastus Kolya)/],
  [EARTH, /^(pegasus|destiny) \/ Its people \//],
  [ANCIENTS, /^destiny \/ The ship \/|\/ (The city|Ring of the Ancestors)$|\/ (Of|Words of) the Ancients \/|\/ (Puddle jumper|Aurora class|Drone|Merlin's weapon)$/],
  [OTHERS, /^destiny \/ Whom it met \//],
  [ASGARD, /^(devices|ships-and-weapons) \/ .*(Thor's|Asgard|Time dilation|Beliskner|The O'Neill|Valhalla|Replicator disruptor)/],
  [HUMANS, /^(devices|ships-and-weapons) \/ .*(Tollan|Galaran|Memory stamp|Ion cannon|Seberus|The Sentinel)/],
  [OTHERS, /^devices \/ Of the others \//],
  [GOAULD, /\/ (Of|Ships of|Words of) the Goa'uld[^/]*\/|\/ (Staff weapon|Zat'nik'tel|Shock grenade|Pain stick|Tac|Kull disruptor)$/],
];
export const raceOf = (volume, section, name) => WHOSE.find(([, is]) => is.test(`${volume} / ${section} / ${name}`))?.[0] ?? NONE;
