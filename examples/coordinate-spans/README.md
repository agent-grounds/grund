# Coordinate spans: which points hold a range of lines

A tool that joins line ranges to spec points — which points an agent read when it read lines
15-18, which points a diff hunk touched — needs each point's first and last line. One
`grund list --size --format json` call gives both for every declaration and section: `line`
and `end_line`, inclusive, read off the same parse `show` and `cover` use
([§FS-list.3.4.span](../../docs/functional-spec/FS-list.md#34span-where-each-rows-site-ends)). This example is for anyone writing such a join. Its use-case is mapping
a change back to the points it touched ([§FS-examples.2](../../docs/functional-spec/FS-examples.md#2-canonical-use-cases)).

The fixture is the same in both runs: a version-2 `grund.toml` with an `FS` kind in
`docs/functional-spec/`, and [`FS-login`](1-spans/repo/docs/functional-spec/FS-login.md), 20 lines, whose
section `2` holds a nested declaration, `FS-remember`, and then a subsection `2.1`. The
example pins two runs ([§FS-examples.5.5](../../docs/functional-spec/FS-examples.md#55-an-example-may-pin-several-runs)). Neither writes anything.

## Step 1: every point's span in one call

```bash
cd examples/coordinate-spans/1-spans/repo
grund list --size=lines --format json
```

```text
{"id":"FS-login","section":null,"kind":"FS","path":"docs/functional-spec/FS-login.md","line":1,"end_line":20,"stub":false,"defines":null,"duplicate":false,"lead_lines":1,"full_lines":9}
{"id":"FS-login","section":"1","kind":"FS","path":"docs/functional-spec/FS-login.md","line":5,"end_line":8,"stub":false,"defines":null,"duplicate":false,"lead_lines":2,"full_lines":2}
{"id":"FS-login","section":"2","kind":"FS","path":"docs/functional-spec/FS-login.md","line":9,"end_line":20,"stub":false,"defines":null,"duplicate":false,"lead_lines":4,"full_lines":6}
{"id":"FS-login","section":"2.1","kind":"FS","path":"docs/functional-spec/FS-login.md","line":17,"end_line":20,"stub":false,"defines":null,"duplicate":false,"lead_lines":2,"full_lines":2}
{"id":"FS-remember","section":null,"kind":"FS","path":"docs/functional-spec/FS-login.md","line":13,"end_line":16,"stub":false,"defines":null,"duplicate":false,"lead_lines":1,"full_lines":1}
```

A section's span runs through every subsection under it, and the blank lines at the end of the
file count, so `FS-login`, its section `2` and its subsection `2.1` all end at line 20. The
lines 15-18 lie in four spans: `FS-login` (1-20), `FS-login.2` (9-20), `FS-remember` (13-16)
and `FS-login.2.1` (17-20). A row's site holds a range when `line <= last` and
`first <= end_line`.

Do not compute the end from `full_lines`. It counts the non-blank lines of the body `show`
prints, without the heading and the blank lines, so `line + full_lines - 1` falls short on
every row here: 9 for `FS-login`, which ends at 20.

## Step 2: what `cover` gives the same lines

```bash
cd examples/coordinate-spans/2-owners/repo
grund cover docs/functional-spec/FS-login.md --lines 9-20
```

```text
docs/functional-spec/FS-login.md:9-20
  9-12  FS-login.2
  13-16  FS-remember
  17-20  FS-login.2.1
```

`cover --lines` answers the other question: the one point that owns each line, the nearest
enclosing one ([§FS-cover.6.2](../../docs/functional-spec/FS-cover.md#62-ownership-rules)). A span is where a point's source lies, so two spans can
overlap where owner runs never do. `FS-remember` takes lines 13-16 out of `FS-login.2`'s owner
run, not out of its span. A file's front matter is the other place the two differ: `cover`
gives it to the first declaration, whose span starts at its heading below it.
