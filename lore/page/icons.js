// The drawings of the lore's page, lines in a square 24 wide; the game has them too (lore/game.js).
/** One drawing for each volume, by its file's name; and for the page's own buttons. */
export const ICONS = {
  'ancients-and-ori': 'M12 8.5a3.5 3.5 0 1 0 .01 0M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2',
  goauld: 'M12 4L2.5 20h19zM12 4v16M7.3 12h9.4',
  'jaffa-tokra-unas': 'M12 22V9M12 9c-3-2-3-5 0-7.5C15 4 15 7 12 9M9.5 20h5M10 14h4',
  'other-peoples': 'M12 3c-5 0-7.5 3.5-7 7.5S9 21 12 21s6.5-6.5 7-10.5S17 3 12 3M8 10.5l2.8 2.5M16 10.5L13.2 13',
  earth: 'M12 3a9 9 0 1 0 .01 0M3 12h18M12 3c-5 5-5 13 0 18M12 3c5 5 5 13 0 18',
  'human-worlds': 'M3 20v-8l5-4 5 4v8zM13 20v-5l4-3.5 4 3.5v5zM8 20v-4',
  pegasus: 'M12 2v20M3.3 7l17.4 10M20.7 7L3.3 17M12 8.5l3 1.8v3.4l-3 1.8-3-1.8v-3.4z',
  destiny: 'M12 2L4 19l8-4 8 4zM12 2v13',
  devices: 'M12 2.5l8 4.7v9.6l-8 4.7-8-4.7V7.2zM12 8.5a3.5 3.5 0 1 0 .01 0',
  'ships-and-weapons': 'M13.5 2L5 13.5h6L9.5 22 19 9.5h-6.5z',
  'words-and-customs': 'M4 4h16v12h-9l-5 4.5V16H4zM8 8.5h8M8 12h5',
  'the-gate': 'M12 2.5a9.5 9.5 0 1 0 .01 0M12 6a6 6 0 1 0 .01 0M10.5 2l1.5 3 1.5-3M3 8.5L6 9.5M21 8.5l-3 1M6 19.5l1.8-2.6M18 19.5l-1.8-2.6',
  episodes: 'M3 5h18v14H3zM10 9v6l5-3z',
  'what-is-not-sure': 'M12 3a9 9 0 1 0 .01 0M9.3 9.5c.3-3.5 5.7-3.3 5.4 0-.2 2-2.7 2-2.7 4.2M12 16.8v.2',
  worlds: 'M12 6.5a5.5 5.5 0 1 0 .01 0M7 14.5c-4 2.5-5.5 4.5-4.5 5.3 2.5 1.7 20-9.5 19-13.3-.6-1.5-3.5-.5-6 .7',
  // (Of a volume with none of its own yet: an open book.)
  volume: 'M12 6.5C9.5 4.5 6 4 3 4.5v14c3-.5 6.5 0 9 2 2.5-2 6-2.5 9-2v-14c-3-.5-6.5 0-9 2zM12 6.5v14',
  time: 'M7 2v20M7 7c0 4 9 2 9 7v8M7 5.5v.01M16 15.5v.01M7 17.5v.01',
  all: 'M8 6h13M8 12h13M8 18h13M3.5 6v.01M3.5 12v.01M3.5 18v.01',
  before: 'M15 5l-7 7 7 7',
  after: 'M9 5l7 7-7 7',
  net: 'M6 3.5a2.5 2.5 0 1 0 .01 0M18.5 5.5a2.5 2.5 0 1 0 .01 0M11.5 15.5a2.5 2.5 0 1 0 .01 0M8.5 6.4l7.5 1.2M7 8.3l3.5 7.4M17.4 10.2l-4.4 6',
  nearer: 'M12 5v14M5 12h14',
  farther: 'M5 12h14',
  whole: 'M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5',
  back: 'M20 12H4M11 5l-7 7 7 7',
};
export const drawingOf = (key) => ICONS[key.startsWith('episodes') ? 'episodes' : key] ?? ICONS.volume;
