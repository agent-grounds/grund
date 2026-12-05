# DF-list-size-spans: Every `list --size` JSON row carries its site's last line, `end_line`, right after `line`

**Date:** 2026-12-05

## status: Accepted

## context: Context

A tool that joins line ranges to coordinates, which coordinates an agent read when it read a file's lines 161 to 174 or which ones a diff hunk touches, needs each coordinate's first and last line. A size row gave the first, `line`, and beside it counts: `full_lines` is the non-blank lines of the measured string ([§FS-list.3.4.2](../../functional-spec/FS-list.md#342-units)), not a length, so `line + full_lines - 1` falls short on every row by the heading and each blank line. A downstream join read it that way and needed a second review round to catch it ([issue #1503](https://github.com/agent-grounds/grund/issues/1503)). The extents themselves came only from `cover --lines`, run once over every whole file, after which the caller rebuilt the nesting the parse already holds: `cover` answers which coordinate owns a line ([§FS-cover.6.2](../../functional-spec/FS-cover.md#62-ownership-rules)), the reverse question. The engine already computes each span, a declaration's body end ([§FS-declarations.body](../../functional-spec/FS-declarations.md#body-where-a-declarations-body-ends)) and a section's extent ([§FS-declarations.section](../../functional-spec/FS-declarations.md#section-what-a-section-is)), for the one parse every command shares ([§REQ-one-answer.contract](../../requirements/REQ-one-answer.md#contract-one-question-one-tree-one-answer)).

## decision: Decision

Every `list --size --format json` row carries `end_line`, an integer, immediately after `line`, whatever units are selected ([§FS-output-shapes.5.2](../../functional-spec/FS-output-shapes.md#52-list---size---formatjson)). It is the inclusive last line of the site `path` and `line` name, its source span and not `cover`'s owner run, defined row by row in [§FS-list.3.4.span](../../functional-spec/FS-list.md#34span-where-each-rows-site-ends). The `--size` help line says that `lines` counts non-blank lines ([§FS-list.1.5](../../functional-spec/FS-list.md#15---size)). The Rust `ListSizeEntry` and the Python size entry carry `end_line`, and the Node size entry `endLine` ([§FS-distribution.3.2.2](../../functional-spec/FS-distribution.md#322-typed-readonly-host-records)). Text size rows and the plain catalog record ([§FS-output-shapes.5](../../functional-spec/FS-output-shapes.md#5-list---formatjson)) do not change.

### decision.compatible: Why the key may be added

The key is argued on its own terms:

- No verdict, no finding text, no exit code and no existing key or measurement changes meaning ([§REQ-backwards-compatibility.1](../../requirements/REQ-backwards-compatibility.md#1-what-is-covered)). `line`, `full_lines` and every other field print the bytes they printed, and a reader that ignores keys it does not know reads every row as before.
- An output record is read, never built, which is what lets a release add a field to it, and every promised struct is `#[non_exhaustive]` ([§FS-distribution.3.1.2](../../functional-spec/FS-distribution.md#312-what-10-freezes)). `ListSizeEntry` is one, so no Rust caller outside the crate can be broken by the field.
- A field the engine adds to a result reaches each binding's record in that binding's spelling ([§FS-distribution.requirements.next-operation](../../functional-spec/FS-distribution.md#requirementsnext-operation-the-next-operation-reaches-every-binding-or-is-excluded-there-by-name)), so Node and Python carry it in the same change.

This is output surface added after v0.23.0. The next renewal of the 1.0 freeze on [issue #467](https://github.com/agent-grounds/grund/issues/467) counts it among the surface added since; whether and when 1.0 is cut is decided there, not here.

### decision.rejected: What was not done

- **The end on the plain catalog row.** Plain `list` prints section rows only under `--glob` or `--selector`, so one call would not give every extent, and the catalog record would change for callers who never asked for a span. Size mode already prints every citable section.
- **Renaming `full_lines`.** The key is derived from the unit (`full_<unit>`), so a rename renames a unit or breaks the derivation, and an existing key renamed has no channel to warn through. The help wording gives the warning; the span gives the extent.
- **Leaving `cover --lines` as the only extent surface.** It answers line to owner. Turning that into coordinate to extent takes one call per file, a line count per file and a rebuilt nesting, and owner runs are not spans where bodies nest or front matter sits ([§FS-list.3.4.span](../../functional-spec/FS-list.md#34span-where-each-rows-site-ends)).

## consequences: Consequences

One `list --size --format json` call gives `[line, end_line]` for every declaration and citable section. The bytes of every such row change, so a decoder that rejects unknown keys and a snapshot of the whole output see the new key; nothing else moves.

## release-note: Release note

- [§FS-output-shapes.5.2](../../functional-spec/FS-output-shapes.md#52-list---size---formatjson), [§FS-list.3.4.span](../../functional-spec/FS-list.md#34span-where-each-rows-site-ends), [§DF-list-size-spans](DF-list-size-spans.md#df-list-size-spans-every-list---size-json-row-carries-its-sites-last-line-end_line-right-after-line): **Every `grund list --size --format json` row gains `end_line`, the inclusive last line of the coordinate's site, right after `line`.** One call now gives each declaration's and section's first and last line; `full_lines` stays a count of non-blank lines, and `grund list --help` now says so. The Rust `ListSizeEntry` and Python's size entry carry `end_line`, and Node's size entry `endLine`. **What does not move:** every existing key, its value and its order, the text output of `--size`, the plain `list` record, and every exit code. **Who this affects:** a strict JSON decoder that rejects unknown keys, and a snapshot of whole `list --size --format json` output, which see one more key on every row.
