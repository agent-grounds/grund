# Embed grund from Python

Build the local extension from a checkout with CPython 3.10+ and Rust:

```sh
python -m pip install crates/grund-py
```

The Python API is supplied locally; PyPI publication and release wheels remain
pending ([§FS-distribution.3.3.7](../functional-spec/FS-distribution.md#337-interpreters-source-installs-and-typing)).
This runnable example uses the repository's existing erroneous-citation fixture:

```python
from grund import check, show

repo = "tests/e2e/cases/json-report/repo"
result = check(repo)
for finding in result.report.errors:
    print(finding.code, finding.line)  # dangling 3
assert "FS-999-missing" in show("FS-001-alpha", root=repo, mode="brief").body
```

The API prints nothing itself. A completed check returns `CheckResult` even
when its report has findings. `report` is the complete report; `selected_report`
applies selectors. Both contain errors, warnings and suggestions tuples.
Iteration yields those groups in order. Findings retain severity/channel, code,
nullable path/line/column, message, every site, and rule authority. Suggestions
have channel `suggestion` and severity None. `run_cautions` carries separate
run warnings; it is never folded into the report
([§FS-distribution.3.3.1](../functional-spec/FS-distribution.md#331-typed-immutable-results)).

Each completed report channel stably sorts bytewise by `(path, line, message)`,
with absent paths first and absent lines counted as zero ([§FS-errors.4.1](../functional-spec/FS-errors.md#41-ordering)).
`selected_report` preserves surviving findings' order and appends `selected-check-off` advice.

## Functions and defaults

Required operands are positional. Other options are keywords. Every disk-tree
operation below also accepts `root=None`, except `scan(root)` (required) and
`init(target=None)`. `check` accepts root positionally. `integrations` is
user-global and setup instructions have no root. The callable definitions and
inline annotations are in `crates/grund-py/python/grund`; `py.typed` marks them for type checkers.
The full inventory implements
[§FS-distribution.3.3.5](../functional-spec/FS-distribution.md#335-complete-inventory).

| Function (besides common root) | Returned record |
| --- | --- |
| `check(root=None, *, require_grounding=False, suggestions=False, full=False, rule=None, only=(), ignore=(), only_rule=False)` | `CheckResult`: reports, scan-error status, output format, cautions |
| `scan(root)` | `ScanResult`: catalog, citations, scanned files, scan errors, cautions |
| `show(id, *, section=None, mode="lead", format="text")` | `ShowResult`: body, logical path, line, nullable rendered JSON, sections, cautions |
| `show_batch(queries=None, *, mode="lead", globs=())` | `BatchResult`: ordered records with query, nullable result/failure, note, cautions |
| `refs(id=None, *, section=None, descendants=False, globs=(), from_=None)` | `RefsResult`: hits, scan errors, note, kind title, file summaries, site/file totals, cautions |
| `list_ids(*, kinds=(), projects=(), unused=False, selector=None, globs=())` | `ListResult`: entries, kind summaries, scan errors, note, cautions |
| `list_sizes(*, kinds=(), projects=(), unused=False, selector=None, globs=(), units=("lines","words","bytes"), top=None)` | `SizesResult`: entries, each with its site's `line` and `end_line` (its last line, inclusive) and ordered lead/full measurements, scan errors, note, cautions |
| `cover(*, text=False, lines=(), globs=())` | `CoverResult` or `CoverTextResult`: file-grouped coverage, scan errors, note, cautions; with non-empty `lines`, `CoverLinesResult`: one ownership record per range, scan errors, cautions |
| `fmt(*, write=False, marker=False, cross_refs=False)` | `FmtResult`: changes (each with its `counts` per kind and a lock row's `lock_file`), scan errors, refused writes, cautions |
| `propose_id(kind, title, *, width=3)` | `IdProposal`: ID, kind, nullable number/home hints, slug, cautions |
| `init(target=None, *, name=None, description=None, docs=False, force=False, write=False, check=False, no_vcs=False, agents=None)` | `InitResult`: events, errors, notes, nullable next guidance, pending-change status, cautions |
| `effective_config()` / `validate_config()` | `ConfigResult`: effective schema mapping, config warnings, cautions |
| `fetch(id, *, write=False)` | `FetchResult`: completion and cautions; requires opt-in |
| `integrations(client=None, *, write=False, conversation=None, conversation_target=None, agent=None)` | `IntegrationsResult`: detection, client descriptors, nullable artifact, events, manual steps, cautions |
| `complete_ids(prefix="", *, sections=False)` | `CompletionResult`: candidates, cautions |
| `reference_style()` | `ReferenceStyle`: marker, typing trigger, cautions |
| `agent_setup_instructions()` | `SetupInstructions`: the whole setup guide, the text `grund guide --full` prints; cautions |

Results are frozen dataclasses, collections are tuples, and optional fields are
present as None. Effective config, failure details and partial opaque payloads
are recursively read-only mappings. `ShowQuery(id, section=None)` is frozen.
Batch queries accept strings or ShowQuery records; None discovers every
coordinate, while an empty sequence succeeds without loading config.
Batch success records contain the complete ShowResult, with JSON supplied by
the engine's batch read; each unsuccessful query retains a Failure in its record.

`globs` takes the coordinate patterns `grund list --glob` takes, and selects as repeated
flags do: `show_batch(globs=...)` generates the batch `queries=None` would and keeps
what a pattern matches, and explicit queries with globs raise ValueError. `refs(globs=...)`
lists the sites whose cited coordinate a pattern matches and `refs(from_=...)` the sites
in that coordinate's own body, as `grund refs --glob` and `--from` do; either replaces
the ID, an ID, `section` or `descendants` beside one raises ValueError, and no ID, no
globs and no source raises TypeError. `cover(globs=...)` keeps every file entry and
only the citations a pattern selects, and raises ValueError beside `lines`. `note` is
the CLI's `note:` text, or None where it printed none; a refused pattern raises a
`query` failure with code `invalid-coordinate-glob` and its column
([§FS-coordinate-globs.bindings](../functional-spec/FS-coordinate-globs.md#bindings-node-and-python)).

`cover(lines=...)` takes strings, each `"N"` or `"N-M"` exactly as `grund cover
--lines` takes it, so a refusal names the range as written; `root` names the one
file asked about, and `text` must stay False. Each record carries the range and
its owner runs, each owner run its section runs, as
[§FS-cover.6.3](../functional-spec/FS-cover.md#63-output) describes.

`mode` accepts lead/brief/toc/full; `format` accepts text/md/json. Filters and
selectors take string sequences. Size units are lines/words/bytes, top is
positive and width is non-negative. Ignore wins over only; `only_rule` requires
rule. Selectors never suppress safety `io` findings. All resolution, scope,
scan exclusions and kind overrides are engine decisions.

Shell scripts, stdin/NDJSON, process/watch lifecycle, exit codes and LSP
transport remain process frontend concerns. Overlay/on-type/hover utilities
are outside this initial disk-backed API.

## Failures, paths and concurrency

A `ScanError` carries `path`, `message` and `code`: `io` for a path that could not be read, and `unparsable-file` for a file that was read and does not parse, so nothing has to parse `message`.

`GrundError` has `ConfigError`, `FilesystemError`, `QueryError` and fallback
`OperationError` subclasses. `.failure` retains kind, code/message, nullable
location, sites, authority, causes, cautions, partial output and details such as
candidates or OS error codes. Single unsuccessful queries raise QueryError;
batch query failures continue in records, while a batch setup failure raises
once. Unknown ID kinds raise OperationError and rejected ID proposals raise
QueryError. Wrong Python types raise TypeError; invalid options raise ValueError
([§FS-distribution.3.3.2](../functional-spec/FS-distribution.md#332-operational-failures-and-invalid-arguments)).

An `fmt` refused for a merge conflict left in a declaration raises
OperationError with code `conflict-marker`. Its `.failure` is located at the
first block, with one site per block and every block's finding in
`details["conflicts"]`, and `partial_output["changes"]` is empty because nothing
was written ([§FS-declarations.checks.conflict-marker](../functional-spec/FS-declarations.md#checksconflict-marker-unresolved-merge-conflict)).

Paths accept str or os.PathLike[str]. Omitted root snapshots cwd; explicit files
and directories retain explicit engine scope. Bytes raise TypeError, surrogate
paths raise PathEncodingError (a ValueError), and NUL raises ValueError before
work. Logical result paths use `/`. The core preflight also refuses the known
unsafe unnamed non-Unicode workspace alias before deriving it; setting an
explicit project_name can make that member representable. Calls do not change
cwd, read process argv or exit the interpreter
([§FS-distribution.3.3.3](../functional-spec/FS-distribution.md#333-per-call-scope-and-path-encoding)).

For check findings, scan-error codes and exit status, see [checking a repository](checking.md); for globs and coverage queries, see [querying grund](querying.md).

Calls are synchronous and release the GIL during Rust work. Independent reads
may overlap. Serialize writers to the same files. Pending interrupts are checked
on return: the operation may finish before KeyboardInterrupt arrives. No async
API, mid-call cancellation, extra rollback or arbitrary panic recovery is
promised. CPython with the GIL is required; PyPy and free-threaded builds are
unsupported ([§FS-distribution.3.3.4](../functional-spec/FS-distribution.md#334-silent-synchronous-calls)).

## Writes and integrations

`fmt()` previews. `fmt(write=True)` applies managed rewrites; config-enabled
cross-reference formatting still applies when cross_refs=False. Each change's
`label` is the CLI row, so compare its `counts` and `lock_file` rather than the
text, which grows as fmt names more of what it does
([§FS-distribution.3.2.2](../functional-spec/FS-distribution.md#322-typed-readonly-host-records)). For
`init`, `docs` is the CLI's `--scaffold` option, `write=True` corresponds to
the inverse of `--dry-run`, and Python previews by default whereas `grund init`
writes by default; the bindings do not accept the CLI's `--template` option.
`init()` previews; `init(write=True)` writes the config and agent entrypoint;
`init(write=True, docs=True)` also scaffolds, as `grund init --scaffold` does.
`init(check=True)` suppresses writes even if write=True. Force never replaces
existing config. Fetch has no preview:
`fetch(id, write=True)` explicitly authorizes materialization; omission refuses
before loading config or executing a fetcher. Reads execute no fetcher
([§FS-distribution.3.3.6](../functional-spec/FS-distribution.md#336-explicit-mutation-opt-ins)).

`integrations()` inspects detected clients. A client operand returns its
artifact. Writes use existing managed ownership and agent-in-use gates, retain
manual instructions, and preserve manual text. Clients, preferences and agents
use the engine's current vocabularies; invalid combinations refuse before
writing. A scoped agent requires a conversation_target. Conversation options
require write=True; a clientless write requires a conversation option.

The [runnable example](../../examples/python-api/) and
[native source handoff](../../crates/grund-py/README.md) accompany this guide.
The Rust/Python parity corpus is under `tests/bindings/`; installed cross-binding
parity and clean-source install evidence is under `tests/integration/rehearsal/`.
Local compilation alone does not establish either.
