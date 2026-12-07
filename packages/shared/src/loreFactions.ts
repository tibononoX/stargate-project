// The Milky Way's powers (the owner's request, 2026-12-07: who holds what part of the galaxy), through seven eras of the
// show: who they are, how strong each was, which canon worlds (lore.ts) they held and when. From GateWorld's Omnipedia
// (the planets', the races' and the Goa'uld's pages, read on 2026-12-07), in our own words; docs/LORE_FACTIONS.md says what is
// the show's and what is ours: the strengths are our reading of it. Used by the galaxy explorer (/galaxyexplorer), not by the
// game yet. Pure data.

/** The eras, in order; a year is the show's. */
export const LORE_ERAS = [
  { name: "Ra's reign", years: 'before 1994' },
  { name: 'The System Lords', years: '1997 to 2001' },
  { name: 'Anubis returns', years: '2001 to 2004' },
  { name: "Ba'al and the Replicators", years: '2004 to 2005' },
  { name: "The Goa'uld fall", years: '2005 to 2006' },
  { name: 'The Ori crusade', years: '2006 to 2008' },
  { name: 'After the Ori', years: 'since 2008' },
] as const;

export type LoreFaction = {
  readonly name: string;
  readonly kind: "Goa'uld" | 'Jaffa' | 'Human' | 'Alien' | 'Machine';
  /** How strong in each era, 0 (not there) to 10. */
  readonly power: readonly [number, number, number, number, number, number, number];
  readonly about: string;
};

