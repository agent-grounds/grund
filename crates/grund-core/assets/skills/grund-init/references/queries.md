## Querying the Structure

Once the tree checks clean, read its structure with grund's queries rather than by parsing heading lines: `grund list --glob` takes a coordinate pattern — `*` inside one component, `**` any number of whole components, `{a,b}` each alternative — and `--total` counts what it selects, while `grund show --batch --glob` reads the same coordinates in one scan. Each answer's `.result.sections[]` lists the unit's subpoints as `path`, `title` and `depth`:

```bash
grund list --glob '<KIND>-*.<chapter>' --total
grund show --batch --glob '<KIND>-*.<chapter>' --toc --format json
```

To read the bodies yourself, leave out `--format`: each answer comes under its own `==> <coordinate> <==` header, and a query that fails keeps its message and hint in its place:

```bash
grund show --batch --glob '<KIND>-*.<chapter>' --brief
```

For the declarations nothing cites yet, run `grund list --unused` once rather than one `grund refs` per declared ID: it leaves out the cases of a configured `E2E` kind, and `--format json` prints one object per uncited declaration.

To map a read or a diff hunk to the points it touched, run `grund list --size --format json` once: each row's `line` through `end_line` is that point's inclusive span, parents included. Never compute an end as `line + full_lines - 1`, since `lines` counts non-blank lines; `cover --lines` is for the one owner of a line ([coordinate sizes guide](https://github.com/agent-grounds/grund/blob/main/docs/user-facing/coordinate-sizes.md)).

The [Querying grund guide](https://github.com/agent-grounds/grund/blob/main/docs/user-facing/querying.md) has the rest: a point and its subtree with `<ID>{,.**}`, bodies in bulk with `show --batch --brief|--full`, `--glob` or `--all`, units by rule subject with `list --selector`, the declarations nothing cites yet with `list --unused`, `refs --descendants`, who cites a set with `refs --glob` and what a point cites with `refs --from`, a checklist review that ends with `cover FILE --lines N-M`, and the whole citation graph from `cover --format json`, or the part a pattern names with `cover --glob`.

A relative heading, `### .1: Username` under `## format: Formatting`, saves writing the parent's path; a reader still sees it, because `grund FS-login.format.1` opens with `### format.1: Username` in every mode. Only that first line is rewritten: headings below it, and a whole-declaration read, print as written ([selected section](https://github.com/agent-grounds/grund/blob/main/docs/user-facing/structure.md#section-headings), [example](https://github.com/agent-grounds/grund/blob/main/examples/relative-sections/README.md)).
