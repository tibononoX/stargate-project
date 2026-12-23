// node --test rust/tools/toWgsl.test.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { laidOut } from './blocks.mjs';
import { translated } from './toWgsl.mjs';

const of = (body, more = '', o = {}) => translated(`#version 300 es\nprecision highp float;\n${more}\nout vec4 o;\nvoid main() {\n${body}\n}`, { stage: 'fragment', ...o });
const main = (body, more, o) => of(body, more, o).code;
const has = (code, ...parts) => parts.forEach((p) => assert.ok(code.includes(p), `${p}\nnot in\n${code}`));

test('numbers, vectors and their parts', () => {
  has(main('vec3 a = vec3(1.0);\n  a.xy = a.yx * 2.;\n  ivec2 i = ivec2(a.xy) & ivec2(~1);\n  o = vec4(a, float(i.x >> 1));'), 'var a: vec3f = vec3f(1.0);', 'let t1_: vec2f = a.yx * 2.0;', 'a.x = t1_.x;', 'a.y = t1_.y;', 'vec2i(a.xy) & vec2i(~1)', 'f32(i.x >> 1u)');
});
test('a number laid into a vector where WGSL asks for one', () => {
  has(main('vec3 a = max(vec3(0.5), 0.0);\n  uvec4 u = uvec4(7u);\n  u &= ~3u;\n  o = vec4(clamp(a, 0.0, 1.0), step(0.5, a.x) + float(u.x));'), 'max(vec3f(0.5), vec3f(0.0))', 'u &= vec4u(~3u);', 'clamp(a, vec3f(0.0), vec3f(1.0))', 'step(0.5, a.x)');
});
test('? : by select, by an if where a side calls something', () => {
  const code = main('float a = o.x > 0.0 ? 1.0 : 2.0;\n  float b = a > 1.0 ? f(a) : 0.0;\n  if (a > 0.0 && (a > 1.0 ? f(a) : 0.0) > 0.5) b = 1.0;\n  o = vec4(b);', 'float f(float x) { x *= 2.0; return x; }');
  has(code, 'select(2.0, 1.0, o.x > 0.0)', 'fn f(x_in: f32) -> f32 {\n  var x = x_in;', 'if (a > 1.0) {\n    t1_ = f(a);\n  } else {\n    t1_ = 0.0;\n  }');
  // (What the right side of && works out, only when its left side holds.)
  has(code, 'var t3_: bool = a > 0.0;\n  if (t3_) {');
});
test('functions of one name, and what they write into what they are given', () => {
  const code = main('vec2 v = vec2(0.0);\n  float a;\n  g(1.0, a);\n  g(1.0, v.y);\n  o = vec4(k(a), k(v));', 'void g(float x, out float y) { y = x; }\nvec2 k(vec2 v) { return v; }\nvec2 k(float v) { return vec2(v); }');
  has(code, 'fn g(x: f32, y: ptr<function, f32>) {\n  *y = x;', 'g(1.0, &a);', 'var t1_: f32;\n  g(1.0, &t1_);\n  v.y = t1_;', 'fn k_1(v: vec2f)', 'fn k_2(v: f32)', 'vec4f(k_2(a), k_1(v))');
});
test('a texture given to a function: one of it for each', () => {
  const t = of('o = vec4(at(u_a, 0.5), at(u_b, 0.5), 0.0, 0.0);', 'uniform sampler2D u_a, u_b;\nfloat at(sampler2D t, float x) { return textureLod(t, vec2(x), 0.0).r; }');
  has(t.code, 'fn at_a(x: f32)', 'look_u_a(vec2f(x), 0.0).x', 'at_b(0.5)');
  assert.deepEqual(t.samplers.map((s) => s.name), ['u_a', 'u_b']);
});
test('# lines, macros, and what is not used left out', () => {
  const t = of('#ifdef ON\n  o = vec4(TWICE(u_x));\n#else\n  o = vec4(u_y);\n#endif', '#define ON\n#define TWICE(v) ((v) + (v))\nuniform float u_x;\nuniform float u_y;\nfloat never() { return 1.0; }');
  has(t.code, 'vec4f((fr.u_x + fr.u_x))');
  assert.deepEqual(t.uniforms.map((u) => u.name), ['u_x']);
  assert.ok(!t.code.includes('never'));
});
test('loops, and names WGSL keeps for itself', () => {
  has(main('float from = 0.0;\n  for (int i = 0; i < 3; i++) { if (i == 1) continue; from += float(i); }\n  o = vec4(from);'), 'var from_: f32 = 0.0;', 'for (var i: i32 = 0; i < 3; i++) {');
});
test("the derivatives of a compute pass, asked of what is written beside it", () => {
  has(main('o = vec4(fwidth(gl_FragCoord.x));', '', { computed: true }), 'fwidth_f32(gl_FragCoord.x)');
});
test('what it does not know, said', () => {
  assert.throws(() => main('o = vec4(nothing(1.0));'), /nothing\(\) is not known/);
});
test('where each uniform lies in the block', () => {
  const { rows, bytes, text } = laidOut('Frame', [{ name: 'a', type: 'float', n: null }, { name: 'b', type: 'vec3', n: null }, { name: 'c', type: 'float', n: null }, { name: 'd', type: 'vec2', n: 3 }, { name: 'e', type: 'mat3', n: null }]);
  assert.deepEqual(rows.map((r) => r.at), [0, 16, 28, 32, 80]);
  assert.equal(bytes, 128);
  has(text, 'd: array<vec4f, 3>,');
});