export const LORE_FACTIONS = {
  ra: { name: 'Ra', kind: "Goa'uld", power: [10, 0, 0, 0, 0, 0, 0], about: 'Supreme System Lord. He took people from Earth and settled them across the galaxy as slaves, until he was killed over Abydos.' },
  apophis: { name: 'Apophis', kind: "Goa'uld", power: [5, 8, 0, 0, 0, 0, 0], about: "The serpent god, SG-1's first great enemy, ruling from Chulak. He took over Heru'ur's fleet and Sokar's before losing his own at Vorash." },
  heruur: { name: "Heru'ur", kind: "Goa'uld", power: [5, 6, 0, 0, 0, 0, 0], about: 'Son of Ra and Hathor, with one of the largest fleets. Apophis destroyed him and took it.' },
  cronus: { name: 'Cronus', kind: "Goa'uld", power: [6, 6, 0, 0, 0, 0, 0], about: "The most influential System Lord after Ra, and one of the three who negotiated Earth's protection with the Asgard." },
  sokar: { name: 'Sokar', kind: "Goa'uld", power: [2, 5, 0, 0, 0, 0, 0], about: "An outcast who played the Devil, with Unas for envoys and a prison moon for a hell. He was days from attacking the System Lords when the Tok'ra killed him." },
  yu: { name: 'Yu', kind: "Goa'uld", power: [6, 6, 6, 2, 0, 0, 0], about: "The oldest System Lord, and the most reasonable. His interests lie far from Earth's part of the galaxy. Anubis's and Ba'al's old enemy." },
  baal: { name: "Ba'al", kind: "Goa'uld", power: [4, 5, 7, 10, 1, 1, 0], about: "He took most of Anubis's armies and territory and nearly ruled the galaxy. Later he hid on Earth behind his own clones." },
  anubis: { name: 'Anubis', kind: "Goa'uld", power: [0, 0, 9, 2, 0, 0, 0], about: 'Banished by the others for his crimes, half ascended, back with Ancient technology and the Kull warriors. He destroyed Abydos and attacked Earth.' },
  nirrti: { name: 'Nirrti', kind: "Goa'uld", power: [3, 3, 1, 0, 0, 0, 0], about: "Obsessed with making a perfect host, at the cost of whole peoples. Cast out after making a play for Cronus's territory." },
  ares: { name: 'Ares', kind: "Goa'uld", power: [2, 1, 1, 1, 0, 0, 0], about: "A System Lord with little territory. The Replicators' advance drove him back to worlds he had long abandoned." },
  moloc: { name: 'Moloc', kind: "Goa'uld", power: [2, 2, 2, 2, 0, 0, 0], about: "He had every Jaffa girl born in his domain killed. The Hak'tyl saved those they could." },
  morrigan: { name: 'Morrigan', kind: "Goa'uld", power: [2, 3, 3, 0, 0, 0, 0], about: 'A System Lord little is known of, once ruler of P3X-289.' },
  svarog: { name: 'Svarog', kind: "Goa'uld", power: [2, 3, 3, 0, 0, 0, 0], about: "Ruler of several worlds, and a gambler. Latona's Sentinel ended his invasion." },
  olokun: { name: 'Olokun', kind: "Goa'uld", power: [2, 3, 3, 0, 0, 0, 0], about: "Some of his Jaffa turned out to serve Anubis. Killed in the war against Ba'al." },
  kali: { name: 'Kali', kind: "Goa'uld", power: [2, 3, 3, 0, 0, 0, 0], about: "The Destroyer, Bastet's ally. Anubis wiped out her outpost on Cerador." },
  bastet: { name: 'Bastet', kind: "Goa'uld", power: [2, 3, 3, 0, 0, 0, 0], about: "Kali's ally: they made a treaty together with Sobek. Killed in the war against Ba'al." },
  camulus: { name: 'Camulus', kind: "Goa'uld", power: [0, 1, 3, 0, 0, 0, 0], about: "A late riser who lost everything to Ba'al and asked Earth for asylum." },
  amaterasu: { name: 'Amaterasu', kind: "Goa'uld", power: [0, 0, 1, 3, 0, 0, 0], about: "She rose in the System Lords' last years. The Replicators took her fleet." },
  goauld: { name: "Lesser Goa'uld", kind: "Goa'uld", power: [2, 2, 2, 1, 0, 0, 0], about: 'The many minor lords, such as Hathor, Pelops, Marduk and Qetesh, holding a world or two each.' },
  replicators: { name: 'Replicators', kind: 'Machine', power: [0, 0, 0, 8, 0, 0, 0], about: "Machines that eat technology to make more of themselves. They swept through the Goa'uld's domains until Dakara's weapon undid them all at once." },
  jaffa: { name: 'Free Jaffa', kind: 'Jaffa', power: [0, 0, 1, 2, 9, 5, 8], about: "The Goa'uld's former soldiers: first a resistance, then a nation, with Dakara, deep in Ba'al's old territory, for capital." },
  haktyl: { name: "Hak'tyl", kind: 'Jaffa', power: [0, 1, 1, 1, 0, 0, 0], about: "Jaffa women who escaped Moloc and fought him, moving from world to world." },
  sodan: { name: 'Sodan', kind: 'Jaffa', power: [1, 1, 1, 1, 1, 0, 0], about: 'Jaffa who broke from their god Ishkur five thousand years ago and hid on a world of their own. A Prior had them destroyed.' },
  lucian: { name: 'Lucian Alliance', kind: 'Human', power: [0, 0, 0, 1, 6, 5, 7], about: "Smugglers and mercenaries who filled the gap the Goa'uld left. They rule by controlling the food, and the kassa." },
  ori: { name: 'Ori', kind: 'Alien', power: [0, 0, 0, 0, 2, 10, 0], about: 'Ascended beings who live on worship. First came their Priors, then their fleets, through a Supergate.' },
  asgard: { name: 'Asgard protection', kind: 'Alien', power: [2, 2, 2, 2, 2, 2, 0], about: "27 worlds the Goa'uld agreed to leave alone, by treaty. It ended with the Asgard themselves." },
  tokra: { name: "Tok'ra", kind: 'Alien', power: [1, 2, 1, 1, 1, 1, 2], about: "Goa'uld by birth, at war with them for millennia from hidden tunnels. Once it was won, they built a city in the open." },
  aschen: { name: 'Aschen Confederation', kind: 'Human', power: [3, 3, 0, 0, 0, 0, 0], about: 'Polite and patient, and generous with vaccines that leave their allies with no children. What became of them after Earth saw through it is unknown.' },
  tollan: { name: 'Tollan', kind: 'Human', power: [1, 2, 0, 0, 0, 0, 0], about: 'The most advanced humans Earth had met, proud of it and neutral. Anubis had Tollana destroyed.' },
  nox: { name: 'Nox', kind: 'Alien', power: [1, 1, 1, 1, 1, 1, 1], about: 'One of the four great races: pacifists who hide a floating city, their forest and themselves.' },
  hebridan: { name: 'Hebridan', kind: 'Human', power: [1, 1, 1, 1, 1, 0, 1], about: "A rich society of humans and the Serrakin, who freed them from a Goa'uld long ago. It fell to the Ori." },
  tauri: { name: "Tau'ri", kind: 'Human', power: [0, 1, 2, 2, 2, 2, 3], about: 'Earth, its Alpha Sites and, in time, its ships.' },
} as const satisfies Record<string, LoreFaction>;

export type LoreFactionId = keyof typeof LORE_FACTIONS;

/**
 * Who held each canon world, and in which eras (0 to 6): "apophis 0-1, jaffa 2-4, ori 5". The worlds not here were nobody's:
 * free, abandoned or unknown.
 */
