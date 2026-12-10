// Markdown to a doc's HTML part (the owner's rule, 2026-12-10: every .md of the project is an index, the text is in HTML files).
// Only what the docs use: headings, paragraphs, nested lists, tables, fenced code, bold, italic, strikes, code, links, bare URLs.
// No dependency. Use: node scripts/md-to-html.mjs draft.md "Title" > docs/<doc>/<part>.html (or import mdToHtml, page).

import { pathToFileURL } from 'node:url';

const esc = (text) => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const attr = (text) => esc(text).replace(/"/g, '&quot;');

/** A bare URL without the punctuation after it, nor a closing bracket it does not open. */
function trimUrl(url) {
  let end = url.length;
  for (;;) {
    const last = url[end - 1];
    if (last && '.,;:!?'.includes(last)) end -= 1;
    else if (last === ')' && (url.slice(0, end).match(/\(/g) ?? []).length < (url.slice(0, end).match(/\)/g) ?? []).length) end -= 1;
    else break;
  }
  return [url.slice(0, end), url.slice(end)];
}

/** A block's inline marks; `rename` maps a linked .md to its .html where it moved. */
export function inline(text, rename = (href) => href) {
  // Code spans, links and URLs are held aside first (nothing inside them is a mark), the marks worked out round them, then put back.
  const held = [];
  const hold = (html) => `\u0000${held.push(html) - 1}\u0000`;
  const marks = (s) => esc(s)
    .replace(/\*\*([\s\S]+?)\*\*/g, '<b>$1</b>')
    .replace(/(^|[^*\w])\*(?![\s*])([^*]+?)(?<!\s)\*(?![*\w])/g, '$1<i>$2</i>')
    .replace(/~~([\s\S]+?)~~/g, '<s>$1</s>');
  let s = text.replace(/`([^`]+)`/g, (_, code) => hold(`<code>${esc(code)}</code>`));
  s = s.replace(/\[([^\]]+)\]\(([^)\s]+)\)/g, (_, label, href) => hold(`<a href="${attr(rename(href))}">${marks(label)}</a>`));
  s = s.replace(/https?:\/\/[^\s<>\u0000]+/g, (raw) => {
    const [url, rest] = trimUrl(raw);
    return hold(`<a href="${attr(url)}">${esc(url)}</a>`) + rest;
  });
  const restore = (t) => t.replace(/\u0000(\d+)\u0000/g, (_, n) => restore(held[Number(n)]));
  return restore(marks(s));
}

const LIST = /^(\s*)([-*]|\d+\.)\s+(.*)$/;
const TABLE_RULE = /^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)*\|?\s*$/;
const cells = (line) => line.trim().replace(/^\|/, '').replace(/\|$/, '').split('|').map((cell) => cell.trim());

/** Markdown blocks to HTML. */
export function mdToHtml(md, rename) {
  const lines = md.replace(/\r\n/g, '\n').split('\n');
  const html = [];
  let i = 0;
  const blank = (line) => line === undefined || line.trim() === '';
  while (i < lines.length) {
    const line = lines[i];
    if (blank(line)) { i += 1; continue; }
    const fence = line.match(/^(\s*)```(\w*)\s*$/);
    if (fence) {
      const body = [];
      i += 1;
      while (i < lines.length && !/^\s*```\s*$/.test(lines[i])) body.push(lines[i++].slice(fence[1].length));
      i += 1;
      html.push(`<pre><code${fence[2] ? ` class="${fence[2]}"` : ''}>${esc(body.join('\n'))}</code></pre>`);
      continue;
    }
    const heading = line.match(/^(#{1,6})\s+(.*)$/);
    if (heading) {
      const n = heading[1].length;
      html.push(`<h${n}>${inline(heading[2], rename)}</h${n}>`);
      i += 1;
      continue;
    }
    if (/^\s*(-{3,}|\*{3,})\s*$/.test(line)) { html.push('<hr>'); i += 1; continue; }
    if (line.trim().startsWith('|') && TABLE_RULE.test(lines[i + 1] ?? '')) {
      const head = cells(line);
      i += 2;
      const rows = [];
      while (i < lines.length && lines[i].trim().startsWith('|')) rows.push(cells(lines[i++]));
      html.push('<table>');
      html.push(`<tr>${head.map((cell) => `<th>${inline(cell, rename)}</th>`).join('')}</tr>`);
      for (const row of rows) html.push(`<tr>${row.map((cell) => `<td>${inline(cell, rename)}</td>`).join('')}</tr>`);
      html.push('</table>');
      continue;
    }
    if (LIST.test(line)) {
      // The list's items, each with its indent and its lines; continuation lines indented under it join it.
      const items = [];
      while (i < lines.length) {
        const current = lines[i];
        const item = current.match(LIST);
        if (item) {
          items.push({ indent: item[1].length, ordered: /\d/.test(item[2]), start: Number.parseInt(item[2], 10), lines: [item[3]] });
          i += 1;
        } else if (!blank(current) && items.length && /^\s+/.test(current) && !current.trim().startsWith('|')) {
          items[items.length - 1].lines.push(current.trim());
          i += 1;
        } else if (blank(current) && LIST.test(lines[i + 1] ?? '') && (lines[i + 1].match(LIST)[1].length > 0 || items.length)) {
          i += 1;
        } else break;
      }
      html.push(renderList(items, 0, items.length, rename));
      continue;
    }
    const para = [];
    while (i < lines.length && !blank(lines[i]) && !/^(#{1,6})\s/.test(lines[i]) && !LIST.test(lines[i]) && !/^\s*```/.test(lines[i])
      && !(lines[i].trim().startsWith('|') && TABLE_RULE.test(lines[i + 1] ?? ''))) para.push(lines[i++].trim());
    html.push(`<p>${inline(para.join('\n'), rename)}</p>`);
  }
  return html.join('\n');
}

function renderList(items, from, to, rename) {
  if (from >= to) return '';
  const tag = items[from].ordered ? 'ol' : 'ul';
  const base = items[from].indent;
  const start = items[from].ordered && items[from].start !== 1 ? ` start="${items[from].start}"` : '';
  const out = [`<${tag}${start}>`];
  let k = from;
  while (k < to) {
    const item = items[k];
    let end = k + 1;
    while (end < to && items[end].indent > base) end += 1;
    const text = inline(item.lines.join('\n'), rename);
    out.push(`<li>${text}${renderList(items, k + 1, end, rename)}</li>`);
    k = end;
  }
  out.push(`</${tag}>`);
  return out.join('\n');
}

/** A whole part: lean, one shared stylesheet (docs/doc.css), a way back to its index. */
export function page(title, body, { css, index }) {
  return `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>${esc(title)}</title><link rel="stylesheet" href="${attr(css)}"></head>
<body>
<p class="nav"><a href="${attr(index)}">The index</a></p>
${body}
</body></html>
`;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const { readFileSync } = await import('node:fs');
  const [file, title = 'Doc'] = process.argv.slice(2);
  process.stdout.write(page(title, mdToHtml(readFileSync(file, 'utf8')), { css: '../doc.css', index: '../' }));
}
