// The legal page keeps what the licences of the work it uses require (credit, the licence, the changes made, the
// same licence for the adaptations) and the fan-project notice; the pages that are not the gate link to it.
import { readdirSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const source = (path: string) => readFileSync(new URL(`../src/${path}`, import.meta.url), 'utf8').replace(/\s+/g, ' ');

describe('the legal page', () => {
  const page = source('pages/LegalPage.tsx');

  it('says it is a non-commercial fan project, not affiliated with MGM or Amazon, holding no licence', () => {
    expect(page).toMatch(/non-commercial fan project/);
    expect(page).toMatch(/not affiliated with/);
    expect(page).toMatch(/Metro-Goldwyn-Mayer/);
    expect(page).toMatch(/Amazon/);
    expect(page).toMatch(/holds no licence/);
  });

  it('credits the gate drawing (CC BY-SA 3.0) and the CAP sounds (CC BY-NC-SA 4.0): authors, licence, changes', () => {
    for (const text of ['Alphathon', 'RufusLynx', 'Stefan-Xp', 'File:Stargate.svg', 'creativecommons.org/licenses/by-sa/3.0/']) expect(page).toContain(text);
    for (const text of ['Carter Addon Pack', 'RafaelDeJongh/cap', 'creativecommons.org/licenses/by-nc-sa/4.0/']) expect(page).toContain(text);
    expect(page.match(/Changes made/g)).toHaveLength(2);
    // The soundscapes are the site's own, made in the browser (lib/ambience/): nothing to credit, and said so.
    expect(page).toContain('made by the website&apos;s own code in your browser');
    expect(page.match(/shared under the same licence/g)).toHaveLength(2);
  });

  it('credits the body the 3D game\'s characters are cut from (MakeHuman, CC0; rust/forms/src/person/made/LICENCE.txt)', () => {
    for (const text of ['MakeHuman', 'static.makehumancommunity.org', 'their heads and hands']) expect(page).toContain(text);
    expect(readFileSync(new URL('../../rust/forms/src/person/made/LICENCE.txt', import.meta.url), 'utf8')).toContain('CC0');
  });

  it('credits the sources of the canon worlds (shared lore.ts): the list and its land, then the addresses', () => {
    for (const text of ['GateWorld', 'Omnipedia', 'stargate.fandom.com', 'RD Anderson', 'rdanderson.com/stargate/glyphs', 'stargate.fandom.com/fr/wiki/Adresse', 'no text']) expect(page).toContain(text);
  });

  it('credits the text font (Exo 2, SIL Open Font License 1.1), whose licence ships beside its files', () => {
    for (const text of ['Exo 2', 'Exo 2 Project Authors', 'SIL Open Font License 1.1', 'openfontlicense.org']) expect(page).toContain(text);
    const licence = readFileSync(new URL('../src/assets/fonts/Exo2-OFL.txt', import.meta.url), 'utf8');
    expect(licence).toContain('SIL Open Font License, Version 1.1');
    expect(licence).toContain('The Exo 2 Project Authors');
  });

  it('lists everything the site keeps in the browser (a new key fails here: say it in the privacy section)', () => {
    // What the code keeps in the browser: the settings' keys (lib/settings.ts) and every other storage use.
    const settings = source('lib/settings.ts');
    const keys = [...settings.matchAll(/_KEY = '([^']+)'/g)].map((m) => m[1]);
    const layout = [...(settings.match(/LAYOUT_KEYS = \{([^}]*)\}/)?.[1] ?? '').matchAll(/'([^']+)'/g)].map((m) => m[1]);
    expect([...keys, ...layout].sort()).toEqual(['addressFilters', 'ambience', 'ambienceVolume', 'bookKey', 'bookmarks', 'browserAnimations', 'character', 'characterFigure', 'chatAudio', 'chatOpen', 'dhdOpen', 'flightInertia', 'fpsCounter', 'fpsLimit', 'galaxyMapOpen', 'graphicsCard', 'headBob', 'muted', 'perfOverlay', 'planetDetailsOpen', 'sessionLog', 'starSystemOpen', 'torchKey', 'useKey', 'userListOpen', 'volume']);
    const users = (dir: string): string[] =>
      readdirSync(new URL(`../src/${dir}`, import.meta.url), { withFileTypes: true }).flatMap((e) => {
        // The local benches (never in the repo or the build) are not the site.
        if (e.isDirectory()) return e.name === 'dev' ? [] : users(`${dir}${e.name}/`);
        return /\.tsx?$/.test(e.name) && /\b(localStorage|sessionStorage|indexedDB|document\.cookie)\b/.test(source(`${dir}${e.name}`)) ? [`${dir}${e.name}`] : [];
      });
    expect(users('').sort()).toEqual(['lib/sections.ts', 'lib/sessionStore.ts', 'lib/socket.ts', 'lib/store.ts', 'tuner/CharacterTuner.tsx', 'tuner/HorizonTuner.tsx', 'tuner/SunTuner.tsx', 'tuner/camera/bindsKept.ts', 'tuner/match/CameraMatch.tsx', 'tuner/models/textures.ts', 'tuner/sound/SoundTester.tsx', 'viewer/SceneViewer.tsx']);
    for (const text of ['volume', 'whether the sound is muted', 'chat sound', 'frame rate limit', 'whether the frame rate counter, the performance log and its overlay are on, whether the browser runs the animations, whether the graphics card draws the landscape', "whether the planets&apos; ambient sound plays and its volume, whether the experimental character is on and which one you picked, how much the view goes with his head in the 3D game and how much the views from the puddle jumper lag after it, the keys that use the DHD, open the address book and turn the flashlight on there, the controls you bind there for walking and flying", 'which panels are open', 'which sections of the settings are open', "scene viewer&apos;s last view", 'which only its admins can open', 'what the pages that tune the sounds, the event horizon, the low sun, the character and the gate&apos;s textures are set to', 'the presets saved in it', 'the cameras fitted in the camera match', 'the pictures themselves are not kept', 'addresses you bookmark in the address book and what it shows', 'reloaded once', 'last five sessions']) expect(page).toContain(text);
  });

  it('says who sees the experimental character, and that nothing of him is kept (server realtime/server.ts)', () => {
    for (const text of ['Your character', 'if you turn it on (Settings &gt; Experimental): which one you picked', 'where it is in front of the gate and what it does are passed on', 'with your name, to the players on the same planet who', 'in its memory, until you turn it off, travel or leave', 'kept in that memory for {BOOTS_STAY / 60_000} minutes', 'Going through a gate', 'you clicked it or stepped into it']) expect(page).toContain(text);
  });

  it('says what the 3D game keeps in the browser, and names its libraries and their licences (rust/site/page, rust/tools/web.mjs)', () => {
    const game = (file: string) => readFileSync(new URL(`../../rust/${file}`, import.meta.url), 'utf8');
    for (const text of ['What Stargate Galaxy keeps', 'its settings', 'the last worlds', 'up to 400 MB', 'wgpu', 'winit', 'egui', 'cpal', 'Michroma', 'Chakra Petch', '/assets/tools/galaxy/licences.txt']) expect(page).toContain(text);
    expect(game('site/page/kept.js')).toContain('const MOST = 400e6;');
    expect(game('tools/web.mjs')).toContain("'licences.txt'");
    // (Its other keys would be new here.)
    expect([...game('site/page/page.js').matchAll(/'(stargate-galaxy\/[^']+)'/g)].map((m) => m[1])).toEqual(['stargate-galaxy/worlds']);
  });

  it('says what the performance log keeps, and that it is never sent (lib/sessionLog.ts)', () => {
    for (const text of ['A performance log', 'off unless you turn it on', 'never sent', 'No name, email or chat', 'Settings &gt; Display', 'graphics card', 'last five sessions']) expect(page).toContain(text);
  });

  it('says what is kept about players: the account, the one cookie, the chat in memory only', () => {
    for (const text of ['argon2id', 'sg_session', '30 days', 'never written to disk', 'CNIL']) expect(page).toContain(text);
  });

  it("gives the author's address from the server's settings, never written in this public code", () => {
    expect(page).toContain('api .contact()');
    expect(page).toContain('mailto:');
    expect(page).not.toMatch(/[\w.-]+@[\w-]+\.[a-z]{2,}/);
  });

  it('is linked from the pages that are not the gate (their frame), and from the sign-up form', () => {
    expect(source('pages/AuthPages.tsx')).toContain("navigate('/legal')");
    expect(source('pages/SignupPage.tsx')).toContain("navigate('/legal#privacy')");
    expect(source('features/GatePage.tsx')).not.toContain('/legal');
  });
});
