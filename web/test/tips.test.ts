// The "?" descriptions stay true (the owner's rule, 2026-12-06: "make sure those ? descs get updated whenever a change is
// made"). A setting added, renamed or taken away fails here: read the "?" of its section again, put it right, then the list.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { TWEAKS } from '../src/lib/weatherTweaks.ts';
import { SECTIONS } from '../src/features/world/WeatherEditor.tsx';

const DECK = 'Height, Cover, Cell size, Stretched along the wind, Lumps where whole, Soft edges, Dark base, Opacity';
/** What each section of the weather editor sets, as its "?" was last read. */
const WEATHER: Record<string, string> = {
  'The weather': 'Cloud cover, Rain, Snow, Sleet, Hail, Fog, Blown dust, Falling ash, Wind, Darkness, Lightning, How strong its weather is, Temperature',
  'Cloud layers': 'High (cirrus, veils), Middle (altocumulus, altostratus), Low (stratocumulus, stratus), Rising (cumulus to storms)',
  'Heaped clouds': 'Cloud base, How many form, Spacing (one a cell), Tallest, over its base, Tropopause, Anvils, Dark bases, Rain from the deepest, Gone before it lands (virga)',
  'Low deck': `${DECK}, Ragged base (scud)`,
  'Middle deck': `${DECK}, Pouches (mammatus, under a storm’s anvil)`,
  'High deck': `${DECK}, Halo round the sun, Amber haze (a Titan’s)`,
  Lenses: 'How many, Height, Spacing, Thickness, Iridescent',
  'Among the mountains': 'Cloud along the mountains, Caps on the summits, The overcast over the summits, Fog in the valleys, Showers far off, Of them, snow, Cloud shadows, Of the land, in shadow',
  'On the ground': 'Snow lying, Hail lying, Ice on the puddles',
};

/** The settings window's and the panels' options, in their files' order, as their "?" were last read. */
const OPTIONS: Record<string, string[]> = {
  'features/SettingsPanel.tsx': ['Frame rate limit', 'Let the browser run the animations', 'Draw the landscape with the graphics card', 'Show the frame rate counter', 'Master volume', 'Chat notification sound', "The planets' ambient sound", 'Ambient sound volume', 'A character to walk about in front of the gate', 'Your character'],
  'features/SessionLogPanel.tsx': ['Record a performance log', 'Show a performance overlay'],
};

describe('the "?" descriptions', () => {
  it("say what each section of the weather editor sets (one changed? read its note again)", () => {
    const now = Object.fromEntries(SECTIONS.map((s) => [s.title, TWEAKS.filter((d) => s.groups.includes(d.group)).map((d) => d.label).join(', ')]));
    expect(now).toEqual(WEATHER);
    for (const s of SECTIONS) expect(s.note.length, s.title).toBeGreaterThan(20);
  });

  it("say what each option of the settings window does (one added or renamed? write or read its description)", () => {
    for (const [file, options] of Object.entries(OPTIONS)) {
      const source = readFileSync(new URL(`../src/${file}`, import.meta.url), 'utf8').replace(/&apos;/g, "'");
      const rows = [...source.matchAll(/className="settingsRow">\s*<span>\s*([^<{]+?)\s*[<{]/g)].map((m) => m[1]);
      expect(rows, file).toEqual(options);
      for (const label of [...source.matchAll(/<HelpTip label="([^"]+)"/g)].map((m) => m[1])) expect(options, file).toContain(label);
    }
  });
});
