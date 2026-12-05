# Examples

Self-contained mini-repos demonstrating each ID scheme `grund` supports.
Each subfolder is shaped like an `tests/e2e/cases/<name>/` directory — `repo/`
holds the fixture, and `expected.exit`/`expected.stdout`/`expected.stderr`
record the contract — so each example doubles as a regression fixture.
The e2e test runner also runs `grund <repo>` against every example on `cargo
test`, so the snippets below cannot drift from what the tool actually does.

Examples are maintained as user-facing walkthroughs for canonical `grund`
workflows, per [FS-examples](../docs/functional-spec/FS-examples.md).
Each example README should name the use-case it teaches, show the command to
run, explain the expected output, and call out the practical trade-offs.
Runnable examples share the same golden-output runner as `tests/e2e/cases/`; the
examples tree should not grow a parallel test harness.

## ID schemes

| Folder                                                       | `[id] format`             | Example IDs                |
|--------------------------------------------------------------|---------------------------|----------------------------|
| [`scheme-numbered-slug/`](scheme-numbered-slug/)             | `{kind}-{number}-{slug}`  | `FS-001-login`             |
| [`scheme-numbered/`](scheme-numbered/)                       | `{kind}-{number}`         | `RFC-001`, `FS-002`        |
| [`scheme-slug/`](scheme-slug/)                               | `{kind}-{slug}`           | `FS-login`, `AR-event-bus` |

Each subfolder's `README.md` lists the trade-offs for that scheme. The
[structure guide](../docs/user-facing/structure.md)
summarizes when to reach for each.

## Workflows

