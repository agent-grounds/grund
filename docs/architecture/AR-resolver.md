# AR-resolver: how a run loads every project and resolves a citation to one of them

A workspace is two halves. Reading the configs — expanding one `members` list,
climbing the claims that spell an alias path, narrowing a scope, computing the
boundary roots a scan stops at — is [§AR-workspace](AR-workspace.md#ar-workspace-how-the-config-time-workspace-layer-composes-with-the-config-loader-and-the-scanner), and it happens
before any file is read. *Loading* those projects is this page: scanning every
one of them, reconciling off-grammar citations and cross-namespace shorthands
across the whole set, and answering the questions that are functions of what a
run loaded and of nothing else ([§FS-workspace.8](../functional-spec/FS-workspace.md#8-other-commands)).

Because it runs scans, it sits **above** the scanner while the half that reads
configs stays below it. That is the whole reason the component exists: while
both halves were one box, the lower half reached up through the scanner for the
walk, the scan errors and the ID-argument resolver, and three components above
reached up past each other for a body slice and a link target that are neither a
rule nor a write ([§AR-system.4](README.md#4-dependency-direction)). The test for
which half a question belongs to is one question: does the answer need loaded
findings, or only configs?

## placement: Where the resolver sits

```text
workspace ─► project map ─┐
                          ▼
scanner ─► Catalog ──► [ resolver ] ─┬─► loaded project set ─► checker, queries, writers
                                     ├─► citation ──► target project
                                     ├─► declaration ──► body by recorded span
                                     ├─► declaration ──► link target
                                     └─► shorthand token ──► the declaration it names
```

The tenth box of the pipeline ([§AR-system.2.10](README.md#210-resolver)). It takes the
project map workspace expanded out of configs ([§AR-system.2.4](README.md#24-workspace)) and each
project's `Catalog` from the scanner ([§AR-system.2.5](README.md#25-scanner)), and gives the
checker, the queries and the writers the loaded project set with the four
answers above ([§AR-system.2.6](README.md#26-checker), [§AR-system.2.7](README.md#27-queries), [§AR-system.2.8](README.md#28-writers)). It
knows no rule and no rendering: it settles which project a coordinate lands in
and what text is there, never whether that is an error or how to print it
([§AR-system.4](README.md#4-dependency-direction)).

It is also where the run's warning channel is settled, for the same reason the
loaded project set is: [§FS-check.4.10](../functional-spec/FS-check.md#410-include_root--false-leaves-the-blocks-own-files-unread)
asks whether a block that opted out of being a project would have read something
had it been one, which only a walk can answer, so workspace *poses* that question
and `resolver/unread_block.rs` answers it ([§AR-workspace.placement](AR-workspace.md#placement-where-the-workspace-layer-sits)).
Assembling the four run-level `[workspace]` warnings there hands every walking
command one ordered list of `Diagnostic`s to carry on whatever it returns — it
renders none of them ([§FS-distribution.3.1](../functional-spec/FS-distribution.md#31-rust-grund-core-crate),
[§DA-engine-renders-nothing](../decisions/architectural/DA-engine-renders-nothing.md#da-engine-renders-nothing-the-engine-renders-nothing-so-the-deprecated-compat-frontend-retires)).

## terms: Terms

Leans on [§FS-terms.terms.1](../functional-spec/FS-terms.md#terms1-declarations-and-coordinates) (declaration, ID, kind, body, section, coordinate,
catalog), [§FS-terms.terms.2](../functional-spec/FS-terms.md#terms2-citations) (citation, qualified citation, shorthand, canonical
form, citation site), [§FS-terms.terms.4](../functional-spec/FS-terms.md#terms4-scanning-and-project-structure) (scan, scope, workspace, member, alias),
[§FS-terms.terms.5](../functional-spec/FS-terms.md#terms5-findings) (finding, verdict), [§FS-terms.terms.6](../functional-spec/FS-terms.md#terms6-rules-and-directions) (rule), and
[§FS-terms.terms.8](../functional-spec/FS-terms.md#terms8-the-architectures-own-words) (box).

## 1. The resolver: one function

`target_for_citation(cite, local, local_config, workspace)` in
`resolver/citation_target.rs` is the single function any command calls to map a
citation to the project it resolves against — that project's `Catalog` and the
`Schema` and `Compiled` its ID is parsed and rendered with ([§AR-config.1.5](AR-config.md#15-run-and-compiled)),
never the `Config` façade ([§AR-workspace.2](AR-workspace.md#2-single-citation-grammar)):

- `cite.namespace == None` → resolves against `local` (the current project).
- `cite.namespace == Some(name)` → resolves against `workspace[name]`, or
  `None` if the alias is unknown.

Every consumer of citations — the checker (dangling, missing-section,
ungrounded), and any future qualified `show` / `refs` / `list` — must go
through this function rather than match on `citation.namespace` itself. The bug
shape it rules out is a command that learns qualified IDs but resolves them
slightly differently from `check`, leaving the editor jump and the CI verdict
out of sync. The workspace surface of the query commands composes through this
same function, so a qualified ID in `show`, `refs`, `list` or completion is a UX
layer over the resolver `check` uses, not new resolution logic ([§FS-workspace.8](../functional-spec/FS-workspace.md#8-other-commands)).

A `None` return value at the resolver is never a silent skip; the calling
rule turns it into a located diagnostic (`unknown project alias <path>` at
the citation site). Section 2 is that consequence in full.

## 2. Standalone members fail loud, not silent

A `grund check` invoked at a member root cannot resolve qualified citations
to the workspace or to siblings — there is no project map. Per
[§DF-subproject-namespaces](../decisions/functional/DF-subproject-namespaces.md#df-subproject-namespaces-alias-namespace-model-for-sub-projects-and-external-repos) [§DF-subproject-namespaces.3.6](../decisions/functional/DF-subproject-namespaces.md#36-standalone-members-fail-loud-not-silent) and [§FS-workspace.5](../functional-spec/FS-workspace.md#5-command-scope), every such unresolved
qualified citation is an `unknown project alias <path>` error at the
citation site.

This is the `None` of section 1, turned into a diagnostic by a single rule in
one place. The opt-in to downgrade these to warnings
(`[reference] cross_project_when_standalone = "warn"`) is deferred follow-up
([§DF-subproject-namespaces](../decisions/functional/DF-subproject-namespaces.md#df-subproject-namespaces-alias-namespace-model-for-sub-projects-and-external-repos) [§DF-subproject-namespaces.3.6](../decisions/functional/DF-subproject-namespaces.md#36-standalone-members-fail-loud-not-silent)); when it lands, it changes one branch in
the checker, not the scanner, not the loader, not the resolver shape.

## 3. Downstream commands compose, not duplicate

Query commands (`show`, `refs`, `list`, `cover`, completions) and the formatter
(`fmt --cross-refs`) consume the qualified-citation shape through a single
shared loader, `load_workspace_context`
([§FS-workspace.8](../functional-spec/FS-workspace.md#8-other-commands)).
That loader funnels through `resolve_workspace_config` so workspace
discovery and member-scope rewriting stay in one place
([§AR-workspace.5.1](AR-workspace.md#51-one-loader-one-parser)), and it
exposes:

1. The list of projects in scope (root + members in workspace mode; a
   single project member-local or standalone).
2. The "current" project for unqualified IDs (root at the workspace
   root; `None` when `include_root = false`, so unqualified queries are
   forced to qualify or fail loud).
3. `project_by_alias` for routing a qualified `<§>alias/<ID>` to the
   right config + findings; `aliases()` for completion candidates.

Each command then applies its own filter — `grund refs FS-x` invoked at
the workspace root scopes to the current (root) project; `grund list
--project api` narrows the catalog; `grund fmt --cross-refs` from a
member tree preserves any pre-existing qualified wraps as-is and emits
no new ones ([§FS-workspace.8.5](../functional-spec/FS-workspace.md#85-grund-fmt---cross-refs)).
No command re-implements the resolver, the citation regex, or the alias
derivation.
A `<path>` argument therefore means two different things, and [§AR-resolver.3.3](AR-resolver.md#33-two-scopes-and-which-narrowness-a-narrow-scope-keeps) is which.
The one-invocation batch loader and the `cover` that drops no file are [§AR-resolver.3.1](AR-resolver.md#31-grund-show---batch-loads-once) and [§AR-resolver.3.2](AR-resolver.md#32-grund-cover-drops-no-file).
`config show`, which loads no context and prints from the one configuration it resolved, is [§AR-resolver.3.4](AR-resolver.md#34-grund-config-show-prints-from-the-one-configuration-it-resolved).

### 3.1 `grund show --batch` loads once

`grund show --batch` is one consumer invocation, not a loop around the public
single-query API. A non-empty explicit batch or `--all` calls the shared loader
exactly once, then resolves, slices, and renders every coordinate against the
returned context ([§FS-show.2.6](../functional-spec/FS-show.md#26-batch-resolution)).
The exhaustive coordinate collector reads the declarations and recorded section
maps already in that context; it performs no preliminary completion/list scan.
The loader exposes an opt-in test-only counting observer, compiled in only by the
`test-workspace-load-count` feature, so focused black-box tests count one load
for many explicit queries and one for exhaustive discovery; in a build without
the feature those tests are ignored, naming it, rather than run against a log
nobody wrote ([§AR-ci.3.3](AR-ci.md#33-test-only-observers), [§AR-ci.3.3.1](AR-ci.md#331-an-observation-is-read-from-a-process-the-tests-own-build-made)).
The format the batch prints in changes none of this: one per-coordinate answer
serves the single read, the editor and the batch in every format, and how each
failed query's hint is built from the same context is [§AR-resolver.3.1.1](AR-resolver.md#311-a-batch-builds-every-hint-from-its-one-context).

#### 3.1.1 A batch builds every hint from its one context

A failed query's `hint:` lines in a `text` or `md` batch
([§FS-show.3.3.2](../functional-spec/FS-show.md#332-a-failure-stays-in-its-place)) are built from the context the batch already loaded, and never
by resolving configuration again. The project the query names, its alias's or
the current one, supplies both inputs a hint reads: the ID format an invalid-ID
hint names ([§FS-show.3.5](../functional-spec/FS-show.md#35-the-hint-for-each-failure)) and the section separator a missing-section hint
cuts the query at ([§FS-show.3.5](../functional-spec/FS-show.md#35-the-hint-for-each-failure)). One function chooses the hint lines for a
failure, and the single read calls it with the context it loaded too, so the two
print the same lines for the same failure.

That holds for the bare form's filesystem-path breadcrumb too
([§FS-show.3.5](../functional-spec/FS-show.md#35-the-hint-for-each-failure)). Its refusal is an unknown alias, but the format hint it prints
is the invalid-ID hint of [§FS-show.3.5](../functional-spec/FS-show.md#35-the-hint-for-each-failure), so the same function builds it, from the
context the single read loaded and for the project an invalid ID with that alias
is hinted from, the run's own, since the alias names none. Only the breadcrumb
asks for that line: a batch query with the same unknown alias still earns no hint,
and an unknown-alias refusal that prints no breadcrumb builds none.

The single read built them otherwise before, and that is what this point rules
out, for a batch and for the single read alike: the invalid-ID hint came from
`query_format_hint(path, …)`, which resolves and expands the workspace
configuration again, and the missing-section hint from `effective_config(path)`,
the configuration at the path rather than the project's. Either, done once per
failed query, would be a configuration resolution per coordinate in a run
[§AR-resolver.3.1](AR-resolver.md#31-grund-show---batch-loads-once) loads once, and the breadcrumb's, the last to stay, resolved and
expanded every workspace config a second time in a read that had loaded them.
The load-count observer counts loader entries, so it sees none of these. The same
test-only feature therefore also records every configuration resolution, each
entry of `open()`, the one function that builds a `Run` ([§AR-config.1.5](AR-config.md#15-run-and-compiled)) and the
one `resolve_workspace_config` and `effective_config` both enter, to a log of its
own, so a test holds a refusal to as many resolutions as the same read makes
without its hint ([§AR-ci.3.3](AR-ci.md#33-test-only-observers)). The hint travels on the batch's failure record
beside its message; the JSON envelope does not print it, so it stays hint-free
([§FS-output-shapes.6.1](../functional-spec/FS-output-shapes.md#61-refs-resolver-rejections)).

##### 3.1.1.1 A refused `refs --from` source takes its format from the same context

`refs --from` refuses a source with the bytes `grund <ID>` prints for it
([§FS-refs.from](../functional-spec/FS-refs.md#from---from-lists-what-one-point-cites)), and its hint lines are built as above, from the context the run
loaded. The format it prints them in is `refs`' own ([§FS-refs.3](../functional-spec/FS-refs.md#3-outputs)): `--format`,
else the configured one ([§FS-config.3.6](../functional-spec/FS-config.md#36-output--report-format)). The configured one is the format that
same context renders in, the one the run's listing prints in. The core returns
it beside the refusal's hint lines, from the same context and where they are
built, and the CLI never resolves configuration again to choose it. A load that
fails before a context exists returns no format and needs none: its refusal is
`error: <message>`, exit `2`, in every format ([§FS-refs.4](../functional-spec/FS-refs.md#4-exit-codes)).

So a refused source renders in the format the run lists in. The CLI chose it
otherwise before, through `effective_config(path)`, and that is what this point
rules out. It was one more configuration resolution for every refused source
given no `--format`. It was also a `Discovery` resolution, which stops before a
scope inside a member is re-rooted onto it. In a member with no `grund.toml` of
its own, which runs on the canonical defaults ([§FS-scan.projects.discovery](../functional-spec/FS-scan.md#projectsdiscovery-the-nearest-config-decides)), under
a workspace root whose `[output] format` is `json`, it read the root's key, so the
refusal printed JSON where the same run listed in `text`. A test holds a refused
source, not found and invalid, given no `--format`, to as many resolutions as the
same command's success path and `grund <ID>`'s own refusal make ([§AR-ci.3.3](AR-ci.md#33-test-only-observers)).

### 3.2 `grund cover` drops no file

`grund cover` drops **no** file record: it is keyed by file, so every project
the loader returned contributes its scanned files ([§FS-workspace.8.6](../functional-spec/FS-workspace.md#86-grund-cover),
[§DF-cover-workspace-scope](../decisions/functional/DF-cover-workspace-scope.md#df-cover-workspace-scope-cover-indexes-the-whole-run-and-counts-cross-project-citations)). Without `--glob` each record holds every citation in
its file, qualified or not; with it, the one selection `refs --glob` reads
selects among the nested citations and keeps every record, an emptied one
included ([§FS-cover.globs](../functional-spec/FS-cover.md#globs---glob-keeps-the-citations-a-pattern-matches), [§DF-citation-site-queries](../decisions/functional/DF-citation-site-queries.md#df-citation-site-queries-a-coordinate-glob-selects-citation-sites-and---from-reads-what-a-point-cites)). That is the one command
where dropping a row is indistinguishable from a file having nothing to say,
so it is the one command whose consumer-end filter was a silent skip rather
than a scope choice, and the one whose filter stops at the citations. A file belongs to exactly one
project by the boundary rule ([§AR-workspace.6](AR-workspace.md#6-the-workspace-boundary)),
so the per-file index needs no merge step and the alias attached to each entry
is unambiguous.

It reaches the loader through `load_narrowable_workspace_context`, which takes
the workspace-aggregate arm only when `scope_is_config_root` and otherwise
returns the one narrowed project
([§FS-workspace.8.6](../functional-spec/FS-workspace.md#86-grund-cover)). Both
arms build the single-project context from one helper, so "single project"
cannot come to mean two things.

### 3.3 Two scopes, and which narrowness a narrow scope keeps

For `check`, `show`, `list` and `id` a `<path>` is the **report scope** — the set of files a finding or an
entry may be about — while the **resolution scope** they read stays the enclosing project's ordinary scope,
`[scan] include` plus every walked kind home, union the path ([§FS-scan.path](../functional-spec/FS-scan.md#path-what-a-path-argument-means), [§FS-scan.path.check](../functional-spec/FS-scan.md#pathcheck-check-reads-more-than-it-reports)). The four load through the one `Check` selection: the queries
through `load_reported_workspace_context`, which prints only the entries the report scope holds, and
`check`, which walks the resolution scope, runs every rule over the whole of it, and drops the diagnostics
anchored outside the report scope. Below a workspace root and outside every member, `check <dir>` is the
workspace run the root makes, its report narrowed by the same filter
([§FS-scan.projects.narrowed](../functional-spec/FS-scan.md#projectsnarrowed-a-path-below-the-config-root-loads-what-a-run-from-it-would-see)).

`refs`, in all three modes, loads through `load_classifying_workspace_context` with the same `Check`
selection. Operand resolution and compatible citation promotion read the selected project's declaration
catalog; the explicit path filters only reported sites ([§FS-scan.path.refs](../functional-spec/FS-scan.md#pathrefs-refs-scans-the-paths-tree)).
`reported_scope` supplies that filter: ID and glob modes use `reports_site`, which retains a site outside
the path when a stub under the path lends it ([§FS-declarations.stubs.target.5](../functional-spec/FS-declarations.md#stubstarget5-what-a-target-outside-the-include-gives-and-what-stays-unjudged)).
`refs --from` resolves its source as `show` does, but from this same classified context. Before applying
`reports_site`, it also requires `ScanScope::contains` for the site's actual file, dropping every site
whose file the path does not hold, lent or not ([§FS-refs.from](../functional-spec/FS-refs.md#from---from-lists-what-one-point-cites)).

ID completion still loads through the `Project` selection, so its walk is the path in one project, and
each project whole in a workspace run. Its candidates are bounded by `reported_scope`, as `list`'s
entries are: a candidate the path does not hold is dropped, unless a stub under the path stands for it
([§FS-completions.2](../functional-spec/FS-completions.md#2-internal-dynamic-helper), [§FS-declarations.stubs.target.5](../functional-spec/FS-declarations.md#stubstarget5-what-a-target-outside-the-include-gives-and-what-stays-unjudged)).

So "a scope narrower than the root has to stay narrow" is a statement about which **projects** a walk covers
and which **files** are reported. It is not a statement about which declarations resolution reads: widening
that set answers the question the caller asked rather than a wider one, because the caller asked whether their
path is clean and not whether it is self-contained. The narrowing that must stay is `cover`'s and
`scope_is_config_root`'s — a narrowed member run stays one project ([§FS-workspace.8.6](../functional-spec/FS-workspace.md#86-grund-cover)) — and the
two are kept at visibly different stages so neither drifts into the other: `retain_findings_in_scope` narrows
the scan result before any rule runs, which is what `--full` additivity needs ([§FS-check.1.3](../functional-spec/FS-check.md#13-the-full-tree-scope---full)), and the
path filter narrows the report after every rule has run.

### 3.4 `grund config show` prints from the one configuration it resolved

`grund config show` reads no findings, so it loads no workspace context. It
resolves the configuration at its path once, through `effective_config`, and
builds everything it prints from the `Config` that resolution returns
([§FS-config.4.2](../functional-spec/FS-config.md#42-grund-config-show-path)): the `warning:` lines, the v1 spelling, and the v2 spelling,
which `Project::v2_toml` renders ([§AR-config.7.4](AR-config.md#74-writing-it-back)) from the `Project` that same
`Config` was built from. So on a standalone project, v1 or v2, it resolves
configuration once, as often as `grund list` does there.

This is what [§AR-resolver.3.1.1](AR-resolver.md#311-a-batch-builds-every-hint-from-its-one-context) holds a hint to, held of everything one command
prints: it is built from the configuration the command resolved, never from a
second resolution of the same path. The point names `config show` alone. A
command held to the same rule later is named here beside it, rather than this
point claiming every command.

The command built the v2 spelling otherwise before, and that is what this point
rules out. It asked `effective_project(path)` for the `Project`, and that is
`effective_config(path)` again: a second discovery, read, parse and validation
of the same `grund.toml`, on v1 as on v2, where a v1 project's answer is no v2
spelling at all. The `Config` façade keeps its `Project` inside the core, and
the list [§AR-config.5](AR-config.md#5-the-config-façade-and-the-list-that-only-shrinks) holds only shrinks, so the CLI asks a core function over
the `Config` it already holds for the spelling, as it asks `config_warnings` for
the `warning:` lines, rather than widening the façade. `effective_project` stays
published for an embedder, which holds no `Config`. The configuration-resolution
observer counts every entry of `open()` ([§AR-ci.3.3](AR-ci.md#33-test-only-observers)), so a test holds `config
show`, on a v1 project and on a v2 one, to as many resolutions as `grund list`
makes on each.

### 3.5 `grund fmt` with several paths loads once

`grund fmt a b …` is one consumer invocation, as `show --batch` is
([§AR-resolver.3.1](AR-resolver.md#31-grund-show---batch-loads-once)), and never a loop around the one-path formatter: one
run over the union of its paths ([§FS-fmt.1.1](../functional-spec/FS-fmt.md#11-several-paths-are-one-run-over-their-union)). The CLI collects the paths into
`FmtOpts.paths`. The engine (`api/fmt.rs`) first refuses a path that names
nothing, in the order given; then it resolves each distinct config the paths
walk up to exactly once, classifies every path against the config it resolved
to, and compares the contexts ([§FS-cli.3.2](../functional-spec/FS-cli.md#32-at-most-one-path)). `open()` walks the member globs to
apply the workspace boundary ([§AR-workspace.6](AR-workspace.md#6-the-workspace-boundary)), so 52 paths in one member
resolve that member's config once, not 52 times and once more inside the load.
Where the contexts match, the engine enters the load once, through
`load_resolved_workspace_context` with the config it already resolved, never
through `load_workspace_context`, which resolves it again — the second
resolution [§AR-resolver.3.1.1](AR-resolver.md#311-a-batch-builds-every-hint-from-its-one-context) rules out for a batch's hints.

The walk stays in `writers/fmt_tree.rs`'s `plan_tree`. The existing walker runs
once per path over that path's own subtree; the files are merged, deduplicated
by canonical path, and sorted with the walker's own `sort_paths`, so the merged
walk does not depend on the order the paths came in, and a file two paths reach
under two names keeps the lexicographically first, as one walk keeps it. One
`CompleteScan` proves the declaration set, `settle_headings` settles the
headings of every file of the union, and one `TreePlan` holds every edit, the
same plan previewed or written ([§FS-fmt.7.3](../functional-spec/FS-fmt.md#73-preview-equivalence), [§FS-fmt.7.4](../functional-spec/FS-fmt.md#74-no-write-without-a-complete-model)). A path that names the
config root sends the run down the existing whole-project arm. The report base
is computed where discovery computes it: each path's one-path base
(`cli_base_of`) is reduced to the deepest directory containing all of them
([§FS-cli.3.4](../functional-spec/FS-cli.md#34---path-base--where-report-paths-are-spelled-from)).

The three observers of [§AR-ci.3.3](AR-ci.md#33-test-only-observers) hold it. For 1, 2 and 52 named files a
run makes exactly one workspace load and as many configuration resolutions as
the one-path run makes; a one-file run still reads every file of its project,
which is the complete-model guard of [§FS-fmt.7.4](../functional-spec/FS-fmt.md#74-no-write-without-a-complete-model), and each added file costs at
most two more reads, never a project's worth.

## 4. The shorthand a whole run's catalog resolves

Recognizing a number-only shorthand is lexical, and stays in the grammar: the
shape a token wears, the "same kind, same number" candidate rule, and the index
a pass builds out of one declaration set so it pays one walk instead of one per
site ([§AR-system.2.1](README.md#21-grammar), [§FS-check.1.2](../functional-spec/FS-check.md#12-the-number-only-shorthand)). Resolving one lands here wherever the
answer needs more than the project the token sits in.

- **`§<alias>/FS-042` has no local grammar to expand it with.** A per-project
  scan sees only its own declarations, so the cross-namespace half of the rule
  runs once every project has been loaded, against the declaration set of the
  project the alias names ([§FS-workspace.1](../functional-spec/FS-workspace.md#1-citation-syntax), [§AR-scanner.2.6](AR-scanner.md#26-number-only-shorthand-citations)). The unqualified
  half stays inside each project's own walk, because there the token and the
  declarations it could name belong to one project.
- **What `fmt` writes in its place** is the *target's* canonical form — rendered
  under the target's `[id] format`, sectioned with the target's separator, and
  gated by the target's `[reference] shorthand` policy, because a workspace may
  mix all three ([§FS-fmt.2.4](../functional-spec/FS-fmt.md#24-shorthand-to-canonical), [§FS-workspace.8.5](../functional-spec/FS-workspace.md#85-grund-fmt---cross-refs)). The per-walk index that
  answers it, this project's declarations plus one per alias, is built here for
  the same reason.
- **What an editor offers** for a shorthand being typed is that same expansion
  asked of a list of declared IDs ([§FS-lsp.1.4](../functional-spec/FS-lsp.md#14-live-trigger-transform)), so the on-type edit and
  `grund fmt` cannot disagree about what resolves.

What is *not* here is the finding a shorthand site earns. Unique, ambiguous or
unknown is a verdict, and a verdict is the checker's ([§FS-check.3.13](../functional-spec/FS-check.md#313-number-only-shorthand-citation),
[§AR-checker.2.12](../../crates/grund-core/src/checker/report.rs)): it reads the candidate set downward out of the grammar's
index, and which project to read it in out of section 1.

## 5. A stub's sections, where the walk did not reach its target

A stub stands for its target's declaration, so a citation of one of its sections
resolves where the target declares that section, scanned or not
([§FS-check.3.2](../functional-spec/FS-check.md#32-missing-section)). Where the walk reached the target, the target's record is among
the `Catalog`. Where it did not, the only record of the ID the walk holds is the stub,
which has no sections of its own, and a lookup that stopped at the walk's records
would report a section the target plainly declares. It does not stop there, and it
reads nothing: the scanner already put the target through its own pass when it
reached the stub's verdict, and kept the target's records of the ID on the stub
([§AR-scanner.4.6](AR-scanner.md#46-a-stubs-home-is-recorded-once-after-the-walk)). The declaration a stub stands for is one of those records, paired by
`paired_declarations` ([§FS-declarations.stubs.verdict](../functional-spec/FS-declarations.md#stubsverdict-one-verdict-per-stub-reached-once-per-scan)), so `show` slices its body out of the record `check` resolves its
sections against, and the two count one section set ([§FS-show.2.2.2](../functional-spec/FS-show.md#222-ambiguous-section)).

`section_resolves` in `model/stub_resolution.rs` is the one test. Every reader in `check` asks it: the
missing-section finding ([§AR-checker.2.4](../../crates/grund-core/src/checker/report.rs)), the `grund fmt --write` clause that
finding carries ([§FS-check.3.24](../functional-spec/FS-check.md#324-declaration-local-section-citation)), the escape a local section citation offers in
place of a full citation of a section its owner lacks ([§FS-check.3.24](../functional-spec/FS-check.md#324-declaration-local-section-citation)), the bare
index entry the index rule admits ([§FS-check.3.17](../functional-spec/FS-check.md#317-index-entry-is-not-a-link)), the local-section expansion
`fmt` writes ([§FS-fmt.2.4.6](../functional-spec/FS-fmt.md#246-an-absent-target-section-withholds-this-rewrite-and-only-this-one)), and the `cites` fact a rule reads ([§FS-rules.5.1](../functional-spec/FS-rules.md#51-facts-and-identity)).
Where no recorded declaration holds the path, it answers from the ID's one
declaration where a stub stands for it: the target's record of it. A broken stub
pairs with no record and gains no section, and an ID with more than one declaration
lends none, as `show` refuses it ([§FS-show.2.3](../functional-spec/FS-show.md#23-source-declarations-in-code-and-doc-comments), [§FS-show.2.2.1](../functional-spec/FS-show.md#221-ambiguous-id)). The rule adapter mints every declaration's chapters as nodes from the record it is
paired with, the target's in place of the stub, so the fact's target is the chapter the
citation names, as on the scanned tree, and those chapters are a rule's subjects and are
counted ([§FS-declarations.stubs.target.5](../functional-spec/FS-declarations.md#stubstarget5-what-a-target-outside-the-include-gives-and-what-stays-unjudged), [§AR-rules.3](AR-rules.md#3-rulefacts)).

The other readers take the same declarations. A value binding compares against the
record of its ID's one declaration, the target's in place of the stub, so a mismatch
names the target's line ([§FS-values.5.1](../functional-spec/FS-values.md#51-resolve-before-comparison)); the value authority a malformed binding is
refused by, and that `fmt --cross-refs` protects, is read off every declaration's record,
in the one predicate both share ([§FS-values.3.1.1](../functional-spec/FS-values.md#311-invalid-attempts-and-non-attempts), [§FS-values.8](../functional-spec/FS-values.md#8-formatting-stability)). So is the heading
a link anchors on, the declaration's own for a bare ID as much as a `.<section>`'s:
`fmt --cross-refs` reads it out of the one declaration's record, the one `show` anchors on,
not off the stub's title-less line ([§FS-fmt.6.2.1.1](../functional-spec/FS-fmt.md#6211-through-a-stub-the-declarations-heading-is-the-targets)), and a heading that record
leaves out of the body gives a section no anchor ([§FS-fmt.6.4](../functional-spec/FS-fmt.md#64-what-is-never-wrapped)). The size catalog
of `list --size` measures each declaration's record, so a healthy stub whose target
the walk missed is measured at the target's declaration, with its sections, and a target declaring the
ID twice at both ([§FS-list.3.4](../functional-spec/FS-list.md#34---size--per-coordinate-lead-and-full-body-measurements)). `check`'s lead budget does not: it judges
scanned sites only ([§FS-declarations.checks.oversized-lead](../functional-spec/FS-declarations.md#checksoversized-lead-oversized-lead-opt-in)).

Nothing here is read after the scan, so nothing here keeps slots, observes an
input, or carries the editor's text: the one read of a target, its observation
([§FS-check.6.1](../functional-spec/FS-check.md#61-change-detection)) and the overlays it takes ([§FS-lsp.1.1](../functional-spec/FS-lsp.md#11-diagnostics)) are the scanner's
([§AR-scanner.4.6](AR-scanner.md#46-a-stubs-home-is-recorded-once-after-the-walk)). A `--full` run narrows its findings after the scan
([§AR-resolver.3.3](AR-resolver.md#33-two-scopes-and-which-narrowness-a-narrow-scope-keeps)), which changes nothing a stub's verdict holds.

## 6. A link target is handed presentation

`markdown_link_target(from, id, section, &Presentation, frame, catalog)` in
`resolver/link_targets.rs` stays the one function that builds the canonical link
target a citation's ID resolves to ([§FS-fmt.6.2](../functional-spec/FS-fmt.md#62-form)). The anchor profile is
presentation's, so it is passed in as that record; the root and the grammar come
from the run's frame, and the declaration from the verdict the scan recorded on each stub
([§AR-scanner.4.6](AR-scanner.md#46-a-stubs-home-is-recorded-once-after-the-walk)), so it reads no file and is handed no schema. It is one of the two
places below the writers that name `Presentation` ([§AR-system.4](README.md#4-dependency-direction)). The checker never
calls it: the canonical target of an index entry reaches the checker already built,
as `Expected` ([§AR-checker.1.3](../../crates/grund-core/src/checker/report.rs)), so an anchor-format change moves a drift comparison
through bytes and no index verdict through a setting.

## mount: The mount layer loads each mounted tree once and grafts it

A mounted root ([§FS-remote-projects.mount.rule](../functional-spec/FS-remote-projects.md#mountrule-a-mounted-root-resolves-natively-and-is-shown-under-its-alias)) is loaded here, in `resolver/mount.rs`,
and nowhere else. `load_workspace_projects` hands every root it loads, the run's own and
each mounted one, to `load_projects_with` with one `MountLoader` for the run. After a root's
tree is expanded and before any of its scans, the loader loads each mount edge the root's run
carries: from its memo, keyed by the target's canonical root, when the run already reached that
tree ([§FS-imports.graph.diamond](../functional-spec/FS-imports.md#graphdiamond-one-tree-reached-under-two-alias-paths)), and otherwise from the target's own config at exactly its
root, marked as mounted so its walk reads only its own ignore files ([§AR-scanner.1.1](AR-scanner.md#11-respecting-gitignore-and-friends)) and its
expansion climbs no claim above it, then loaded by the same function as its own outermost
root. The canonical roots the current edge was reached through are a stack on the loader, and
an edge whose root is already on it closes the cycle [§FS-imports.graph.cycle](../functional-spec/FS-imports.md#graphcycle-a-cycle-is-a-config-error) refuses.

The loader is also where a target's own config is first read, so the two failures only that
read can see are its ([§FS-imports.failures](../functional-spec/FS-imports.md#failures-config-failures)). The target's `project_name` is held to the import's
`project` before anything below the target is loaded, at the `project` line of the config that
declares the import, and again on every memo hit, since each edge expects a name of its own. A
refusal inside the target's tree keeps the target's own `error:` line and gains one `note:`
line naming the alias path the run spells the target with and the table that reached it; a
cycle, whose chain already names every import, and a refusal a deeper import already noted,
pass through as they are. What config text and a canonical path can answer is refused earlier,
at expansion ([§AR-workspace.imports](AR-workspace.md#imports-an-import-is-a-mount-edge-expansion-hands-the-resolver)).

The graft is the one place an identity is mapped. Each native project is cloned under the
mount's alias path: the native root alias, or a standalone target's empty one, becomes the
mount alias, every other alias path gains the mount alias in front, and every namespace its
citations, escaped citations, value bindings and deferred legacy candidates name is mapped the
same way. Grafted projects follow the root's own projects in alias order, and their grammars
join the scan targets, so a consumer's qualified citation into a mount is parsed with the
target's grammar inline ([§AR-workspace.2](AR-workspace.md#2-single-citation-grammar)). Every reader downstream sees one more loaded
project: [§AR-resolver.1](AR-resolver.md#1-the-resolver-one-function), `show`, `list`, `refs`, `cover` and the writers resolve through it
unchanged.

Three facts ride on a grafted project, `WorkspaceProject::mount`, and only these readers ask
them. Its findings are suppressed: `check` and the run's cautions skip it
([§FS-imports.findings](../functional-spec/FS-imports.md#findings-dependency-findings-are-suppressed-consumer-citations-are-not)), and the writers plan nothing in it ([§FS-imports.writes](../functional-spec/FS-imports.md#writes-the-consumer-writes-only-its-own-files)). Its tree's
canonical alias path, the fewest segments and then the first in byte order, with an ordinary
project of the run owning its tree outright, is the one copy `refs`, `cover` and `list`'s
counts report a site under, and `refs` takes either alias path of one tree as that tree
([§FS-imports.graph.diamond](../functional-spec/FS-imports.md#graphdiamond-one-tree-reached-under-two-alias-paths)). And the inverse of the map is kept for the one field that spells a
citation as its file wrote it, the `id` of `cover` and `refs` ([§FS-workspace.8.6.4](../functional-spec/FS-workspace.md#864-the-rendered-id-says-what-the-token-says)). The roots
the run mounted travel on its display, so a file below one is spelled from the report base
with `..` ([§FS-imports.paths](../functional-spec/FS-imports.md#paths-imported-files-are-reported-where-they-are)).
