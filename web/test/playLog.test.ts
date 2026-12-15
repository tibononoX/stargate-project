// Play in 3D's log (src/tuner/camera/debugLog.ts, web/playLog.ts; the owner, 2026-12-15: "In debug mode, the game should write logs and errors to a file you
// can check afterwards when there's issue"): only while the debug panel is on, its errors and what the game notes of itself, written by the dev server.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { DebugLog, LOG_MOST, SEND_EVERY, SEND_MOST, pageName, plain, type Entry } from '../src/tuner/camera/debugLog.ts';
import { PAGE_NAME, linesOf, staleIn, KEPT_FOR } from '../playLog.ts';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');

/** A log on a window and a console of its own, a clock moved by hand; what it sent. */
function made() {
  const target = new EventTarget();
  const said: string[] = [];
  const console = { error: (...a: unknown[]) => void said.push(`error ${a.join(' ')}`), warn: (...a: unknown[]) => void said.push(`warn ${a.join(' ')}`) };
  const [error, warn] = [console.error, console.warn];
  const sent: { entries: Entry[]; leaving: boolean }[] = [];
  let t = 0;
  const log = new DebugLog({ target, console, clock: () => t, send: (body, leaving) => void sent.push({ entries: JSON.parse(body) as Entry[], leaving }) });
  const kinds = () => sent.flatMap((s) => s.entries.map((e) => e.kind));
  return { log, target, console, said, sent, kinds, original: { error, warn }, go: (ms: number) => void (t += ms) };
}
const errorEvent = (error: unknown) => Object.assign(new Event('error'), { error, message: String(error), filename: 'page.ts', lineno: 3, colno: 7 });

describe("Play in 3D's log, in the page (debugLog.ts)", () => {
  it('hears nothing while the debug panel is off: no listeners, the console as it is, nothing noted', () => {
    const { log, target, console, original, sent } = made();
    log.note('state', { x: 1 });
    target.dispatchEvent(errorEvent(new Error('boom')));
    expect(console.error).toBe(original.error);
    log.beat(10_000);
    expect(sent).toEqual([]);
  });

  it('notes the window\'s errors, its promises\' and the console\'s while on, an error sent at once, each once however many ways it comes', () => {
    const { log, target, console, said, sent, kinds } = made();
    log.set(true);
    const boom = new Error('boom');
    log.error('react, uncaught', boom, 'in <Hud>');
    target.dispatchEvent(errorEvent(boom));
    expect(sent).toHaveLength(1);
    expect(kinds()).toEqual(['log', 'react, uncaught']);
    const noted = sent[0]!.entries[1]!.data as { error: { message: string; stack: string }; where: string };
    expect(noted.error.message).toBe('boom');
    expect(noted.error.stack).toContain('boom');
    expect(noted.where).toBe('in <Hud>');
    target.dispatchEvent(Object.assign(new Event('unhandledrejection'), { reason: new Error('lost') }));
    console.warn('slow', 3);
    // (The console still says it.)
    expect(said).toEqual(['warn slow 3']);
    log.flush(false);
    expect(kinds()).toEqual(['log', 'react, uncaught', 'unhandled rejection', 'console.warn']);
  });

  it('sends what it holds every so often from the beat, and all of it as it is turned off, the console then as it was', () => {
    const { log, console, original, sent, kinds, go } = made();
    log.set(true);
    log.note('state', { at: [1, 2, 3] });
    go(SEND_EVERY / 2);
    log.beat(SEND_EVERY / 2);
    expect(sent).toHaveLength(1);
    log.note('state', { at: [1, 2, 4] });
    log.beat(SEND_EVERY);
    expect(sent).toHaveLength(1);
    log.beat(SEND_EVERY * 2);
    expect(sent).toHaveLength(2);
    log.note('state', { at: [1, 2, 5] });
    log.set(false);
    expect(kinds()).toEqual(['log', 'state', 'state', 'state', 'log']);
    expect(console.error).toBe(original.error);
    expect(console.warn).toBe(original.warn);
  });

  it('keeps no more than its most unsent, saying how many went; sends in batches a page going can carry', () => {
    const { log, sent } = made();
    log.set(true);
    for (let i = 0; i < LOG_MOST + 500; i++) log.note('state', { i, eye: [i, i * 2, i * 3], words: 'x'.repeat(40) });
    log.flush(true);
    const entries = sent.flatMap((s) => s.entries);
    expect(entries[0]).toMatchObject({ kind: 'log', data: { dropped: 501 } });
    expect(entries.filter((e) => e.kind === 'state')).toHaveLength(LOG_MOST);
    expect(sent.length).toBeGreaterThan(1);
    expect(sent.every((s) => s.leaving && JSON.stringify(s.entries).length <= SEND_MOST + 2)).toBe(true);
  });

  it('writes numbers that are none as what they are, errors with their stacks, nothing too deep or too long', () => {
    expect(plain({ at: [1, NaN, Infinity, -Infinity] })).toEqual({ at: [1, 'NaN', 'Infinity', '-Infinity'] });
    expect(plain(1 / 3)).toBe(0.3333);
    expect(plain(new Float32Array([1, 2]))).toEqual([1, 2]);
    expect((plain(new TypeError('no')) as { name: string }).name).toBe('TypeError');
    expect(plain({ a: { b: { c: { d: { e: 1 } } } } })).toEqual({ a: { b: { c: { d: '…' } } } });
    expect((plain('y'.repeat(3000)) as string).length).toBe(2001);
  });
});

