// §FS-distribution.3.2.2 — each `listSizes` entry carries `endLine`, the `end_line` the CLI's
// size row prints for the same site (§FS-list.3.4.span), as an integer on every entry.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import * as api from 'grund-cli';
const name = 'list-size-spans';
const cases = join(process.env.GRUND_TEST_REPO, 'tests', 'e2e', 'cases');
const golden = await readFile(join(cases, name, 'expected.stdout'), 'utf8');
const rows = golden.split('\n').filter(Boolean).map(line => JSON.parse(line));
const result = await api.listSizes({ root: join(cases, name, 'repo'), units: ['lines'] });
const site = e => [e.id, e.section, e.path, e.line];
assert.deepEqual(result.entries.map(site), rows.map(row => [row.id, row.section, row.path, row.line]));
assert.deepEqual(result.entries.map(e => e.endLine), rows.map(row => row.end_line));
assert.ok(result.entries.every(e => Number.isInteger(e.endLine) && !('end_line' in e)));
