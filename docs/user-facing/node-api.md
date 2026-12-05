# Embed grund in Node

The Node frontend exposes the shared Rust engine through Promises, with typed
readonly records ([§FS-distribution.3.2.1](../functional-spec/FS-distribution.md#321-operations-options-and-refusals),
[§FS-distribution.3.2.2](../functional-spec/FS-distribution.md#322-typed-readonly-host-records)).
The `stage.mjs` route below builds a single API-only tarball. The local candidate
route in [installation](installation.md#from-a-local-candidate) packages the
`grund-cli` executable with its platform package. Use Node 22.x or 24.x.

## Build a local package

Install the Rust 1.95.0 toolchain, Node/npm and a linker/SDK for your host. Cargo
needs dependency access or populated caches. In a checkout:

```sh
node crates/grund-node/stage.mjs \
  --out-dir "$HOME/ag/tmp/grund-node-package" \
  --target-dir "$HOME/ag/tmp/grund-node-target"
cd "$HOME/ag/tmp/grund-node-package"
npm run build:source -- --target-dir "$HOME/ag/tmp/grund-node-target"
npm pack
```

Install the resulting tarball into a consumer with
`npm install --ignore-scripts /absolute/path/to/grund-cli-<version>.tgz`.
Rebuild an unpacked installed package explicitly with `npm run build:source`.
That uses its bundled, locked source closure; it does not require checkout
access. Import/install never compiles or downloads a native addon
([§FS-distribution.3.2.3](../functional-spec/FS-distribution.md#323-workers-loading-and-source-builds)).

```js
import { check, show } from 'grund-cli';
// Run from the checkout root; this fixture declares FS-001-alpha.
const repo = './tests/e2e/cases/json-report/repo';
const report = await check(repo, { suggestions: true });
const body = await show('FS-001-alpha', { root: repo, mode: 'brief' });
console.log(report.report.errors, body.body);
```

CommonJS is `const { check, show } = require('grund-cli')`. Both modules use
the same `GrundError` class and loader. The declarations select the matching
ESM/CJS types under NodeNext.

## Operations

All calls return Promises. Options are plain objects; unknown keys, malformed
Unicode, NUL, wrong types/enums and conflicting options reject as input errors.
Omission selects the documented default; explicit null is supported only on
nullable fields. Every tree call captures cwd before dispatch; roots may be
relative to that captured cwd. Output paths and byte columns follow core rules.

| Call | Options and returned data |
| --- | --- |
| `check(root?, options?)` | requireGrounding, suggestions, full, rule, only, ignore, onlyRule; complete report, selectedReport, outputFormat, hadScanErrors |
| `scan(root)` | required explicit root; owned snapshot arrays, including declarations, citations, structures and value facts |
| `show(id, options?)` | root, section, mode=lead/brief/toc/full, format=text/md/json; body, coordinates, sections, exact core JSON and manifest |
| `showBatch(queries, options?)` | root, mode, globs; null discovers all coordinates, kept where `globs` match, [] returns before discovery; ordered success/failure records and note |
| `refs(id, options?)` | root, section, descendants, globs, from; a null ID with globs or from; hits, summaries, totals, note and scanErrors |
| `list(options?)` | root, kinds, projects, unused, selector, globs; entries, summaries and note |
| `listSizes(options?)` | list options, units (lines/words/bytes), positive top; entries, each with its site's `line` and `endLine` (its last line, inclusive) and ordered nullable measurements, and note |
| `cover(options?)` | root, globs; files including empty files and full citing-side coordinates, and note |
| `fmt(options?)` | root, write=false, marker=false, crossRefs=false; changes (each with its `counts` per kind and a lock row's `lockFile`), scanErrors, refusedWrites |
| `proposeId(kind, title, options?)` | root, width=3; proposed ID and authoring hints, no writes |
| `init(target?, options?)` | name, description, docs, force, dryRun, check, noVcs, agents; events, errors, notes, next, pendingChanges |
| `completeIds(options?)` | root, prefix, sections; sorted deduplicated ids |
| `effectiveConfig(options?)` | root; root/configFile provenance and effective schema-keyed values |
| `validateConfig(options?)` | root; same record, validating workspace/member configs without declaration scans |
| `fetch(id, options?)` | root; explicit configured fetch execution, requested id returned |
| `integrations(options?)` | client, write, conversation, conversationTarget, agent; detection/artifact/install discriminated records |
| `referenceStyle(path)` | required document path; member-specific marker and trigger |
| `agentSetupInstructions()` | the whole setup guide returned as data: the text `grund guide --full` prints |

`globs` takes the coordinate patterns `--glob` takes and selects as repeated flags do;
`note` is the CLI's `note:` text, or null where it printed none. Explicit batch
queries with globs reject `input`/`conflicting-options`, and a refused pattern rejects
`query`/`invalid-coordinate-glob` with its column ([§FS-coordinate-globs.bindings](../functional-spec/FS-coordinate-globs.md#bindings-node-and-python)).
`refs(null, {globs})` and `refs(null, {from})` ask what `grund refs --glob` and `--from`
ask; an ID, `section` or `descendants` beside either, or both together, reject
`input`/`conflicting-options`, and a null ID with neither rejects `input`/`invalid-argument`.
`cover({globs})` keeps every file entry and only the citations a pattern selects.

Agents for init are canonical/claude/gemini/pi/copilot/cursor/windsurf/zed;
null means automatic selection and an empty array is invalid. Integration
clients are codium/iterm2/kitty/tmux/vscode/wezterm. Conversation preferences
require write, and an agent-specific target also requires conversationTarget.
Core validates active-agent and user-config policy before writing.

For `init`, `docs` is the CLI's `--scaffold` option and `dryRun` corresponds to
`--dry-run`; Node writes by default like `grund init`, and the bindings do not
accept the CLI's `--template` option.

## Results and refusals

Every result has `runCautions`, separate from check report warnings. Check
findings resolve normally, including partial file-read checks where
`hadScanErrors` is true. Each `scanErrors` record carries `path`, `message` and `code`: `io` for a
path that could not be read, `unparsable-file` for a file read that does not parse, so a consumer
never parses `message`. Strict scan failure rejects with available snapshot
partial. Batch query failures continue in order; setup failure rejects the batch.

Each completed report channel stably sorts bytewise by `(path, line, message)`,
with absent paths first and absent lines counted as zero ([§FS-errors.4.1](../functional-spec/FS-errors.md#41-ordering)).
`selectedReport` preserves surviving findings' order and appends `selected-check-off` advice.
For check findings, scan-error codes and exit status, see [checking a repository](checking.md); for globs and coverage queries, see [querying grund](querying.md).

```js
import { show, GrundError } from 'grund-cli';
try {
  await show('FS-missing', { root: './repo' });
} catch (error) {
  if (!(error instanceof GrundError)) throw error;
  const { kind, code, sites, partial, runCautions } = error.failure;
  console.log(kind, code, sites, partial, runCautions);
}
```

Kinds are input/query/config/io/operation/load/worker/native/busy. Failures
retain nullable path/line/column, multi-site diagnostics, authority, causes,
details and available partial output. Branch on kind and documented codes,
not localized messages. An `fmt` refused for a merge conflict left in a
declaration rejects with kind `operation` and code `conflict-marker`, located
at the first block, one site per block, every block's finding in
`details.conflicts` and `partial.result.changes` empty, because nothing was
written ([§FS-declarations.checks.conflict-marker](../functional-spec/FS-declarations.md#checksconflict-marker-unresolved-merge-conflict)).
Values/configuration keys remain schema spelling;
source value numbers remain exact strings. Numeric overflow rejects rather
than truncating ([§FS-distribution.3.2.2](../functional-spec/FS-distribution.md#322-typed-readonly-host-records)).

## Workers and writers

Native work runs off the event loop; independent read calls overlap. Default
fmt previews, init writes unless dryRun/check, and only explicit fetch runs
fetchers. Core still governs owned bytes, whole-set preflight, home/VCS
guards, protected configuration and integration writes. Concurrent writers
across roots reject busy before side effects and release their lease on
return/error/unwind. No cancellation, rollback or external-writer snapshot
is promised ([§FS-distribution.3.2.3](../functional-spec/FS-distribution.md#323-workers-loading-and-source-builds)).

## Handoff and evidence

See [the native frontend README](../../crates/grund-node/README.md) for builder,
loader metadata, shared-oracle provenance and verification recipes.
[The captured consumer example](../../examples/node-api/example.mjs) reads the
json-report fixture through a locally installed package. Runtime, TypeScript,
package, silence, lifecycle and parity evidence is covered under
`tests/bindings/node/` and `tests/integration/rehearsal/`, not by compilation.

The initial API is pre-1.0; existing compatibility rules govern removals and
renames ([§FS-distribution.3.2](../functional-spec/FS-distribution.md#32-node-grund-cli-npm-package)).
