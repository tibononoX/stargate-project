// A file told in short, or one piece of it whole, so that the code is not read by hundreds of lines to find one's way (docs/workflow/12-reading-less.md, R1;
// the owner, 2026-12-25: "Yes, build them"). Made from the code each time, nothing kept.
//   node scripts/piece.mjs <file>...            each function, type, constant and impl: its line, its signature, the first sentence of its comment
//   node scripts/piece.mjs --of=<name>... [<file>...]   that piece whole with its comment, and a line for each place that uses it; a name may say
//                                               whose it is (Flown::frame); files after it: only what they hold
//   --most=<characters>                         several files told in so many at most, the first ones best (workflowHook.mjs, after a summing up)
// It reads .rs, .wgsl, .ts, .tsx, .mjs, .js, and the headings of a .md.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, statSync } from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';

/** The files it knows how to read. */
export const CODE = /\.(rs|wgsl|tsx?|mjs|js)$/i;

/** Each line's code with its comments, texts and brackets' insides told apart: `at` how deep in brackets it begins, `in` whether it begins inside a text or a
 *  comment, `code` what is left without comments and with its texts emptied. */
export function scan(src, kind) {
  const rust = kind === 'rs';
  const script = !rust && kind !== 'wgsl';
  const lines = [];
  // (What a `${` in a text goes back to, by the depth it was opened at.)
  const back = [];
  let line = { at: 0, in: false, code: '' };
  let depth = 0;
  let state = '';
  let nested = 0;
  let hashes = '';
  const next = () => {
    lines.push(line);
    line = { at: depth, in: state !== '', code: '' };
  };
  for (let i = 0; i < src.length; i++) {
    const c = src[i];
    const d = src[i + 1];
    if (c === '\n') {
      // (A text between plain quotes ends with its line: an apostrophe among a page's words opens none for long.)
      if (state === '//' || (script && /^['"]$/.test(state) && src[i - 1] !== '\\')) state = '';
      // (What stands at the margin is at the top, whatever was misread above it.)
      if (script && !state && /^(export|import|function|class|const|let|interface|type)\b/.test(src.slice(i + 1, i + 12))) [depth, back.length] = [0, 0];
      next();
    } else if (state === '//') continue;
    else if (state === '/*') {
      if (c === '*' && d === '/') {
        i++;
        if (--nested === 0) state = '';
      } else if (c === '/' && d === '*' && rust) {
        nested++;
        i++;
      }
    } else if (state === 'raw') {
      if (c === '"' && src.startsWith(hashes, i + 1)) {
        i += hashes.length;
        state = '';
        line.code += '"';
      }
    } else if (state) {
      if (c === '\\') {
        // (An escaped end of line is still one.)
        if (d !== '\n') i++;
      } else if (state === '`' && c === '$' && d === '{') {
        back.push(depth++);
        state = '';
        i++;
      } else if (c === state) {
        state = '';
        line.code += c;
      }
    } else if (c === '/' && d === '/') state = '//';
    else if (c === '/' && d === '*') {
      state = '/*';
      nested = 1;
      i++;
    } else if (rust && c === 'r' && !/\w/.test(src[i - 1] ?? '') && /^r#*"/.test(src.slice(i, i + 12))) {
      hashes = src.slice(i + 1).match(/^#*/)[0];
      i += hashes.length + 1;
      state = 'raw';
      line.code += '"';
    } else if (rust && c === "'") {
      // (A letter in quotes, not a lifetime.)
      const letter = src.slice(i, i + 12).match(/^'(\\(u\{[0-9a-fA-F]+\}|x..|.)|[^\\'])'/u);
      if (letter) i += letter[0].length - 1;
      line.code += "'";
    } else if (c === '"' || (script && (c === '`' || (c === "'" && !/\w/.test(src[i - 1] ?? ''))))) {
      state = c;
      line.code += c;
    } else if (script && c === '/' && d !== '>' && src[i - 1] !== '<' && /(^|[(,=:[&|?{};+\-*%~^<>]|(^|[^\w\])])!|\b(return|typeof|case|of|in))$/.test(line.code.trimEnd())) {
      // (What a pattern holds is no code: a quote in it opens nothing.)
      let set = false;
      for (i++; i < src.length && src[i] !== '\n' && (set || src[i] !== '/'); i++) {
        if (src[i] === '\\') i++;
        else if (src[i] === '[') set = true;
        else if (src[i] === ']') set = false;
      }
      line.code += '/ /';
      if (src[i] === '\n') i--;
    } else {
      if ('{(['.includes(c)) depth++;
      else if ('})]'.includes(c)) {
        depth = Math.max(0, depth - 1);
        if (c === '}' && back.at(-1) === depth) {
          back.pop();
          state = '`';
          continue;
        }
      }
      line.code += c;
    }
  }
  next();
  return lines;
}

const RUST = /^(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:const\s+|async\s+|unsafe\s+|extern\s+(?:"[^"]*"\s+)?)*(fn|struct|enum|union|trait|type|static|const|mod|macro_rules!|impl)\b\s*(?:mut\s+)?([A-Za-z_]\w*)?/;
const WGSL = /^(?:@\w+(?:\([^)]*\))?\s*)*(fn|struct|alias|const|override|var)\b(?:<[^>]*>)?\s*([A-Za-z_]\w*)/;
const SCRIPT = /^(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(function\*?|class|interface|type|enum|const|let|var|namespace)\s+([A-Za-z_$][\w$]*)/;
const METHOD = /^(?:(?:public|private|protected|static|readonly|override|async|get|set)\s+)*\*?\s*(#?[A-Za-z_$][\w$]*)\s*(?:<[^>]*>)?\(/;
const HOLDS = /^(impl|trait|mod|class|namespace)$/;
const ENDS_AT_BRACE = /^(fn|struct|enum|union|trait|mod|macro_rules!|impl|function\*?|class|interface|namespace|method)$/;

/** The pieces of a file, in its order: `{ name, kind, of, from, line, to, sign, says, test }`: whose it is, the lines of its comment's beginning, its own, its
 *  end (all counted from one), its signature on one line and its comment's first sentence. */
export function pieces(src, kind) {
  const text = src.replace(/\r/g, '').split('\n');
  if (kind === 'md') return headings(text);
  const lines = scan(text.join('\n'), kind);
  const out = [];
  const open = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i].in) continue;
    while (open.length && (i >= open.at(-1).to || lines[i].at <= open.at(-1).at)) open.pop();
    const holder = open.at(-1);
    if (lines[i].at !== (holder ? holder.at + 1 : 0)) continue;
    const code = lines[i].code.trim();
    const m = code.match(kind === 'rs' ? RUST : kind === 'wgsl' ? WGSL : SCRIPT) ?? (holder?.kind === 'class' && !/^(if|for|while|switch|return|super)\b/.test(code) && code.match(METHOD)?.toSpliced(1, 0, 'method'));
    if (!m) continue;
    let to = i;
    const byBrace = ENDS_AT_BRACE.test(m[1]);
    for (; to < lines.length - 1; to++) {
      const end = lines[to].code.trimEnd();
      if (lines[to + 1].at <= lines[i].at && !lines[to + 1].in && (/;$/.test(end) || (byBrace && /\}[)\]]*$/.test(end)))) break;
    }
    const { from, says, test } = above(text, i);
    const of = holder && holder.kind !== 'mod' ? holder.name : undefined;
    const name = m[1] === 'impl' ? implOf(code) : (m[2] ?? '');
    const piece = { name, kind: m[1], of, from: from + 1, line: i + 1, to: to + 1, sign: signature(text, lines, i, to), says, test: test || holder?.test === true };
    out.push(piece);
    if (HOLDS.test(m[1])) open.push({ at: lines[i].at, to: to + 1, kind: m[1], name, test: piece.test });
  }
  return out;
}

