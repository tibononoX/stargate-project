// What is told at the top of a WGSL text: its functions, structs, constants and variables, each with what is said just before it.
export function items(text) {
  const t = text.replace(/\r/g, '');
  const out = new Map();
  const re = /(?:\/\/[^\n]*\n)*(?:@[^\n]*?\s)?\b(fn|struct|const|var|override)\b(?:<[^>]*>)?\s*(\w+)/g;
  for (let m; (m = re.exec(t)); ) {
    let k = m.index + m[0].length;
    let deep = 0;
    for (; k < t.length; k++) {
      const c = t[k];
      if (c === '/' && t[k + 1] === '/') k = t.indexOf('\n', k);
      else if ('({['.includes(c)) deep++;
      else if (')}]'.includes(c) && --deep === 0 && c === '}' && (m[1] === 'fn' || m[1] === 'struct')) break;
      else if (c === ';' && deep === 0) break;
    }
    const whole = t.slice(m.index, k + 1);
    const notes = /^(?:\/\/[^\n]*\n)*/.exec(whole)[0];
    out.set(m[2], { kind: m[1], notes, text: whole.slice(notes.length) });
    re.lastIndex = k + 1;
  }
  return out;
}
