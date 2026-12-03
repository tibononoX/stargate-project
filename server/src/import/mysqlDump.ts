// Reads tables out of a `mysqldump` file, without a MySQL server: CREATE TABLE gives the column names,
// INSERT statements give the rows. Handles mysqldump's output (extended inserts, backslash escapes,
// NULL, numbers), with or without column lists, and dumps of one database or of all of them.

export type DumpValue = string | number | null;
export type DumpRow = Record<string, DumpValue>;

export type DumpDatabase = {
  /** Rows per table, keyed by column name. */
  tables: Map<string, DumpRow[]>;
  /** Column names per table, in order. */
  columns: Map<string, string[]>;
  /** Whether the dump says its TIMESTAMP values are UTC (mysqldump's default, --tz-utc). */
  utcTimestamps: boolean;
};

/**
 * Parses the part of `sql` that belongs to `database`. A dump of several databases has a `USE` line
 * before each one; a dump of a single database has none, and then the whole file is used.
 */
export function readDump(sql: string, database: string): DumpDatabase {
  const section = databaseSection(sql, database);
  const columns = new Map<string, string[]>();
  for (const match of section.matchAll(/^CREATE TABLE `([^`]+)` \(\r?\n([\s\S]*?)\r?\n\)[^;]*;/gm)) {
    const names = [...match[2]!.matchAll(/^\s+`([^`]+)`/gm)].map((m) => m[1]!);
    columns.set(match[1]!, names);
  }

  const tables = new Map<string, DumpRow[]>();
  // mysqldump: `VALUES (..),(..);` on one line; phpMyAdmin: `VALUES` then one row per line.
  const insert = /^INSERT INTO `([^`]+)`(?: \(([^)]*)\))? VALUES\s/gm;
  let match: RegExpExecArray | null;
  while ((match = insert.exec(section))) {
    const table = match[1]!;
    const names = match[2]
      ? [...match[2].matchAll(/`([^`]+)`/g)].map((m) => m[1]!)
      : columns.get(table);
    if (!names) throw new Error(`INSERT into ${table} before its CREATE TABLE, and without a column list`);
    const { rows, end } = parseValues(section, insert.lastIndex);
    insert.lastIndex = end;
    const list = tables.get(table) ?? [];
    for (const values of rows) {
      if (values.length !== names.length) {
        throw new Error(`${table}: a row has ${values.length} values for ${names.length} columns`);
      }
      list.push(Object.fromEntries(names.map((name, i) => [name, values[i]!])));
    }
    tables.set(table, list);
  }

  // mysqldump writes `/*!40103 SET TIME_ZONE='+00:00' */;` near the top of the file, phpMyAdmin
  // `SET time_zone = "+00:00";`: either way the TIMESTAMP values were written in UTC.
  const utcTimestamps = /SET\s+TIME_ZONE\s*=\s*(['"])\+00:00\1/i.test(sql.slice(0, 4096));
  return { tables, columns, utcTimestamps };
}

function databaseSection(sql: string, database: string): string {
  const uses = [...sql.matchAll(/^USE `([^`]+)`;/gm)];
  if (uses.length === 0) return sql;
  const index = uses.findIndex((m) => m[1] === database);
  if (index === -1) {
    throw new Error(`the dump has no database "${database}" (it has: ${uses.map((m) => m[1]).join(', ')})`);
  }
  const start = uses[index]!.index;
  const next = uses[index + 1];
  return sql.slice(start, next ? next.index : sql.length);
}

const ESCAPES: Record<string, string> = { '0': '\0', b: '\b', n: '\n', r: '\r', t: '\t', Z: '\x1a' };

/** Parses `(v, v, ...),(...);` from `start`; returns the rows and the index after the `;`. */
function parseValues(text: string, start: number): { rows: DumpValue[][]; end: number } {
  const rows: DumpValue[][] = [];
  let i = start;
  const fail = (what: string): never => {
    throw new Error(`unreadable INSERT near character ${i}: ${what}`);
  };
  for (;;) {
    while (text[i] === ' ' || text[i] === '\n' || text[i] === '\r') i++;
    if (text[i] !== '(') fail('expected "("');
    i++;
    const row: DumpValue[] = [];
    for (;;) {
      while (text[i] === ' ') i++; // phpMyAdmin writes `(1, 'a', NULL)`
      if (text[i] === "'") {
        i++;
        let value = '';
        for (;;) {
          const c = text[i];
          if (c === undefined) fail('unterminated string');
          if (c === '\\') {
            const n = text[i + 1];
            if (n === undefined) fail('unterminated escape');
            value += ESCAPES[n!] ?? n;
            i += 2;
          } else if (c === "'") {
            if (text[i + 1] === "'") {
              value += "'";
              i += 2;
            } else {
              i++;
              break;
            }
          } else {
            value += c;
            i++;
          }
        }
        row.push(value);
      } else {
        let j = i;
        while (j < text.length && text[j] !== ',' && text[j] !== ')') j++;
        const raw = text.slice(i, j).trim();
        i = j;
        if (raw === 'NULL') row.push(null);
        else if (/^-?\d+(\.\d+)?(e[+-]?\d+)?$/i.test(raw)) row.push(Number(raw));
        else fail(`unsupported value ${raw.slice(0, 20)}`);
      }
      if (text[i] === ',') {
        i++;
        continue;
      }
      if (text[i] === ')') {
        i++;
        break;
      }
      fail('expected "," or ")"');
    }
    rows.push(row);
    if (text[i] === ',') {
      i++;
      continue;
    }
    if (text[i] === ';') return { rows, end: i + 1 };
    fail('expected "," or ";"');
  }
}
