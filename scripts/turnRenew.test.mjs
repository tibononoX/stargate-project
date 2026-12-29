// A turn that waits as its scripts change: started again by the new ones in the place it had, its command run once; a script that falls takes nothing from it.
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, utimesSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { test } from 'vitest';

const until = async (what, ms = 30_000) => {
  for (const end = Date.now() + ms; Date.now() < end; await new Promise((r) => setTimeout(r, 200))) {
    const got = what();
    if (got) return got;
  }
  throw new Error(`waited in vain: ${what}`);
};

test('a turn that waits goes on by its new scripts, in its place, and by the old ones where the new ones fall', { timeout: 100_000 }, async () => {
  const at = mkdtempSync(path.join(os.tmpdir(), 'turn-renew-'));
  const [dir, own] = [path.join(at, 'turns'), path.join(at, 'scripts')];
  [dir, own].forEach((d) => mkdirSync(d));
  readdirSync(import.meta.dirname).filter((f) => /\.(mjs|ps1)$/.test(f) && !f.includes('.test.')).forEach((f) => copyFileSync(path.join(import.meta.dirname, f), path.join(own, f)));
  const script = path.join(own, 'turn.mjs');
  const ticket = (who) => readdirSync(dir).filter((f) => f.endsWith('.ticket')).map((f) => { try { return JSON.parse(readFileSync(path.join(dir, f), 'utf8')); } catch { return {}; } }).find((t) => t.who === who);
  // (Written a while ago, as far as it can tell: it need not wait for the rest of them.)
  const writes = (text) => { writeFileSync(script, text); utimesSync(script, new Date(Date.now() - 60_000), new Date(Date.now() - 60_000)); };
  const busy = spawn(process.execPath, ['-e', 'setTimeout(() => {}, 90000)'], { stdio: 'ignore' });
  const held = path.join(dir, '1-1.ticket');
  let said = '';
  let turn;
  try {
    // (A timing runs, by no turn of its own: nobody starts beside it.)
    writeFileSync(held, JSON.stringify({ id: '1-1', who: 'busy', timing: true, pid: busy.pid, what: 'x', asked: 1, started: Date.now() }));
    const mark = path.join(at, 'ran');
    turn = spawn(process.execPath, [script, '--who=waits', '--unchecked', '--for=a trial, one minute', '--', process.execPath, '-e', `require('fs').appendFileSync(${JSON.stringify(mark)}, 'x'); process.exit(3)`], { env: { ...process.env, STARGATE_TURNS: dir, STARGATE_TICKETS: '', STARGATE_TICKET: '' } });
    for (const out of [turn.stdout, turn.stderr]) out.on('data', (d) => (said += d));
    const ended = new Promise((done) => turn.on('exit', done));
    const first = await until(() => ticket('waits'));
    const whole = readFileSync(script, 'utf8');
    writes('this is no script');
    await until(() => said.includes('did not take its place'));
    assert.deepEqual([ticket('waits').id, ticket('waits').pid], [first.id, first.pid]);
    writes(`${whole}\n// newer\n`);
    const second = await until(() => { const t = ticket('waits'); return t && t.pid !== first.pid && t; });
    assert.deepEqual([second.id, second.asked], [first.id, first.asked]);
    assert.ok(!existsSync(mark), 'it still waits');
    rmSync(held);
    assert.equal(await ended, 3);
    assert.equal(readFileSync(mark, 'utf8'), 'x', 'run once');
    assert.equal(ticket('waits'), undefined);
  } catch (e) {
    e.message += `\n${said}`;
    throw e;
  } finally {
    busy.kill();
    turn?.kill();
    rmSync(at, { recursive: true, force: true, maxRetries: 5 });
  }
});