| Folder                                                       | Use-case                                                 |
|--------------------------------------------------------------|----------------------------------------------------------|
| [`quickstart/`](quickstart/) | Declare a login requirement with a named section, cite it from code, retrieve it, then break and repair the citation ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases)) |
| [`refs-unused/`](refs-unused/) | Asking `grund refs` about a declaration nothing cites: the empty answer's note names `grund list --unused`, which lists every such declaration in one call ([§FS-refs.2.1.1](../docs/functional-spec/FS-refs.md#211-a-declared-id-nothing-cites-points-at-list---unused)) |
| [`downstream-citers/`](downstream-citers/) | Keeping points a closed downstream repository cites guarded by the open project's own `check`: the downstream's `cover --format json` keeps the unresolved alias, the upstream commits a generated page of those citations, and deleting a listed point is refused at the page ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases)) |
| [`review-checklist/`](review-checklist/) | Reviewing a checklist with coordinate globs: count its points, read their bodies in one scan, then name the points a changed line range touched ([§FS-coordinate-globs](../docs/functional-spec/FS-coordinate-globs.md#fs-coordinate-globs-a-coordinate-glob-selects-catalog-coordinates-by-pattern)) |
| [`coordinate-spans/`](coordinate-spans/) | Joining a range of lines to the points whose source holds it: one `list --size --format json` call gives each declaration's and section's `line` and `end_line`, and `cover --lines` shows where a point's owner run is narrower than its span ([§FS-list.3.4.span](../docs/functional-spec/FS-list.md#34span-where-each-rows-site-ends)) |
| [`traceability/`](traceability/) | A V-model requirements trace: one kind per level with a checked parent link, the verification method as a closed field, shared limits as values, inbound rules that every requirement is realized and verified, and the trace matrix from `grund refs --glob` ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-rules.3.4](../docs/functional-spec/FS-rules.md#34-inbound-citation-count-and-prohibition), [§FS-refs.globs](../docs/functional-spec/FS-refs.md#globs---glob-lists-who-cites-a-set)) |
| [`init-template-none/`](init-template-none/) | Setting up a repository that declares its own kinds with `grund init --template=none` ([§FS-init.1.6](../docs/functional-spec/FS-init.md#16-templates)) |
| [`workspace/`](workspace/)                                   | Cross-project citation in a monorepo ([§FS-workspace](../docs/functional-spec/FS-workspace.md#fs-workspace-grund-validates-cross-project-citations-in-a-workspace)) |
| [`workspace-optional-member/`](workspace-optional-member/) | A checkout without one of the workspace's `optional_members`: `check` warns what it did not cover, and `init --check` keeps each block's member list and passes ([§FS-init.2.3.4](../docs/functional-spec/FS-init.md#234-managed-block-content-sections)) |
| [`sibling-imports/`](sibling-imports/) | Citing a neighbour the build places beside the repository, with no config above both: the consumer's own import table, run with the consumer's path, and the one warning that says the neighbour is read live ([§FS-imports](../docs/functional-spec/FS-imports.md#fs-imports-a-project-cites-a-sibling-project-its-build-places-beside-it-read-live-from-that-tree)) |
| [`workspace-mixed-versions/`](workspace-mixed-versions/) | A version-2 root with a version-1 member: one caution, naming the member to migrate ([§FS-check.checks.config-version-1](../docs/functional-spec/FS-check.md#checksconfig-version-1-a-config-file-read-as-version-1)) |
| [`workspace-isolated-member/`](workspace-isolated-member/) | One member that cites no other project: its own config closes its citation default and lists its own targets, so the run from the root refuses its citations of a sibling, and the two costs of doing so ([§FS-config.3.9.3](../docs/functional-spec/FS-config.md#393-alias-matching)) |
| [`rules/`](rules/)                                           | Controlled-English rules over declarations, named chapters, and citations, including per-target `at most once` and its numeric-one refusal ([§FS-rules](../docs/functional-spec/FS-rules.md#fs-rules-grounded-declarations-state-and-enforce-chapter-rules)) |
| [`adr-arc42/`](adr-arc42/) | Architecture decision records beside an arc42 document: a closed ADR kind with Nygard's four statuses and adr-tools' sections in order, a superseded record that must name its successor, arc42 chapter 9 as the kind's index, quality scenarios that must cite their goal, and the decision log read with `grund list --selector` ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-fields](../docs/functional-spec/FS-fields.md#fs-fields-a-v2-kind-states-the-shape-of-its-declarations-and-check-holds-every-declaration-to-it), [§FS-check.3.18](../docs/functional-spec/FS-check.md#318-declaration-missing-from-its-kinds-index)) |
| [`rule-field-value/`](rule-field-value/) | A rule over only the declarations whose scalar field holds one value: `Each SWR whose verification is Test must be cited by at least one TC.`, as a trial sentence, a declared rule and a selector ([§FS-rules.2.2](../docs/functional-spec/FS-rules.md#22-a-whose-clause-selects-on-a-scalar-fields-value)) |
| [`config-explain/`](config-explain/) | Asking the installed grund what a key or a check code means, in the project's config version: the index, a key, a code, and a table from the other version ([§FS-config-explain](../docs/functional-spec/FS-config-explain.md#fs-config-explain-grund-config-explain-answers-from-the-installed-binary-and-in-the-version-the-projects-config-is-read-as-what-any-key-accepts-and-means-and-what-any-check-code-means-and-what-turns-it-on)) |
| [`schema/`](schema/)                                         | What a repository is held to, read from its configuration alone: kinds, places, fields, grounding and citation directions ([§FS-schema](../docs/functional-spec/FS-schema.md#fs-schema-grund-schema-shows-what-a-repository-is-held-to-read-from-its-configuration-alone)) |
| [`rust-rfc/`](rust-rfc/) | The Rust RFC template: its nine sections as an ordered chain of fields in a closed kind, a crate and its tests citing the sections they implement, and the guidance `grund init` writes for an agent drafting an RFC ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-fields.order](../docs/functional-spec/FS-fields.md#order-order), [§FS-init.2.3.5](../docs/functional-spec/FS-init.md#235-citation-directions)) |
| [`openspec/`](openspec/) | OpenSpec living specs and change deltas: requirements and scenarios as named sections, a delta's four operations as fields, four edits of which three are refused, and the archived change reporting every citation it strands ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-fields](../docs/functional-spec/FS-fields.md#fs-fields-a-v2-kind-states-the-shape-of-its-declarations-and-check-holds-every-declaration-to-it), [§FS-section-lock](../docs/functional-spec/FS-section-lock.md#fs-section-lock-a-cited-relative-or-mixed-section-keeps-its-text-or-check-says-where-the-text-went)) |
| [`fields/`](fields/)                                         | A version-2 kind's chapters declared as fields: order, titles, scalar values and closed kinds ([§FS-fields](../docs/functional-spec/FS-fields.md#fs-fields-a-v2-kind-states-the-shape-of-its-declarations-and-check-holds-every-declaration-to-it)) |
| [`sources/`](sources/)                                       | A version-2 project's languages: a remapped suffix, a language of its own, an excluded glob, and declarations only in doc comments ([§FS-config-v2.schema.sources](../docs/functional-spec/FS-config-v2.md#schemasources-schemasources)) |
| [`fenced-citations/`](fenced-citations/) | A Mermaid diagram inline in Markdown whose labels cite the components they draw: `[schema.sources] fenced` reads that fence's citations, so a dangling label is caught and a cited declaration is not reported unused, while every other fence stays an illustration ([§FS-config-v2.schema.sources.fenced](../docs/functional-spec/FS-config-v2.md#schemasourcesfenced-fenced-names-the-fences-whose-citations-are-read)) |
| [`places/`](places/)                                         | A version-2 kind in two folders, a listed file and a nested folder deciding which row owns a file, and `code` with places drawn as the complement ([§FS-config-v2.schema.places.ownership](../docs/functional-spec/FS-config-v2.md#schemaplacesownership-a-listed-file-then-the-deepest-folder)) |
| [`spec-kit/`](spec-kit/) | GitHub Spec Kit: the plan's Constitution Check as a rule citing every principle, the templates' chapters as fields, each `FR-`, `SC-` and user story a section of its own spec, and the citers of one requirement with `grund refs` ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-rules.3.3](../docs/functional-spec/FS-rules.md#33-per-target-coverage), [§FS-refs](../docs/functional-spec/FS-refs.md#fs-refs-grund-lists-every-citation-of-an-id)) |
| [`migrate/`](migrate/) | Moving a version-1 config to version 2: the preview that refuses and names its repairs, then the candidate after them ([§FS-config-migrate](../docs/functional-spec/FS-config-migrate.md#fs-config-migrate-grund-config-migrate---to-2-shows-the-version-2-file-that-means-what-a-version-1-config-means-and-writes-it-only-when-asked-and-only-when-it-does)) |
| [`scoped-guidance/`](scoped-guidance/) | A version-2 project's guidance written into the `AGENTS.md` above each kind's places, with the root block pointing to it ([§FS-init.2.3.5](../docs/functional-spec/FS-init.md#235-citation-directions)) |
| [`front-matter/`](front-matter/) | Keeping a document's relationships in YAML front matter: a `#` comment there declares nothing, its citations count for the file's first declaration in `refs --from` and a rule ([§FS-check.1.1.5.2](../docs/functional-spec/FS-check.md#1152-front-matter-holds-no-heading)), and a kind that declares the front-matter field holds its keys to a shape ([§FS-fields.front-matter](../docs/functional-spec/FS-fields.md#front-matter-front-matter-is-a-field)) |
| [`kiro/`](kiro/) | Kiro specs: each acceptance criterion a citable section, each `_Requirements:` reference and test tag a citation, the section lock catching a renumbered criterion, and one criterion traced through design, tasks, code and tests with `grund refs` ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-section-lock](../docs/functional-spec/FS-section-lock.md#fs-section-lock-a-cited-relative-or-mixed-section-keeps-its-text-or-check-says-where-the-text-went), [§FS-refs](../docs/functional-spec/FS-refs.md#fs-refs-grund-lists-every-citation-of-an-id)) |
| [`authored-citations/`](authored-citations/) | A citation in every link form its author writes, left as written by `fmt` and still checked, and a citation-only image in a kind's index, which is no entry ([§FS-citations.wrap.enclosing.shape](../docs/functional-spec/FS-citations.md#wrapenclosingshape-which-links-enclose)) |
| [`relative-sections/`](relative-sections/)                   | Relative section headings and the full path each resolves to ([§FS-declarations.section.relative](../docs/functional-spec/FS-declarations.md#sectionrelative-a-heading-may-write-only-the-component-it-adds)) |
| [`fmt-reporting/`](fmt-reporting/) | Reading `grund fmt`'s preview and write report mid-rename: every kind a line gets, the write's totals, and the lock files it deletes and creates ([§FS-fmt.3.5](../docs/functional-spec/FS-fmt.md#35-the-dry-run-report), [§FS-section-lock.write.report](../docs/functional-spec/FS-section-lock.md#writereport-what-fmt-reports)) |
| [`fmt-multiple-paths/`](fmt-multiple-paths/) | Formatting exactly the files a change touched: several paths are one run over their union, an unselected dirty neighbour keeps its rewrite, and paths in two projects are refused ([§FS-fmt.1.1](../docs/functional-spec/FS-fmt.md#11-several-paths-are-one-run-over-their-union), [§FS-cli.3.2](../docs/functional-spec/FS-cli.md#32-at-most-one-path)) |
| [`relative-sections-lock/`](relative-sections-lock/)         | The committed section lock catching a cited relative section it does not record ([§FS-section-lock](../docs/functional-spec/FS-section-lock.md#fs-section-lock-a-cited-relative-or-mixed-section-keeps-its-text-or-check-says-where-the-text-went)) |
| [`values/`](values/)                                         | Markdown/JSON value declarations and explicit consistency bindings ([§FS-values](../docs/functional-spec/FS-values.md#fs-values-opted-in-kinds-bind-authored-components-to-one-declared-value)) |
| [`external-tickets/`](external-tickets/)                     | Explicitly materialized external facts resolved from committed snapshots ([§FS-fetch](../docs/functional-spec/FS-fetch.md#fs-fetch-grund-materializes-one-external-fact-snapshot)) |
| [`cochange/`](cochange/) | Opt-in Git/CI evidence of related spec and test edits ([§FS-cochange-recipe.examples](../docs/functional-spec/FS-cochange-recipe.md#examples-maintained-walkthrough-tests-and-opt-in-guidance)) |
| [`rfc/`](rfc/) | An Internet-Draft in RFC style: sections cited by the number xml2rfc prints, the required Security and IANA Considerations as fields, published RFCs as snapshots of their section maps, and code comments that cite the sections they implement ([§FS-examples.2](../docs/functional-spec/FS-examples.md#2-canonical-use-cases), [§FS-fields](../docs/functional-spec/FS-fields.md#fs-fields-a-v2-kind-states-the-shape-of-its-declarations-and-check-holds-every-declaration-to-it), [§FS-config.3.3](../docs/functional-spec/FS-config.md#33-section-paths--arbitrary-nesting-depth)) |

The [Python API workflow](python-api/) embeds the same engine using a local
extension installation ([§FS-distribution.3.3.7](../docs/functional-spec/FS-distribution.md#337-interpreters-source-installs-and-typing)); its native acceptance
coverage is in the shared binding corpus.

## Run an example

The [Node API consumer](node-api/) is tested through a fresh packed-package
installation ([§FS-distribution.3.2](../docs/functional-spec/FS-distribution.md#32-node-grund-cli-npm-package));
follow its README and the [Node guide](../docs/user-facing/node-api.md).
Its consumer capture uses the existing json-report fixture.

From the repo root, with a built `grund` binary on `$PATH` (or invoked
via `cargo run --`):

```bash
grund examples/scheme-slug/repo
echo $?    # 0
```

A passing scheme prints `success` on stdout and exits 0.
