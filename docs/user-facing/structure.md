# The structure that gets cited

Every fact has a stable ID. The default kinds, all configurable — `*` marks a *place* rather than an ID namespace (`citable = false`: a home, a title and citation rules, no declarations), which is what a test is, and what any directory an agent must be told about can be. See [Citation directions](../user-facing/citation-directions.md) for the complete `[rules.citations]` grammar and its rendered examples:

A tree with no `grund.toml` is checked with legacy built-in defaults: numbered
`{kind}-{number}-{slug}` IDs and the kinds in this table, without `REQ`. Run
`grund init` first to write the version-2 config this guide describes.

Repositories can also declare controlled-English constraints over declarations,
named chapters, and citations. The [chapter-rules guide](../user-facing/rules.md)
lists every accepted sentence and refusal rewrite; the runnable
[`examples/rules/`](../../examples/rules/) repository demonstrates the findings and
deduplication behavior ([§FS-rules](../functional-spec/FS-rules.md#fs-rules-grounded-declarations-state-and-enforce-chapter-rules)).
A version-2 kind can declare its chapters as fields — their order, titles and
allowed values, and whether anything else may appear — in the [fields guide](../user-facing/fields.md), with the runnable [`examples/fields/`](../../examples/fields/) ([§FS-fields](../functional-spec/FS-fields.md#fs-fields-a-v2-kind-states-the-shape-of-its-declarations-and-check-holds-every-declaration-to-it)).
A version-2 row may list several places — `folders = ["docs/spec/core", "docs/spec/plugins"]` — and
places may nest: a file listed in a row's `files` is that row's, otherwise the deepest folder
holding it decides, and a file in no place is `code`'s. Each folder of a kind keeps its own index.
The runnable [`examples/places/`](../../examples/places/) shows all three
([§FS-config-v2.schema.places.ownership](../functional-spec/FS-config-v2.md#schemaplacesownership-a-listed-file-then-the-deepest-folder)).
A place is a path from the config root, not a pattern: `files = ["specs/*/spec.md"]` names
nothing, and a missing place is quiet, so what you see is each citation of the kind reported as
`unknown reference <ID>; no place of kind <KIND> exists: specs/*/spec.md (grund.toml:4)`, with a
reminder to list each file or name the folder
([§FS-check.3.1](../functional-spec/FS-check.md#31-dangling-citation)).

| Kind | What it is | Where it lives |
| --- | --- | --- |
| `GRUND` | Why: project motivation | `docs/grund.md` (one declaration, all of it inline) |
| `GOAL` | Where: project direction and outcomes | `docs/goals.md` (one file, all goals inline) |
| `FS` | What: behavior, requirements, and constraints | `docs/functional-spec/` ([§DF-fs-home-lands-in-0-19](../decisions/functional/DF-fs-home-lands-in-0-19.md#df-fs-home-lands-in-0-19-the-built-in-fs-home-is-docsfunctional-spec-from-0190)) |
| `REQ` † | Hard requirements: what the project must never break | `docs/requirements/` |
| `AR` | How: high-level implementation, structure, and design | `docs/architecture/` — **or inline in a class / module doc-comment** |
| `DF` | product behavior decisions and tradeoffs | `docs/decisions/functional/` (append-only) |
| `DA` | architecture decisions and tradeoffs | `docs/decisions/architectural/` (append-only) |
| `RM`   | planned milestones and sequencing           | `docs/roadmap.md`                              |
| `e2e` * / `integration` * | proof: the spec as a user sees it, and the parts fitting as designed | `tests/e2e/`, `tests/integration/` |

† `REQ` is declared by the config `grund init` writes ([§FS-init.2.4.3](../functional-spec/FS-init.md#243-every-written-key-differs-from-its-default)). A version-2 config with no `[schema.kinds]` has no kinds; a tree without a config instead uses the legacy defaults described above. Before grund 0.19.0 a project with no config homed `FS` in `requirements.md`; such a project now runs `grund init` to write a config that keeps it there, or moves its declarations into `docs/functional-spec/` ([§FS-config.3.4.4](../functional-spec/FS-config.md#344-the-default-kinds)).


**ID format:**

```plaintext
     ┌─────────────────── citation ───────────────────┐
            ┌───────────── ID ───────────────┐
  [§] [alias /] KIND - [number -] slug [.section]
   │     │        │       │         │       │
   │     │        │       │         │       └─ section: .3, .3.1, .format
   │     │        │       │         └───────── slug: [a-z0-9][a-z0-9-]*
   │     │        │       └─────────────────── optional ordinal (e.g., 001)
   │     │        └─────────────────────────── kind: FS, AR, … or your own
   │     └──────────────────────────────────── alias: root, api, …
   └────────────────────────────────────────── citation marker
```

Two schemes are supported. `[schema] id_format` selects the repository default
and `[schema.kinds.<KIND>] id_format` can override one kind, so configured
per-kind mixing is supported
([§FS-config.3.2](../functional-spec/FS-config.md#32-id--id-grammar)). Each
scheme has a runnable tiny repo under [`examples/`](../../examples/), maintained as a
detailed walkthrough for canonical user workflows
([§FS-examples](../functional-spec/FS-examples.md#fs-examples-examples-teach-canonical-user-workflows)).

| Scheme                                     | Example             | Benefit                                                                                                          | Trade-off                                                                |
|--------------------------------------------|---------------------|------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------|
| `{kind}-{number}` (RFC-style)              | `FS-014`            | Maximally stable — no slug to drift. Familiar from RFCs/PEPs/JEPs/ADRs.                                          | Opaque at the call site: `<§>FS-014` tells you nothing without resolving it. |
| `{kind}-{slug}` *(default)*      | `FS-user-login`     | Self-describing — reads like English in prose and code. No number to allocate.                                   | Renaming a slug rewrites every citation. Slug must be unique per kind.   |

Rule of thumb: pick `{kind}-{slug}` until rename churn or ID count starts to hurt; switch to `{kind}-{number}-{slug}` when it does.

Changing that setting does not strand declarations already committed under an
older shape: their exact written IDs and exact marked citations remain readable
across the CLI and editor, while `grund check` points out each mismatch so you
can rename it or restore the matching format. The mismatch is a `check`
error; read compatibility remains
([§FS-config.3.2](../functional-spec/FS-config.md#32-id--id-grammar)).

A citation is the marker `§`, the ID, and an optional `.<section>` — with the target project's alias in front when the repo is a workspace:

```
§FS-user-login.3.1        # section 3.1 of FS-user-login
§api/FS-user-login.3.1    # the same section, in the `api` project of a workspace
```

Type `$$` followed by an ID, e.g. `$$FS-user-login`, in a `grund`-aware editor; the trigger becomes `§` as soon as the ID has its kind's shape, and a bare `$$` is left alone ([§FS-lsp.1.4](../functional-spec/FS-lsp.md#14-live-trigger-transform)). Both marker and trigger are configurable in `grund.toml`.

Inline code protects its own bytes from formatting, but punctuation inside it
cannot open a link destination in the prose that follows. For example:

```markdown
Before: Code `](` then §FS-user-login and §FS-user-login.3.1.
After:  Code `](` then [§FS-user-login](FS-user-login.md#fs-user-login-user-login) and [§FS-user-login.3.1](FS-user-login.md#31-username).
```

The example assumes those declaration and section headings. Run
`grund fmt --cross-refs --write` to derive the actual paths and anchors. Genuine
link destinations keep their bytes, and an unclosed destination protects the
rest of its line ([§FS-citations.zones.link-destination](../functional-spec/FS-citations.md#zoneslink-destination-a-link-destination-is-the-url)).
Released 0.23.0 could report later citations clean after such a code span; the
correction and its scanner and index verdict changes are recorded in
[§DF-code-span-cannot-open-link-destination](../decisions/functional/DF-code-span-cannot-open-link-destination.md#df-code-span-cannot-open-link-destination-code-punctuation-cannot-open-a-destination-in-later-prose).

To accept number-only citations, set `[schema] shorthand`:

```toml
[schema]
shorthand = "accepted" # default: "canonical"
```

Then `<§>FS-042` and `<§>FS-042-user-login` resolve as the same citation, and
formatting preserves whichever marker form the author wrote. Typed trigger input
remains canonicalizing: `$$FS-042` still becomes `<§>FS-042-user-login`
([§FS-fmt.2.4](../functional-spec/FS-fmt.md#24-shorthand-to-canonical)). The
tradeoff is permanent mixed-form drift while the policy is enabled: searching by
the number finds both forms, but searching by the slug misses shorthand sites,
and the short form is opaque until resolved.

The marker is the whole signal: a `§`-prefixed token is a live, checked citation wherever it appears — including inside Markdown backticks — except in a simple top-level Python assignment whose value is triple-quoted runtime data ([§FS-check.1.1.3.1](../functional-spec/FS-check.md#1131-assigned-python-triple-quoted-data)). To show an *example* ID that shouldn't resolve, write it without the marker (`FS-user-login`), inside a fenced code block (which is how the two citations above are written), or with the marker bracketed (`<§>FS-user-login`) — the check offers this escape for an unresolved citation inside a Markdown code span; a near miss gets a “did you mean” hint. The escape is also the one form that is inert under both strict modes ([§FS-check.1.1.9](../functional-spec/FS-check.md#119-an-id-in-an-escape-position)). Put an intentional citation near assigned Python data in a `#` comment or a real docstring.

**Write section citations with their full ID.** This input inside an
`FS-check` declaration body contains a live local section citation:

```text
See §2.1.
```

When section 2.1 exists, the citation remains navigable, but `grund check` reports:

```text
local section citation §2.1; write §FS-check.2.1 — unchecked in grund 0.13.1, an error in 0.14.0; run `grund fmt --write`
```

Every form of the finding ends by naming the two releases its verdict moved between, and
an owned site the formatter would actually write also names the command that clears it
([§FS-check.3.24](../functional-spec/FS-check.md#324-declaration-local-section-citation)) — so one line separates *this tree predates the binary running over
it* from *this citation is wrong*. `grund fmt --write` expands safe owned sites;
protected sites need manual replacement and are not offered the command.
Where the owner lacks the section, the finding names the absence and offers a full citation or the escape instead ([§FS-check.3.24](../functional-spec/FS-check.md#324-declaration-local-section-citation)), the ordinary missing-section error
fires beside it, and the formatter leaves that site alone and does not offer the command ([§FS-fmt.2.4.6](../functional-spec/FS-fmt.md#246-an-absent-target-section-withholds-this-rewrite-and-only-this-one)). A site outside
a declaration is diagnosed without a guessed target and needs a full citation or an
escape: `<§>2.1` is an inert illustration, with no citation diagnostic or navigation.
This is intentionally newly loud compatibility behavior for a
form that older releases silently skipped ([§FS-check.3.24](../functional-spec/FS-check.md#324-declaration-local-section-citation), [§FS-fmt.2.4](../functional-spec/FS-fmt.md#24-shorthand-to-canonical)).

**Specs can live inline in source.** Declare the spec in a class or module doc-comment, then enroll it from the configured kind index with the canonical bare-ID link `grund fmt --cross-refs` writes — no stub file is required:

```rust
/// AR-event-bus: In-process event broadcaster
///
/// ## 1. Topology
pub struct EventBus { /* … */ }
// Kind index: - [§AR-event-bus](../../src/bus.rs)
```
`grund AR-event-bus` reads the source declaration directly, strips the `///` markers, and prints the Rustdoc prose. The same goes for Javadoc, JSDoc, Python docstrings, Go doc blocks, KDoc, Doxygen — every comment form enumerated in `grund`'s scanner spec. A block comment declares with or without the ` * ` gutter, behind `/*`, `/**` or `/*!`, the one-line `/** AR-event-bus: Event bus */` included, once its `*/` is found ([§FS-declarations.line.block-comment](../functional-spec/FS-declarations.md#lineblock-comment-a-line-inside-a-block-comment)). A one-line Markdown stub remains supported when a separate pointer file is useful.

Only that canonical link enrolls a declaration that lives in source. A link you wrote around the ID and a title is an entry for a declaration in the kind's folder, but it enrolls nothing, and the index's citation of a source declaration through it is an ordinary citation ([§FS-check.3.18](../functional-spec/FS-check.md#318-declaration-missing-from-its-kinds-index)).

A stub is a heading whose title is one link, `# AR-event-bus: [bus](../../src/bus.rs)`, at any heading level ([§FS-declarations.stubs.shape](../functional-spec/FS-declarations.md#stubsshape-what-a-stub-looks-like)). It is a stub only in a Markdown file of some kind's home, wherever the checkout sits; a heading of that shape anywhere else is a declaration titled with a link. Before grund 0.19.0 any Markdown file with a directory named `docs` on its path held stubs, and 0.18.0 warned as `stub-shape` at every heading the two readings tell apart ([§FS-declarations.checks.stub-shape](../functional-spec/FS-declarations.md#checksstub-shape-stub-shape-read-two-ways-a-spent-check)). `grund list` shows a stubbed declaration at its target, with the target's title. The target need not be scanned: one outside the configured source scope still gives the stub its declaration, its sections, its citations and its chapters, so rules, `refs` and `unused` read it as if it were scanned, and a section it declares twice is reported where it is written; nothing else about the target file is judged ([§FS-declarations.stubs.target.5](../functional-spec/FS-declarations.md#stubstarget5-what-a-target-outside-the-include-gives-and-what-stays-unjudged)). The target must declare the ID itself: a stub there declares nothing, so a chain of stubs is broken ([§FS-declarations.stubs.target](../functional-spec/FS-declarations.md#stubstarget-what-a-stubs-target-gives-it)).

From grund 0.19.0, exclude and enabled ignore rules also refuse a stub's target
([§FS-declarations.stubs.target.3](../functional-spec/FS-declarations.md#stubstarget3-a-target-the-scan-does-not-read-declares-nothing)). With `include = ["docs"]`, a stub pointing at
`notes/gen/a.md` is broken if `exclude = ["gen"]`; removing that exclusion keeps
the outside-include target readable. A rejected target lends no body, sections,
chapters or citation edges ([§FS-declarations.stubs.target.5](../functional-spec/FS-declarations.md#stubstarget5-what-a-target-outside-the-include-gives-and-what-stays-unjudged)).

If `src/bus.rs` moves to `src/events/bus.rs`, update the stub in
`docs/architecture/AR-event-bus.md` from:

```markdown
# AR-event-bus: [bus](../../src/bus.rs)
```

to:

```markdown
# AR-event-bus: [bus](../../src/events/bus.rs)
```

While the old target is missing, `check` still reports both `duplicate` and
`broken-stub`. The duplicate finding identifies the broken stub, its old link,
and the surviving declaration at `src/events/bus.rs:1` (if declared on line 1),
then says to point the stub link there. The broken-stub finding gives the same
action and refers to the duplicate declaration finding for the location; that
reference remains when `--only broken-stub` hides the companion. Ambiguous ID
queries also explain the located repair. If several real homes exist, the
guidance lists them without choosing one.
`grund refs AR-event-bus` does not refuse while you plan the repair: the broken stub
is no home for it, so it lists every citation — the sites that follow the move — and
names the stub in one `warning:` line carrying the same repair
([§FS-refs.4.1](../functional-spec/FS-refs.md#41-a-stubs-homes-are-found-in-its-target)).
If the sole real declaration is in a missing stub's own file, the guidance instead
explains that linking to that same file will not pair the stub: it remains a duplicate
([§FS-declarations.stubs.repair](../functional-spec/FS-declarations.md#stubsrepair-a-missing-target-beside-another-declaration-explains-the-repair)).

**Where a body, a section and a comment block end.** In Markdown a declaration's body runs to the next heading as high as its own or higher, whether or not that heading declares an ID. In source it is the comment block the declaration line opens, which ends where the comment does, or early at the next declaration line ([§FS-declarations.body](../functional-spec/FS-declarations.md#body-where-a-declarations-body-ends), [§FS-languages.comment-block](../functional-spec/FS-languages.md#comment-block-the-comment-block)). A section runs from its heading down to the next heading as deep or shallower, numbered or plain ([§FS-declarations.section](../functional-spec/FS-declarations.md#section-what-a-section-is)). Inside a doc-comment the depth counts from the declaration, as it does in Markdown: under `/// AR-event-bus:` above, `/// ## 1. Topology` is section 1, and `/// # 1. Topology` is a heading as high as the declaration, so it is no section ([§FS-show.2.3](../functional-spec/FS-show.md#23-source-declarations-in-code-and-doc-comments)). In a `/** … */` block, write every line behind ` * `, a heading's too — ` * ## 1. Topology`. A line without it is read as written, so its first `#` is no comment marker ([§FS-languages.comment-wrapper.headings](../functional-spec/FS-languages.md#comment-wrapperheadings-the-wrapper-of-a-heading-line)).

**Front matter.** A Markdown file may open with the YAML or TOML block that Jekyll, Hugo, Zola, Pandoc and Docusaurus read: line 1 exactly `---` or `+++`, closed by the next line exactly the same, or by `...` for `---`. A block that never closes is not front matter. To grund the block is a region of its own ([§FS-check.1.1.5.2](../functional-spec/FS-check.md#1152-front-matter-holds-no-heading)):

```markdown
---
type: Metric
# METRIC-gross: a YAML comment, not a heading
sources:
  - resource: §POL-revenue-recognition
---

# METRIC-net-revenue: Net revenue, monthly
```

No line of it is a heading, so the `#` comment declares nothing. Its citations are live and belong to the file's first declaration, here `METRIC-net-revenue`, under no section, so `refs --from`, rules and citation directions count them ([§FS-check.1.1.5.2](../functional-spec/FS-check.md#1152-front-matter-holds-no-heading)). `grund fmt` rewrites nothing in the block, because a Markdown link is no valid YAML or TOML value. The declaration's body still starts at its heading, so `show` prints what it printed before. The runnable [`examples/front-matter/`](../../examples/front-matter/) shows the citation counting for its metric.

In a kind that declares the `front-matter` field, grund reads the block as well: it parses the YAML, or the TOML between `+++` lines, and each top-level key becomes a section of the file's first declaration, `METRIC-net-revenue.front-matter.sources` here. A citation inside a key then belongs to that key rather than to no section, and `check` holds the keys to the shape the kind declares ([§FS-fields.front-matter](../functional-spec/FS-fields.md#front-matter-front-matter-is-a-field)). A kind that declares no such field reads the block exactly as above. [Front matter is a field](fields.md#front-matter-is-a-field) walks through it.

Every command reads these rules from one parse of each file since grund 0.19.0 ([§DF-one-parse-answers-from-0-19](../decisions/functional/DF-one-parse-answers-from-0-19.md#df-one-parse-answers-from-0-19-one-parses-other-answers-ship-in-0190-after-a-release-that-announces-them-and-warns-where-a-verdict-moves)). grund 0.18.0 still gave 0.17's answer where they moved one and warned `parse-moves` at each line where that moved a `check` verdict; the warning went with the old answers.

`grund` does this itself: [§AR-checker](../../crates/grund-core/src/checker/report.rs) lives only in the doc-comment of `fn check` in [`crates/grund-core/src/checker/report.rs`](../../crates/grund-core/src/checker/report.rs), and its canonical row in [`docs/architecture/README.md`](../architecture/README.md) enrolls it without a stub — `grund AR-checker` prints the source prose.

## Section headings

A heading inside a declaration body is a citable section. Its path is written in the heading, numbered (`## 1. Overview`, `### 1.1 Scope`) or named (`## format: Formatting`, `### format.1: Username`). Its depth must match the path, one level per component ([§FS-config.3.3](../functional-spec/FS-config.md#33-section-paths--arbitrary-nesting-depth)).

With named sections on, a name may also follow a number in a Markdown declaration body: `### 1.goals: Goals` under `## 1. Overview` declares `FS-login.1.goals` ([§FS-config.3.3.1](../functional-spec/FS-config.md#331-named-components)). Its address holds the number of the section above it, so renumbering that section moves it. A cited one is therefore recorded in the section lock described below, as a relative one is ([§FS-section-lock.holds.entry](../functional-spec/FS-section-lock.md#holdsentry-one-line-per-locked-address)).

From grund 0.19.0, a marked citation of that address fails the check if its
section or declaration is absent, just like any other broken reference. The
0.18.0 warning window has ended ([§FS-citations.checks.mixed-path](../functional-spec/FS-citations.md#checksmixed-path-a-citation-of-a-name-under-a-number-is-checked)).
After adding a resolving citation, run `grund fmt --write` with no path at the
workspace root, or at the project root outside a workspace, and commit the lock
([§FS-section-lock.checks.unrecorded-section-citation](../functional-spec/FS-section-lock.md#checksunrecorded-section-citation-a-locked-address-the-lock-does-not-hold));
an unrecorded mixed address still produces an immediate
`unrecorded-section-citation` error ([§FS-section-lock.checks.unrecorded-section-citation](../functional-spec/FS-section-lock.md#checksunrecorded-section-citation-a-locked-address-the-lock-does-not-hold)).

A deep path repeats its parent in every heading below it. A **relative heading** writes only the component it adds: a leading `.`, the component, and the same title syntax as the complete form ([§FS-declarations.section.relative](../functional-spec/FS-declarations.md#sectionrelative-a-heading-may-write-only-the-component-it-adds)):

```markdown
# FS-login: Login

## format: Formatting

### .1: Username
```

`### .1:` takes its parent's path and declares `FS-login.format.1`. The parent is the nearest shallower heading, and it must sit exactly one level up. It is the declaration heading or a section that is neither an orphan nor a duplicate. Relative headings chain, so `#### .1:` under `### .user:` under `## format:` is `format.user.1`. A relative heading with no such parent declares nothing, and `check` reports `relative-section-parent` with the parent it needed. Every place that prints a coordinate uses the full path: citations, `refs`, `list`, completion, JSON, diagnostics, `--toc` and the editor hover. A read of the section itself opens with its own heading at the full path, so `grund FS-login.format.1` prints `### format.1: Username` in every mode, `md` and the JSON `body` ([§FS-declarations.section.relative.shown](../functional-spec/FS-declarations.md#sectionrelativeshown-how-a-relative-heading-is-shown)). Every other heading of the read, those inside the slice and those of a whole-declaration read, prints as written, and the anchor stays the written heading's. The form works in Markdown declaration bodies and in source doc-comment declaration bodies alike: `/// ### .1: Username` under `/// ## format: Formatting` declares `FS-login.format.1`, and so does a name under a number, complete like `/// ### 1.goals: Goals` or relative like `/// ### .goals: Goals` under `/// ## 1. Overview` ([§FS-declarations.section.relative.form](../functional-spec/FS-declarations.md#sectionrelativeform-the-form)). grund 0.18.0 read these doc-comment lines as prose and warned `parse-moves`; from 0.19.0 they are sections.

A relative address depends on where its block sits. Move `### .1:` from `## format:` to `## parse:` and the same words answer to `FS-login.parse.1`, while a citation of `FS-login.format.1` now reads other text. So each cited relative section is recorded in a committed **section lock**, `.grund/sections/<ID>.lock`. A lock line holds the address and a fingerprint of the section's text ([§FS-section-lock](../functional-spec/FS-section-lock.md#fs-section-lock-a-cited-relative-or-mixed-section-keeps-its-text-or-check-says-where-the-text-went)):

```text
FS-login.format.1 8f332b6fe87bb346
```

A citation into another workspace member, of `FS-login.format.1` in the member `api`, is recorded by the project that holds it, in `.grund/sections/api/FS-login.lock` ([§FS-section-lock.file.members](../functional-spec/FS-section-lock.md#filemembers-citations-into-another-project)). After citing a relative section, run `grund fmt --write` with no path at the workspace root, or at the project root outside a workspace, and commit what it writes. Nothing else writes the lock, and `fmt` never rewrites a heading. `check` reports three things. `unrecorded-section-citation` is a cited address with no entry. `section-address-changed` is a cited text that now sits at another address, with both addresses named and every line that still cites the old one. `invalid-section-lock` is a lock line `check` cannot read. To accept a move, leave a pointer in the old section that cites the new address, or rewrite the citations; rewriting does not clear a swap or a shift of cited sections, because the old address stays cited ([§FS-section-lock.move.citations](../functional-spec/FS-section-lock.md#movecitations-update-every-citation)). Copying a cited section to a new address and then editing the original reports a move because the recorded text is found only at the copy. Edit the copy as well, or cite the copy from the original ([§FS-section-lock.move.copy](../functional-spec/FS-section-lock.md#movecopy-copy-then-edit-the-original)). The lock has five limits:

- A section moved and edited in one change can pass `check`; only its refreshed lock line shows the edit ([§FS-section-lock.limits.edit-and-move](../functional-spec/FS-section-lock.md#limitsedit-and-move-a-section-moved-and-edited-in-one-change)).
- Byte-identical sections cannot be distinguished, so their lock entries do not guard against moves.
- A section promoted into another declaration is not compared with its former declaration's sections, so a split and renumber is not guarded.
- Without a prior fingerprint, the lock cannot identify a move; only the added or changed lock line shows the new baseline.
- Without `fmt --check` in the gate, an unrefreshed lock leaves its old fingerprint in place.

Where an address must never move, write its complete path: complete-path headings need no lock, unless the path puts a name under a number. The runnable [`examples/relative-sections/`](../../examples/relative-sections/) prints the full path each relative heading resolves to, and [`examples/relative-sections-lock/`](../../examples/relative-sections-lock/) shows the lock catching an unrecorded citation.

## Maintaining declarations

Before renaming or moving a declaration, run `grund refs <ID>` to find affected
citations. In a workspace, run it at the workspace root, as `grund refs <alias>/<ID>`
for a member's declaration, which lists its citations across the whole workspace
([§FS-workspace.8.2](../functional-spec/FS-workspace.md#82-grund-refs)). Edit the
declaration and affected authored citation IDs yourself, then run these commands
from the same place, the workspace root in a workspace and the project root
outside one, because only that run writes every lock entry the citations need
([§FS-section-lock.checks.unrecorded-section-citation](../functional-spec/FS-section-lock.md#checksunrecorded-section-citation-a-locked-address-the-lock-does-not-hold)):

```bash
grund fmt --write    # after the authored rename or move
grund check
grund fmt --check
```

When cross-reference emission applies, fmt re-derives generated Markdown link
destinations and anchors ([§FS-fmt.6.3](../functional-spec/FS-fmt.md#63-idempotency-and-re-derive)).
The root-scoped write also updates eligible section locks; commit those changes
with the declaration and citations. Locks are keyed by declaration ID, so moving
only the file leaves its lock name alone. Do not hand-edit locks: fmt does not
silently approve a protected section move. Fix the citations or leave a pointer
at the old address first ([§FS-section-lock.write](../functional-spec/FS-section-lock.md#write-who-writes-the-lock)).
When `check` reports a moved section, `grund config explain section-address-changed`
prints the three ways out and why a lock edit is not one
([§FS-config-explain.4](../functional-spec/FS-config-explain.md#4-a-codes-answer)).
When you rename the heading of a section the lock records and no section takes
its old address, each citation of that address is `missing-section`, and the
finding names the address its recorded text sits at now
([§FS-section-lock.checks.vanished](../functional-spec/FS-section-lock.md#checksvanished-a-cited-address-that-is-gone-and-where-its-text-went)).
Re-point those citations to it before you run `grund fmt --write`, not after: the
write drops the old entry, and the finding then no longer names the new address
([§FS-section-lock.move.citations](../functional-spec/FS-section-lock.md#movecitations-update-every-citation)).
fmt does not replace authored IDs or repair arbitrary URLs. Try the rename on a
copy with [`examples/relative-sections-lock/`](../../examples/relative-sections-lock/).

### Reading fmt's report

Read the preview before you write, and describe the change from the write's
report. A preview row names every kind of rewrite its line gets: the first kind
leads, with the text an expansion writes, and the others follow
([§FS-fmt.3.5](../functional-spec/FS-fmt.md#35-the-dry-run-report)). A `markdown link` names each link before and after, so you can
apply one line by hand when the file holds other changes you are not ready to
write, and it is the only review an anchor gets before it is written: `grund
check` does not read anchors
([§FS-fmt.3.6](../functional-spec/FS-fmt.md#36-an-expansion-or-a-link-names-the-text-it-writes)). Under `--marker` a Markdown line is marked and then linked:

```text
$ grund fmt --marker
docs/runbook.md:3: bare → marker, markdown link: §FS-reserve.1 → [§FS-reserve.1](../requirements.md#1-hold-time)
src/inventory/reserve.py:3: bare → marker
$ grund fmt --marker --write
rewrote 2 lines: 2 citations marked, 1 link written
  docs/runbook.md (1)
  src/inventory/reserve.py (1)
```

The totals count every occurrence, so a citation marked and then linked counts
once in each, and a link counts only when it is new or points somewhere new
([§FS-fmt.3.7](../functional-spec/FS-fmt.md#37-the---write-report)). After a rename, the notes row shows the whole link because the
rename moved its file part while the anchor stayed; the lock file of the old ID is deleted and
the lock file of the new one is created, and the report says so instead of
counting lines in each
([§FS-section-lock.write.report](../functional-spec/FS-section-lock.md#writereport-what-fmt-reports)):

```text
$ grund fmt
docs/notes.md:1: markdown link: [§FS-sign-in.code.1](functional-spec/FS-login.md#1-a-code-expires-after-ten-minutes) → [§FS-sign-in.code.1](functional-spec/FS-sign-in.md#1-a-code-expires-after-ten-minutes)
.grund/sections/FS-login.lock:1: section lock: drop FS-login.code.1; deletes the file
.grund/sections/FS-sign-in.lock:1: section lock: add FS-sign-in.code.1; creates the file
$ grund fmt --write
rewrote 3 lines: 1 link written, 2 section-lock entries
  .grund/sections/FS-login.lock (1) deleted
  .grund/sections/FS-sign-in.lock (1) created
  docs/notes.md (1)
```

Run both on a copy with [`examples/fmt-reporting/`](../../examples/fmt-reporting/).

### Formatting selected files

To rewrite only the files a change touched, name them all in one run. `fmt` takes
any number of files and folders, mixed, and runs once over their union
([§FS-fmt.1.1](../functional-spec/FS-fmt.md#11-several-paths-are-one-run-over-their-union)): the project is read once, however many paths you name, and only
the named files are previewed or rewritten. A file named twice, a file inside a
named folder, and two spellings of one file are one file and one row. The rows
follow the walk's order, so the order of the paths changes nothing, and the run
never widens to the folder the files share, so every other file keeps its pending
rewrites:

```bash
grund fmt docs/notes/pricing.md docs/notes/shipping.md           # preview, exit 1 if pending
grund fmt docs/notes/pricing.md docs/notes/shipping.md --write
```

Each file gets what its own `grund fmt <file> --write` gives it, with one
exception: a link to a heading that another named file rewrites gets the anchor
this run leaves, so `grund fmt --check` passes straight after ([§FS-fmt.7.1](../functional-spec/FS-fmt.md#71-scope-equivalence)).
A refusal covers the whole union. If the project cannot be read whole, or a path
names nothing, no file is written, a source file named beside Markdown included
([§FS-fmt.3.2](../functional-spec/FS-fmt.md#32-a-run-that-needs-the-whole-declaration-set-rewrites-nothing)).

Every path must discover the project its own run would. A path in another
workspace member, the workspace root's own area beside a member, or a path no
config covers is refused with exit `2` before anything is loaded or written
([§FS-cli.3.2](../functional-spec/FS-cli.md#32-at-most-one-path)):

```text
error: fmt paths must discover one project: docs/index.md discovers . but apps/api/docs/a.md discovers apps/api; run fmt once per project
```

Run `fmt` once per project instead. A path that does not exist is refused first,
as `error: path does not exist: <path>`, in the order the paths were given.

Under `--path-base=invocation`, or `[output] relative_paths = false` in version 1,
rows are spelled from the deepest directory holding every path's own base, so
`docs/notes/a.md docs/other/d.md` prints `notes/a.md` and `other/d.md`
([§FS-cli.3.4](../functional-spec/FS-cli.md#34---path-base--where-report-paths-are-spelled-from)).

Naming files never writes the section locks: only a run over the whole project
does. A path that names the project root makes the run that root's whole run,
locks included, whatever else is named beside it; narrower paths never add up to
it ([§FS-section-lock.write.rules](../functional-spec/FS-section-lock.md#writerules-add-refresh-drop)). After a section rename, run `grund fmt --write`
with no path from the root, as in [Maintaining declarations](#maintaining-declarations).
Try it with [`examples/fmt-multiple-paths/`](../../examples/fmt-multiple-paths/).

## Schema and links: the rules a repository is held to

`grund` reads a repository as a graph. Every scan turns the tree into one
snapshot of facts, and every rule, whether written in `grund.toml` or as a
sentence, is a question asked of that snapshot. There are two kinds of rule.
**Schema rules** say what a fact may look like and where it may live, which
decides whether it enters the graph at all. **Link rules** say which citations
must, should, or must not exist between the facts once they are there.
`grund schema` prints both kinds for one repository, read from its configuration
alone ([seeing a repository's schema](schema.md)).

### What a scan builds

Underneath, the snapshot is five relations ([§FS-rules.5.1](../functional-spec/FS-rules.md#51-facts-and-identity)):

| Relation | One row per | Example |
| --- | --- | --- |
| `decl(node, kind)` | declaration | `FS-login` is an `FS` |
| `chapter(node, path, display_name)` | named chapter in a declaration's body | `FS-login.terms`, labelled `Terms` |
| `contains(parent, child)` | chapter inside its declaration or parent chapter | `FS-login` contains `FS-login.terms` |
| `cites(site, from, target)` | citation that resolves | a citation of `FS-login.3` at `auth.rs:42`, from `AR-auth` to `FS-login` |
| `site_in(site, unit)` | unit that contains a citation site | that site is in `AR-auth` |

A citation of a numbered section counts as a citation of its nearest named
chapter, or else of the declaration. A citation that does not resolve adds no
`cites` row; it gets its own finding instead. Every declaration and chapter has
its row whether or not it cites anything, so "each FS must …" means every FS.
The meaning is specified as Datalog over that one complete snapshot. The
implementation is a hand-written evaluator, not a Datalog engine.

Citation directions and chapter rules are also rendered into the agent
instructions `grund init` writes. An agent therefore reads a rule before it
writes, and `grund check` holds it to the rule after.

### Schema rules: what a fact may look like

| Rule | You write | What it means in the graph | `grund check` reports |
| --- | --- | --- | --- |
| Kinds and homes | `[schema.kinds.<KIND>]` with `files` or `folders` ([§FS-config.3.4](../functional-spec/FS-config.md#34-kinds--recognized-kinds)) | the node types, and where a node of each type may be declared | `misplaced-declaration`, `duplicate`, `declaration-near-miss` |
| ID grammar | `[schema] id_format` and per-kind `[schema.kinds.<KIND>] id_format` ([§FS-config.3.2](../functional-spec/FS-config.md#32-id--id-grammar)) | the address space: one spelling per node | a format mismatch, as an error |
| Sections | numbered `## 1. …` or named `## terms: Terms` headings ([§FS-declarations.section](../functional-spec/FS-declarations.md#section-what-a-section-is)) | child coordinates `<ID>.<path>`, and their `contains` rows | `section-heading-level`, `duplicate-section`, `section-outside-declaration`, `orphan-section`, `unmarked-heading` |
| Inline declarations and stubs | a declaration line in a doc-comment, or a stub heading whose title is one link | a node whose body lives in source | `broken-stub`, `stub-shape` |
| Declaration bodies | a body with no merge conflict left in it ([§FS-declarations.body.conflict](../functional-spec/FS-declarations.md#bodyconflict-a-body-still-in-the-middle-of-a-merge)) | each node has one text, so a citation and a section-lock fingerprint each read one | `conflict-marker` |
| Kind index | a folder kind's `README.md` ([§FS-check.3.18](../functional-spec/FS-check.md#318-declaration-missing-from-its-kinds-index)) | every node of the kind is listed there, as a link: the one `fmt` writes, or one you wrote whose text holds the citation ([§FS-check.3.18](../functional-spec/FS-check.md#318-declaration-missing-from-its-kinds-index)) | `missing-index-entry`, `unlinked-index-entry` |
| Fields *(config v2)* | `fields` on a kind ([guide](fields.md), [§FS-fields](../functional-spec/FS-fields.md#fs-fields-a-v2-kind-states-the-shape-of-its-declarations-and-check-holds-every-declaration-to-it)) | which chapters each node carries, in what order, with what values | `missing-field`, `mistitled-field`, `misplaced-field`, `invalid-field-value`, `undeclared-chapter` |
| Values | a numbered component in an opted-in kind ([guide](values.md), [§FS-values](../functional-spec/FS-values.md#fs-values-opted-in-kinds-bind-authored-components-to-one-declared-value)) | one node is the source of a value, and every use is compared with it | `invalid-value-declaration`, `invalid-value-binding`, `value-mismatch` |
| Lead size *(opt-in)* | `[schema.leads.words] warn` ([guide](coordinate-sizes.md)) | what a default `grund <ID>` read costs | `oversized-lead` |

A marked kind-index entry also follows citation directions. If it is forbidden,
keep the entry and use the finding's rule repair rather than removing the
marker ([§FS-check.3.12](../functional-spec/FS-check.md#312-forbidden-citation),
[guide](citation-directions.md)).

### Link rules: which citations must exist

| Rule | You write | What it means in the graph | `grund check` reports |
| --- | --- | --- | --- |
| Every citation resolves | `§<ID>[.<section>]`, or `§<alias>/<ID>` in a workspace ([§FS-check.3.1](../functional-spec/FS-check.md#31-dangling-citation)) | an edge exists only if its target node does | `dangling`, `missing-section`, `unknown-project`, `glob-citation`, `off-format-citation`, and with `--full` the `out-of-scope-*` codes |
| One spelling per edge | `[schema] shorthand`, and the inline-note limits ([§FS-config.3.1](../functional-spec/FS-config.md#31-reference--citation-form)) | the same edge is written the same way everywhere | `shorthand-citation`, `shorthand-numeric-run`, `local-section-citation`, `inline-citation-style` |
| Citation directions | `[rules.citations.<KIND>]` with `must`, `should`, `should-not`, `must-not` ([guide](citation-directions.md), [§FS-config.3.9](../functional-spec/FS-config.md#39-citations--citation-direction-rules)) | per declaration, at least one `cites` row into the named kinds; per site, no `cites` row into a forbidden one | `missing-citation`, `forbidden-citation`, and with `--suggestions` `suggested-citation`, `discouraged-citation` |
| Grounding *(opt-in)* | `[rules.citations.grounding]` ladder ([§FS-check.3.6](../functional-spec/FS-check.md#36-ungrounded-unit-opt-in)) | every file, or every unit in it, has at least one outgoing `cites` row | `ungrounded` |
| Chapter rules | `[schema.kinds.<KIND>] form = "rule"`, and a one-sentence title ([guide](rules.md), [`examples/rules/`](../../examples/rules/), [§FS-rules.1](../functional-spec/FS-rules.md#1-rule-declarations-and-opt-in)) | a count over `chapter` or `cites` rows, for every unit the sentence's subject selects | `chapter-cardinality`, `citation-cardinality`, `uncited-unit`, `unreached-declaration`, `invalid-rule` |

A chapter rule is a sentence from one of five families ([§FS-rules.3](../functional-spec/FS-rules.md#3-the-five-sentence-families)):

- **Chapter presence:** `Each FS must have exactly one Terms chapter.`
- **Outbound count:** `The requirements chapter of each FS must cite at least one REQ.`
- **Per-target coverage:** `Each RM must cite each GOAL at least once.`
- **Inbound count:** `Each GOAL should be cited by at least one FS.`
- **Prohibition:** `Each FS must not cite any AR.`

A citation direction and a rule that say the same thing are one constraint and
produce one finding ([§FS-rules.6](../functional-spec/FS-rules.md#6-semantic-deduplication)). A `must` is an error and fails the run with
exit `1`. A `should` or `should-not` goes to the suggestions channel, which
`--suggestions` shows ([§FS-check.2.3](../functional-spec/FS-check.md#23-suggestions-channel-opt-in)). Warnings never fail a run. The code
catalog lists every finding code, its severity, and the setting that turns it on
([§FS-errors.5.5](../functional-spec/FS-errors.md#55-the-check-code-catalog)).

### Linking: what grund does

- **One citation, every language.** A citation is read by the same resolver in
  Markdown and in every doc-comment form: Rustdoc, Javadoc, Python docstrings,
  Go, JSDoc and the rest ([§GOAL-polyglot-citation](../goals.md#goal-polyglot-citation-ids-cite-cleanly-from-anywhere-they-are-useful)). It names an ID, not a path,
  so it survives a moved file and a reworded heading.
- **Clickable in Markdown.** In a file read as Markdown, `grund fmt --write` wraps each
  citation in a link to its declaration. It computes the anchor exactly as
  GitHub does ([§DF-github-anchor-fidelity](../decisions/functional/DF-github-anchor-fidelity.md#df-github-anchor-fidelity-the-github-anchor-profile-reproduces-github-slugger-exactly)) and rewrites the link when the target
  moves or its heading changes. Generated configs turn this on with
  `grund fmt --write` links prose citations by default; `[presentation.fmt]`
  configures link rendering ([§FS-fmt.6](../functional-spec/FS-fmt.md#6-cross-reference-emission)). Source
  comments keep the bare citation, because their languages do not render
  Markdown. `grund fmt --check` reports a stale link as a pending rewrite.

  ```markdown
  [§FS-login.3](../functional-spec/FS-login.md#3-session-timeout)
  ```

  That link, whose text is the citation alone, is `fmt`'s to write and keep
  current. A link you wrote around a citation and more text is yours, and `fmt`
  leaves it byte for byte, in a kind's index as anywhere: it does not wrap the
  citation inside it, which would put a link inside your link, and it does not
  touch your destination ([§FS-citations.wrap.enclosing](../functional-spec/FS-citations.md#wrapenclosing-a-citation-inside-a-link-its-author-wrote-is-left-to-the-author)). The citation
  in it is still resolved and checked like any other.

  ```markdown
  See [the §FS-login.3 timeout rule](../functional-spec/FS-login.md).
  ```

  Every form a link is written in counts: an inline link whose text runs onto
  the next line of its paragraph, a reference link `[text][key]`, a collapsed
  `[text][]` or shortcut `[text]` reference, a definition `[key]: url`, an
  autolink `<https://…>` and a raw HTML `<a>` element ([§FS-citations.wrap.enclosing.shape](../functional-spec/FS-citations.md#wrapenclosingshape-which-links-enclose)).
  A reference key, and every byte of a raw HTML tag, is yours too: no pass writes
  into one, so a collapsed reference and its definition keep spelling the same
  key ([§FS-citations.zones.authored-markup](../functional-spec/FS-citations.md#zonesauthored-markup-a-reference-key-and-an-html-tag-keep-their-bytes)). A citation that is an image's whole
  description, `![<§>FS-login](diagram.png)`, keeps its destination; one in a
  longer description is wrapped as prose is ([§FS-citations.wrap.enclosing.images](../functional-spec/FS-citations.md#wrapenclosingimages-an-image-is-not-a-link)).
  The [authored-citations example](../../examples/authored-citations/) shows each
  form. A line an older `grund` already nested, `[[§…](…): title](…)`, keeps
  its inner link and is left as it stands: search for `[[§` to find one, and
  take the outer brackets out by hand ([§DF-fmt-preserves-authored-markup](../decisions/functional/DF-fmt-preserves-authored-markup.md#df-fmt-preserves-authored-markup-fmt-leaves-a-citation-in-every-link-form-its-author-wrote-and-in-an-image-and-check-credits-only-the-ones-that-go-somewhere)).

- **Typing and expanding.** `$$` followed by an ID becomes `§`, and a persisted
  number-only shorthand is expanded to the full ID.
- **Following an edge backwards.** `grund refs <ID>` lists every citation of an
  ID. Run it before renaming or moving a declaration, then follow the
  [post-rename maintenance workflow](#maintaining-declarations).
- **In the editor and the terminal.** The language server jumps from a citation
  to its declaration, shows the section map on hover, lists references, and
  turns citations into document links ([LSP guide](lsp.md), [§FS-lsp](../functional-spec/FS-lsp.md#fs-lsp-grund-ships-an-optional-lsp-server)).
  `grund integrations <client> --write` makes a citation clickable in your
  terminal ([guide](clickable-citations.md), [§FS-integrations](../functional-spec/FS-integrations.md#fs-integrations-grund-prints-and-installs-its-rendering-layer-integrations)).
- **In agents' output.** The agent instructions say how to link a citation in
  pull request bodies, reviews and conversations.

Ordinary links, such as URLs and relative paths without a `§`, are not
`grund`'s to check: see [what it does not check](checking.md#what-it-does-not-check).
