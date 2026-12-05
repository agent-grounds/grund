# Coordinate sizes

Configuration reference: [`[schema.leads.words]`](configuration.md#schemaleadswords) covers the warning threshold configured here.

`grund list --size` measures the text an agent can fetch through each declaration
and section coordinate. It reports both the
[lead returned by a default read](querying.md#read-one-point-with-grund-id) and
the full body returned by `--full`, using the same body slicing as `grund show`
([§FS-list.3.4](../functional-spec/FS-list.md#34---size--per-coordinate-lead-and-full-body-measurements)).

```console
$ grund list --size=words --top 3
FS-large.2  docs/functional-spec/FS-large.md:44  words=721/944
FS-large    docs/functional-spec/FS-large.md:1   words=510/1730
AR-wide.1   docs/architecture/AR-wide.md:19      words=405/405
```

Bare `--size` selects `lines,words,bytes`. An attached comma list selects and
orders columns explicitly; `--top N` sorts on the first selected unit after the
ordinary project, kind, and unused filters. JSON output is NDJSON with stable
metadata fields followed by each selected `lead_<unit>` / `full_<unit>` pair
([§FS-output-shapes.5.2](../functional-spec/FS-output-shapes.md#52-list---size---formatjson)). The metadata names the row's site:
`path`, then `line` and `end_line`, its first and last line, both inclusive.

The counts are byte-defined and deterministic:

- `lines` counts LF-delimited segments containing at least one byte other than
  ASCII whitespace;
- `words` counts non-empty byte runs separated by ASCII whitespace;
- `bytes` is the UTF-8 byte length.

Section headings are part of section bodies; declaration headings are not part
of declaration bodies. Comment markers are stripped from inline/doc-comment
declarations. Duplicate declarations and duplicate section claimants retain one
site-local row each. A broken stub remains visible with `-/-` in text or `null`
measurements in JSON rather than borrowing another site's body.

`full_lines` is a count, not a length: it leaves out the heading and every blank
line, so `line + full_lines - 1` falls short of the end on almost every row. Read
the end from `end_line`, described next.

Measurements include complete citation-wrapper bytes preserved inside Markdown
fences, because those bytes are part of the exact text body `grund show`
returns. They can raise byte and word counts (and an opted-in warning near its
limit), but they do not add lines; wrappers in ordinary prose remain flattened.

## Join a range of lines to its points

Every JSON size row carries `end_line`, the last line of the coordinate's source
span ([§FS-list.3.4.span](../functional-spec/FS-list.md#34span-where-each-rows-site-ends)), so one call gives `[line, end_line]` for
every declaration and section, whatever units you select. To find the points a
read or a diff hunk of lines `first..last` in a file touched, keep the rows with
that `path` where `line <= last` and `first <= end_line`:

```console
$ grund list --size=lines --format json \
    | jq -c 'select(.path == "docs/functional-spec/FS-login.md" and .line <= 18 and 15 <= .end_line) | [.id, .section, .line, .end_line]'
["FS-login",null,1,20]
["FS-login","2",9,20]
["FS-login","2.1",17,20]
["FS-remember",null,13,16]
```

That tree is the [coordinate-spans example](../../examples/coordinate-spans/).
A span is where a coordinate's source lies:

- a declaration runs from its heading to its body's end, and a section through
  every subsection under it, so a parent and its children end on the same line;
- the blank lines before the heading that ends it, and at the end of the file,
  are inside it; a heading with nothing under it spans its one line;
- a declaration nested in another's body is a row of its own, and the enclosing
  spans run through it, so spans may overlap;
- a front-matter coordinate spans its block or key, above its declaration's
  heading; a value-source row spans its member or element; a source
  declaration spans its comment block, never the code under it; a broken stub
  spans its one line.

`grund cover --lines` answers a different question: the one coordinate that owns
each line ([§FS-cover.6.2](../functional-spec/FS-cover.md#62-ownership-rules)). The two agree except where a declaration
is nested — `cover` gives its lines to it, not to the spans that enclose it —
and at front matter, which `cover` gives to the first declaration although that
declaration's span starts at its heading. Text-mode size rows show only `line`.

## Opt into a lead-size check

In a version-2 config, add this table to the project whose coordinate leads you
want checked ([§FS-config.3.1](../functional-spec/FS-config.md#31-reference--citation-form)):

```toml
[schema.leads.words]
warn = 600
```

The warning does not change the exit status. Version 2 measures words and is
off by default. A lead strictly
over the maximum is reported at the severity set by its strength. Equality passes
([§FS-declarations.checks.oversized-lead](../functional-spec/FS-declarations.md#checksoversized-lead-oversized-lead-opt-in)).
Without the key the check is off, so `grund check --only oversized-lead` says
`--only oversized-lead judged nothing` and names the key, rather than printing a
`success` that judged no lead
([§FS-check.1.4.1](../functional-spec/FS-check.md#141-a-selected-check-the-run-leaves-off-says-so)).

The remedy is structural, not deletion: move detailed prose into citable child
sections, which keeps the parent coordinate stable, or promote a child section
to its own declaration. Before splitting, run `grund refs <ID>.<section>` and
change each citer to the new ID; then move the section, renumber the remaining
sections, and run `grund fmt --write`. Run `grund refs <ID> --total` for the
declaration's size, or `--summary` for the files behind it. Each workspace
member uses its own config. Explicit-path checks judge only sites in that path,
and `--full` does not widen this project policy beyond its configured scan scope.
