// A job described, not scripted (the owner, 2027-01-01: "maybe sessions should have a clearer plan of what their job is supposed to do, and structure it better to avoid doing it by feel"; "Build it"):
// a session says what is built, what is tested and what each picture must show; the script that does it is made here, always the same way, and asks for its turn.
//   node F:/devWeb/stargate-react/scripts/job.mjs <file>.job --who=<name>      in the background, from your checkout; what it makes goes to <file>/ beside it
//   ... --made                                                                 makes the script and the list, shows them, asks for nothing
// The file, a line each (docs/workflow/18-a-job-described.md):
//   for: the surf on the beach of world 3000, four minutes       (said to the owner; last how long)
//   tests: desk:rings,sea world        (as rustTests.mjs takes them; first: one that fails ends the job)
//   build: desk                        (the game, when nothing is said and there are pictures; ascended, the editor; none)
//   world: 3000
//   options: --size=1920x1080          (the game's own, or drive.mjs's: --most=900, --before=...)
//   show:                              (from here to the end, the orders of the open copy: rust/docs/recipes/driving-an-open-copy.md)
//   look surf.png "a beach" at 13      # shows "the sea" "sand"
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { pictures, vague } from './turnList.mjs';
import { tellsTime } from './turn.mjs';

const HEADS = ['for', 'tests', 'build', 'world', 'options'];

/** A job's file read: its heads, and its orders (`show`). What is wrong in it is told all at once. */
export function described(text) {
  const job = { show: '' };
  const wrong = [];
  const lines = text.split(/\r?\n/);
  for (let k = 0; k < lines.length; k++) {
    if (/^\s*(#|$)/.test(lines[k])) continue;
    const [, head, said] = /^\s*(\w+)\s*:\s*(.*?)\s*$/.exec(lines[k]) ?? [];
    if (head === 'show') {
      job.show = [said, ...lines.slice(k + 1)].join('\n').trim();
      break;
    }
    if (!HEADS.includes(head)) wrong.push(`line ${k + 1}, "${lines[k].trim().slice(0, 60)}": ${HEADS.map((h) => `${h}:`).join(', ')}, or show: with the orders under it`);
    else if (job[head] !== undefined) wrong.push(`line ${k + 1}: ${head}: is there twice`);
    else if (said) job[head] = said;
  }
  job.build ??= job.show ? 'desk' : 'none';
  if (!job.for || !tellsTime(job.for)) wrong.push('for: what it is for, in plain words for the owner, last how long it should take ("..., four minutes")');
  if (!['desk', 'ascended', 'none'].includes(job.build)) wrong.push(`build: ${job.build}? desk (the game), ascended (the editor) or none`);
  if (job.show && job.build === 'none') wrong.push('show: with build: none? the copy that is opened is always built by the job itself: desk or ascended');
  if (!job.show && !job.tests && job.build === 'none') wrong.push('nothing to do: tests:, build: or show:');
  if (job.world && !/^\d+$/.test(job.world)) wrong.push(`world: ${job.world}? its number`);
  if (/--(?:open|build|do|who|world)\b/.test(job.options ?? '')) wrong.push('options: not --open, --build, --do, --who nor --world: the job says them by itself');
  if (/[`$;|&<>\n]/.test(`${job.options ?? ''}${job.tests ?? ''}`)) wrong.push('options: and tests: are words, no shell');
  const chance = job.show && vague(job.show, `${job.world ? `--world=${job.world} ` : ''}${job.options ?? ''}${job.build === 'ascended' ? ' --build=ascended' : ''}`);
  if (chance) wrong.push(chance);
  return { job, wrong };
}

/** The shell's script that does it, each step only once the one before has passed. */
export function script(job, { rust, into, who }) {
  const out = ['set -eo pipefail', `cd "${rust}"`];
  if (job.tests) out.push(`node "${import.meta.dirname.replaceAll('\\', '/')}/rustTests.mjs" ${job.tests}`);
  const build = job.build === 'ascended' ? '--build=ascended' : '--build';
  if (job.show) out.push(`node tools/drive.mjs "${into}" ${build}${job.world ? ` --world=${job.world}` : ''} --who="${who}"${job.options ? ` ${job.options}` : ''} --do="${into}/list.txt"`);
  else if (job.build !== 'none') out.push(`cargo build --profile live -p ${job.build}`);
  return `${out.join('\n')}\n`;
}

function main([file, ...rest]) {
  const who = rest.find((a) => a.startsWith('--who='))?.slice(6);
  if (!file || file.startsWith('--') || !who) throw new Error('job.mjs <file>.job --who=<the session\'s short name> (what the file holds: the first lines of this script)');
  const { job, wrong } = described(readFileSync(file, 'utf8'));
  if (wrong.length) throw new Error(`NOT RUN, and no place taken in line: ${file}\n${wrong.join('\n')}`);
  const root = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
  const at = path.resolve(file);
  const into = at.slice(0, at.length - path.extname(at).length).replaceAll('\\', '/');
  if (into === at.replaceAll('\\', '/')) throw new Error('the job\'s file ends in .job: what it makes goes to a folder of that name without it');
  mkdirSync(into, { recursive: true });
  const text = script(job, { rust: `${root}/rust`, into, who });
  if (job.show) writeFileSync(path.join(into, 'list.txt'), `${job.show}\n`);
  writeFileSync(path.join(into, 'run.sh'), text);
  if (rest.includes('--made')) {
    console.log(`${text}\n${job.show}\n\n${pictures(job.show).length} pictures, in ${into}`);
    return;
  }
  const kind = job.show ? 'open' : job.tests ? 'tests' : 'build';
  const turn = spawn(process.execPath, [path.join(import.meta.dirname, 'turn.mjs'), `--who=${who}`, `--for=${job.for}`, `--kind=${kind}`, ...rest.filter((a) => a === '--unchecked'), '--', 'bash', `${into}/run.sh`], { stdio: 'inherit', cwd: `${root}/rust` });
  turn.on('exit', (code) => process.exit(code ?? 1));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    main(process.argv.slice(2));
  } catch (e) {
    console.error(`[job] ${e.message}`);
    process.exit(1);
  }
}
