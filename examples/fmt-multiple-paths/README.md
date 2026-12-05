# Formatting exactly the files a change touched

This runnable mini-repository shows `grund fmt` given several paths: one run over
their union, which reads the project once and rewrites only the named files
([§FS-fmt.1.1](../../docs/functional-spec/FS-fmt.md#11-several-paths-are-one-run-over-their-union)). It is for anyone whose change touched a handful of files in a tree
that also holds other people's pending rewrites, and who wants `fmt --write` to
touch those files and nothing else.

Three notes each carry a `$$` trigger. The change being landed touched
`docs/notes/pricing.md` and `docs/notes/shipping.md`; `docs/notes/returns.md` is
somebody else's file, dirty too, and not ours to rewrite.

Preview the two files from the repository's own root:

```bash
cd examples/fmt-multiple-paths/repo
grund fmt docs/notes/pricing.md docs/notes/shipping.md
echo $?    # 1: rewrites are pending
```

```text
docs/notes/pricing.md:3: trigger → marker, markdown link: §FS-checkout → [§FS-checkout](../functional-spec/FS-checkout.md#fs-checkout-checkout)
docs/notes/shipping.md:3: trigger → marker, markdown link: §FS-checkout → [§FS-checkout](../functional-spec/FS-checkout.md#fs-checkout-checkout)
```

The rows are the rows each file's own run prints, in the order one walk lists the
files, so the order you name the paths in changes nothing. `returns.md` has no row:
a union never widens to the folder the files share.

Write it on a copy:

```bash
mkdir -p "$HOME/ag/tmp"
copy=$(mktemp -d "$HOME/ag/tmp/grund-fmt-multiple-paths.XXXXXX")
cp -R examples/fmt-multiple-paths/repo/. "$copy/"
cd "$copy"
grund fmt docs/notes/pricing.md docs/notes/shipping.md --write
grund fmt --check    # exit 1: the neighbour still has its own rewrite pending
```

```text
rewrote 2 lines: 2 triggers marked, 2 links written
  docs/notes/pricing.md (1)
  docs/notes/shipping.md (1)
docs/notes/returns.md:3: trigger → marker, markdown link: §FS-checkout → [§FS-checkout](../functional-spec/FS-checkout.md#fs-checkout-checkout)
```

From a Git checkout, name the Markdown files the change touched. Guard the empty
list: `fmt` given no path covers the whole project.

```bash
files=$(git diff --name-only --diff-filter=d HEAD -- '*.md')
[ -n "$files" ] && grund fmt $files --write
```

Every path must exist, and every path must discover the project its own run would
discover. A path in another workspace member, or in no project, is refused before
anything is read or written, naming both projects
([§FS-cli.3.2](../../docs/functional-spec/FS-cli.md#32-at-most-one-path)):

```text
error: fmt paths must discover one project: docs/index.md discovers . but apps/api/docs/a.md discovers apps/api; run fmt once per project
```

Trade-off: naming files keeps section locks out of the run, as any narrowed run
does. Only a run whose paths include the project root writes the locks
([§FS-section-lock.write.rules](../../docs/functional-spec/FS-section-lock.md#writerules-add-refresh-drop)), so after a section rename run `grund fmt --write`
from the root instead.