describe("Play in 3D's log, on the dev server (web/playLog.ts)", () => {
  it("names a page's file by when it began, nothing a path could hide in", () => {
    expect(pageName(new Date('2026-12-15T01:02:03.456Z'), 'ab12')).toBe('2026-12-15T01-02-03-ab12');
    expect(PAGE_NAME.test(pageName(new Date(), 'zz99'))).toBe(true);
    for (const bad of ['../x', '2026-12-15T01-02-03-ab12/../../a', '2026-12-15T01-02-03-AB12', '']) expect(PAGE_NAME.test(bad)).toBe(false);
  });

  it('writes a list of things noted, a line each, and nothing else', () => {
    expect(linesOf('[{"t":1,"kind":"state","data":{"x":1}},{"t":2,"kind":"phase","data":null}]')).toEqual(['{"t":1,"kind":"state","data":{"x":1}}', '{"t":2,"kind":"phase","data":null}']);
    expect(linesOf('{"t":1,"kind":"state"}')).toBeNull();
    expect(linesOf('[{"t":1}]')).toBeNull();
    expect(linesOf('[1,2]')).toBeNull();
  });

  it('sweeps its own files over a week old, never another', () => {
    const ages: Record<string, number> = { '2026-12-01T00-00-00-aaaa.log': KEPT_FOR + 1, '2026-12-14T00-00-00-bbbb.log': 1000, 'notes.log': KEPT_FOR * 2, '2026-12-01T00-00-00-cccc.txt': KEPT_FOR * 2 };
    expect(staleIn(Object.keys(ages), (n) => ages[n]!)).toEqual(['2026-12-01T00-00-00-aaaa.log']);
  });

  it("keeps its notes of the flight to what tells: the character's own motion, not its model; the frame rate", () => {
    const page = read('../src/tuner/camera/CameraTrial.tsx');
    expect(page).toContain('            him: real.m,\n            fps: beats.length,\n');
  });

  it('is on with the debug panel, React\'s errors in it, its files written by the dev server alone and kept out of the repository', () => {
    const page = read('../src/tuner/camera/CameraTrial.tsx');
    expect(page).toContain('      r.timing(kept.debug);\n');
    expect(page).toContain('      playLog?.set(kept.debug);\n');
    expect(page).toContain("playLog.note(wrong && !logged.wrong ? 'not a number' : phase !== logged.phase ? 'phase' : 'state', {");
    // (The system's worlds as they are made, held and let go of, and the ship going over to one: heldWorlds.ts, goOver.)
    expect(page).toContain('new HeldWorlds(r, GATE_INDEX, nameOf, (what, about) => playLog?.note(what, about));');
    expect(read('../src/tuner/camera/heldWorlds.ts')).toContain("this.note('approach', { to: id, near, heading, asked });");
    expect(page).toContain("playLog?.note('over', { to: id, name: WORLD_NAME, left: own.name, ms: performance.now() - from });");
    const main = read('../src/tuner/cameraMain.tsx');
    expect(main).toContain("playLog?.error('react, uncaught', error, info.componentStack);");
    // (Sent only from the dev server's pages; the site has no such address.)
    expect(read('../src/tuner/camera/debugLog.ts')).toContain("typeof window === 'undefined' || !import.meta.env.DEV");
    expect(read('../vite.config.ts')).toContain('saveDefaults(), playLog(),');
    const plugin = read('../playLog.ts');
    expect(plugin).toContain("apply: 'serve',");
    expect(plugin).toContain("!isOurs(req.headers.origin, req.headers.host)) return answer(403, 'no');");
    expect(read('../../.gitignore')).toMatch(/^logs\/$/m);
  });
});
