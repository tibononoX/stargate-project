// The benches' collector: appends each result a bench page posts to 127.0.0.1:8765 as one line of the file given.
// Usage: node collect.mjs <results.jsonl>
import { appendFileSync } from 'node:fs';
import { createServer } from 'node:http';

const file = process.argv[2];
if (!file) throw new Error('usage: node collect.mjs <results.jsonl>');
createServer((req, res) => {
  let body = '';
  req.on('data', (c) => (body += c));
  req.on('end', () => {
    if (body) appendFileSync(file, body + '\n');
    res.writeHead(204, { 'access-control-allow-origin': '*' });
    res.end();
  });
}).listen(8765, '127.0.0.1');
