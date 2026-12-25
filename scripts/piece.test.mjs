import { execFileSync, spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { afterAll, expect, test, vi } from 'vitest';
import { found, outline, pieces, scan, told } from './piece.mjs';

vi.setConfig({ testTimeout: 60_000 });

const RUST = `//! The moss of a world. More of it.
use a::b;

/// How deep it is, m (as measured: by eye). Not more.
pub const DEEP: f64 = 0.04;
const SHADER: &str = "
fn not_a_piece() {
";
/// A bank of it.
#[derive(Clone)]
pub struct Bank<'a> {
    pub name: &'a str,
}
impl<'a> Grows for Bank<'a> {
    // What a day adds.
    fn grow(&mut self, days: f64) -> f64 {
        const RATE: f64 = 0.1;
        let open = '{';
        let raw = r#"a " } b"#;
        days * RATE
    }
    fn long(
        &self,
        at: [f64; 3],
    ) -> bool
    where
        Self: Sized,
    {
        true
    }
}
pub(crate) fn banks() -> usize { 3 }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_bank_grows() {}
    #[test]
    fn and_stops() {}
}
`;

test('a Rust file in short: its pieces by line, whose they are, what they are for', () => {
  expect(outline(RUST, 'rs').split('\n')).toEqual([
    '     // The moss of a world',
    '   5 pub const DEEP: f64 = 0.04  // How deep it is, m (as measured: by eye)',
    '   6 const SHADER: &str = "',
    "  11 pub struct Bank<'a>  // A bank of it",
    "  14 impl<'a> Grows for Bank<'a>",
    '  16   fn grow(&mut self, days: f64) -> f64  // What a day adds',
    '  22   fn long(&self, at: [f64; 3]) -> bool where Self: Sized,',
    '  32 pub(crate) fn banks() -> usize',
    '     and 2 functions of its tests',
  ]);
});

test('a piece goes from its comment to its end', () => {
  const by = Object.fromEntries(pieces(RUST, 'rs').map((p) => [p.name, p]));
  expect(by.SHADER).toMatchObject({ from: 6, to: 8 });
  expect(by.grow).toMatchObject({ of: 'Bank', from: 15, line: 16, to: 21 });
  expect(by.long).toMatchObject({ line: 22, to: 30 });
  expect(by.banks).toMatchObject({ line: 32, to: 32 });
});

test('a file of tests is told by their names', () => {
  expect(outline('#[test]\nfn it_rains() {\n}\n', 'rs')).toBe('   2 fn it_rains()');
});

test('scripts, pages and shaders', () => {
  const script = `/** Turns it. */
export function turned({
  a,
}, b = /["'{]/) {
  const inner = \`x \${a ? \`{\${b}\` : '}'} y\`;
  return a[0]! / b / 2;
}
export const View = () => <p title="a">Don't {turned(1)} <br /></p>;
class Ring extends Thing {
  spin(by: number): void {
    if (by) { this.spin(0); }
  }
}
const after = 1;
`;
  expect(outline(script, 'tsx').split('\n')).toEqual([
    '   2 export function turned({ a, }, b = /["\'{]/)  // Turns it',
    '   8 export const View = () => <p title="a">Don\'t {turned(1)} <br /></p>',
    '   9 class Ring extends Thing',
    '  10   spin(by: number): void',
    '  14 const after = 1',
  ]);
  expect(outline('// How wet.\n@vertex fn corners(@builtin(vertex_index) k: u32) -> At {\n  return At();\n}\nvar<private> wet: f32;\n', 'wgsl').split('\n').slice(-2)).toEqual(['   2 @vertex fn corners(@builtin(vertex_index) k: u32) -> At  // How wet', '   5 var<private> wet: f32']);
  expect(outline('# A\n```\n# no\n```\n## B\n', 'md')).toBe('   1 # A\n   5 ## B');
});

test('brackets are counted outside texts and comments alone', () => {
  for (const [kind, src] of [['rs', "let a = '('; // {\n/* { /* } */ { */ let b: &'a str = \"\\\"{\";"], ['ts', "const a = x! / 2 / (1); // it's {\nconst b = '{' + a.replace(/[/{]/g, `}`);"]])
    expect(scan(src, kind).at(-1)).toMatchObject({ at: 0, in: false });
});

test('several files keep to the room there is: whole, without comments, their beginning, their name', () => {
  const src = Array.from({ length: 60 }, (_, i) => `/// What number ${i} does, said at some length so that it takes room.\nfn number_${i}(a: f64) -> f64 { a }\n`).join('');
  const said = told([{ file: 'a.rs', src: RUST }, { file: 'b.rs', src }, { file: 'c.rs', src }, { file: 'd.rs', src }], 3000);
  expect(said.length).toBeLessThanOrEqual(3000);
  expect(said).toContain('What a day adds');
  expect(said).toMatch(/b\.rs \(120 lines\)\n +2 fn number_0\(a: f64\) -> f64\n[\s\S]*\.\.\. and \d+ more/);
});

test('a piece by its name, whole, and where it is used, the nearest first', () => {
  const files = { 'rust/a/moss.rs': 'impl Bank {\n    /// Up.\n    fn up(&self) {\n        rise();\n    }\n}\nfn all(b: Bank) { b.up() }\n', 'rust/z/far.rs': 'fn f(b: Bank) { b.up() }\nfn up() {}\n', 'web/x.ts': 'a.up();\n' };
  const git = (name) => Object.entries(files).reverse().flatMap(([f, src]) => src.split('\n').flatMap((l, i) => (new RegExp(`\\b${name}\\b`).test(l) ? [`${f}\0${i + 1}\0${l}`] : []))).join('\n');
  expect(found('Bank::up', [], (f) => files[f], git)).toBe(['rust/a/moss.rs:3, of Bank', '   2     /// Up.', '   3     fn up(&self) {', '   4         rise();', '   5     }', '', '2 lines more with that name:', 'rust/a/moss.rs:7 fn all(b: Bank) { b.up() }', 'rust/z/far.rs:1 fn f(b: Bank) { b.up() }'].join('\n'));
  expect(found('up', ['rust/z/far.rs'], (f) => files[f], git)).toContain('rust/z/far.rs:2\n');
  expect(found('nothing', [], (f) => files[f], git)).toBe('nothing: no piece of that name; 0 lines hold it');
});

const root = mkdtempSync(path.join(os.tmpdir(), 'piece-'));
afterAll(() => rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }));
test('as it is typed, in a repository, from a folder of it', () => {
  mkdirSync(path.join(root, 'rust'));
  writeFileSync(path.join(root, 'rust', 'moss.rs'), RUST);
  execFileSync('git', ['init', '-q'], { cwd: root });
  const typed = (...a) => spawnSync(process.execPath, [path.join(import.meta.dirname, 'piece.mjs'), ...a], { cwd: path.join(root, 'rust'), encoding: 'utf8' });
  expect(typed('moss.rs').stdout).toMatch(/^moss\.rs \(41 lines\)\n[\s\S]*impl<'a> Grows/);
  expect(typed('--of=banks').stdout).toContain('rust/moss.rs:32\n');
  expect(typed('--of=grow', 'moss.rs').stdout).toContain('rust/moss.rs:16, of Bank\n');
  expect(typed('gone.rs')).toMatchObject({ status: 1, stdout: expect.stringContaining('gone.rs: not there') });
});