const HELD: Readonly<Record<string, string>> = {
  Earth: 'tauri 1-6',
  Abydos: 'ra 0',
  'Alpha Site': 'tauri 1-2',
  "Apophis's training camp": 'apophis 1',
  Argos: 'goauld 0',
  "Arkad's planet": 'jaffa 4-5',
  "Arkhan's planet": 'ares 0, ares 3',
  "Baal's outpost": 'baal 0-3',
  'Cal Mah': 'jaffa 2',
  Cartego: 'apophis 0-1',
  Chulak: 'apophis 0-1, jaffa 3-4, ori 5, jaffa 6',
  Cimmeria: 'asgard 0-5',
  'Counterstrike planet': 'ori 5',
  Dakara: 'baal 0-3, jaffa 4-6',
  'Dar Eshkalon': 'jaffa 4-6',
  Delmak: 'sokar 0-1',
  Erebus: 'goauld 0-2',
  Galar: 'goauld 0, asgard 1-5',
  "Hak'tyl (I)": 'haktyl 1-2',
  "Hak'tyl (II)": 'haktyl 2',
  "Hak'tyl (III)": 'haktyl 3, jaffa 4-6',
  Hanka: 'nirrti 0-1',
  "Hathor's planet": 'goauld 1',
  Hebridan: 'hebridan 0-4, ori 5, hebridan 6',
  "Jamala's planet": 'goauld 0',
  Juna: 'heruur 0-1',
  "K'Tau": 'asgard 0-5',
  Kallana: 'cronus 0-1, jaffa 4',
  "Khonsu's planet": 'anubis 2',
  Langara: 'ori 5',
  "Martin's homeworld": 'goauld 0-1',
  'Medieval Christian planet': 'sokar 0-1',
  'Nox homeworld': 'nox 0-6',
  "Osric's planet": 'ori 5',
  'P2C-257': 'goauld 0-2',
  'P2M-903': 'baal 4',
  'P2R-866': 'ori 5',
  'P2X-338': 'goauld 0',
  'P2X-885': 'ori 4-5',
  'P2X-887': 'anubis 2, baal 3',
  'P3C-249': 'jaffa 2-6',
  'P3R-636': 'goauld 0',
  'P3S-114': 'baal 0-3',
  'P3S-452': 'goauld 0-2',
  'P3X-289': 'morrigan 0',
  'P3X-367': 'nirrti 2',
  'P3X-421': 'goauld 0-3, ori 4-5',
  'P3X-584': 'anubis 2',
  'P3Y-229': 'ori 5',
  'P4A-771': 'goauld 0-1',
  'P4C-970': 'aschen 0-1',
  'P4S-161': 'jaffa 3-6',
  'P4S-237': 'baal 0-3',
  'P4X-347': 'goauld 0',
  'P4X-650': 'tauri 3-6',
  'P5R-357': 'baal 0-2',
  'P5S-117': 'baal 0-3',
  'P6G-452': 'lucian 4-6',
  'P6Y-325': 'ra 0',
  'P8T-365': 'jaffa 4, ori 5, jaffa 6',
  'P8T-474': 'ori 4-5',
  'P8X-412': 'goauld 0-1, ori 4-5',
  'P8X-873': 'apophis 0-1',
  'P9C-882': 'goauld 0-3',
  'P9G-844': 'sodan 0-4',
  'P9J-333': 'ori 4-5',
  Pangar: 'ra 0',
  Praxeon: 'baal 5',
  'PX3-595': 'asgard 0-5',
  'PX9-757': 'apophis 0-1',
  Revanna: 'tokra 2',
  Sartorus: 'jaffa 4',
  Tagrea: 'heruur 0',
  Tartarus: 'anubis 2-3',
  "Tok'ra homeworld": 'tokra 6',
  'Tollan (planet)': 'tollan 0',
  Tollana: 'tollan 1',
  Volia: 'aschen 0-1',
  Vorash: 'tokra 1',
  "Yu's homeworld": 'yu 0-3',
};

/** Who held each canon world in each era (null: nobody), the worlds somebody held only. */
export const LORE_HELD: Readonly<Record<string, readonly (LoreFactionId | null)[]>> = Object.fromEntries(
  Object.entries(HELD).map(([world, text]) => {
    const eras: (LoreFactionId | null)[] = LORE_ERAS.map(() => null);
    for (const part of text.split(', ')) {
      const [, id, from, to] = /^(\w+) (\d)(?:-(\d))?$/.exec(part) ?? [];
      for (let era = Number(from); era <= Number(to ?? from); era++) eras[era] = id as LoreFactionId;
    }
    return [world, eras];
  }),
);