/** Whose an impl is: `impl<T> Drives for App<T>` is App's. */
function implOf(code) {
  const plain = code.replace(/^.*?\bimpl\b\s*(<(?:[^<>]|<[^<>]*>)*>)?\s*/, '').replace(/\s*(\bwhere\b.*|\{.*)$/, '');
  return (plain.split(/\sfor\s/).at(-1).match(/(\w+)(<|$|\s)/)?.[1]) ?? plain;
}

/** From where what is said of a line begins, its first sentence, and whether it is there for the tests alone. */
function above(text, i) {
  let from = i;
  let test = false;
  while (from > 0 && /^\s*(\/\/|\/?\*|#!?\[|@\w+)/.test(text[from - 1]) && !/^\s*\/\/!/.test(text[from - 1])) {
    from--;
    test ||= /#\[(cfg\(test\)|test\b)/.test(text[from]);
  }
  const said = text.slice(from, i).filter((l) => /^\s*(\/\/|\/?\*)/.test(l)).map((l) => l.replace(/^\s*(\/{2,}|\/?\*+\/?)\s?|\s*\*+\/\s*$/g, '').trim()).filter(Boolean).join(' ');
  return { from, test, says: first(said) };
}

/** Its first sentence, never cut inside brackets. */
function first(said) {
  for (const m of said.matchAll(/[.:;](?=\s|$)/g)) {
    const upTo = said.slice(0, m.index);
    if (upTo.split('(').length === upTo.split(')').length) return upTo;
  }
  return said;
}
const cut = (s, most) => (s.length > most ? `${s.slice(0, most - 3).trimEnd()}...` : s);

/** What stands before a piece's body, on one line. */
function signature(text, lines, i, to) {
  let said = '';
  for (let k = i; k <= to && k < i + 14 && (k === i || !lines[k].in); k++) {
    // (The words of the line itself where nothing in it is a text or a comment, so that a constant shows its value.)
    const plain = lines[k].code.trim();
    said += ` ${text[k].includes('//') || text[k].includes('/*') ? plain : text[k].trim()}`;
    // (A brace among what it is given is not its body's.)
    if (/;$/.test(plain) || (/\{$/.test(plain) && lines[k + 1]?.at <= lines[i].at + 1) || said.length > 260) break;
  }
  return said.trim().replace(/\s+/g, ' ').replace(/\s*(\{|;)$/, '').replace(/\{( .*)?\}$/, '').replace(/\( /g, '(').replace(/,? \)/g, ')').trim();
}

function headings(text) {
  let fence = false;
  const out = [];
  text.forEach((l, i) => {
    if (/^\s*(```|~~~)/.test(l)) fence = !fence;
    const m = !fence && l.match(/^(#{1,6})\s+(.*)/);
    if (m) out.push({ name: m[2], kind: 'heading', from: i + 1, line: i + 1, to: text.length, sign: l.trim(), says: '', test: false });
  });
  out.forEach((h, k) => {
    const deep = h.sign.match(/^#+/)[0].length;
    h.to = (out.slice(k + 1).find((o) => o.sign.match(/^#+/)[0].length <= deep)?.line ?? text.length + 1) - 1;
  });
  return out;
}

const kindOf = (file) => path.extname(file).slice(1).toLowerCase();

/** A file in short: a line a piece. `short`: without what is said of each. */
export function outline(src, kind, short = false) {
  const all = pieces(src, kind);
  // (A source's own tests are told by their number; a file of tests, by their names.)
  const tested = all.some((p) => !p.test);
  const out = [];
  let tests = 0;
  for (const p of all) {
    if (p.test && tested) {
      if (/^(fn|function)$/.test(p.kind)) tests++;
      continue;
    }
    const line = `${String(p.line).padStart(4)} ${p.of ? '  ' : ''}${cut(p.sign, 170)}`;
    out.push(short || !p.says ? line : `${line}  // ${cut(p.says, 130)}`);
  }
  if (tests) out.push(`     and ${tests} function${tests > 1 ? 's' : ''} of its tests`);
  const head = kind !== 'md' && !short ? src.replace(/\r/g, '').match(/^(?:\/\/(?!\/)!? ?.*\n)+/)?.[0].replace(/^\/\/!? ?/gm, '').replace(/\n/g, ' ') : undefined;
  return [...(head ? [`     // ${cut(first(head), 200)}`] : []), ...out].join('\n');
}

const titled = (file, src) => `${file} (${src.replace(/\n$/, '').split('\n').length} lines)`;

/** Files in short, one after the other, in `most` characters: each whole, else without its comments, else its beginning; what has no room left, its name. */
export function told(files, most = Infinity) {
  const each = Math.max(most * 0.45, 600);
  let left = most;
  const out = [];
  for (const { file, src } of files) {
    const title = titled(file, src);
    const room = Math.min(each, left) - title.length - 2;
    const kind = kindOf(file);
    let body = room > 200 ? outline(src, kind) : '';
    if (body.length > room && room > 200) body = outline(src, kind, true);
    if (body.length > room && room > 200) {
      const lines = body.split('\n');
      const more = 40;
      let n = 0;
      for (let size = more; n < lines.length && size + lines[n].length + 1 <= room; n++) size += lines[n].length + 1;
      body = [...lines.slice(0, n), `     ... and ${lines.length - n} more`].join('\n');
    }
    const said = body ? `${title}\n${body}` : title;
    if (said.length + 2 > left) break;
    out.push(said);
    left -= said.length + 2;
  }
  return out.join('\n\n');
}

/** A piece by its name, whole, with where it is used; `git`: asked from the repository's folder. */
export function found(name, files, read, git) {
  const [, whose, own] = name.match(/^(?:(.*?)(?:::|\.))?([\w$#]+)$/) ?? [];
  if (!own) return `${name}: not a name`;
  const hits = git(own).split('\n').filter(Boolean).map((l) => l.match(/^([^\0]*)\0(\d+)\0(.*)$/)).filter(Boolean).map(([, file, line, text]) => ({ file, line: Number(line), text }));
  const inOnes = (f) => !files.length || files.includes(f);
  const defs = [];
  for (const file of new Set(hits.filter((h) => inOnes(h.file)).map((h) => h.file)))
    for (const p of pieces(read(file), kindOf(file))) if (p.name === own && !/^(impl|mod)$/.test(p.kind) && (!whose || p.of === whose.split('::').at(-1))) defs.push({ file, p });
  if (!defs.length) return `${name}: no piece of that name${files.length ? ' there' : ''}; ${hits.length} lines hold it`;
  const out = [];
  if (defs.length > 3) out.push(`${name}: ${defs.length} of that name; say whose (Type::${own}) or in which file:`, ...defs.slice(0, 40).map(({ file, p }) => `${file}:${p.line} ${p.of ? `${p.of}: ` : ''}${cut(p.sign, 150)}`));
  else
    for (const { file, p } of defs) {
      const text = read(file).replace(/\r/g, '').split('\n');
      out.push(`${file}:${p.line}${p.of ? `, of ${p.of}` : ''}`, ...text.slice(p.from - 1, p.to).map((l, k) => `${String(p.from + k).padStart(4)} ${l}`), '');
    }
  if (defs.length > 3) return out.join('\n');
  // (A name others may have too: what one's own is asked for by, in its own language, the nearest files first.)
  const script = (f) => !/\.(rs|wgsl)$/.test(f);
  const asked = defs.every(({ p }) => p.of) ? new RegExp(`(\\.|::|#)${own.replaceAll('$', '\\$')}\\b`) : defs.every(({ p }) => /^(fn|function)$/.test(p.kind)) ? new RegExp(`(^|[^.\\w])${own.replaceAll('$', '\\$')}\\b`) : undefined;
  const near = (f) => Math.max(...defs.map(({ file }) => {
    const [a, b] = [file.split('/'), f.split('/')];
    const n = a.findIndex((x, i) => x !== b[i]);
    return n < 0 ? a.length : n;
  }));
  const uses = hits
    .filter((h) => !defs.some(({ file, p }) => h.file === file && h.line >= p.from && h.line <= p.to) && !/^\s*(\/\/|\*)/.test(h.text))
    .filter((h) => defs.some(({ file }) => script(file) === script(h.file)) && (!asked || asked.test(h.text)))
    .map((h) => ({ ...h, near: near(h.file) }))
    .sort((a, b) => b.near - a.near);
  const most = 30;
  out.push(`${uses.length} line${uses.length === 1 ? '' : 's'} more with that name:`, ...uses.slice(0, most).map((u) => `${u.file}:${u.line} ${cut(u.text.trim(), 150)}`));
  if (uses.length > most) {
    const by = new Map();
    for (const u of uses.slice(most)) by.set(u.file, (by.get(u.file) ?? 0) + 1);
    out.push(`and in ${cut([...by].map(([f, n]) => `${f} (${n})`).join(', '), 600)}`);
  }
  return out.join('\n');
}

function main(args) {
  const value = (k) => args.filter((a) => a.startsWith(`--${k}=`)).map((a) => a.slice(k.length + 3)).filter(Boolean);
  const files = args.filter((a) => !a.startsWith('--')).map((f) => f.replaceAll('\\', '/'));
  const names = value('of').flatMap((n) => n.split(','));
  if (!files.length && !names.length) return console.log('piece.mjs <file>...: each in short; --of=<name>...: that piece whole, and where it is used');
  const wrong = files.filter((f) => !existsSync(f) || !statSync(f).isFile() || !(CODE.test(f) || /\.md$/i.test(f)));
  for (const f of wrong) console.log(`${f}: ${existsSync(f) ? 'not a file it reads' : 'not there'}`);
  if (wrong.length) process.exitCode = 1;
  const good = files.filter((f) => !wrong.includes(f));
  if (!names.length) return console.log(told(good.map((file) => ({ file, src: readFileSync(file, 'utf8') })), Number(value('most')[0]) || Infinity));
  if (files.length && !good.length) return undefined;
  const root = execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
  const git = (name) => {
    try {
      return execFileSync('git', ['-C', root, 'grep', '--untracked', '-I', '-n', '-z', '-w', '-F', '-e', name, '--', '*.rs', '*.wgsl', '*.ts', '*.tsx', '*.mjs', '*.js', ':!legacy', ':!docs'], { encoding: 'utf8', maxBuffer: 1 << 28 });
    } catch (e) {
      if (e.status === 1) return '';
      throw e;
    }
  };
  const inside = good.map((f) => path.relative(root, path.resolve(f)).replaceAll('\\', '/'));
  console.log(names.map((n) => found(n, inside, (f) => readFileSync(path.join(root, f), 'utf8'), git)).join('\n\n'));
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) main(process.argv.slice(2));
